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

layout! {
    /// `LOADED_CELL_DATA` (Xbox PDB), 0x64 bytes (the same on the PC).
    pub struct LoadedCellData: 0x64 {
        /// `spCell3D` (Xbox PDB): `NiPointer<NiNode>` slot.
        0x00 spCell3D: Ptr,
        /// `LargeAnimatedRefs` (Xbox PDB): `BSSimpleList<TESObjectREFR *>`.
        0x04 LargeAnimatedRefs: Inline<BSSimpleList>,
        /// `AnimatedRefMap` (Xbox PDB): `NiTMap<TESObjectREFR *, NiNode *>`.
        0x0C AnimatedRefMap: Inline<NiTMap>,
        /// `EmittanceSourceRefMap` (Xbox PDB):
        /// `NiTMap<TESForm *, TESObjectREFR *>`.
        0x1C EmittanceSourceRefMap: Inline<NiTMap>,
        /// `EmittanceLightRefMap` (Xbox PDB):
        /// `NiTMap<TESObjectREFR *, NiNode *>`.
        0x2C EmittanceLightRefMap: Inline<NiTMap>,
        /// `MultiboundRefMap` (Xbox PDB):
        /// `NiTMap<TESObjectREFR *, NiPointer<BSMultiBoundNode>>`.
        0x3C MultiboundRefMap: Inline<NiTMap>,
        /// `ScriptedRefs` (Xbox PDB): `BSSimpleList<TESObjectREFR *>`.
        0x4C ScriptedRefs: Inline<BSSimpleList>,
        /// `ActivatingRefs` (Xbox PDB): `BSSimpleList<TESObjectREFR *>`.
        0x54 ActivatingRefs: Inline<BSSimpleList>,
        /// `WaterRefs` (Xbox PDB): `BSSimpleList<TESObjectREFR *>`.
        0x5C WaterRefs: Inline<BSSimpleList>,
    }
}

layout! {
    /// `NiTMap<K, V>` (Xbox PDB), 0x10 bytes for every `K` and `V`.
    pub struct NiTMap: 0x10 {
        /// `m_uiHashSize` (Xbox PDB).
        0x04 m_uiHashSize: u32,
        /// `m_ppkHashTable` (Xbox PDB).
        0x08 m_ppkHashTable: u32,
    }
}

layout! {
    /// `TESObjectCELL` (Xbox PDB), 0xC0 bytes on the Xbox, 0xE0 on the PC.
    /// The vtable is at +0x00; `TESFullName` (a second vtable at +0x18,
    /// `cFullName` at +0x1C) and the `ExtraDataList` at +0x28 are other
    /// classes.
    pub struct TESObjectCELL: 0xe0 {
        /// `iFormFlags` (`TESForm`, Xbox PDB).
        0x08 iFormFlags: u32,
        /// `iFormID` (`TESForm`, Xbox PDB).
        0x0C iFormID: u32,
        /// `cCellFlags` (Xbox PDB): bit 0 interior, 0x20 and 0x40 set by
        /// the two setters, 0x80 and 0x01 tested by `Load`.
        0x24 cCellFlags: u8,
        /// `cCellGameFlags` (Xbox PDB).
        0x25 cCellGameFlags: u8,
        /// `cCellState` (Xbox PDB).
        0x26 cCellState: u8,
        /// `pCellData` (Xbox PDB): the exterior or the interior data.
        0x48 pCellData: Ptr,
        /// `pCellLand` (Xbox PDB): `TESObjectLAND*`.
        0x4C pCellLand: Ptr,
        /// `fWaterHeight` (Xbox PDB).
        0x50 fWaterHeight: f32,
        /// `bAutoWaterLoaded` (Xbox PDB).
        0x54 bAutoWaterLoaded: bool,
        /// `pNavMeshes` (Xbox PDB): `NavMeshArray*`.
        0x64 pNavMeshes: Ptr,
        /// `iCriticalQueuedRefCount` (Xbox PDB).
        0xA0 iCriticalQueuedRefCount: i32,
        /// `iQueuedRefCount` (Xbox PDB).
        0xA4 iQueuedRefCount: i32,
        /// `sNumRefsWithVisibleDistant` (Xbox PDB).
        0xA8 sNumRefsWithVisibleDistant: i16,
        /// `sNumLoadedRefsWithVisibleDistant` (Xbox PDB).
        0xAA sNumLoadedRefsWithVisibleDistant: i16,
        /// `spLightMarkerNode` (Xbox PDB): `NiPointer<NiNode>` slot.
        0xB4 spLightMarkerNode: Ptr,
        /// `spSoundMarkerNode` (Xbox PDB).
        0xB8 spSoundMarkerNode: Ptr,
        /// `spMultiBoundNode` (Xbox PDB).
        0xBC spMultiBoundNode: Ptr,
        /// `pWorldSpace` (Xbox PDB, with `iTempDataOffset`).
        0xC0 pWorldSpace: Ptr,
        /// `pLoadedData` (Xbox PDB).
        0xC4 pLoadedData: Ptr,
        /// `fLodFadeInPercent` (Xbox PDB).
        0xC8 fLodFadeInPercent: f32,
        /// `bLODFadingIn` (Xbox PDB).
        0xCC bLODFadingIn: bool,
        /// `bFadedIn` (Xbox PDB).
        0xCD bFadedIn: bool,
        /// `bFadingToHighDetail` (Xbox PDB).
        0xCE bFadingToHighDetail: bool,
        /// `bFadingToLowDetail` (Xbox PDB).
        0xCF bFadingToLowDetail: bool,
        /// `bDisplayHighDetail` (Xbox PDB).
        0xD0 bDisplayHighDetail: bool,
        /// `bCellDetached` (Xbox PDB).
        0xD1 bCellDetached: bool,
        /// `bUpdateTerrain` (Xbox PDB).
        0xD2 bUpdateTerrain: bool,
        /// `spPortalGraph` (Xbox PDB): `NiPointer<BSPortalGraph>` slot.
        0xD4 spPortalGraph: Ptr,
        /// `pLightingTemplate` (Xbox PDB).
        0xD8 pLightingTemplate: Ptr,
        /// `iLightingTemplateInheritanceFlags` (Xbox PDB).
        0xDC iLightingTemplateInheritanceFlags: u32,
    }
}

pub(crate) const LIST_PUSH_FRONT: u32 = 0x005a_e3d0;
/// `BSSimpleList` operations: remove the item whose address is passed, and
/// insert after a node; and `pop front` (removes the head).
pub(crate) const LIST_REMOVE_ITEM: u32 = 0x0090_5330;

/// The address of the embedded sub-object `field` of a loaded-data block.
pub(crate) fn loaded_part<U>(
    loaded: Ptr<LoadedCellData>,
    field: Field<LoadedCellData, Inline<U>>,
) -> Ptr {
    loaded.byte_add(field.off)
}

/// The cell's `pLoadedData`.
pub(crate) fn loaded_data(e: &Engine, this: Ptr<TESObjectCELL>) -> Ptr<LoadedCellData> {
    e.get(this, TESObjectCELL::pLoadedData).cast()
}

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
