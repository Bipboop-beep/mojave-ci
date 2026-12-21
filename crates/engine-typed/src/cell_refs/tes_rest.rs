use engine_core::grid_steps::{self, GridStepsCell};
pub use engine_core::grid_steps::{
    grid_steps_leave_pending, grid_steps_on, grid_steps_pending, grid_steps_turn_off,
    grid_steps_turn_on,
};
use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TES` (Xbox PDB), 0xC4 bytes on both builds.
    pub struct TES: 0xC4 {
        /// `pGridCellA` (Xbox PDB): `GridCellArray*`, 0x28 bytes.
        0x08 pGridCellA: Ptr,
        /// `pObjRoot` (Xbox PDB): `NiNode*`.
        0x0C pObjRoot: Ptr,
        /// `pObjLandRoot` (Xbox PDB): `NiNode*`.
        0x10 pObjLandRoot: Ptr,
        /// `pObjLODWaterRoot` (Xbox PDB): `NiNode*`.
        0x14 pObjLODWaterRoot: Ptr,
        /// `pTempNodeManager` (Xbox PDB): `BSTempNodeManager*` (0xB0 bytes on PC).
        0x18 pTempNodeManager: Ptr,
        /// `pObjLight` (Xbox PDB): taken from the sky's `pSun` by `004505a0`.
        0x1C pObjLight: Ptr,
        /// `pObjFog` (Xbox PDB): taken from the sky's `pAtmosphere` by `00450570`.
        0x20 pObjFog: Ptr,
        /// `iCurrentGridX` (Xbox PDB): x of the centre grid cell, in cell units.
        0x24 iCurrentGridX: i32,
        /// `iCurrentGridY` (Xbox PDB).
        0x28 iCurrentGridY: i32,
        /// `iCurrentQueuedX` (Xbox PDB).
        0x2C iCurrentQueuedX: i32,
        /// `iCurrentQueuedY` (Xbox PDB).
        0x30 iCurrentQueuedY: i32,
        /// `pInteriorCell` (Xbox PDB): `TESObjectCELL*`. `005f36f0` (named
        /// `ActorMover::GetPreferredMoveMode` by the map; identical code)
        /// returns it.
        0x34 pInteriorCell: Ptr,
        /// `pInteriorBuffer` (Xbox PDB): `TESObjectCELL**`, one slot per
        /// `uInterior Cell Buffer`.
        0x38 pInteriorBuffer: Ptr,
        /// `pExteriorBuffer` (Xbox PDB): `TESObjectCELL**`, one slot per
        /// `uExterior Cell Buffer`.
        0x3C pExteriorBuffer: Ptr,
        /// `iTempInteriorBufferSize` (Xbox PDB).
        0x40 iTempInteriorBufferSize: u32,
        /// `iTempExteriorBufferSize` (Xbox PDB).
        0x44 iTempExteriorBufferSize: u32,
        /// `iSaveGridX` (Xbox PDB).
        0x48 iSaveGridX: i32,
        /// `iSaveGridY` (Xbox PDB).
        0x4C iSaveGridY: i32,
        /// `bRunningCellTests` (Xbox PDB).
        0x51 bRunningCellTests: bool,
        /// `bRunningCellTests2` (Xbox PDB).
        0x52 bRunningCellTests2: bool,
        /// `pfnTACCallbackFunc` (Xbox PDB): the callback `TES::TestAllCells`
        /// calls with each tested cell (set from mode 6 or 7).
        0x54 pfnTACCallbackFunc: Ptr,
        /// `pTACCallbackData` (Xbox PDB): the second word the callback gets.
        0x58 pTACCallbackData: Ptr,
        /// `pTACRegionFilter` (Xbox PDB).
        0x5C pTACRegionFilter: Ptr,
        /// `bShowLANDborders` (Xbox PDB).
        0x60 bShowLANDborders: bool,
        /// `pWaterSystem` (Xbox PDB): `TESWaterSystem*` (0xA0 bytes), built by
        /// `00450c50` and deleted by `00450d00`.
        0x64 pWaterSystem: Ptr,
        /// `pSky` (Xbox PDB): `Sky*`.
        0x68 pSky: Ptr,
        /// `listActiveImageSpaceModifiers` (Xbox PDB).
        0x6C listActiveImageSpaceModifiers: Inline<BSSimpleList>,
        /// `bUpdateGridString` (Xbox PDB).
        0x7D bUpdateGridString: bool,
        /// `fCell_delta_x` (Xbox PDB): the distance, in world units, from the
        /// current position to the border of the cell in x (see
        /// `TES::UpdateCurrentGridCell`).
        0x80 fCell_delta_x: f32,
        /// `fCell_delta_y` (Xbox PDB).
        0x84 fCell_delta_y: f32,
        /// `pWorldSpace` (Xbox PDB).
        0x88 pWorldSpace: Ptr,
        /// `listLastLoadedExteriors` (Xbox PDB).
        0x8C listLastLoadedExteriors: Inline<BSSimpleList>,
        /// `ListofBedsAndChairs` (Xbox PDB).
        0x94 ListofBedsAndChairs: Inline<BSSimpleList>,
        /// `DeadCount` (Xbox PDB).
        0x9C DeadCount: Inline<BSSimpleList>,
        /// `spPreloadedAddonNodes` (Xbox PDB): `NiPointer<QueuedFile>`.
        0xA4 spPreloadedAddonNodes: Ptr,
        /// `BloodDecalPreload1` (Xbox PDB): `NiPointer<NiSourceTexture>`.
        0xA8 BloodDecalPreload1: Ptr,
        /// `spPreloadedForms` (Xbox PDB): `NiPointer<QueuedFile>`.
        0xAC spPreloadedForms: Ptr,
        /// `pParticleCacheHead` (Xbox PDB).
        0xB0 pParticleCacheHead: Ptr,
        /// `bFadeWhenLoading` (Xbox PDB).
        0xB4 bFadeWhenLoading: bool,
        /// `bAllowUnusedPurge` (Xbox PDB).
        0xB5 bAllowUnusedPurge: bool,
        /// `pNavMeshInfoMap` (Xbox PDB).
        0xBC pNavMeshInfoMap: Ptr,
        /// `spLoadedAreaBound` (Xbox PDB): `NiPointer<LoadedAreaBound>`.
        0xC0 spLoadedAreaBound: Ptr,
    }
}

/// `TES`'s vtable (`GetMapNameForLocation` first).
pub(crate) const TES_VTABLE: u32 = 0x0101_78b4;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout Shared\TES.cpp"`.
pub(crate) const TES_CPP_PATH: u32 = 0x0101_7874;

// The singletons the world manager creates and destroys.

