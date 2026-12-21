//! Cell records, loaded data and world preparation.

use self::list_item as node_item;
use super::components::{
    component_is_interior as is_interior, component_slot_assign as slot_assign,
};
use super::reference_lifecycle::component_persistent_flag as persistent_flag;
use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
use engine_core::x87::x87_step;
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
layout! {

    pub struct ExteriorData: 0x0c {

        0x00 iCellX: i32,

        0x04 iCellY: i32,

        0x08 cLandHideFlags: i8,
    }


    pub struct InteriorData: 0x2c {

        0x00 iAmbient: u32,

        0x04 iDirectional: u32,

        0x08 iFog: u32,

        0x0C fFogNear: f32,

        0x10 fFogFar: f32,

        0x14 iDirectionalXY: u32,

        0x18 iDirectionalZ: u32,

        0x1C fDirectionalFade: f32,

        0x20 fClipDist: f32,

        0x24 fFogPower: f32,

        0x28 iInteriorOffset: u32,
    }
    /// `NiTMap<K, V>` (Xbox PDB), 0x10 bytes for every `K` and `V`.
    pub struct NiTMap: 0x10 {
        /// `m_uiHashSize` (Xbox PDB).
        0x04 m_uiHashSize: u32,
        /// `m_ppkHashTable` (Xbox PDB).
        0x08 m_ppkHashTable: u32,
    }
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
const ADD_ADDON_NODES: u32 = 0x0057_8060;
const BROAD_PHASE_SIZE: u32 = 0x0102_efc0;
const BUFFER_FLAGS_GET: u32 = 0x0042_8110;
const BUFFER_FLAGS_GET_OTHER: u32 = 0x0042_ce30;
const CELL_EXTERIOR_DATA: u32 = 0x0054_45d0;
const CELL_FULL_NAME_VTABLE: u32 = 0x0102_e9a0;
const CELL_INTERIOR_DATA: u32 = 0x0054_4600;
const CELL_LOCK_OFFSET: u32 = 0x80;
const CELL_NAME_TOO_LONG: u32 = 0x0102_ece8;
const CELL_REFERENCE_CENTER: u32 = 0x0054_c030;
const CELL_SET_STATE: u32 = 0x0045_12a0;
const CELL_VTABLE: u32 = 0x0102_e9b4;
const CINFO_SET_GRAVITY: u32 = 0x004a_3f10;
const CINFO_SIZE: u32 = 0xf0;
const DATA: u32 = u32::from_le_bytes(*b"DATA");
const DEBUG_PRINT: u32 = 0x005b_5e40;
const DEBUG_PRINT_LINE: u32 = 0x005b_5e40;
const DEFAULT_WATER_HEIGHT: u32 = 0x0101_6970;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DISTANCE_SOURCE_SINGLETON: u32 = 0x011d_ea3c;
const DOOR_FORM_TYPE: u32 = 0x1c;
const EDITOR_ID: u32 = u32::from_le_bytes(*b"EDID");
const ERROR_COUNT_SET: u32 = 0x004f_ffe0;
const EXTERIOR_BROAD_PHASE_SIZE: u32 = 0x0102_f104;
const EXTERIOR_COORDINATES: u32 = u32::from_le_bytes(*b"XCLC");
const EXTERIOR_DATA_CONSTRUCT: u32 = 0x0054_0720;
const EXTERIOR_FILE_FORMAT: u32 = 0x0102_f2a4;
const EXTERIOR_NAMED_FILE_FORMAT: u32 = 0x0102_f2bc;
const EXTERIOR_PARENT_LABEL: u32 = 0x0118_7314;
const EXTERIOR_WORLD_EXTENT: u32 = 0x0102_f100;
const EXTERIOR_WORLD_LIMIT: u32 = 0x0102_f0fc;
const EXTRA_DATA_GET_PRIMITIVE: u32 = 0x0041_fbe0;
const EXTRA_DATA_OFFSET: u32 = 0x28;
const EXTRA_DATA_TAGS: [u32; 76] = [
    u32::from_le_bytes(*b"XPPA"),
    u32::from_le_bytes(*b"XRGB"),
    u32::from_le_bytes(*b"XGLB"),
    u32::from_le_bytes(*b"XLMB"),
    u32::from_le_bytes(*b"XAMC"),
    u32::from_le_bytes(*b"XLOC"),
    u32::from_le_bytes(*b"XMRC"),
    u32::from_le_bytes(*b"XRAD"),
    u32::from_le_bytes(*b"XSED"),
    u32::from_le_bytes(*b"XRGD"),
    u32::from_le_bytes(*b"XLOD"),
    u32::from_le_bytes(*b"XPOD"),
    u32::from_le_bytes(*b"XAPD"),
    u32::from_le_bytes(*b"XORD"),
    u32::from_le_bytes(*b"XPRD"),
    u32::from_le_bytes(*b"XSRD"),
    u32::from_le_bytes(*b"XUSE"),
    u32::from_le_bytes(*b"XSRF"),
    u32::from_le_bytes(*b"XCHG"),
    u32::from_le_bytes(*b"XTRG"),
    u32::from_le_bytes(*b"XPCI"),
    u32::from_le_bytes(*b"XEMI"),
    u32::from_le_bytes(*b"XTRI"),
    u32::from_le_bytes(*b"XRNK"),
    u32::from_le_bytes(*b"AMRK"),
    u32::from_le_bytes(*b"MMRK"),
    u32::from_le_bytes(*b"XMRK"),
    u32::from_le_bytes(*b"XEDL"),
    u32::from_le_bytes(*b"XTEL"),
    u32::from_le_bytes(*b"XSOL"),
    u32::from_le_bytes(*b"XPSL"),
    u32::from_le_bytes(*b"XPTL"),
    u32::from_le_bytes(*b"RNAM"),
    u32::from_le_bytes(*b"XCCM"),
    u32::from_le_bytes(*b"XLCM"),
    u32::from_le_bytes(*b"XCIM"),
    u32::from_le_bytes(*b"XTIM"),
    u32::from_le_bytes(*b"XCLM"),
    u32::from_le_bytes(*b"XPRM"),
    u32::from_le_bytes(*b"XRTM"),
    u32::from_le_bytes(*b"XPSN"),
    u32::from_le_bytes(*b"XOWN"),
    u32::from_le_bytes(*b"XEZN"),
    u32::from_le_bytes(*b"XMBO"),
    u32::from_le_bytes(*b"XRDO"),
    u32::from_le_bytes(*b"XCMO"),
    u32::from_le_bytes(*b"XROO"),
    u32::from_le_bytes(*b"XATO"),
    u32::from_le_bytes(*b"XMBP"),
    u32::from_le_bytes(*b"XOCP"),
    u32::from_le_bytes(*b"XNDP"),
    u32::from_le_bytes(*b"XCLP"),
    u32::from_le_bytes(*b"XHLP"),
    u32::from_le_bytes(*b"XESP"),
    u32::from_le_bytes(*b"XNVP"),
    u32::from_le_bytes(*b"XMBR"),
    u32::from_le_bytes(*b"XACR"),
    u32::from_le_bytes(*b"XDCR"),
    u32::from_le_bytes(*b"XLKR"),
    u32::from_le_bytes(*b"XCLR"),
    u32::from_le_bytes(*b"XRMR"),
    u32::from_le_bytes(*b"XAPR"),
    u32::from_le_bytes(*b"XPWR"),
    u32::from_le_bytes(*b"XCAS"),
    u32::from_le_bytes(*b"XIBS"),
    u32::from_le_bytes(*b"XRDS"),
    u32::from_le_bytes(*b"XHRS"),
    u32::from_le_bytes(*b"XACT"),
    u32::from_le_bytes(*b"XCET"),
    u32::from_le_bytes(*b"XHLT"),
    u32::from_le_bytes(*b"XWLT"),
    u32::from_le_bytes(*b"XAMT"),
    u32::from_le_bytes(*b"XCMT"),
    u32::from_le_bytes(*b"XCNT"),
    u32::from_le_bytes(*b"XCWT"),
    u32::from_le_bytes(*b"XLTW"),
];
const EXTRA_LIST_GET_REGION_LIST: u32 = 0x0041_bce0;
const EXTRA_LIST_OFFSET: u32 = 0x28;
const FILE_BUFFER_SIZE: u32 = 0x4000;
const FILE_MODE_APPEND: u32 = 2;
const FILE_MODE_CREATE: u32 = 1;
const FILE_OPEN_SLOT: u32 = 0x20;
const FILE_SEEK_ORIGIN: u32 = 0x010a_2480;
const FILE_SEEK_SLOT: u32 = 0x14;
const FILE_SIZE: u32 = 0x158;
const FILE_WRITE_SLOT: u32 = 0x48;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const FORM_BELONGS_IN_GROUP_FALLBACK: u32 = 0x0048_4150;
const FORM_NAME_SLOT: u32 = 0x130;
const FORM_SET_FORM_TYPE: u32 = 0x004f_15a0;
const FULL_NAME: u32 = u32::from_le_bytes(*b"FULL");
const FULL_NAME_LENGTH: u32 = 0x0048_cee0;
const FULL_NAME_OFFSET: u32 = 0x18;
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const GRAVITY_Z: u32 = 0x011c_a158;
const GROUP_TAG: u32 = 0x0118_7020;
const HEADER_FORMAT: u32 = 0x0102_f250;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const IMPACT_SWAP_FIRST: u32 = u32::from_le_bytes(*b"IMPF");
const IMPACT_SWAP_SECOND: u32 = u32::from_le_bytes(*b"IMPS");
const INHERITANCE_FLAGS: u32 = u32::from_le_bytes(*b"LNAM");
const INIT_ERRORS_EXTERIOR_UNKNOWN_WORLD: u32 = 0x0102_ebd0;
const INIT_ERRORS_EXTERIOR_WORLD: u32 = 0x0102_ec58;
const INIT_ERRORS_INTERIOR: u32 = 0x0102_eb60;
const INTERIOR_DATA_CONSTRUCT: u32 = 0x0052_6640;
const INTERIOR_FILE_FORMAT: u32 = 0x0102_f2d8;
const INTERIOR_LIGHTING: u32 = u32::from_le_bytes(*b"XCLL");
const INTERIOR_PARENT_LABEL: u32 = 0x0118_72b4;
const LARGE_BOUND_SIZE: u32 = 0x0102_ed48;
const LAST_RENDER_FAILURE_CELL: u32 = 0x011c_a218;
const LIGHTING_TEMPLATE_ID: u32 = u32::from_le_bytes(*b"LTMP");
const LIGHTING_TEMPLATE_MISSING: u32 = 0x0102_eb10;
const LINE_FORMAT: u32 = 0x0102_f204;
const LISTENER_SINGLETON: u32 = 0x011c_a088;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_INSERT_AFTER: u32 = 0x0090_5820;
const LIST_PUSH_FRONT: u32 = 0x005a_e3d0;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const LOADED_CELL_SET_STATE: u32 = 0x0045_12a0;
const LOADED_REFERENCES: u32 = 0x011c_95c8;
const LOADER_AFTER_LOAD: u32 = 0x0084_92b0;
const LOADER_SINGLETON: u32 = 0x011d_df38;
const LOADER_STATE_POINTER: u32 = 0x011c_3f2c;
const LOADER_STATE_SINGLETON: u32 = 0x011c_3f2c;
const LOD_FADE_VALUE: u32 = 0x0118_b694;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const MARKER_FORM_FIRST: u32 = 0x011c_a230;
const MARKER_FORM_SECOND: u32 = 0x011c_a238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MINUS_ONE: u32 = 0x0101_a6b0;
const MODEL_DISTANCE_LIMIT: u32 = 0x0102_f168;
const MODEL_LOADER_SINGLETON: u32 = 0x011c_3b3c;
const MODEL_TEST_SLOT: u32 = 0x10;
const MODEL_TYPE_ACCEPTED: u32 = 6;
const MORPH_CONTROLLER_TYPE: u32 = 0x011f_3728;
const NAME_SLOT: u32 = 0x130;
const NAV_POINTER_FROM_RAW: u32 = 0x0046_4fc0;
const NI_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const NODE_GET_CONTROLLER: u32 = 0x00a5_c570;
const OBJECT_BOUNDS: u32 = u32::from_le_bytes(*b"OBND");
const OWNER_CALL_SLOT: u32 = 0x08;
const OWNER_QUERY_SLOT: u32 = 0x100;
const PATH_BUFFER_SIZE: u32 = 0x104;
const PLAYER_HELPER_FORM: u32 = 0x011c_a254;
const PLAYER_OBJECT: u32 = 0x011d_ea3c;
const PORTAL_GEOMETRY_NAME: u32 = 0x0102_ed50;
const RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const REFERENCE_DEFER_SLOT: u32 = 0x1cc;
const REFERENCE_FORM_TYPE: u32 = 0x25;
const REFERENCE_GET_MULTI_BOUND_ROOM: u32 = 0x0056_99b0;
const REFERENCE_GET_ORIENTATION: u32 = 0x0056_fa00;
const REFERENCE_LIST_OFFSET: u32 = 0xac;
const REFERENCE_NODE_SLOT: u32 = 0x1d0;
const REFERENCE_OBSTACLE_SLOT: u32 = 0x15c;
const REFERENCE_OWNER_SLOT: u32 = 0x1d0;
const REFERENCE_POSITION_SLOT: u32 = 0x1f4;
const REMOVE_ADDON_NODES: u32 = 0x0057_8170;
const RENDER_FAILED_MESSAGE: u32 = 0x0102_f170;
const RENDER_FRAME_OBJECT: u32 = 0x011d_ea0c;
const RENDER_FRAME_STEP: u32 = 0x0086_ff70;
const RENDER_LIMITS: [u32; 6] = [0x4b0, 800_000, 100, 0xf, 0xffff_ffff, 8];
const ROTATION_MATRIX_BUILD: u32 = 0x004a_0c90;
const RTF_DIRECTORY_NAME: u32 = 0x0102_f2f0;
const RTF_PREFIX: u32 = 0x0102_f2e8;
const RTTI_CELL: u32 = 0x0118_3fb4;
const RTTI_CELL_OWNED: u32 = 0x0118_ac2c;
const RTTI_LAND: u32 = 0x0118_ac10;
const RTTI_LIGHTING_TEMPLATE: u32 = 0x0118_a8d0;
const RTTI_NAV_MESH: u32 = 0x0118_b6b4;
const RTTI_REFERENCE: u32 = 0x0118_41cc;
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_WORLD_SPACE: u32 = 0x0118_3fd0;
const SAVE_GAME_POINTER: u32 = 0x011d_e45c;
const SAVE_TRACE_HOLDER: u32 = 0x011d_e4e8;
const SCENE_SINGLETON: u32 = 0x011d_ea10;
const SCOPE_GUARD_SIZE: u32 = 4;
const SEEN_DATA_LOAD_BUFFER_SLOT: u32 = 0x14;
const SEEN_DATA_LOAD_GAME_SLOT: u32 = 0x18;
const SEEN_DATA_SAVE_BUFFER_SLOT: u32 = 0x0c;
const SEEN_DATA_SAVE_GAME_SLOT: u32 = 0x10;
const SEEN_DATA_SIZE_SLOT: u32 = 0x08;
const SETTING_LIMIT_DOUBLE: u32 = 0x0101_6968;
const SETTING_LIMIT_FLOAT: u32 = 0x0101_8bfc;
const SOURCE_FILE: u32 = 0x0102_ed68;
const SOURCE_FILE_NAME: u32 = 0x0102_ed68;
const STATE_OBJECT_SINGLETON: u32 = 0x011d_e134;
const STATIC_FLAG: u32 = 0x011c_a08c;
const STATIC_OBJECT: u32 = 0x011c_a088;
const STATIC_POINTER_SLOT: u32 = 0x011c_a0d8;
const STATIC_SETTINGS_SOURCE: u32 = 0x011f_426c;
const STATIC_SETTING_BLOCK: u32 = 0x011c_a094;
const STATIC_SETTING_GET: u32 = 0x0040_3e20;
const STATISTICS_SOURCES: [u32; 11] = [
    0x011f_9fc8,
    0x011f_9fcc,
    0x011f_9fd8,
    0x011f_9fdc,
    0x011f_9fe0,
    0x011f_9fe4,
    0x011f_9fd0,
    0x011f_9fd4,
    0x011f_9fe8,
    0x011f_9ff0,
    0x011f_9fec,
];
const SWAP_EXTERIOR_DATA: u32 = 0x0046_2230;
const SWAP_INTERIOR_DATA: u32 = 0x0052_6790;
const TESTING_POSITIONS_FORMAT: u32 = 0x0102_f1b4;
const TESTING_TRIANGLES_FORMAT: u32 = 0x0102_f1e0;
const TRIANGLE_LIFT: u32 = 0x0102_f1d8;
const UPDATE_RECORD_SIZE: u32 = 12;
const UPDATE_TIME: u32 = 0x011c_3c08;
const WATER_HEIGHT: u32 = u32::from_le_bytes(*b"XCLW");
const WATER_NOISE_TEXTURE: u32 = u32::from_le_bytes(*b"XNAM");
const WATER_NOISE_TEXTURE_OFFSET: u32 = 0x58;
const ZERO_VECTOR: u32 = 0x011f_426c;

pub(crate) fn array_element(e: &mut Engine, array: Ptr, index: u32) -> Ptr {
    let address = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    Ptr::new(e.mem.u32(address))
}

pub(crate) fn attach_child(e: &mut Engine, parent: Ptr, child: Ptr) {
    e.vcall(parent.addr(), NODE_ATTACH_CHILD_SLOT, &args![child, 1u32]);
}

fn buffer_has_flag(e: &mut Engine, buffer: Ptr, getter: u32, mask: u32) -> bool {
    e.with_stack(4, |e, local| {
        let flags = e.call(getter, &args![buffer, local]).u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(mask))
        )
    })
}

pub(crate) fn duplicate_nav_meshes(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    new_cell: Ptr,
    arg: u32,
) {
    let memory = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x10u32)
    ))
    .ptr::<()>();
    let array = if memory.is_null() {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_94e0,
            crate::forms::lifecycle::tesdatahandler_construct(e, crate::word_as(memory))
        ))
        .ptr::<()>()
    };
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_7760,
        crate::cell_refs::methods::tesobjectcell_update_release_held(
            e,
            crate::word_as(new_cell),
            crate::word_as(array)
        )
    );

    let collected = e.mem.alloc(4);
    let element = e.mem.alloc(4);
    let wrapped = e.mem.alloc(4);
    let by_value = e.mem.alloc(4);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fb00,
        crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(collected))
    );
    let nav_meshes = e.get(this, TESObjectCELL::pNavMeshes);
    let mut index = 0u32;
    while index
        < engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0062_0b80,
            crate::dispatch::scene::word_8(e, crate::word_as(nav_meshes))
        )
    {
        let slot = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_4f60,
            crate::forms::operations::nav_mesh_array_get_nav_mesh_by_index(
                e,
                crate::word_as(nav_meshes),
                crate::word_as(element),
                crate::word_as(index)
            )
        ))
        .ptr::<()>();
        let nav_mesh = slot_get(e, slot);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(element))
        );
        if !nav_mesh.is_null() && !flag_20(e, nav_mesh) {
            let duplicate = e
                .vcall(nav_mesh.addr(), 0x40, &args![0u32, arg])
                .ptr::<()>();
            let new_nav_mesh = cast_cell_form(e, duplicate, RTTI_NAV_MESH);
            if !new_nav_mesh.is_null() {
                e.mem.set_u32(new_nav_mesh.addr() + 0x24, new_cell.addr());
                let pointer = e
                    .call(NAV_POINTER_FROM_RAW, &args![wrapped, new_nav_mesh])
                    .ptr::<()>();
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_f4c0,
                    crate::extra_data::arrays::element_assign(
                        e,
                        crate::word_as(collected),
                        crate::word_as(pointer)
                    )
                );
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa40,
                    crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(wrapped))
                );
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa20,
                    crate::extra_data::arrays::navmesh_ptr_copy_new(
                        e,
                        crate::word_as(by_value),
                        crate::word_as(collected)
                    )
                );
                let copy = e.mem.u32(by_value);
                let new_nav_meshes = e.mem.u32(new_cell.addr() + TESObjectCELL::pNavMeshes.off);

                engine_core::typed_call!(crate::forms::FAMILY, 0x00469500, crate::forms::file_records::tesdatahandler_destruct(e, crate::word_as(new_nav_meshes), crate::word_as(copy)); registers new_nav_meshes, copy);
            }
        }
        index += 1;
    }
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fa40,
        crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(collected))
    );
    for block in [collected, element, wrapped, by_value] {
        e.mem.free(block);
    }
}

pub(crate) fn cast_cell_form(e: &mut Engine, object: Ptr, target: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(RTTI_TES_FORM),
            crate::word_as(target),
            0u32
        )
    ))
    .ptr()
}

fn find_form_of(e: &mut Engine, info: u32) -> u32 {
    if info == 0 {
        return 0;
    }
    let form_id = e.mem.u32(info);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    )
}

pub(crate) fn flag_2(e: &mut Engine, form: Ptr) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_0340,
        crate::forms::fields::tesdatahandler_test_bit_1_at_8(e, crate::word_as(form))
    )
}

pub(crate) fn flag_20(e: &mut Engine, form: Ptr) -> bool {
    typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, form))
}

pub(crate) fn flag_4000(e: &mut Engine, form: Ptr) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(form))
    )
}

fn for_each_cell_reference_locked(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    visit: impl FnMut(&mut Engine, Ptr),
) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    let first = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    )
    .addr();
    for_each_list_item(e, first, visit);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
}