/// The `TESDataHandler` singleton pointer (the object is 0x63C bytes).
pub(crate) const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The `ModelLoader` singleton pointer (0x30 bytes).
pub(crate) const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The `IOManager` singleton pointer (0xA0 bytes on PC; inferred from its
/// readers in `main` and the queued-file code).
pub(crate) const IO_MANAGER: u32 = 0x0120_2d98;
/// The `BSParallelTaskManager` singleton pointer (0x10 bytes), created only
/// when `iNumHWThreads:General` is above 1.
pub(crate) const PARALLEL_TASK_MANAGER: u32 = 0x0120_2df4;
/// The `TESSaveLoadGame` singleton pointer (0x1C8 bytes).
pub(crate) const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// An object whose vtable slot `0x1CC` `TES::~TES` calls (with two zeros).
pub(crate) const OBJECT_WITH_SLOT_1CC: u32 = 0x011d_ea3c;
/// An object `TES::~TES` passes to `00867840` as `this` (inline, not a pointer).
pub(crate) const OBJECT_011DE7B8: u32 = 0x011d_e7b8;
/// An object `TES::~TES` passes to `00977540` as `this` (inline).
pub(crate) const OBJECT_011E0E80: u32 = 0x011e_0e80;
/// The `VATS` object `TES::~TES` passes to `VATS::ClearData` (`009c6ba0`).
pub(crate) const VATS_OBJECT: u32 = 0x011f_2250;
/// Number of entries in [`SHADOW_SCENE_NODE_TABLE`].
pub(crate) const SHADOW_SCENE_NODE_COUNT: u32 = 4;
/// High-water mark of `uGridsToLoad` squared, raised by `TES::TES`.
pub(crate) const GRID_CELL_COUNT_HIGH_WATER_MARK: u32 = 0x011c_3c00;

// INI settings (`SettingT<INISettingCollection>` objects).

/// `iUpdateType:HAVOK`.
pub(crate) const SETTING_HAVOK_UPDATE_TYPE: u32 = 0x011c_3c30;
/// `bAddBipedWhenKeyframed:HAVOK`.
pub(crate) const SETTING_ADD_BIPED_WHEN_KEYFRAMED: u32 = 0x011c_3da0;
/// `fDebrisMaxVelocity`.
pub(crate) const SETTING_DEBRIS_MAX_VELOCITY: u32 = 0x011c_3c74;
/// `fDebrisMinExtent`.
pub(crate) const SETTING_DEBRIS_MIN_EXTENT: u32 = 0x011c_3db0;
/// `fChaseDeltaMult:HAVOK`.
pub(crate) const SETTING_CHASE_DELTA_MULT: u32 = 0x011c_3d28;
/// `fMaxPickTime:HAVOK`.
pub(crate) const SETTING_MAX_PICK_TIME: u32 = 0x011c_3e54;
/// `fMaxPickTimeVATS:HAVOK`.
pub(crate) const SETTING_MAX_PICK_TIME_VATS: u32 = 0x011c_3e94;
/// `iEntityBatchRemoveRate:HAVOK`.
pub(crate) const SETTING_ENTITY_BATCH_REMOVE_RATE: u32 = 0x011c_3c3c;
/// `fMoveLimitMass:HAVOK`.
pub(crate) const SETTING_MOVE_LIMIT_MASS: u32 = 0x011c_3d4c;
/// `fCharacterControllerMultipleStepSpeed`.
pub(crate) const SETTING_CHARACTER_CONTROLLER_MULTIPLE_STEP_SPEED: u32 = 0x011c_3ce8;
/// `fPhysicsDamage1Mass`.
pub(crate) const SETTING_PHYSICS_DAMAGE_1_MASS: u32 = 0x011c_fb38;
/// `fFadeOutThreshold:LOD`.
pub(crate) const SETTING_FADE_OUT_THRESHOLD: u32 = 0x011c_3e18;
/// `fFadeInThreshold:LOD`.
pub(crate) const SETTING_FADE_IN_THRESHOLD: u32 = 0x011c_3d00;
/// `fFadeInTime:LOD`.
pub(crate) const SETTING_FADE_IN_TIME: u32 = 0x011c_3df4;
/// `fFadeOutTime:LOD`.
pub(crate) const SETTING_FADE_OUT_TIME: u32 = 0x011c_3c5c;
/// `fDistanceMultiplier:LOD`.
pub(crate) const SETTING_DISTANCE_MULTIPLIER: u32 = 0x011c_3d60;
/// `bQueueWarnings:General`.
pub(crate) const SETTING_QUEUE_WARNINGS: u32 = 0x011c_3e64;
/// `bCheckPurgedTextureList:General`.
pub(crate) const SETTING_CHECK_PURGED_TEXTURE_LIST: u32 = 0x011c_3ccc;
/// `iNumHWThreads:General`.
pub(crate) const SETTING_NUM_HW_THREADS: u32 = 0x011c_3ea4;
/// `uExterior Cell Buffer:General`.
pub(crate) const SETTING_EXTERIOR_CELL_BUFFER: u32 = 0x011c_3c90;
/// `uInterior Cell Buffer:General`.
pub(crate) const SETTING_INTERIOR_CELL_BUFFER: u32 = 0x011c_3e38;
/// `uGridsToLoad:General`.
pub(crate) const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;

// Callees outside this unit.

/// Setting value pointer, `int` flavour (`this + 4`).
pub(crate) const SETTING_VALUE_ADDRESS_INT: u32 = 0x0043_d4d0;
/// Setting value pointer, `float` flavour (identical code).
pub(crate) const SETTING_VALUE_ADDRESS_FLOAT: u32 = 0x0040_3e20;
/// Setting value pointer, `bool`/byte flavour (identical code).
pub(crate) const SETTING_VALUE_ADDRESS_BYTE: u32 = 0x0040_8d60;
/// Sets a `uint` setting's value (`this` = the setting).
pub(crate) const SETTING_SET_UINT: u32 = 0x0045_ce80;
/// `_memset` through the `std::_Fiopen` name the linker folded onto it.
pub(crate) const MEMSET: u32 = 0x0040_3d30;
/// `operator new` (`MemoryManager::Allocate`).
pub(crate) const OPERATOR_NEW: u32 = 0x0040_1000;
/// `operator delete`.
pub(crate) const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `NiMemObject::operator new` (the block comes back in EAX).
pub(crate) const NI_OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The 4-byte scope guard the constructor keeps on its stack (sets the
/// memory-allocation tag to its first argument for the guard's lifetime).
pub(crate) const SCOPE_GUARD_CTOR: u32 = 0x0040_4eb0;
pub(crate) const SCOPE_GUARD_DTOR: u32 = 0x0040_4ee0;
/// Size of that guard.
pub(crate) const SCOPE_GUARD_SIZE: u32 = 4;

// Globals and settings used by the grid code (session 2).

/// `bUseWater:Water`.
pub(crate) const SETTING_USE_WATER: u32 = 0x011c_7adc;
/// `fFadeToBlackFadeSeconds`.
pub(crate) const SETTING_FADE_TO_BLACK_FADE_SECONDS: u32 = 0x011c_3e7c;
/// The `TES` singleton pointer.
pub(crate) const TES_SINGLETON: u32 = 0x011d_ea10;
/// The `PlayerCharacter` singleton pointer.
pub(crate) const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// The `FaderManager` singleton pointer.
pub(crate) const FADER_MANAGER: u32 = 0x011d_8804;
/// Byte `004512c0` sets while it runs and clears at its end; it returns at
/// once when the byte is already set (a re-entrancy guard).
pub(crate) const GRID_LOAD_IN_PROGRESS: u32 = 0x011c_3ed0;
/// Three words (a `NiPoint3`) `004512c0` passes to `0057d0a0` after the
/// camera position.
pub(crate) const POINT_011A9478: u32 = 0x011a_9478;
/// `"Loading cell...%s (%i, %i) (%08X)"`.
pub(crate) const LOADING_CELL_FORMAT: u32 = 0x0101_79bc;

// Callees outside this unit that several grid functions use.

/// `TESObjectCELL::GetDataX`/`GetDataY` (Xbox PDB).
pub(crate) const CELL_GET_DATA_X: u32 = 0x0054_4c30;
pub(crate) const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
/// `TES::pInteriorCell` getter (the map calls it
/// `ActorMover::GetPreferredMoveMode`; the body returns `this + 0x34`).
pub(crate) const GET_INTERIOR_CELL: u32 = 0x005f_36f0;
/// `TES::GetWorldSpace` (Xbox PDB): `this + 0x88`.
pub(crate) const GET_WORLD_SPACE: u32 = 0x004f_d3e0;
/// `GridCellArray::Get(x, y)` (Xbox PDB): the address of the slot holding
/// the cell pointer.
pub(crate) const GRID_CELL_ARRAY_GET: u32 = 0x004b_a490;
/// `GridCellArray::AttachToWorld(root, x, y)` (Xbox PDB).
pub(crate) const GRID_CELL_ARRAY_ATTACH_TO_WORLD: u32 = 0x004b_a960;
/// `TESWorldSpace::GetTerrainManager` (Xbox PDB).
pub(crate) const GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
/// `_ftol2_sse`: truncates the `ST0` float to an integer (here an `f64`
/// argument, see the engine guide).
pub(crate) const FTOL: u32 = 0x00ec_62c0;
/// `fistp` of a `float` pushed on the stack (round to nearest), returns it.
pub(crate) const FLOAT_TO_INT_ROUNDED: u32 = 0x0040_6d90;
/// Constructor of the 12-byte stack object (a `float` at +0, bytes at +4 and
/// +5, zeros at +6..+8) the grid code passes to [`NODE_UPDATE`]; arguments
/// `(float, byte, byte)`.
pub(crate) const UPDATE_OBJECT_CTOR: u32 = 0x0043_d410;
/// Takes a node and that 12-byte object and calls the node's vtable slot
/// `0xA4` with the object and 0 (then slot `0xFC` of the object at +0x18, when
/// set).
pub(crate) const NODE_UPDATE: u32 = 0x00a5_9c60;

/// Reads an INI setting's value as an unsigned integer.
pub(crate) fn setting_uint(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u32(value)
}

/// Reads an INI setting's value as a float.
pub(crate) fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.f32(value)
}

/// Reads an INI setting's value as a byte.
pub(crate) fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(value)
}

/// `uGridsToLoad`, as the constructor reads it: one call per use.
pub(crate) fn grids_to_load(e: &mut Engine) -> u32 {
    setting_uint(e, SETTING_GRIDS_TO_LOAD)
}

/// `uGridsToLoad * uGridsToLoad + uGridsToLoad + uGridsToLoad + 1`, reading
/// the setting four times in the order the code does.
pub(crate) fn exterior_cell_buffer_needed(e: &mut Engine) -> u32 {
    let first = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SETTING_GRIDS_TO_LOAD))
    )
    .into_ret()
    .u32();
    let second = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SETTING_GRIDS_TO_LOAD))
    )
    .into_ret()
    .u32();
    let squared = e.mem.u32(first).wrapping_mul(e.mem.u32(second));
    let third = grids_to_load(e);
    let fourth = grids_to_load(e);
    squared
        .wrapping_add(third)
        .wrapping_add(fourth)
        .wrapping_add(1)
}

/// `count * 4` as the compiler computes an array allocation size: all ones
/// when the multiplication overflows 32 bits.
pub(crate) fn array_bytes(count: u32) -> u32 {
    count.saturating_mul(4)
}

// Typed from 0044fb20
/// `TES::TES` (Xbox PDB): builds the world manager. The roots, the sky and
/// the data-handler argument come from the caller (`main`).
///
/// Order of events: the member lists and `NiPointer`s are constructed, the
/// whole object is zeroed with `memset` (which also clears the vtable pointer
/// stored first, and the lists just built; the game does exactly this), the
/// Havok and LOD settings are copied into their globals, the singletons are
/// created (`GridCellArray`, `IOManager`, `ModelLoader`, the parallel task
/// manager when `iNumHWThreads` is above 1, `TESDataHandler`,
/// `TESSaveLoadGame`), the cell buffers are sized from `uExterior Cell
/// Buffer`, `uInterior Cell Buffer` and `uGridsToLoad` (raising the settings
/// when `uGridsToLoad` needs more), the temp node manager is attached to
/// `pObjRoot`, and the sky's light and fog objects are fetched.
pub fn tes_tes(
    e: &mut Engine,
    this: Ptr<TES>,
    data_handler_arg: u32,
    obj_root: Ptr,
    obj_land_root: Ptr,
    sky: Ptr,
    obj_lod_water_root: Ptr,
) -> Ptr<TES> {
    let base = this.addr();
    e.mem.set_u32(base, TES_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x004e_e810,
        crate::dispatch::decal_node::list_node_construct(e, crate::word_as(base + 0x6c))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + 0x8c))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + 0x94))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + 0x9c))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(base + 0xa4),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0xa8),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(base + 0xac),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0xc0),
            crate::word_as(0u32)
        )
    );
    let guard = e.mem.alloc(SCOPE_GUARD_SIZE);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(guard),
            crate::word_as(0xau32),
            crate::word_as(1u32),
            crate::word_as(TES_CPP_PATH),
            crate::word_as(0x16au32)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base),
            crate::word_as(0u32),
            crate::word_as(0xc4u32)
        )
    );

    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0430,
        crate::cell_refs::fields::tes_write_global_u32_1(e, crate::word_as(1u32))
    );
    typed_call!(
        crate::env::FAMILY,
        0x0062_4bf0,
        crate::env::havokstream::init_havok_system(e)
    );
    let update_type = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_03f0,
        crate::cell_refs::methods::tes_query_setting_value_address_int(
            e,
            crate::word_as(Ptr::<()>::new(SETTING_HAVOK_UPDATE_TYPE))
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0450,
        crate::cell_refs::fields::tes_write_global_u32_2(e, crate::word_as(update_type))
    );
    e.inline_helper()
        .call(0x0045_0470, &engine_core::args![0u32, 0x0057_64f0u32]);
    let add_biped = setting_byte(e, SETTING_ADD_BIPED_WHEN_KEYFRAMED);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0490,
        crate::cell_refs::fields::tes_write_global_u8_2(e, crate::word_as(add_biped))
    );
    let value = setting_float(e, SETTING_DEBRIS_MAX_VELOCITY);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_04a0,
        crate::cell_refs::fields::tes_write_global_f32_2(e, crate::word_as(value))
    );
    let value = setting_float(e, SETTING_DEBRIS_MIN_EXTENT);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_04b0,
        crate::cell_refs::fields::tes_write_global_f32_3(e, crate::word_as(value))
    );
    let value = setting_float(e, SETTING_CHASE_DELTA_MULT);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0460,
        crate::cell_refs::fields::tes_write_global_f32_1(e, crate::word_as(value))
    );
    let value = setting_float(e, SETTING_MAX_PICK_TIME);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_04c0,
        crate::cell_refs::fields::tes_write_global_f32_4(e, crate::word_as(value))
    );
    let value = setting_float(e, SETTING_MAX_PICK_TIME_VATS);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_04d0,
        crate::cell_refs::fields::tes_write_global_f32_5(e, crate::word_as(value))
    );
    let value = setting_uint(e, SETTING_ENTITY_BATCH_REMOVE_RATE);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_04e0,
        crate::cell_refs::fields::tes_write_global_u32_3(e, crate::word_as(value))
    );
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(Ptr::<()>::new(SETTING_MOVE_LIMIT_MASS))
        )
    )
    .into_ret()
    .f32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0670,
        crate::cell_refs::fields::tes_write_global_f32_11(e, crate::word_as(value))
    );
    // Both reads are separate calls; the product is stored as a `float`.
    let first = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(
            e,
            crate::word_as(SETTING_CHARACTER_CONTROLLER_MULTIPLE_STEP_SPEED)
        )
    )
    .into_ret()
    .u32();
    let second = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(
            e,
            crate::word_as(SETTING_CHARACTER_CONTROLLER_MULTIPLE_STEP_SPEED)
        )
    )
    .into_ret()
    .u32();
    let product = e.mem.f32(first) * e.mem.f32(second);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0680,
        crate::cell_refs::fields::tes_write_global_f32_12(e, crate::word_as(product))
    );
    let value = setting_float(e, SETTING_PHYSICS_DAMAGE_1_MASS);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0690,
        crate::cell_refs::fields::tes_write_global_f32_13(e, crate::word_as(value))
    );
    e.inline_helper().call(0x0045_06b0, &args![]);
    e.inline_helper().call(0x0045_04f0, &args![6u32, 0.0f32]);
    let minus_one: f32 = e.global(0x0101_2054);
    e.inline_helper()
        .call(0x0045_04f0, &engine_core::args![7u32, minus_one]);
    let value = setting_float(e, SETTING_FADE_OUT_THRESHOLD);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0540,
        crate::cell_refs::fields::tes_write_global_f32_9(e, crate::word_as(value))
    );
    let value = setting_float(e, SETTING_FADE_IN_THRESHOLD);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0530,
        crate::cell_refs::fields::tes_write_global_f32_8(e, crate::word_as(value))
    );
    let value = setting_float(e, SETTING_FADE_IN_TIME);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0510,
        crate::cell_refs::fields::tes_write_global_f32_6(e, crate::word_as(value))
    );
    let value = setting_float(e, SETTING_FADE_OUT_TIME);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0520,
        crate::cell_refs::fields::tes_write_global_f32_7(e, crate::word_as(value))
    );
    let value = setting_float(e, SETTING_DISTANCE_MULTIPLIER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0550,
        crate::cell_refs::fields::tes_write_global_f32_10(e, crate::word_as(value))
    );
    let value = setting_byte(e, SETTING_QUEUE_WARNINGS);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0440,
        crate::cell_refs::fields::tes_write_global_u8_1(e, crate::word_as(value))
    );
    let value = setting_byte(e, SETTING_CHECK_PURGED_TEXTURE_LIST);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0560,
        crate::cell_refs::fields::tes_write_global_u8_3(e, crate::word_as(value))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_05d0,
        crate::cell_refs::fields::tes_write_global_u32_4(e, crate::word_as(0x0057_7450u32))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_05e0,
        crate::cell_refs::fields::tes_write_global_u32_5(e, crate::word_as(0x0057_7ca0u32))
    );

    // `GridCellArray`: constructed, then its second virtual (reference
    // count increment) is called.
    let grid_cells = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x28u32))
    )
    .into_ret()
    .u32();
    let grid_cells = if grid_cells == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004b_a280,
            crate::cell_refs::run_004ba280::grid_cell_array_ctor(e, crate::word_as(grid_cells))
        )
        .addr()
    };
    e.set(this, TES::pGridCellA, Ptr::new(grid_cells));
    e.vcall(grid_cells, 4, &args![]);

    let guard_for_singletons = e.mem.alloc(SCOPE_GUARD_SIZE);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(guard_for_singletons),
            crate::word_as(0x12u32),
            crate::word_as(1u32),
            crate::word_as(TES_CPP_PATH),
            crate::word_as(0x1aeu32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_7eb0,
        crate::cell_refs::operations::exteriorcellloader_initialize_globals(e)
    );
    let io_manager = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0xa0u32))
    )
    .into_ret()
    .u32();
    let io_manager = if io_manager == 0 {
        0
    } else {
        typed_call!(
            crate::lockfree::FAMILY,
            0x00c3_da50,
            crate::lockfree::queued_files::new_io_manager(e, crate::word_as(io_manager))
        )
        .addr()
    };
    e.set_global(IO_MANAGER, io_manager);
    let model_loader = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x30u32))
    )
    .into_ret()
    .u32();
    let model_loader = if model_loader == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_2650,
            crate::cell_refs::model_requests::model_loader_model_loader(
                e,
                crate::word_as(model_loader)
            )
        )
        .addr()
    };
    e.set_global(MODEL_LOADER, model_loader);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(guard_for_singletons))
    );
    e.mem.free(guard_for_singletons);

    let hardware_threads = setting_uint(e, SETTING_NUM_HW_THREADS) as i32;
    if hardware_threads > 1 {
        let manager = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
        )
        .into_ret()
        .u32();
        let manager = if manager == 0 {
            0
        } else {
            typed_call!(
                crate::task_queue::FAMILY,
                0x00c4_4980,
                crate::task_queue::parallel::construct(e, crate::word_as(manager))
            )
            .addr()
        };
        e.set_global(PARALLEL_TASK_MANAGER, manager);
    }
    let data_handler = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x63cu32))
    )
    .into_ret()
    .u32();
    let data_handler = if data_handler == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0045_d270,
            crate::forms::plugin_loading::tes_data_handler(e, crate::word_as(data_handler))
        )
        .addr()
    };
    e.set_global(DATA_HANDLER, data_handler);
    let data_handler: u32 = e.global(DATA_HANDLER);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_24b0,
        crate::forms::plugin_loading::append_master_file(
            e,
            crate::word_as(data_handler),
            crate::word_as(data_handler_arg)
        )
    );
    let save_load = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x1c8u32))
    )
    .into_ret()
    .u32();
    let save_load = if save_load == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_6380,
            crate::forms::save_manager::construct(e, crate::word_as(save_load))
        )
        .addr()
    };
    e.set_global(SAVE_LOAD_GAME, save_load);
    typed_call!(
        crate::save::FAMILY,
        0x0084_7480,
        crate::save::game::bgssaveloadgame_create(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_fc70,
        crate::dispatch::unplaced_b_g1::vats_camera::save_load_manager_init(e)
    );

    // Make sure the exterior cell buffer can hold the loaded grid.
    let exterior = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_03f0,
        crate::cell_refs::methods::tes_query_setting_value_address_int(
            e,
            crate::word_as(Ptr::<()>::new(SETTING_EXTERIOR_CELL_BUFFER))
        )
    )
    .into_ret()
    .u32();
    let needed = exterior_cell_buffer_needed(e);
    if exterior < needed {
        let needed = exterior_cell_buffer_needed(e);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce80,
            crate::game_update::tes_settings::set_word_4_through(
                e,
                crate::word_as(SETTING_EXTERIOR_CELL_BUFFER),
                crate::word_as(needed)
            )
        );
    }
    let interior = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_03f0,
        crate::cell_refs::methods::tes_query_setting_value_address_int(
            e,
            crate::word_as(Ptr::<()>::new(SETTING_INTERIOR_CELL_BUFFER))
        )
    )
    .into_ret()
    .u32();
    if interior < 1 {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce80,
            crate::game_update::tes_settings::set_word_4_through(
                e,
                crate::word_as(SETTING_INTERIOR_CELL_BUFFER),
                crate::word_as(1u32)
            )
        );
    }

    let count = setting_uint(e, SETTING_INTERIOR_CELL_BUFFER);
    let interior_buffer = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(array_bytes(count)))
    )
    .into_ret()
    .u32();
    e.set(this, TES::pInteriorBuffer, Ptr::new(interior_buffer));
    let count = setting_uint(e, SETTING_EXTERIOR_CELL_BUFFER);
    let exterior_buffer = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(array_bytes(count)))
    )
    .into_ret()
    .u32();
    e.set(this, TES::pExteriorBuffer, Ptr::new(exterior_buffer));

    let mut index = 0u32;
    while index
        < typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_03f0,
            crate::cell_refs::methods::tes_query_setting_value_address_int(
                e,
                crate::word_as(Ptr::<()>::new(SETTING_INTERIOR_CELL_BUFFER))
            )
        )
        .into_ret()
        .u32()
    {
        let buffer = e.get(this, TES::pInteriorBuffer).addr();
        e.mem.set_u32(buffer.wrapping_add(index.wrapping_mul(4)), 0);
        index = index.wrapping_add(1);
    }
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_03f0,
            crate::cell_refs::methods::tes_query_setting_value_address_int(
                e,
                crate::word_as(Ptr::<()>::new(SETTING_EXTERIOR_CELL_BUFFER))
            )
        )
        .into_ret()
        .u32()
    {
        let buffer = e.get(this, TES::pExteriorBuffer).addr();
        e.mem.set_u32(buffer.wrapping_add(index.wrapping_mul(4)), 0);
        index = index.wrapping_add(1);
    }
    e.set(this, TES::iTempExteriorBufferSize, 0);
    e.set(this, TES::iTempInteriorBufferSize, 0);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0d80,
        crate::cell_refs::methods::tes_initialize_i_current_grid_x(e, crate::word_as(this))
    );

    e.set(this, TES::pObjRoot, obj_root);
    let temp_node_manager = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0xb0u32))
    )
    .into_ret()
    .u32();
    let temp_node_manager = if temp_node_manager == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_05f0,
            crate::cell_refs::lifecycle::ni_node_construct(
                e,
                crate::word_as(Ptr::<()>::new(temp_node_manager))
            )
        )
        .addr()
    };
    e.set(this, TES::pTempNodeManager, Ptr::new(temp_node_manager));
    let root = e.get(this, TES::pObjRoot);
    if !root.is_null() {
        // `NiNode::AttachChild(pTempNodeManager, true)`.
        let manager = e.get(this, TES::pTempNodeManager);
        e.vcall(root.addr(), 0xdc, &args![manager, 1u32]);
    }
    e.set(this, TES::pObjLandRoot, obj_land_root);
    e.set(this, TES::pObjLODWaterRoot, obj_lod_water_root);
    e.set(this, TES::pSky, sky);
    let sky = e.get(this, TES::pSky);
    let light = if sky.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_05a0,
            crate::cell_refs::methods::tes_query_offset_2(e, crate::word_as(sky))
        )
        .into_ret()
        .ptr()
    };
    e.set(this, TES::pObjLight, light);
    let sky = e.get(this, TES::pSky);
    let fog = if sky.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0570,
            crate::cell_refs::methods::tes_query_offset(e, crate::word_as(sky))
        )
        .into_ret()
        .ptr()
    };
    e.set(this, TES::pObjFog, fog);
    e.set(this, TES::bUpdateGridString, false);
    e.set(this, TES::pWorldSpace, Ptr::NULL);
    e.set(this, TES::pParticleCacheHead, Ptr::NULL);
    e.set(this, TES::bFadeWhenLoading, true);

    let first = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SETTING_GRIDS_TO_LOAD))
    )
    .into_ret()
    .u32();
    let second = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SETTING_GRIDS_TO_LOAD))
    )
    .into_ret()
    .u32();
    let cells = e.mem.u32(first).wrapping_mul(e.mem.u32(second));
    if e.global::<u32>(GRID_CELL_COUNT_HIGH_WATER_MARK) < cells {
        let first = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(SETTING_GRIDS_TO_LOAD))
        )
        .into_ret()
        .u32();
        let second = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(SETTING_GRIDS_TO_LOAD))
        )
        .into_ret()
        .u32();
        let cells = e.mem.u32(first).wrapping_mul(e.mem.u32(second));
        e.set_global(GRID_CELL_COUNT_HIGH_WATER_MARK, cells);
    }
    e.set(this, TES::bShowLANDborders, false);
    e.set(this, TES::bRunningCellTests, false);
    e.set(this, TES::bRunningCellTests2, false);
    e.set(this, TES::bAllowUnusedPurge, true);
    e.set(this, TES::pNavMeshInfoMap, Ptr::NULL);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_06a0,
        crate::cell_refs::fields::tes_write_global_u32_6(e, crate::word_as(0x0045_c680u32))
    );

    let loaded_area_bound = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x44u32))
    )
    .into_ret()
    .u32();
    let loaded_area_bound = if loaded_area_bound == 0 {
        0
    } else {
        // The four floats are the constants at 01017868, 0101786c, 01013974
        // and 01017870, in that order.
        let a: f32 = e.global(0x0101_7868);
        let b: f32 = e.global(0x0101_786c);
        let c: f32 = e.global(0x0101_3974);
        let d: f32 = e.global(0x0101_7870);
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_6fd0,
            crate::env::loadedareabound::construct_bound(
                e,
                crate::word_as(loaded_area_bound),
                crate::word_as(a),
                crate::word_as(b),
                crate::word_as(c),
                crate::word_as(d)
            )
        )
        .addr()
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + TES::spLoadedAreaBound.off),
            crate::word_as(loaded_area_bound)
        )
    );
    e.set(this, TES::pTACRegionFilter, Ptr::NULL);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(guard))
    );
    e.mem.free(guard);
    this
}