fn for_each_list_item(e: &mut Engine, first: u32, mut visit: impl FnMut(&mut Engine, Ptr)) {
    let mut node = first;
    while node != 0 {
        let item = node_item(e, Ptr::new(node));
        visit(e, item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

fn for_each_list_item_advancing_first(
    e: &mut Engine,
    first: u32,
    mut visit: impl FnMut(&mut Engine, Ptr),
) {
    let mut node = first;
    while node != 0 {
        let item = node_item(e, Ptr::new(node));
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        visit(e, item);
    }
}

pub(crate) fn form_id(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

pub(crate) fn initialize_references(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    let cell: Ptr = this.cast();
    let loader = Ptr::<()>::new(e.global::<u32>(GAME_LOADER_POINTER));
    let save_game = Ptr::<()>::new(e.global::<u32>(SAVE_GAME_POINTER));
    let previous_flag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(loader),
            crate::word_as(0u32)
        )
    ; words loader, 0u32))
    .u8();
    let mut node = reference_list(e, cell);
    let mut previous = Ptr::NULL;
    while !node.is_null() && !list_is_end(e, node) {
        let reference = list_item(e, node);
        if !engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_13e0,
            crate::dispatch::form_words::flag_8(e, crate::word_as(reference))
        ) {
            e.vcall(reference.addr(), 0x88, &[]);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_8730,
                crate::forms::component_queries::tessaveloadgame_test_section_enter(
                    e,
                    crate::word_as(save_game),
                    crate::word_as(reference)
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_95d0,
                crate::save::game::bgssaveloadgame_load_form(
                    e,
                    crate::word_as(loader),
                    crate::word_as(reference)
                )
            );
        }
        if is_interior(e, cell) {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if form == e.global::<u32>(PLAYER_HELPER_FORM) {
                let rotation = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_0830,
                    crate::extra_data::objects::angles_of(e, crate::word_as(reference))
                );
                let factor: f64 = e.global(MINUS_ONE);
                let north = (x87_step(f64::from(e.mem.f32(rotation + 8))) * factor).single();
                let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_10d0,
                    crate::forms::unplaced_members::member_28(e, crate::word_as(cell))
                ))
                .ptr::<()>();
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_1a70,
                    crate::extra_data::followers::set_north_rotation(
                        e,
                        crate::word_as(list),
                        crate::word_as(north)
                    )
                );
            }
        }
        if !persistent_flag(e, cell)
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            ))
            .ptr::<()>()
                != cell
        {
            node = if previous.is_null() {
                reference_list(e, cell)
            } else {
                list_next(e, previous)
            };
        } else {
            previous = node;
            node = list_next(e, node);
        }
    }
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(cell))
    ))
    .ptr::<()>()
    .is_null()
    {
        let mut index = 0u32;
        loop {
            let nav_meshes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(cell))
            ))
            .ptr::<()>();
            let count = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0062_0b80,
                crate::dispatch::scene::word_8(e, crate::word_as(nav_meshes))
            );
            if index >= count {
                break;
            }
            let nav_meshes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(cell))
            ))
            .ptr::<()>();
            e.with_stack(4, |e, pointer| {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_4f60,
                    crate::forms::operations::nav_mesh_array_get_nav_mesh_by_index(
                        e,
                        crate::word_as(nav_meshes),
                        crate::word_as(pointer),
                        crate::word_as(index)
                    )
                );
                let nav_mesh = slot_get(e, pointer);
                e.vcall(nav_mesh.addr(), 0x88, &[]);
                let raw = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8b50,
                    crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(pointer))
                );
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_95d0,
                    crate::save::game::bgssaveloadgame_load_form(
                        e,
                        crate::word_as(loader),
                        crate::word_as(raw)
                    )
                );
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa40,
                    crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(pointer))
                );
            });
            index += 1;
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(loader),
            crate::word_as(previous_flag as u32)
        )
    ; words loader, previous_flag as u32);
    if engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_game))
    ) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_9690,
            crate::forms::save_cells::restore_cell(e, save_game, cell)
        );
        if !engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_game))
        ) && (engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0087_27b0,
            crate::main_unit::main_p2::fn_008727b0(e, crate::word_as(save_game))
        ) != 0)
        {
            let saved = engine_core::typed_call!(crate::draw::FAMILY, 0x0047_c850, crate::draw::shapes::answers_false(e, crate::word_as(save_game)); registers save_game).u8();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(save_game), 1u32)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_8af0,
                crate::forms::load_queue::finish_load(
                    e,
                    save_game,
                    Ptr::<()>::NULL,
                    Ptr::<()>::NULL,
                    false
                )
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_f850, crate::forms::components::tessaveloadgame_invoke_process_lists_fn(e, crate::word_as(save_game), false); words save_game, 0u32);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(save_game), saved as u32)
            );
        }
    }
}

fn interior_section(e: &mut Engine, cell: Ptr<TESObjectCELL>, x: i32, y: i32) -> u32 {
    {
        let parameters = args![cell, x, y, 0];
        e.inline_helper().call(0x0055_6ef0, &parameters).ptr::<()>()
    }
    .addr()
}

pub(crate) fn list_is_end(e: &mut Engine, node: Ptr) -> bool {
    node.is_null() || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

pub(crate) fn list_item(e: &mut Engine, node: Ptr) -> Ptr {
    let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    Ptr::new(e.mem.u32(address))
}

pub(crate) fn list_next(e: &mut Engine, node: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
        .into_ret()
        .ptr()
}

pub(crate) fn list_operation(e: &mut Engine, function: u32, list: Ptr, item: Ptr) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item.addr());
        if function == LIST_PUSH_FRONT {
            crate::forms::unplaced_a_005::prepend(e, list, slot);
        } else {
            e.call(function, &args![list, slot]);
        }
    });
}

fn swap_cell_data(e: &mut Engine, swap: u32, data: Ptr) {
    if swap == SWAP_INTERIOR_DATA {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_6790,
            crate::forms::unplaced_a_005::lighting_zone::lighting_data_byte_swap(e, data)
        );
    } else {
        e.call(swap, &args![data]);
    }
}

pub(crate) fn load_cell_data(e: &mut Engine, file: Ptr, data: Ptr, size: u32, swap: u32) {
    if data.is_null() {
        return;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    ) != 0)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1660,
            crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
        ) != size
    {
        swap_cell_data(e, swap, data);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(data), crate::word_as(size)); registers file, data, size);
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    ) != 0)
    {
        swap_cell_data(e, swap, data);
    }
}

pub(crate) fn load_cell_flags(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    file: Ptr,
    master_data: u32,
) {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    ) == 4
    {
        let mut word = 0u32;
        e.with_stack(4, |e, slot| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_27f0,
                crate::forms::operations::tes_file_get_chunk_data(
                    e,
                    crate::word_as(file),
                    crate::word_as(slot)
                )
            );
            word = e.mem.u32(slot.addr());
        });
        e.set(this, TESObjectCELL::cCellFlags, crate::word_as(word));
    } else {
        let arg0 = this.byte_add(TESObjectCELL::cCellFlags.off);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(1u32)); registers file, arg0, 1u32);
    }
    let flags = e.get(this, TESObjectCELL::cCellFlags);
    if flags & 1 == 0 {
        e.set(this, TESObjectCELL::cCellFlags, flags | 2);
    }
    let flags = e.get(this, TESObjectCELL::cCellFlags);
    if flags & 1 != 0 && flags & 0x80 != 0 {
        let height: f32 = e.global(DEFAULT_WATER_HEIGHT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_7440,
            crate::cell_refs::components::tesobjectcell_update_world_space_water_height(
                e,
                crate::word_as(this),
                crate::word_as(height)
            )
        );
    }
    let loader = e.global::<u32>(LOADER_STATE_POINTER);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_2d20,
        crate::cell_refs::fields::tesobjectcell_read_u8_at_619(
            e,
            crate::word_as(Ptr::<()>::new(loader))
        )
    ) == 0
    {
        let flags = e.get(this, TESObjectCELL::cCellFlags);
        e.set(this, TESObjectCELL::cCellFlags, flags & 0xbf);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_4630,
        crate::cell_refs::cell_state::tes_object_cell_create_cell_data(e, crate::word_as(this))
    );
    if is_interior(e, this.cast()) && master_data != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_def0,
            crate::cell_refs::cell_members::set_interior_data_word_28(
                e,
                crate::word_as(this),
                crate::word_as(master_data)
            )
        );
    }
}

pub(crate) fn loaded_data(e: &Engine, this: Ptr<TESObjectCELL>) -> Ptr<LoadedCellData> {
    e.get(this, TESObjectCELL::pLoadedData).cast()
}

pub(crate) fn loaded_part<U>(
    loaded: Ptr<LoadedCellData>,
    field: Field<LoadedCellData, Inline<U>>,
) -> Ptr {
    loaded.byte_add(field.off)
}

fn model_node_of_other_reference(e: &mut Engine, reference: Ptr) -> Option<u32> {
    if reference.is_null() {
        return None;
    }
    let player: u32 = e.global(DISTANCE_SOURCE_SINGLETON);
    if reference.addr() == player {
        return None;
    }
    let model = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
    )
    .addr();
    if model == 0 {
        return None;
    }
    let node = e.vcall(model, MODEL_TEST_SLOT, &[]).u32();
    (node != 0).then_some(node)
}

pub(crate) fn new_ni_node(e: &mut Engine) -> Ptr {
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    ))
    .ptr::<()>();
    if block.is_null() {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        ))
        .ptr()
    }
}

fn packed_cell_flags(e: &Engine, this: Ptr<TESObjectCELL>) -> u8 {
    (e.get(this, TESObjectCELL::cCellFlags) & 0x60) | e.get(this, TESObjectCELL::cCellGameFlags)
}

fn position_as_integer(e: &mut Engine, position: Ptr, index: u32) -> i32 {
    let value = e.mem.f32(position.addr() + 4 * index);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(value))
    )
}

pub(crate) fn prepare_node(e: &mut Engine, node: Ptr) {
    {
        let parameters = args![node, 1];
        e.inline_helper().call(0x0054_6780, &parameters);
    };
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0054_67c0, crate::dispatch::forward::tesobjectcell_forward_node_set_flag_bits(e, crate::word_as(node), true); words node, true);
}

pub(crate) fn reference_list(e: &mut Engine, cell: Ptr) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(cell))
    ))
    .ptr()
}

pub(crate) fn report_init_errors(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    let cell: Ptr = this.cast();
    let world = world_space(e, cell);
    if !is_interior(e, cell) {
        if !world.is_null() {
            let world_id = form_id(e, world);
            let world_name = e.vcall(world.addr(), 0x130, &[]).u32();
            let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c60,
                crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
            ))
            .u32();
            let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c30,
                crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
            ))
            .u32();
            let id = form_id(e, cell);
            let name = e.vcall(this.addr(), 0x130, &[]).u32();
            e.call(
                DEBUG_PRINT,
                &args![
                    INIT_ERRORS_EXTERIOR_WORLD,
                    name,
                    id,
                    x,
                    y,
                    world_name,
                    world_id
                ],
            );
        } else {
            let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c60,
                crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
            ))
            .u32();
            let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c30,
                crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
            ))
            .u32();
            let id = form_id(e, cell);
            let name = e.vcall(this.addr(), 0x130, &[]).u32();
            e.call(
                DEBUG_PRINT,
                &args![INIT_ERRORS_EXTERIOR_UNKNOWN_WORLD, name, id, x, y],
            );
        }
    } else {
        let id = form_id(e, cell);
        let name = e.vcall(this.addr(), 0x130, &[]).u32();
        e.call(DEBUG_PRINT, &args![INIT_ERRORS_INTERIOR, name, id]);
    }
}

fn report_load_problem(
    e: &mut Engine,
    formats: (u32, u32),
    bytes: Option<u32>,
    line: u32,
    (info, form): (u32, u32),
) {
    let buffer: u32 = e.global(SAVE_GAME_POINTER);
    let mut words = vec![];
    if info == 0 {
        let version = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(buffer))
        ) as u32;
        words.push(formats.1);
        words.extend(bytes);
        words.extend([SOURCE_FILE_NAME, line, version]);
    } else {
        let name = e.vcall(form, FORM_NAME_SLOT, &[]).u32();
        let form_id = e.mem.u32(info);
        let version = e.mem.u8(info + 9) as u32;
        let flags = e.mem.u32(info + 5);
        words.push(formats.0);
        words.extend(bytes);
        words.extend([SOURCE_FILE_NAME, line, form_id, name, version, flags]);
    }
    e.call(DEBUG_PRINT, &words);
}

fn report_saved_bytes(
    e: &mut Engine,
    with_form_format: u32,
    plain_format: u32,
    bytes: u32,
    line: u32,
) {
    let buffer: u32 = e.global(SAVE_GAME_POINTER);
    let info = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(buffer))
    );
    if info == 0 {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words plain_format, bytes, line, SOURCE_FILE_NAME);
    } else {
        let name = traced_form_name(e, info);
        let form_id = e.mem.u32(info);
        let flags = e.mem.u32(info + 5);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words with_form_format, bytes, form_id, name, flags, line, SOURCE_FILE_NAME);
    }
}

pub(crate) fn resolve_lighting_template(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    let cell: Ptr = this.cast();
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8b40,
        crate::cell_refs::records::get_tes_object_cell_p_lighting_template(e, crate::word_as(cell))
    ) == 0
    {
        return;
    }
    let stored = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8b40,
        crate::cell_refs::records::get_tes_object_cell_p_lighting_template(e, crate::word_as(cell))
    );
    let file = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(cell), crate::word_as(0xffff_ffffu32))
    );
    e.with_stack(4, |e, id_slot| {
        e.mem.set_u32(id_slot.addr(), stored);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(
                e,
                crate::word_as(id_slot),
                crate::word_as(file)
            )
        );
        let id = e.mem.u32(id_slot.addr());
        let form = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        ))
        .ptr::<()>();
        let template = cast_cell_form(e, form, RTTI_LIGHTING_TEMPLATE);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_8b60,
            crate::cell_refs::records::set_tes_object_cell_p_lighting_template(
                e,
                crate::word_as(cell),
                crate::word_as(template)
            )
        );
        if template.is_null() && id != 0 {
            let cell_id = form_id(e, cell);
            let name = e.vcall(cell.addr(), 0x130, &[]).u32();
            e.call(
                DEBUG_PRINT,
                &args![LIGHTING_TEMPLATE_MISSING, id, name, cell_id],
            );
        }
    });
}

fn seen_bit_index(e: &mut Engine, position: Ptr, interior: u32) -> (u32, u32) {
    e.with_stack(8, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        e.mem.set_u32(out.addr() + 4, 0);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0087_9da0, crate::dispatch::misc_018::fn_00879da0(e, crate::word_as(position), crate::word_as(interior), crate::word_as(out), crate::word_as(out.byte_add(4))); words position, interior, out, out.byte_add(4));
        (e.mem.u32(out.addr()), e.mem.u32(out.addr() + 4))
    })
}

fn seen_data_or_create(e: &mut Engine, this: Ptr<TESObjectCELL>) -> u32 {
    let seen = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0055_5bc0,
        crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(this))
    );
    if seen != 0 {
        return seen;
    }
    let created = if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(this))
    ) {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x2cu32)
        )
        .addr();
        if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0087_a100, crate::dispatch::misc_018::fn_0087a100(e, crate::word_as(block), 0u8, 0u8); words block, 0u32, 0u32).addr()
        }
    } else {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x24u32)
        )
        .addr();
        if block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0087_9940,
                crate::main_unit::misc_018::fn_00879940(e, crate::word_as(block))
            )
            .addr()
        }
    };
    let list = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1940,
        crate::extra_data::followers::set_seen_data(
            e,
            crate::word_as(list),
            crate::word_as(created)
        )
    );
    created
}

fn seen_value_exterior(e: &mut Engine, world: u32, position: Ptr, count: &mut i32) {
    let cell_x = position_as_integer(e, position, 0) >> 12;
    let cell_y = position_as_integer(e, position, 1) >> 12;
    let (bit_x, bit_y) = seen_bit_index(e, position, 0);

    let cell_at = |e: &mut Engine, x: i32, y: i32| -> (u32, u32) {
        let cell = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_75a0, crate::cell_refs::world_terrain::get_cell_from_cell_coord(e, crate::word_as(world), crate::word_as(x), crate::word_as(y)); registers world, x, y).u32();
        let seen = if cell == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0055_5bc0,
                crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(cell))
            )
        };
        (cell, seen)
    };
    let counts = |e: &mut Engine, cell: u32, seen: u32, x: u32, y: u32| {
        (seen != 0
            && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0087_99c0,
                crate::dispatch::misc_018::seen_data_is_seen_bit_true(
                    e,
                    crate::word_as(seen),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            ))
            || (cell != 0
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0055_6850,
                    crate::forms::fallout_shared::cell_skip_flag(e, crate::word_as(cell))
                ))
    };
    let (first_cell, first_seen) = cell_at(e, cell_x, cell_y);
    if counts(e, first_cell, first_seen, bit_x, bit_y) {
        *count += 1;
    }
    let (mut below_cell, mut below_seen) = (0, 0);
    let mut at_bottom = false;
    if bit_y == 0xf {
        at_bottom = true;
        (below_cell, below_seen) = cell_at(e, cell_x, cell_y + 1);
        if counts(e, below_cell, below_seen, bit_x, 0) {
            *count += 1;
        }
    } else if counts(e, first_cell, first_seen, bit_x, bit_y + 1) {
        *count += 1;
    }
    let (mut right_cell, mut right_seen) = (0, 0);
    let mut at_right = false;
    if bit_x == 0xf {
        at_right = true;
        (right_cell, right_seen) = cell_at(e, cell_x + 1, cell_y);
        if counts(e, right_cell, right_seen, 0, bit_y) {
            *count += 1;
        }
    } else if counts(e, first_cell, first_seen, bit_x + 1, bit_y) {
        *count += 1;
    }
    if at_bottom && at_right {
        let (corner_cell, corner_seen) = cell_at(e, cell_x + 1, cell_y + 1);
        if counts(e, corner_cell, corner_seen, 0, 0) {
            *count += 1;
        }
    } else if at_bottom {
        if counts(e, below_cell, below_seen, bit_x + 1, 0) {
            *count += 1;
        }
    } else if at_right {
        if counts(e, right_cell, right_seen, 0, bit_y + 1) {
            *count += 1;
        }
    } else if counts(e, first_cell, first_seen, bit_x + 1, bit_y + 1) {
        *count += 1;
    }
}

fn seen_value_interior(e: &mut Engine, cell: Ptr<TESObjectCELL>, position: Ptr, count: &mut i32) {
    let section_x = (position_as_integer(e, position, 0) - 0x800) >> 12;
    let section_y = (position_as_integer(e, position, 1) - 0x800) >> 12;
    let (bit_x, bit_y) = seen_bit_index(e, position, 1);
    let is_seen = |e: &mut Engine, section: u32, x: u32, y: u32| {
        section != 0
            && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0087_99c0,
                crate::dispatch::misc_018::seen_data_is_seen_bit_true(
                    e,
                    crate::word_as(section),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            )
    };
    let first = interior_section(e, cell, section_x, section_y);
    if is_seen(e, first, bit_x, bit_y) {
        *count += 1;
    }
    let mut below = 0;
    let mut at_bottom = false;
    if bit_y == 0xf {
        at_bottom = true;
        below = interior_section(e, cell, section_x, section_y + 1);
        if is_seen(e, below, bit_x, 0) {
            *count += 1;
        }
    } else if is_seen(e, first, bit_x, bit_y + 1) {
        *count += 1;
    }
    let mut right = 0;
    let mut at_right = false;
    if bit_x == 0xf {
        at_right = true;
        right = interior_section(e, cell, section_x + 1, section_y);
        if is_seen(e, right, 0, bit_y) {
            *count += 1;
        }
    } else if is_seen(e, first, bit_x + 1, bit_y) {
        *count += 1;
    }
    if at_bottom && at_right {
        let corner = interior_section(e, cell, section_x + 1, section_y + 1);
        if is_seen(e, corner, 0, 0) {
            *count += 1;
        }
    } else if at_bottom {
        if is_seen(e, below, bit_x + 1, 0) {
            *count += 1;
        }
    } else if at_right {
        if is_seen(e, right, 0, bit_y + 1) {
            *count += 1;
        }
    } else if is_seen(e, first, bit_x + 1, bit_y + 1) {
        *count += 1;
    }
}

pub(crate) fn set_array_element(e: &mut Engine, array: Ptr, index: u32, value: Ptr) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value.addr());
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(array),
                crate::word_as(index),
                crate::word_as(slot)
            )
        );
    });
}

pub(crate) fn slot_get(e: &mut Engine, slot: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
        .into_ret()
        .ptr()
}

pub(crate) fn start_cell_group(e: &mut Engine, this: Ptr<TESObjectCELL>, file: Ptr) {
    e.with_stack(0x14, |e, header| {
        write_group_header(e, header, 6, 0);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        e.mem.set_u32(header.addr() + 8, id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3310,
            crate::forms::components::tes_file_start_group(
                e,
                crate::word_as(file),
                crate::word_as(header)
            )
        );
    });
}

fn traced_form_name(e: &mut Engine, info: u32) -> u32 {
    let form = find_form_of(e, info);
    e.vcall(form, FORM_NAME_SLOT, &[]).u32()
}

fn unpack_cell_flags(e: &mut Engine, this: Ptr<TESObjectCELL>, packed: u8) {
    let flags = (e.get(this, TESObjectCELL::cCellFlags) & 0x9f) | (packed & 0x60);
    e.set(this, TESObjectCELL::cCellFlags, flags);
    e.set(this, TESObjectCELL::cCellGameFlags, packed & 0x9f);
}

fn with_scope_guard<R>(
    e: &mut Engine,
    tag: u32,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(tag), 1u8, crate::word_as(SOURCE_FILE_NAME), crate::word_as(line)); words guard, tag, 1u32, SOURCE_FILE_NAME, line);
        let result = body(e);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        result
    })
}

fn with_update_record<R>(
    e: &mut Engine,
    time: f32,
    a: u32,
    b: u32,
    body: impl FnOnce(&mut Engine, Ptr) -> R,
) -> R {
    e.with_stack(UPDATE_RECORD_SIZE, |e, record| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(record), crate::word_as(time), crate::word_as(a), crate::word_as(b)); words record, time, a, b);
        body(e, record)
    })
}

pub(crate) fn world_space(e: &mut Engine, cell: Ptr) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_ddd0,
        crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
    ))
    .ptr()
}

pub(crate) fn write_group_header(e: &mut Engine, header: Ptr, group_type: u32, label: u32) {
    let tag = e.global::<u32>(GROUP_TAG);
    let at = header.addr();
    e.mem.set_u32(at, tag);
    e.mem.set_u32(at + 0xc, group_type);
    e.mem.set_u32(at + 8, label);
    e.mem.set_u32(at + 4, 0);
    e.mem.set_u32(at + 0x10, 0);
}