// Typed from 00450770
/// `TES::~TES`: tears the world down. Restores the vtable, flags the data
/// handler as clearing, clears the cell, form and Havok state of the other
/// subsystems, deletes the singletons the constructor created (clearing their
/// globals; `pGridCellA` keeps its dangling pointer), frees the two cell
/// buffers and runs the member destructors.
///
/// Callees in this unit that nobody has translated yet (`004539a0`,
/// `00458f90`, `0045ac80`, `0045a520`, `0045a1c0`, `0045a350`, `00450d00`,
/// `00450c20`, `0045bb80`) are called by address.
pub fn fn_00450770(e: &mut Engine, this: Ptr<TES>) {
    let base = this.addr();
    e.mem.set_u32(base, TES_VTABLE);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_06a0,
        crate::cell_refs::fields::tes_write_global_u32_6(e, crate::word_as(0u32))
    );
    let data_handler: u32 = e.global(DATA_HANDLER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0b40,
        crate::cell_refs::fields::tes_write_u8_at_61d(
            e,
            crate::word_as(Ptr::<()>::new(data_handler)),
            crate::word_as(1u8)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_7840,
        crate::save::run_00867510::fn_00867840(e, crate::word_as(OBJECT_011DE7B8))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_7f40,
        crate::cell_refs::operations::exteriorcellloader_initialize_globals_2(e)
    );
    let object: u32 = e.global(OBJECT_WITH_SLOT_1CC);
    e.vcall(object, 0x1cc, &args![0u32, 0u32]);
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    typed_call!(
        crate::dispatch::FAMILY,
        0x008a_8150,
        crate::dispatch::lifecycle::set_field_1c(
            e,
            crate::word_as(save_load),
            crate::word_as(0u32)
        )
    );
    e.set(this, TES::pObjFog, Ptr::NULL);
    e.set(this, TES::pObjLight, Ptr::NULL);
    e.set(this, TES::pSky, Ptr::NULL);
    typed_call!(
        crate::ai::FAMILY,
        0x0097_7540,
        crate::ai::process_lists::fn_00977540(e, crate::word_as(OBJECT_011E0E80))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_39a0,
        crate::game_update::tes_helpers::reset(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0b60,
        crate::cell_refs::lifecycle::tes_invoke_listof_beds_and_chairs(e, crate::word_as(this))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8f90,
        crate::cell_refs::tes_p2::fn_00458f90(e, crate::word_as(this))
    );
    typed_call!(
        crate::facegen::FAMILY,
        0x0065_1e30,
        crate::facegen::manager::update_model_map(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_4cd0,
        crate::scene::tree_manager::clear_models(e, crate::word_as(0u32))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_ac80,
        crate::cell_refs::tes_p2::fn_0045ac80(e, crate::word_as(this))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a520,
        crate::cell_refs::tes_p2::fn_0045a520(e, crate::word_as(this))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a1c0,
        crate::cell_refs::tes_p2::fn_0045a1c0(e, crate::word_as(this))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a350,
        crate::cell_refs::tes_p2::fn_0045a350(e, crate::word_as(this))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0068_b4a0,
        crate::dispatch::forward::bstempeffectsimpledecal_forward_queued_file_pointer_assign(e)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004d_5d50,
        crate::forms::miscstats::fn_004d5d50(e)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x009c_6ba0,
        crate::ai::vats::vats_clear_data(e, crate::word_as(VATS_OBJECT))
    );
    // `TESDataHandler::ClearData`.
    let data_handler: u32 = e.global(DATA_HANDLER);
    e.call(0x0045_dfe0, &args![data_handler]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0d00,
        crate::cell_refs::operations::tes_destruct(e, crate::word_as(this))
    );
    let data_handler: u32 = e.global(DATA_HANDLER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0b40,
        crate::cell_refs::fields::tes_write_u8_at_61d(
            e,
            crate::word_as(Ptr::<()>::new(data_handler)),
            crate::word_as(1u8)
        )
    );
    typed_call!(
        crate::garbage::FAMILY,
        0x00c4_59d0,
        crate::garbage::deferred::flush(e, crate::word_as(0u32))
    );

    let model_loader: u32 = e.global(MODEL_LOADER);
    if model_loader != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0b90,
            crate::cell_refs::destroy::tes_scalar_deleting_destructor_1(
                e,
                crate::word_as(Ptr::<()>::new(model_loader)),
                crate::word_as(1u32)
            )
        );
    }
    e.set_global(MODEL_LOADER, 0u32);
    let io_manager: u32 = e.global(IO_MANAGER);
    if io_manager != 0 {
        e.vcall(io_manager, 0, &args![1u32]);
    }
    e.set_global(IO_MANAGER, 0u32);
    let task_manager: u32 = e.global(PARALLEL_TASK_MANAGER);
    if task_manager != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0bc0,
            crate::cell_refs::destroy::tes_scalar_deleting_destructor_2(
                e,
                crate::word_as(Ptr::<()>::new(task_manager)),
                crate::word_as(1u32)
            )
        );
    }
    e.set_global(PARALLEL_TASK_MANAGER, 0u32);
    let grid_cells = e.get(this, TES::pGridCellA);
    if !grid_cells.is_null() {
        e.vcall(grid_cells.addr(), 0, &args![1u32]);
    }
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    if save_load != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0bf0,
            crate::cell_refs::destroy::tes_scalar_deleting_destructor_3(
                e,
                crate::word_as(Ptr::<()>::new(save_load)),
                crate::word_as(1u32)
            )
        );
    }
    e.set_global(SAVE_LOAD_GAME, 0u32);
    typed_call!(
        crate::save::FAMILY,
        0x0084_7500,
        crate::save::game::fn_00847500(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_fd30,
        crate::dispatch::methods::initialize_globals(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + TES::spLoadedAreaBound.off),
            crate::word_as(0u32)
        )
    );
    let data_handler: u32 = e.global(DATA_HANDLER);
    if data_handler != 0 {
        // `TESDataHandler`'s scalar deleting destructor.
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0c20,
            crate::cell_refs::destroy::tes_scalar_deleting_destructor_4(
                e,
                crate::word_as(data_handler),
                crate::word_as(1u32)
            )
        );
    }
    e.set_global(DATA_HANDLER, 0u32);
    let interior_buffer = e.get(this, TES::pInteriorBuffer);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(interior_buffer))
    );
    let exterior_buffer = e.get(this, TES::pExteriorBuffer);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(exterior_buffer))
    );
    let list = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_8000,
        crate::cell_refs::components::teswater_read_global(e)
    );

    for index in 0..SHADOW_SCENE_NODE_COUNT {
        if typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(index))
        )
        .into_ret()
        .u32()
            != 0
        {
            let node = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, crate::word_as(index))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_d180,
                crate::scene_node::lists::queue_all_removals(e, crate::word_as(node))
            );
            typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, crate::word_as(index))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::lights::FAMILY,
                0x00b6_0040,
                crate::lights::queue::drain_scene_nodes(e)
            );
        }
    }
    typed_call!(
        crate::env::FAMILY,
        0x0062_5fb0,
        crate::env::havokstream::fn_00625fb0(e)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004e_e920,
        crate::forms::run_004ee920::fn_004ee920(e, crate::word_as(base + 0x6c))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + TES::spLoadedAreaBound.off))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(
            e,
            crate::word_as(base + TES::spPreloadedForms.off)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + TES::BloodDecalPreload1.off))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(
            e,
            crate::word_as(base + TES::spPreloadedAddonNodes.off)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + TES::DeadCount.off))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(base + TES::ListofBedsAndChairs.off)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(base + TES::listLastLoadedExteriors.off)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004e_e840,
        crate::dispatch::decal_node::destroy_list(e, crate::word_as(base + 0x6c))
    );
}