// Typed from 005415b0
pub fn tes_object_cell_tes_object_cell(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
) -> Ptr<TESObjectCELL> {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(
            e,
            crate::word_as(this.byte_add(FULL_NAME_OFFSET))
        )
    );
    e.mem.set_u32(this.addr(), CELL_VTABLE);
    e.mem
        .set_u32(this.addr() + FULL_NAME_OFFSET, CELL_FULL_NAME_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0041_0360,
        crate::cell_refs::extra_list::data_list_new(
            e,
            crate::word_as(this.byte_add(EXTRA_DATA_OFFSET))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(
            e,
            crate::word_as(this.byte_add(WATER_NOISE_TEXTURE_OFFSET))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.byte_add(CELL_LOCK_OFFSET))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.byte_add(REFERENCE_LIST_OFFSET))
        )
    );
    for slot in [
        TESObjectCELL::spLightMarkerNode,
        TESObjectCELL::spSoundMarkerNode,
        TESObjectCELL::spMultiBoundNode,
        TESObjectCELL::spPortalGraph,
    ] {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(this.byte_add(slot.off)),
                engine_core::Ptr::new(0)
            )
        );
    }
    e.set(this, TESObjectCELL::cCellFlags, 0);
    e.set(this, TESObjectCELL::cCellState, 0);
    e.set(this, TESObjectCELL::iLightingTemplateInheritanceFlags, 0x9f);
    e.set(this, TESObjectCELL::pLightingTemplate, Ptr::NULL);
    e.set(this, TESObjectCELL::pCellData, Ptr::NULL);
    e.set(this, TESObjectCELL::pCellLand, Ptr::NULL);
    let water_height: f32 = e.global(DEFAULT_WATER_HEIGHT);
    e.set(this, TESObjectCELL::fWaterHeight, water_height);
    e.set(this, TESObjectCELL::pNavMeshes, Ptr::NULL);
    e.call(FORM_SET_FORM_TYPE, &args![this, 0x39u32]);
    e.set(this, TESObjectCELL::pWorldSpace, Ptr::NULL);
    e.set(this, TESObjectCELL::cCellGameFlags, 0);
    e.set(this, TESObjectCELL::pLoadedData, Ptr::NULL);
    e.set(this, TESObjectCELL::iQueuedRefCount, 0);
    e.set(this, TESObjectCELL::iCriticalQueuedRefCount, 0);
    e.set(this, TESObjectCELL::sNumRefsWithVisibleDistant, 0);
    e.set(this, TESObjectCELL::sNumLoadedRefsWithVisibleDistant, 0);
    e.set(this, TESObjectCELL::fLodFadeInPercent, 0.0);
    e.set(this, TESObjectCELL::bLODFadingIn, false);
    e.set(this, TESObjectCELL::bFadedIn, false);
    e.set(this, TESObjectCELL::bAutoWaterLoaded, false);
    e.set(this, TESObjectCELL::bFadingToLowDetail, false);
    e.set(this, TESObjectCELL::bFadingToHighDetail, false);
    e.set(this, TESObjectCELL::bDisplayHighDetail, false);
    e.set(this, TESObjectCELL::bCellDetached, false);
    e.set(this, TESObjectCELL::bUpdateTerrain, false);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    slot_assign(
        e,
        this.byte_add(TESObjectCELL::spPortalGraph.off),
        Ptr::NULL,
    );

    e.vcall(this.addr() + WATER_NOISE_TEXTURE_OFFSET, 0, &[]);
    this
}

// Typed from 00541810
pub fn destroy_exterior_cell(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    e.mem.set_u32(this.addr(), CELL_VTABLE);
    e.mem
        .set_u32(this.addr() + FULL_NAME_OFFSET, CELL_FULL_NAME_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_5c10,
        crate::cell_refs::components::tesobjectcell_call_member_global_table_entry(
            e,
            crate::word_as(this)
        )
    );
    if !flag_4000(e, this.cast()) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_cd20,
            crate::cell_refs::reference_queries::tesobjectcell_update_cell_fn_5576_c0(
                e,
                crate::word_as(this)
            )
        );
        let land = e.get(this, TESObjectCELL::pCellLand);
        if !land.is_null() {
            e.vcall(land.addr(), 0x10, &args![1u32]);
            e.set(this, TESObjectCELL::pCellLand, Ptr::NULL);
        }
        let nav_meshes = e.get(this, TESObjectCELL::pNavMeshes);
        if !nav_meshes.is_null() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_1a30,
                crate::cell_refs::destroy::tesobjectcell_scalar_deleting_destructor_2(
                    e,
                    crate::word_as(nav_meshes),
                    1u32
                )
            );
            e.set(this, TESObjectCELL::pNavMeshes, Ptr::NULL);
        }
        let region_list: Ptr = e
            .call(
                EXTRA_LIST_GET_REGION_LIST,
                &args![this.byte_add(EXTRA_DATA_OFFSET)],
            )
            .ptr();
        if !region_list.is_null() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_6640,
                crate::forms::region::clear_region_list(e, crate::word_as(region_list))
            );
            e.vcall(region_list.addr(), 0, &args![1u32]);
        }
    }
    let loader = e.global::<u32>(LOADER_STATE_POINTER);
    if !(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(loader))
    ) != 0)
    {
        let world = world_space(e, this.cast());
        if !world.is_null() {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7760, crate::cell_refs::world_terrain::release_cell(e, crate::word_as(world), crate::word_as(this)); registers world, this);
        }
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_5030,
        crate::cell_refs::cell_state::clear_loaded_data(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_10b0,
        crate::cell_refs::cell_file::forget_cell(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1b00,
        crate::cell_refs::components::tesobjectcell_clear(e, crate::word_as(this))
    );

    for slot in [
        TESObjectCELL::spPortalGraph,
        TESObjectCELL::spMultiBoundNode,
        TESObjectCELL::spSoundMarkerNode,
        TESObjectCELL::spLightMarkerNode,
    ] {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(slot.off)))
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(this.byte_add(REFERENCE_LIST_OFFSET))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(
            e,
            crate::word_as(this.byte_add(WATER_NOISE_TEXTURE_OFFSET))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0041_03b0,
        crate::cell_refs::extra_list::data_list_drop(
            e,
            crate::word_as(this.byte_add(EXTRA_DATA_OFFSET))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(
            e,
            crate::word_as(this.byte_add(FULL_NAME_OFFSET))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00541b80
pub fn tes_object_cell_init_statics(e: &mut Engine) {
    let words = [
        e.global::<u32>(STATIC_SETTINGS_SOURCE),
        e.global::<u32>(STATIC_SETTINGS_SOURCE + 4),
        e.global::<u32>(STATIC_SETTINGS_SOURCE + 8),
    ];
    e.set_global(STATIC_FLAG, 0u32);
    let built = e.with_stack(12, |e, block| {
        for (i, word) in (0u32..).zip(words.iter()) {
            e.mem.set_u32(block.addr() + 4 * i, *word);
        }
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_4010,
            crate::cell_refs::cell_state::build_exterior_world(e, crate::word_as(block))
        ))
        .ptr::<()>()
    });
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(STATIC_POINTER_SLOT),
            crate::word_as(built)
        )
    );
    let setting = e
        .call(STATIC_SETTING_GET, &args![STATIC_SETTING_BLOCK])
        .u32();
    let value = e.mem.f32(setting);
    let limit: f64 = e.global(SETTING_LIMIT_DOUBLE);

    if (value as f64) > limit {
        let new_value: f32 = e.global(SETTING_LIMIT_FLOAT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d780,
            crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                e,
                crate::word_as(STATIC_SETTING_BLOCK),
                crate::word_as(new_value)
            )
        );
    }
}

// Typed from 00541c00
pub fn release_cell_statics(e: &mut Engine) {
    let object = e.global::<u32>(STATIC_OBJECT);
    if object != 0 {
        let pointer = slot_get(e, Ptr::new(STATIC_POINTER_SLOT));
        let value = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_1c80,
            crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(pointer))
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_42f0, crate::havok::unplaced_a_006::fo_island_listener_detach(e, crate::word_as(e.global::<u32>(STATIC_OBJECT)), crate::word_as(value)); registers e.global::<u32>(STATIC_OBJECT), value);
        let object = e.global::<u32>(STATIC_OBJECT);
        if object != 0 {
            e.vcall(object, 0, &args![1u32]);
        }
        e.set_global(STATIC_OBJECT, 0u32);
    }
    slot_assign(e, Ptr::new(STATIC_POINTER_SLOT), Ptr::NULL);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1cd0,
        crate::cell_refs::methods::tesobjectcell_initialize_globals_static_reset_word(e)
    );
}

// Typed from 00541ce0
pub fn save_cell_record(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(
            e,
            crate::word_as(this.byte_add(FULL_NAME_OFFSET))
        )
    );
    let flags = e.get(this, TESObjectCELL::cCellFlags);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_58f0,
        crate::forms::tesform::add_chunk_byte(e, crate::word_as(DATA), flags as u32)
    );
    if is_interior(e, this.cast()) {
        let data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_4600,
            crate::cell_refs::components::tesobjectcell_query_p_cell_data(e, crate::word_as(this))
        ))
        .ptr::<()>();
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_6790,
                crate::forms::unplaced_a_005::lighting_zone::lighting_data_byte_swap(
                    e,
                    crate::word_as(data)
                )
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(INTERIOR_LIGHTING),
                crate::word_as(data),
                0x2cu32
            )
        );
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_6790,
                crate::forms::unplaced_a_005::lighting_zone::lighting_data_byte_swap(
                    e,
                    crate::word_as(data)
                )
            );
        }
        let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_10d0,
            crate::forms::unplaced_members::member_28(e, crate::word_as(this))
        ))
        .ptr::<()>();
        let swap = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_c460,
            crate::extra_data::cell_data::impact_swap(e, crate::word_as(list))
        ))
        .ptr::<()>();
        if !swap.is_null() {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0058_f080, crate::forms::impact_records::impact_swap_save(e, crate::word_as(swap)); registers swap);
        }
    } else {
        let data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_45d0,
            crate::game_update::frame::cell_exterior_data(e, crate::word_as(this))
        ))
        .ptr::<()>();
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(data))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(EXTERIOR_COORDINATES),
                crate::word_as(data),
                0xcu32
            )
        );
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(data))
            );
        }
    }
    let template_id = if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8b40,
        crate::cell_refs::records::get_tes_object_cell_p_lighting_template(e, crate::word_as(this))
    ) != 0
    {
        let template = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_8b40,
            crate::cell_refs::records::get_tes_object_cell_p_lighting_template(
                e,
                crate::word_as(this)
            )
        ))
        .ptr::<()>();
        form_id(e, template)
    } else {
        0
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(
            e,
            crate::word_as(LIGHTING_TEMPLATE_ID),
            crate::word_as(template_id)
        )
    );
    let inheritance = e.get(this, TESObjectCELL::iLightingTemplateInheritanceFlags);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(
            e,
            crate::word_as(INHERITANCE_FLAGS),
            crate::word_as(inheritance)
        )
    );
    let height = e.get(this, TESObjectCELL::fWaterHeight);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(
            e,
            crate::word_as(WATER_HEIGHT),
            crate::word_as(height)
        )
    );
    let texture = this.byte_add(WATER_NOISE_TEXTURE_OFFSET);
    let length = e
        .call(FULL_NAME_LENGTH, &args![texture])
        .u32()
        .wrapping_add(1);
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_56f0,
        crate::forms::tesform::add_chunk_array(
            e,
            crate::word_as(WATER_NOISE_TEXTURE),
            crate::word_as(name),
            crate::word_as(length)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_2970,
        crate::extra_data::save::save_list(e, crate::word_as(this.byte_add(EXTRA_DATA_OFFSET)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00541e80
pub fn tes_object_cell_save(e: &mut Engine, this: Ptr<TESObjectCELL>, file: Ptr) -> bool {
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return false;
    }
    let mut wanted = false;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1c20,
        crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
    ) || flag_2(e, this.cast())
    {
        wanted = true;
    } else {
        let mut node = reference_list(e, this.cast());
        while !list_is_end(e, node) {
            let reference = list_item(e, node);
            node = list_next(e, node);
            let reference_file = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(reference),
                    crate::word_as(0xffff_ffffu32)
                )
            ))
            .ptr::<()>();
            if reference_file == file || reference_file.is_null() || flag_2(e, reference) {
                wanted = true;
                break;
            }
        }
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
    if !wanted {
        return false;
    }
    e.vcall(this.addr(), 0x2c, &[]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2fe0,
        crate::forms::components::tes_file_add_tes_form(
            e,
            crate::word_as(file),
            crate::word_as(this)
        )
    );
    start_cell_group(e, this, file);
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1c20,
        crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
    ) || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(0u32))
    ))
    .ptr::<()>()
        == file
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_2040,
            crate::cell_refs::cell_state::tes_object_cell_save_references(e, this, file)
        );
    }
    true
}

// Typed from 00542040
pub fn tes_object_cell_save_references(e: &mut Engine, this: Ptr<TESObjectCELL>, file: Ptr) {
    e.with_stack(0x10, |e, array| {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_94b0, crate::cell_refs::operations::ni_t_array_construct(e, crate::word_as(array), crate::word_as(0u32), crate::word_as(1u32)); words array, 0u32, 1u32);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_ad30, crate::ai::run_0096ad00::fn_0096ad30(e, crate::word_as(array), crate::word_as(0x32u32)));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0055_9490, crate::forms::unplaced_a_005::creature_notes_misc::set_u16_at_0e(e, crate::word_as(array), crate::word_as(0x32u32)); words array, 0x32u32);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_1ac0, crate::game_update::cells::cell_lock_enter(e, crate::word_as(this)));
        let mut node = reference_list(e, this.cast());
        while !list_is_end(e, node) {
            let reference = list_item(e, node);
            node = list_next(e, node);
            let mut keep = true;
            if flag_4000(e, reference) {
                keep = false;
            }
            if flag_20(e, reference) {
                let reference_file = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4e60, crate::forms::tesform::get_file(e, crate::word_as(reference), crate::word_as(0u32)))).ptr::<()>();
                if !reference_file.is_null()
                    && !engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1c20, crate::forms::operations::tes_file_get_master(e, crate::word_as(reference_file)))
                {
                    keep = false;
                }
            }
            let source = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4e60, crate::forms::tesform::get_file(e, crate::word_as(reference), crate::word_as(0xffff_ffffu32))))
                .ptr::<()>();
            if file != source && !flag_2(e, reference) {
                keep = false;
            }
            if !is_interior(e, this.cast())
                && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_53d0, crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(reference)))
                && !persistent_flag(e, this.cast())
            {
                keep = false;
            }
            if keep {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), reference.addr());
                    engine_core::typed_call!(crate::ai::FAMILY, 0x0099_38d0, crate::ai::combat_behavior::combatmanager_update_array_set_at_grow(e, crate::word_as(array), crate::word_as(slot)));
                });
            }
        }
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_1ae0, crate::game_update::cells::cell_lock_leave(e, crate::word_as(this)));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0bc0, crate::forms::unplaced_a_006::idle_array_compact(e, crate::word_as(array)); registers array);
        let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0099_38b0, crate::dispatch::scene::esize(e, crate::word_as(array)); registers array).u32() as i32;


        let mut i = 0;
        while i < count {
            let mut first = array_element(e, array, i as u32);
            let mut j = i + 1;
            while j < count {
                let second = array_element(e, array, j as u32);
                let before = e.vcall(second.addr(), 0x3c, &args![first]).bool();
                if before {
                    set_array_element(e, array, i as u32, second);
                    set_array_element(e, array, j as u32, first);
                    first = second;
                }
                j += 1;
            }
            i += 1;
        }
        for i in 0..count {
            let form = array_element(e, array, i as u32);
            if !form.is_null() {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_3d20, crate::forms::tesform::save(e, crate::word_as(form), crate::word_as(file)));
            }
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_9460, crate::cell_refs::lifecycle::tesobjectcell_destruct_3(e, crate::word_as(array)));
    });
}

// Typed from 005422d0
pub fn load_cell_record(e: &mut Engine, this: Ptr<TESObjectCELL>, file: Ptr) -> bool {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ))
    .u8()
        != 0x39
    {
        return false;
    }
    let mut master_data = 0u32;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1c20,
        crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
    ) {
        master_data = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_7bb0,
            crate::forms::fields::tesdatahandler_read_u32_at_264(e, crate::word_as(file))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    loop {
        let chunk = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        match chunk {
            EDITOR_ID => {
                let size = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                let buffer = e.mem.alloc(size.max(4));
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(0x200u32)); registers file, buffer, 0x200u32);
                e.vcall(this.addr(), 0x134, &args![buffer]);
                e.mem.free(buffer);
            }
            OBJECT_BOUNDS => {
                e.vcall(this.addr(), 0xe0, &args![file]);
            }
            FULL_NAME => {
                let full_name = if this.is_null() {
                    0
                } else {
                    this.addr() + FULL_NAME_OFFSET
                };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(full_name),
                        crate::word_as(file)
                    )
                );
            }
            DATA => load_cell_flags(e, this, file, master_data),
            IMPACT_SWAP_FIRST | IMPACT_SWAP_SECOND => {
                let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_10d0,
                    crate::forms::unplaced_members::member_28(e, crate::word_as(this))
                ))
                .ptr::<()>();
                let mut swap = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c460,
                    crate::extra_data::cell_data::impact_swap(e, crate::word_as(list))
                ))
                .ptr::<()>();
                if swap.is_null() {
                    let memory = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, 0x15cu32)
                    ))
                    .ptr::<()>();
                    swap = if memory.is_null() {
                        Ptr::NULL
                    } else {
                        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0058_efd0,
                            crate::forms::lifecycle::impact_swap_construct(
                                e,
                                crate::word_as(memory)
                            )
                        ))
                        .ptr()
                    };
                    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0046_10d0,
                        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
                    ))
                    .ptr::<()>();
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_c390,
                        crate::extra_data::cell_data::set_impact_swap(
                            e,
                            crate::word_as(list),
                            crate::word_as(swap)
                        )
                    );
                }
                engine_core::typed_call!(crate::forms::FAMILY, 0x0058_f180, crate::forms::impact_records::read_impact_swaps(e, crate::word_as(swap), crate::word_as(file)); registers swap, file);
            }
            LIGHTING_TEMPLATE_ID => {
                let mut id = 0u32;
                e.with_stack(4, |e, slot| {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(slot)
                        )
                    );
                    id = e.mem.u32(slot.addr());
                });
                e.set(this, TESObjectCELL::pLightingTemplate, Ptr::new(id));
            }
            WATER_NOISE_TEXTURE => {
                let size = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                if size != 0 {
                    let buffer = e.mem.alloc(size);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(size)); registers file, buffer, size);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_9100,
                        crate::forms::lifecycle::tessoundfile_set_sound_file(
                            e,
                            crate::word_as(this.byte_add(WATER_NOISE_TEXTURE_OFFSET)),
                            crate::word_as(buffer)
                        )
                    );
                    e.mem.free(buffer);
                }
            }
            INHERITANCE_FLAGS => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(
                            this.byte_add(TESObjectCELL::iLightingTemplateInheritanceFlags.off)
                        )
                    )
                );
            }
            WATER_HEIGHT => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(this.byte_add(TESObjectCELL::fWaterHeight.off))
                    )
                );
            }
            EXTERIOR_COORDINATES => {
                let data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0054_45d0,
                    crate::game_update::frame::cell_exterior_data(e, crate::word_as(this))
                ))
                .ptr::<()>();
                load_cell_data(e, file, data, 0xc, SWAP_EXTERIOR_DATA);
            }
            INTERIOR_LIGHTING => {
                let data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_4600,
                    crate::cell_refs::components::tesobjectcell_query_p_cell_data(
                        e,
                        crate::word_as(this)
                    )
                ))
                .ptr::<()>();
                load_cell_data(e, file, data, 0x2c, SWAP_INTERIOR_DATA);
            }
            other if EXTRA_DATA_TAGS.contains(&other) => {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_44a0,
                    crate::extra_data::load::load_chunk(
                        e,
                        crate::word_as(this.byte_add(EXTRA_DATA_OFFSET)),
                        crate::word_as(file),
                        crate::word_as(this)
                    )
                );
            }
            _ => {}
        }
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            break;
        }
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), false); words this, 0u32);
    true
}

// Typed from 00542d40
pub fn tes_object_cell_init_item(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    let cell: Ptr = this.cast();
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(cell))
    ) {
        let saved_errors = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_e8a0,
            crate::forms::inventory_updates::tesdatahandler_get_offset(e)
        ))
        .u32();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8); words 1u32);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_ffe0,
            crate::forms::terminal::set_thread_word(e, crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_6be0,
            crate::extra_data::init_item::init_item(
                e,
                crate::word_as(this.byte_add(EXTRA_DATA_OFFSET)),
                crate::word_as(this)
            )
        );
        if !is_interior(e, cell) {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_9100,
                crate::forms::lifecycle::tessoundfile_set_sound_file(
                    e,
                    crate::word_as(this.byte_add(FULL_NAME_OFFSET)),
                    engine_core::Ptr::new(0)
                )
            );
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
        let full_name = this.byte_add(FULL_NAME_OFFSET);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(full_name))
        ) != 0
        {
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(full_name))
            );
            if engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, crate::word_as(text))
            ) > 0x21
            {
                let id = form_id(e, cell);
                let editor_id = e.vcall(this.addr(), 0x130, &[]).u32();
                let text = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(full_name)
                    )
                );
                e.call(DEBUG_PRINT, &args![CELL_NAME_TOO_LONG, text, editor_id, id]);
            }
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
        let errors = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_e8a0,
            crate::forms::inventory_updates::tesdatahandler_get_offset(e)
        ))
        .u32();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_ffe0,
            crate::forms::terminal::set_thread_word(e, crate::word_as(saved_errors))
        );
        if errors != 0 {
            report_init_errors(e, this);
        }
        resolve_lighting_template(e, this);
    }
    initialize_references(e, this);
}

// Typed from 00543230
pub fn compare_cell_order(e: &mut Engine, this: Ptr<TESObjectCELL>, other: Ptr) -> bool {
    let cell: Ptr = this.cast();
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(other)); registers other).u32();
    match form_type {
        0x39 => {
            let other_cell = cast_cell_form(e, other, RTTI_CELL);
            if other_cell.is_null() {
                return false;
            }
            let this_interior = is_interior(e, cell);
            let other_interior = is_interior(e, other_cell);
            if this_interior && !other_interior {
                return true;
            }
            if this_interior != other_interior {
                return false;
            }
            let mut compare_keys = true;
            let mut result = false;
            if !this_interior {
                let world = world_space(e, cell);
                let other_world = world_space(e, other_cell);
                if world != other_world {
                    result = e.vcall(world.addr(), 0x3c, &args![other_world]).bool();
                    compare_keys = false;
                } else if persistent_flag(e, cell) != persistent_flag(e, other_cell) {
                    result = persistent_flag(e, cell);
                    compare_keys = false;
                }
            }
            if compare_keys {
                let (a, b) = (
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_41b0,
                        crate::cell_refs::cell_state::cell_block_key(e, this)
                    ),
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_41b0,
                        crate::cell_refs::cell_state::cell_block_key(e, other_cell.cast())
                    ),
                );
                if a < b {
                    return true;
                }
                if a == b {
                    let (c, d) = (
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_4210,
                            crate::cell_refs::cell_state::cell_sub_block_key(e, this)
                        ),
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_4210,
                            crate::cell_refs::cell_state::cell_sub_block_key(e, other_cell.cast())
                        ),
                    );
                    if c < d {
                        return true;
                    }
                    if c == d && form_id(e, cell) < form_id(e, other_cell) {
                        return true;
                    }
                }
            }
            result
        }
        0x3a..=0x40 | 0x42 | 0x43 | 0x69 => {
            let owned = cast_cell_form(e, other, RTTI_CELL_OWNED);
            let owner = e.vcall(owned.addr(), 0, &[]).ptr::<()>();
            if owner == cell {
                true
            } else {
                let owner = e.vcall(owned.addr(), 0, &[]).u32();
                e.vcall(this.addr(), 0x3c, &args![owner]).bool()
            }
        }
        0x41 => {
            if !is_interior(e, cell) {
                let world = world_space(e, cell);
                e.vcall(world.addr(), 0x3c, &args![other]).bool()
            } else {
                true
            }
        }
        _ => engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4020,
            crate::forms::tesform::type_ranks_before(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        ),
    }
}