// Typed from 00450dd0
/// `TES::CullGridCells` (Xbox PDB): attaches (`detach` = 0) or detaches
/// (`detach` != 0) every loaded grid cell, with the bookkeeping around it:
/// the exterior Havok world is told first (`00c66300`/`00c66310`) and last
/// (`00c6b540`/`00c68f00`), `pObjLandRoot` is flagged (`0043b370`), the
/// distant terrain is switched (`006fd1f0`) and the land root is updated.
/// The second stack word is not used. Does nothing without a data handler.
///
/// A cell is attached when its load state is 3 and detached when it is 6.
pub fn tes_cull_grid_cells(e: &mut Engine, this: Ptr<TES>, detach: u8, _unused: u32) {
    // The "cell borders in steps" row: pending cells come up first (the detach takes only state 6 cells).
    grid_steps_finish(e);
    let data_handler: u32 = e.global(DATA_HANDLER);
    if data_handler == 0 {
        return;
    }
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1010,
        crate::cell_refs::methods::tes_read_global_exterior_world(e)
    );
    if world != 0 {
        let world = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1010,
            crate::cell_refs::methods::tes_read_global_exterior_world(e)
        );
        if detach != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_6310,
                crate::havok::lifecycle::bhk_world_increment_batch_remove(e, crate::word_as(world))
            );
        } else {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_6300,
                crate::havok::lifecycle::bhk_world_increment_batch_add(e, crate::word_as(world))
            );
        }
    }
    let mut x = 0u32;
    while x < grids_to_load(e) {
        let mut y = 0u32;
        while y < grids_to_load(e) {
            let grid_cells = e.get(this, TES::pGridCellA);
            let slot = typed_call!(
                crate::multibound::FAMILY,
                0x004b_a490,
                crate::multibound::getters::grid_cell(
                    e,
                    crate::word_as(grid_cells),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            )
            .into_ret()
            .u32();
            let cell = e.mem.u32(slot);
            if detach != 0 {
                if cell != 0
                    && typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_0ff0,
                        crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .bool()
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_2bd0,
                        crate::cell_refs::cell_state::tes_object_cell_detach(
                            e,
                            crate::word_as(cell),
                            crate::word_as(0u32)
                        )
                    );
                }
            } else if cell != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_0fb0,
                    crate::cell_refs::methods::tes_test_limit(
                        e,
                        crate::word_as(Ptr::<()>::new(cell))
                    )
                )
                .into_ret()
                .bool()
            {
                let root = e.get(this, TES::pObjRoot);
                let grid_cells = e.get(this, TES::pGridCellA);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_a960,
                    crate::game_update::grid_cell_array::grid_cell_array_attach_to_world(
                        e,
                        crate::word_as(grid_cells),
                        crate::word_as(root),
                        crate::word_as(x),
                        crate::word_as(y)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_bcf0,
                    crate::cell_refs::references_after_load(
                        e,
                        crate::word_as(cell),
                        crate::word_as(0u32)
                    )
                );
            }
            y += 1;
        }
        x += 1;
    }
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1010,
        crate::cell_refs::methods::tes_read_global_exterior_world(e)
    );
    if world != 0 {
        let world = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1010,
            crate::cell_refs::methods::tes_read_global_exterior_world(e)
        );
        if detach != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_8f00,
                crate::havok::entity_simulation::bhkworld_update_i_batch_remove(
                    e,
                    crate::word_as(world),
                    crate::word_as(0u32)
                )
            );
        } else {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_b540,
                crate::havok::entity_simulation::update_call(
                    e,
                    crate::word_as(world),
                    crate::word_as(0u32)
                )
            );
        }
    }
    if detach == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_5f90,
            crate::ai::process_lists::fn_00975f90(e, crate::word_as(OBJECT_011E0E80))
        );
    }
    let land_root = e.get(this, TES::pObjLandRoot);
    let node = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(land_root))
    )
    .into_ret()
    .u32();
    if node != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(detach))
        );
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_d1f0,
            crate::distant_terrain::runs::update_water_lod(e, crate::word_as((detach == 0) as u32))
        );
    }
    e.with_stack(12, |e, update| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(0.0f32),
                crate::word_as(0u8),
                crate::word_as(0u8)
            )
        );
        let land_root = e.get(this, TES::pObjLandRoot);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(land_root), crate::word_as(update))
        );
    });
}

// Typed from 00451020
/// Writes the world-space rectangle of the loaded grid into `out` (four
/// words): `[0]` and `[3]` are the x and y of the first loaded cell's corner
/// plus `margin`, `[2]` and `[1]` the x and y of the far corner (one cell
/// further) minus `margin`. Cells are 0x1000 units; `uGridsToLoad` is read
/// four times, as the code does, and each corner is truncated with `_ftol2`.
pub fn fn_00451020(e: &mut Engine, this: Ptr<TES>, out: Ptr, margin: f32) {
    let half_x = grids_to_load(e) >> 1;
    let first_x = e.get(this, TES::iCurrentGridX).wrapping_sub(half_x as i32);
    let half_y = grids_to_load(e) >> 1;
    let first_y = e.get(this, TES::iCurrentGridY).wrapping_sub(half_y as i32);
    let half_x = grids_to_load(e) >> 1;
    let last_x = (half_x as i32).wrapping_add(e.get(this, TES::iCurrentGridX));
    let half_y = grids_to_load(e) >> 1;
    let last_y = (half_y as i32).wrapping_add(e.get(this, TES::iCurrentGridY));
    let margin = margin as f64;
    let corner = first_x.wrapping_shl(12);
    let value = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, corner as f64 + margin)
    )
    .into_ret()
    .i32();
    e.mem.set_i32(out.addr(), value);
    let corner = first_y.wrapping_shl(12);
    let value = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, corner as f64 + margin)
    )
    .into_ret()
    .i32();
    e.mem.set_i32(out.addr() + 0xc, value);
    let corner = last_x.wrapping_shl(12).wrapping_add(0x1000);
    let value = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, corner as f64 - margin)
    )
    .into_ret()
    .i32();
    e.mem.set_i32(out.addr() + 8, value);
    let corner = last_y.wrapping_shl(12).wrapping_add(0x1000);
    let value = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, corner as f64 - margin)
    )
    .into_ret()
    .i32();
    e.mem.set_i32(out.addr() + 4, value);
}

// Typed from 004512c0
/// Moves the loaded grid to the position `pos` (two floats) and loads it.
/// Does nothing without a data handler, with an interior cell loaded, or
/// while it runs (the byte at `011c3ed0` guards against re-entry).
///
/// With `reload` != 0 (a full reload): the grid cell array is told (slot 8),
/// the terrain manager is updated from the player's position, the grid is
/// repositioned (slot 0x10 with the centre cell), the models and textures
/// are reset and the grid loaded (`00452ff0`), the player's camera
/// position goes to `0057d0a0`, a fader is created from
/// `fFadeToBlackFadeSeconds` unless cell tests are running, and the
/// furniture and bed lists are rebuilt. Without it: the grid is
/// repositioned and loaded. Both finish by updating the land root.
pub fn fn_004512c0(e: &mut Engine, this: Ptr<TES>, pos: Ptr, reload: u8) {
    let data_handler: u32 = e.global(DATA_HANDLER);
    if data_handler == 0 {
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        return;
    }
    if e.global::<u8>(GRID_LOAD_IN_PROGRESS) != 0 {
        return;
    }
    // The "cell borders in steps" row: cells a shift left pending come up before the grid moves.
    grid_steps_finish(e);
    e.set_global(GRID_LOAD_IN_PROGRESS, 1u8);
    if reload != 0 {
        let grid_cells = e.get(this, TES::pGridCellA);
        e.vcall(grid_cells.addr(), 0x8, &args![]);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1520,
            crate::cell_refs::fields::tes_write_grid_flag_1(e, crate::word_as(1u8))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_1570,
            crate::dispatch::forward::tes_forward(e, crate::word_as(0u32))
        );
        let world_space = e.get(this, TES::pWorldSpace);
        let terrain = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_ce00,
            crate::distant_terrain::terrain_manager::unload_root(e, crate::word_as(terrain))
        );
        let player: u32 = e.global(PLAYER_CHARACTER);
        // `PlayerCharacter` slot 0x1f4 returns the position (three floats).
        let player_position = e.vcall(player, 0x1f4, &args![]).u32();
        let world_space = e.get(this, TES::pWorldSpace);
        let terrain = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_ca90,
            crate::distant_terrain::terrain_manager::update(
                e,
                crate::word_as(terrain),
                crate::word_as(player_position),
                crate::word_as(0xfu32)
            )
        );
        let grid_x = e.get(this, TES::iCurrentGridX);
        let grid_y = e.get(this, TES::iCurrentGridY);
        let grid_cells = e.get(this, TES::pGridCellA);
        e.vcall(grid_cells.addr(), 0x10, &args![grid_x, grid_y]);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_5200,
            crate::game_update::tes_buffers::unload_exteriors(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_2490,
            crate::game_update::tes_cells::clean_up_unused_textures(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7be0,
            crate::cell_refs::tes_p2::tes_init_models_to_load(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_2ff0,
            crate::cell_refs::tes::tes_grid_array_load(e, crate::word_as(this))
        );
        let io_manager: u32 = e.global(IO_MANAGER);
        e.call(0x00c3_dfa0, &args![io_manager, 4u32]);
        // A 12-byte local: the position (x, y, 0.0) built by `00416870`; the
        // third float is then overwritten by `004572e0`.
        e.with_stack(12, |e, point| {
            let x = e.mem.f32(pos.addr());
            let y = e.mem.f32(pos.addr() + 4);
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, point, x, y, 0.0f32)
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_72e0,
                crate::cell_refs::tes::fn_004572e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(pos),
                    crate::word_as(point.addr() + 8)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_1590,
                crate::cell_refs::fields::tes_write_grid_flag_2(e, crate::word_as(0u8))
            );
            let point_words = [
                e.mem.u32(point.addr()),
                e.mem.u32(point.addr() + 4),
                e.mem.u32(point.addr() + 8),
            ];
            let global_words = [
                e.global::<u32>(POINT_011A9478),
                e.global::<u32>(POINT_011A9478 + 4),
                e.global::<u32>(POINT_011A9478 + 8),
            ];
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0057_d0a0,
                crate::forms::grass_points::fn_0057d0a0(
                    e,
                    crate::word_as(point_words[0]),
                    crate::word_as(point_words[1]),
                    crate::word_as(point_words[2]),
                    crate::word_as(global_words[0]),
                    crate::word_as(global_words[1]),
                    crate::word_as(global_words[2]),
                    crate::word_as(1.0f32)
                )
            );
        });
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1590,
            crate::cell_refs::fields::tes_write_grid_flag_2(e, crate::word_as(1u8))
        );
        if !typed_call!(
            crate::game_update::FAMILY,
            0x0045_1530,
            crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            let seconds = setting_float(e, SETTING_FADE_TO_BLACK_FADE_SECONDS);
            let fader_manager: u32 = e.global(FADER_MANAGER);
            // `FaderManager::CreateFader` (Xbox PDB): the trailing 0 is the
            // word the code pushed before reading the setting.
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_0960,
                crate::interface::faders::create(
                    e,
                    crate::word_as(fader_manager),
                    crate::word_as(1u32),
                    crate::word_as(seconds),
                    crate::word_as(0u32)
                )
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_9870,
            crate::cell_refs::tes_p2::tes_create_furniture_list(e, crate::word_as(this))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0097_2d30,
            crate::ai::process_lists::place_actors_in_beds_or_chairs(
                e,
                crate::word_as(OBJECT_011E0E80)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0097_2bb0,
            crate::ai::process_lists::fatigue_pass(e, crate::word_as(OBJECT_011E0E80))
        );
    } else {
        let grid_x = e.get(this, TES::iCurrentGridX);
        let grid_y = e.get(this, TES::iCurrentGridY);
        let grid_cells = e.get(this, TES::pGridCellA);
        e.vcall(grid_cells.addr(), 0x10, &args![grid_x, grid_y]);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7be0,
            crate::cell_refs::tes_p2::tes_init_models_to_load(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_2ff0,
            crate::cell_refs::tes::tes_grid_array_load(e, crate::word_as(this))
        );
    }
    e.call(0x0045_5490, &args![this]);
    e.with_stack(12, |e, update| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(0.0f32),
                crate::word_as(0u8),
                crate::word_as(0u8)
            )
        );
        let land_root = e.get(this, TES::pObjLandRoot);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(land_root), crate::word_as(update))
        );
    });
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_2490,
        crate::game_update::tes_cells::clean_up_unused_textures(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let data_handler: u32 = e.global(DATA_HANDLER);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_0360,
        crate::forms::record_values::tesdatahandler_close_tes(e, crate::word_as(data_handler))
    );
    e.set_global(GRID_LOAD_IN_PROGRESS, 0u8);
}

// Typed from 004515a0
/// Centres the grid on `pos` (two floats; null keeps the current centre) and
/// loads it (`004512c0` with `flag`), then calls `0062f460`. Runs when a data
/// handler exists, no interior cell is loaded and the data handler's
/// `bSaveLoad` (+0x61a) is clear, or when `0047c850` (called on the
/// `TESSaveLoadGame` object) says so. Without a world space, the data
/// handler's current one (the object `00460140` returns) is set first.
pub fn fn_004515a0(e: &mut Engine, this: Ptr<TES>, pos: Ptr, flag: u8) {
    let save_load: u32 = e.global(SAVE_LOAD_GAME);
    let forced = typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
    )
    .into_ret()
    .u8();
    let data_handler: u32 = e.global(DATA_HANDLER);
    let normal = data_handler != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            == 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_16b0,
            crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(
                e,
                crate::word_as(Ptr::<()>::new(data_handler))
            )
        )
        .into_ret()
        .u8()
            == 0;
    if !normal && forced == 0 {
        return;
    }
    // The "cell borders in steps" row: the cells a shift left pending come up while the centre still names their
    // square (the grid load below, `004512c0`, moves the grid from the new centre and detaches what leaves it).
    grid_steps_finish(e);
    let saved_x = e.get(this, TES::iCurrentGridX);
    let saved_y = e.get(this, TES::iCurrentGridY);
    if typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 0
    {
        let data_handler: u32 = e.global(DATA_HANDLER);
        let holder = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(data_handler))
        )
        .addr();
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, holder));
        let world_space = e.mem.u32(slot);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8200,
            crate::cell_refs::tes_p2::tes_set_world_space(
                e,
                crate::word_as(this),
                crate::word_as(world_space)
            )
        );
    }
    if pos.is_null() {
        e.set(this, TES::iCurrentGridX, saved_x);
        e.set(this, TES::iCurrentGridY, saved_y);
    } else {
        let x_value = e.mem.f32(pos.addr());
        let cell_x = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x_value))
        )
        .into_ret()
        .i32()
            >> 12;
        e.set(this, TES::iCurrentGridX, cell_x);
        let y_value = e.mem.f32(pos.addr() + 4);
        let cell_y = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(y_value))
        )
        .into_ret()
        .i32()
            >> 12;
        e.set(this, TES::iCurrentGridY, cell_y);
    }
    let grid_x = e.get(this, TES::iCurrentGridX);
    e.set(this, TES::iCurrentQueuedX, grid_x);
    let grid_y = e.get(this, TES::iCurrentGridY);
    e.set(this, TES::iCurrentQueuedY, grid_y);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_12c0,
        crate::cell_refs::tes_rest::fn_004512c0(
            e,
            crate::word_as(this),
            crate::word_as(pos),
            crate::word_as(flag)
        )
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_f460,
        crate::env::water::refresh_levels(e)
    );
}