// Typed from 005434d0
pub fn compare_group_order(e: &mut Engine, this: Ptr<TESObjectCELL>, header: Ptr) -> bool {
    let cell: Ptr = this.cast();
    if header.is_null() || e.mem.u32(header.addr()) != e.global::<u32>(GROUP_TAG) {
        return false;
    }
    let label = e.mem.u32(header.addr() + 8);
    match e.mem.u32(header.addr() + 0xc) {
        0 => e
            .call(FORM_BELONGS_IN_GROUP_FALLBACK, &args![this, header])
            .bool(),
        1 => {
            if is_interior(e, cell) {
                true
            } else {
                let form = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(label))
                ))
                .ptr::<()>();
                let world = cast_cell_form(e, form, RTTI_WORLD_SPACE);
                !world.is_null() && e.vcall(this.addr(), 0x3c, &args![world]).bool()
            }
        }
        2 => {
            is_interior(e, cell)
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_41b0,
                    crate::cell_refs::cell_state::cell_block_key(e, this)
                ) < label
        }
        3 => {
            is_interior(e, cell)
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_4210,
                    crate::cell_refs::cell_state::cell_sub_block_key(e, this)
                ) < label
        }
        4 => {
            if is_interior(e, cell) || persistent_flag(e, cell) {
                true
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_41b0,
                    crate::cell_refs::cell_state::cell_block_key(e, this)
                ) < label
            }
        }
        5 => {
            if is_interior(e, cell) || persistent_flag(e, cell) {
                true
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_4210,
                    crate::cell_refs::cell_state::cell_sub_block_key(e, this)
                ) < label
            }
        }
        6 | 8 | 9 => {
            let form = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(label))
            ))
            .ptr::<()>();
            let other_cell = cast_cell_form(e, form, RTTI_CELL);
            !other_cell.is_null() && e.vcall(this.addr(), 0x3c, &args![other_cell]).bool()
        }
        7 => true,
        _ => false,
    }
}

// Typed from 005436e0
pub fn tes_object_cell_create_duplicate_form(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    flag: u32,
    arg: u32,
) -> Ptr<TESObjectCELL> {
    let _ = flag;
    let cell: Ptr = this.cast();
    if is_interior(e, cell) {
        return Ptr::NULL;
    }
    let copy = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_67a0,
        crate::forms::tesform::copy_form(e, crate::word_as(this), 0u32, crate::word_as(arg))
    ))
    .ptr::<()>();
    let new_cell = cast_cell_form(e, copy, RTTI_CELL);
    let land = e.get(this, TESObjectCELL::pCellLand);
    if !land.is_null() {
        let duplicate = e.vcall(land.addr(), 0x40, &args![0u32, arg]).ptr::<()>();
        let new_land = cast_cell_form(e, duplicate, RTTI_LAND);
        if !new_land.is_null() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_70a0,
                crate::cell_refs::components::tes_object_cell_set_land(
                    e,
                    crate::word_as(new_cell),
                    crate::word_as(new_land)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_40e0,
                crate::cell_refs::tesland::tes_object_land_set_cell(
                    e,
                    crate::word_as(new_land),
                    crate::word_as(new_cell)
                )
            );
            e.vcall(new_land.addr(), 0xc8, &args![1u32]);
        }
    }
    let nav_meshes = e.get(this, TESObjectCELL::pNavMeshes);
    if !nav_meshes.is_null() {
        duplicate_nav_meshes(e, this, new_cell, arg);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    e.with_stack(8, |e, list| {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a2d0, crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list)));
        let mut node = reference_list(e, cell);
        while !list_is_end(e, node) {
            let reference = list_item(e, node);
            if !flag_4000(e, reference)
                && (is_interior(e, cell)
                    || persistent_flag(e, cell)
                    || !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_53d0, crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(reference))))
            {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), reference.addr());
                    crate::forms::unplaced_a_005::prepend(e, list, slot);
                });
            }
            node = list_next(e, node);
        }
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_1ae0, crate::game_update::cells::cell_lock_leave(e, crate::word_as(this)));
        let mut node = list;
        while !list_is_end(e, node) {
            let reference = list_item(e, node);
            let duplicate = e
                .vcall(reference.addr(), 0x40, &args![0u32, arg])
                .ptr::<()>();
            let new_reference = cast_cell_form(e, duplicate, RTTI_REFERENCE);
            if !new_reference.is_null() {
                let persists = persistent_flag(e, new_cell);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_5480, crate::cell_refs::refr_animation::set_ref_persists(e, crate::word_as(new_reference), crate::word_as(persists as u32)); words new_reference, persists as u32);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(new_cell), crate::word_as(new_reference), crate::word_as(0u32)); registers new_cell, new_reference, 0u32);
                e.vcall(new_reference.addr(), 0xc8, &args![1u32]);
            }
            node = list_next(e, node);
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0047_0470, crate::scene::containers::list_clear(e, crate::word_as(list)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0046_ffb0, crate::scene::containers::list_destruct(e, crate::word_as(list)));
    });
    new_cell.cast()
}

// Typed from 00543c50
pub fn cell_differs(e: &mut Engine, this: Ptr<TESObjectCELL>, other: Ptr) -> bool {
    let cell: Ptr = this.cast();
    let other_cell = cast_cell_form(e, other, RTTI_CELL);
    if other_cell.is_null() {
        return true;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other_cell)
        )
    ) != 0)
    {
        return true;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_3c30,
        crate::cell_refs::records::get_tes_object_cell_c_cell_flags(e, crate::word_as(this))
    ) as i8
        != engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_3c30,
            crate::cell_refs::records::get_tes_object_cell_c_cell_flags(
                e,
                crate::word_as(other_cell.cast::<()>())
            )
        ) as i8
    {
        return true;
    }
    let other_inheritance = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_7280,
        crate::animation::idle_save::sequence_map_of(e, crate::word_as(other_cell))
    )
    .addr();
    if e.get(this, TESObjectCELL::iLightingTemplateInheritanceFlags) != other_inheritance {
        return true;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8b40,
        crate::cell_refs::records::get_tes_object_cell_p_lighting_template(e, crate::word_as(this))
    ) != engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8b40,
        crate::cell_refs::records::get_tes_object_cell_p_lighting_template(
            e,
            crate::word_as(other_cell)
        )
    ) {
        return true;
    }
    let this_height = e.get(this, TESObjectCELL::fWaterHeight);
    let other_height = e
        .mem
        .f32(other_cell.addr() + TESObjectCELL::fWaterHeight.off);
    if this_height != other_height {
        return true;
    }
    let (accessor, size) = if is_interior(e, cell) {
        (CELL_INTERIOR_DATA, 0x2cu32)
    } else {
        (CELL_EXTERIOR_DATA, 0xcu32)
    };
    let mine = e.call(accessor, &args![this]).u32();
    let theirs = e.call(accessor, &args![other_cell]).u32();
    if mine != 0 && theirs != 0 {
        let order = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_4835,
            crate::crt::mem::memcmp(
                e,
                crate::word_as(mine),
                crate::word_as(theirs),
                crate::word_as(size)
            )
        ))
        .u32();
        if order != 0 {
            return true;
        }
    }
    let other_list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(other_cell))
    ))
    .ptr::<()>();
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    ))
    .ptr::<()>();
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_27e0,
        crate::extra_data::copy::compare_list(e, crate::word_as(list), crate::word_as(other_list))
    ) {
        return true;
    }
    e.vcall(
        this.addr() + WATER_NOISE_TEXTURE_OFFSET,
        0xc,
        &args![other_cell.addr() + WATER_NOISE_TEXTURE_OFFSET],
    )
    .bool()
}

// Typed from 00543f50
pub fn build_group_header(e: &mut Engine, this: Ptr<TESObjectCELL>, out: Ptr, parent: Ptr) {
    let cell: Ptr = this.cast();
    if out.is_null() {
        return;
    }
    e.mem.set_u32(out.addr(), 0);
    if !is_interior(e, cell) {
        if parent.is_null() {
            return;
        }
        let label = e.mem.u32(parent.addr() + 8);
        match e.mem.u32(parent.addr() + 0xc) {
            0 => {
                if label == e.global::<u32>(EXTERIOR_PARENT_LABEL) {
                    let world = world_space(e, cell);
                    let id = form_id(e, world);
                    write_group_header(e, out, 1, id);
                }
            }
            1 => {
                let world = world_space(e, cell);
                if label == form_id(e, world) && !persistent_flag(e, cell) {
                    let key = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_41b0,
                        crate::cell_refs::cell_state::cell_block_key(e, this)
                    );
                    write_group_header(e, out, 4, key);
                }
            }
            4 if label
                == typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_41b0,
                    crate::cell_refs::cell_state::cell_block_key(e, this)
                )
                && !persistent_flag(e, cell) =>
            {
                let key = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_4210,
                    crate::cell_refs::cell_state::cell_sub_block_key(e, this)
                );
                write_group_header(e, out, 5, key);
            }
            _ => {}
        }
    } else if parent.is_null() {
        let label = e.global::<u32>(INTERIOR_PARENT_LABEL);
        write_group_header(e, out, 0, label);
    } else {
        let label = e.mem.u32(parent.addr() + 8);
        match e.mem.u32(parent.addr() + 0xc) {
            0 if label == e.global::<u32>(INTERIOR_PARENT_LABEL) => {
                let key = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_41b0,
                    crate::cell_refs::cell_state::cell_block_key(e, this)
                );
                write_group_header(e, out, 2, key);
            }
            2 if label
                == typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_41b0,
                    crate::cell_refs::cell_state::cell_block_key(e, this)
                ) =>
            {
                let key = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_4210,
                    crate::cell_refs::cell_state::cell_sub_block_key(e, this)
                );
                write_group_header(e, out, 3, key);
            }
            _ => {}
        }
    }
}

// Typed from 005441b0
pub fn cell_block_key(e: &mut Engine, this: Ptr<TESObjectCELL>) -> u32 {
    let cell: Ptr = this.cast();
    if !is_interior(e, cell) {
        let y = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c60,
            crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
        );
        let x = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c30,
            crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_4280,
            crate::cell_refs::cell_state::tes_object_cell_calc_ext_group_block_key(e, x, y)
        )
    } else {
        (form_id(e, cell) & 0x00ff_ffff) % 10
    }
}

// Typed from 00544210
pub fn cell_sub_block_key(e: &mut Engine, this: Ptr<TESObjectCELL>) -> u32 {
    let cell: Ptr = this.cast();
    if !is_interior(e, cell) {
        let y = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c60,
            crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
        );
        let x = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c30,
            crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_42c0,
            crate::cell_refs::cell_state::tes_object_cell_calc_ext_group_sub_block_key(e, x, y)
        )
    } else {
        ((form_id(e, cell) & 0x00ff_ffff) % 100) / 10
    }
}

// Typed from 00544280
pub fn tes_object_cell_calc_ext_group_block_key(e: &mut Engine, x: i32, y: i32) -> u32 {
    let (block_x, block_y): (u16, u16) = (crate::word_as(x >> 5), crate::word_as(y >> 5));
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(block_x as u32), crate::word_as(block_y as u32)); words block_x as u32, block_y as u32)
}

// Typed from 005442c0
pub fn tes_object_cell_calc_ext_group_sub_block_key(e: &mut Engine, x: i32, y: i32) -> u32 {
    let (block_x, block_y): (u16, u16) = (crate::word_as(x >> 3), crate::word_as(y >> 3));
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(block_x as u32), crate::word_as(block_y as u32)); words block_x as u32, block_y as u32)
}

// Typed from 00544630
pub fn tes_object_cell_create_cell_data(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    let old = e.get(this, TESObjectCELL::pCellData);
    if !old.is_null() {
        is_interior(e, this.cast());
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(old))
        );
        e.set(this, TESObjectCELL::pCellData, Ptr::NULL);
    }
    let (size, construct) = if is_interior(e, this.cast()) {
        (InteriorData::SIZE, INTERIOR_DATA_CONSTRUCT)
    } else {
        (ExteriorData::SIZE, EXTERIOR_DATA_CONSTRUCT)
    };
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    ))
    .ptr::<()>();
    let data = if block.is_null() {
        Ptr::NULL
    } else if construct == INTERIOR_DATA_CONSTRUCT {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_6640,
            crate::forms::unplaced_a_005::lighting_zone::lighting_data_init(e, block)
        )
        .cast()
    } else {
        e.call(construct, &args![block]).ptr()
    };
    e.set(this, TESObjectCELL::pCellData, data);
}

// Typed from 00544ce0
pub fn sort_loaded_references(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    if loaded_data(e, this).is_null() {
        let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(LoadedCellData::SIZE))
        ))
        .ptr::<()>();
        let created = if block.is_null() {
            Ptr::NULL
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_4f60,
                crate::cell_refs::cell_state::construct_loaded_data(e, block.cast())
            )
            .cast()
        };
        e.set(this, TESObjectCELL::pLoadedData, created);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );

    e.with_stack(0xc, |e, frame| {
        let queue = frame;
        let held = frame.byte_add(8);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(queue))
        );

        let mut node = reference_list(e, this.cast());
        while !list_is_end(e, node) {
            let reference = list_item(e, node);
            e.mem.set_u32(held.addr(), reference.addr());
            node = list_next(e, node);
            if flag_20(e, reference)
                && !engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce10,
                    crate::extra_data::classes::flag_2_of_244(
                        e,
                        crate::word_as(e.global::<u32>(GAME_LOADER_POINTER))
                    )
                )
            {
                continue;
            }
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9f90,
                crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(
                    e,
                    crate::word_as(reference)
                )
            ) {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_5740,
                    crate::cell_refs::cell_state::register_marker_room(e, this, reference.cast())
                );
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_9ac0,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_a(
                        e,
                        crate::word_as(reference)
                    )
                ))
                .u32()
                    != 0
                {
                    crate::forms::unplaced_a_005::prepend(e, queue, held);
                }
            } else {
                let loaded = loaded_data(e, this);
                if !e.vcall(reference.addr(), 0x100, &[]).bool()
                    && (engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_56d0,
                        crate::cell_refs::refr_animation::has_script_or_inventory(
                            e,
                            crate::word_as(reference)
                        )
                    ) != 0)
                {
                    let scripted = loaded_part(loaded, LoadedCellData::ScriptedRefs);
                    crate::forms::unplaced_a_005::prepend(e, scripted, held);
                }
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_a250,
                    crate::cell_refs::reference_streams::tes_object_refr_is_activating_children(
                        e,
                        crate::word_as(reference)
                    )
                ))
                .bool()
                {
                    let activating = loaded_part(loaded, LoadedCellData::ActivatingRefs);
                    crate::forms::unplaced_a_005::prepend(e, activating, held);
                }
            }
        }
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_1ae0,
            crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
        );

        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, queue)) {
            let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, queue));
            let reference = Ptr::<()>::new(e.mem.u32(address));
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(queue))
            );
            let owner = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9ac0,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_a(
                    e,
                    crate::word_as(reference)
                )
            ))
            .ptr();
            let reference_node = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_5960,
                crate::cell_refs::cell_state::register_loaded_marker(e, this, reference.cast())
            );
            let owner_node = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_5960,
                crate::cell_refs::cell_state::register_loaded_marker(e, this, owner)
            );
            if reference_node != owner_node {
                e.vcall(owner_node.addr(), 0xdc, &args![reference_node, 1u32]);
            }
        }

        let world = world_space(e, this.cast());
        if !world.is_null() {
            let mut node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_7870,
                crate::cell_refs::world_terrain::overlapping_multibounds(
                    e,
                    crate::word_as(world),
                    crate::word_as(this)
                )
            ))
            .ptr();
            while !list_is_end(e, node) {
                let reference = list_item(e, node);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_5740,
                    crate::cell_refs::cell_state::register_marker_room(e, this, reference.cast())
                );
                node = list_next(e, node);
            }
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(queue))
        );
    });
}

// Typed from 00544f60
pub fn construct_loaded_data(e: &mut Engine, this: Ptr<LoadedCellData>) -> Ptr<LoadedCellData> {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(this), engine_core::Ptr::new(0))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(loaded_part(this, LoadedCellData::LargeAnimatedRefs))
        )
    );
    const MAP_BUCKETS: u32 = 0x25;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8d40,
        crate::cell_refs::lifecycle::tesobjectcell_construct_3(
            e,
            loaded_part(this, LoadedCellData::AnimatedRefMap),
            MAP_BUCKETS
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8d70,
        crate::cell_refs::lifecycle::tesobjectcell_construct_4(
            e,
            loaded_part(this, LoadedCellData::EmittanceSourceRefMap),
            MAP_BUCKETS
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8d40,
        crate::cell_refs::lifecycle::tesobjectcell_construct_3(
            e,
            loaded_part(this, LoadedCellData::EmittanceLightRefMap),
            MAP_BUCKETS
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8da0,
        crate::cell_refs::lifecycle::tesobjectcell_construct_5(
            e,
            loaded_part(this, LoadedCellData::MultiboundRefMap),
            MAP_BUCKETS
        )
    );
    for list in [
        LoadedCellData::ScriptedRefs,
        LoadedCellData::ActivatingRefs,
        LoadedCellData::WaterRefs,
    ] {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(loaded_part(this, list)))
        );
    }
    this
}

// Typed from 00545030
pub fn clear_loaded_data(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    let loaded = loaded_data(e, this);
    if loaded.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(loaded_part(loaded, LoadedCellData::ScriptedRefs))
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(loaded_part(loaded, LoadedCellData::ActivatingRefs))
        )
    );
    let map = loaded_part(loaded, LoadedCellData::MultiboundRefMap);

    e.with_stack(0xc, |e, frame| {
        let position = frame;
        let key = frame.byte_add(4);
        let slot = frame.byte_add(8);
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position.addr(), first);
        while e.mem.u32(position.addr()) != 0 {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(slot),
                    engine_core::Ptr::new(0)
                )
            );
            e.mem.set_u32(key.addr(), 0);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0055_9120,
                crate::pathing::obstacle_containers::reference_map_get_next(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(slot)
                )
            );
            let reference = e.mem.u32(key.addr());
            if reference != 0 && !slot_get(e, slot).is_null() {
                let node = slot_get(e, slot);
                let owner = engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0066_29f0,
                    crate::multibound::getters::multibound_of(e, crate::word_as(node))
                );
                if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, owner)) == 2 {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_9990, crate::cell_refs::reference_streams::tesobjectrefr_invoke_extra_set_multi_bound(e, crate::word_as(reference)));
                }
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(slot))
            );
        }
    });
    if !slot_get(e, loaded.cast()).is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5c10,
            crate::cell_refs::components::tesobjectcell_call_member_global_table_entry(
                e,
                crate::word_as(this)
            )
        );
        let node = slot_get(e, loaded.cast());
        let owner = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
        ))
        .ptr::<()>();
        if !owner.is_null() {
            let node = slot_get(e, loaded.cast());
            e.vcall(owner.addr(), 0xe8, &args![node]);
        }
    }
    let loaded = loaded_data(e, this);
    if !loaded.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_51d0,
            crate::cell_refs::destroy::tesobjectcell_scalar_deleting_destructor_3(
                e,
                crate::word_as(loaded),
                1u32
            )
        );
    }
    e.set(this, TESObjectCELL::pLoadedData, Ptr::NULL);
}

// Typed from 00545200
pub fn destroy_loaded_members(e: &mut Engine, this: Ptr<LoadedCellData>) {
    for list in [
        LoadedCellData::WaterRefs,
        LoadedCellData::ActivatingRefs,
        LoadedCellData::ScriptedRefs,
    ] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(loaded_part(this, list)))
        );
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_91d0,
        crate::cell_refs::components::tesobjectcell_destruct_5(
            e,
            loaded_part(this, LoadedCellData::MultiboundRefMap)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8f20,
        crate::cell_refs::components::tesobjectcell_destruct_3(
            e,
            loaded_part(this, LoadedCellData::EmittanceLightRefMap)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9020,
        crate::cell_refs::components::tesobjectcell_destruct_4(
            e,
            loaded_part(this, LoadedCellData::EmittanceSourceRefMap)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8f20,
        crate::cell_refs::components::tesobjectcell_destruct_3(
            e,
            loaded_part(this, LoadedCellData::AnimatedRefMap)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(loaded_part(this, LoadedCellData::LargeAnimatedRefs))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this))
    );
}

// Typed from 005452c0
pub fn map_emittance_references(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) {
    let loaded = loaded_data(e, this);
    if loaded.is_null() || reference.is_null() {
        return;
    }
    if e.vcall(reference.addr(), 0x1d0, &[]).u32() == 0 {
        return;
    }
    let node = e.vcall(reference.addr(), 0x1d0, &[]).ptr::<()>();
    let value = e.vcall(node.addr(), 0xc, &[]).u32();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(loaded_part(loaded, LoadedCellData::AnimatedRefMap)),
            crate::word_as(reference),
            crate::word_as(value)
        )
    );
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let bound_size = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_ebf0, crate::forms::object::bound_size(e, crate::word_as(form)); registers form).f64();
    let limit: f64 = e.global(LARGE_BOUND_SIZE);
    if bound_size > limit {
        let list = loaded_part(loaded, LoadedCellData::LargeAnimatedRefs);
        list_operation(e, LIST_PUSH_FRONT, list, reference.cast());
    }
}

// Typed from 00545360
pub fn tes_object_cell_remove_emittance_ref(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
) {
    let loaded = loaded_data(e, this);
    if loaded.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(
            e,
            crate::word_as(loaded_part(loaded, LoadedCellData::AnimatedRefMap)),
            crate::word_as(reference)
        )
    );
    let list = loaded_part(loaded, LoadedCellData::LargeAnimatedRefs);
    list_operation(e, LIST_REMOVE_ITEM, list, reference.cast());
}

// Typed from 005455c0
pub fn tes_object_cell_add_activating_ref(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
) {
    let loaded = loaded_data(e, this);
    if loaded.is_null() {
        return;
    }
    let list = loaded_part(loaded, LoadedCellData::ActivatingRefs);
    let mut node = list;
    let mut previous = Ptr::<()>::NULL;
    while !list_is_end(e, node) {
        if list_item(e, node).addr() == reference.addr() {
            return;
        }
        previous = node;
        node = list_next(e, node);
    }
    e.vcall(reference.addr(), 0x48, &args![0x0400_0000u32]);
    if previous.is_null() {
        list_operation(e, LIST_PUSH_FRONT, list, reference.cast());
    } else {
        list_operation(e, LIST_INSERT_AFTER, previous, reference.cast());
    }
}

// Typed from 00545670
pub fn remove_activating_reference(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) {
    let loaded = loaded_data(e, this);
    if !loaded.is_null() {
        let list = loaded_part(loaded, LoadedCellData::ActivatingRefs);
        list_operation(e, LIST_REMOVE_ITEM, list, reference.cast());
    }
    e.vcall(reference.addr(), 0x4c, &args![0x0400_0000u32]);
}