// Typed from 004516d0
/// `TES::FindFirstGridCellWithWater` (Xbox PDB): searches the loaded grid
/// outwards from its centre, ring by ring (the centre cell, then the square
/// ring `n` cells away: first the two rows, then the two columns), and
/// returns the address of the grid slot (`GridCellArray::Get`) of the first
/// loaded cell whose "has water" bit (`004518e0`) is set, or null.
pub fn tes_find_first_grid_cell_with_water(e: &mut Engine, this: Ptr<TES>) -> Ptr {
    let grids = grids_to_load(e);
    let half = grids >> 1;
    let center = half;
    let mut found = 0u32;
    let mut ring = 0u32;
    while ring < half {
        if ring == 0 {
            found = grid_slot_with_water(e, this, center, center);
        } else {
            let high = center.wrapping_add(ring);
            let low = center.wrapping_sub(ring);
            let mut x = low;
            while x <= high {
                found = grid_slot_with_water(e, this, x, high);
                if found != 0 {
                    break;
                }
                found = grid_slot_with_water(e, this, x, low);
                if found != 0 {
                    break;
                }
                x = x.wrapping_add(1);
            }
            if found == 0 {
                let mut y = low.wrapping_add(1);
                while y < high {
                    found = grid_slot_with_water(e, this, low, y);
                    if found != 0 {
                        break;
                    }
                    found = grid_slot_with_water(e, this, high, y);
                    if found != 0 {
                        break;
                    }
                    y = y.wrapping_add(1);
                }
            }
        }
        if found != 0 {
            break;
        }
        ring += 1;
    }
    Ptr::new(found)
}

/// The grid slot `(x, y)` when it holds a cell with the "has water" bit set,
/// else 0 (the test the water search repeats).
pub(crate) fn grid_slot_with_water(e: &mut Engine, this: Ptr<TES>, x: u32, y: u32) -> u32 {
    let grid_cells = e.get(this, TES::pGridCellA);
    let slot = typed_call!(
        crate::multibound::FAMILY,
        0x004b_a490,
        crate::multibound::getters::grid_cell(
            e,
            crate::word_as(grid_cells),
            crate::word_as(x),
            crate::word_as(y)
        )
    )
    .into_ret()
    .u32();
    if slot != 0 {
        let cell = e.mem.u32(slot);
        if cell != 0
            && typed_call!(
                crate::scene::FAMILY,
                0x0045_18e0,
                crate::scene::frame::cell_has_water(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
        {
            return slot;
        }
    }
    0
}

// Typed from 004519d0
/// The loaded cell at the world position `(x, y)`: the interior cell when one
/// is loaded; otherwise the exterior cell (`00451900` at `x / 0x1000`,
/// `y / 0x1000`, truncated) when it is loaded (`TES::IsCellLoaded` on the
/// `TES` singleton with `flag` 1), else null. The third stack word is not
/// used.
pub fn fn_004519d0(e: &mut Engine, this: Ptr<TES>, x: f32, y: f32, _unused: u32) -> u32 {
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        return typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
    }
    let cell_x = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x as f64)
    )
    .into_ret()
    .i32()
        >> 12;
    let cell_y = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, y as f64)
    )
    .into_ret()
    .i32()
        >> 12;
    let cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1900,
        crate::cell_refs::components::tes_query_grid_cell_array_get(
            e,
            crate::word_as(this),
            crate::word_as(cell_x),
            crate::word_as(cell_y)
        )
    )
    .into_ret()
    .u32();
    if cell != 0 {
        let tes: u32 = e.global(TES_SINGLETON);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(Ptr::<()>::new(tes)),
                crate::word_as(Ptr::<()>::new(cell)),
                crate::word_as(1)
            )
        )
        .into_ret()
        .bool()
        {
            return cell;
        }
    }
    0
}

// Typed from 00451a50
/// `TES::LoadGridCell` (Xbox PDB): loads the cell at world cell
/// `(cell_x, cell_y)` and puts it in grid slot `(array_x, array_y)`.
/// Does nothing without a world space. A cell the world space does not have
/// is created by `00461c20` and gets its persistent references
/// (`TESWorldSpace::AssignPersistentRefsToCell`) and temp data. A slot that
/// is already attached only has the cell added to the buffer
/// (`TES::AddToBuffer`). Otherwise the cell is stored in the slot and
/// attached to the scene root, its land mesh is loaded (or updated) and its
/// "has water" bit set from the lowest land height against the water
/// height; with `bUseWater`, a cell with water gets its placeable water
/// generated; the land is then updated with `bShowLANDborders`.
///
/// The "Loading cell..." message is formatted into a 268-byte buffer and not
/// used further, as in the game.
pub fn tes_load_grid_cell(
    e: &mut Engine,
    this: Ptr<TES>,
    array_x: u32,
    array_y: u32,
    cell_x: i32,
    cell_y: i32,
) {
    if typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    // The hitch log's timers (main only; no effect on the game).
    use engine_core::hitch::{Count as Hitch, Timed};
    let find = Timed::main(Hitch::GridCellFindNs);
    let world_space = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let mut cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_5b30,
        crate::cell_refs::reference_queries::tes_world_space_load_cell(
            e,
            crate::word_as(world_space),
            crate::word_as(cell_x),
            crate::word_as(cell_y)
        )
    )
    .addr();
    if cell == 0 {
        engine_core::hitch::one(Hitch::GridCellsMade);
        let world_space = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let data_handler: u32 = e.global(DATA_HANDLER);
        cell = typed_call!(
            crate::forms::FAMILY,
            0x0046_1c20,
            crate::forms::components::tesdatahandler_query_log_message(
                e,
                crate::word_as(data_handler),
                crate::word_as(cell_x),
                crate::word_as(cell_y),
                crate::word_as(world_space),
                crate::word_as(1u32)
            )
        )
        .addr();
        let world_space = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_8150,
            crate::cell_refs::world_terrain::assign_persistent_refs_to_cell(
                e,
                crate::word_as(world_space),
                crate::word_as(cell)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_1440,
            crate::cell_refs::cell_members::set_has_temp_data(
                e,
                crate::word_as(cell),
                crate::word_as(1u32)
            )
        );
    }
    drop(find);
    let grid_cells = e.get(this, TES::pGridCellA);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_a5a0,
        crate::game_update::grid_cell_array::grid_cell_array_get_attached(
            e,
            crate::word_as(grid_cells),
            crate::word_as(array_x),
            crate::word_as(array_y)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_4b90,
            crate::game_update::tes_buffers::add_to_buffer(
                e,
                crate::word_as(this),
                crate::word_as(cell)
            )
        );
        return;
    }
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
    let data_y = typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c60,
        crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
    )
    .into_ret()
    .u32();
    let data_x = typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c30,
        crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
    )
    .into_ret()
    .u32();
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1cb0,
        crate::cell_refs::tes_rest::fn_00451cb0(e, crate::word_as(Ptr::<()>::new(cell)))
    )
    .into_ret()
    .u32();
    e.with_stack(268, |e, message| {
        e.call(
            0x00ec_623a,
            &args![message, LOADING_CELL_FORMAT, name, data_x, data_y, form_id],
        );
    });
    let grid_cells = e.get(this, TES::pGridCellA);
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_a550,
        crate::game_update::grid_cell_array::grid_cell_array_set(
            e,
            crate::word_as(grid_cells),
            crate::word_as(array_x),
            crate::word_as(array_y),
            crate::word_as(cell)
        )
    );
    let root = e.get(this, TES::pObjRoot);
    let grid_cells = e.get(this, TES::pGridCellA);
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_a960,
        crate::game_update::grid_cell_array::grid_cell_array_attach_to_world(
            e,
            crate::word_as(grid_cells),
            crate::word_as(root),
            crate::word_as(array_x),
            crate::word_as(array_y)
        )
    );
    let land_timed = Timed::main(Hitch::GridLandNs);
    let land = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6fb0,
        crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(e, crate::word_as(cell))
    )
    .addr();
    if !typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_5b90,
        crate::cell_refs::tesland::tes_object_land_load_vertices(
            e,
            crate::word_as(land),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_a090,
            crate::cell_refs::world_terrain::update_mesh(
                e,
                crate::word_as(land),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    e.with_stack(8, |e, heights| {
        let cell_land = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_f440,
            crate::cell_refs::world_terrain::get_min_max_land_height(
                e,
                crate::word_as(cell_land),
                crate::word_as(heights)
            )
        );
        let water_height = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_71e0,
            crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                e,
                crate::word_as(cell)
            )
        )
        .into_ret()
        .f64();
        let lowest = e.mem.f32(heights.addr()) as f64;
        // `FCOMPP`: ordered and lowest land height below the water height.
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1250,
            crate::cell_refs::methods::tes_clear_offset(
                e,
                crate::word_as(Ptr::<()>::new(cell)),
                crate::word_as((lowest < water_height) as u8)
            )
        );
    });
    drop(land_timed);
    let water_timed = Timed::main(Hitch::GridWaterNs);
    if setting_byte(e, SETTING_USE_WATER) != 0
        && typed_call!(
            crate::scene::FAMILY,
            0x0045_18e0,
            crate::scene::frame::cell_has_water(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1cd0,
            crate::cell_refs::fields::tes_read_u8_at_54(e, crate::word_as(Ptr::<()>::new(cell)))
        )
        .into_ret()
        .u8()
            == 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_c860,
            crate::cell_refs::reference_lifecycle::bg_auto_water_generate_placeable_water_for_cell(
                e,
                crate::word_as(cell)
            )
        );
    }
    drop(water_timed);
    let _land_borders = Timed::main(Hitch::GridLandNs);
    let show_borders = e.mem.u8(this.addr() + TES::bShowLANDborders.off);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_fa40,
        crate::cell_refs::world_terrain::build_border(
            e,
            crate::word_as(land),
            crate::word_as(show_borders)
        )
    );
}