// Typed from 00545740
pub fn register_marker_room(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) -> Ptr {
    let loaded = loaded_data(e, this);
    if loaded.is_null()
        || reference.is_null()
        || !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f90,
            crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(
                e,
                crate::word_as(reference)
            )
        )
    {
        return Ptr::NULL;
    }
    let extra_list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let mut room = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0ed0,
        crate::extra_data::rooms::room(e, crate::word_as(extra_list))
    ))
    .ptr::<()>();
    let multi_bound: Ptr;
    if room.is_null() {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if form == e.global::<u32>(MARKER_FORM_SECOND) {
            room = e
                .call(REFERENCE_GET_MULTI_BOUND_ROOM, &args![reference])
                .ptr();
            if room.is_null() {
                return Ptr::NULL;
            }
            multi_bound = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(room))
            ))
            .ptr();
        } else {
            let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0xb4u32)
            ))
            .ptr::<()>();
            room = if block.is_null() {
                Ptr::NULL
            } else {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x00c4_6970,
                    crate::multibound::node::construct(e, crate::word_as(block))
                ))
                .ptr()
            };
            multi_bound = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9920,
                crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound(
                    e,
                    crate::word_as(reference)
                )
            ))
            .ptr();
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0043_9920,
                crate::facegen::ninode::set_animation_data(
                    e,
                    crate::word_as(room),
                    crate::word_as(multi_bound)
                )
            );
        }
    } else {
        multi_bound = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(room))
        ))
        .ptr();
    }
    let mut primitive = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(multi_bound))
    ))
    .ptr::<()>();
    if primitive.is_null() {
        let extra_list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        let shape = e
            .call(EXTRA_DATA_GET_PRIMITIVE, &args![extra_list])
            .ptr::<()>();
        if !shape.is_null() {
            let rotation = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0830,
                crate::extra_data::objects::angles_of(e, crate::word_as(reference))
            );

            primitive = e.with_stack(12, |e, copy| {
                for word in 0..3 {
                    let value = e.mem.u32(rotation + 4 * word);
                    e.mem.set_u32(copy.addr() + 4 * word, value);
                }
                e.vcall(shape.addr(), 0x14, &args![copy]).ptr()
            });
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_ddc0,
                crate::cell_refs::components::ni_pointer_call_member_offset(
                    e,
                    crate::word_as(multi_bound),
                    crate::word_as(primitive)
                )
            );
        }
    }
    if !primitive.is_null() {
        let transform = e.vcall(reference.addr(), 0x1f4, &[]).u32();
        e.vcall(primitive.addr(), 0xb8, &args![transform]);
        if e.vcall(primitive.addr(), 0x8c, &[]).u32() == 2 {
            e.with_stack(0x24, |e, matrix| {
                let orientation = e
                    .call(REFERENCE_GET_ORIENTATION, &args![reference, matrix])
                    .u32();
                engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_96b0,
                    crate::multibound::getters::set_axes(
                        e,
                        crate::word_as(primitive),
                        crate::word_as(orientation)
                    )
                );
            });
        }
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0043_9920,
            crate::facegen::ninode::set_animation_data(
                e,
                crate::word_as(room),
                crate::word_as(multi_bound)
            )
        );

        e.with_stack(4, |e, pointer| {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(pointer),
                    crate::word_as(room)
                )
            );
            let value = e.mem.u32(pointer.addr());
            let map = loaded_part(loaded, LoadedCellData::MultiboundRefMap);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_6920,
                crate::pathing::obstacle_maps::reference_map_set_at(
                    e,
                    crate::word_as(map),
                    crate::word_as(reference),
                    crate::word_as(value)
                )
            );
        });
    }
    e.vcall(room.addr(), 0xbc, &[]);
    room
}

// Typed from 00545960
pub fn register_loaded_marker(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) -> Ptr {
    let loaded = loaded_data(e, this);
    if loaded.is_null()
        || reference.is_null()
        || !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f90,
            crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(
                e,
                crate::word_as(reference)
            )
        )
    {
        return Ptr::NULL;
    }
    e.with_stack(4, |e, slot| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(slot),
                engine_core::Ptr::new(0)
            )
        );
        let map = loaded_part(loaded, LoadedCellData::MultiboundRefMap);
        let found = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_62d0,
            crate::pathing::ni_pointer_map::map_get(
                e,
                crate::word_as(map),
                crate::word_as(reference),
                crate::word_as(slot)
            )
        );
        if !found || slot_get(e, slot).is_null() {
            let built = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_5740,
                crate::cell_refs::cell_state::register_marker_room(e, this, reference)
            );
            slot_assign(e, slot, built);
        }
        let result = slot_get(e, slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(slot))
        );
        result
    })
}

// Typed from 00545a30
pub fn tes_object_cell_attach_multi_bound_nodes(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_6fc0,
        crate::multibound::getters::cell_child(e, crate::word_as(this), 7u32)
    ))
    .ptr::<()>();
    if parent.is_null() || loaded_data(e, this).is_null() {
        return;
    }

    e.with_stack(0xc, |e, frame| {
        let position = frame;
        let key = frame.byte_add(4);
        let slot = frame.byte_add(8);
        let loaded = loaded_data(e, this);
        let map = loaded_part(loaded, LoadedCellData::MultiboundRefMap);
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position.addr(), first);
        while e.mem.u32(position.addr()) != 0 {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(slot),
                    engine_core::Ptr::new(0)
                )
            );
            e.mem.set_u32(key.addr(), 0);
            let loaded = loaded_data(e, this);
            let map = loaded_part(loaded, LoadedCellData::MultiboundRefMap);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0055_9120,
                crate::pathing::obstacle_containers::reference_map_get_next(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(slot)
                )
            );
            if !slot_get(e, slot).is_null() {
                let node = slot_get(e, slot);
                if engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
                ) == 0
                {
                    let node = slot_get(e, slot);
                    attach_child(e, parent, node);
                }
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(slot))
            );
        }
    });
}

// Typed from 00545cf0
pub fn tes_object_cell_load_3d(e: &mut Engine, this: Ptr<TESObjectCELL>) -> Ptr {
    let scope = Ptr::<()>::new(e.mem.alloc(4));
    engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), 0x1au32, 1u8, crate::word_as(SOURCE_FILE), 0xd84u32); words scope, 0x1au32, 1u32, SOURCE_FILE, 0xd84u32);
    let mut root = Ptr::new(typed_call!(
        crate::multibound::FAMILY,
        0x0054_5cb0,
        crate::multibound::getters::cell_3d(e, this.cast())
    ));
    if root.is_null() {
        e.call(CELL_SET_STATE, &args![this, 2u32]);
        e.set(this, TESObjectCELL::bCellDetached, false);
        root = new_ni_node(e);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(root),
                crate::word_as(ZERO_VECTOR)
            )
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(root), crate::word_as(IDENTITY_MATRIX)); registers root, IDENTITY_MATRIX);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0054_67c0, crate::dispatch::forward::tesobjectcell_forward_node_set_flag_bits(e, crate::word_as(root), true); words root, true);
        {
            let parameters = args![root, 1];
            e.inline_helper().call(0x0054_6780, &parameters);
        };

        let node = new_ni_node(e);
        prepare_node(e, node);
        let flag = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_68f0,
            crate::cell_refs::cell_state::cell_static_flag(e, 0)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(flag)); words node, flag);
        attach_child(e, root, node);

        let parent = new_ni_node(e);
        prepare_node(e, parent);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0054_68b0, crate::dispatch::forward::tesobjectcell_forward_node_set_flag_bits_2(e, crate::word_as(parent), true); words parent, true);
        let flag = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_68f0,
            crate::cell_refs::cell_state::cell_static_flag(e, 1)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(parent), crate::word_as(flag)); words parent, flag);
        attach_child(e, root, parent);

        for (index, slot) in [
            (9u8, TESObjectCELL::spLightMarkerNode),
            (0xa, TESObjectCELL::spSoundMarkerNode),
        ] {
            let node = new_ni_node(e);
            prepare_node(e, node);
            let flag = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_68f0,
                crate::cell_refs::cell_state::cell_static_flag(e, index)
            );
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(flag)); words node, flag);
            attach_child(e, parent, node);
            slot_assign(e, this.byte_add(slot.off), node);
        }

        let multi_bound_parent = new_ni_node(e);
        prepare_node(e, multi_bound_parent);
        let flag = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_68f0,
            crate::cell_refs::cell_state::cell_static_flag(e, 2)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(multi_bound_parent), crate::word_as(flag)); words multi_bound_parent, flag);
        attach_child(e, root, multi_bound_parent);
        for _ in 0..4 {
            let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0xb4u32)
            ))
            .ptr::<()>();
            let node = if block.is_null() {
                Ptr::NULL
            } else {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x00c4_6970,
                    crate::multibound::node::construct(e, crate::word_as(block))
                ))
                .ptr::<()>()
            };
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_68d0,
                crate::cell_refs::fields::tesobjectcell_write_u32_at_b0(
                    e,
                    crate::word_as(node),
                    1u32
                )
            );
            let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x10u32)
            ))
            .ptr::<()>();
            let bound = if block.is_null() {
                Ptr::NULL
            } else {
                engine_core::typed_call!(crate::multibound::FAMILY, 0x00c3_5e00, crate::multibound::bsmultibound::bs_multi_bound_bs_multi_bound(e,crate::word_as(block)); registers block).ptr::<()>()
            };
            let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x24u32)
            ))
            .ptr::<()>();
            let shape = if block.is_null() {
                Ptr::NULL
            } else {
                engine_core::typed_call!(crate::multibound::FAMILY, 0x00c3_7ec0, crate::multibound::bsmultiboundaabb::bs_multi_bound_aabb_bs_multi_bound_aabb(e,crate::word_as(block)); registers block)
                    .ptr::<()>()
            };
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_ddc0,
                crate::cell_refs::components::ni_pointer_call_member_offset(
                    e,
                    crate::word_as(bound),
                    crate::word_as(shape)
                )
            );
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0043_9920,
                crate::facegen::ninode::set_animation_data(
                    e,
                    crate::word_as(node),
                    crate::word_as(bound)
                )
            );
            attach_child(e, multi_bound_parent, node);
        }

        let node = new_ni_node(e);
        prepare_node(e, node);
        let flag = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_68f0,
            crate::cell_refs::cell_state::cell_static_flag(e, 3)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(flag)); words node, flag);
        attach_child(e, root, node);
        let node = new_ni_node(e);
        prepare_node(e, node);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), 0u8); words node, 0u32);
        attach_child(e, root, node);
        for (index, times) in [(5u8, 1), (6, 1), (7, 2), (8, 2)] {
            let node = new_ni_node(e);
            prepare_node(e, node);
            let flag = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_68f0,
                crate::cell_refs::cell_state::cell_static_flag(e, index)
            );
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(flag)); words node, flag);
            for _ in 0..times {
                attach_child(e, root, node);
            }
        }

        e.with_stack(12, |e, update| {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), 0.0f32, 0u8, 0u8); words update, 0.0f32, 0u32, 0u32);
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(root), crate::word_as(update)));
        });
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_4ce0,
            crate::cell_refs::cell_state::sort_loaded_references(e, this)
        );
        let loaded = loaded_data(e, this);
        slot_assign(e, loaded.cast(), root);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5a30,
            crate::cell_refs::cell_state::tes_object_cell_attach_multi_bound_nodes(e, this)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_2dc0,
            crate::cell_refs::cell_state::build_interior_world(e, crate::word_as(this))
        );
        let loader: u32 = e.global(GAME_LOADER_POINTER);
        if !engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loader))
        ) {
            let previous = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_23f0,
                crate::forms::inventory_updates::tesdatahandler_clear(
                    e,
                    crate::word_as(loader),
                    crate::word_as(0u32)
                )
            ; words loader, 0u32))
            .u8();
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_9b10,
                crate::save::game::bgssaveloadgame_load_cell(
                    e,
                    crate::word_as(loader),
                    crate::word_as(this)
                )
            );
            if !e
                .call(0x0054_6950, &engine_core::args![Ptr::<()>::new(loader)])
                .bool()
            {
                e.call(LOADER_AFTER_LOAD, &args![loader, 0u32]);
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_23f0,
                crate::forms::inventory_updates::tesdatahandler_clear(
                    e,
                    crate::word_as(loader),
                    crate::word_as(previous)
                )
            ; words loader, previous);
        }
        e.call(CELL_SET_STATE, &args![this, 3u32]);
    }
    let graph: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_5b30,
        crate::cell_refs::components::tesobjectcell_query_node_allocate(e, crate::word_as(this))
    ))
    .ptr();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6930,
        crate::cell_refs::operations::tesobjectcell_address_of_offset(e, crate::word_as(graph))
    ))
    .ptr::<()>()
    .is_null()
    {
        let geometry = new_ni_node(e);
        e.with_stack(4, |e, name| {
            let name = e
                .call(FIXED_STRING_CONSTRUCT, &args![name, PORTAL_GEOMETRY_NAME])
                .ptr::<()>();
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(geometry), crate::word_as(name)); registers geometry, name);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81b0,
                crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
            );
        });
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6910,
            crate::cell_refs::components::tesobjectcell_call_member_offset(
                e,
                crate::word_as(graph),
                crate::word_as(geometry)
            )
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(scope))
    );
    e.mem.free(scope.addr());
    root
}

// Typed from 005468f0
pub fn cell_static_flag(e: &mut Engine, index: u8) -> bool {
    let word: u32 = e.global(STATIC_FLAG);
    (1u32 << (index & 0x1f)) & word != 0
}

// Typed from 00547250
pub fn water_height_at_position(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    position: Ptr,
    height: Ptr,
) -> bool {
    if is_interior(e, this.cast())
        && !engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0045_18e0,
            crate::scene::frame::cell_has_water(e, crate::word_as(this))
        )
    {
        let lowest: f32 = e.global(LOWEST_FLOAT);
        e.mem.set_f32(height.addr(), lowest);
        return false;
    }
    let water = {
        let parameters = args![this];
        e.inline_helper().call(0x0054_71e0, &parameters).f32()
    };
    e.mem.set_f32(height.addr(), water);

    e.with_stack(0x30, |e, frame| {
        let local_position = frame;
        let first_buffer = frame.byte_add(0xc);
        let second_buffer = frame.byte_add(0x18);
        let rotation_copy = frame.byte_add(0x24);
        for word in 0..3 {
            let value = e.mem.u32(position.addr() + 4 * word);
            e.mem.set_u32(local_position.addr() + 4 * word, value);
        }
        let mut found = false;
        let loaded = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_58c0,
            crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(this))
        ))
        .ptr::<()>();
        if loaded.is_null() {
            return found;
        }
        let mut node = loaded.byte_add(LoadedCellData::WaterRefs.off);
        while !node.is_null() {
            if list_item(e, node).is_null() {
                break;
            }
            let reference = list_item(e, node);
            e.vcall(reference.addr(), 0x1d8, &args![first_buffer]);
            e.vcall(reference.addr(), 0x1dc, &args![second_buffer]);
            let rotation = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0830,
                crate::extra_data::objects::angles_of(e, crate::word_as(reference))
            );
            for word in 0..3 {
                let value = e.mem.u32(rotation + 4 * word);
                e.mem.set_u32(rotation_copy.addr() + 4 * word, value);
            }
            let node_3d = e.vcall(reference.addr(), 0x1d0, &[]).ptr::<()>();
            let holder = e.vcall(node_3d.addr(), 0xc, &[]).ptr::<()>();
            let child = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(holder), 0u32)
            ))
            .ptr::<()>();
            let shape = e.vcall(child.addr(), 0x14, &[]).ptr::<()>();
            if !shape.is_null() {
                let data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0066_29f0,
                    crate::multibound::getters::multibound_of(e, crate::word_as(shape))
                ))
                .ptr::<()>();
                let primitive = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b230,
                    crate::dispatch::scene::first_controller(e, crate::word_as(data))
                ))
                .ptr::<()>();
                for kind in [1u32, 2] {
                    if e.vcall(primitive.addr(), 0x8c, &[]).u32() == kind {
                        let part = engine_core::typed_call!(
                            crate::animation::FAMILY,
                            0x0048_d150,
                            crate::animation::transform::rotate_of(e, crate::word_as(primitive))
                        )
                        .addr();
                        let value = e.mem.u32(part + 8);
                        e.mem.set_u32(local_position.addr() + 8, value);
                    }
                }
                if e.vcall(shape.addr(), 0x108, &args![local_position]).bool() {
                    let result = e.vcall(reference.addr(), 0x1f4, &[]).u32();
                    let top = e.mem.f32(result + 8);
                    if e.mem.f32(height.addr()) < top {
                        e.mem.set_f32(height.addr(), top);
                    }
                    found = true;
                }
            }
            node = list_next(e, node);
        }
        found
    })
}

// Typed from 00552470
pub fn has_cell_world_flag(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, 0x0010_0000u32)
    )
}

// Typed from 00552790
pub fn tes_object_cell_update_morph_controllers_only(e: &mut Engine, node: Ptr) {
    if node.is_null() {
        return;
    }
    let controller = e
        .call(NODE_GET_CONTROLLER, &args![node, MORPH_CONTROLLER_TYPE])
        .ptr::<()>();
    if !controller.is_null() {
        let time: f32 = e.global(UPDATE_TIME);
        with_update_record(e, time, 1, 0, |e, record| {
            e.vcall(controller.addr(), 0x94, &args![record]);
        });
    }
    let children = e.vcall(node.addr(), 0x0c, &[]).ptr::<()>();
    if !children.is_null() {
        let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32();
        for index in 0..count {
            let child = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))
            ))
            .ptr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_2790,
                crate::cell_refs::cell_state::tes_object_cell_update_morph_controllers_only(
                    e, child
                )
            );
        }
    }
}

// Typed from 00552970
pub fn tes_object_cell_attach_to_world(e: &mut Engine, this: Ptr<TESObjectCELL>, parent: Ptr) {
    engine_core::hitch::one(engine_core::hitch::Count::CellsAttached);
    let _timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::CellAttachNs);
    with_scope_guard(e, 0x1a, 0x395d, |e| {
        let node = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5cf0,
            crate::cell_refs::cell_state::tes_object_cell_load_3d(e, crate::word_as(this))
        )
        .addr();
        e.call(LOADED_CELL_SET_STATE, &args![this, 5u32]);
        e.vcall(parent.addr(), 0xdc, &args![node, 1u32]);
        let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
        ))
        .ptr::<()>();
        if !world.is_null() {
            if !engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(this))
            ) {
                {
                    let parameters = args![this];
                    e.inline_helper().call(0x0055_35f0, &parameters);
                };
            }
            let suppressed = (engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_6c70,
                crate::game_update::readers::world_flag(e)
            ) != 0);
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_4380, crate::game_update::tes_helpers::set_world_toggle(e, crate::word_as(world), crate::word_as(!suppressed)); words world, !suppressed);
            let setting = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_4ae0,
                crate::cell_refs::tes::fn_00454ae0(e)
            );
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a640, crate::havok::world_queries::bhk_world_set_visual_debugger(e, crate::word_as(world), crate::word_as(setting)); registers world, setting);
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ba80,
            crate::cell_refs::reference_updates::tes_object_cell_attach_lights(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        ; words this, 1u32);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_77b0, crate::cell_refs::cell_state::tes_object_cell_process_addon_nodes_for_refs(e, crate::word_as(this), 1u8); words this, 1u32);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_b950,
            crate::cell_refs::reference_updates::tesobjectcell_invoke_data_handler_flag_4226_e0(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        ; words this, 1u32);
        let render = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_2ba0,
            crate::cell_refs::fields::tesobjectcell_read_render_singleton(e)
        );
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_2bb0,
            crate::cell_refs::fields::tesobjectcell_read_u8_at_210(
                e,
                crate::word_as(Ptr::<()>::new(render))
            )
        ) != 0
        {
            let render = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_2ba0,
                crate::cell_refs::fields::tesobjectcell_read_render_singleton(e)
            );
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_37a0, crate::pathing::navmeshrender::add_draw_only_nav_meshes(e, crate::word_as(render), crate::word_as(this), true); words render, this, 1u32);
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_7470,
            crate::cell_refs::cell_state::submit_reference_models(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_75d0,
            crate::cell_refs::cell_state::add_reference_obstacles(e, crate::word_as(this))
        );
        let obstacles = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_1170,
            crate::pathing::obstacle_manager::request_update_all(e, crate::word_as(obstacles))
        );
        let options = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f20,
            crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
        );
        let table = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        engine_core::typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_ddf0,
            crate::scene_node::lists::set_portal_graph(
                e,
                crate::word_as(table),
                crate::word_as(options)
            )
        );
        if engine_core::typed_call!(crate::culling::FAMILY, 0x00c5_b5d0, crate::culling::shared::always_render_count(e, crate::word_as(options)); registers options).u32() == 0 {
            let node_a = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_97a0, crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(this))).addr();
            engine_core::typed_call!(crate::multibound::FAMILY,0x00c5_b1c0,crate::multibound::portals::queue_attach(e,crate::word_as(options),crate::word_as(node_a)));
            let node_b = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_a050, crate::cell_refs::components::tesobjectcell_query(e, crate::word_as(this))).addr();
            engine_core::typed_call!(crate::multibound::FAMILY,0x00c5_b1c0,crate::multibound::portals::queue_attach(e,crate::word_as(options),crate::word_as(node_b)));
            let table = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
            let child = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_bc00, crate::multibound::getters::node_child(e, crate::word_as(table), 5u32));
            engine_core::typed_call!(crate::multibound::FAMILY,0x00c5_b1c0,crate::multibound::portals::queue_attach(e,crate::word_as(options),crate::word_as(child)));
        }
        let child = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_6fc0,
            crate::multibound::getters::cell_child(e, crate::word_as(this), 6u32)
        ))
        .ptr::<()>();
        let graph = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6930,
            crate::cell_refs::operations::tesobjectcell_address_of_offset(
                e,
                crate::word_as(options)
            )
        )
        .addr();
        e.vcall(child.addr(), 0xdc, &args![graph, 1u32]);
        let node = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_aa60,
            crate::cell_refs::components::tesobjectcell_query_argument_2(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c5_b9a0,
            crate::multibound::portals::add_unbound(
                e,
                crate::word_as(options),
                crate::word_as(node)
            )
        );
        let node = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_a050,
            crate::cell_refs::components::tesobjectcell_query(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c5_b9a0,
            crate::multibound::portals::add_unbound(
                e,
                crate::word_as(options),
                crate::word_as(node)
            )
        );
        let child = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_6fc0,
            crate::multibound::getters::cell_child(e, crate::word_as(this), 2u32)
        );
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c5_b9a0,
            crate::multibound::portals::add_unbound(
                e,
                crate::word_as(options),
                crate::word_as(child)
            )
        );
        let node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0052_4cf0,
            crate::dispatch::forward::tesobjectweap_forward(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c5_b9a0,
            crate::multibound::portals::add_unbound(
                e,
                crate::word_as(options),
                crate::word_as(node)
            )
        );
        e.set(this, TESObjectCELL::bCellDetached, false);
    });
}

// Typed from 00552bd0
pub fn tes_object_cell_detach(e: &mut Engine, this: Ptr<TESObjectCELL>, detach_havok: bool) {
    engine_core::hitch::one(engine_core::hitch::Count::CellsDetached);
    let _timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::CellDetachNs);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    let state = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_0fd0, crate::cell_refs::fields::tes_read_u8_at_26(e, crate::word_as(this)); registers this).u32();
    if state == 6 || state == 5 {
        e.call(LOADED_CELL_SET_STATE, &args![this, 4u32]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_7c40,
            crate::cell_refs::cell_state::prepare_cell_detach(e, crate::word_as(this))
        );
        let model_loader: u32 = e.global(MODEL_LOADER_SINGLETON);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_5670,
            crate::cell_refs::reference_queries::model_loader_cancel_references_for_cell(
                e,
                crate::word_as(model_loader),
                crate::word_as(this)
            )
        );
        let scene: u32 = e.global(SCENE_SINGLETON);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_2e50,
            crate::game_update::tes_cells::dirty_grid_string(e, crate::word_as(scene))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ba80,
            crate::cell_refs::reference_updates::tes_object_cell_attach_lights(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        ; words this, 0u32);
        let scene: u32 = e.global(SCENE_SINGLETON);
        if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(this))
        ) {
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_4c20,
                crate::game_update::tes_buffers::add_interior(
                    e,
                    crate::word_as(scene),
                    crate::word_as(this)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_5130,
                crate::game_update::tes_buffers::move_after_loaded(
                    e,
                    crate::word_as(scene),
                    crate::word_as(this)
                )
            );
        }
        if detach_havok {
            {
                let parameters = args![this];
                e.inline_helper().call(0x0055_3700, &parameters);
            };
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_77b0, crate::cell_refs::cell_state::tes_object_cell_process_addon_nodes_for_refs(e, crate::word_as(this), 0u8); words this, 0u32);
        let node = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5cf0,
            crate::cell_refs::cell_state::tes_object_cell_load_3d(e, crate::word_as(this))
        )
        .addr();
        let scene: u32 = e.global(SCENE_SINGLETON);
        let parent = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, scene))
            .into_ret()
            .ptr::<()>();
        e.vcall(parent.addr(), 0xe8, &args![node]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_74d0,
            crate::cell_refs::cell_state::update_terrain_references(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_76c0,
            crate::cell_refs::cell_state::remove_reference_obstacles(e, crate::word_as(this))
        );
        e.call(LOADED_CELL_SET_STATE, &args![this, 3u32]);
        e.set(this, TESObjectCELL::bCellDetached, true);
        let state_object: u32 = e.global(STATE_OBJECT_SINGLETON);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_2da0,
            crate::cell_refs::fields::tesobjectcell_read_u8_at_26(
                e,
                crate::word_as(Ptr::<()>::new(state_object))
            )
        ) == 0
        {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_af40, crate::cell_refs::components::tesobjectcell_invoke_cell_reference_list(e, crate::word_as(this), 1u8); words this, 1u32);
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6c70,
            crate::cell_refs::operations::tesobjectcell_invoke_detach_time_source(
                e,
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_b950,
            crate::cell_refs::reference_updates::tesobjectcell_invoke_data_handler_flag_4226_e0(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        ; words this, 0u32);
        let render = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_2ba0,
            crate::cell_refs::fields::tesobjectcell_read_render_singleton(e)
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_5bb0,
            crate::pathing::navmeshrender::remove_draw_only_nav_meshes(
                e,
                crate::word_as(render),
                crate::word_as(this)
            )
        );
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let loader_state: u32 = e.global(LOADER_STATE_SINGLETON);
        if engine_core::typed_call!(
            crate::save::FAMILY,
            0x0046_9860,
            crate::save::refs::is_created_id(
                e,
                crate::word_as(loader_state),
                crate::word_as(form_id)
            )
        ) {
            let loader: u32 = e.global(LOADER_SINGLETON);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_a7c0,
                crate::save::game::bgssaveloadgame_remove_changes(
                    e,
                    crate::word_as(loader),
                    crate::word_as(this)
                )
            );
        }
        let scene: u32 = e.global(SCENE_SINGLETON);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_2e50,
            crate::game_update::tes_cells::dirty_grid_string(e, crate::word_as(scene))
        );
        let options = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f20,
            crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
        );
        let node_c = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_aa60,
            crate::cell_refs::components::tesobjectcell_query_argument_2(e, crate::word_as(this))
        )
        .addr();
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c5_ba50,
            crate::multibound::portals::remove_unbound(
                e,
                crate::word_as(options),
                crate::word_as(node_c)
            )
        );
        let node_b = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_a050,
            crate::cell_refs::components::tesobjectcell_query(e, crate::word_as(this))
        )
        .addr();
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c5_ba50,
            crate::multibound::portals::remove_unbound(
                e,
                crate::word_as(options),
                crate::word_as(node_b)
            )
        );
        let child = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_6fc0,
            crate::multibound::getters::cell_child(e, crate::word_as(this), 2u32)
        );
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c5_ba50,
            crate::multibound::portals::remove_unbound(
                e,
                crate::word_as(options),
                crate::word_as(child)
            )
        );
        let node_d = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0052_4cf0,
            crate::dispatch::forward::tesobjectweap_forward(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c5_ba50,
            crate::multibound::portals::remove_unbound(
                e,
                crate::word_as(options),
                crate::word_as(node_d)
            )
        );
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
}

// Typed from 00552dc0
pub fn build_interior_world(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
    ))
    .ptr::<()>();
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(this))
    ) && world.is_null()
    {
        with_scope_guard(e, 0x10, 0x3a3f, |e| {
            e.with_stack(CINFO_SIZE, |e, cinfo| {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_81c0, crate::havok::world_queries::initialize_world_info(e, crate::word_as(cinfo)); registers cinfo);
                let gravity: f32 = e.global(GRAVITY_Z);
                e.with_stack(16, |e, vector| {
                    let vector = typed_call!(crate::cell_refs::FAMILY, 0x0055_32a0, crate::cell_refs::cell_state::create_vector(e, vector, 0.0, 0.0, gravity, 0.0));
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3f10, crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(cinfo.byte_add(0x10)), crate::word_as(vector)));
                });
                let size: f32 = e.global(BROAD_PHASE_SIZE);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0db0, crate::havok::world_shapes::initialize(e, crate::word_as(cinfo), crate::word_as(size)));
                e.mem.set_f32(cinfo.addr() + 0x54, 1.0);
                let raw = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_3300, crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0xa0u32));
                let world: Ptr = if raw == 0 {
                    Ptr::NULL
                } else {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_9010, crate::havok::world_queries::create_world(e, crate::word_as(raw), crate::word_as(cinfo)); registers raw, cinfo).ptr()
                };
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_33c0, crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(e, crate::word_as(world)));
                let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x24u32)).addr();
                let broad_phase = if block == 0 {
                    0
                } else {
                    engine_core::typed_call!(crate::env::FAMILY, 0x0062_d5c0, crate::env::trap::construct_trap_listener(e, crate::word_as(block))).addr()
                };
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_3480, crate::cell_refs::operations::tesobjectcell_update_holder_get_world(e, crate::word_as(world), crate::word_as(if broad_phase == 0 { 0 } else { broad_phase + 8 })));
                let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x28u32)).addr();
                let filter = if block == 0 {
                    0
                } else {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x0061_f460, crate::havok::unplaced_a_006::acoustic_space_listener_construct(e, crate::word_as(block)); registers block).u32()
                };
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_34f0, crate::cell_refs::operations::tesobjectcell_update_offset(e, crate::word_as(world), crate::word_as(filter)));
                if engine_core::typed_call!(crate::scene::FAMILY, 0x0045_18e0, crate::scene::frame::cell_has_water(e, crate::word_as(this))) {
                    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x40u32)).addr();
                    let water = if block == 0 {
                        0
                    } else {
                        let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_71e0, crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, crate::word_as(this)))).f32();
                        engine_core::typed_call!(crate::env::FAMILY,0x0062_e630,crate::env::water::construct_single_cell_listener(e,Ptr::new(block),height)).addr()
                    };
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a620, crate::havok::lifecycle::bhkworld_update_reference_owner_notify(e, crate::word_as(world), crate::word_as(water)));
                }
                let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3720, crate::game_update::tes_cells::collision_listener(e));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_3440, crate::cell_refs::operations::tesobjectcell_invoke_holder_get_world(e, crate::word_as(world), crate::word_as(setting)));
                let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x14u32)).addr();
                let listener = if block == 0 {
                    0
                } else {
                    typed_call!(crate::havok::FAMILY,0x0062_a460,crate::havok::ray_collector::construct_listener(e,crate::word_as(block))).addr()
                };
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005533f0, crate::cell_refs::reference_lifecycle::tesobjectcell_update_holder_get_world(e, crate::word_as(world), crate::word_as(listener)); registers world, listener);
                if e.global::<u32>(LISTENER_SINGLETON) == 0 {
                    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 8u32)).addr();
                    let singleton = if block == 0 {
                        0
                    } else {
                        typed_call!(crate::havok::FAMILY,0x0062_4150,crate::havok::collision_listener::construct_cell_listener(e,crate::word_as(block))).addr()
                    };
                    e.set_global(LISTENER_SINGLETON, singleton);
                }
                let held = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_1c80, crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(world)));
                let singleton: u32 = e.global(LISTENER_SINGLETON);
                engine_core::typed_call!(crate::havok::FAMILY, 0x0062_42a0, crate::havok::unplaced_a_006::fo_island_listener_attach(e, crate::word_as(singleton), crate::word_as(held)); registers singleton, held);
                e.with_stack(12, |e, center| {
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, center));
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_c030, crate::cell_refs::cell_updates::tes_object_cell_calc_ref_center_point(e, crate::word_as(this), crate::word_as(center)));
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8750, crate::havok::world_shapes::bhkworld_update_global(e, crate::word_as(world), crate::word_as(center)));
                });
                let setting = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_4ae0, crate::cell_refs::tes::fn_00454ae0(e));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a640, crate::havok::world_queries::bhk_world_set_visual_debugger(e, crate::word_as(world), crate::word_as(setting)); registers world, setting);
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_b8d0, crate::extra_data::cell_data::set_havok_world(e, crate::word_as(this.byte_add(EXTRA_LIST_OFFSET)), crate::word_as(world)));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_33c0, crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(e, crate::word_as(world)));
                e.vcall(world.addr(), 0xc4, &[]);
                let suppressed = (engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_6c70, crate::game_update::readers::world_flag(e)) != 0);
                engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_4380, crate::game_update::tes_helpers::set_world_toggle(e, crate::word_as(world), crate::word_as(!suppressed)); words world, !suppressed);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_3520, crate::cell_refs::operations::tesobjectcell_destruct(e, crate::word_as(cinfo)));
            });
        });
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b30,
        crate::cell_refs::tesland::fn_00537b30(e, crate::word_as(this))
    ) == 0
    {
        with_scope_guard(e, 0x10, 0x3a91, |e| {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x18u32)
            );
            let collision = if block == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_1d10,
                    crate::havok::cell_mopp::construct_cell_mopp(e, crate::word_as(block))
                )
                .addr()
            };
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_ba60,
                crate::extra_data::cell_data::set_cell_mopp(
                    e,
                    crate::word_as(this.byte_add(EXTRA_LIST_OFFSET)),
                    crate::word_as(collision)
                )
            );
        });
    }
}

// Typed from 005532a0
pub fn create_vector(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32, w: f32) -> Ptr {
    for (index, value) in (0u32..).zip([x, y, z, w]) {
        e.mem.set_f32(this.addr() + 4 * index, value);
    }
    this
}

// Typed from 00553320
pub fn allocate_aligned(e: &mut Engine, align: u8, size: u32) -> u32 {
    let manager = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    let total = (align as u32).wrapping_add(size);
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![manager, total])
        .u32();
    let misalignment: u8 = crate::word_as(u32::from(align.wrapping_sub(1)) & block);
    let distance = align.wrapping_sub(misalignment);
    let aligned = (distance as u32).wrapping_add(block);
    e.mem.set_u8(aligned.wrapping_sub(1), distance);
    aligned
}

// Typed from 00553d00
pub fn ray_test_children(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    loaded_object: Ptr,
    a: u32,
    b: u32,
    limit: f32,
    mask: i8,
) -> bool {
    let mut hit = false;
    if loaded_object.is_null() || mask == 0 {
        return false;
    }
    let low = mask & 0x08 != 0;
    let high = mask & 0x10 != 0;
    let tests = [
        (mask & 0x01 != 0, 0u32),
        (mask & 0x02 != 0, 1),
        (mask & 0x04 != 0, 2),
        (low, 3),
        (high, 4),
        (low || high, 7),
    ];
    for (enabled, index) in tests {
        if enabled {
            let child = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0045_6fc0,
                crate::multibound::getters::cell_child(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            );
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_2780,
                crate::forms::inventory_updates::globalfunc_test_pick_set_root(
                    e,
                    crate::word_as(loaded_object),
                    crate::word_as(a),
                    crate::word_as(b),
                    crate::word_as(limit),
                    crate::word_as(child),
                    crate::word_as(0u32)
                )
            ; words loaded_object, a, b, limit, child, 0u32))
            .bool()
            {
                hit = true;
            }
        }
    }
    hit
}

// Typed from 00553f70
pub fn add_vectors(e: &mut Engine, this: Ptr, other: Ptr) {
    let mut sum = [0f32; 4];
    for (index, slot) in (0u32..).zip(sum.iter_mut()) {
        let offset = 4 * index;
        *slot = e.mem.f32(this.addr() + offset) + e.mem.f32(other.addr() + offset);
    }
    for (index, value) in (0u32..).zip(sum) {
        e.mem.set_f32(this.addr() + 4 * index, value);
    }
}

// Typed from 00554010
pub fn build_exterior_world(e: &mut Engine, centre: Ptr) -> Ptr {
    with_scope_guard(e, 0x10, 0x3c1b, |e| {
        e.with_stack(CINFO_SIZE + 0x30, |e, block| {
            let cinfo = block;
            let position = block.byte_add(CINFO_SIZE);
            let extent = block.byte_add(CINFO_SIZE + 0x10);
            let limit = block.byte_add(CINFO_SIZE + 0x20);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_81c0, crate::havok::world_queries::initialize_world_info(e, crate::word_as(cinfo)); registers cinfo);
            let gravity: f32 = e.global(GRAVITY_Z);
            e.with_stack(16, |e, vector| {
                let vector = typed_call!(crate::cell_refs::FAMILY, 0x0055_32a0, crate::cell_refs::cell_state::create_vector(e, vector, 0.0, 0.0, gravity, 0.0));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3f10, crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(cinfo.byte_add(0x10)), crate::word_as(vector)));
            });
            let size: f32 = e.global(EXTERIOR_BROAD_PHASE_SIZE);
            let scaled = engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_3e90, crate::dispatch::math::havok_scale(e, crate::word_as(size)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0db0, crate::havok::world_shapes::initialize(e, crate::word_as(cinfo), crate::word_as(scaled)));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            for index in 0..3u32 {
                let value = e.mem.u32(centre.addr() + 4 * index);
                e.mem.set_u32(position.addr() + 4 * index, value);
            }
            e.mem.set_f32(position.addr() + 8, 0.0);
            e.mem.set_f32(cinfo.addr() + 0x54, 1.0);
            for (vector, constant) in [
                (extent, EXTERIOR_WORLD_EXTENT),
                (limit, EXTERIOR_WORLD_LIMIT),
            ] {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
                for index in 0..3u32 {
                    let value: f32 = e.global(constant);
                    let scaled = engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_3e90, crate::dispatch::math::havok_scale(e, crate::word_as(value)));
                    let component = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0056_0d30, crate::dispatch::math::lane(e, crate::word_as(vector), crate::word_as(index))).addr();
                    e.mem.set_f32(component, scaled);
                }
            }
            let raw = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_3300, crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0xd0u32));
            let world: Ptr = if raw == 0 {
                Ptr::NULL
            } else {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_9ff0, crate::havok::world_m::construct(e, crate::word_as(raw), crate::word_as(cinfo), crate::word_as(extent), crate::word_as(limit))))
                    .ptr()
            };
            let held = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_1c80, crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(world)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(held)));
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x14u32)).addr();
            let wind_listener = if block == 0 {
                0
            } else {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_4590, crate::cell_refs::lifecycle::tesobjectcell_construct_2(e, crate::word_as(Ptr::<()>::new(block)))).addr()
            };
            {let parameters=args![world, wind_listener]; e.inline_helper().call(0x0055_33f0,&parameters);};
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x24u32)).addr();
            let broad_phase = if block == 0 {
                0
            } else {
                engine_core::typed_call!(crate::env::FAMILY, 0x0062_d5c0, crate::env::trap::construct_trap_listener(e, crate::word_as(block))).addr()
            };
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_3480, crate::cell_refs::operations::tesobjectcell_update_holder_get_world(e, crate::word_as(world), crate::word_as(if broad_phase == 0 { 0 } else { broad_phase + 8 })));
            let water_listener = engine_core::typed_call!(crate::env::FAMILY, 0x0062_f3d0, crate::env::water::water_listener(e));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a620, crate::havok::lifecycle::bhkworld_update_reference_owner_notify(e, crate::word_as(world), crate::word_as(water_listener)));
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x28u32)).addr();
            let filter = if block == 0 {
                0
            } else {
                engine_core::typed_call!(crate::havok::FAMILY, 0x0061_f460, crate::havok::unplaced_a_006::acoustic_space_listener_construct(e, crate::word_as(block)); registers block).u32()
            };
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_34f0, crate::cell_refs::operations::tesobjectcell_update_offset(e, crate::word_as(world), crate::word_as(filter)));
            let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3720, crate::game_update::tes_cells::collision_listener(e));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_3440, crate::cell_refs::operations::tesobjectcell_invoke_holder_get_world(e, crate::word_as(world), crate::word_as(setting)));
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x14u32)).addr();
            let listener = if block == 0 {
                0
            } else {
                typed_call!(crate::havok::FAMILY,0x0062_a460,crate::havok::ray_collector::construct_listener(e,crate::word_as(block))).addr()
            };
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005533f0, crate::cell_refs::reference_lifecycle::tesobjectcell_update_holder_get_world(e, crate::word_as(world), crate::word_as(listener)); registers world, listener);
            if e.global::<u32>(LISTENER_SINGLETON) == 0 {
                let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 8u32)).addr();
                let singleton = if block == 0 {
                    0
                } else {
                    typed_call!(crate::havok::FAMILY,0x0062_4150,crate::havok::collision_listener::construct_cell_listener(e,crate::word_as(block))).addr()
                };
                e.set_global(LISTENER_SINGLETON, singleton);
            }
            let held = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_1c80, crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(world)));
            let singleton: u32 = e.global(LISTENER_SINGLETON);
            engine_core::typed_call!(crate::havok::FAMILY, 0x0062_42a0, crate::havok::unplaced_a_006::fo_island_listener_attach(e, crate::word_as(singleton), crate::word_as(held)); registers singleton, held);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8750, crate::havok::world_shapes::bhkworld_update_global(e, crate::word_as(world), crate::word_as(position)));
            let held = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_1c80, crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(world)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(held)));
            e.vcall(world.addr(), 0xc4, &[]);
            let suppressed = (engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_6c70, crate::game_update::readers::world_flag(e)) != 0);
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_4380, crate::game_update::tes_helpers::set_world_toggle(e, crate::word_as(world), crate::word_as(!suppressed)); words world, !suppressed);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a640, crate::havok::world_queries::bhk_world_set_visual_debugger(e, crate::word_as(world), crate::word_as(0u32)); registers world, 0u32);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_3520, crate::cell_refs::operations::tesobjectcell_destruct(e, crate::word_as(cinfo)));
            world
        })
    })
}

// Typed from 00554b90
pub fn cell_save_size(e: &mut Engine, this: Ptr<TESObjectCELL>, flags: u32) -> u16 {
    let mut size: u16 = 0;
    if flags & 0x4000_0000 != 0 {
        size = size.wrapping_add(4);
    }
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(flags))
    ));
    let base = size;
    let buffer: u32 = e.global(SAVE_GAME_POINTER);
    if engine_core::typed_call!(crate::forms::FAMILY, 0x00862110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(buffer)); registers buffer).bool() {
        size = size.wrapping_add(4).wrapping_add(2);
    }
    if flags & 2 != 0 {
        size = size.wrapping_add(1);
    }
    if flags & 0x8000_0000 != 0 {
        let seen = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0055_5bc0,
            crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(this))
        );
        size = size.wrapping_add(e.vcall(seen, SEEN_DATA_SIZE_SLOT, &args![0u32]).u16());
    }
    if flags & 4 != 0 {
        size = size.wrapping_add(1);
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(this.byte_add(0x18))
            )
        );
        size = size.wrapping_add(
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(name))
            ))
            .u16(),
        );
    }
    if flags & 8 != 0 {
        size = size.wrapping_add(4);
    }
    let holder = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_TRACE_HOLDER))
    );
    if e.mem.u8(holder) != 0 {
        let bytes = (size as u32).wrapping_sub(base as u32);
        report_saved_bytes(e, 0x0101_2cb0, 0x0101_2c78, bytes, 0x3d51);
    }
    size
}