// Typed from 00451cb0
/// Calls `00401280` on the cell and returns its result (the map names it
/// `BaseProcess::GetCurrentHeadTrackTypeString`; the body returns a constant
/// string pointer, `01011584`).
pub fn fn_00451cb0(e: &mut Engine, cell: Ptr) -> u32 {
    // JohnnyGuitar NVSE's getter seam at the call `0x451CBA` (its editor id in place of
    // `00401280`'s empty text, while its row is on).
    if let Some(name) = e.site(0x0045_1cba, &[cell.addr()]) {
        return name;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0040_1280,
        crate::ai::base_process::empty_name(e, crate::word_as(cell))
    )
    .into_ret()
    .u32()
}
/// The data handler's lookup of the cell at `(x, y, worldSpace, 0)`
/// (`tesdatahandler.cpp`; a null world space means the current one).
pub(crate) const DATA_HANDLER_GET_CELL: u32 = 0x0046_1c20;
/// `TES::AddToBuffer` (Xbox PDB): `(cell)`.
pub(crate) const TES_ADD_TO_BUFFER: u32 = 0x0045_4b90;
/// `TESObjectCELL::Load3D` (Xbox PDB).
pub(crate) const CELL_LOAD_3D: u32 = 0x0054_5cf0;
/// `NiAVObject::UpdateProperties` (Xbox PDB).
pub(crate) const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// The exterior havok world's counters (`bhkworld.obj`): `00c66300` and
/// `00c66310` add one to the counters at `+0x18` and `+0x1c`; `00c6b540`
/// and `00c68f00` take one off (argument: a flag that re-enables the
/// work the counter held back).
pub(crate) const HAVOK_WORLD_ADD_COUNT_18: u32 = 0x00c6_6300;
pub(crate) const HAVOK_WORLD_DROP_COUNT_18: u32 = 0x00c6_b540;

/// Brings up every pending cell now: the save's and the load's entries call it before they start.
pub fn grid_steps_finish(e: &mut Engine) {
    grid_steps_bring_up(e, usize::MAX);
}

/// Brings up at most `limit` pending cells, oldest first, with the Havok world's `+0x18` count raised around them as
/// the grid load raises it (their bodies are queued, not added one by one) and dropped with flag 1, as the shift in
/// play drops it (`00c6b540`: at zero, the queued bodies go in at most 100 a frame). A cell the loop would no longer
/// bring up ([`grid_steps_cell`]: unloaded, detached or out of the grid meanwhile) is passed over, as the loop would
/// pass over it.
fn grid_steps_bring_up(e: &mut Engine, limit: usize) {
    if grid_steps_pending(e) == 0 {
        return;
    }
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1010,
        crate::cell_refs::methods::tes_read_global_exterior_world(e)
    );
    if world != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_6300,
            crate::havok::lifecycle::bhk_world_increment_batch_add(e, crate::word_as(world))
        );
    }
    let mut done = 0;
    while done < limit {
        let Some(pending) = grid_steps::take_next(e) else {
            break;
        };
        if let Some(cell) = grid_steps_cell(e, pending) {
            grid_bring_up_cell(e, Ptr::new(pending.tes), cell, pending.flag);
        }
        done += 1;
    }
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1010,
        crate::cell_refs::methods::tes_read_global_exterior_world(e)
    );
    if world != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_b540,
            crate::havok::entity_simulation::update_call(
                e,
                crate::word_as(world),
                crate::word_as(1u32)
            )
        );
    }
}

/// The cell a pending entry names when the loop would still bring it up now: no interior is loaded (in one the TES
/// keeps the exterior's world space, `+0x88`, while `iCurrentGridX`/`Y` take the interior's place, so neither names
/// the grid any more; the area switch, [`fn_00453dc0`], finishes the pending cells first, so this is a guard), the
/// TES is in the entry's world space, the place is inside the current grid (the square of `uGridsToLoad` around
/// `iCurrentGridX`/`Y`, as the loop walks it), and the cell found there as the loop finds it (`00461c20` with the
/// world space and 0: a look-up that makes no cell) is in load state 5. No cell pointer is kept from an earlier
/// frame, so an unloaded cell is never read. A cell passed over and still in state 5 comes up in the next grid load's
/// second loop.
fn grid_steps_cell(e: &mut Engine, pending: GridStepsCell) -> Option<u32> {
    let this = Ptr::<TES>::new(pending.tes);
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        return None;
    }
    if typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != pending.world_space
    {
        return None;
    }
    let size = grids_to_load(e) as i32;
    let half = (grids_to_load(e) >> 1) as i32;
    let origin_x = e.get(this, TES::iCurrentGridX).wrapping_sub(half);
    let origin_y = e.get(this, TES::iCurrentGridY).wrapping_sub(half);
    let inside = |at: i32, origin: i32| (0..size).contains(&at.wrapping_sub(origin));
    if !inside(pending.x, origin_x) || !inside(pending.y, origin_y) {
        return None;
    }
    let data_handler: u32 = e.global(DATA_HANDLER);
    if data_handler == 0 {
        return None;
    }
    let cell = typed_call!(
        crate::forms::FAMILY,
        0x0046_1c20,
        crate::forms::components::tesdatahandler_query_log_message(
            e,
            crate::word_as(data_handler),
            crate::word_as(pending.x),
            crate::word_as(pending.y),
            crate::word_as(pending.world_space),
            crate::word_as(0u32)
        )
    )
    .addr();
    (cell != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0fd0,
            crate::cell_refs::fields::tes_read_u8_at_26(e, crate::word_as(Ptr::<()>::new(cell)))
        )
        .into_ret()
        .u8()
            == 5)
        .then_some(cell)
}

/// `TES::GridArrayLoad`'s second loop for one cell in load state 5: attached (`0054bcf0` with
/// `flag`, 1 when the loading menu is not up), put in the buffer, its 3D's properties updated and, unless `009938b0`
/// says no, its 3D updated with a zero update object.
fn grid_bring_up_cell(e: &mut Engine, this: Ptr<TES>, cell: u32, flag: u8) {
    use engine_core::hitch::{Count as Hitch, Timed};
    let refs_timed = Timed::main(Hitch::GridLoadRefsNs);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_bcf0,
        crate::cell_refs::references_after_load(
            e,
            crate::word_as(cell),
            crate::word_as(u32::from(flag))
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_4b90,
        crate::game_update::tes_buffers::add_to_buffer(
            e,
            crate::word_as(this),
            crate::word_as(cell)
        )
    );
    drop(refs_timed);
    let _update_timed = Timed::main(Hitch::GridLoad3dNs);
    let node = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_5cf0,
        crate::cell_refs::cell_state::tes_object_cell_load_3d(e, crate::word_as(cell))
    )
    .addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0045_3470,
        crate::dispatch::scene::esize_of_children(e, crate::word_as(Ptr::<()>::new(node)))
    )
    .into_ret()
    .u32()
        == 0
    {
        e.with_stack(12, |e, update| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update),
                    crate::word_as(0.0f32),
                    crate::word_as(0u8),
                    crate::word_as(0u8)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
            );
        });
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0044_fb20,
            tes_tes(Ptr<TES>, u32, Ptr, Ptr, Ptr, Ptr) -> Ptr<TES>
        ),
        entry!(0x0045_0770, fn_00450770(Ptr<TES>)),
        entry!(0x0045_0dd0, tes_cull_grid_cells(Ptr<TES>, u8, u32)),
        entry!(0x0045_1020, fn_00451020(Ptr<TES>, Ptr, f32)),
        entry!(0x0045_12c0, fn_004512c0(Ptr<TES>, Ptr, u8)),
        entry!(0x0045_15a0, fn_004515a0(Ptr<TES>, Ptr, u8)),
        entry!(
            0x0045_16d0,
            tes_find_first_grid_cell_with_water(Ptr<TES>) -> Ptr
        ),
        entry!(0x0045_19d0, fn_004519d0(Ptr<TES>, f32, f32, u32) -> u32),
        entry!(
            0x0045_1a50,
            tes_load_grid_cell(Ptr<TES>, u32, u32, i32, i32)
        ),
        entry!(0x0045_1cb0, fn_00451cb0(Ptr) -> u32),
    ]
}