// Typed from 00554d30
pub fn write_saved_cell(e: &mut Engine, this: Ptr<TESObjectCELL>, flags: u32) {
    e.with_stack(0x14, |e, locals| {
        let magic = locals;
        let length_slot = locals.byte_add(4);
        let flags_byte = locals.byte_add(8);
        let name_length = locals.byte_add(9);
        let owner_id = locals.byte_add(12);
        let detach_time = locals.byte_add(16);
        if flags & 0x4000_0000 != 0 {
            let time = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6af0,
                crate::cell_refs::methods::tes_object_cell_get_detach_time(e, crate::word_as(this))
            );
            e.mem.set_u32(detach_time.addr(), time);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(detach_time),
                    4u32
                )
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4c20,
            crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(flags))
        );
        e.mem.set_u16(length_slot.addr(), 0);
        let mut block_start = 0u32;
        let buffer: u32 = e.global(SAVE_GAME_POINTER);
        let mut start = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(buffer))
        );
        let holder = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_TRACE_HOLDER))
        );
        if e.mem.u8(holder) != 0 {
            let buffer: u32 = e.global(SAVE_GAME_POINTER);
            start = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(buffer))
            );
        }
        let buffer: u32 = e.global(SAVE_GAME_POINTER);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x00862110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(buffer)); registers buffer).bool() {
            e.mem.set_u32(magic.addr(), 0x424c_4f4b);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(magic),
                    4u32
                )
            );
            block_start = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(buffer))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(length_slot),
                    2u32
                )
            );
        }
        if flags & 2 != 0 {
            let packed = packed_cell_flags(e, this);
            e.mem.set_u8(flags_byte.addr(), packed);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(flags_byte),
                    1u32
                )
            );
        }
        if flags & 0x8000_0000 != 0 {
            let seen = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0055_5bc0,
                crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(this))
            );
            e.vcall(seen, SEEN_DATA_SAVE_GAME_SLOT, &args![0u32]);
        }
        if flags & 4 != 0 {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(this.byte_add(0x18))
                )
            );
            let length = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(name))
            ))
            .u8();
            e.mem.set_u8(name_length.addr(), length);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(name_length),
                    1u32
                )
            );
            if length != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4ce0,
                    crate::forms::tesform::save_game_data_old(
                        e,
                        crate::word_as(this),
                        crate::word_as(name),
                        crate::word_as(length)
                    )
                );
            }
        }
        if flags & 8 != 0 {
            let owner = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6a40,
                crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(this))
            );
            let mut id = 0;
            if owner != 0 {
                id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            }
            e.mem.set_u32(owner_id.addr(), id);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d20,
                crate::forms::tesform::save_numeric_id(
                    e,
                    crate::word_as(this),
                    crate::word_as(owner_id),
                    4u32
                )
            );
        }
        let holder = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_TRACE_HOLDER))
        );
        if e.mem.u8(holder) != 0 {
            let buffer: u32 = e.global(SAVE_GAME_POINTER);
            let position = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(buffer))
            );
            report_saved_bytes(
                e,
                0x0101_53a0,
                0x0101_536c,
                position.wrapping_sub(start),
                0x3d86,
            );
        }
        let buffer: u32 = e.global(SAVE_GAME_POINTER);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x00862110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(buffer)); registers buffer).bool() {
            let position = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(buffer))
            );
            if position > block_start.wrapping_add(0xffff) {
                e.call(
                    DEBUG_PRINT,
                    &args![0x0101_5318u32, SOURCE_FILE_NAME, 0x3d86u32],
                );
            }
            e.mem
                .set_u16(block_start, crate::word_as(position.wrapping_sub(block_start)));
        }
    });
}

// Typed from 00554fd0
pub fn read_saved_cell(e: &mut Engine, this: Ptr<TESObjectCELL>, flags: u32, extra: u32) {
    e.with_stack(0x120, |e, locals| {
        let time = locals;
        let magic = locals.byte_add(4);
        let length_slot = locals.byte_add(8);
        let flags_byte = locals.byte_add(12);
        let name_length = locals.byte_add(13);
        let owner_id = locals.byte_add(16);
        let name_buffer = locals.byte_add(0x14);
        let buffer: u32 = e.global(SAVE_GAME_POINTER);
        let version = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(buffer))
        );
        if version >= 0x5a && flags & 0x4000_0000 != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(time),
                    4u32
                )
            );
            let list = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_10d0,
                crate::forms::unplaced_members::member_28(e, crate::word_as(this))
            );
            let value = e.mem.u32(time.addr());
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_1850,
                crate::extra_data::followers::set_detach_time(
                    e,
                    crate::word_as(list),
                    crate::word_as(value)
                )
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4c50,
            crate::forms::tesform::load_game(
                e,
                crate::word_as(this),
                crate::word_as(flags),
                crate::word_as(extra)
            )
        );
        e.mem.set_u16(length_slot.addr(), 0);
        let mut block_start = 0u32;
        let buffer: u32 = e.global(SAVE_GAME_POINTER);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x00862110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(buffer)); registers buffer).bool() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(magic),
                    4u32
                )
            );
            if e.mem.u32(magic.addr()) != 0x424c_4f4b {
                let info = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(buffer))
                );
                let form = find_form_of(e, info);
                report_load_problem(e, (0x0101_5718, 0x0101_56a8), None, 0x3d9d, (info, form));
            }
            block_start = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(buffer))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(length_slot),
                    2u32
                )
            );
        }
        if flags & 2 != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(flags_byte),
                    1u32
                )
            );
            let packed = e.mem.u8(flags_byte.addr());
            unpack_cell_flags(e, this, packed);
        }
        if flags & 0x8000_0000 != 0 {
            let seen = seen_data_or_create(e, this);
            e.vcall(seen, SEEN_DATA_LOAD_GAME_SLOT, &args![0xffffu32]);
        }
        let buffer: u32 = e.global(SAVE_GAME_POINTER);
        let version = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(buffer))
        );
        if version < 0x5a && flags & 0x4000_0000 != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(time),
                    4u32
                )
            );
            let list = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_10d0,
                crate::forms::unplaced_members::member_28(e, crate::word_as(this))
            );
            let value = e.mem.u32(time.addr());
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_1850,
                crate::extra_data::followers::set_detach_time(
                    e,
                    crate::word_as(list),
                    crate::word_as(value)
                )
            );
        }
        if flags & 4 != 0 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(name_buffer),
                    crate::word_as(0u32),
                    0x104u32
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(name_length),
                    1u32
                )
            );
            let length = e.mem.u8(name_length.addr());
            if length != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4d00,
                    crate::forms::tesform::load_game_data_old(
                        e,
                        crate::word_as(this),
                        crate::word_as(name_buffer),
                        crate::word_as(length)
                    )
                );
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_9100,
                crate::forms::lifecycle::tessoundfile_set_sound_file(
                    e,
                    crate::word_as(this.byte_add(0x18)),
                    crate::word_as(name_buffer)
                )
            );
        }
        if flags & 8 != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d40,
                crate::forms::tesform::load_numeric_id(
                    e,
                    crate::word_as(this),
                    crate::word_as(owner_id),
                    4u32
                )
            );
            let id = e.mem.u32(owner_id.addr());
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6bf0,
                crate::cell_refs::methods::tesobjectcell_invoke_cell_extra_data_list(
                    e,
                    crate::word_as(this),
                    crate::word_as(id)
                )
            );
        }
        let buffer: u32 = e.global(SAVE_GAME_POINTER);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x00862110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(buffer)); registers buffer).bool() {
            let position = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(buffer))
            );
            let info = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(buffer))
            );
            let expected = (e.mem.u16(length_slot.addr()) as u32).wrapping_add(block_start);
            let form = find_form_of(e, info);
            if position > expected {
                report_load_problem(
                    e,
                    (0x0101_5588, 0x0101_54a0),
                    Some(position.wrapping_sub(expected)),
                    0x3dd5,
                    (info, form),
                );
            } else if position < expected {
                report_load_problem(
                    e,
                    (0x0101_5500, 0x0101_5440),
                    Some(expected.wrapping_sub(position)),
                    0x3dd5,
                    (info, form),
                );
            }
        }
    });
}

// Typed from 00555630
pub fn write_cell_buffer(e: &mut Engine, this: Ptr<TESObjectCELL>, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 2) {
        let packed = packed_cell_flags(e, this);
        e.with_stack(4, |e, local| {
            e.mem.set_u8(local.addr(), packed);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(local),
                    1u32,
                    0u32
                )
            );
        });
    }
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 0x8000_0000) {
        let seen = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0055_5bc0,
            crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(this))
        );
        e.vcall(seen, SEEN_DATA_SAVE_BUFFER_SLOT, &args![buffer]);
    }
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 4) {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(this.byte_add(0x18))
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e70,
            crate::save::savegame_buffer::save_string(
                e,
                crate::word_as(buffer),
                crate::word_as(name),
                0u32
            )
        );
    }
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 8) {
        let owner = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(owner), 0u32)
        );
    }
}

// Typed from 00555740
pub fn read_cell_buffer(e: &mut Engine, this: Ptr<TESObjectCELL>, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 2) {
        let packed = e.with_stack(4, |e, local| {
            e.mem.set_u8(local.addr(), 0);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(local),
                    1u32
                )
            );
            e.mem.u8(local.addr())
        });
        unpack_cell_flags(e, this, packed);
    }
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 0x8000_0000) {
        let seen = seen_data_or_create(e, this);
        e.vcall(seen, SEEN_DATA_LOAD_BUFFER_SLOT, &args![buffer]);
    }
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 4) {
        e.with_stack(0x10c, |e, name| {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_49a0,
                crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(name)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_9100,
                crate::forms::lifecycle::tessoundfile_set_sound_file(
                    e,
                    crate::word_as(this.byte_add(0x18)),
                    crate::word_as(name)
                )
            );
        });
    }
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 8) {
        let id = e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), 0);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(local)
                )
            );
            e.mem.u32(local.addr())
        });
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6bf0,
            crate::cell_refs::methods::tesobjectcell_invoke_cell_extra_data_list(
                e,
                crate::word_as(this),
                crate::word_as(id)
            )
        );
    }
}

// Typed from 005559d0
pub fn resolve_buffer_owner(e: &mut Engine, this: Ptr<TESObjectCELL>, buffer: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET, 8) {
        let owner = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(this))
        );
        if owner != 0 {
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(owner))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6bf0,
                crate::cell_refs::methods::tesobjectcell_invoke_cell_extra_data_list(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
        }
    }
}

// Typed from 00555a50
pub fn restore_cell_flags(e: &mut Engine, this: Ptr<TESObjectCELL>, buffer: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    e.set(this, TESObjectCELL::cCellGameFlags, 0);
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET_OTHER, 0x8000_0000) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0055_5be0,
            crate::forms::fallout_shared::clear_seen_data(e, crate::word_as(this))
        );
    }
    if buffer_has_flag(e, buffer, BUFFER_FLAGS_GET_OTHER, 0x4000_0000) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6b10,
            crate::cell_refs::reference_queries::tes_object_cell_set_detach_time(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ; words this, 0u32, 0u32);
    }
}

// Typed from 00556870
pub fn tes_object_cell_get_seen_value(e: &mut Engine, position: Ptr) -> i32 {
    let player: u32 = e.global(PLAYER_OBJECT);
    let cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    ))
    .ptr::<TESObjectCELL>();
    if cell.is_null() {
        return 0;
    }
    let mut count = 0;
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        seen_value_interior(e, cell, position, &mut count);
    } else {
        let world = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
        );
        if world != 0 {
            seen_value_exterior(e, world, position, &mut count);
        }
    }
    count
}

// Typed from 005570d0
pub fn visit_reference_owners(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    for_each_cell_reference_locked(e, this, |e, reference| {
        if reference.is_null()
            || engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0056_51e0,
                crate::forms::fallout_shared::form_flag_80000(e, crate::word_as(reference))
            )
        {
            return;
        }
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() != REFERENCE_FORM_TYPE {
            return;
        }
        if e.vcall(reference.addr(), REFERENCE_OWNER_SLOT, &[]).u32() != 0 {
            let owner = e.vcall(reference.addr(), REFERENCE_OWNER_SLOT, &[]).u32();
            let target = e.vcall(owner, OWNER_QUERY_SLOT, &[]).u32();
            e.vcall(target, OWNER_CALL_SLOT, &args![owner]);
        }
    });
}

// Typed from 005571a0
pub fn tes_object_cell_queue_references(e: &mut Engine, this: Ptr<TESObjectCELL>, check: u8) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    let scene: u32 = e.global(SCENE_SINGLETON);
    let priority = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8be0,
        crate::cell_refs::tes_p2::tes_get_cell_priority(
            e,
            Ptr::new(scene),
            crate::word_as(this),
            Ptr::NULL
        )
    );
    for first_pass in [true, false] {
        let first = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_04f0,
            crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
        )
        .addr();
        for_each_list_item(e, first, |e, reference| {
            if reference.is_null() {
                return;
            }
            let is_marker = |e: &mut Engine, reference: Ptr| {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                if base == e.global::<u32>(MARKER_FORM_SECOND) {
                    return true;
                }
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                base == e.global::<u32>(MARKER_FORM_FIRST)
            };
            if is_marker(e, reference) != first_pass {
                return;
            }
            let has_owner = e.vcall(reference.addr(), REFERENCE_OWNER_SLOT, &[]).u32() != 0;
            if !has_owner
                || engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0056_51e0,
                    crate::forms::fallout_shared::form_flag_80000(e, crate::word_as(reference))
                )
            {
                if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
                    || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
                {
                    return;
                }
                if check != 0
                    && !engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_b250,
                        crate::cell_refs::refr_members::is_large_object(
                            e,
                            crate::word_as(reference)
                        )
                    )
                {
                    return;
                }
                let loader: u32 = e.global(MODEL_LOADER_SINGLETON);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4850, crate::cell_refs::queue::queue_reference(e, crate::word_as(loader), crate::word_as(reference), crate::word_as(priority), 1u8); words loader, reference, priority, 1u32);
            } else if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
                || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
            {
                e.vcall(
                    reference.addr(),
                    REFERENCE_DEFER_SLOT,
                    &args![0u32, u32::from(first_pass)],
                );
            }
        });
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
}

// Typed from 005573e0
pub fn prepare_reference_models(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    for_each_cell_reference_locked(e, this, |e, reference| {
        if reference.is_null() {
            return;
        }
        let model = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
        )
        .addr();
        if model != 0 && e.vcall(model, MODEL_TEST_SLOT, &[]).u32() != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6ab0,
                crate::forms::operations::bgsdestructibleobjectform_update_offset(
                    e,
                    crate::word_as(model)
                )
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_bb30,
                crate::shader::shader_util::fade_alpha(
                    e,
                    crate::word_as(model),
                    crate::word_as(1.0f32)
                )
            );
        }
    });
}

// Typed from 00557470
pub fn submit_reference_models(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    for_each_cell_reference_locked(e, this, |e, reference| {
        if !reference.is_null() {
            let collection: u32 = e.global(LOADED_REFERENCES);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0052_6f20,
                crate::dispatch::loaded_refs::collection_add(
                    e,
                    crate::word_as(collection),
                    crate::word_as(reference)
                )
            );
        }
    });
}

// Typed from 005574d0
pub fn update_terrain_references(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    for_each_cell_reference_locked(e, this, |e, reference| {
        if reference.is_null() {
            return;
        }
        let collection: u32 = e.global(LOADED_REFERENCES);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0052_70b0,
            crate::dispatch::loaded_refs::collection_remove(
                e,
                crate::word_as(collection),
                crate::word_as(reference)
            )
        );
        let scene: u32 = e.global(SCENE_SINGLETON);
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(scene))
        ) != 0
        {
            return;
        }
        if engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(scene))
        ) == 0
        {
            return;
        }
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_9580,
            crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
        ) {
            return;
        }
        let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(reference)
            )
        ))
        .u32();
        if world == 0 {
            return;
        }
        if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference)) {
            let terrain = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
            );
            engine_core::typed_call!(crate::distant_terrain::FAMILY, 0x006f_cfa0, crate::distant_terrain::terrain_manager::hide_tree(e, crate::word_as(terrain), crate::word_as(reference), 1u8); words terrain, reference, 1u32);
        } else {
            let terrain = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
            );
            engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_d010,
                crate::distant_terrain::runs::show_tree(
                    e,
                    crate::word_as(terrain),
                    crate::word_as(reference)
                )
            );
        }
        let terrain = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
        );
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0092_9260, crate::game_update::cell_frame::terrain_set_flag(e, crate::word_as(terrain), 1u8); words terrain, 1u32);
    });
}

// Typed from 005575d0
pub fn add_reference_obstacles(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    for_each_cell_reference_locked(e, this, |e, reference| {
        if reference.is_null() {
            return;
        }
        if e.vcall(reference.addr(), REFERENCE_OBSTACLE_SLOT, &[])
            .bool()
        {
            let obstacle = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_0c30,
                crate::pathing::obstacle_ops::add_obstacle_for_reference(
                    e,
                    crate::word_as(obstacle),
                    crate::word_as(reference)
                )
            );
        }
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() != DOOR_FORM_TYPE {
            return;
        }
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0047b250, crate::forms::file_records::bgs_open_close_form_get_open_state(e, crate::word_as(reference)); registers reference).i32() == 1 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_8080,
                crate::forms::operations::tes_object_door_is_sliding_door(e, crate::word_as(base))
            ) {
                let obstacle = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_0720,
                    crate::pathing::obstacle_manager::instance(e)
                )
                .addr();
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_0c30,
                    crate::pathing::obstacle_ops::add_obstacle_for_reference(
                        e,
                        crate::word_as(obstacle),
                        crate::word_as(reference)
                    )
                );
            }
        } else {
            let obstacle = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_0f10,
                crate::pathing::obstacle_ops::on_door_close(
                    e,
                    crate::word_as(obstacle),
                    crate::word_as(reference)
                )
            );
        }
    });
}

// Typed from 005576c0
pub fn remove_reference_obstacles(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    for_each_cell_reference_locked(e, this, |e, reference| {
        if reference.is_null() {
            return;
        }
        if e.vcall(reference.addr(), REFERENCE_OBSTACLE_SLOT, &[])
            .bool()
        {
            let obstacle = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_0c80,
                crate::pathing::obstacle_ops::remove_obstacle_for_reference(
                    e,
                    crate::word_as(obstacle),
                    crate::word_as(reference)
                )
            );
        }
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == DOOR_FORM_TYPE {
            let obstacle = engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_0720, crate::pathing::obstacle_manager::instance(e)).addr();
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_1060, crate::pathing::obstacle_ops::door_gone(e, crate::word_as(obstacle), crate::word_as(reference)));
        }
    });
}

// Typed from 005577b0
pub fn tes_object_cell_process_addon_nodes_for_refs(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    add: u8,
) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    let first = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    )
    .addr();
    for_each_list_item_advancing_first(e, first, |e, reference| {
        if reference.is_null()
            || !engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_23e0,
                crate::game_update::tes_cells::reference_has_flags(
                    e,
                    crate::word_as(reference),
                    2u32
                )
            )
        {
            return;
        }
        if e.vcall(reference.addr(), REFERENCE_NODE_SLOT, &[]).u32() == 0 {
            return;
        }
        let node = e.vcall(reference.addr(), REFERENCE_NODE_SLOT, &[]).u32();
        let value = e.vcall(node, 0x0c, &[]).u32();
        let function = if add != 0 {
            ADD_ADDON_NODES
        } else {
            REMOVE_ADDON_NODES
        };
        e.call(function, &args![value]);
    });
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
}

// Typed from 00557ae0
pub fn finish_detail_fade(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    let first = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    )
    .addr();
    for_each_list_item_advancing_first(e, first, |e, reference| {
        let Some(node) = model_node_of_other_reference(e, reference) else {
            return;
        };
        let accepted = if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_58c0,
            crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(node))
        ) == MODEL_TYPE_ACCEPTED
        {
            true
        } else {
            let value = engine_core::typed_call!(crate::ai::FAMILY, 0x0099_e040, crate::ai::fields::combatstate_read_f32_at_bc(e, crate::word_as(node)); registers node).f64();
            let limit: f64 = e.global(MODEL_DISTANCE_LIMIT);
            value > limit
        };
        if accepted {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6ab0,
                crate::forms::operations::bgsdestructibleobjectform_update_offset(
                    e,
                    crate::word_as(node)
                )
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_bb30,
                crate::shader::shader_util::fade_alpha(
                    e,
                    crate::word_as(node),
                    crate::word_as(1.0f32)
                )
            );
        }
    });
    let fade: f32 = e.global(LOD_FADE_VALUE);
    e.set(this, TESObjectCELL::fLodFadeInPercent, fade);
    e.set(this, TESObjectCELL::bDisplayHighDetail, true);
    e.set(this, TESObjectCELL::bFadingToHighDetail, false);
    e.set(this, TESObjectCELL::bFadingToLowDetail, false);
    e.set(this, TESObjectCELL::bUpdateTerrain, true);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
}

// Typed from 00557c40
pub fn prepare_cell_detach(e: &mut Engine, this: Ptr<TESObjectCELL>) {
    if e.get(this, TESObjectCELL::bFadingToLowDetail) {
        e.set(this, TESObjectCELL::bFadingToLowDetail, true);
    }
    e.set(this, TESObjectCELL::bFadingToHighDetail, false);
    let fade: f32 = e.global(LOD_FADE_VALUE);
    e.set(this, TESObjectCELL::fLodFadeInPercent, fade);
    e.set(this, TESObjectCELL::bDisplayHighDetail, false);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(this))
    );
    let first = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    )
    .addr();
    for_each_list_item_advancing_first(e, first, |e, reference| {
        let Some(node) = model_node_of_other_reference(e, reference) else {
            return;
        };
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_58c0,
            crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(node))
        ) == MODEL_TYPE_ACCEPTED
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_b800,
                crate::cell_refs::lifecycle::tesobjectcell_clear(e, crate::word_as(node))
            );
        }
    });
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(this))
    );
}

// Typed from 00557d50
pub fn initialize_render_limits(e: &mut Engine, this: Ptr) -> Ptr {
    for (index, value) in (0u32..).zip(RENDER_LIMITS.iter()) {
        e.mem.set_u32(this.addr() + 4 * index, *value);
    }
    this
}

// Typed from 00557dd0
pub fn tes_object_cell_render_test_cell(e: &mut Engine, cell: Ptr, config: Ptr, by_reference: u8) {
    if cell.is_null()
        || engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0054_5cb0,
            crate::multibound::getters::cell_3d(e, crate::word_as(cell))
        ) == 0
    {
        return;
    }

    e.with_stack(0x80, |e, frame| {
        let default_config = frame;
        let saved_translation = frame.byte_add(0x20);
        let saved_rotation = frame.byte_add(0x2c);
        let update = frame.byte_add(0x50);
        let slot = frame.byte_add(0x5c);
        let centre = frame.byte_add(0x60);
        let position = frame.byte_add(0x6c);
        let mut passed = true;
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_7da0, crate::cell_refs::operations::render_test_cell_construct(e, crate::word_as(default_config)));
        let config = if config.is_null() {
            default_config.cast()
        } else {
            config
        };
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, saved_translation)
        );
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, saved_rotation)
        );
        let handle = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
        let node = engine_core::typed_call!(crate::game_update::FAMILY, 0x0055_8310, crate::game_update::readers::first_child(e, crate::word_as(handle)));
        let translation = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c490, crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))).addr();
        crate::dispatch::copy_words(e,translation,saved_translation.addr(),3);
        let node = engine_core::typed_call!(crate::game_update::FAMILY, 0x0055_8310, crate::game_update::readers::first_child(e, crate::word_as(handle)));
        let rotation = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_9540, crate::pathing::search::at_34(e, crate::word_as(node)));
        crate::dispatch::copy_words(e,rotation,saved_rotation.addr(),9);
        if by_reference == 0 {
            let player: u32 = e.global(PLAYER_OBJECT);
            let player_node = e.vcall(player, REFERENCE_NODE_SLOT, &[]).u32();
            let place = engine_core::typed_call!(crate::draw::FAMILY, 0x0045_bb80, crate::draw::packet::world_translate(e, crate::word_as(player_node)));
            if !typed_call!(crate::cell_refs::FAMILY, 0x0055_8330, crate::cell_refs::cell_state::render_test_views(e, cell, Ptr::new(place), config)) {
                passed = false;
            }
        } else {
            let array = engine_core::typed_call!(crate::multibound::FAMILY, 0x0070_ec90, crate::multibound::getters::word_at_64(e, crate::word_as(cell)));
            if array != 0 && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0062_0b80, crate::dispatch::scene::word_8(e, crate::word_as(array))) != 0 {
                let mut triangles = 0u32;
                let mut index = 0u32;
                while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0062_0b80, crate::dispatch::scene::word_8(e, crate::word_as(array))) {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f60, crate::forms::operations::nav_mesh_array_get_nav_mesh_by_index(e, crate::word_as(array), crate::word_as(slot), crate::word_as(index)));
                    let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                    let count = typed_call!(crate::pathing::FAMILY,0x0055_8200,crate::pathing::navmesh::triangle_count(e,Ptr::new(mesh)); inline);
                    triangles = count.wrapping_add(triangles);
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_fa40, crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(slot)));
                    index += 1;
                }
                e.call(
                    DEBUG_PRINT_LINE,
                    &args![TESTING_TRIANGLES_FORMAT, triangles],
                );
                let mut index = 0u32;
                while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0062_0b80, crate::dispatch::scene::word_8(e, crate::word_as(array))) {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f60, crate::forms::operations::nav_mesh_array_get_nav_mesh_by_index(e, crate::word_as(array), crate::word_as(slot), crate::word_as(index)));
                    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8b50, crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(slot))) != 0 {
                        let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                        let count = typed_call!(crate::pathing::FAMILY,0x0055_8200,crate::pathing::navmesh::triangle_count(e,Ptr::new(mesh)); inline);
                        let mut triangle = 0u32;
                        while triangle < count {
                            let mesh =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                            typed_call!(crate::pathing::FAMILY,0x0055_8220,crate::pathing::navmesh::center(e,Ptr::new(mesh),centre.cast(),crate::word_as(triangle)); inline);
                            let lift: f64 = e.global(TRIANGLE_LIFT);
                            let height = (x87_step(f64::from(e.mem.f32(centre.addr() + 8))) + lift).single();
                            e.mem.set_f32(centre.addr() + 8, height);
                            if !typed_call!(crate::cell_refs::FAMILY, 0x0055_8330, crate::cell_refs::cell_state::render_test_views(e, cell, centre.cast(), config)) {
                                passed = false;
                            }
                            triangle += 1;
                        }
                    }
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_fa40, crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(slot)));
                    index += 1;
                }
            } else {
                let list = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_04f0, crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(cell))).addr();
                let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x005a_e380, crate::ai::vats::vats_get_count(e, crate::word_as(list)))).u32();
                e.call(DEBUG_PRINT_LINE, &args![TESTING_POSITIONS_FORMAT, count]);
                let mut node = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_04f0, crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(cell))).addr();
                while node != 0
                    && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
                {
                    let item = node_item(e, Ptr::new(node)).addr();
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    let place = e.vcall(item, REFERENCE_POSITION_SLOT, &[]).u32();
                    crate::dispatch::copy_words(e,place,position.addr(),3);
                    if e.vcall(item, REFERENCE_NODE_SLOT, &[]).u32() != 0 {
                        let item_node = e.vcall(item, REFERENCE_NODE_SLOT, &[]).u32();
                        let bound =
                            typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, item_node));
                        let centre_of_bound =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
                        crate::dispatch::copy_words(e,centre_of_bound,position.addr(),3);
                    }
                    if !typed_call!(crate::cell_refs::FAMILY, 0x0055_8330, crate::cell_refs::cell_state::render_test_views(e, cell, position.cast(), config)) {
                        passed = false;
                    }
                }
            }
        }
        let node = engine_core::typed_call!(crate::game_update::FAMILY, 0x0055_8310, crate::game_update::readers::first_child(e, crate::word_as(handle)));
        engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(saved_translation)));
        let node = engine_core::typed_call!(crate::game_update::FAMILY, 0x0055_8310, crate::game_update::readers::first_child(e, crate::word_as(handle)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(node), crate::word_as(saved_rotation)); registers node, saved_rotation);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), 0.0f32, 0u8, 0u8); words update, 0.0f32, 0u32, 0u32);
        let node = engine_core::typed_call!(crate::game_update::FAMILY, 0x0055_8310, crate::game_update::readers::first_child(e, crate::word_as(handle)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update)));
        if !passed {
            e.call(DEBUG_PRINT_LINE, &args![RENDER_FAILED_MESSAGE]);
        }
    });
}

// Typed from 00558330
pub fn render_test_views(e: &mut Engine, cell: Ptr, position: Ptr, config: Ptr) -> bool {
    let mut passed = true;
    let mut x_degrees = 0x2di32;

    e.with_stack(0x6c, |e, frame| {
        let x_rotation = frame;
        let z_rotation = frame.byte_add(0x24);
        let product = frame.byte_add(0x48);
        for _ in 0..3 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, x_rotation));
            let factor: f64 = e.global(DEGREES_TO_RADIANS);
            let angle = (x87_step(f64::from(x_degrees)) * factor).single();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(x_rotation), crate::word_as(angle)); registers x_rotation, angle);
            x_degrees -= 0x2d;
            let mut z_degrees = 0i32;
            for _ in 0..8 {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, z_rotation));
                let factor: f64 = e.global(DEGREES_TO_RADIANS);
                let angle = (x87_step(f64::from(z_degrees)) * factor).single();
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(z_rotation), crate::word_as(angle)));
                z_degrees += 0x2d;
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        crate::word_as(z_rotation),
                        crate::word_as(product),
                        crate::word_as(x_rotation)
                    )
                );
                if !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_8430,
                    crate::cell_refs::cell_state::check_test_frame(
                        e, cell, position, product, config
                    )
                ) {
                    passed = false;
                }
            }
        }
    });
    passed
}

// Typed from 00558430
pub fn check_test_frame(
    e: &mut Engine,
    cell: Ptr,
    position: Ptr,
    rotation: Ptr,
    config: Ptr,
) -> bool {
    let handle = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let node = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(handle))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    let node = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(handle))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(node), crate::word_as(rotation)); registers node, rotation);

    e.with_stack(0x4c + UPDATE_RECORD_SIZE + 4, |e, frame| {
        let record = frame;
        let update = frame.byte_add(0x4c);
        let shared_word = frame.byte_add(0x4c + UPDATE_RECORD_SIZE);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), 0.0f32, 0u8, 0u8); words update, 0.0f32, 0u32, 0u32);
        let node = engine_core::typed_call!(crate::game_update::FAMILY, 0x0055_8310, crate::game_update::readers::first_child(e, crate::word_as(handle)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update)));
        let started = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_7fe0, crate::game_update::readers::ticks(e));
        let frame_object: u32 = e.global(RENDER_FRAME_OBJECT);
        e.call(RENDER_FRAME_STEP, &args![frame_object]);
        e.mem.set_u32(shared_word.addr(), 0);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_8690, crate::cell_refs::operations::tesobjectcell_construct(e, crate::word_as(record)));
        let finished = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_7fe0, crate::game_update::readers::ticks(e));
        e.mem
            .set_u32(record.addr() + 0x10, finished.wrapping_sub(started));


        let holder = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c4b0, crate::cell_refs::fields::model_loader_renderer(e));
        let source = engine_core::typed_call!(crate::scene::FAMILY, 0x0055_85e0, crate::scene::frame::held_at_8(e, crate::word_as(holder)));
        let targets = [
            record.addr(),
            shared_word.addr(),
            record.addr() + 4,
            shared_word.addr(),
            shared_word.addr(),
            shared_word.addr(),
            shared_word.addr(),
            shared_word.addr(),
            shared_word.addr(),
            shared_word.addr(),
            shared_word.addr(),
        ];
        typed_call!(crate::cell_refs::FAMILY, 0x0055_8600, crate::cell_refs::cell_state::store_render_statistics(e, Ptr::new(source), StatisticOutputs(targets.map(Ptr::new))));
        let table = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::scene_node::FAMILY, 0x00b5_ac60, crate::scene_node::lists::count_frustum_lights(e, crate::word_as(table)))).u16();
        e.mem.set_u32(record.addr() + 0x0c, u32::from(value));

        let limit = |e: &Engine, index: u32| e.mem.u32(config.addr() + 4 * index);
        let word = |e: &Engine, index: u32| e.mem.u32(record.addr() + 4 * index);
        let exceeded = word(e, 0) > limit(e, 0)
            || word(e, 1) > limit(e, 1)
            || word(e, 2) > limit(e, 2)
            || word(e, 3) > limit(e, 3)
            || word(e, 5) > limit(e, 5)
            || word(e, 4) > limit(e, 4);
        let callback = e.mem.u32(config.addr() + 0x18);
        if exceeded && callback != 0 {
            e.mem.set_u32(record.addr() + 0x18, cell.addr());
            crate::dispatch::copy_words(e,position.addr(),record.addr() + 0x1c,3);
            crate::dispatch::copy_words(e,rotation.addr(),record.addr() + 0x28,9);
            let user_data = e.mem.u32(config.addr() + 0x1c);
            e.call(callback, &args![record, user_data]);
        }
        !exceeded
    })
}

#[derive(Copy, Clone)]
pub struct StatisticOutputs(pub [Ptr; STATISTICS_SOURCES.len()]);
impl engine_core::abi::Arg for StatisticOutputs {
    const WORDS: usize = STATISTICS_SOURCES.len();
    fn take(words: &[u32], index: &mut usize) -> Self {
        Self(std::array::from_fn(|_| Ptr::take(words, index)))
    }
    fn put(self, words: &mut Vec<u32>) {
        for pointer in self.0 {
            pointer.put(words);
        }
    }
}

// Typed from 00558600
pub fn store_render_statistics(e: &mut Engine, _this: Ptr, targets: StatisticOutputs) {
    for (target, source) in targets.0.iter().zip(STATISTICS_SOURCES) {
        let word: u32 = e.global(source);
        e.mem.set_u32(target.addr(), word);
    }
}

// Typed from 005586e0
pub fn tes_object_cell_save_render_failure_data(e: &mut Engine, record: Ptr) {
    if record.is_null() {
        e.set_global(LAST_RENDER_FAILURE_CELL, 0u32);
        return;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b0_0800,
        crate::dispatch::callbacks::create_game_directory(e, RTF_DIRECTORY_NAME)
    );

    e.with_stack(2 * PATH_BUFFER_SIZE + 12, |e, frame| {
        let path = frame.addr();
        let line = frame.addr() + PATH_BUFFER_SIZE;
        let angles = frame.addr() + 2 * PATH_BUFFER_SIZE;
        let cell = e.mem.u32(record.addr() + 0x18);
        if engine_core::typed_call!(crate::game_update::FAMILY, 0x0042_5fd0, crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))) {
            let name = e.vcall(cell, NAME_SLOT, &[]).u32();
            e.call(
                FORMAT_TEXT,
                &args![
                    path,
                    PATH_BUFFER_SIZE,
                    INTERIOR_FILE_FORMAT,
                    RTF_PREFIX,
                    name
                ],
            );
        } else {
            let world_space = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ddd0, crate::cell_refs::cell_members::world_space(e, crate::word_as(cell)));

            let name_pointer = match e.site(0x0055_8796, &[cell]) {
                Some(name) => name,
                None => engine_core::typed_call!(crate::ai::FAMILY, 0x0040_1280, crate::ai::base_process::empty_name(e, crate::word_as(cell))),
            };
            if e.mem.u8(name_pointer) != 0 {
                let cell_name = e.vcall(cell, NAME_SLOT, &[]).u32();
                let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_4c60, crate::game_update::frame::cell_grid_y(e, crate::word_as(cell)))).u32();
                let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_4c30, crate::game_update::frame::cell_grid_x(e, crate::word_as(cell)))).u32();
                let world_name = e.vcall(world_space, NAME_SLOT, &[]).u32();
                e.call(
                    FORMAT_TEXT,
                    &args![
                        path,
                        PATH_BUFFER_SIZE,
                        EXTERIOR_NAMED_FILE_FORMAT,
                        RTF_PREFIX,
                        world_name,
                        x,
                        y,
                        cell_name
                    ],
                );
            } else {
                let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_4c60, crate::game_update::frame::cell_grid_y(e, crate::word_as(cell)))).u32();
                let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::game_update::FAMILY, 0x0054_4c30, crate::game_update::frame::cell_grid_x(e, crate::word_as(cell)))).u32();
                let world_name = e.vcall(world_space, NAME_SLOT, &[]).u32();
                e.call(
                    FORMAT_TEXT,
                    &args![
                        path,
                        PATH_BUFFER_SIZE,
                        EXTERIOR_FILE_FORMAT,
                        RTF_PREFIX,
                        world_name,
                        x,
                        y
                    ],
                );
            }
        }
        let last: u32 = e.global(LAST_RENDER_FAILURE_CELL);
        let file;
        if last != cell {
            engine_core::typed_call!(crate::archives::FAMILY, 0x00af_f0b0, crate::archives::search_paths::system_file_delete(e, crate::word_as(path)));
            let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(FILE_SIZE))).addr();
            file = if memory != 0 {
                engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(memory), crate::word_as(path), crate::word_as(FILE_MODE_CREATE), crate::word_as(FILE_BUFFER_SIZE), 0u8); words memory, path, FILE_MODE_CREATE, FILE_BUFFER_SIZE, 0u32).addr()
            } else {
                0
            };
            e.vcall(file, FILE_OPEN_SLOT, &args![0u32, 0u32]);
            let origin: u32 = e.global(FILE_SEEK_ORIGIN);
            e.vcall(file, FILE_SEEK_SLOT, &args![0u32, origin]);
            e.call(FORMAT_TEXT, &args![line, PATH_BUFFER_SIZE, HEADER_FORMAT]);
            let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(line)));
            e.vcall(file, FILE_WRITE_SLOT, &args![line, length]);
            e.set_global(LAST_RENDER_FAILURE_CELL, cell);
        } else {
            let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(FILE_SIZE))).addr();
            file = if memory != 0 {
                engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(memory), crate::word_as(path), crate::word_as(FILE_MODE_APPEND), crate::word_as(FILE_BUFFER_SIZE), 0u8); words memory, path, FILE_MODE_APPEND, FILE_BUFFER_SIZE, 0u32).addr()
            } else {
                0
            };
            e.vcall(file, FILE_OPEN_SLOT, &args![0u32, 0u32]);
        }

        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_92c0, crate::nimain::matrix3::to_euler_angles_xyz(e, crate::word_as(record.addr() + 0x28), crate::word_as(angles), crate::word_as(angles + 4), crate::word_as(angles + 8)); registers record.addr() + 0x28, angles, angles + 4, angles + 8);
        let degrees: f64 = e.global(RADIANS_TO_DEGREES);
        let angle = |e: &Engine, index: u32| f64::from(e.mem.f32(angles + 4 * index)) * degrees;
        let position = |e: &Engine, offset: u32| f64::from(e.mem.f32(record.addr() + offset));
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
        let mut words: Vec<u32> = vec![line, PATH_BUFFER_SIZE, LINE_FORMAT, form_id];
        let values = [
            position(e, 0x1c),
            position(e, 0x20),
            position(e, 0x24),
            angle(e, 0),
            angle(e, 1),
            angle(e, 2),
        ];
        for value in values {
            words.extend(args![value]);
        }
        for offset in [0x10u32, 0x00, 0x04, 0x08, 0x0c] {
            words.push(e.mem.u32(record.addr() + offset));
        }
        e.call(FORMAT_TEXT, &words);
        let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(line)));
        e.vcall(file, FILE_WRITE_SLOT, &args![line, length]);
        if file != 0 {
            e.vcall(file, 0, &args![1u32]);
        }
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0054_15b0,
            tes_object_cell_tes_object_cell(Ptr<TESObjectCELL>) -> Ptr<TESObjectCELL>
        ),
        entry!(0x0054_1810, destroy_exterior_cell(Ptr<TESObjectCELL>)),
        entry!(0x0054_1b80, tes_object_cell_init_statics()),
        entry!(0x0054_1c00, release_cell_statics()),
        entry!(0x0054_1ce0, save_cell_record(Ptr<TESObjectCELL>)),
        entry!(
            0x0054_1e80,
            tes_object_cell_save(Ptr<TESObjectCELL>, Ptr) -> bool
        ),
        entry!(
            0x0054_2040,
            tes_object_cell_save_references(Ptr<TESObjectCELL>, Ptr)
        ),
        entry!(
            0x0054_22d0,
            load_cell_record(Ptr<TESObjectCELL>, Ptr) -> bool
        ),
        entry!(0x0054_2d40, tes_object_cell_init_item(Ptr<TESObjectCELL>)),
        entry!(
            0x0054_3230,
            compare_cell_order(Ptr<TESObjectCELL>, Ptr) -> bool
        ),
        entry!(
            0x0054_34d0,
            compare_group_order(Ptr<TESObjectCELL>, Ptr) -> bool
        ),
        entry!(
            0x0054_36e0,
            tes_object_cell_create_duplicate_form(
                Ptr<TESObjectCELL>,
                u32,
                u32,
            ) -> Ptr<TESObjectCELL>
        ),
        entry!(0x0054_3c50, cell_differs(Ptr<TESObjectCELL>, Ptr) -> bool),
        entry!(
            0x0054_3f50,
            build_group_header(Ptr<TESObjectCELL>, Ptr, Ptr)
        ),
        entry!(0x0054_41b0, cell_block_key(Ptr<TESObjectCELL>) -> u32),
        entry!(0x0054_4210, cell_sub_block_key(Ptr<TESObjectCELL>) -> u32),
        entry!(0x0054_4280, tes_object_cell_calc_ext_group_block_key(i32, i32) -> u32),
        entry!(0x0054_42c0, tes_object_cell_calc_ext_group_sub_block_key(i32, i32) -> u32),
        entry!(
            0x0054_4630,
            tes_object_cell_create_cell_data(Ptr<TESObjectCELL>)
        ),
        entry!(0x0054_4ce0, sort_loaded_references(Ptr<TESObjectCELL>)),
        entry!(
            0x0054_4f60,
            construct_loaded_data(Ptr<LoadedCellData>) -> Ptr<LoadedCellData>
        ),
        entry!(0x0054_5030, clear_loaded_data(Ptr<TESObjectCELL>)),
        entry!(0x0054_5200, destroy_loaded_members(Ptr<LoadedCellData>)),
        entry!(
            0x0054_52c0,
            map_emittance_references(Ptr<TESObjectCELL>, Ptr)
        ),
        entry!(
            0x0054_5360,
            tes_object_cell_remove_emittance_ref(Ptr<TESObjectCELL>, Ptr)
        ),
        entry!(
            0x0054_55c0,
            tes_object_cell_add_activating_ref(Ptr<TESObjectCELL>, Ptr)
        ),
        entry!(
            0x0054_5670,
            remove_activating_reference(Ptr<TESObjectCELL>, Ptr)
        ),
        entry!(
            0x0054_5740,
            register_marker_room(Ptr<TESObjectCELL>, Ptr) -> Ptr
        ),
        entry!(
            0x0054_5960,
            register_loaded_marker(Ptr<TESObjectCELL>, Ptr) -> Ptr
        ),
        entry!(
            0x0054_5a30,
            tes_object_cell_attach_multi_bound_nodes(Ptr<TESObjectCELL>)
        ),
        entry!(
            0x0054_5cf0,
            tes_object_cell_load_3d(Ptr<TESObjectCELL>) -> Ptr
        ),
        entry!(0x0054_68f0, cell_static_flag(u8) -> bool),
        entry!(
            0x0054_7250,
            water_height_at_position(Ptr<TESObjectCELL>, Ptr, Ptr) -> bool
        ),
        entry!(0x0055_2470, has_cell_world_flag(Ptr) -> bool),
        entry!(
            0x0055_2790,
            tes_object_cell_update_morph_controllers_only(Ptr)
        ),
        entry!(
            0x0055_2970,
            tes_object_cell_attach_to_world(Ptr<TESObjectCELL>, Ptr)
        ),
        entry!(
            0x0055_2bd0,
            tes_object_cell_detach(Ptr<TESObjectCELL>, bool)
        ),
        entry!(0x0055_2dc0, build_interior_world(Ptr<TESObjectCELL>)),
        entry!(0x0055_32a0, create_vector(Ptr, f32, f32, f32, f32) -> Ptr),
        entry!(0x0055_3320, allocate_aligned(u8, u32) -> u32),
        entry!(
            0x0055_3d00,
            ray_test_children(Ptr<TESObjectCELL>, Ptr, u32, u32, f32, i8) -> bool
        ),
        entry!(0x0055_3f70, add_vectors(Ptr, Ptr)),
        entry!(0x0055_4010, build_exterior_world(Ptr) -> Ptr),
        entry!(0x0055_4b90, cell_save_size(Ptr<TESObjectCELL>, u32) -> u16),
        entry!(0x0055_4d30, write_saved_cell(Ptr<TESObjectCELL>, u32)),
        entry!(0x0055_4fd0, read_saved_cell(Ptr<TESObjectCELL>, u32, u32)),
        entry!(0x0055_5630, write_cell_buffer(Ptr<TESObjectCELL>, Ptr)),
        entry!(0x0055_5740, read_cell_buffer(Ptr<TESObjectCELL>, Ptr)),
        entry!(0x0055_59d0, resolve_buffer_owner(Ptr<TESObjectCELL>, Ptr)),
        entry!(0x0055_5a50, restore_cell_flags(Ptr<TESObjectCELL>, Ptr)),
        entry!(0x0055_6870, tes_object_cell_get_seen_value(Ptr) -> i32),
        entry!(0x0055_70d0, visit_reference_owners(Ptr<TESObjectCELL>)),
        entry!(
            0x0055_71a0,
            tes_object_cell_queue_references(Ptr<TESObjectCELL>, u8)
        ),
        entry!(0x0055_73e0, prepare_reference_models(Ptr<TESObjectCELL>)),
        entry!(0x0055_7470, submit_reference_models(Ptr<TESObjectCELL>)),
        entry!(0x0055_74d0, update_terrain_references(Ptr<TESObjectCELL>)),
        entry!(0x0055_75d0, add_reference_obstacles(Ptr<TESObjectCELL>)),
        entry!(0x0055_76c0, remove_reference_obstacles(Ptr<TESObjectCELL>)),
        entry!(
            0x0055_77b0,
            tes_object_cell_process_addon_nodes_for_refs(Ptr<TESObjectCELL>, u8)
        ),
        entry!(0x0055_7ae0, finish_detail_fade(Ptr<TESObjectCELL>)),
        entry!(0x0055_7c40, prepare_cell_detach(Ptr<TESObjectCELL>)),
        entry!(0x0055_7d50, initialize_render_limits(Ptr) -> Ptr),
        entry!(0x0055_7dd0, tes_object_cell_render_test_cell(Ptr, Ptr, u8)),
        entry!(0x0055_8330, render_test_views(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0055_8430, check_test_frame(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0055_8600, store_render_statistics(Ptr, StatisticOutputs)),
        entry!(0x0055_86e0, tes_object_cell_save_render_failure_data(Ptr)),
    ]
}
