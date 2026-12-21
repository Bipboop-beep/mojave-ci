use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `InterfaceManager` (Xbox PDB), 0x580 bytes on PC (0x478 on the Xbox).
    /// Offsets up to `+0x178` are the PDB's; the fields after the effect
    /// managers are PC only and named by their offset.
    pub struct InterfaceManager: 0x580 {
        /// `bFirstInit` (Xbox PDB).
        0x000 bFirstInit: u8,
        /// `bSecondInit` (Xbox PDB).
        0x001 bSecondInit: u8,
        /// `spSceneGraph` (Xbox PDB): `NiPointer<SceneGraph>`.
        0x004 spSceneGraph: u32,
        /// `sp3DSceneGraph` (Xbox PDB): `NiPointer<SceneGraph>`.
        0x008 sp3DSceneGraph: u32,
        /// `cMenuMode` (Xbox PDB).
        0x00c cMenuMode: u32,
        /// `bExternalForcedMenuMode` (Xbox PDB).
        0x010 bExternalForcedMenuMode: u8,
        /// `bLockMenuModeForFade` (Xbox PDB).
        0x011 bLockMenuModeForFade: u8,
        /// `cStatsPageNumber`, `cInventoryPageNumber`, `cMagicPageNumber`,
        /// `cMapPageNumber` (Xbox PDB), each a `char`.
        0x012 cStatsPageNumber: u8,
        0x013 cInventoryPageNumber: u8,
        0x014 cMagicPageNumber: u8,
        0x015 cMapPageNumber: u8,
        /// `iPickDistance` (Xbox PDB).
        0x018 iPickDistance: i32,
        /// `iSoundPauses` (Xbox PDB).
        0x020 iSoundPauses: u8,
        /// `iVoicePauses` (Xbox PDB).
        0x021 iVoicePauses: u8,
        /// `pPlayerLight` (Xbox PDB).
        0x024 pPlayerLight: u32,
        /// `pCursor` (Xbox PDB): `TileImage *`.
        0x028 pCursor: u32,
        /// `fMouseWheel` (Xbox PDB).
        0x044 fMouseWheel: f32,
        /// `fMouseHeldTime` (Xbox PDB).
        0x048 fMouseHeldTime: f32,
        /// `fDragOffsetLastX` and `fDragOffsetLastY` (Xbox PDB).
        0x054 fDragOffsetLastX: f32,
        0x058 fDragOffsetLastY: f32,
        /// `pDragTarget` (Xbox PDB).
        0x04c pDragTarget: u32,
        /// `iDragStartX` (Xbox PDB).
        0x050 iDragStartX: i32,
        /// `iDragStartY` (Xbox PDB).
        0x05c iDragStartY: i32,
        /// `iCursorOffsetX` (Xbox PDB).
        0x060 iCursorOffsetX: i32,
        /// `iCursorOffsetY` (Xbox PDB).
        0x064 iCursorOffsetY: i32,
        /// `iCurrentPickIndex` (Xbox PDB).
        0x078 iCurrentPickIndex: i32,
        /// `bDebugTextVisible` (Xbox PDB).
        0x07c bDebugTextVisible: u8,
        /// `bShowMouse` (Xbox PDB).
        0x07d bShowMouse: u8,
        /// `pInterfaceRoot` (Xbox PDB): `NiNode *`.
        0x080 pInterfaceRoot: u32,
        /// `pCursorRoot` (Xbox PDB): `NiNode *`.
        0x084 pCursorRoot: u32,
        /// `pPlayerRoot` (Xbox PDB).
        0x088 pPlayerRoot: u32,
        /// `spInterfaceAccum` (Xbox PDB): `NiPointer<BSShaderAccumulator>`.
        0x08c spInterfaceAccum: u32,
        /// `sp3dInterfaceAccum` (Xbox PDB).
        0x090 sp3dInterfaceAccum: u32,
        /// `pShadowNode` (Xbox PDB): `ShadowSceneNode *`.
        0x094 pShadowNode: u32,
        /// `pUIPlayerNode` (Xbox PDB): `ShadowSceneNode *`.
        0x098 pUIPlayerNode: u32,
        /// `pMenusRoot` (Xbox PDB): the root `Tile`.
        0x09c pMenusRoot: u32,
        /// `pStringRoot` (Xbox PDB): the tile of the globals file.
        0x0a0 pStringRoot: u32,
        /// `pDebugTextRoot` (Xbox PDB): `NiNode *`.
        0x0a4 pDebugTextRoot: u32,
        /// `fOneToOneDistance` (Xbox PDB).
        0x0a8 fOneToOneDistance: f32,
        /// `spAlphaProp` (Xbox PDB): `NiPointer<NiAlphaProperty>`.
        0x0ac spAlphaProp: u32,
        /// `bNeedToUpdate` (Xbox PDB).
        0x0b0 bNeedToUpdate: u8,
        /// `iCharHit` (Xbox PDB).
        0x0b2 iCharHit: u16,
        /// `pTargetReticle` (Xbox PDB).
        0x0b4 pTargetReticle: u32,
        /// `pSafeZone` (Xbox PDB).
        0x0b8 pSafeZone: u32,
        /// `pMouseOverTarget` (Xbox PDB).
        0x0bc pMouseOverTarget: u32,
        /// `iLastXDefault` (Xbox PDB).
        0x0c0 iLastXDefault: u32,
        /// `bPreLoadMainMenus` (Xbox PDB).
        0x0c8 bPreLoadMainMenus: u8,
        /// `bFirstChanceLoad` (Xbox PDB).
        0x0c9 bFirstChanceLoad: u8,
        /// `pOverTileTarget`, `pOverTileMenu`, `pDragOverTileTarget`,
        /// `pDragOverTileMenu` (Xbox PDB).
        0x0cc pOverTileTarget: u32,
        0x0d0 pOverTileMenu: u32,
        0x0d4 pDragOverTileTarget: u32,
        0x0d8 pDragOverTileMenu: u32,
        /// `bFullHelp` (Xbox PDB).
        0x0dd bFullHelp: u8,
        /// `cLastMessageButtonClicked` (Xbox PDB).
        0x0e4 cLastMessageButtonClicked: u8,
        /// `fpResult` (Xbox PDB).
        0x0e8 fpResult: u32,
        /// `bTextureRelease` (Xbox PDB).
        0x0ec bTextureRelease: u8,
        /// `bMouseInMotion` (Xbox PDB).
        0x0ed bMouseInMotion: u8,
        /// `pPickRef` (Xbox PDB).
        0x0f0 pPickRef: u32,
        /// `pReticleRef` (Xbox PDB).
        0x0f4 pReticleRef: u32,
        /// `pCrossHairRef` (Xbox PDB).
        0x0f8 pCrossHairRef: u32,
        /// `pActivateRef` (Xbox PDB).
        0x0fc pActivateRef: u32,
        /// `pTelekinesisRef` (Xbox PDB).
        0x100 pTelekinesisRef: u32,
        /// `bFuzzyActivatePick` (Xbox PDB).
        0x110 bFuzzyActivatePick: u8,
        /// `iEnterStack` (Xbox PDB): ten words on PC.
        0x114 iEnterStack: u32,
        /// `pViewCaster` (Xbox PDB).
        0x13c pViewCaster: u32,
        /// `bClickMultithreaded` (Xbox PDB).
        0x148 bClickMultithreaded: u8,
        /// `bShiftDown` (Xbox PDB).
        0x149 bShiftDown: u8,
        /// `iModifierKeys` (Xbox PDB).
        0x14c iModifierKeys: i32,
        /// `iRepeatingKey` (Xbox PDB).
        0x150 iRepeatingKey: i32,
        /// `uKeyDownTime` (Xbox PDB).
        0x154 uKeyDownTime: u32,
        /// `iLastGamepadEvent` (Xbox PDB).
        0x15c iLastGamepadEvent: i32,
        /// `uGamepadRepeatStartTime` (Xbox PDB).
        0x160 uGamepadRepeatStartTime: u32,
        /// `pTimers` (Xbox PDB): the head [`Timer`].
        0x164 pTimers: u32,
        /// `bIsInRenderedMenu` (Xbox PDB).
        0x168 bIsInRenderedMenu: u8,
        /// `pCurrentRenderedMenu` (Xbox PDB).
        0x16c pCurrentRenderedMenu: u32,
        /// `bMouseOverRenderedMenu` (Xbox PDB).
        0x170 bMouseOverRenderedMenu: u8,
        /// `pPipboy` (Xbox PDB): `FOPipboyManager *`.
        0x174 pPipboy: u32,
        /// PC only: float the constructor sets to 0.
        0x4ac field_4ac: f32,
        /// PC only: float the constructor sets to 0.
        0x4b0 field_4b0: f32,
        /// PC only: word the constructor sets to 0.
        0x4b8 field_4b8: u32,
        /// PC only: a mode word; `3` is tested by `00709c00`.
        0x4bc field_4bc: u32,
        /// PC only: word the constructor sets to 0.
        0x4c0 field_4c0: u32,
        /// PC only: byte the constructor sets to 0.
        0x4cc field_4cc: u8,
        /// PC only: byte the constructor sets to 0.
        0x4cd field_4cd: u8,
        /// PC only: float the constructor sets to 1.0.
        0x4d0 field_4d0: f32,
    }
}

layout! {
    /// An unnamed text-entry line (constructed by `00716980`; the menu
    /// console embeds one at `+0x34`), 0x24 bytes. Two `BSStringT`s open it:
    /// the text at `+0` and the copy shown on screen, with the caret in it,
    /// at `+8`.
    pub struct TextEntry: 0x24 {
        /// Index of the caret in the text.
        0x10 cursor: i32,
        /// Longest width the text may have (`-1` is no limit).
        0x14 max_width: i32,
        /// Word the constructor sets to 1.
        0x18 field_18: u32,
        /// Tick count of the last caret blink.
        0x1c last_blink_time: u32,
        /// Caret phase: the shown caret is `|` when set, `0x7f` when clear.
        0x20 caret_phase: u8,
        /// Whether the entry takes keys and shows a caret.
        0x21 active: u8,
        /// Set aside by every key; when set, the next editing key first
        /// empties the text.
        0x22 clears_text_on_edit: u8,
    }
}

layout! {
    /// `InterfaceManager::Timer` (Xbox PDB), 0x14 bytes: a node of the timer
    /// list that `pTimers` heads.
    pub struct Timer: 0x14 {
        /// `pIndex` (Xbox PDB).
        0x00 pIndex: u32,
        /// `fElapsed` (Xbox PDB).
        0x04 fElapsed: f32,
        /// `fEnd` (Xbox PDB).
        0x08 fEnd: f32,
        /// `pPrev` (Xbox PDB).
        0x0c pPrev: u32,
        /// `pNext` (Xbox PDB).
        0x10 pNext: u32,
    }
}

/// The interface manager singleton (a pointer to the object).
pub(crate) const MANAGER_SINGLETON: u32 = 0x011d_8a80;
/// `bHas360Controller` (Xbox PDB, static): set by `Initialize` from
/// `XInputGetState`.
pub(crate) const HAS_360_CONTROLLER: u32 = 0x011d_8a84;
/// `fCurrAlphaDPS`, `bAlphaGoingDown`, `iLastDPSFadeTime` (Xbox PDB, statics
/// of the manager, matched by type and the constructor's initial values).
pub(crate) const CURR_ALPHA_DPS: u32 = 0x011d_8a68;
pub(crate) const ALPHA_GOING_DOWN: u32 = 0x011d_8a50;
pub(crate) const LAST_DPS_FADE_TIME: u32 = 0x011d_8a64;
/// The `"...\InterfaceManager.cpp"` path the scope guard is given.
pub(crate) const SOURCE_FILE: u32 = 0x0106_ef50;
/// `"MenuRoot"` and `"Menu3DRoot"`.
pub(crate) const MENU_ROOT_NAME: u32 = 0x0106_ef34;
pub(crate) const MENU_3D_ROOT_NAME: u32 = 0x0106_ef40;
/// `"Cursor"`.
const CURSOR_NAME: u32 = 0x0106_f010;
/// `"Data\Menus\globals.xml"`.
const GLOBALS_XML_PATH: u32 = 0x0106_eff8;
/// UI Organizer's patch in [`interface_manager_initialize`] (`0070A049`: the new manager stored,
/// then `UIOLoad`): a seam of `crates/uio`, read only while [`Engine::uio`] is on.
pub const UIO_LOAD_SITE: u32 = 0x0070_a049;
/// `"_background_fill_alpha"` and `"_Has360Controller"`.
const BACKGROUND_FILL_ALPHA_NAME: u32 = 0x0106_efe0;
const HAS_360_CONTROLLER_NAME: u32 = 0x0106_efcc;
/// `"InterfaceManager: DebugText Root"`.
const DEBUG_TEXT_ROOT_NAME: u32 = 0x0106_efa8;
/// `255.0` (`double`).
const TWO_FIFTY_FIVE: u32 = 0x0101_e568;
/// `2.0` (`double`).
const TWO: u32 = 0x0101_1590;
/// The 16:10 aspect ratio, `1.6000000238` (`double`, the `float` 1.6), and
/// `0.6000000238` (`double`, the `float` 0.6), which `1 / ratio` is compared with:
/// the 5:3 test (`1.666..`).
const WIDESCREEN_RATIO: u32 = 0x0106_efa0;
const WIDESCREEN_INVERSE_RATIO: u32 = 0x0102_90b8;
/// The angle (`float`) the one-to-one distance is derived from.
const ONE_TO_ONE_ANGLE: u32 = 0x0106_ef4c;
/// The `float` the cursor node's look direction takes as its second
/// component (`-1.0`).
const CURSOR_DIRECTION_Y: u32 = 0x0101_2054;

/// `XInputGetState(user, state)` (`stdcall`); 0 means a controller answered.
const XINPUT_GET_STATE: u32 = 0x009f_996e;
/// `operator new(size)` and `operator delete(block)`.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `NiAlloc(size)` (the Gamebryo allocator, `cdecl`).
const NI_ALLOC: u32 = 0x00aa_13e0;
/// Scope guard constructor `(guard, 0xd, 1, source file, line)` and
/// destructor.
const SCOPE_GUARD_BEGIN: u32 = 0x0040_4eb0;
const SCOPE_GUARD_END: u32 = 0x0040_4ee0;
/// `NiPointer<T>` members, called on the embedded pointer: constructor from
/// a pointer (adds a reference), assignment (releases the old pointer),
/// `get` and destructor.
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_DESTROY: u32 = 0x0045_cec0;
/// Constructor / destructor of an embedded `BSSimpleList`.
const SIMPLE_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const SIMPLE_LIST_DESTROY: u32 = 0x0046_ffb0;
/// Constructor of the struct the node update takes: `(this, float, byte,
/// byte)` stores the float and the two bytes and zeroes the rest (the
/// Gamebryo update data).
const NI_UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
/// Updates a node from that struct (`(node, &data)`).
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// `NiAVObject::UpdateProperties` (Xbox PDB).
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// `(node, bool)`: forwards to `0043b370(node, flag, 1)`; the cursor and
/// debug text roots are given 0 and 1 here.
const NODE_SET_FLAG: u32 = 0x0045_0f90;
/// `FOHUDEffectManager` constructor (Xbox PDB) and destructor.
const HUD_EFFECT_MANAGER_CONSTRUCT: u32 = 0x007f_7610;
const HUD_EFFECT_MANAGER_DESTROY: u32 = 0x007f_7790;
/// `FOVATSEffectManager` constructor (Xbox PDB) and destructor.
const VATS_EFFECT_MANAGER_CONSTRUCT: u32 = 0x007f_fec0;
const VATS_EFFECT_MANAGER_DESTROY: u32 = 0x0080_01b0;
/// `FOPipboyManager` constructor.
const PIPBOY_MANAGER_CONSTRUCT: u32 = 0x007f_7a70;
/// Tile trait setters, called on a tile: `(trait id, int)` (converted to
/// float and forwarded to [`TILE_SET_FLOAT`]), `(trait id, float, bool)` and
/// `(trait id, string, bool)`.
const TILE_SET_INT: u32 = 0x0070_0320;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_STRING: u32 = 0x00a0_1350;
/// `Tile::UpdateTile(bool)` (Xbox PDB).
const TILE_UPDATE_TILE: u32 = 0x00a0_4640;
/// `Tile::TextToTrait(name)` (Xbox PDB, `cdecl`): the trait id of a name.
const TILE_TEXT_TO_TRAIT: u32 = 0x00a0_1860;
/// `Tile::AddDirtyTile(tile)` (Xbox PDB, `cdecl`).
const TILE_ADD_DIRTY_TILE: u32 = 0x00a0_7690;
/// `Tile::UpdateAll(bool)` (Xbox PDB, `cdecl`).
const TILE_UPDATE_ALL: u32 = 0x00a0_4200;
/// `Tile::ReadFile(path)` (Xbox PDB).
const TILE_READ_FILE: u32 = 0x00a0_1b00;
/// `Tile::SetParent(parent, bool)` (Xbox PDB).
const TILE_SET_PARENT: u32 = 0x00a0_87d0;
/// `Tile::LoadTextTable` (Xbox PDB).
const TILE_LOAD_TEXT_TABLE: u32 = 0x009f_f970;
/// `Tile::FreeTraitList` (Xbox PDB).
const TILE_FREE_TRAIT_LIST: u32 = 0x00a0_0a30;
/// `Menu::RemoveFromXMLArchive(path, bool)` and `Menu::FreeXMLArchive`
/// (Xbox PDB).
const MENU_REMOVE_FROM_XML_ARCHIVE: u32 = 0x00a1_ca20;
const MENU_FREE_XML_ARCHIVE: u32 = 0x00a1_c800;
/// `InterfaceManager::GetScreenWidth` (Xbox PDB, `float` in `ST0`), and the
/// getters used next to it by `Init`.
const GET_SCREEN_WIDTH: u32 = 0x0071_5d40;
const GET_SCREEN_HEIGHT: u32 = 0x0071_5da0;
const GET_INTERFACE_MARGIN_A: u32 = 0x0071_77c0;
const GET_INTERFACE_MARGIN_B: u32 = 0x0071_7820;
const GET_INTERFACE_SCALE: u32 = 0x0070_7b60;
/// `InterfaceManager::CreateSceneGraph(parent, name, flag)` (Xbox PDB).
const CREATE_SCENE_GRAPH: u32 = 0x0071_2e90;
/// The root pointers `5bac70` and `5bac60` read (the parent each scene
/// graph is created under).
const SCENE_GRAPH_PARENT_3D: u32 = 0x005b_ac70;
const SCENE_GRAPH_PARENT: u32 = 0x005b_ac60;
/// `MenuManager::Instance(create)` (Xbox PDB, `cdecl`).
const MENU_MANAGER_INSTANCE: u32 = 0x0071_e290;
/// `NiAlphaProperty` constructor and the setters it is given: bit `0x1` of
/// the flag word, bit `0x2000`, the mask `0x1e` (source mode) and the mask
/// `0x1e0` (destination mode).
const ALPHA_PROPERTY_CONSTRUCT: u32 = 0x0043_91c0;
const ALPHA_PROPERTY_SET_BLEND: u32 = 0x0049_ed90;
const ALPHA_PROPERTY_SET_NO_SORTER: u32 = 0x0063_6000;
const ALPHA_PROPERTY_SET_SOURCE_MODE: u32 = 0x0043_9340;
const ALPHA_PROPERTY_SET_DESTINATION_MODE: u32 = 0x0043_9390;
/// `BSShaderAccumulator::BSShaderAccumulator(this, 100 or 99, 1, 0x2f7)`
/// (Xbox PDB) and its two single-word setters (`+0x194`, `+0x19c`).
const SHADER_ACCUMULATOR_CONSTRUCT: u32 = 0x00b6_60d0;
const SHADER_ACCUMULATOR_SET_194: u32 = 0x004a_1020;
const SHADER_ACCUMULATOR_SET_19C: u32 = 0x004a_1040;
/// `ShadowSceneNode::ShadowSceneNode` (Xbox PDB) and
/// `BSShaderManager::SetShadowSceneNode(this, slot)` (Xbox PDB).
const SHADOW_SCENE_NODE_CONSTRUCT: u32 = 0x00b5_e0f0;
const SET_SHADOW_SCENE_NODE: u32 = 0x0070_b760;
/// Constructors of the objects the manager owns: the 0xc-byte view caster
/// and the 0x3c-byte root tile.
const VIEW_CASTER_CONSTRUCT: u32 = 0x0063_19e0;
const MENU_ROOT_TILE_CONSTRUCT: u32 = 0x0070_9840;
/// Reads the word at `+0x14` of the object at `011f6394` (the tick count
/// the fade code compares with).
const FADE_CLOCK_READ: u32 = 0x0082_5c00;
const FADE_CLOCK: u32 = 0x011f_6394;
/// `cdecl(float) -> ST0` wrappers of the two functions the one-to-one
/// distance is computed from.
const ANGLE_FUNCTION_A: u32 = 0x004e_44b0;
const ANGLE_FUNCTION_B: u32 = 0x004e_4470;
/// Setters of the pointer `5585e0` / `703060` and the font manager.
const FONT_MANAGER_INIT: u32 = 0x00a1_67c0;
const SYSTEM_COLOR_MANAGER_GET_INSTANCE: u32 = 0x0071_8b60;
const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NODE_SET_NAME: u32 = 0x00a5_b950;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTROY: u32 = 0x0043_81b0;
const FOG_PROPERTY_CONSTRUCT: u32 = 0x00bb_8180;
const TILE_IMAGE_NODE: u32 = 0x0056_c7f0;
const NODE_SET_TRANSLATE: u32 = 0x004b_c1f0;
const GET_FRAME_SCENE_NODE: u32 = 0x007f_a950;
const GET_SECOND_SCENE_NODE: u32 = 0x0055_85e0;
const SET_DEBUG_TEXT_VISIBLE: u32 = 0x0070_3060;
const GET_DESKTOP_WIDTH: u32 = 0x0070_6e50;
const GET_DESKTOP_HEIGHT: u32 = 0x0070_6e20;
const STRING_LIST_SET_LIMIT: u32 = 0x0045_ce80;
const LOADING_MENU_CREATE: u32 = 0x0070_5e00;
const HAS_360_CONTROLLER_GETTER: u32 = 0x004b_71d0;
const FLOAT_HOLDER_GET: u32 = 0x0040_3e20;
const STRING_HOLDER_GET: u32 = 0x0040_3df0;
const HUD_MAIN_MENU_CREATE: u32 = 0x0076_bfe0;
const HUD_MAIN_MENU_SET_MENU_MODE: u32 = 0x0077_1700;

/// Runs `body` between the scope guard's constructor and destructor. The
/// guard is a 4-byte local that the game builds with the source file and
/// line (`00404eb0`) and tears down on every exit (`00404ee0`).
pub(crate) fn with_scope_guard<R>(
    e: &mut Engine,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0xdu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(line)
            )
        );
        let result = body(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        result
    })
}

/// `new T` followed by `T::T(...)`: allocates `size` bytes through
/// `allocator` and runs `construct` on the block, or yields null when the
/// allocation fails.
fn construct_new(
    e: &mut Engine,
    allocator: u32,
    size: u32,
    construct: impl FnOnce(&mut Engine, Ptr) -> Ptr,
) -> Ptr {
    let block: Ptr = e.call(allocator, &args![size]).ptr();
    if block.is_null() {
        Ptr::NULL
    } else {
        construct(e, block)
    }
}

/// `delete object` through the virtual destructor (slot 0, flag 1).
fn delete_virtual(e: &mut Engine, object: u32) {
    e.vcall(object, 0, &args![1u32]);
}

fn tile_set_int(e: &mut Engine, tile: u32, trait_id: u32, value: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

fn tile_set_float(e: &mut Engine, tile: u32, trait_id: u32, value: f32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value),
            crate::word_as(1u32)
        )
    );
}

/// The object a `NiPointer` member at `member` holds.
fn ni_pointer_get(e: &mut Engine, member: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member))
}

// Addresses used by the functions of this file (see each function).
const DEBUG_TEXT_SHUTDOWN: u32 = 0x00a0_dae0;
const FONT_MANAGER_SHUTDOWN: u32 = 0x00a1_6850;
/// A member function whose body only stores `this` (it does nothing).
const EMPTY_MEMBER_FUNCTION: u32 = 0x0048_3710;
/// Byte set while the root tiles are deleted.
const TILE_DELETING: u32 = 0x011d_8909;
const MENU_MANAGER_SHUTDOWN: u32 = 0x0071_e360;
const FREE_TIMERS: u32 = 0x0071_6450;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_AT_011D8B54: u32 = 0x011d_8b54;
const STATIC_OBJECT_SHUTDOWN_A: u32 = 0x0071_8bf0;
const MESSAGE_MENU_SHUTDOWN: u32 = 0x007a_a480;
const CLEAR_TEMP_MODEL: u32 = 0x0070_7820;
const START_MENU_SHUTDOWN: u32 = 0x007c_e6b0;
const STATIC_OBJECT_SHUTDOWN_B: u32 = 0x0071_3c00;
const FLOAT_HOLDER_BACKGROUND: u32 = 0x011d_3174;
const STRING_HOLDER_A: u32 = 0x011d_475c;
const STRING_HOLDER_B: u32 = 0x011f_3368;
const STRING_LIST_A: u32 = 0x011d_eec0;
const STRING_LIST_B: u32 = 0x011d_8d44;
/// `BSFogProperty` setter of two floats (`+0x2c`, `+0x30`).
const SET_FOG_RANGE: u32 = 0x005b_f9a0;
/// The global the `Controls` object is found from, and the getter.
const CONTROLS_OWNER: u32 = 0x011d_ea0c;
const CONTROLS_GET: u32 = 0x0087_7720;
/// `Controls::ClearKeystrokes` (Xbox PDB).
const CLEAR_KEYSTROKES: u32 = 0x00a2_37b0;
/// `MenuConsole::Instance(create)` (Xbox PDB, `cdecl`) and
/// `MenuConsole::OnEnterMenuMode` (Xbox PDB).
const MENU_CONSOLE_INSTANCE: u32 = 0x0071_b160;
/// The manager object itself (`004b7210`, the word at `011d8a80`).
const GET_MANAGER: u32 = 0x004b_7210;
/// `BSAudio::QInstance` (Xbox PDB) and the pause functions called on it.
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_UNPAUSE_TYPE_6: u32 = 0x0070_bc00;
const AUDIO_UNPAUSE_TYPE_4000_0000: u32 = 0x0070_bbc0;
/// True when the manager's mode word is not 1 (`007023a0`).
const MENU_MODE_IS_NOT_ONE: u32 = 0x0070_23a0;

// Globals, objects and callees used by `Idle` and the gamepad/pick code.
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
const LAST_MENU_MODE: u32 = 0x0119_f530;
const CONTROLLER_STATE: u32 = 0x011d_8a6c;
const LAST_HAS_CONTROLLER: u32 = 0x011d_8c70;
const LAST_HAS_CONTROLLER_GUARD: u32 = 0x011d_8c74;
const MESSAGE_TITLE_HOLDER: u32 = 0x011d_38b8;
const TEXT_HOLDER_CONTROLLER_WAS_SET: u32 = 0x011d_49b4;
const TEXT_HOLDER_CONTROLLER_WAS_CLEAR: u32 = 0x011d_2760;
const SHOW_MESSAGE_BOX: u32 = 0x0070_3e80;
const CONTROLLER_CHANGED: u32 = 0x0071_9630;
const PRELOAD_MAIN_MENUS: u32 = 0x0071_7660;
/// Controls object queries (see each use for the arguments).
const CONTROLS_QUERY_00A239E0: u32 = 0x00a2_39e0;
const CONTROLS_QUERY_00A23A50: u32 = 0x00a2_3a50;
const CONTROLS_QUERY_00A24660: u32 = 0x00a2_4660;
const CONTROLS_QUERY_00A24180: u32 = 0x00a2_4180;
const CONTROLS_QUERY_00A238A0: u32 = 0x00a2_38a0;
const CONTROLS_AXIS_00A23390: u32 = 0x00a2_3390;
const CONTROLS_NEXT_EVENT: u32 = 0x00a2_3820;
const CONTROLS_CLEAR_USER_ACTIONS: u32 = 0x00a2_53d0;
const GET_PIPBOY: u32 = 0x0070_4370;
const PIPBOY_UPDATE_LIGHT_EFFECT: u32 = 0x007f_a540;
const HUD_EFFECTS_UPDATE: u32 = 0x007f_7830;
const VATS_EFFECTS_UPDATE: u32 = 0x0080_0370;
const GAME_STATE_ID: u32 = 0x0045_8030;
const CONDITION_CHECK_005A03F0: u32 = 0x005a_03f0;
const PLAYER_FLAG_00950090: u32 = 0x0095_0090;
const ACTOR_GET_IRON_SIGHTS: u32 = 0x008b_bc10;
const WEAPON_STATE_OBJECT: u32 = 0x011f_2250;
const HUD_SET_MENU_MODE: u32 = 0x0077_1700;
const GET_ENTER_STACK_TOP: u32 = 0x0071_4f00;
const QUERY_00719AE0: u32 = 0x0071_9ae0;
const ACTION_00718930: u32 = 0x0071_8930;
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
const IS_TOP_MENU_FADED_IN: u32 = 0x0070_24e0;
/// Takes no `this`: none of its 8 exe callers (0070c72c ...) sets ECX for it.
const IS_PIPBOY_MENU_TOPMOST: u32 = 0x0071_7920;
const OBJECT_FLAG_0070ED80: u32 = 0x0070_ed80;
const PIPBOY_MENU_CLASS: u32 = 0x0070_ede0;
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const IS_CONSOLE_VISIBLE: u32 = 0x0070_3d50;
const IS_IN_GAME_LOADING_MENU_OPEN: u32 = 0x0070_5ea0;
const XUI_IS_UP: u32 = 0x0070_edf0;
const GET_MOUSE_OVER_TARGET: u32 = 0x0097_ae90;
const TILE_IS_VISIBLE: u32 = 0x00a0_40a0;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const GET_DEFAULT_FOCUS: u32 = 0x0071_5ca0;
const CONSOLE_PRIMARY_DOWN: u32 = 0x004a_4020;
const FRAME_TIME_GETTER: u32 = 0x0084_d030;
const GET_SCREEN_SCALE: u32 = 0x0070_ecb0;
const NI_POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const GET_MENU_HEIGHT: u32 = 0x0071_7860;
const PIPBOY_MARGIN: u32 = 0x0106_f070;
const TILE_GET_VALUE: u32 = 0x00a0_11b0;
const TILE_GET_VALUE_Q: u32 = 0x00a0_0e90;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const PICK_TILE: u32 = 0x0071_26c0;
const DO_LEAVE: u32 = 0x0071_7ef0;
const DO_ENTER: u32 = 0x0071_7e70;
const DO_WHEEL_MOVE: u32 = 0x0071_8080;
const SET_CURSOR_OFFSET_X: u32 = 0x009e_3360;
const SET_CURSOR_OFFSET_Y: u32 = 0x008d_8500;
const GET_CURSOR_OFFSET_X: u32 = 0x005f_5f80;
const GET_CURSOR_OFFSET_Y: u32 = 0x0070_ec90;
const TILE_GET_POSITION_X: u32 = 0x00a0_13d0;
const TILE_GET_POSITION_Y: u32 = 0x00a0_1440;
const TILE_PLAY_TILE_SOUND: u32 = 0x00a0_b110;
const TILE_CHILD_LIST_FIND: u32 = 0x0049_c680;
const CLEAR_MOUSE_OVER_TARGET: u32 = 0x0070_6cb0;
const GET_WHEEL_STEPS: u32 = 0x0070_ec70;
const PICK_LIST_COUNT: u32 = 0x005a_e380;
const MENU_STATE: u32 = 0x0059_bb30;
const FTOL: u32 = 0x00ec_62c0;
const RENDERED_MENU_OR_PIPBOY: u32 = 0x0070_7af0;
const MENU_FLAG_QUERY_004A4040: u32 = 0x004a_4040;
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const UI_MENU_MODE_SOUND: u32 = 0x0106_f060;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SET_STATS_MENU_VISIBLE: u32 = 0x0070_4c10;
const SET_INVENTORY_MENU_VISIBLE: u32 = 0x0070_48f0;
const SET_MAP_MENU_VISIBLE: u32 = 0x0070_4170;
const MENU_CONSOLE_IDLE: u32 = 0x0071_b210;
const KEY_REPEAT_RESET: u32 = 0x0071_66f0;
const TRANSLATE_KEY_EVENT: u32 = 0x0071_54b0;
const KEY_REPEAT_00716730: u32 = 0x0071_6730;
const MODIFIER_FOUR_DOWN: u32 = 0x0070_ecf0;
const GET_FRONTMOST_MENU: u32 = 0x0072_0e60;
const FORMAT_STRING: u32 = 0x0040_6d00;
const FORMAT_PC_BUTTON: u32 = 0x0106_f04c;
const PC_BUTTON_PREFIX: u32 = 0x0106_f054;
const TILE_GET_STRING: u32 = 0x00a0_11f0;
const TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
const PLAY_MENU_SOUND: u32 = 0x0071_7280;
const SHOW_ICON_MESSAGE: u32 = 0x0070_52f0;
const MESSAGE_HOLDER_19: u32 = 0x011d_4cb4;
const MESSAGE_HOLDER_1A: u32 = 0x011d_3fd0;
const MESSAGE_ICON_SIZE: u32 = 0x0101_62c0;
const MESSAGE_ICON_PATH: u32 = 0x0102_08a0;
const CONSOLE_KEY_FLAG_GET: u32 = 0x0070_ed10;
const CONSOLE_KEY_FLAG_SET: u32 = 0x0070_ed20;
const MENU_CONSOLE_TOGGLE_VISIBLE: u32 = 0x0071_d580;
const ADD_TO_ENTER_STACK: u32 = 0x0071_4d90;
const POP_FROM_ENTER_STACK: u32 = 0x0071_4fd0;
const MENU_MANAGER_IS_MENU_OPEN: u32 = 0x0072_0f90;
const START_MENU_ALLOWED: u32 = 0x0119_f348;
const START_MENU_CLOSE: u32 = 0x007c_e7a0;
const START_MENU_CREATE: u32 = 0x007c_b7d0;
const START_MENU_SETTING: u32 = 0x011c_3ea4;
const QUEUE_PENDING_00070EC00: u32 = 0x0070_ec00;
const QUEUE_MENU_CREATE: u32 = 0x0070_9470;
const DEBUG_TEXT_UPDATE: u32 = 0x00a0_df80;
const MENU_LOOP_ABORT: u32 = 0x011d_8a85;
const LIST_NEXT_ELEMENT: u32 = 0x0057_cbe0;
const CHECK_MENU_BUTTON: u32 = 0x0071_7a40;
const CLEAR_MENU_BUTTON: u32 = 0x0071_7de0;
const TUTORIAL_MANAGER_UPDATE: u32 = 0x0071_82e0;
const GET_MENUS_ROOT: u32 = 0x0058_6150;
const LEVEL_UP_MENU_CREATE: u32 = 0x0078_4c80;
const CURSOR_STRING_PENDING: u32 = 0x011d_8904;
const LEVEL_UP_MENU_PENDING: u32 = 0x011d_8905;
const PLAYER_CAST_EAT_DRINK_ITEMS: u32 = 0x0095_d090;
const PLAYER_CAST_QUEUED_ENCHANTMENTS: u32 = 0x0095_ec40;
// `UpdatePipboy`.
const CONTAINER_MENU_CLOSE: u32 = 0x0075_b750;
const RENDERED_MENU_CLOSE: u32 = 0x007f_fd50;
const ACTOR_GET_ANIM_ACTION: u32 = 0x008a_7570;
const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
const PLAYER_FORCE_TEMP_1ST_PERSON: u32 = 0x0095_0460;
const ANIMATION_PLAY_GROUP: u32 = 0x0049_4740;
const GET_PIPBOY_STATIC: u32 = 0x0070_5990;
const PIPBOY_FADE_LIGHT_EFFECT: u32 = 0x007f_a7a0;
const PIPBOY_ACCESS_UP_SOUND: u32 = 0x0106_f0c4;
const IMAGE_SPACE_GET_HIT: u32 = 0x005d_2860;
const IMAGE_SPACE_STOP: u32 = 0x0052_9c90;
const PLAYER_STATE_00962590: u32 = 0x0096_2590;
const INTERFACE_SHOW_MENUS: u32 = 0x0070_3500;
const ANIMATION_GET_SEQUENCE: u32 = 0x0049_1040;
const MAP_MENU_NEEDS_TIDY: u32 = 0x007a_1750;
const MAP_MENU_TIDY: u32 = 0x0079_ffb0;
const PLAYER_IS_PIPBOY_ACTIVE: u32 = 0x0096_7ae0;
const ANIMATION_GROUP_ID: u32 = 0x0043_01b0;
const MAP_MENU_CLEAR_MAP_MEMORY: u32 = 0x007a_1490;
const RELOAD_DYNAMIC_IDLE_ON_1ST_PERSON: u32 = 0x0092_1250;
const ACTOR_IS_WEAPON_DRAWN: u32 = 0x008a_16d0;
const WEAPON_TYPE_INDEX: u32 = 0x0044_6390;
const WEAPON_TABLE: u32 = 0x0118_a838;
const CLEAR_GUN_WOBBLE: u32 = 0x008d_6a80;
const ANIMATION_NODE: u32 = 0x0055_85e0;
const SEQUENCE_END_TIME: u32 = 0x0063_9aa0;
const ANIMATION_ZERO_GLOBAL_TRANSFORM: u32 = 0x0048_f7f0;
const ANIM_GROUP_GET_TIME: u32 = 0x005f_3780;
const ANIMATION_UPDATE: u32 = 0x0049_1180;
const ANIMATION_UPDATE_BIP_ONLY: u32 = 0x0049_bca0;
const ANIMATION_UPDATE_SCENE_GRAPH_NO_CONTROLLER: u32 = 0x0049_3bd0;
const IDLE_MANAGER_BUSY: u32 = 0x011c_ab24;
const LOG_WARNING: u32 = 0x005b_5e40;
const MISSING_DYNAMIC_IDLE_MESSAGE: u32 = 0x0106_f078;
const PIPBOY_MANAGER_UPDATE: u32 = 0x007f_8a80;
const ENTER_RENDERED_MENU: u32 = 0x0071_81d0;
const PLAYER_QUERY_005737E0: u32 = 0x0057_37e0;
const PLAYER_QUERY_004EAF60: u32 = 0x004e_af60;
const PLAYER_QUERY_0093A740: u32 = 0x0093_a740;
const PLAYER_QUERY_005721E0: u32 = 0x0057_21e0;
const HOT_KEYS_OWNER: u32 = 0x011d_96c0;
const TILE_IS_ACCEPTING_EVENTS: u32 = 0x0071_6910;
const PLAYER_BUSY_FLAG: u32 = 0x011e_0780;
const WEAPON_STATE_FLOAT: u32 = 0x008d_1cf0;
const FLAGS_OWNER_8804: u32 = 0x011d_8804;
const FLAGS_QUERY_00701450: u32 = 0x0070_1450;
// `GetTopGamepadButton` and `DoGamepadEvent`.
const REPEAT_DELAY_HOLDER_FAST: u32 = 0x011d_8aa4;
const REPEAT_DELAY_HOLDER_FIRST: u32 = 0x011d_8b38;
const DO_GAMEPAD: u32 = 0x0071_7f80;
const KEY_REPEAT_00705B10: u32 = 0x0070_5b10;
const LIST_PREVIOUS_ELEMENT: u32 = 0x0068_3520;
const SCAN_FOR_MAX_FOCUS: u32 = 0x0071_60f0;
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
const TILE_GET_FIRST_REF_COPY: u32 = 0x00a0_3f70;
const LIST_PUSH_FRONT_005AE3D0: u32 = 0x005a_e3d0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
// `00710880`.
const NI_PICK_CONSTRUCT: u32 = 0x00e9_8f20;
const NI_PICK_DESTRUCT: u32 = 0x00e9_8fa0;
const NI_PICK_SET_FLAG: u32 = 0x0045_8b30;
const PICK_ROOT_OWNER: u32 = 0x011d_ea10;
const NI_PICK_SET_ROOT: u32 = 0x0070_5fc0;
const NI_PICK_SET_MODE: u32 = 0x006e_cd40;
const GET_SCENE_GRAPH: u32 = 0x0045_c670;
const SCENE_GRAPH_SET_CAMERA_FOV: u32 = 0x00c5_2020;
const SCENE_GRAPH_GET_CAMERA: u32 = 0x0066_29f0;
const CAMERA_BUILD_PICK_RAY: u32 = 0x00a7_1080;
const NI_PICK_PICK_OBJECTS: u32 = 0x00e9_8e20;
const NI_PICK_GET_RESULTS: u32 = 0x0050_0940;
const RESULTS_COUNT: u32 = 0x0044_edb0;
const RESULTS_GET: u32 = 0x0096_8670;
const RESULT_OBJECT: u32 = 0x0045_8b50;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const LIST_ADD: u32 = 0x0090_5820;
// `DisplayCurrentPickRef`.
const GET_SETTING_VALUE: u32 = 0x0043_d4d0;
const DEBUG_TEXT_TOP_SETTING: u32 = 0x011d_ebac;
const FONT_LEVEL_SETTING: u32 = 0x011f_33c8;
const FONT_MANAGER_GET: u32 = 0x005b_d5b0;
const FONT_MANAGER_GET_FONT: u32 = 0x005b_d5c0;
const FONT_HEIGHT: u32 = 0x005b_d580;
const SET_PICK_REF_DISPLAY: u32 = 0x0071_4d70;
const REFR_NAME: u32 = 0x0055_d520;
const FORMAT_INTO_STRING: u32 = 0x0040_6f60;
const FORMAT_NAME_AND_ID: u32 = 0x0103_a1c8;
const DEBUG_TEXT_X: u32 = 0x0103_a1c4;
const DEBUG_TEXT_INSTANCE: u32 = 0x00a0_d9e0;
const DEBUG_TEXT_PRINT: u32 = 0x00a0_f8b0;
const EMPTY_TEXT: u32 = 0x0101_1584;
const DEBUG_TEXT_BOTTOM: u32 = 0x011d_8c78;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTROY: u32 = 0x0040_37d0;
const REFR_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const EXTRA_GET_SCRIPT: u32 = 0x0041_8800;
const SCRIPT_NAME_FORMAT: u32 = 0x0106_f274;
const FURNITURE_FORMAT: u32 = 0x0106_f254;
const REFR_GET_OWNER: u32 = 0x0056_7790;
const OWNER_FORMAT: u32 = 0x0106_f23c;
const EXTRA_GET_COUNT: u32 = 0x0041_8770;
const COUNT_FORMAT: u32 = 0x0106_f230;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const FROM_TYPE: u32 = 0x0118_41cc;
const ACTOR_TYPE: u32 = 0x0118_46d4;
const ACTOR_PACKAGE_FORMAT: u32 = 0x0106_f208;
const ACTOR_FURNITURE_FORMAT: u32 = 0x0106_f1e8;
const REFR_IS_FURNITURE: u32 = 0x0056_8680;
const REFR_GET_ROTATION: u32 = 0x0043_0830;
const RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const HEADING_FORMAT: u32 = 0x0106_f1d4;
const MARKER_CONSTRUCT: u32 = 0x0050_9890;
const REFR_GET_MARKER_AT_INDEX: u32 = 0x0056_8500;
const MARKER_KIND: u32 = 0x0050_94b0;
const FURNITURE_GET_MARKER_ENABLED: u32 = 0x0050_9450;
const FURNITURE_IS_SIT_MARKER: u32 = 0x0050_9510;
const SIT_TEXT: u32 = 0x0106_4acc;
const SLEEP_TEXT: u32 = 0x0106_37d4;
const DISABLED_MARKER_FORMAT: u32 = 0x0106_f178;
const REFR_GET_SCALE: u32 = 0x0056_7400;
const FURNITURE_GET_MARKER_TARGET_OFFSET: u32 = 0x0050_9920;
const REFR_GET_MARKER_USED: u32 = 0x0056_7f80;
const USED_TEXT: u32 = 0x0106_f1cc;
const UNUSED_TEXT: u32 = 0x0106_f1c4;
const FURNITURE_GET_MARKER_ANGLE: u32 = 0x0050_99c0;
const MARKER_FORMAT: u32 = 0x0106_f190;
const REFR_GET_LOCK: u32 = 0x0056_9160;
const LOCK_IS_LOCKED: u32 = 0x0050_21a0;
const LOCKED_TEXT: u32 = 0x0106_0314;
const UNLOCKED_TEXT: u32 = 0x0106_f16c;
const LOCK_GET_LEVEL: u32 = 0x0043_09e0;
const LOCK_LEVEL_TABLE: u32 = 0x0118_4a98;
const LOCK_FORMAT: u32 = 0x0106_f15c;
const MAP_MARKER_GET_LOCATION_NAME: u32 = 0x0040_8da0;
const KEY_FORMAT: u32 = 0x0106_f150;
const REFR_GET_TELEPORT_DATA: u32 = 0x0056_8e50;
const DOOR_TELEPORT_GET_CELL: u32 = 0x0043_a2b0;
const UNKNOWN_TEXT: u32 = 0x0106_f148;
const PERSISTENT_TEXT: u32 = 0x0106_f13c;
const EXTRA_IS_PERSISTENT: u32 = 0x0041_d460;
const TELEPORT_FORMAT: u32 = 0x0106_f11c;
const REFR_FLAGS: u32 = 0x0057_2d10;
const STRING_COPY: u32 = 0x0040_6d30;
const FLAGS_PREFIX: u32 = 0x0106_f10c;
const STRING_APPEND: u32 = 0x0040_6d50;
const FLAG_TEXT_1: u32 = 0x0106_f100;
const FLAG_TEXT_2: u32 = 0x0106_f0f4;
const FLAG_TEXT_4: u32 = 0x0106_f0ec;
const FLAG_TEXT_8: u32 = 0x0106_f0d8;
const TRIM_TEXT: u32 = 0x0046_4f30;
// `007118d0`.
const CONTROLS_FLAG_00711E00: u32 = 0x0071_1e00;
const STICK_SCALE_HOLDER: u32 = 0x011d_8c5c;
const MOUSE_SETTING_00711DA0: u32 = 0x0071_1da0;
const MOUSE_SETTING_00711D80: u32 = 0x0071_1d80;
const MOUSE_LEVEL_00711D60: u32 = 0x0071_1d60;
const MOUSE_SETTING_00711DC0: u32 = 0x0071_1dc0;
const MOUSE_SETTING_00711DE0: u32 = 0x0071_1de0;
const NODE_TRANSLATION: u32 = 0x0043_c490;
const EDGE_RIGHT: u32 = 0x0071_1e40;
const EDGE_LEFT: u32 = 0x0071_1e20;
const EDGE_TOP: u32 = 0x0071_1e80;
const EDGE_BOTTOM: u32 = 0x0071_1e60;
const CURSOR_TILT_SCALE: u32 = 0x0106_f290;
const NODE_SET_TRANSLATE_VECTOR: u32 = 0x0044_0460;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MAX: u32 = 0x0040_4010;
const ABS: u32 = 0x00ec_7d40;
const MOUSE_LEVEL_DIVISOR: u32 = 0x0102_fc70;
const CURSOR_HORIZONTAL_SCALE: u32 = 0x0106_e960;
const CURSOR_VERTICAL_SCALE: u32 = 0x0106_e7f8;
const ONE_DOUBLE: u32 = 0x0101_2070;

// Callees and data of `00712450` .. `00714c20`.
/// `Tile::GetTileFromNode(node)` (Xbox PDB, `cdecl`): the tile a scene
/// graph node belongs to, or null.
const TILE_FROM_NODE: u32 = 0x00a0_1630;
/// The word at `+0x18` of a scene graph object: its parent.
const NODE_PARENT: u32 = 0x0096_11e0;
/// `cdecl(float) -> ST0`: a float wrapper of a CRT function (`00408860`
/// calls `00ec6cde` on a `double`); the fade code compares its result with
/// `1.0` and `0.0001`.
const FLOAT_WRAPPER_00408840: u32 = 0x0040_8840;
/// `NiAVObject::GetProperty(this, type)` (Xbox PDB).
const NODE_GET_PROPERTY: u32 = 0x00a5_9d30;
/// Returns the constant 3: the property type the fade and pick code ask
/// for.
const PROPERTY_TYPE_THREE: u32 = 0x0043_8220;
/// `(property, float)`: stores the faded value in the property.
const PROPERTY_SET_FADE: u32 = 0x0082_1600;
/// The number of children of a node, and the child at an index
/// (`(node, index)`).
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
/// `(node, index)`: the pointer held in the node's child array at `index`,
/// or null past the end.
const NODE_CHILD_POINTER: u32 = 0x0045_bc00;
/// `9000.0` (`double`): the fade value of a tile whose children are not
/// faded; `0.0001` (`double` of a `float`): the smallest fade that is not
/// zero.
const FADE_STOP_VALUE: u32 = 0x0106_f298;
const FADE_MINIMUM: u32 = 0x0103_2980;
/// The word at `+0x84` of the manager: `pCursorRoot`.
const CURSOR_ROOT_GETTER: u32 = 0x004f_d3c0;
/// `NiPick` byte setter `(pick, value)`: stores a byte at `+0x10`.
const NI_PICK_SET_BYTE_10: u32 = 0x0063_2d20;
/// `00408d60(holder)`: a pointer to the byte a setting holder keeps (the
/// address of a static zero when `holder` is null).
const SETTING_BYTE: u32 = 0x0040_8d60;
/// The setting holders the interface code reads.
const SETTING_HOLDER_011DB2CC: u32 = 0x011d_b2cc;
const SETTING_HOLDER_011D8BA0: u32 = 0x011d_8ba0;
const SETTING_HOLDER_011D8AB0: u32 = 0x011d_8ab0;
/// The byte that enables the custom viewport rectangle, and that
/// rectangle (four `float`s, `NiRect` `left right top bottom`, `0 1 1 0` by
/// default).
const VIEWPORT_RECT_ENABLED: u32 = 0x011f_9426;
const VIEWPORT_RECT: u32 = 0x011a_d840;
/// `NiRect<float>` constructor `(rect, left, right, top, bottom)`, returns
/// the rectangle.
const RECT_CONSTRUCT: u32 = 0x0041_4430;
/// `InterfaceManager::IsInPipboyMenu` (Xbox PDB) and
/// `InterfaceManager::IsCurrentRenderedMenuTopmost` (Xbox PDB).
const IS_IN_PIPBOY_MENU: u32 = 0x0071_78a0;
const IS_CURRENT_RENDERED_MENU_TOPMOST: u32 = 0x0071_7990;
/// `Interface::GetRealScreenWidth` (Xbox PDB, `ST0`), and the `float`
/// constant `00706e80` returns in `ST0`.
const REAL_SCREEN_WIDTH: u32 = 0x0070_6e40;
const SCREEN_WIDTH_CONSTANT: u32 = 0x0070_6e80;
/// The address `+0x9c` of a property (a rectangle of four `int`s).
const PROPERTY_RECT: u32 = 0x0050_d100;
/// Called on a node with no arguments (works on the node's array at
/// `+0x9c`); the result is not used.
const NODE_SIBLING_UPDATE: u32 = 0x004a_dd70;
/// The 16-bit word at `+0x18` of the pick result object.
const PICK_RESULT_HIT_WORD: u32 = 0x0047_d3d0;
/// `(node) -> bool`: calls `00456630(node, 1)`.
const NODE_FLAG_TEST_00456610: u32 = 0x0045_6610;
/// `112.0` (`double`): the value of the tile trait `0xfaa` of the menu tile
/// that makes the pick position scale by the manager's `+0x4d0`.
const PICK_SCALED_TILE_VALUE: u32 = 0x0106_ebd0;

// `CreateSceneGraph`.
/// Identity function (returns its first argument), called with `(name, 0)`.
const PASS_THROUGH: u32 = 0x0046_4f30;
/// `SceneGraph::SceneGraph(this, name, 0, 0)` (Xbox PDB).
const SCENE_GRAPH_CONSTRUCT: u32 = 0x0087_8610;
/// The renderer singleton (the word at `011f4748`).
const RENDERER_GET: u32 = 0x0043_c4b0;
/// `(camera, &matrix)`: sets the camera rotation from a 3x3 matrix.
const CAMERA_SET_ROTATION: u32 = 0x0043_fa80;
/// Width and height of the renderer (`ECX` is the renderer).
const RENDERER_WIDTH: u32 = 0x004d_ee10;
const RENDERER_HEIGHT: u32 = 0x004d_ee70;
/// `NiFrustum::NiFrustum(this, ortho)` (Xbox PDB) and
/// `NiCamera::SetViewFrustum(camera, &frustum)` (Xbox PDB).
const FRUSTUM_CONSTRUCT: u32 = 0x00a7_1b70;
const CAMERA_SET_FRUSTUM: u32 = 0x00a6_faf0;
/// The `FaderManager` object (the word at `011d8804`) and
/// `FaderManager::AddRoot(manager, graph, distance, flag)` (Xbox PDB).
const FADER_MANAGER: u32 = 0x011d_8804;
const FADER_ADD_ROOT: u32 = 0x0070_06c0;
/// The constants of the frustum: the aspect divisor (`double`), the top
/// (`float`), the far plane (`float`) and `0.5` (`double`); the width factor
/// is `CURSOR_HORIZONTAL_SCALE`.
const ASPECT_DIVISOR: u32 = 0x0102_1790;
const FRUSTUM_TOP: u32 = 0x0106_f2dc;
const FRUSTUM_FAR: u32 = 0x0102_2958;
const HALF: u32 = 0x0101_1588;
/// The field of view (`float`) a 3D scene graph's camera is given.
const FOV_3D: u32 = 0x0104_ef40;
/// `"InterfaceManager: Main Root"` and `"InterfaceManager: Cursor Root"`.
const MAIN_ROOT_NAME: u32 = 0x0106_f2c0;
const CURSOR_ROOT_NAME: u32 = 0x0106_f2a0;

// The render pass (`007134d0`, `00713fb0`).
/// `(process, word)` and `(process)`: push and pop of a culling
/// process's stack of accumulators (`+0x90`, `+0xbc`, `+0x94`).
const CULLING_PUSH: u32 = 0x00c4_f270;
const CULLING_POP: u32 = 0x00c4_f2d0;
/// The multithreaded rendering system (a constant address), its
/// `SetThreadStage(stage, 0x17)` (Xbox PDB), the wait `(stage, 0x17)`
/// and `AddAccumTask` (Xbox PDB, nine words).
const RENDERING_SYSTEM: u32 = 0x004e_a970;
const RENDERING_WAIT_STAGE: u32 = 0x00ba_3130;
const RENDERING_SET_STAGE: u32 = 0x00ba_30f0;
/// `BSCullingProcess::BSCullingProcess(this, word)` (Xbox PDB), its
/// destructor, and the setter `(process, accumulator)`.
const CULLING_PROCESS_CONSTRUCT: u32 = 0x004a_0eb0;
const CULLING_PROCESS_DESTRUCT: u32 = 0x004a_0f60;
const CULLING_SET_ACCUMULATOR: u32 = 0x004a_0fd0;
/// `BSShaderUtil::AccumulateScene(camera, scene, process)` (Xbox PDB,
/// `cdecl`) and the finishing `cdecl(camera, accumulator, 0)`.
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
const ACCUMULATE_FINISH: u32 = 0x00b6_c0d0;
/// `Interface::IsolateMenuElements(a, b)` (Xbox PDB, `cdecl`) and
/// `Interface::RestoreMenuElements` (Xbox PDB, `cdecl`).
const ISOLATE_MENU_ELEMENTS: u32 = 0x0070_2c80;
const RESTORE_MENU_ELEMENTS: u32 = 0x0070_2dd0;
/// `(manager) -> bool` of the interface unit.
const MENU_PREDICATE_007079F0: u32 = 0x0070_79f0;
/// `(renderer, camera)`.
const RENDERER_SET_CAMERA: u32 = 0x004e_9bb0;
const TILE_UPDATE_CHILDREN: u32 = 0x00a0_4620;
/// The device getter (`ECX` is the renderer; the device is a COM object,
/// so its methods get the device again as their first word) and the
/// renderer's state object getter.
const DEVICE_GET: u32 = 0x004d_c020;
const RENDERER_STATE_OBJECT: u32 = 0x004e_caf0;
/// `cdecl()` and `cdecl(7, 0)` of the renderer state code.
const RENDER_PASS_RESET: u32 = 0x00b6_b730;
const RENDER_PASS_SET_MODE: u32 = 0x00b6_b890;
/// `byte` getters of the renderer: is the pass active, is the clear
/// enabled.
const RENDER_PASS_ACTIVE: u32 = 0x004e_9510;
const RENDER_CLEAR_ENABLED: u32 = 0x004d_e080;
/// The clear colour object passed to the renderer's slot `0xac`.
const CLEAR_COLOR: u32 = 0x011a_9bd0;
/// `float`s of the two clear rectangles.
const CLEAR_RECT_ONE_TOP: u32 = 0x0102_6994;
const CLEAR_RECT_TWO_LEFT: u32 = 0x0103_40a4;
/// `(scene) -> object`: the object `DialoguePackage::GetTargetOfConversation`
/// (Xbox PDB name by identical-code folding) returns, here the source of
/// the culling process's word.
const CULLING_SOURCE_GET: u32 = 0x008d_80e0;
/// `() -> object`: the word at `011f5b04` (`WORKER_OBJECT`), and an
/// unnamed `cdecl()` that works on that object's queues; the render pass
/// calls it when the object's byte at `+0x1b0` is set.
const WORKER_GET: u32 = 0x0068_3a60;
const WORKER_FLUSH: u32 = 0x00a8_1a80;
const RENDER_STATE_004ECED0: u32 = 0x004e_ced0;
const RENDER_STATE_004ECB40: u32 = 0x004e_cb40;
const RENDER_STATE_004EB510: u32 = 0x004e_b510;
const RENDER_STATE_00714C40: u32 = 0x0071_4c40;

// Typed from 00709fd0
/// `InterfaceManager::Initialize` (Xbox PDB, static, `cdecl`): records
/// whether an Xbox 360 controller answers, creates the manager if there is
/// none, runs the first (`phase` 1, with `flag`) or second (`phase` 2)
/// initialization, and clears the sound and voice pause counters.
pub fn interface_manager_initialize(e: &mut Engine, phase: i32, flag: u8) {
    let state = e.with_stack(0x10, |e, state| {
        e.call(XINPUT_GET_STATE, &args![0u32, state]).u32()
    });
    e.set_global(HAS_360_CONTROLLER, (state == 0) as u8);
    if e.global::<u32>(MANAGER_SINGLETON) == 0 {
        let manager = construct_new(e, OPERATOR_NEW, 0x580, |e, block| {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_a130,
                crate::interface::interface_manager::interface_manager_construct(
                    e,
                    crate::word_as(block.cast::<()>())
                )
            )
            .into_ret()
            .ptr::<()>()
            .cast()
        });
        e.set_global(MANAGER_SINGLETON, manager.addr());
        // UI Organizer's UIOLoad, which its patch at 0070a049 runs right after the store.
        if e.uio() {
            e.site(UIO_LOAD_SITE, &[manager.addr()]);
        }
    }
    let manager: Ptr<InterfaceManager> = Ptr::new(e.global(MANAGER_SINGLETON));
    if phase == 1 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_adb0,
            crate::interface::interface_manager::interface_manager_init(
                e,
                crate::word_as(manager),
                crate::word_as(flag)
            )
        );
    } else if phase == 2 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_b240,
            crate::interface::interface_manager::interface_manager_init_second(
                e,
                crate::word_as(manager)
            )
        );
    }
    let manager: Ptr<InterfaceManager> = Ptr::new(e.global(MANAGER_SINGLETON));
    e.set(manager, InterfaceManager::iSoundPauses, 0);
    let manager: Ptr<InterfaceManager> = Ptr::new(e.global(MANAGER_SINGLETON));
    e.set(manager, InterfaceManager::iVoicePauses, 0);
}

// Typed from 0070a130
/// `InterfaceManager::InterfaceManager` (Xbox PDB): constructs the embedded
/// members, zeroes or defaults every field, derives the one-to-one
/// distance from the screen width, creates the alpha property, the two
/// scene graphs (`Menu3DRoot`, `MenuRoot`), the menu manager, the view
/// caster, the timer list head and the two shader accumulators. Returns
/// `this`.
pub fn interface_manager_construct(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
) -> Ptr<InterfaceManager> {
    let base = this.addr();
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(base + 0x4), crate::word_as(0u32))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(base + 0x8), crate::word_as(0u32))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x2c));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x38));
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + 0x70))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0x8c),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0x90),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0xac),
            crate::word_as(0u32)
        )
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x104));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_7610,
        crate::interface::packing::construct_hud(e, crate::word_as(base + 0x178))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_fec0,
        crate::interface::vats_effects::construct(e, crate::word_as(base + 0x1dc))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + 0x4c4))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_a8e0,
        crate::interface::lifecycle::interfacemanager_construct(
            e,
            crate::word_as(Ptr::<()>::new(base + 0x4d4))
        )
    );
    with_scope_guard(e, 0x11d, |e| {
        e.set(this, InterfaceManager::field_4d0, 1.0);
        e.set(this, InterfaceManager::bFirstInit, 0);
        e.set(this, InterfaceManager::bSecondInit, 0);
        e.set(this, InterfaceManager::pInterfaceRoot, 0);
        e.set(this, InterfaceManager::pCursorRoot, 0);
        e.set(this, InterfaceManager::pPlayerRoot, 0);
        e.set(this, InterfaceManager::pMenusRoot, 0);
        e.set(this, InterfaceManager::pDebugTextRoot, 0);
        // `NiPoint3(0, 0, 0)` built in a temporary and copied into the
        // activate pick location (`+0x104`) word by word.
        let origin = e.with_stack(0xc, |e, temp| {
            let at = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, temp, 0.0f32, 0.0f32, 0.0f32)
            );
            [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)]
        });
        for (i, word) in origin.iter().enumerate() {
            e.mem.set_u32(base + 0x104 + 4 * i as u32, *word);
        }
        e.set(this, InterfaceManager::bFuzzyActivatePick, 0);
        e.set(this, InterfaceManager::pActivateRef, 0);
        e.set(this, InterfaceManager::pTelekinesisRef, 0);
        e.set(this, InterfaceManager::pPickRef, 0);
        e.set(this, InterfaceManager::pReticleRef, 0);
        e.set(this, InterfaceManager::pCrossHairRef, 0);
        e.set(this, InterfaceManager::pPlayerLight, 0);
        e.set(this, InterfaceManager::fOneToOneDistance, 0.0);
        e.set(this, InterfaceManager::cMenuMode, 1);
        e.set(this, InterfaceManager::bLockMenuModeForFade, 0);
        e.set(this, InterfaceManager::bExternalForcedMenuMode, 0);
        e.set(this, InterfaceManager::cStatsPageNumber, 0xff);
        e.set(this, InterfaceManager::cInventoryPageNumber, 0xff);
        e.set(this, InterfaceManager::cMagicPageNumber, 0xff);
        e.set(this, InterfaceManager::cMapPageNumber, 0xff);
        e.set(this, InterfaceManager::iCharHit, 0);
        e.set(this, InterfaceManager::pMouseOverTarget, 0);
        e.set(this, InterfaceManager::pOverTileTarget, 0);
        e.set(this, InterfaceManager::pOverTileMenu, 0);
        e.set(this, InterfaceManager::pDragOverTileTarget, 0);
        e.set(this, InterfaceManager::pDragOverTileMenu, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + 0xac),
                crate::word_as(0u32)
            )
        );
        e.set(this, InterfaceManager::iPickDistance, 0x50);
        e.set(this, InterfaceManager::fMouseWheel, 0.0);
        e.set(this, InterfaceManager::iDragStartX, 0);
        e.set(this, InterfaceManager::iDragStartY, 0);
        e.set(this, InterfaceManager::iCursorOffsetX, 0);
        e.set(this, InterfaceManager::iCursorOffsetY, 0);
        e.set(this, InterfaceManager::fMouseHeldTime, 0.0);
        e.set(this, InterfaceManager::pCursor, 0);
        e.set(this, InterfaceManager::bShiftDown, 0);
        e.set(this, InterfaceManager::iModifierKeys, 0);
        e.set(this, InterfaceManager::iRepeatingKey, 0);
        e.set(this, InterfaceManager::uKeyDownTime, 0);
        e.set(this, InterfaceManager::iLastGamepadEvent, 0);
        e.set(this, InterfaceManager::pTargetReticle, 0);
        e.set(this, InterfaceManager::pSafeZone, 0);
        e.set(this, InterfaceManager::pDragTarget, 0);
        e.set(this, InterfaceManager::bFullHelp, 0);
        e.set(this, InterfaceManager::cLastMessageButtonClicked, 0xff);
        e.set(this, InterfaceManager::fpResult, 0);
        e.set(this, InterfaceManager::bTextureRelease, 0);
        e.set(this, InterfaceManager::field_4cc, 0);
        e.set(this, InterfaceManager::bMouseInMotion, 1);
        e.set(this, InterfaceManager::iLastXDefault, 100);
        e.set(this, InterfaceManager::bFirstChanceLoad, 0);
        e.set(this, InterfaceManager::bPreLoadMainMenus, 1);
        e.set_global(CURR_ALPHA_DPS, 0.0f32);
        e.set_global(ALPHA_GOING_DOWN, 0u8);
        let tick = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(FADE_CLOCK))
        )
        .into_ret()
        .u32();
        e.set_global(LAST_DPS_FADE_TIME, tick);
        for i in 0..10u32 {
            e.mem.set_u32(base + 0x114 + 4 * i, 0);
        }

        // One interface unit in world distance: half the screen width over
        // the first angle function, times the second.
        let angle: f32 = e.global(ONE_TO_ONE_ANGLE);
        let half_width = typed_call!(
            crate::interface::FAMILY,
            0x0071_5d40,
            crate::interface::interface_manager::interface_manager_get_screen_width(e)
        )
        .into_ret()
        .f64()
            / e.global::<f64>(TWO);
        let first = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_44b0,
            crate::cell_refs::operations::teswater_query_3(e, crate::word_as(angle))
        )
        .into_ret()
        .f64();
        let ratio = (half_width / first) as f32;
        let second = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_4470,
            crate::cell_refs::operations::teswater_query_2(e, crate::word_as(angle))
        )
        .into_ret()
        .f64();
        e.set(
            this,
            InterfaceManager::fOneToOneDistance,
            (second * ratio as f64) as f32,
        );

        if ni_pointer_get(e, base + 0xac) == 0 {
            let alpha = construct_new(e, NI_ALLOC, 0x1c, |e, block| {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_91c0,
                    crate::cell_refs::operations::ni_alpha_property_construct(
                        e,
                        crate::word_as(block)
                    )
                )
                .into_ret()
                .ptr()
            });
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + 0xac),
                    crate::word_as(alpha)
                )
            );
            for (setter, value) in [
                (ALPHA_PROPERTY_SET_BLEND, 1u32),
                (ALPHA_PROPERTY_SET_NO_SORTER, 0),
                (ALPHA_PROPERTY_SET_SOURCE_MODE, 6),
                (ALPHA_PROPERTY_SET_DESTINATION_MODE, 7),
            ] {
                let property = ni_pointer_get(e, base + 0xac);
                e.call(setter, &args![property, value]);
            }
        }
        let parent = typed_call!(
            crate::scripts::FAMILY,
            0x005b_ac70,
            crate::scripts::operations::ni_pointer_read_global_slot_interface_3d_scene(e)
        )
        .into_ret()
        .u32();
        let graph = typed_call!(
            crate::interface::FAMILY,
            0x0071_2e90,
            crate::interface::interface_manager::interface_manager_create_scene_graph(
                e,
                crate::word_as(this),
                crate::word_as(parent),
                crate::word_as(MENU_3D_ROOT_NAME),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + 0x8),
                crate::word_as(graph)
            )
        );
        let parent = typed_call!(
            crate::scripts::FAMILY,
            0x005b_ac60,
            crate::scripts::operations::ni_pointer_read_global_slot_interface_scene(e)
        )
        .into_ret()
        .u32();
        let graph = typed_call!(
            crate::interface::FAMILY,
            0x0071_2e90,
            crate::interface::interface_manager::interface_manager_create_scene_graph(
                e,
                crate::word_as(this),
                crate::word_as(parent),
                crate::word_as(MENU_ROOT_NAME),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + 0x4),
                crate::word_as(graph)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_e290,
            crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
        );
        let view_caster = construct_new(e, OPERATOR_NEW, 0xc, |e, block| {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::env::FAMILY,
                0x0063_19e0,
                crate::env::view::construct(e, crate::word_as(block))
            ))
            .ptr()
        });
        e.set(this, InterfaceManager::pViewCaster, view_caster.addr());
        let timers = construct_new(e, OPERATOR_NEW, 0x14, |e, block| {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_a8a0,
                crate::interface::methods::timer_construct(e, crate::word_as(block.cast::<()>()))
            )
            .into_ret()
            .ptr::<()>()
            .cast()
        });
        e.set(this, InterfaceManager::pTimers, timers.addr());
        // The head timer's `pPrev` points at itself.
        e.mem.set_u32(timers.addr() + 0xc, timers.addr());
        e.set(this, InterfaceManager::field_4ac, 0.0);
        e.set(this, InterfaceManager::field_4b0, 0.0);
        e.set(this, InterfaceManager::bMouseOverRenderedMenu, 0);
        e.set(this, InterfaceManager::bIsInRenderedMenu, 0);
        e.set(this, InterfaceManager::pCurrentRenderedMenu, 0);
        e.set(this, InterfaceManager::pPipboy, 0);
        e.set(this, InterfaceManager::field_4bc, 0);
        e.set(this, InterfaceManager::field_4c0, 0);
        e.set(this, InterfaceManager::pShadowNode, 0);
        // The interface accumulator (id 100: setter `+0x19c` = 10, byte
        // `+0x32` = 1) and the 3D one (id 99).
        let accumulator = construct_new(e, NI_ALLOC, 0x280, |e, block| {
            typed_call!(
                crate::shader::FAMILY,
                0x00b6_60d0,
                crate::shader::accumulator_passes::construct(
                    e,
                    crate::word_as(block),
                    crate::word_as(100u32),
                    crate::word_as(1u32),
                    crate::word_as(0x2f7u32)
                )
            )
            .into_ret()
            .ptr()
        });
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + 0x8c),
                crate::word_as(accumulator)
            )
        );
        let held = ni_pointer_get(e, base + 0x8c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1040,
            crate::cell_refs::fields::bgsdecalmanager_write_u32_at_19c(
                e,
                crate::word_as(held),
                crate::word_as(10u32)
            )
        );
        let held = ni_pointer_get(e, base + 0x8c);
        typed_call!(
            crate::interface::FAMILY,
            0x0070_a900,
            crate::interface::fields::interfacemanager_write_u8_at_32(
                e,
                crate::word_as(Ptr::<()>::new(held)),
                crate::word_as(1u8)
            )
        );
        let accumulator = construct_new(e, NI_ALLOC, 0x280, |e, block| {
            typed_call!(
                crate::shader::FAMILY,
                0x00b6_60d0,
                crate::shader::accumulator_passes::construct(
                    e,
                    crate::word_as(block),
                    crate::word_as(99u32),
                    crate::word_as(1u32),
                    crate::word_as(0x2f7u32)
                )
            )
            .into_ret()
            .ptr()
        });
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + 0x90),
                crate::word_as(accumulator)
            )
        );
        e.set(this, InterfaceManager::bClickMultithreaded, 0);
        e.set(this, InterfaceManager::field_4b8, 0);
        e.set(this, InterfaceManager::bShowMouse, 0);
        e.set(this, InterfaceManager::field_4cd, 0);
        e.set(this, InterfaceManager::iCurrentPickIndex, 0);
    });
    this
}

// Typed from 0070a920
/// `InterfaceManager::~InterfaceManager` (Xbox PDB): deletes the target
/// reticle, shuts down the helper singletons, detaches both scene graphs,
/// deletes the root tiles, the cursor, the view caster, the pipboy and the
/// shadow nodes, clears the singleton and finally destroys the embedded
/// members in reverse order. The compiler's unwinding states are not
/// translated.
pub fn interface_manager_destruct(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let base = this.addr();
    let reticle = e.get(this, InterfaceManager::pTargetReticle);
    if reticle != 0 {
        delete_virtual(e, reticle);
    }
    e.set(this, InterfaceManager::pTargetReticle, 0);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_ad30,
        crate::interface::components::interfacemanager_destruct(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_acb0,
        crate::interface::operations::interfacemanager_initialize_globals(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_dae0,
        crate::dispatch::debug_text::shutdown(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_6850,
        crate::dispatch::font::shutdown(e)
    );
    for member in [base + 0x4, base + 0x8] {
        if ni_pointer_get(e, member) != 0 {
            let graph = ni_pointer_get(e, member);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(graph))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(member),
                    crate::word_as(0u32)
                )
            );
        }
    }
    e.set_global(TILE_DELETING, 1u8);
    let string_root = e.get(this, InterfaceManager::pStringRoot);
    if string_root != 0 {
        delete_virtual(e, string_root);
    }
    let menus_root = e.get(this, InterfaceManager::pMenusRoot);
    if menus_root != 0 {
        delete_virtual(e, menus_root);
    }
    e.set_global(TILE_DELETING, 0u8);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_e360,
        crate::interface::menu_manager::fn_0071e360(e)
    );
    let cursor = e.get(this, InterfaceManager::pCursor);
    if cursor != 0 {
        delete_virtual(e, cursor);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base + 0xac), crate::word_as(0u32))
    );
    e.set_global(MANAGER_SINGLETON, 0u32);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0a30,
        crate::dispatch::tile_graph::free_trait_list(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_aca0,
        crate::dispatch::forward::interfacemanager_forward_pointer_list_remove_all(e)
    );
    let view_caster = e.get(this, InterfaceManager::pViewCaster);
    if view_caster != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_ad80,
            crate::interface::destroy::interfacemanager_scalar_deleting_destructor_1(
                e,
                crate::word_as(Ptr::<()>::new(view_caster)),
                crate::word_as(1u32)
            )
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0071_6450,
        crate::interface::lanes::interfacemanager_clear(e, crate::word_as(this))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c800,
        crate::dispatch::menu_archive::clear(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(LIST_AT_011D8B54))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_8bf0,
        crate::interface::operations::system_color_manager_destruct(e)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007a_a480,
        crate::interface::framed::messagemenu_initialize_globals(e)
    );
    e.call(CLEAR_TEMP_MODEL, &args![]);
    let pipboy = e.get(this, InterfaceManager::pPipboy);
    if pipboy != 0 {
        delete_virtual(e, pipboy);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base + 0x8c), crate::word_as(0u32))
    );
    let shadow = e.get(this, InterfaceManager::pShadowNode);
    if shadow != 0 {
        delete_virtual(e, shadow);
    }
    let ui_player = e.get(this, InterfaceManager::pUIPlayerNode);
    if ui_player != 0 {
        delete_virtual(e, ui_player);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x007c_e6b0,
        crate::interface::menu_navigation::startmenu_destruct(e)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_3c00,
        crate::interface::control::interfacemanager_destruct(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(base + 0x4d4))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + 0x4c4))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0080_01b0,
        crate::dispatch::unplaced_b_g1::vats_camera::vats_manager_destruct(
            e,
            crate::word_as(base + 0x1dc)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007f_7790,
        crate::interface::operations::destruct(e, crate::word_as(base + 0x178))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + 0xac))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + 0x90))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + 0x8c))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + 0x70))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + 0x8))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + 0x4))
    );
}

/// Part of 0070adb0 (0070b0e9..0070b133): 16:10 screens (width / height == 1.6000000238)
/// and 5:3 ones (1 / ratio == 0.6000000238, for example 1280x768 or 800x480) get a limit of
/// 0x50 on two string lists. The ratio is FDIVR, FSTP float; the inverse FLD1, FDIVRP; each
/// rounds to the thread's precision, 24 bits here: Init runs after main created the device
/// (0086b028 before 0086b078). At 24 bits 1 / f32(1280 / 768) rounds to 0.6000000238.
fn limit_string_lists_on_wide_screens(e: &mut Engine) {
    let width = e.call(GET_DESKTOP_WIDTH, &args![]).f64();
    let height = e.call(GET_DESKTOP_HEIGHT, &args![]).f64();
    let ratio = f64::from(f32::from_bits(x87_store32(x87_div(width, height))));
    let widescreen: f64 = e.global(WIDESCREEN_RATIO);
    let inverse: f64 = e.global(WIDESCREEN_INVERSE_RATIO);
    // TEST AH,0x44 / JNP (0070b107) and JP (0070b11b): equal only, never unordered.
    if ratio == widescreen || x87_div(1.0, ratio) == inverse {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce80,
            crate::game_update::tes_settings::set_word_4_through(
                e,
                crate::word_as(STRING_LIST_A),
                crate::word_as(0x50u32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce80,
            crate::game_update::tes_settings::set_word_4_through(
                e,
                crate::word_as(STRING_LIST_B),
                crate::word_as(0x50u32)
            )
        );
    }
}

// Typed from 0070adb0
/// `InterfaceManager::Init` (Xbox PDB): first initialization. Optionally
/// loads the text table, builds the root tile (`MenuRoot`) with the screen
/// metrics as traits, reads `globals.xml`, creates the debug text root and
/// the pipboy manager, and corrects the line limit for 16:10 and 5:3 screens.
/// `load_text_table` is the byte argument (non-zero also creates the
/// loading menu at the end).
pub fn interface_manager_init(e: &mut Engine, this: Ptr<InterfaceManager>, load_text_table: u8) {
    with_scope_guard(e, 0x21a, |e| {
        if load_text_table != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x009f_f970,
                crate::dispatch::tile_graph::load_text_table(e)
            );
        }
        let root = construct_new(e, OPERATOR_NEW, 0x3c, |e, block| {
            e.call(MENU_ROOT_TILE_CONSTRUCT, &args![block]).ptr()
        });
        e.set(this, InterfaceManager::pMenusRoot, root.addr());
        let root = e.get(this, InterfaceManager::pMenusRoot);
        // `Tile::Init` (virtual slot 4): no parent, the name, flag 0.
        e.vcall(root, 4, &args![0u32, MENU_ROOT_NAME, 0u32]);
        let root = e.get(this, InterfaceManager::pMenusRoot);
        tile_set_int(e, root, 0xfa8, 1);
        tile_set_int(e, root, 0x1771, 0x3eb);
        tile_set_float(e, root, 0xfa9, 0.0);
        for (trait_id, getter) in [
            (0xfb1u32, GET_SCREEN_WIDTH),
            (0xfb0, GET_SCREEN_HEIGHT),
            (0xfc0, GET_INTERFACE_MARGIN_A),
            (0xfbf, GET_INTERFACE_MARGIN_B),
            (0xff8, GET_INTERFACE_SCALE),
        ] {
            let value = e.call(getter, &args![]).f32();
            let root = e.get(this, InterfaceManager::pMenusRoot);
            tile_set_float(e, root, trait_id, value);
        }
        let root = e.get(this, InterfaceManager::pMenusRoot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7690,
            crate::dispatch::tile_graph::add_dirty_tile(e, crate::word_as(root))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4200,
            crate::dispatch::tile_graph::update_all(e, crate::word_as(0u32))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_8b60,
            crate::interface::operations::system_color_manager_get_instance(e)
        );
        let root = e.get(this, InterfaceManager::pMenusRoot);
        let globals = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1b00,
            crate::dispatch::tile_graph::read_file(
                e,
                crate::word_as(root),
                crate::word_as(GLOBALS_XML_PATH)
            )
        )
        .addr();
        e.set(this, InterfaceManager::pStringRoot, globals);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_ca20,
            crate::dispatch::menu_archive::remove_xml(
                e,
                crate::word_as(GLOBALS_XML_PATH),
                crate::word_as(0u32)
            )
        );
        let globals = e.get(this, InterfaceManager::pStringRoot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_87d0,
            crate::dispatch::tile_graph::set_parent(
                e,
                crate::word_as(globals),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );

        // `_background_fill_alpha` = (value * 255) as a float, from the
        // float the holder at `011d3174` keeps.
        let holder = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(FLOAT_HOLDER_BACKGROUND))
        )
        .into_ret()
        .u32();
        let fraction: f32 = e.mem.f32(holder);
        let scale: f64 = e.global(TWO_FIFTY_FIVE);
        let alpha = (fraction as f64 * scale) as f32;
        let trait_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(BACKGROUND_FILL_ALPHA_NAME))
        )
        .into_ret()
        .u32();
        let globals = e.get(this, InterfaceManager::pStringRoot);
        tile_set_float(e, globals, trait_id, alpha);

        let has_controller = typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
        .into_ret()
        .u8() as u32;
        let trait_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(HAS_360_CONTROLLER_NAME))
        )
        .into_ret()
        .u32();
        let globals = e.get(this, InterfaceManager::pStringRoot);
        tile_set_int(e, globals, trait_id, has_controller);

        let debug_root = construct_new(e, NI_ALLOC, 0xac, |e, block| {
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
            )
            .into_ret()
            .ptr()
        });
        e.set(this, InterfaceManager::pDebugTextRoot, debug_root.addr());
        e.with_stack(4, |e, name| {
            let handle = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8170,
                crate::cell_refs::methods::fixed_string_construct(
                    e,
                    crate::word_as(name),
                    crate::word_as(DEBUG_TEXT_ROOT_NAME)
                )
            )
            .addr();
            let debug_root = e.get(this, InterfaceManager::pDebugTextRoot);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_b950,
                crate::nimain::object_net::set_name(
                    e,
                    crate::word_as(debug_root),
                    crate::word_as(handle)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81b0,
                crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
            );
        });
        let debug_root = e.get(this, InterfaceManager::pDebugTextRoot);
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(
                e,
                crate::word_as(debug_root),
                crate::word_as(0u32)
            )
        );
        // The interface root attaches the debug text root (virtual slot
        // `0xdc`, second argument 1).
        let interface_root = e.get(this, InterfaceManager::pInterfaceRoot);
        let debug_root = e.get(this, InterfaceManager::pDebugTextRoot);
        e.vcall(interface_root, 0xdc, &args![debug_root, 1u32]);
        let node = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node))
        );
        e.with_stack(0xc, |e, update_data| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update_data),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
            );
        });

        limit_string_lists_on_wide_screens(e);

        let fog = construct_new(e, NI_ALLOC, 0x64, |e, block| {
            typed_call!(
                crate::shader::FAMILY,
                0x00bb_8180,
                crate::shader::fog_property::construct(e, crate::word_as(block))
            )
            .into_ret()
            .ptr()
        });
        e.with_stack(4, |e, held| {
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(held),
                    crate::word_as(fog)
                )
            );
            let fog = ni_pointer_get(e, held.addr());
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_f9a0,
                crate::scripts::methods::tesscriptfunctions_initialize_step(
                    e,
                    crate::word_as(fog),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0055_85e0,
                crate::scene::frame::held_at_8(e, crate::word_as(this))
            );
            e.call(SET_DEBUG_TEXT_VISIBLE, &args![this, 0u32]);
            let pipboy = construct_new(e, OPERATOR_NEW, 0x170, |e, block| {
                typed_call!(
                    crate::interface::FAMILY,
                    0x007f_7a70,
                    crate::interface::run_007f7770::fn_007f7a70(e, crate::word_as(block))
                )
                .into_ret()
                .ptr()
            });
            e.set(this, InterfaceManager::pPipboy, pipboy.addr());
            e.set(this, InterfaceManager::bFirstInit, 1);
            if load_text_table != 0 {
                e.call(LOADING_MENU_CREATE, &args![0u32, 0u32]);
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(held))
            );
        });
    });
}

// Typed from 0070b240
/// `InterfaceManager::InitSecond` (Xbox PDB): second initialization. Starts
/// the font manager, creates the cursor tile (`Cursor`, 32x32) and its
/// node orientation, the two shadow scene nodes and their accumulators,
/// creates the HUD main menu and marks the manager initialized.
pub fn interface_manager_init_second(e: &mut Engine, this: Ptr<InterfaceManager>) {
    with_scope_guard(e, 0x29b, |e| {
        // JIP's seam at the font manager's start (`0x70B285`; no words): answered, its own start
        // ran in place of the game's.
        if e.site(0x0070_b285, &[]).is_none() {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_67c0,
                crate::dispatch::font::init_manager(e)
            );
        }
        let cursor = construct_new(e, OPERATOR_NEW, 0x48, |e, block| {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_b5d0,
                crate::interface::lifecycle::tile_image_construct(
                    e,
                    crate::word_as(block.cast::<()>())
                )
            )
            .into_ret()
            .ptr::<()>()
            .cast()
        })
        .addr();
        // `Tile::Init` (virtual slot 4): no parent, the name, flag 0.
        e.vcall(cursor, 4, &args![0u32, CURSOR_NAME, 0u32]);
        tile_set_int(e, cursor, 0xfad, 2000);
        tile_set_int(e, cursor, 0xfb1, 0x20);
        tile_set_int(e, cursor, 0xfb0, 0x20);
        for (trait_id, holder) in [(0xfccu32, STRING_HOLDER_A), (0xff9, STRING_HOLDER_B)] {
            let string = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(holder))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(cursor),
                    crate::word_as(trait_id),
                    crate::word_as(string),
                    crate::word_as(1u32)
                )
            );
        }
        for trait_id in [0xfa1u32, 0xfa2, 0xfa3] {
            tile_set_int(e, cursor, trait_id, 0);
        }
        for trait_id in [0xfa9u32, 0xfb2, 0xfb3, 0xfb4] {
            tile_set_int(e, cursor, trait_id, 0xff);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4640,
            crate::dispatch::tile_graph::update_tile(
                e,
                crate::word_as(cursor),
                crate::word_as(1u32)
            )
        );
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        let cursor_root = e.get(this, InterfaceManager::pCursorRoot);
        e.vcall(cursor_root, 0xdc, &args![node, 1u32]);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        let direction_y: f32 = e.global(CURSOR_DIRECTION_Y);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c1f0,
            crate::forms::run_004baf10::fn_004bc1f0(
                e,
                crate::word_as(node),
                crate::word_as(0.0f32),
                crate::word_as(direction_y),
                crate::word_as(0.0f32)
            )
        );
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node))
        );
        e.with_stack(0xc, |e, update_data| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update_data),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let node = typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
            );
        });
        e.set(this, InterfaceManager::pCursor, cursor);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_18d0,
            crate::interface::interface_manager::fn_007118d0(e, crate::word_as(this))
        );
        let cursor = e.get(this, InterfaceManager::pCursor);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(1u32))
        );

        let shadow = construct_new(e, NI_ALLOC, 0x200, |e, block| {
            typed_call!(
                crate::shader::FAMILY,
                0x00b5_e0f0,
                crate::shader::shadow_rooms::construct(e, crate::word_as(block))
            )
            .into_ret()
            .ptr()
        });
        e.set(this, InterfaceManager::pShadowNode, shadow.addr());
        typed_call!(
            crate::shader::FAMILY,
            0x0070_b760,
            crate::shader::manager::set_shadow_node(
                e,
                crate::word_as(shadow),
                crate::word_as(1u32)
            )
        );
        let shadow = construct_new(e, NI_ALLOC, 0x200, |e, block| {
            typed_call!(
                crate::shader::FAMILY,
                0x00b5_e0f0,
                crate::shader::shadow_rooms::construct(e, crate::word_as(block))
            )
            .into_ret()
            .ptr()
        });
        e.set(this, InterfaceManager::pUIPlayerNode, shadow.addr());
        typed_call!(
            crate::shader::FAMILY,
            0x0070_b760,
            crate::shader::manager::set_shadow_node(
                e,
                crate::word_as(shadow),
                crate::word_as(3u32)
            )
        );
        // Both accumulators are given the first shadow node (setter
        // `+0x194`).
        for member in [0x8cu32, 0x90] {
            let shadow_node = e.get(this, InterfaceManager::pShadowNode);
            let accumulator = ni_pointer_get(e, this.addr() + member);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_1020,
                crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(
                    e,
                    crate::word_as(accumulator),
                    crate::word_as(shadow_node)
                )
            );
        }
        let hud = e.call(HUD_MAIN_MENU_CREATE, &args![]).u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(4u32))
        );
        if hud != 0 {
            tile_set_int(e, hud, 0xfa3, 0);
        }
        let cursor = e.get(this, InterfaceManager::pCursor);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(1u32))
        );
        let cursor = e.get(this, InterfaceManager::pCursor);
        tile_set_int(e, cursor, 0xfa3, 0);
        let cursor = e.get(this, InterfaceManager::pCursor);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4640,
            crate::dispatch::tile_graph::update_tile(
                e,
                crate::word_as(cursor),
                crate::word_as(1u32)
            )
        );
        e.set(this, InterfaceManager::bSecondInit, 1);
    });
}

// Typed from 0070c4a0
/// `InterfaceManager::Idle` (Xbox PDB): the per-frame interface update.
///
/// In order: reads the Xbox 360 controller and announces a change of
/// connection; shows or hides the cursor for the input device; updates the
/// HUD mode when the menu mode changed; in modes 2 and 5 (menus open or
/// opening) runs the mouse handling (pick, drag, enter/leave/click through
/// the menus, wheel), the gamepad events, the console and the menu keys;
/// then handles the console and start menu keys, the pipboy hot keys and
/// the tutorial manager. Nothing after the scope guard.
///
/// The three mouse-button queries `00a23a50(0, n)` (or `00a24660(5, n)` on
/// the console's own controls) are kept as `input_0`, `input_1`, `input_2`;
/// the code never names them.
pub fn interface_manager_idle(e: &mut Engine, this: Ptr<InterfaceManager>) {
    with_scope_guard(e, 0x47a, |e| {
        let mut state = IdleState::default();
        idle_controller_state(e, this);
        if e.get(this, InterfaceManager::bPreLoadMainMenus) != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_7660,
                crate::interface::interface_manager_p2::interface_manager_pre_load_main_menus(
                    e,
                    crate::word_as(this)
                )
            );
        }
        let controls_owner = e.global::<u32>(CONTROLS_OWNER);
        state.controls = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(controls_owner))
        )
        .into_ret()
        .u32();
        e.call(CONTROLS_QUERY_00A239E0, &args![state.controls, 1u32]);
        e.call(CONTROLS_QUERY_00A239E0, &args![state.controls, 2u32]);
        idle_cursor_visibility(e, this);
        state.menu_blocks_pointer = idle_pointer_blocked(e, this);
        let rendered_menu = e.get(this, InterfaceManager::pCurrentRenderedMenu);
        if rendered_menu != 0 {
            e.vcall(rendered_menu, 0x14, &args![]);
        }
        let pipboy = typed_call!(
            crate::interface::FAMILY,
            0x0070_4370,
            crate::interface::interface_ranges::fn_00704370(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_ec50,
            crate::interface::fields::interfacemanager_read_u8_at_162(
                e,
                crate::word_as(Ptr::<()>::new(pipboy))
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            let tick = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(FADE_CLOCK))
            )
            .into_ret()
            .u32();
            let pipboy = typed_call!(
                crate::interface::FAMILY,
                0x0070_4370,
                crate::interface::interface_ranges::fn_00704370(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007f_a540,
                crate::interface::pipboy::update_light(
                    e,
                    crate::word_as(pipboy),
                    crate::word_as(tick as f32)
                )
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x007f_7830,
            crate::interface::control::invoke_get_milliseconds(
                e,
                crate::word_as(this.addr() + 0x178)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0080_0370,
            crate::dispatch::unplaced_b_g1::vats_camera::vats_manager_on_idle(
                e,
                crate::word_as(this.addr() + 0x1dc)
            )
        );
        idle_hud_mode(e, this);
        idle_gamepad_menu_key(e, this);
        if e.get(this, InterfaceManager::cMenuMode) == 1 {
            idle_game_mode(e, this);
        }
        let mode = e.get(this, InterfaceManager::cMenuMode);
        if mode == 2 || mode == 5 {
            idle_menu_mode(e, this, &mut state);
        }
        idle_console_and_hot_keys(e, this, &mut state);
    });
}

/// What `Idle` keeps in locals across its parts.
#[derive(Default)]
struct IdleState {
    /// The controls object (`00877720`).
    controls: u32,
    /// The console (`MenuConsole::Instance`), or 0.
    console: u32,
    /// True when a menu keeps the pointer from acting (`menu_blocks_pointer`).
    menu_blocks_pointer: bool,
    /// The three mouse-button queries.
    input_0: u32,
    input_1: u32,
    input_2: u32,
    /// The tile under the pointer and its menu.
    picked_tile: u32,
    picked_menu: u32,
    /// `EBP-0x89`: the frontmost menu took this call's key (its slot `0x30`), 0 when the key was
    /// not offered to it.
    keyboard_handled: bool,
}

/// Part of `Idle`: copies the previous controller state words, polls
/// `XInputGetState` and reports a change of the connected state.
fn idle_controller_state(e: &mut Engine, this: Ptr<InterfaceManager>) {
    for (from, to) in [
        (0x011d_8a6cu32, 0x011d_8a54u32),
        (0x011d_8a70, 0x011d_8a58),
        (0x011d_8a74, 0x011d_8a5c),
        (0x011d_8a78, 0x011d_8a60),
    ] {
        let word = e.mem.u32(from);
        e.mem.set_u32(to, word);
    }
    let result = e
        .call(XINPUT_GET_STATE, &args![0u32, CONTROLLER_STATE])
        .u32();
    e.set_global(HAS_360_CONTROLLER, (result == 0) as u8);
    // `static bool lastHasController` with its init guard.
    if e.global::<u32>(LAST_HAS_CONTROLLER_GUARD) & 1 == 0 {
        let guard: u32 = e.global(LAST_HAS_CONTROLLER_GUARD);
        e.set_global(LAST_HAS_CONTROLLER_GUARD, guard | 1);
        let now: u8 = e.global(HAS_360_CONTROLLER);
        e.set_global(LAST_HAS_CONTROLLER, now);
    }
    let last: u8 = e.global(LAST_HAS_CONTROLLER);
    let now: u8 = e.global(HAS_360_CONTROLLER);
    if last != now {
        // A message box about the change: the first string comes from the
        // holder at `011d38b8`, the second from one of two holders depending
        // on whether the controller was connected before (`last` is 1).
        let text = if last == 1 {
            TEXT_HOLDER_CONTROLLER_WAS_SET
        } else {
            TEXT_HOLDER_CONTROLLER_WAS_CLEAR
        };
        let title = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_TITLE_HOLDER))
        )
        .into_ret()
        .u32();
        let body = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(text))
        )
        .into_ret()
        .u32();
        e.call(
            SHOW_MESSAGE_BOX,
            &args![body, 0u32, 0u32, 0u32, 0u32, 0x17u32, 0.0f32, 0.0f32, title, 0u32],
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_9630,
            crate::interface::interface_manager_p2::fn_00719630(
                e,
                crate::word_as(this),
                crate::word_as(now as u32)
            )
        );
        let now: u8 = e.global(HAS_360_CONTROLLER);
        e.set_global(LAST_HAS_CONTROLLER, now);
    }
}

/// Part of `Idle`: with a controller and no console the cursor tile is
/// hidden (`bShowMouse` false); otherwise it is shown unless the manager is
/// in mode 1.
fn idle_cursor_visibility(e: &mut Engine, this: Ptr<InterfaceManager>) {
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
    {
        if !e.call(IS_CONSOLE_VISIBLE, &args![]).bool() {
            e.set(this, InterfaceManager::bShowMouse, 0);
            set_cursor_hidden(e, this, false);
        } else {
            e.set(this, InterfaceManager::bShowMouse, 1);
            set_cursor_hidden(e, this, true);
        }
    } else if e.get(this, InterfaceManager::cMenuMode) != 1 {
        e.set(this, InterfaceManager::bShowMouse, 1);
        set_cursor_hidden(e, this, true);
    }
}

/// The three calls that show or hide the cursor tile: its node flag
/// (`0` when hiding, `1` when showing) and trait `0xfa3` (`1` when hiding).
fn set_cursor_hidden(e: &mut Engine, this: Ptr<InterfaceManager>, hidden: bool) {
    let cursor = e.get(this, InterfaceManager::pCursor);
    let node = typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(
            e,
            crate::word_as(node),
            crate::word_as(!hidden as u32)
        )
    );
    let cursor = e.get(this, InterfaceManager::pCursor);
    tile_set_int(e, cursor, 0xfa3, hidden as u32);
}

/// Part of `Idle`: `menu_blocks_pointer`, true when the pipboy (or the menu the code
/// names) keeps the pointer from acting.
fn idle_pointer_blocked(e: &mut Engine, _this: Ptr<InterfaceManager>) -> bool {
    if !typed_call!(
        crate::interface::FAMILY,
        0x0071_7920,
        crate::interface::interface_manager_p2::interface_manager_is_pipboy_menu_topmost(e)
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
        && (is_top_menu(e, 0x40b) || is_top_menu(e, 0x425))
    {
        return true;
    }
    if is_top_menu(e, 0x3ea)
        && engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_ed30,
            crate::interface::methods::inventory_menu_is_keyring_open(e)
        )
    {
        return true;
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_ed80,
        crate::interface::unplaced_a_012::has_active_object_flag(e)
    )
    .into_ret()
    .bool()
        && e.global::<u8>(HAS_360_CONTROLLER) != 0
    {
        return true;
    }
    let class = typed_call!(
        crate::interface::FAMILY,
        0x0070_ede0,
        crate::interface::unplaced_a_012::constant_menu_id_3f5(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    )
    .into_ret()
    .u32()
        != 0
}

/// `Interface::IsTopMenuID(id)` (Xbox PDB, `cdecl`).
fn is_top_menu(e: &mut Engine, id: u32) -> bool {
    e.call(IS_TOP_MENU_ID, &args![id]).bool()
}

/// Part of `Idle`: when the menu mode differs from the one last seen
/// (`0119f530`), pauses/unpauses the audio and picks the HUD mode for the
/// new menu mode.
fn idle_hud_mode(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let mode = e.get(this, InterfaceManager::cMenuMode);
    if e.global::<u32>(LAST_MENU_MODE) == mode {
        return;
    }
    if mode == 1 {
        loop {
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            if e.mem.u8(manager + 0x21) == 0 {
                break;
            }
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            let voice = e.mem.u8(manager + 0x21).wrapping_sub(1);
            e.mem.set_u8(manager + 0x21, voice);
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_bc00,
                crate::dispatch::forward::forward_14(e, crate::word_as(audio))
            );
        }
        loop {
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            if e.mem.u8(manager + 0x20) == 0 {
                break;
            }
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            let sound = e.mem.u8(manager + 0x20).wrapping_sub(1);
            e.mem.set_u8(manager + 0x20, sound);
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            e.call(AUDIO_UNPAUSE_TYPE_4000_0000, &args![audio]);
        }
        let player = e.global::<u32>(PLAYER_SINGLETON);
        let hud_mode = if e.vcall(player, 0x22c, &args![0u32]).bool() {
            7
        } else if e.vcall(player, 0x214, &args![]).u32() != 0 {
            1
        } else if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8030,
            crate::cell_refs::tes_p2::fn_00458030(e)
        )
        .into_ret()
        .u32()
            == 0x18
        {
            // No HUD mode is set while this state id is current.
            0
        } else if typed_call!(
            crate::game_update::FAMILY,
            0x005a_03f0,
            crate::game_update::readers::controls_disabled(
                e,
                crate::word_as(player),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
        {
            0xc
        } else if typed_call!(
            crate::ai::FAMILY,
            0x0095_0090,
            crate::ai::fields::playercharacter_read_vanity_active(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            0x14
        } else {
            let iron_sights = typed_call!(
                crate::ai::FAMILY,
                0x008b_bc10,
                crate::ai::actor_p6::iron_sights(e, crate::word_as(player))
            )
            .into_ret()
            .bool();
            if iron_sights
                && typed_call!(
                    leaf::FAMILY,
                    0x0044_ddc0,
                    leaf::word_at_8(e, WEAPON_STATE_OBJECT)
                ) == 0
            {
                0x16
            } else if typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, WEAPON_STATE_OBJECT)
            ) == 4
            {
                8
            } else {
                2
            }
        };
        if hud_mode != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0077_1700,
                crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(
                    e,
                    crate::word_as(hud_mode)
                )
            );
        }
    } else if mode == 5 {
        let top = typed_call!(
            crate::interface::FAMILY,
            0x0071_4f00,
            crate::interface::interface_manager::interface_manager_get_enter_stack_top(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .i32();
        let hud_mode = match top {
            0x3e9 => 0x11,
            1 | 0x13 | 0x3ea | 0x3eb | 0x3f6 | 0x3ff | 0x40b | 0x425 => 3,
            0x3ef => 5,
            0x3f0 => 9,
            0x3f1 => 6,
            0x403 | 0x418 => 0xe,
            0x41f => 0xf,
            0x420 => 7,
            0x421 => 0x10,
            0x424 => 0x12,
            0x432 => 0x13,
            0x438..=0x43b => 0x19,
            _ => 4,
        };
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(
                e,
                crate::word_as(hud_mode as u32)
            )
        );
    }
    e.set_global(LAST_MENU_MODE, mode);
}

/// Part of `Idle`: when `00719ae0` reports true and none of the four
/// `00a24660(n, 0)` queries (n = 2, 3, 0, 1) is set, calls `00718930(0)`.
fn idle_gamepad_menu_key(e: &mut Engine, this: Ptr<InterfaceManager>) {
    if !typed_call!(
        crate::interface::FAMILY,
        0x0071_9ae0,
        crate::interface::methods::interfacemanager_test_object(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    for button in [2u32, 3, 0, 1] {
        let controls_owner = e.global::<u32>(CONTROLS_OWNER);
        let controls = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(controls_owner))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(controls),
                crate::word_as(button),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32()
            != 0
        {
            return;
        }
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0071_8930,
        crate::interface::operations::interfacemanager_invoke_object(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
}

/// Part of `Idle` in menu mode 1 (the game): makes sure the HUD exists,
/// shows the pending cursor string, creates the level-up menu when queued
/// and lets the player cast the queued eat/drink and enchantment effects.
fn idle_game_mode(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let hud = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3ecu32))
    )
    .into_ret()
    .u32();
    if hud == 0 {
        e.call(HUD_MAIN_MENU_CREATE, &args![]);
    }
    if e.global::<u8>(CURSOR_STRING_PENDING) != 0 {
        let string = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(STRING_HOLDER_A))
        )
        .into_ret()
        .u32();
        let cursor = e.get(this, InterfaceManager::pCursor);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(cursor),
                crate::word_as(0xfccu32),
                crate::word_as(string),
                crate::word_as(1u32)
            )
        );
        let cursor = e.get(this, InterfaceManager::pCursor);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4640,
            crate::dispatch::tile_graph::update_tile(
                e,
                crate::word_as(cursor),
                crate::word_as(1u32)
            )
        );
        e.set_global(CURSOR_STRING_PENDING, 0u8);
    }
    if e.global::<u8>(LEVEL_UP_MENU_PENDING) != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_4c80,
            crate::interface::menu_selection::advancement_create(e)
        );
        e.set_global(LEVEL_UP_MENU_PENDING, 0u8);
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_d090,
        crate::ai::lifecycle::player_character_cast_eat_drink_items(e, crate::word_as(player))
    );
    let player = e.global::<u32>(PLAYER_SINGLETON);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_ec40,
        crate::ai::player_character_p3::player_character_cast_queued_enchantments(
            e,
            crate::word_as(player)
        )
    );
}

/// Part of `Idle` in menu modes 2 and 5: cursor and default focus, the
/// mouse buttons, picking and enter/leave/click/drag through the menu
/// virtuals, the wheel, the gamepad and the menu keys.
fn idle_menu_mode(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    idle_menu_cursor_and_focus(e, this);
    idle_read_mouse(e, this, state);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
        || e.get(this, InterfaceManager::bMouseInMotion) != 0
    {
        idle_pick(e, this, state);
    }
    idle_menu_key_state(e, this, state);
    idle_click(e, this, state);
    idle_button_and_wheel(e, this, state);
    idle_gamepad_events(e, this, state);
}

/// `ftol(Tile::GetValue(tile, 0xfaa))`: the id of the tile's menu entry that
/// the menu virtuals take.
fn tile_menu_id(e: &mut Engine, tile: u32) -> i32 {
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfaau32))
    )
    .into_ret()
    .f64();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

/// `Idle`'s test whether the pointer is shown: no pad in use (`004b71d0` false), or the pad in
/// use with `bShowMouse` set. Nine of `Idle`'s ten reads of the byte ask it (0070cc96, 0070cdbf,
/// 0070cf27, 0070cfbe, 0070d41f, 0070d5ad, 0070d66a, 0070dfab and 0070e15a; at 0070cc96 and
/// 0070dfab as its opposite); the tenth, 0070e964, asks [`pad_pointer_hidden`]'s.
fn pointer_shown(e: &mut Engine, this: Ptr<InterfaceManager>) -> bool {
    !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
        || e.get(this, InterfaceManager::bShowMouse) != 0
}

/// `Idle`'s other test, before it lowers the pipboy (`0070e952` .. `0070e96a`): no pad in use,
/// or the pad in use with `bShowMouse` clear (the byte set `JNZ`s past the close). With a pad
/// the game hides the pointer, so this is the pad's way to close the pipboy (B or Back let go).
fn pad_pointer_hidden(e: &mut Engine, this: Ptr<InterfaceManager>) -> bool {
    !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
        || e.get(this, InterfaceManager::bShowMouse) == 0
}

/// The menu state word at `+0x24` of a menu (`0059bb30`, a plain getter the
/// linker folded with `D3DTexture_LockRect`); 1 means the menu is active.
fn menu_is_active(e: &mut Engine, menu: u32) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(menu))
    )
    .into_ret()
    .u32()
        == 1
}

/// Part of `idle_menu_mode`: with a controller and no console, shows the
/// cursor tile as hidden or shown; keeps the default focus when the pointer
/// is not in motion.
fn idle_menu_cursor_and_focus(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let controller = typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool();
    if controller && e.get(this, InterfaceManager::bShowMouse) == 0 {
        if !e.call(IS_CONSOLE_VISIBLE, &args![]).bool() {
            e.set(this, InterfaceManager::bMouseInMotion, 0);
        }
    } else {
        let loading = e.call(IS_IN_GAME_LOADING_MENU_OPEN, &args![]).bool();
        if loading
            && !typed_call!(
                crate::dispatch::FAMILY,
                0x0070_edf0,
                crate::dispatch::xui::xui_up(e)
            )
            .into_ret()
            .bool()
        {
            let cursor = e.get(this, InterfaceManager::pCursor);
            let node = typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(1u32))
            );
            let cursor = e.get(this, InterfaceManager::pCursor);
            tile_set_int(e, cursor, 0xfa3, 0);
        } else {
            let cursor = e.get(this, InterfaceManager::pCursor);
            let node = typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(0u32))
            );
            let cursor = e.get(this, InterfaceManager::pCursor);
            tile_set_int(e, cursor, 0xfa3, 1);
        }
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0071_18d0,
        crate::interface::interface_manager::fn_007118d0(e, crate::word_as(this))
    );
    if e.get(this, InterfaceManager::bMouseInMotion) == 0 {
        let over = typed_call!(
            crate::ai::FAMILY,
            0x0097_ae90,
            crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let keep_focus = over != 0 && {
            let over = typed_call!(
                crate::ai::FAMILY,
                0x0097_ae90,
                crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_40a0,
                crate::dispatch::tile_graph::is_visible(e, crate::word_as(over))
            )
            .into_ret()
            .bool()
                && {
                    let over = typed_call!(
                        crate::ai::FAMILY,
                        0x0097_ae90,
                        crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1230,
                        crate::dispatch::tile::is_true(
                            e,
                            crate::word_as(over),
                            crate::word_as(0xfafu32)
                        )
                    )
                    .into_ret()
                    .bool()
                }
        };
        if !keep_focus {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_5ca0,
                crate::interface::interface_manager::interface_manager_get_default_focus(
                    e,
                    crate::word_as(this)
                )
            );
        }
    }
}

/// Part of `idle_menu_mode`: reads the three mouse-button queries (from the
/// console's own controls when it is visible and the pointer is hidden) and
/// accumulates the held time; stores the wheel as a float.
fn idle_read_mouse(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    state.input_1 = 0;
    state.input_2 = 0;
    state.input_0 = 0;
    let controller = typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool();
    let pad_branch = controller && e.get(this, InterfaceManager::bShowMouse) == 0;
    if !pad_branch {
        read_mouse_buttons(e, this, state);
    } else {
        let console = typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
        )
        .addr();
        let pad_read = if typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4020,
            crate::cell_refs::methods::get_offset(e, crate::word_as(console))
        )
        .into_ret()
        .bool()
        {
            state.input_1 = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(state.controls),
                    crate::word_as(5u32),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            state.input_2 = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(state.controls),
                    crate::word_as(5u32),
                    crate::word_as(2u32)
                )
            )
            .into_ret()
            .u32();
            state.input_0 = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(state.controls),
                    crate::word_as(5u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            true
        } else {
            false
        };
        if pad_read {
            accumulate_held_time(e, this, state.input_0);
        }
    }
    let wheel = e
        .call(CONTROLS_QUERY_00A239E0, &args![state.controls, 3u32])
        .i32();
    e.set(this, InterfaceManager::fMouseWheel, wheel as f32);
}

/// The mouse part of `idle_read_mouse` (`0x70CDC7`): the left button's pressed, released and held
/// states (`00a23a50` with 0 and 1, 2, 0), stored, then the held time.
fn read_mouse_buttons(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    let controls = state.controls;
    let query = move |e: &mut Engine, which: u32| {
        typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3a50,
            crate::game_update::controls::mouse_state(
                e,
                crate::word_as(controls),
                crate::word_as(0u32),
                crate::word_as(which)
            )
        )
        .into_ret()
        .u32()
    };
    state.input_1 = query(e, 1);
    state.input_2 = query(e, 2);
    state.input_0 = query(e, 0);
    accumulate_held_time(e, this, state.input_0);
}

/// `fMouseHeldTime += frame time` while the button is down, 0 otherwise.
fn accumulate_held_time(e: &mut Engine, this: Ptr<InterfaceManager>, held: u32) {
    if held == 0 {
        e.set(this, InterfaceManager::fMouseHeldTime, 0.0);
    } else {
        let frame_time = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(FADE_CLOCK))
        )
        .into_ret()
        .f64();
        let total = frame_time + e.get(this, InterfaceManager::fMouseHeldTime) as f64;
        e.set(this, InterfaceManager::fMouseHeldTime, total as f32);
    }
}

/// The pointer position the drag code works in: the cursor fields
/// `+0x38`/`+0x40` divided by the screen scale (`0070ecb0`), as the
/// `NiPoint2` the code builds from them.
fn pointer_scaled(e: &mut Engine, this: Ptr<InterfaceManager>) -> (f32, f32) {
    let scale = typed_call!(
        crate::interface::FAMILY,
        0x0070_ecb0,
        crate::interface::unplaced_a_012::cursor_scale_ratio(e)
    )
    .into_ret()
    .f64();
    let y = (x87_step(e.mem.f32(this.addr() + 0x40) as f64) / scale).single();
    let scale = typed_call!(
        crate::interface::FAMILY,
        0x0070_ecb0,
        crate::interface::unplaced_a_012::cursor_scale_ratio(e)
    )
    .into_ret()
    .f64();
    let x = (x87_step(e.mem.f32(this.addr() + 0x38) as f64) / scale).single();
    e.with_stack(8, |e, point| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(point),
                crate::word_as(x),
                crate::word_as(y)
            )
        );
        (e.mem.f32(point.addr()), e.mem.f32(point.addr() + 4))
    })
}

/// With the pipboy menu topmost the point is in pipboy coordinates:
/// `value / menu height - 195`.
fn pointer_to_pipboy_space(
    e: &mut Engine,
    _this: Ptr<InterfaceManager>,
    point: (f32, f32),
) -> (f32, f32) {
    let (mut x, mut y) = point;
    if typed_call!(
        crate::interface::FAMILY,
        0x0071_7920,
        crate::interface::interface_manager_p2::interface_manager_is_pipboy_menu_topmost(e)
    )
    .into_ret()
    .bool()
    {
        let margin: f64 = e.global(PIPBOY_MARGIN);
        let height = typed_call!(
            crate::interface::FAMILY,
            0x0071_7860,
            crate::interface::interface_manager_p2::interface_manager_get_menu_height(e)
        )
        .into_ret()
        .f64();
        x = (x87_step(x as f64) / height - margin).single();
        let height = typed_call!(
            crate::interface::FAMILY,
            0x0071_7860,
            crate::interface::interface_manager_p2::interface_manager_get_menu_height(e)
        )
        .into_ret()
        .f64();
        y = (x87_step(y as f64) / height - margin).single();
    }
    (x, y)
}

/// Part of `idle_menu_mode`, when the pointer is in motion (or a
/// controller is attached): finds the tile under the pointer, updates the
/// drag of the dragged tile, and runs drag-over, release, enter and leave
/// on the menu virtuals.
fn idle_pick(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    state.picked_tile = typed_call!(
        crate::interface::FAMILY,
        0x0071_26c0,
        crate::interface::interface_manager::fn_007126c0(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    state.picked_menu = 0;
    if state.picked_tile != 0 {
        state.picked_menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(state.picked_tile))
        )
        .addr();
        let over = e.get(this, InterfaceManager::pMouseOverTarget);
        if pointer_shown(e, this) && over != 0 {
            tile_set_int(e, over, 0xfc3, 0);
            let target = e.get(this, InterfaceManager::pOverTileTarget);
            let id = tile_menu_id(e, over);
            let menu = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(over))
            )
            .addr();
            typed_call!(
                crate::interface::FAMILY,
                0x0071_7ef0,
                crate::interface::interface_manager_p2::interface_manager_do_leave(
                    e,
                    crate::word_as(this),
                    crate::word_as(menu),
                    crate::word_as(id),
                    crate::word_as(target)
                )
            );
            e.set(this, InterfaceManager::pMouseOverTarget, 0);
        }
    }
    let drag = e.get(this, InterfaceManager::pDragTarget);
    if pointer_shown(e, this) && drag != 0 {
        let point = pointer_scaled(e, this);
        let (x, y) = pointer_to_pipboy_space(e, this, point);
        let drag = e.get(this, InterfaceManager::pDragTarget);
        let offset = tile_get_float(e, drag, 0xfea);
        let offset_x = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, x as f64 - offset)
        )
        .into_ret()
        .i32();
        typed_call!(
            crate::ai::FAMILY,
            0x009e_3360,
            crate::ai::detailed_paths::force_move_mode(
                e,
                crate::word_as(this),
                crate::word_as(offset_x)
            )
        );
        let offset = tile_get_float(e, drag, 0xfeb);
        let offset_y = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, y as f64 - offset)
        )
        .into_ret()
        .i32();
        typed_call!(
            crate::ai::FAMILY,
            0x008d_8500,
            crate::ai::fields::middle_high_process_set_acquire_object(
                e,
                crate::word_as(this),
                crate::word_as(offset_y)
            )
        );
        let tile_x = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_13d0,
            crate::dispatch::tile::absolute_x(e, crate::word_as(drag))
        )
        .into_ret()
        .f64();
        let origin_x = tile_get_float(e, drag, 0xfa1);
        tile_set_float(
            e,
            drag,
            0xff0,
            (x87_step(x as f64) - (x87_step(tile_x) - origin_x)).single(),
        );
        let tile_y = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1440,
            crate::dispatch::tile::absolute_y(e, crate::word_as(drag))
        )
        .into_ret()
        .f64();
        let origin_y = tile_get_float(e, drag, 0xfa2);
        tile_set_float(
            e,
            drag,
            0xff1,
            (x87_step(y as f64) - (x87_step(tile_y) - origin_y)).single(),
        );
    }
    let current = e.get(this, InterfaceManager::pOverTileTarget);
    if state.picked_tile != current && state.input_0 != 0 {
        // Dragging over another tile: the old menu hears the drag leave
        // (slot 0x1c), the new one the drag enter (slot 0x18).
        let drag_menu = e.get(this, InterfaceManager::pDragOverTileMenu);
        if drag_menu != 0 && menu_is_active(e, drag_menu) {
            let drag_tile = e.get(this, InterfaceManager::pDragOverTileTarget);
            let id = tile_menu_id(e, drag_tile);
            let current = e.get(this, InterfaceManager::pOverTileTarget);
            let drag_menu = e.get(this, InterfaceManager::pDragOverTileMenu);
            e.vcall(drag_menu, 0x1c, &args![id, drag_tile, current]);
        }
        e.set(
            this,
            InterfaceManager::pDragOverTileTarget,
            state.picked_tile,
        );
        e.set(this, InterfaceManager::pDragOverTileMenu, state.picked_menu);
        let drag_menu = e.get(this, InterfaceManager::pDragOverTileMenu);
        if drag_menu != 0 && menu_is_active(e, drag_menu) {
            let drag_tile = e.get(this, InterfaceManager::pDragOverTileTarget);
            let id = tile_menu_id(e, drag_tile);
            let current = e.get(this, InterfaceManager::pOverTileTarget);
            let drag_menu = e.get(this, InterfaceManager::pDragOverTileMenu);
            e.vcall(drag_menu, 0x18, &args![id, drag_tile, current]);
        }
    }
    if state.input_2 != 0 {
        idle_release(e, this, state);
    }
    idle_enter_leave(e, this, state);
}

/// `Tile::GetValue(tile, trait)` as the `double` it is read as in `ST0`.
fn tile_get_float(e: &mut Engine, tile: u32, trait_id: u32) -> f64 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id))
    )
    .into_ret()
    .f64()
}

/// The release of the button: the menu under the pointer is told (slot
/// `0xc`) and the tile's click trait pulses, when the press began on the
/// tile that is still under the pointer; the drag ends.
fn idle_release(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    let menu = e.get(this, InterfaceManager::pOverTileMenu);
    let tile = e.get(this, InterfaceManager::pOverTileTarget);
    let pressed = e.get(this, InterfaceManager::pDragOverTileTarget);
    if menu != 0
        && pressed == tile
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0e90,
            crate::dispatch::tile::get_value_q(e, crate::word_as(tile), crate::word_as(0xfaau32))
        )
        .addr()
            != 0
        && menu_is_active(e, menu)
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b110,
            crate::dispatch::tile_graph::play_tile_sound(
                e,
                crate::word_as(tile),
                crate::word_as(0xfcbu32)
            )
        );
        let tile = e.get(this, InterfaceManager::pOverTileTarget);
        let menu = e.get(this, InterfaceManager::pOverTileMenu);
        if tile != 0 {
            tile_set_int(e, tile, 0xfc7, 1);
            tile_set_int(e, tile, 0xfc7, 0);
            if menu != 0 {
                let id = tile_menu_id(e, tile);
                e.vcall(menu, 0xc, &args![id, tile]);
            }
        }
        if e.get(this, InterfaceManager::pOverTileTarget) == 0 {
            state.picked_tile = 0;
            state.picked_menu = 0;
        }
    }
    e.set(this, InterfaceManager::pDragOverTileTarget, 0);
    e.set(this, InterfaceManager::pDragOverTileMenu, 0);
    let drag = e.get(this, InterfaceManager::pDragTarget);
    if drag != 0 {
        tile_set_int(e, drag, 0xfea, -1i32 as u32);
        let drag = e.get(this, InterfaceManager::pDragTarget);
        tile_set_int(e, drag, 0xfeb, -1i32 as u32);
        e.set(this, InterfaceManager::pDragTarget, 0);
    }
}

/// Whether the menu under the pointer (`pOverTileMenu`) is active, at `0x70D44A` and `0x70D58D`.
fn over_menu_active(e: &mut Engine, _this: Ptr<InterfaceManager>, menu: u32) -> bool {
    menu_is_active(e, menu)
}

/// The pointer moved to another tile with no button down: leaves the old
/// tile and enters the new one (`DoLeave`, `DoEnter`, the menu virtuals).
fn idle_enter_leave(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    let current = e.get(this, InterfaceManager::pOverTileTarget);
    if state.picked_tile == current || state.input_0 != 0 || !pointer_shown(e, this) {
        return;
    }
    let menu = e.get(this, InterfaceManager::pOverTileMenu);
    if menu != 0 && over_menu_active(e, this, menu) {
        let tile = e.get(this, InterfaceManager::pOverTileTarget);
        tile_set_int(e, tile, 0xfc3, 0);
        // Is the picked tile a child of the tile being left?
        let found = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), state.picked_tile);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0049_c680,
                crate::dispatch::refs::list_find(
                    e,
                    crate::word_as(tile + 4),
                    crate::word_as(slot),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
        });
        let tile = e.get(this, InterfaceManager::pOverTileTarget);
        let id = tile_menu_id(e, tile);
        let menu = e.get(this, InterfaceManager::pOverTileMenu);
        if found != 0 {
            e.vcall(menu, 0x14, &args![id, tile]);
        } else {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_7ef0,
                crate::interface::interface_manager_p2::interface_manager_do_leave(
                    e,
                    crate::word_as(this),
                    crate::word_as(menu),
                    crate::word_as(id),
                    crate::word_as(tile)
                )
            );
        }
    }
    if state.picked_menu != 0 && menu_is_active(e, state.picked_menu) {
        e.set(this, InterfaceManager::pOverTileTarget, state.picked_tile);
        e.set(this, InterfaceManager::pOverTileMenu, state.picked_menu);
    } else {
        e.set(this, InterfaceManager::pOverTileTarget, 0);
        e.set(this, InterfaceManager::pOverTileMenu, 0);
    }
    let menu = e.get(this, InterfaceManager::pOverTileMenu);
    if menu != 0 && over_menu_active(e, this, menu) {
        if pointer_shown(e, this) {
            let tile = e.get(this, InterfaceManager::pOverTileTarget);
            e.set(this, InterfaceManager::pMouseOverTarget, tile);
        }
        let tile = e.get(this, InterfaceManager::pOverTileTarget);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b110,
            crate::dispatch::tile_graph::play_tile_sound(
                e,
                crate::word_as(tile),
                crate::word_as(0xfe8u32)
            )
        );
        let tile = e.get(this, InterfaceManager::pOverTileTarget);
        tile_set_int(e, tile, 0xfc3, 1);
        let tile = e.get(this, InterfaceManager::pOverTileTarget);
        let id = tile_menu_id(e, tile);
        let menu = e.get(this, InterfaceManager::pOverTileMenu);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_7e70,
            crate::interface::interface_manager_p2::interface_manager_do_enter(
                e,
                crate::word_as(this),
                crate::word_as(menu),
                crate::word_as(id),
                crate::word_as(tile)
            )
        );
    }
    // The seam before the motion test (`0x70D642`, ADR-0016): JIP LN NVSE's
    // MenuHandleMouseover hook runs the mouseover events of the menu under the pointer. While
    // the hook has no user: one load.
    if e.hook_users(engine_core::extend::Hook::MenuHandleMouseover) != 0 {
        e.site(0x0070_d642, &[this.addr()]);
    }
    if e.get(this, InterfaceManager::bMouseInMotion) != 0 {
        e.call(CLEAR_MOUSE_OVER_TARGET, &args![this]);
    }
}

/// Part of `idle_menu_mode`, when the pointer is shown: keeps the flag at
/// `+0x4b4` and decides `bMouseOverRenderedMenu` (`+0x170`); when the
/// rendered/pipboy menu is unchanged and `+0x4b8` is set, plays the
/// `UIMenuMode` sound and opens the stats, inventory or map page.
fn idle_menu_key_state(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    if !pointer_shown(e, this) {
        return;
    }
    if e.call(RENDERED_MENU_OR_PIPBOY, &args![this]).u32() == 0 {
        e.mem.set_u8(this.addr() + 0x4b4, 0);
    }
    let current = e.call(RENDERED_MENU_OR_PIPBOY, &args![this]).u32();
    let pipboy = typed_call!(
        crate::interface::FAMILY,
        0x0070_4370,
        crate::interface::interface_ranges::fn_00704370(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let rendered = e.get(this, InterfaceManager::pCurrentRenderedMenu);
    if current == pipboy {
        let blocked = e.get(this, InterfaceManager::bMouseInMotion) == 0
            || rendered == 0
            || typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4040,
                crate::cell_refs::operations::interface_manager_read_global(e)
            )
            .into_ret()
            .bool()
            || is_top_menu(e, 0x3e9)
            || is_top_menu(e, 0x41b)
            || e.mem.u8(this.addr() + 0x4b4) == 0;
        e.set(
            this,
            InterfaceManager::bMouseOverRenderedMenu,
            !blocked as u8,
        );
        if (e.mem.u32(this.addr() + 0x4b8) as i32) > 0 {
            idle_play_menu_mode_sound(e, this);
        }
    } else {
        let blocked = e.get(this, InterfaceManager::bMouseInMotion) == 0
            || rendered == 0
            || paused_or_trading(e, this)
            || is_top_menu(e, 0x3e9)
            || is_top_menu(e, 0x41b)
            || is_top_menu(e, 0x423)
            || {
                let rendered = e.get(this, InterfaceManager::pCurrentRenderedMenu);
                let held = (state.input_2 as i32 > 0) as u32;
                !e.vcall(
                    rendered,
                    0x18,
                    &args![held, this.addr() + 0x4ac, this.addr() + 0x4b0],
                )
                .bool()
            };
        e.set(
            this,
            InterfaceManager::bMouseOverRenderedMenu,
            !blocked as u8,
        );
    }
}

/// Plays the `UIMenuMode` sound and opens the page `+0x4b8` names (1 stats,
/// 2 inventory, 3 map); any other value releases the sound handle.
fn idle_play_menu_mode_sound(e: &mut Engine, this: Ptr<InterfaceManager>) {
    e.with_stack(12, |e, handle| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        e.with_stack(12, |e, found| {
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            let result = e
                .call(
                    AUDIO_GET_SOUND_HANDLE_BY_NAME,
                    &args![audio, found, UI_MENU_MODE_SOUND, 0x121u32],
                )
                .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(result)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(found))
            );
        });
        match e.mem.u32(this.addr() + 0x4b8) {
            1 => {
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
                e.call(SET_STATS_MENU_VISIBLE, &args![1u32, 0u32]);
            }
            2 => {
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
                e.call(SET_INVENTORY_MENU_VISIBLE, &args![1u32, 0u32, 1u32]);
            }
            3 => {
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
                e.call(SET_MAP_MENU_VISIBLE, &args![1u32, 0u32]);
            }
            _ => {
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8d10,
                    crate::bs_audio::handle::release(e, crate::word_as(handle))
                );
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// Part of `idle_menu_mode`, on `input_1` with the pointer in motion: the
/// tile under the pointer is clicked (menu virtual slot 8); a draggable
/// tile (`0xfe9`) starts a drag. Without a menu under the pointer the
/// console's pick display is refreshed.
fn idle_click(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    if e.get(this, InterfaceManager::bMouseInMotion) == 0 || state.input_1 == 0 {
        return;
    }
    let tile = e.get(this, InterfaceManager::pOverTileTarget);
    let menu = e.get(this, InterfaceManager::pOverTileMenu);
    if tile != 0 && menu != 0 && menu_is_active(e, menu) {
        e.set(this, InterfaceManager::pDragOverTileTarget, tile);
        e.set(this, InterfaceManager::pDragOverTileMenu, menu);
        let id = tile_menu_id(e, tile);
        e.vcall(menu, 8, &args![id, tile]);
        let tile = e.get(this, InterfaceManager::pOverTileTarget);
        if tile != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfe9u32))
            )
            .into_ret()
            .bool()
        {
            idle_start_drag(e, this, tile);
        }
    } else {
        let console = typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
        )
        .addr();
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4020,
            crate::cell_refs::methods::get_offset(e, crate::word_as(console))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_0880,
                crate::interface::interface_manager::fn_00710880(e, crate::word_as(this))
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0071_0ad0,
                crate::interface::interface_manager::interface_manager_display_current_pick_ref(
                    e,
                    crate::word_as(this)
                )
            );
        }
    }
}

/// The drag start of [`idle_click`]: the dragged tile is `tile`, the
/// pointer position (in menu space) is stored as the drag start and the
/// tile's drag traits are set from it.
fn idle_start_drag(e: &mut Engine, this: Ptr<InterfaceManager>, tile: u32) {
    e.set(this, InterfaceManager::pDragTarget, tile);
    let point = pointer_scaled(e, this);
    let drag = e.get(this, InterfaceManager::pDragTarget);
    let tile_x = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_13d0,
        crate::dispatch::tile::absolute_x(e, crate::word_as(drag))
    )
    .into_ret()
    .f32();
    let tile_y = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1440,
        crate::dispatch::tile::absolute_y(e, crate::word_as(drag))
    )
    .into_ret()
    .f32();
    let (x, y) = pointer_to_pipboy_space(e, this, point);
    let start_x = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x as f64)
    )
    .into_ret()
    .i32();
    e.set(this, InterfaceManager::iDragStartX, start_x);
    let start_y = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, y as f64)
    )
    .into_ret()
    .i32();
    e.set(this, InterfaceManager::iDragStartY, start_y);
    typed_call!(
        crate::ai::FAMILY,
        0x009e_3360,
        crate::ai::detailed_paths::force_move_mode(e, crate::word_as(this), crate::word_as(0u32))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_8500,
        crate::ai::fields::middle_high_process_set_acquire_object(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let origin_x = tile_get_float(e, drag, 0xfa1);
    tile_set_float(
        e,
        drag,
        0xff0,
        (x87_step(x as f64) - (x87_step(tile_x as f64) - origin_x)).single(),
    );
    let origin_y = tile_get_float(e, drag, 0xfa2);
    tile_set_float(
        e,
        drag,
        0xff1,
        (x87_step(y as f64) - (x87_step(tile_y as f64) - origin_y)).single(),
    );
    let start_x = e.get(this, InterfaceManager::iDragStartX);
    tile_set_int(e, drag, 0xfea, start_x as u32);
    let start_y = e.get(this, InterfaceManager::iDragStartY);
    tile_set_int(e, drag, 0xfeb, start_y as u32);
    tile_set_float(e, drag, 0xfec, (x as f64 - tile_x as f64) as f32);
    tile_set_float(e, drag, 0xfed, (y as f64 - tile_y as f64) as f32);
    e.set(this, InterfaceManager::fDragOffsetLastX, 0.0);
    e.set(this, InterfaceManager::fDragOffsetLastY, 0.0);
}

/// Part of `idle_menu_mode`: with `input_0` (a button held) the menu under
/// the pointer and the drag-over menu are told (slots 0x20 and 0x24) and
/// the dragged tile follows the cursor offset; with no button held the
/// wheel scrolls the menu (`DoWheelMove`) or steps the console's pick list.
fn idle_button_and_wheel(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    if state.input_0 != 0 {
        let menu = e.get(this, InterfaceManager::pOverTileMenu);
        if menu != 0 {
            let tile = e.get(this, InterfaceManager::pOverTileTarget);
            let id = tile_menu_id(e, tile);
            e.vcall(menu, 0x20, &args![id, tile]);
        }
        let drag_menu = e.get(this, InterfaceManager::pDragOverTileMenu);
        let tile = e.get(this, InterfaceManager::pOverTileTarget);
        if drag_menu != 0 && tile != 0 {
            let id = tile_menu_id(e, tile);
            e.vcall(drag_menu, 0x24, &args![id, tile]);
        }
        let drag = e.get(this, InterfaceManager::pDragTarget);
        if drag != 0 {
            let offset_x = typed_call!(
                crate::forms::FAMILY,
                0x005f_5f80,
                crate::forms::fields::read_u32_at_60_2(e, crate::word_as(this))
            )
            .into_ret()
            .i32();
            let last_x = e.get(this, InterfaceManager::fDragOffsetLastX);
            tile_set_float(e, drag, 0xfee, (offset_x as f64 - last_x as f64) as f32);
            let offset_y = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(this))
            )
            .into_ret()
            .i32();
            let last_y = e.get(this, InterfaceManager::fDragOffsetLastY);
            let drag = e.get(this, InterfaceManager::pDragTarget);
            tile_set_float(e, drag, 0xfef, (offset_y as f64 - last_y as f64) as f32);
            let offset_x = typed_call!(
                crate::forms::FAMILY,
                0x005f_5f80,
                crate::forms::fields::read_u32_at_60_2(e, crate::word_as(this))
            )
            .into_ret()
            .i32();
            e.set(this, InterfaceManager::fDragOffsetLastX, offset_x as f32);
            let offset_y = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(this))
            )
            .into_ret()
            .i32();
            e.set(this, InterfaceManager::fDragOffsetLastY, offset_y as f32);
        }
    } else if e.get(this, InterfaceManager::fMouseWheel) != 0.0 {
        let menu = e.get(this, InterfaceManager::pOverTileMenu);
        if menu != 0 {
            let mut tile = e.get(this, InterfaceManager::pOverTileTarget);
            // The nearest tile (starting at the one under the pointer)
            // that wants the wheel (`0xff2`), walking up through
            // `Tile::GetParent`.
            while !typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xff2u32))
            )
            .into_ret()
            .bool()
                && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile)) != 0
            {
                tile = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
            }
            if tile != 0
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xff2u32)
                    )
                )
                .into_ret()
                .bool()
            {
                let wheel = typed_call!(
                    crate::interface::FAMILY,
                    0x0070_ec70,
                    crate::interface::unplaced_a_012::truncated_float_at_44(
                        e,
                        crate::word_as(this)
                    )
                )
                .into_ret()
                .i32();
                tile_set_int(e, tile, 0xff3, (wheel / -120) as u32);
                tile_set_int(e, tile, 0xff3, 0);
                let id = tile_menu_id(e, tile);
                let menu = e.get(this, InterfaceManager::pOverTileMenu);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_8080,
                    crate::interface::interface_manager_p2::interface_manager_do_wheel_move(
                        e,
                        crate::word_as(this),
                        crate::word_as(menu),
                        crate::word_as(id),
                        crate::word_as(tile)
                    )
                );
            }
        } else {
            let console = typed_call!(
                crate::interface::FAMILY,
                0x0071_b160,
                crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
            )
            .addr();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4020,
                crate::cell_refs::methods::get_offset(e, crate::word_as(console))
            )
            .into_ret()
            .bool()
            {
                let wheel = typed_call!(
                    crate::interface::FAMILY,
                    0x0070_ec70,
                    crate::interface::unplaced_a_012::truncated_float_at_44(
                        e,
                        crate::word_as(this)
                    )
                )
                .into_ret()
                .i32();
                let step = if wheel >= 0 { 1 } else { -1 };
                let index = e.get(this, InterfaceManager::iCurrentPickIndex) + step;
                e.set(this, InterfaceManager::iCurrentPickIndex, index);
                let last = typed_call!(
                    crate::ai::FAMILY,
                    0x005a_e380,
                    crate::ai::vats::vats_get_count(e, crate::word_as(this.addr() + 0x70))
                )
                .into_ret()
                .u32();
                if index < -1 {
                    e.set(
                        this,
                        InterfaceManager::iCurrentPickIndex,
                        last.wrapping_sub(1) as i32,
                    );
                } else if (last.wrapping_sub(1)) < index as u32 {
                    e.set(this, InterfaceManager::iCurrentPickIndex, -1);
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_0ad0,
                    crate::interface::interface_manager::interface_manager_display_current_pick_ref(
                        e,
                        crate::word_as(this)
                    )
                );
            }
        }
    }
}

/// Reads the next controls event: `(kind, key code)` from
/// `Controls`' event queue (`00a23820`, which writes the key code to the
/// word at `slot`).
fn read_controls_event(e: &mut Engine, slot: Ptr) -> u32 {
    let owner = e.global::<u32>(CONTROLS_OWNER);
    let controls = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(owner))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_3820,
        crate::dispatch::unplaced_b_g2::controls_read_keyboard_event(
            e,
            crate::word_as(controls),
            crate::word_as(slot)
        )
    )
    .into_ret()
    .u32()
}

/// Reads events until one that is not kind 2, running `007166f0(0)` and
/// `007154b0` on each kind-2 event (key modifier changes), and returns the
/// `007154b0` result for the last one.
fn translate_controls_events(e: &mut Engine, this: Ptr<InterfaceManager>, slot: Ptr) -> u32 {
    let mut kind = read_controls_event(e, slot);
    while kind == 2 {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_66f0,
            crate::interface::lifecycle::interfacemanager_update_fade_clock_read(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        let code = e.mem.u32(slot.addr());
        typed_call!(
            crate::interface::FAMILY,
            0x0071_54b0,
            crate::interface::interface_manager::fn_007154b0(
                e,
                crate::word_as(this),
                crate::word_as(kind),
                crate::word_as(code)
            )
        );
        kind = read_controls_event(e, slot);
    }
    let code = e.mem.u32(slot.addr());
    typed_call!(
        crate::interface::FAMILY,
        0x0071_54b0,
        crate::interface::interface_manager::fn_007154b0(
            e,
            crate::word_as(this),
            crate::word_as(kind),
            crate::word_as(code)
        )
    )
    .into_ret()
    .u32()
}

/// `Idle`'s pad menu event (0070df99 .. 0070dfc0): with a pad in use and the pointer hidden, the
/// top pad button goes to the menus (`DoGamepadEvent(0)`); the exe `JNZ`s past it when
/// `bShowMouse` is set.
fn idle_pad_menu_event(e: &mut Engine, this: Ptr<InterfaceManager>) {
    if !pointer_shown(e, this) {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_f6e0,
            crate::interface::interface_manager::interface_manager_do_gamepad_event(
                e,
                crate::word_as(this),
                crate::word_as(0)
            )
        );
    }
}

/// Part of `idle_menu_mode`: gamepad events, then the key events: each is
/// translated to a menu key (`007154b0`), offered to the console, then to
/// the frontmost menu (virtual slot `0x30`), then to the `_PCButton_<key>`
/// child tile of the menu; keys nobody took become gamepad events
/// (`DoGamepadEvent`).
fn idle_gamepad_events(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    idle_pad_menu_event(e, this);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let mut key = translate_controls_events(e, this, slot);
        if key == 0 {
            key = typed_call!(
                crate::interface::FAMILY,
                0x0071_6730,
                crate::interface::interface_manager::fn_00716730(
                    e,
                    crate::word_as(this),
                    crate::word_as(1.0f32)
                )
            )
            .into_ret()
            .u32();
        }
        let mut consumed = false;
        state.console = typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, crate::word_as(0u32))
        )
        .addr();
        if key != 0 && state.console != 0 {
            loop {
                let code = e.mem.u32(slot.addr());
                consumed = if code == 0x29 {
                    false
                } else {
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0071_b210,
                        crate::interface::console_input::menu_console_idle(
                            e,
                            crate::word_as(state.console),
                            crate::word_as(key)
                        )
                    ))
                    .bool()
                };
                if consumed {
                    key = translate_controls_events(e, this, slot);
                }
                if !(key != 0 && consumed) {
                    break;
                }
            }
        }
        if key == 0
            && pointer_shown(e, this)
            && typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(state.controls),
                    crate::word_as(0x1cu32),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32()
                != 0
            && is_top_menu(e, 0x3e9)
        {
            key = 1;
            typed_call!(
                crate::interface::FAMILY,
                0x0070_ec20,
                crate::interface::components::interfacemanager_set_stride(
                    e,
                    crate::word_as(Ptr::<()>::new(state.controls)),
                    crate::word_as(0x1ci32),
                    crate::word_as(0i32)
                )
            );
        }
        let code = e.mem.u32(slot.addr());
        if key != 0 && !consumed {
            idle_dispatch_key(e, this, state, key, code);
        }
    });
    // Sad-face messages for the two controller buttons `0x19` and `0x1a`.
    for (button, holder) in [(0x19u32, MESSAGE_HOLDER_19), (0x1a, MESSAGE_HOLDER_1A)] {
        if typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(state.controls),
                crate::word_as(button),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32()
            != 0
            && !typed_call!(
                crate::dispatch::FAMILY,
                0x0070_edf0,
                crate::dispatch::xui::xui_up(e)
            )
            .into_ret()
            .bool()
        {
            let text = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(holder))
            )
            .into_ret()
            .u32();
            let size: f32 = e.global(MESSAGE_ICON_SIZE);
            e.call(
                SHOW_ICON_MESSAGE,
                &args![text, 0u32, MESSAGE_ICON_PATH, 0u32, size, 0u32],
            );
        }
    }
}

/// A key `Idle` has translated and nobody consumed: the frontmost menu may
/// take it (slot `0x30`), else the matching `_PCButton_` tile is clicked,
/// else the key becomes a gamepad event.
fn idle_dispatch_key(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    state: &mut IdleState,
    key: u32,
    code: u32,
) {
    let menu_manager = typed_call!(
        crate::interface::FAMILY,
        0x0071_e290,
        crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    let frontmost = typed_call!(
        crate::interface::FAMILY,
        0x0072_0e60,
        crate::interface::menu_manager::menu_manager_get_frontmost_menu(
            e,
            crate::word_as(menu_manager)
        )
    )
    .into_ret()
    .u32();
    let mut taken = false;
    let mut pipboy_key = false;
    if typed_call!(
        crate::interface::FAMILY,
        0x0071_7920,
        crate::interface::interface_manager_p2::interface_manager_is_pipboy_menu_topmost(e)
    )
    .into_ret()
    .bool()
    {
        let controls_owner = e.global::<u32>(CONTROLS_OWNER);
        let controls = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(controls_owner))
        )
        .into_ret()
        .u32();
        let page_key = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(controls),
                crate::word_as(0xeu32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32()
            != 0
            || {
                let controls = typed_call!(
                    crate::game_update::FAMILY,
                    0x0087_7720,
                    crate::game_update::readers::controls(e, crate::word_as(controls_owner))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4660,
                    crate::game_update::controls::control_state(
                        e,
                        crate::word_as(controls),
                        crate::word_as(0xeu32),
                        crate::word_as(2u32)
                    )
                )
                .into_ret()
                .u32()
                    != 0
            };
        if page_key {
            let controls = typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(controls_owner))
            )
            .into_ret()
            .u32();
            pipboy_key = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4180,
                crate::game_update::controls::keyboard_state(
                    e,
                    crate::word_as(controls),
                    crate::word_as(0xfu32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
                == 0;
        }
    }
    state.keyboard_handled = false;
    if frontmost != 0 && !pipboy_key {
        taken = e.vcall(frontmost, 0x30, &args![key]).bool();
        state.keyboard_handled = taken;
    }
    if !taken && frontmost != 0 && !pipboy_key {
        idle_click_key_tile(e, frontmost, code);
    }
    if !taken {
        let event = match key {
            0x8000_0001 => 4,
            0x8000_0002 => 3,
            0x8000_0003 => 1,
            0x8000_0004 => 2,
            0x8000_0008 => {
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0070_ecf0,
                    crate::interface::unplaced_a_012::has_flag_bit2_at_14c(e, crate::word_as(this))
                )
                .into_ret()
                .bool()
                {
                    0xb
                } else if typed_call!(
                    crate::interface::FAMILY,
                    0x0070_ecd0,
                    crate::interface::records::interface_manager_i_modifier_keys_bit_0_set(
                        e,
                        crate::word_as(this)
                    )
                )
                .into_ret()
                .bool()
                {
                    0xc
                } else {
                    -2
                }
            }
            0x8000_0009 => 0xf,
            0x8000_000a => 0x10,
            _ => 0,
        };
        let event = if event == 4
            && typed_call!(
                crate::interface::FAMILY,
                0x0070_ecf0,
                crate::interface::unplaced_a_012::has_flag_bit2_at_14c(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
        {
            0xd
        } else {
            event
        };
        let event = if event == 3
            && typed_call!(
                crate::interface::FAMILY,
                0x0070_ecf0,
                crate::interface::unplaced_a_012::has_flag_bit2_at_14c(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
        {
            0xe
        } else {
            event
        };
        if event != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_f6e0,
                crate::interface::interface_manager::interface_manager_do_gamepad_event(
                    e,
                    crate::word_as(this),
                    crate::word_as(event)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a2_37b0,
                crate::dispatch::runtime_objects::controls_clear_keystrokes(
                    e,
                    crate::word_as(state.controls)
                )
            );
        }
    }
}

/// The pause test of the rendered-menu pointer (`004a4040` at `0x70D6DA`: the start menu is up).
fn paused_or_trading(e: &mut Engine, _this: Ptr<InterfaceManager>) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4040,
        crate::cell_refs::operations::interface_manager_read_global(e)
    )
    .into_ret()
    .bool()
}

/// The open Pip-Boy's close test reads the pad (`004b71d0` at `0x70E854`).
fn open_pipboy_reads_the_pad(e: &mut Engine) -> bool {
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
}

/// The `_PCButton_<key>` child tile of the frontmost menu: when it is
/// enabled (`0xfa3`) it is clicked (`0xfaf` set: sound, click pulse and the
/// menu's slot `0xc`), else the "not allowed" menu sound plays.
fn idle_click_key_tile(e: &mut Engine, frontmost: u32, code: u32) {
    let controls = {
        let controls_owner = e.global::<u32>(CONTROLS_OWNER);
        typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(controls_owner))
        )
        .into_ret()
        .u32()
    };
    let key_char = typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_38a0,
        crate::dispatch::unplaced_b_g2::controls_translate_key_code(
            e,
            crate::word_as(controls),
            crate::word_as(code),
            crate::word_as(0xffu32)
        )
    )
    .into_ret()
    .u32();
    let name = e.with_stack(0x10, |e, buffer| {
        e.call(
            FORMAT_STRING,
            &args![
                buffer,
                0x10u32,
                FORMAT_PC_BUTTON,
                PC_BUTTON_PREFIX,
                key_char
            ],
        );
        let lookup = |e: &mut Engine| {
            let trait_id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(buffer))
            )
            .into_ret()
            .u32();
            let root = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, frontmost));
            let string = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11f0,
                crate::dispatch::tile::get_string(
                    e,
                    crate::word_as(root),
                    crate::word_as(trait_id)
                )
            )
            .addr();
            let root = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, frontmost));
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3da0,
                crate::dispatch::tile::child_by_name(
                    e,
                    crate::word_as(root),
                    crate::word_as(string)
                )
            )
            .addr()
        };
        lookup(e)
    });
    if name != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(name), crate::word_as(0xfa3u32))
        )
        .into_ret()
        .bool()
    {
        let clickable = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(name), crate::word_as(0xfafu32))
        )
        .into_ret()
        .bool();
        if clickable {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_b110,
                crate::dispatch::tile_graph::play_tile_sound(
                    e,
                    crate::word_as(name),
                    crate::word_as(0xfcbu32)
                )
            );
            tile_set_int(e, name, 0xfc7, 1);
            tile_set_int(e, name, 0xfc7, 0);
            let id = tile_menu_id(e, name);
            e.vcall(frontmost, 0xc, &args![id, name]);
        } else {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(2u32)
                )
            );
        }
    }
}

/// The last part of `Idle`, after the mode-dependent work: the console
/// toggle (key `0x1d`), the start menu key (`0x1c`), the menus' per-frame
/// virtual (slot `0x2c`), the pipboy hot keys (`0x3b`..`0x3d`), the dialog
/// pause, and the pipboy/tutorial updates.
fn idle_console_and_hot_keys(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    let mut console_wanted = false;
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_ed10,
        crate::interface::unplaced_a_012::get_interface_flag_byte(e)
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_ed20,
            crate::interface::unplaced_a_012::set_interface_flag_byte(e, crate::word_as(0u32))
        );
        let console = typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
        )
        .addr();
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4020,
            crate::cell_refs::methods::get_offset(e, crate::word_as(console))
        )
        .into_ret()
        .bool()
        {
            console_wanted = true;
        }
    }
    // JIP LN NVSE's G58 at `0x0070E5FE` (group GA's row and handler, a fix row: the call
    // becomes ToggleConsoleHook): the seam with the call's three words answers the query in
    // its place. One load while JIP's fixes are not in.
    let jip_key = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0070_e5fe, &[state.controls, 0x1d, 1])
    } else {
        None
    };
    let key = match jip_key {
        Some(answer) => answer,
        None => typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(state.controls),
                crate::word_as(0x1du32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32(),
    };
    if key != 0 || console_wanted {
        state.console = typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_37b0,
            crate::dispatch::runtime_objects::controls_clear_keystrokes(
                e,
                crate::word_as(state.controls)
            )
        );
        if typed_call!(
            crate::interface::FAMILY,
            0x0071_d580,
            crate::interface::menu_console::menu_console_toggle_visible(
                e,
                crate::word_as(state.console)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_4d90,
                crate::interface::interface_manager::interface_manager_add_to_enter_stack(
                    e,
                    crate::word_as(this),
                    crate::word_as(3u32)
                )
            );
        } else {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_4fd0,
                crate::interface::interface_manager::interface_manager_pop_from_enter_stack(
                    e,
                    crate::word_as(this),
                    crate::word_as(3u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4660,
        crate::game_update::controls::control_state(
            e,
            crate::word_as(state.controls),
            crate::word_as(0x1cu32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        idle_start_menu_key(e, this);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_df80,
        crate::dispatch::debug_queue::tick(e)
    );
    // The unreachable `Interface::InDialog` / `SetDialogPause` path of the
    // compiled code (guarded by a local that is always 0) is omitted.
    e.set_global(MENU_LOOP_ABORT, 0u8);
    let root = e.get(this, InterfaceManager::pMenusRoot);
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, root + 4));
    e.with_stack(4, |e, cursor| {
        e.mem.set_u32(cursor.addr(), first);
        while e.mem.u32(cursor.addr()) != 0 && e.global::<u8>(MENU_LOOP_ABORT) == 0 {
            // Returns the element pointer and advances the cursor.
            let element = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(root + 4), crate::word_as(cursor))
            )
            .into_ret()
            .u32();
            let child = e.mem.u32(element);
            if child != 0 {
                let menu = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3c90,
                    crate::dispatch::tile_graph::get_menu(e, crate::word_as(child))
                )
                .addr();
                if menu != 0 {
                    e.vcall(menu, 0x2c, &args![]);
                }
            }
        }
    });
    if e.global::<u8>(MENU_LOOP_ABORT) != 0 {
        e.set_global(MENU_LOOP_ABORT, 0u8);
        return;
    }
    let mode_word = e.get(this, InterfaceManager::field_4bc);
    let key_down = if mode_word == 3 {
        if !open_pipboy_reads_the_pad(e) {
            typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(state.controls),
                    crate::word_as(0xeu32),
                    crate::word_as(2u32)
                )
            )
            .into_ret()
            .u32()
                != 0
                && !state.menu_blocks_pointer
        } else {
            (typed_call!(
                crate::interface::FAMILY,
                0x0071_7a40,
                crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                    e,
                    crate::word_as(10u32),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .i32()
                == 1
                || typed_call!(
                    crate::interface::FAMILY,
                    0x0071_7a40,
                    crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                        e,
                        crate::word_as(6u32),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .i32()
                    == 1)
                && !state.menu_blocks_pointer
        }
    } else {
        let player = e.global::<u32>(PLAYER_SINGLETON);
        typed_call!(
            crate::interface::FAMILY,
            0x0070_edc0,
            crate::interface::fields::interfacemanager_read_u8_at_d54(
                e,
                crate::word_as(Ptr::<()>::new(player))
            )
        )
        .into_ret()
        .u8()
            != 0
    };
    if key_down && e.get(this, InterfaceManager::field_4bc) == 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_f4e0,
            crate::interface::interface_manager::fn_0070f4e0(
                e,
                crate::word_as(this),
                crate::word_as(0),
                crate::word_as(0)
            )
        );
    } else {
        let weapon_state = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, WEAPON_STATE_OBJECT)
        );
        let player = e.global::<u32>(PLAYER_SINGLETON);
        let anything = weapon_state != 0 || e.vcall(player, 0x22c, &args![0u32]).bool() || key_down;
        let mode_word = e.get(this, InterfaceManager::field_4bc) as i32;
        // 0070e952: the pointer hidden here, not shown (a player's report: a pad never closed
        // the pipboy while the test was the other one).
        if anything && pad_pointer_hidden(e, this) && mode_word > 0 && mode_word <= 3 {
            e.inline_helper().call(0x0070_f690, &args![this, 0u32]);
            let owner = e.global::<u32>(CONTROLS_OWNER);
            let controls = typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::bs_core::FAMILY,
                0x00a2_53d0,
                crate::bs_core::xcontrols::controls_clear_user_actions(e, crate::word_as(controls))
            );
        }
    }
    idle_pipboy_hot_keys(e, this, state);
    let top = typed_call!(
        crate::interface::FAMILY,
        0x0071_4f00,
        crate::interface::interface_manager::interface_manager_get_enter_stack_top(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if top == 0
        || typed_call!(
            crate::interface::FAMILY,
            0x0071_7920,
            crate::interface::interface_manager_p2::interface_manager_is_pipboy_menu_topmost(e)
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_ee80,
            crate::interface::interface_manager::interface_manager_update_pipboy(
                e,
                crate::word_as(this)
            )
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0071_82e0,
        crate::interface::interface_manager_p2::tutorial_manager_update(
            e,
            crate::word_as(this.addr() + 0x4d4)
        )
    );
}

/// The start menu key (`0x1c`): opens the start menu or closes it again,
/// or queues the pause menu, depending on the menus already open.
fn idle_start_menu_key(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let manager = typed_call!(
        crate::interface::FAMILY,
        0x0071_e290,
        crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::interface::FAMILY,
        0x0072_0f90,
        crate::interface::menu_manager::menu_manager_is_menu_open(
            e,
            crate::word_as(manager),
            crate::word_as(0x3efu32)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0070_edf0,
        crate::dispatch::xui::xui_up(e)
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let mode_word = e.get(this, InterfaceManager::field_4bc);
    if mode_word != 3 && mode_word != 0 {
        return;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4040,
        crate::cell_refs::operations::interface_manager_read_global(e)
    )
    .into_ret()
    .bool()
        && is_top_menu(e, 0x3f5)
        && e.call(IS_TOP_MENU_FADED_IN, &args![]).bool()
    {
        let top = typed_call!(
            crate::interface::FAMILY,
            0x0071_4f00,
            crate::interface::interface_manager::interface_manager_get_enter_stack_top(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .i32();
        let start_menu = typed_call!(
            crate::interface::FAMILY,
            0x0070_ede0,
            crate::interface::unplaced_a_012::constant_menu_id_3f5(e)
        )
        .into_ret()
        .i32();
        if top == start_menu && !e.inline_helper().call(0x0070_ee30, &[]).bool() {
            typed_call!(
                crate::interface::FAMILY,
                0x007c_e7a0,
                crate::interface::menu_selection::start_close(e, crate::word_as(1u32))
            );
        }
    } else if e.global::<u8>(START_MENU_ALLOWED) != 0 {
        let flag = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(START_MENU_SETTING))
        )
        .into_ret()
        .u32();
        if e.mem.u32(flag) == 1 {
            e.call(START_MENU_CREATE, &args![1u32, 0u32]);
        } else if !typed_call!(
            crate::interface::FAMILY,
            0x0070_ec00,
            crate::interface::unplaced_a_012::is_interface_state_nonzero(e)
        )
        .into_ret()
        .bool()
        {
            e.call(
                QUEUE_MENU_CREATE,
                &args![6u32, 0u32, 0u32, 0u32, 1u32, 0u32],
            );
        }
    }
}

/// The pipboy hot keys (`0x3b` stats, `0x3c` inventory, `0x3d` map) in the
/// two pipboy modes: in mode 0 they open the pipboy page, in mode 3 they
/// switch to it (or leave the pipboy when it is already shown).
fn idle_pipboy_hot_keys(e: &mut Engine, this: Ptr<InterfaceManager>, state: &mut IdleState) {
    let mut menu = 0u32;
    let mut pressed = false;
    for (key, id) in [(0x3bu32, 0x3ebu32), (0x3c, 0x3ea), (0x3d, 0x3ff)] {
        if typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4180,
            crate::game_update::controls::keyboard_state(
                e,
                crate::word_as(state.controls),
                crate::word_as(key),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32()
            != 0
        {
            menu = id;
            pressed = true;
            break;
        }
    }
    if pressed && e.get(this, InterfaceManager::field_4bc) == 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_f4e0,
            crate::interface::interface_manager::fn_0070f4e0(
                e,
                crate::word_as(this),
                crate::word_as(0),
                crate::word_as(menu)
            )
        );
    }
    if pressed && e.get(this, InterfaceManager::field_4bc) == 3 {
        let root = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
        )
        .addr();
        let shown = tile_get_float(e, root, 0x1771);
        if menu as f64 == shown {
            e.inline_helper().call(0x0070_f690, &args![this, 0u32]);
        } else if menu == 0x3ea {
            e.call(SET_INVENTORY_MENU_VISIBLE, &args![1u32, 0u32, 1u32]);
        } else if menu == 0x3eb {
            e.call(SET_STATS_MENU_VISIBLE, &args![1u32, 0u32]);
        } else if menu == 0x3ff {
            e.call(SET_MAP_MENU_VISIBLE, &args![1u32, 0u32]);
        }
    }
}

// Typed from 0070ee80
/// `InterfaceManager::UpdatePipboy` (Xbox PDB): the pipboy state machine
/// (`+0x4bc`): 1 raising it (closes the container menu or the terminal, or
/// starts the pipboy-up animation, sound and menu), 2 waiting for the
/// animation to reach the pipboy pose, 3 open (keeps the map tidy), 4
/// lowering, 5 waiting for the player to stop being in the pipboy.
/// Callbacks stored at `+0x4c0` run when a transition finishes.
pub fn interface_manager_update_pipboy(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let player = e.global::<u32>(PLAYER_SINGLETON);
    match e.get(this, InterfaceManager::field_4bc) {
        1 => {
            if is_top_menu(e, 0x3f0) {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0075_b750,
                    crate::interface::inventory_dialog::container_menu_close(e)
                );
            } else if is_top_menu(e, 0x421) || is_top_menu(e, 0x41f) {
                let rendered = e.get(this, InterfaceManager::pCurrentRenderedMenu);
                typed_call!(
                    crate::interface::FAMILY,
                    0x007f_fd50,
                    crate::interface::operations::forenderedterminal_invoke_menu_object(
                        e,
                        crate::word_as(rendered)
                    )
                );
            } else {
                let action = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7570,
                    crate::ai::actor_steps::anim_action(e, crate::word_as(player))
                )
                .into_ret()
                .u32();
                // The animation actions during which the pipboy cannot be
                // raised: 0-6, 8-0xd and 0x11.
                let blocked = matches!(action, 0..=6 | 8..=0xd | 0x11);
                if !blocked {
                    pipboy_raise(e, this, player);
                }
            }
        }
        2 => {
            let mut animation = typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(
                    e,
                    crate::word_as(player),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            if animation != 0
                && typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(2u32)
                    )
                )
                .addr()
                    != 0
            {
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0070_f490,
                    crate::interface::interface_manager::fn_0070f490(
                        e,
                        crate::word_as(Ptr::<()>::new(animation)),
                        crate::word_as(2)
                    )
                )
                .into_ret()
                .u32()
                    == 1
                {
                    pipboy_pose_reached(e, this, player, &mut animation);
                }
            } else {
                let pipboy = e.call(GET_PIPBOY_STATIC, &args![]).u32();
                typed_call!(
                    crate::interface::FAMILY,
                    0x007f_a7a0,
                    crate::interface::control::fo_pipboy_manager_fade_light_effect(
                        e,
                        crate::word_as(pipboy),
                        crate::word_as(0u32)
                    )
                );
                e.set(this, InterfaceManager::field_4bc, 4);
            }
            if typed_call!(
                crate::interface::FAMILY,
                0x007a_1750,
                crate::interface::map_menu_p2::fn_007a1750(e)
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_ffb0,
                    crate::interface::map_menu_p3::fn_0079ffb0(e, crate::word_as(0u32))
                );
            }
        }
        3 => {
            if typed_call!(
                crate::interface::FAMILY,
                0x007a_1750,
                crate::interface::map_menu_p2::fn_007a1750(e)
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_ffb0,
                    crate::interface::map_menu_p3::fn_0079ffb0(e, crate::word_as(0u32))
                );
            }
        }
        4 => {
            if (typed_call!(
                crate::interface::FAMILY,
                0x0071_4fd0,
                crate::interface::interface_manager::interface_manager_pop_from_enter_stack(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .i32())
                >= 0
            {
                let pipboy = e.call(GET_PIPBOY_STATIC, &args![]).u32();
                typed_call!(
                    crate::interface::FAMILY,
                    0x007f_a7a0,
                    crate::interface::control::fo_pipboy_manager_fade_light_effect(
                        e,
                        crate::word_as(pipboy),
                        crate::word_as(0u32)
                    )
                );
                if e.vcall(player, 0x214, &args![]).i32() == 4 {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                    typed_call!(crate::ai::FAMILY, 0x0092_1250, crate::ai::operations::middle_high_process_reload_dynamic_idle_on_1st_person(e, crate::word_as(process), crate::word_as(player)));
                }
                let animation = typed_call!(
                    crate::game_update::FAMILY,
                    0x0095_0a60,
                    crate::game_update::player_steps::animation(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
                let group = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_01b0,
                    crate::extra_data::objects::sequence_word(
                        e,
                        crate::word_as(animation),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u16();
                e.vcall(player, 0x4b0, &args![group as u32, 1u32]);
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_1490,
                    crate::interface::map_menu_p2::map_menu_clear_map_memory(e)
                );
                loop {
                    let manager = typed_call!(
                        crate::game_update::FAMILY,
                        0x004b_7210,
                        crate::game_update::readers::platform_swap_word(e)
                    )
                    .into_ret()
                    .u32();
                    if e.mem.u8(manager + 0x20) == 0 {
                        break;
                    }
                    let manager = typed_call!(
                        crate::game_update::FAMILY,
                        0x004b_7210,
                        crate::game_update::readers::platform_swap_word(e)
                    )
                    .into_ret()
                    .u32();
                    let sound = e.mem.u8(manager + 0x20).wrapping_sub(1);
                    e.mem.set_u8(manager + 0x20, sound);
                    let audio = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_3a70,
                        crate::game_update::readers::audio(e)
                    )
                    .into_ret()
                    .u32();
                    e.call(AUDIO_UNPAUSE_TYPE_4000_0000, &args![audio]);
                }
                e.set(this, InterfaceManager::field_4bc, 5);
            }
        }
        5 if !typed_call!(
            crate::ai::FAMILY,
            0x0096_7ae0,
            crate::ai::playercharacter_p4::player_character_is_pipboy_active(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .bool() =>
        {
            let animation = typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(
                    e,
                    crate::word_as(player),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            let group = typed_call!(
                crate::extra_data::FAMILY,
                0x0043_01b0,
                crate::extra_data::objects::sequence_word(
                    e,
                    crate::word_as(animation),
                    crate::word_as(2u32)
                )
            )
            .into_ret()
            .u16();
            e.vcall(player, 0x4b0, &args![group as u32, 1u32]);
            e.set(this, InterfaceManager::field_4bc, 0);
            run_pipboy_callback(e, this);
        }
        _ => {}
    }
}

/// Runs and clears the callback stored at `+0x4c0`, if any.
fn run_pipboy_callback(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let callback = e.get(this, InterfaceManager::field_4c0);
    if callback != 0 {
        e.call(callback, &args![]);
        e.set(this, InterfaceManager::field_4c0, 0);
    }
}

/// State 1 of `UpdatePipboy`: clears the player's current animation groups,
/// plays the pipboy-up group (`0xe2`), fades the light effect in, plays
/// `UIPipBoyAccessUp`, stops the get-hit image space modifier, pauses the
/// sound once more and opens the pipboy menu (state 2).
fn pipboy_raise(e: &mut Engine, this: Ptr<InterfaceManager>, player: u32) {
    let mut animation = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(
            e,
            crate::word_as(player),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if animation != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_6080,
            crate::animation::anim_object::clear_group(
                e,
                crate::word_as(animation),
                crate::word_as(1u32),
                crate::word_as(0.0f32)
            )
        );
        animation = typed_call!(
            crate::game_update::FAMILY,
            0x0095_0a60,
            crate::game_update::player_steps::animation(
                e,
                crate::word_as(player),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
    }
    if animation == 0 {
        return;
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6080,
        crate::animation::anim_object::clear_group(
            e,
            crate::word_as(animation),
            crate::word_as(1u32),
            crate::word_as(0.0f32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0460,
        crate::ai::process_tasks::player_character_force_temp_1st_person(
            e,
            crate::word_as(player),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_4740,
        crate::animation::anim_object::play_group(
            e,
            crate::word_as(animation),
            crate::word_as(0xe2u32),
            crate::word_as(1u32),
            crate::word_as(-1i32),
            crate::word_as(-1i32)
        )
    );
    let pipboy = e.call(GET_PIPBOY_STATIC, &args![]).u32();
    typed_call!(
        crate::interface::FAMILY,
        0x007f_a7a0,
        crate::interface::control::fo_pipboy_manager_fade_light_effect(
            e,
            crate::word_as(pipboy),
            crate::word_as(1u32)
        )
    );
    e.with_stack(12, |e, found| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let handle = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, found, PIPBOY_ACCESS_UP_SOUND, 0x121u32],
            )
            .u32();
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(found))
        );
    });
    let get_hit = e.call(IMAGE_SPACE_GET_HIT, &args![]).u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_9c90,
        crate::cell_refs::scene_effects::form_stop(e, crate::word_as(get_hit))
    );
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let sound = e.mem.u8(manager + 0x20).wrapping_add(1);
    e.mem.set_u8(manager + 0x20, sound);
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_bba0,
        crate::dispatch::forward::interfacemanager_forward_audio_pause_type(
            e,
            crate::word_as(Ptr::<()>::new(audio))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_2590,
        crate::ai::methods::playercharacter_invoke_function_3(e, crate::word_as(player))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_4d90,
        crate::interface::interface_manager::interface_manager_add_to_enter_stack(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );
    e.call(INTERFACE_SHOW_MENUS, &args![]);
    e.set(this, InterfaceManager::field_4bc, 2);
}

/// State 2 of `UpdatePipboy` once the animation reached the pipboy pose:
/// shows the HUD for it, lets a drawn weapon's wobble clear, advances the
/// animation to the end of the pose, runs the pending callback and enters
/// the rendered pipboy menu (state 3).
fn pipboy_pose_reached(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    player: u32,
    animation: &mut u32,
) {
    typed_call!(
        crate::interface::FAMILY,
        0x0077_1700,
        crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(3u32))
    );
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_16d0,
        crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(player))
    )
    .into_ret()
    .bool()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        let weapon = if e.vcall(process, 0x148, &args![]).u32() == 0 {
            0
        } else {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            let object = e.vcall(process, 0x148, &args![]).u32();
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object))
        };
        if weapon != 0
            && typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(
                    e,
                    crate::word_as(player),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32()
                != 0
        {
            let first = typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(
                    e,
                    crate::word_as(player),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::scene::FAMILY,
                0x0055_85e0,
                crate::scene::frame::held_at_8(e, crate::word_as(first))
            )
            .into_ret()
            .u32()
                != 0
            {
                let second = typed_call!(
                    crate::game_update::FAMILY,
                    0x0095_0a60,
                    crate::game_update::player_steps::animation(
                        e,
                        crate::word_as(player),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .u32();
                let node = typed_call!(
                    crate::scene::FAMILY,
                    0x0055_85e0,
                    crate::scene::frame::held_at_8(e, crate::word_as(second))
                )
                .into_ret()
                .u32();
                let index = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6390,
                    crate::cell_refs::methods::modelloader_get_current_weapon(
                        e,
                        crate::word_as(weapon)
                    )
                )
                .into_ret()
                .u32();
                let entry = e.mem.u32(WEAPON_TABLE + index * 4);
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_6a80,
                    crate::ai::actor_state::clear_gun_wobble(
                        e,
                        crate::word_as(entry),
                        crate::word_as(node)
                    )
                );
            }
        }
    }
    let sequence = typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(*animation),
            crate::word_as(2u32)
        )
    )
    .addr();
    let end_time = typed_call!(
        crate::sky::FAMILY,
        0x0063_9aa0,
        crate::sky::precipitation::float_at_48(e, crate::word_as(sequence))
    )
    .into_ret()
    .f64();
    let mut time = (-end_time) as f32;
    let sequence = typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(*animation),
            crate::word_as(2u32)
        )
    )
    .addr();
    let global_transform = typed_call!(
        crate::animation::FAMILY,
        0x0048_f7f0,
        crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
    )
    .addr();
    let group_time = typed_call!(
        crate::animation::FAMILY,
        0x005f_3780,
        crate::animation::anim_group::time_at(
            e,
            crate::word_as(global_transform),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .f64();
    time = (group_time + time as f64) as f32;
    typed_call!(
        crate::animation::FAMILY,
        0x0049_1180,
        crate::animation::anim_object::update(
            e,
            crate::word_as(*animation),
            crate::word_as(player),
            crate::word_as(0.0f32),
            crate::word_as(time)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_bca0,
        crate::animation::bs_group::animation_update_bip_only(
            e,
            crate::word_as(*animation),
            crate::word_as(time),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_3bd0,
        crate::animation::queued::update_scene_graph_no_controller(e, crate::word_as(*animation))
    );
    e.set_global(IDLE_MANAGER_BUSY, 1u8);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    if e.vcall(process, 0x4d8, &args![player]).bool() {
        let first = typed_call!(
            crate::game_update::FAMILY,
            0x0095_0a60,
            crate::game_update::player_steps::animation(
                e,
                crate::word_as(player),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0049_6080,
            crate::animation::anim_object::clear_group(
                e,
                crate::word_as(first),
                crate::word_as(0u32),
                crate::word_as(0.0f32)
            )
        );
    } else {
        e.call(LOG_WARNING, &args![MISSING_DYNAMIC_IDLE_MESSAGE]);
    }
    e.set_global(IDLE_MANAGER_BUSY, 0u8);
    run_pipboy_callback(e, this);
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let pipboy = typed_call!(
        crate::interface::FAMILY,
        0x0070_4370,
        crate::interface::interface_ranges::fn_00704370(e, crate::word_as(manager))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x007f_8a80,
        crate::interface::menu_navigation::fopipboymanager_invoke_value(e, crate::word_as(pipboy))
    );
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let pipboy = typed_call!(
        crate::interface::FAMILY,
        0x0070_4370,
        crate::interface::interface_ranges::fn_00704370(e, crate::word_as(manager))
    )
    .into_ret()
    .u32();
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_81d0,
        crate::interface::framed::interface_manager_enter_rendered_menu(
            e,
            crate::word_as(manager),
            crate::word_as(pipboy)
        )
    );
    e.set(this, InterfaceManager::field_4bc, 3);
}

// Typed from 0070f490
/// The word at `this + 0x5c + index * 4`, with `index` 0x14 read as 1 and
/// 0x15 as 4 (the same code as `00491040`, which the linker folded; the
/// pipboy code calls it on an animation object).
pub fn fn_0070f490(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let index = match index {
        0x14 => 1,
        0x15 => 4,
        other => other,
    };
    e.mem.u32(
        this.addr()
            .wrapping_add(0x5c)
            .wrapping_add((index as u32).wrapping_mul(4)),
    )
}

// Typed from 0070f4e0
/// Asks for the pipboy to open: only when the player is idle enough (not
/// in the states `005a03f0(4)`, `0x22c`, not mid-transition, no hot keys
/// wheel up, tile events accepted, the weapon state quiet, ...).
/// `value`, when not zero, is stored in the `0x1771` trait of the root
/// tile; the callback is run at once while the pipboy is open (state 3), or
/// stored for the transition when the pipboy is closed (state 0 becomes 1).
pub fn fn_0070f4e0(e: &mut Engine, this: Ptr<InterfaceManager>, callback: u32, value: u32) {
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if typed_call!(
        crate::game_update::FAMILY,
        0x005a_03f0,
        crate::game_update::readers::controls_disabled(
            e,
            crate::word_as(player),
            crate::word_as(4u32)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if e.vcall(player, 0x22c, &args![0u32]).bool() {
        return;
    }
    let first = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_37e0,
        crate::cell_refs::fields::tesobjectrefr_read_u8_at_64c(e, crate::word_as(player))
    )
    .into_ret()
    .u8();
    let second = typed_call!(
        crate::game_update::FAMILY,
        0x004e_af60,
        crate::game_update::readers::third_person(e, crate::word_as(player))
    )
    .into_ret()
    .u8();
    if first != second {
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_a740,
        crate::ai::process_tasks::playercharacter_address_of_b_ai_controlled_from_pos(
            e,
            crate::word_as(player)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x0057_21e0,
        crate::game_update::readers::temporary_view(e, crate::word_as(player))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let hot_keys = e.global::<u32>(HOT_KEYS_OWNER);
    if hot_keys != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0070_f670,
            crate::dispatch::forward::interfacemanager_forward_to_member(
                e,
                crate::word_as(Ptr::<()>::new(hot_keys))
            )
        )
        .into_ret()
        .u32()
            != 0
    {
        return;
    }
    if !typed_call!(
        crate::interface::FAMILY,
        0x0071_6910,
        crate::interface::control::interface_manager_tile_is_accepting_events(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if e.vcall(player, 0x230, &args![]).bool() {
        return;
    }
    if typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, WEAPON_STATE_OBJECT)
    ) != 0
    {
        return;
    }
    if e.global::<u8>(PLAYER_BUSY_FLAG) != 0 {
        return;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x008d_1cf0, crate::ai::run_008d1b30::value(e); words WEAPON_STATE_OBJECT)).f64()
        != 0.0
    {
        return;
    }
    let owner = e.global::<u32>(FLAGS_OWNER_8804);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_1450,
        crate::interface::faders::opaque(e, crate::word_as(owner), crate::word_as(1u32))
    ) {
        return;
    }
    if value != 0 {
        let root = e.get(this, InterfaceManager::pMenusRoot);
        tile_set_int(e, root, 0x1771, value);
    }
    let mode_word = e.get(this, InterfaceManager::field_4bc);
    if mode_word == 3 && callback != 0 {
        e.call(callback, &args![]);
    } else if mode_word == 0 {
        e.set(this, InterfaceManager::field_4bc, 1);
        e.set(this, InterfaceManager::field_4c0, callback);
    }
}

// Typed from 0070f6e0
/// `InterfaceManager::DoGamepadEvent` (Xbox PDB): handles one gamepad event
/// (`event` 0 reads the top one with `GetTopGamepadButton`). The menus are
/// offered the event from the topmost down (`DoGamepad`); a direction event
/// (1 to 4) moves the focus to the nearest tile that reacts to it; other
/// buttons click the tile bound to them; with no menu the console's pick
/// list steps.
pub fn interface_manager_do_gamepad_event(e: &mut Engine, this: Ptr<InterfaceManager>, event: i32) {
    let mut event = event;
    let mut released = false;
    let root = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
    )
    .addr();
    let mut tail = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, root + 4));
    // Every visible root child gets `DoGamepad(menu, -1, 0.0)` first, from
    // the last child to the first; the first that takes it ends the event.
    while tail != 0 {
        // The frame of `0070f6e0` (0x84 bytes): the tail element at `EBP-0x50` (+0x34).
        let child = e.with_stack(0x84, |e, frame| {
            let slot = Ptr::<()>::new(frame.addr() + 0x34);
            e.mem.set_u32(slot.addr(), tail);
            let root = typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6150,
                crate::cell_refs::records::get_tes_world_space_p_music_type(
                    e,
                    crate::word_as(this)
                )
            )
            .addr();
            let element = typed_call!(
                crate::magic::FAMILY,
                0x0068_3520,
                crate::magic::methods::bstempeffectdebris_get_step(
                    e,
                    crate::word_as(root + 4),
                    crate::word_as(slot)
                )
            )
            .into_ret()
            .u32();
            tail = e.mem.u32(slot.addr());
            e.mem.u32(element)
        });
        let menu = if child != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(child))
            )
            .addr()
        } else {
            0
        };
        if menu != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_40a0,
                crate::dispatch::tile_graph::is_visible(e, crate::word_as(child))
            )
            .into_ret()
            .bool()
        {
            let taken = typed_call!(
                crate::interface::FAMILY,
                0x0071_7f80,
                crate::interface::interface_manager_p2::interface_manager_do_gamepad(
                    e,
                    crate::word_as(this),
                    crate::word_as(menu),
                    crate::word_as(-1i32),
                    crate::word_as(0.0f32)
                )
            )
            .into_ret()
            .bool();
            if taken {
                return;
            }
        }
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
        && e.get(this, InterfaceManager::bShowMouse) == 0
    {
        let mut flag_a = 0u8;
        let mut flag_b = 0u8;
        let over = typed_call!(
            crate::ai::FAMILY,
            0x0097_ae90,
            crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if over != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(over))
            )
            .addr()
                != 0
        {
            let menu = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(over))
            )
            .addr();
            if !menu_is_active(e, menu) {
                return;
            }
        }
        if over != 0 {
            flag_a = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(over), crate::word_as(0xfcfu32))
            )
            .into_ret()
            .u8();
            flag_b = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(over), crate::word_as(0xfd0u32))
            )
            .into_ret()
            .u8();
        }
        if event == 0 {
            // The exe's frame of `0070f6e0` (`SUB ESP,0x74` under the exception record, then the
            // record link): the released byte at `EBP-0xd` (+0x77).
            event = e.with_stack(0x84, |e, frame| {
                let out = Ptr::<()>::new(frame.addr() + 0x77);
                let result = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_0060,
                    crate::interface::interface_manager::interface_manager_get_top_gamepad_button(
                        e,
                        crate::word_as(this),
                        crate::word_as(flag_a),
                        crate::word_as(flag_b),
                        crate::word_as(out)
                    )
                )
                .into_ret()
                .i32();
                released = e.mem.u8(out.addr()) != 0;
                result
            });
        }
        if event != 0 && event != 4 && event != 3 && event != 1 && event != 2 {
            e.call(KEY_REPEAT_00705B10, &args![this, 0u32]);
        }
    }
    let menu_manager = typed_call!(
        crate::interface::FAMILY,
        0x0071_e290,
        crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    let frontmost = typed_call!(
        crate::interface::FAMILY,
        0x0072_0e60,
        crate::interface::menu_manager::menu_manager_get_frontmost_menu(
            e,
            crate::word_as(menu_manager)
        )
    )
    .into_ret()
    .u32();
    let frontmost_tile = if frontmost != 0 {
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, frontmost))
    } else {
        0
    };
    if frontmost != 0 && !released && {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_7f80,
            crate::interface::interface_manager_p2::interface_manager_do_gamepad(
                e,
                crate::word_as(this),
                crate::word_as(frontmost),
                crate::word_as(event),
                crate::word_as(1.0f32)
            )
        )
        .into_ret()
        .bool()
    } {
        return;
    }
    if released {
        if frontmost != 0 {
            e.vcall(frontmost, 0x3c, &args![event, 1.0f32]);
        }
        return;
    }
    if frontmost != 0 && frontmost_tile != 0 && event != 0 {
        if matches!(event, 1..=4) {
            gamepad_direction_event(e, this, frontmost, frontmost_tile, event);
        } else {
            gamepad_button_event(e, this, frontmost, frontmost_tile, event);
        }
    } else {
        let console = typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
        )
        .addr();
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4020,
            crate::cell_refs::methods::get_offset(e, crate::word_as(console))
        )
        .into_ret()
        .bool()
            && (event == 1 || event == 2)
        {
            let step = if event != 2 { 1 } else { -1 };
            let index = e.get(this, InterfaceManager::iCurrentPickIndex) + step;
            e.set(this, InterfaceManager::iCurrentPickIndex, index);
            let count = typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(this.addr() + 0x70))
            )
            .into_ret()
            .u32();
            if index < -1 {
                e.set(
                    this,
                    InterfaceManager::iCurrentPickIndex,
                    count.wrapping_sub(1) as i32,
                );
            } else if count.wrapping_sub(1) < index as u32 {
                e.set(this, InterfaceManager::iCurrentPickIndex, -1);
            }
            typed_call!(
                crate::interface::FAMILY,
                0x0071_0ad0,
                crate::interface::interface_manager::interface_manager_display_current_pick_ref(
                    e,
                    crate::word_as(this)
                )
            );
        }
    }
}

/// The trait that names the tile reacting to each direction event.
fn direction_trait(event: i32) -> u32 {
    match event {
        1 => 0xfd7,
        2 => 0xfd8,
        4 => 0xfd9,
        3 => 0xfda,
        _ => 0,
    }
}

/// Part of `DoGamepadEvent`, for a direction event (1 to 4) and a frontmost
/// menu with a root tile: moves the focus.
fn gamepad_direction_event(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    frontmost: u32,
    root_tile: u32,
    event: i32,
) {
    e.set(this, InterfaceManager::bMouseInMotion, 0);
    let trait_id = direction_trait(event);
    // The trait id the reacting tile was found under (out parameter). The frame is that of
    // `0070f6e0` (0x84 bytes): the trait at `EBP-0x30` (+0x54), the focus seed at `EBP-0x40`
    // (+0x44), the visited list at `EBP-0x48` (+0x3c), the current tile at `EBP-0x34` (+0x50)
    // and the candidate at `EBP-0x4c` (+0x38).
    e.with_stack(0x84, |e, frame| {
        let found_trait = Ptr::<()>::new(frame.addr() + 0x54);
        e.mem.set_u32(found_trait.addr(), 0xfc3);
        let current = typed_call!(
            crate::ai::FAMILY,
            0x0097_ae90,
            crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if current == 0 {
            // No tile has the focus: take the one with the largest focus
            // value, or the first reacting tile of the menu.
            let seed = frame.addr() + 0x44;
            e.mem.set_u32(seed, 0x8000_0000);
            let mut best = typed_call!(
                crate::interface::FAMILY,
                0x0071_60f0,
                crate::interface::interface_manager::interface_manager_scan_for_max_focus(
                    e,
                    crate::word_as(this),
                    crate::word_as(seed),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x0071_5860,
                crate::interface::interface_manager::interface_manager_set_current_focus_target(
                    e,
                    crate::word_as(this),
                    crate::word_as(best),
                    crate::word_as(0xfc3u32),
                    crate::word_as(1u32)
                )
            );
            if best == 0 {
                best = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3f70,
                    crate::dispatch::tile_graph::get_first_ref_copy(
                        e,
                        crate::word_as(root_tile),
                        crate::word_as(trait_id),
                        crate::word_as(found_trait)
                    )
                )
                .into_ret()
                .u32();
                if best != 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_b110,
                        crate::dispatch::tile_graph::play_tile_sound(
                            e,
                            crate::word_as(best),
                            crate::word_as(0xfcbu32)
                        )
                    );
                    tile_set_int(e, best, 0xfc7, 1);
                    tile_set_int(e, best, 0xfc7, 0);
                    let id = tile_menu_id(e, best);
                    e.vcall(frontmost, 0xc, &args![id, best]);
                } else if typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_71d0,
                    crate::game_update::readers::platform_swap(e)
                )
                .into_ret()
                .bool()
                    || e.get(this, InterfaceManager::bShowMouse) == 0
                {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0071_7f80,
                        crate::interface::interface_manager_p2::interface_manager_do_gamepad(
                            e,
                            crate::word_as(this),
                            crate::word_as(frontmost),
                            crate::word_as(event),
                            crate::word_as(trait_id as i32 as f32)
                        )
                    );
                }
            }
            return;
        }
        // The tiles already tried are kept in a `BSSimpleList` (`0096a2d0`,
        // add `005ae3d0`, contains `005f65d0`, clear `00470470`, destroy
        // `0046ffb0`); the add and contains functions take the address of
        // the variable that holds the tile.
        let visited = Ptr::<()>::new(frame.addr() + 0x3c);
        let current_cell = Ptr::<()>::new(frame.addr() + 0x50);
        let candidate_cell = Ptr::<()>::new(frame.addr() + 0x38);
        let mut candidate = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3f70,
            crate::dispatch::tile_graph::get_first_ref_copy(
                e,
                crate::word_as(current),
                crate::word_as(trait_id),
                crate::word_as(found_trait)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(visited))
        );
        e.mem.set_u32(current_cell.addr(), current);
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(visited),
                crate::word_as(current_cell)
            )
        );
        loop {
            e.mem.set_u32(candidate_cell.addr(), candidate);
            if candidate == 0
                || typed_call!(
                    crate::forms::FAMILY,
                    0x005f_65d0,
                    crate::forms::record_values::get_offset(
                        e,
                        crate::word_as(visited),
                        crate::word_as(candidate_cell)
                    )
                )
                .into_ret()
                .bool()
                || (typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(candidate),
                        crate::word_as(0xfa3u32)
                    )
                )
                .into_ret()
                .bool()
                    && typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1230,
                        crate::dispatch::tile::is_true(
                            e,
                            crate::word_as(candidate),
                            crate::word_as(0xfafu32)
                        )
                    )
                    .into_ret()
                    .bool())
            {
                break;
            }
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(visited),
                    crate::word_as(candidate_cell)
                )
            );
            candidate = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3f70,
                crate::dispatch::tile_graph::get_first_ref_copy(
                    e,
                    crate::word_as(candidate),
                    crate::word_as(trait_id),
                    crate::word_as(found_trait)
                )
            )
            .into_ret()
            .u32();
        }
        if candidate != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x005f_65d0,
                crate::forms::record_values::get_offset(
                    e,
                    crate::word_as(visited),
                    crate::word_as(candidate_cell)
                )
            )
            .into_ret()
            .bool()
            && (!typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(
                    e,
                    crate::word_as(candidate),
                    crate::word_as(0xfa3u32)
                )
            )
            .into_ret()
            .bool()
                || !typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(candidate),
                        crate::word_as(0xfafu32)
                    )
                )
                .into_ret()
                .bool())
        {
            candidate = 0;
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(visited))
        );
        let found = e.mem.u32(found_trait.addr());
        if candidate != 0 {
            if candidate != current && found == 0xfc3 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_b110,
                    crate::dispatch::tile_graph::play_tile_sound(
                        e,
                        crate::word_as(candidate),
                        crate::word_as(0xfe8u32)
                    )
                );
            }
            if candidate != current && found == 0xfc7 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_b110,
                    crate::dispatch::tile_graph::play_tile_sound(
                        e,
                        crate::word_as(candidate),
                        crate::word_as(0xfcbu32)
                    )
                );
            }
            typed_call!(
                crate::interface::FAMILY,
                0x0071_5860,
                crate::interface::interface_manager::interface_manager_set_current_focus_target(
                    e,
                    crate::word_as(this),
                    crate::word_as(candidate),
                    crate::word_as(found),
                    crate::word_as(1u32)
                )
            );
        } else {
            let taken = typed_call!(
                crate::interface::FAMILY,
                0x0071_7f80,
                crate::interface::interface_manager_p2::interface_manager_do_gamepad(
                    e,
                    crate::word_as(this),
                    crate::word_as(frontmost),
                    crate::word_as(event),
                    crate::word_as(1.0f32)
                )
            )
            .into_ret()
            .bool();
            let over = e.get(this, InterfaceManager::pMouseOverTarget);
            if !taken && current != over {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_5860,
                    crate::interface::interface_manager::interface_manager_set_current_focus_target(
                        e,
                        crate::word_as(this),
                        crate::word_as(current),
                        crate::word_as(found),
                        crate::word_as(1u32)
                    )
                );
                if current != 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_b110,
                        crate::dispatch::tile_graph::play_tile_sound(
                            e,
                            crate::word_as(current),
                            crate::word_as(0xfe8u32)
                        )
                    );
                }
            } else if current != 0 && found == 0xfc7 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_b110,
                    crate::dispatch::tile_graph::play_tile_sound(
                        e,
                        crate::word_as(current),
                        crate::word_as(0xfcbu32)
                    )
                );
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(visited))
        );
    });
}

/// Part of `DoGamepadEvent`, for a button event (not a direction): offers
/// it to every visible root menu with its button state, then clicks the tile
/// bound to the button (a trait per button) in the focused tile's menu.
fn gamepad_button_event(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    frontmost: u32,
    root_tile: u32,
    event: i32,
) {
    let mut event = event;
    let root = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
    )
    .addr();
    let mut tail = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, root + 4));
    while tail != 0 {
        let child = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), tail);
            let root = typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6150,
                crate::cell_refs::records::get_tes_world_space_p_music_type(
                    e,
                    crate::word_as(this)
                )
            )
            .addr();
            let element = typed_call!(
                crate::magic::FAMILY,
                0x0068_3520,
                crate::magic::methods::bstempeffectdebris_get_step(
                    e,
                    crate::word_as(root + 4),
                    crate::word_as(slot)
                )
            )
            .into_ret()
            .u32();
            tail = e.mem.u32(slot.addr());
            e.mem.u32(element)
        });
        let menu = if child != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(child))
            )
            .addr()
        } else {
            0
        };
        if menu != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_40a0,
                crate::dispatch::tile_graph::is_visible(e, crate::word_as(child))
            )
            .into_ret()
            .bool()
        {
            let state = typed_call!(
                crate::interface::FAMILY,
                0x0071_7a40,
                crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                    e,
                    crate::word_as(event),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .i32();
            if typed_call!(
                crate::interface::FAMILY,
                0x0071_7f80,
                crate::interface::interface_manager_p2::interface_manager_do_gamepad(
                    e,
                    crate::word_as(this),
                    crate::word_as(menu),
                    crate::word_as(event),
                    crate::word_as(state as f32)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_7de0,
                    crate::interface::operations::interface_manager_clear_menu_button(
                        e,
                        crate::word_as(event)
                    )
                );
                return;
            }
        }
    }
    let mut trait_id = match event {
        9 => 0xfdd,
        10 => 0xfde,
        0xb => 0xfdf,
        0xc => 0xfe0,
        0xe => 0xfe2,
        0xd => 0xfe1,
        0x10 => 0xfe4,
        0xf => 0xfe3,
        5 => 0xfe7,
        _ => 0,
    };
    let mut focus = typed_call!(
        crate::ai::FAMILY,
        0x0097_ae90,
        crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if focus == 0 {
        focus = e.get(this, InterfaceManager::pOverTileTarget);
    }
    if focus == 0 {
        focus = root_tile;
    }
    while focus != 0
        && !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_40a0,
            crate::dispatch::tile_graph::is_visible(e, crate::word_as(focus))
        )
        .into_ret()
        .bool()
    {
        focus = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, focus));
    }
    if focus == 0 {
        return;
    }
    // The frame of `0070f6e0` (0x84 bytes): the trait at `EBP-0x68` (+0x1c).
    let (mut candidate, found) = e.with_stack(0x84, |e, frame| {
        let found_trait = Ptr::<()>::new(frame.addr() + 0x1c);
        let mut candidate = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3f70,
            crate::dispatch::tile_graph::get_first_ref_copy(
                e,
                crate::word_as(focus),
                crate::word_as(trait_id),
                crate::word_as(found_trait)
            )
        )
        .into_ret()
        .u32();
        let mut walker = focus;
        while candidate == 0 && walker != 0 {
            walker = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, walker));
            if walker != 0 {
                candidate = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3f70,
                    crate::dispatch::tile_graph::get_first_ref_copy(
                        e,
                        crate::word_as(walker),
                        crate::word_as(trait_id),
                        crate::word_as(found_trait)
                    )
                )
                .into_ret()
                .u32();
            }
        }
        (candidate, e.mem.u32(found_trait.addr()))
    });
    if event == -2 {
        candidate = focus;
        event = 9;
        trait_id = 0xfdd;
    }
    let _ = trait_id;
    if candidate != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_40a0,
            crate::dispatch::tile_graph::is_visible(e, crate::word_as(candidate))
        )
        .into_ret()
        .bool()
        && (found == 0xfc7 || found == 0xfc5)
    {
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(candidate), crate::word_as(0xfafu32))
        )
        .into_ret()
        .bool()
        {
            if found == 0xfc5 {
                let keys = e.get(this, InterfaceManager::iModifierKeys);
                e.set(this, InterfaceManager::iModifierKeys, keys | 4);
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_b110,
                crate::dispatch::tile_graph::play_tile_sound(
                    e,
                    crate::word_as(candidate),
                    crate::word_as(0xfcbu32)
                )
            );
            tile_set_int(e, candidate, 0xfc7, 1);
            tile_set_int(e, candidate, 0xfc7, 0);
            let menu = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(candidate))
            )
            .addr();
            let id = tile_menu_id(e, candidate);
            e.vcall(menu, 0xc, &args![id, candidate]);
            if found == 0xfc5 {
                let keys = e.get(this, InterfaceManager::iModifierKeys);
                e.set(this, InterfaceManager::iModifierKeys, keys & 0xfffb);
            }
            typed_call!(
                crate::interface::FAMILY,
                0x0071_7de0,
                crate::interface::operations::interface_manager_clear_menu_button(
                    e,
                    crate::word_as(event)
                )
            );
            event = 0xa;
            if event != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_7de0,
                    crate::interface::operations::interface_manager_clear_menu_button(
                        e,
                        crate::word_as(6u32)
                    )
                );
            }
        } else {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(2u32)
                )
            );
        }
    } else if event == 9
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(focus), crate::word_as(0xfafu32))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b110,
            crate::dispatch::tile_graph::play_tile_sound(
                e,
                crate::word_as(focus),
                crate::word_as(0xfcbu32)
            )
        );
        tile_set_int(e, focus, 0xfc7, 1);
        tile_set_int(e, focus, 0xfc7, 0);
        let menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(focus))
        )
        .addr();
        let id = tile_menu_id(e, focus);
        e.vcall(menu, 0xc, &args![id, focus]);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_7de0,
            crate::interface::operations::interface_manager_clear_menu_button(
                e,
                crate::word_as(event)
            )
        );
    }
    let _ = frontmost;
}

// Typed from 00710060
/// `InterfaceManager::GetTopGamepadButton` (Xbox PDB): the gamepad button
/// that should act now, with key-repeat handling. Needs a controller and no
/// mouse. The buttons 9, 10, 0xb, 0xc, 0x10, 6 and 0xe act on their press
/// (`CheckMenuButton` 2) or hold (1) and `*released` is set when the button
/// is not held (state 1 is the held state). The four directions 1 to 4
/// repeat: the first press sets `iLastGamepadEvent` and the repeat time
/// (`+0x160`, from the tick count and the delay setting at `011d8b38`, or
/// `011d8aa4` for the repeats); the shoulder buttons 0xf, 0x10, 0xd, 0xe and
/// the button 5 act on their press. `flag_a` and `flag_b` say whether the
/// tile under the pointer wants the repeat for the left/right (1, 2) or
/// up/down (3, 4) pairs. Returns 0 when no button acts.
pub fn interface_manager_get_top_gamepad_button(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    flag_a: u8,
    flag_b: u8,
    released: Ptr,
) -> i32 {
    let mut result = 0i32;
    if !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
        || e.get(this, InterfaceManager::bShowMouse) != 0
    {
        return 0;
    }
    let owner = e.global::<u32>(CONTROLS_OWNER);
    typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(owner))
    );
    let mut reset_repeat = true;
    for button in [9i32, 10, 0xb, 0xc, 0x10, 6, 0xe] {
        let state = typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(button),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .i32();
        if state == 2
            || typed_call!(
                crate::interface::FAMILY,
                0x0071_7a40,
                crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                    e,
                    crate::word_as(button),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .i32()
                == 1
        {
            result = button;
            e.set(this, InterfaceManager::iLastGamepadEvent, 0);
            reset_repeat = false;
            let held = typed_call!(
                crate::interface::FAMILY,
                0x0071_7a40,
                crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                    e,
                    crate::word_as(button),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .i32();
            e.mem.set_u8(released.addr(), (held == 1) as u8);
            return finish_top_gamepad_button(e, this, result, reset_repeat);
        }
    }
    // The four directions: pressed (state 2) and idle (state 0) flags.
    let pressed_right = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(4u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 2;
    let pressed_left = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(3u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 2;
    let pressed_up = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 2;
    let pressed_down = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(2u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 2;
    let idle_right = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(4u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 0;
    let idle_left = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(3u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 0;
    let idle_up = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 0;
    let idle_down = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(2u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 0;
    let pressed_11 = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(0x11u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 2;
    let pressed_12 = typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(0x12u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        == 2;
    // Which single direction is pressed alone (and no other is pressed or
    // idle... the other three are neither pressed nor idle-released).
    if pressed_up && !pressed_right && !pressed_left && !idle_right && !idle_left {
        result = 1;
    } else if pressed_down && !pressed_right && !pressed_left && !idle_right && !idle_left {
        result = 2;
    } else if pressed_right && !pressed_up && !pressed_down && !idle_up && !idle_down {
        result = 4;
    } else if pressed_left && !pressed_up && !pressed_down && !idle_up && !idle_down {
        result = 3;
    } else if pressed_11 {
        result = 0x11;
    } else if pressed_12 {
        result = 0x12;
    }
    let last = e.get(this, InterfaceManager::iLastGamepadEvent);
    let mut held_direction = 0;
    if idle_up && last == 1 {
        held_direction = 1;
    } else if idle_down && last == 2 {
        held_direction = 2;
    } else if idle_right && last == 4 {
        held_direction = 4;
    } else if idle_left && last == 3 {
        held_direction = 3;
    }
    if result == 0
        && held_direction == 0
        && (idle_right as u32 + idle_left as u32 + idle_up as u32 + idle_down as u32) != 0
    {
        if idle_up {
            result = 1;
        } else if idle_down {
            result = 2;
        } else if idle_right {
            result = 4;
        } else if idle_left {
            result = 3;
        }
    }
    let wants_repeat = (flag_a != 0
        && (pressed_up as u32 + pressed_down as u32 + idle_up as u32 + idle_down as u32) != 0)
        || (flag_b != 0
            && (pressed_right as u32 + pressed_left as u32 + idle_right as u32 + idle_left as u32)
                != 0);
    let last = e.get(this, InterfaceManager::iLastGamepadEvent);
    if result == 0 || last == result {
        let last = e.get(this, InterfaceManager::iLastGamepadEvent);
        let tick = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(FADE_CLOCK))
        )
        .into_ret()
        .u32();
        if last == held_direction && e.get(this, InterfaceManager::uGamepadRepeatStartTime) <= tick
        {
            result = last;
            if wants_repeat {
                set_repeat_time(e, this, REPEAT_DELAY_HOLDER_FAST);
            }
        } else if last == held_direction {
            result = 0;
        } else {
            result = 0;
            e.set(this, InterfaceManager::iLastGamepadEvent, 0);
        }
    } else {
        e.set(this, InterfaceManager::iLastGamepadEvent, result);
        if wants_repeat {
            set_repeat_time(e, this, REPEAT_DELAY_HOLDER_FIRST);
        } else {
            cleared_repeat_time(e, this);
        }
    }
    let any_direction = pressed_right
        || pressed_left
        || pressed_up
        || pressed_down
        || idle_right
        || idle_left
        || idle_up
        || idle_down;
    if any_direction {
        reset_repeat = false;
    }
    if result == 0 {
        let button_f = typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(0xfu32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .i32()
            == 2;
        let button_10 = typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(0x10u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .i32()
            == 2;
        let button_d = typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(0xdu32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .i32()
            == 2;
        let button_e = typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(0xeu32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .i32()
            == 2;
        if button_f || button_10 || button_d || button_e {
            e.set(this, InterfaceManager::iLastGamepadEvent, 0);
            reset_repeat = false;
        }
        if button_f && !button_10 {
            result = 0xf;
        } else if button_10 && !button_f {
            result = 0x10;
        } else if button_d && !button_e {
            result = 0xd;
        } else if button_e && !button_d {
            result = 0xe;
        }
    }
    if result == 0
        && typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(5u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .i32()
            == 2
    {
        result = 5;
        e.set(this, InterfaceManager::iLastGamepadEvent, 0);
        reset_repeat = false;
    }
    finish_top_gamepad_button(e, this, result, reset_repeat)
}

/// `uGamepadRepeatStartTime = trunc(float at holder + tick count)`.
fn set_repeat_time(e: &mut Engine, this: Ptr<InterfaceManager>, holder: u32) {
    let tick = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(FADE_CLOCK))
    )
    .into_ret()
    .u32();
    let delay_ptr = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    let delay = e.mem.f32(delay_ptr) as f64;
    let time = (delay + tick as f64) as i64 as u32;
    e.set(this, InterfaceManager::uGamepadRepeatStartTime, time);
}

/// The end of `GetTopGamepadButton`: with nothing acting, the repeat state
/// is reset (no last event, repeat time twice the tick count).
fn finish_top_gamepad_button(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    result: i32,
    reset_repeat: bool,
) -> i32 {
    if reset_repeat {
        e.set(this, InterfaceManager::iLastGamepadEvent, 0);
        cleared_repeat_time(e, this);
    }
    result
}

/// One stick axis of the cursor (`OSInputGlobals::GetControllerValue` `00a23390` with 0 and
/// `axis`).
fn stick_axis(e: &mut Engine, controls: u32, axis: u32) -> i32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x00a2_3390,
        crate::game_update::controls::axis_value(
            e,
            crate::word_as(controls),
            crate::word_as(0u32),
            crate::word_as(axis)
        )
    )
    .into_ret()
    .i32()
}

/// `uGamepadRepeatStartTime` = twice the tick count (`0x710624`, `0x71085F`).
fn cleared_repeat_time(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let time = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(FADE_CLOCK))
    )
    .into_ret()
    .u32()
        << 1;
    e.set(this, InterfaceManager::uGamepadRepeatStartTime, time);
}

// Typed from 00710880
/// Rebuilds the console's pick list (`+0x70`) by casting a ray through the
/// pointer position (`NiPick`) and collecting the references hit; the pick
/// index returns to 0. The list is only replaced when the references differ
/// from the ones already listed.
pub fn fn_00710880(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let base = this.addr();
    // Locals: origin and direction (12 bytes each), the `NiPick` (0x34) and
    // the new list (8).
    e.with_stack(0x34, |e, pick| {
        e.with_stack(0xc, |e, origin| {
            e.with_stack(0xc, |e, direction| {
                e.with_stack(8, |e, list| {
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
                    typed_call!(
                        crate::collision::FAMILY,
                        0x00e9_8f20,
                        crate::collision::pick_results::pick_construct(
                            e,
                            crate::word_as(pick),
                            crate::word_as(0u32),
                            crate::word_as(8u32)
                        )
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0096_a2d0,
                        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
                    );
                    let mut same_as_before = true;
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8b30,
                        crate::cell_refs::tes_p2::fn_00458b30(
                            e,
                            crate::word_as(pick),
                            crate::word_as(1u32)
                        )
                    );
                    let root = typed_call!(
                        leaf::FAMILY,
                        0x0084_e3a0,
                        leaf::word_at_c(e, e.global::<u32>(PICK_ROOT_OWNER))
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0070_5fc0,
                        crate::interface::interface_ranges::fn_00705fc0(
                            e,
                            crate::word_as(pick),
                            crate::word_as(root)
                        )
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x006e_cd40,
                        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(pick),
                            crate::word_as(0u32)
                        )
                    );
                    let player = e.global::<u32>(PLAYER_SINGLETON);
                    let fov = typed_call!(
                        crate::scene::FAMILY,
                        0x0071_0ab0,
                        crate::scene::frame::float_at_670(e, crate::word_as(player))
                    )
                    .into_ret()
                    .f32();
                    let scene = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_c670,
                        crate::game_update::readers::world_root(e)
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::culling::FAMILY,
                        0x00c5_2020,
                        crate::culling::scene_graph::set_camera_fov(
                            e,
                            crate::word_as(scene),
                            crate::word_as(fov),
                            crate::word_as(0u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                    let y = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_62c0,
                        crate::crt::math::ftol2_sse(e, e.mem.f32(base + 0x40) as f64)
                    )
                    .into_ret()
                    .i32();
                    let x = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_62c0,
                        crate::crt::math::ftol2_sse(e, e.mem.f32(base + 0x38) as f64)
                    )
                    .into_ret()
                    .i32();
                    let scene = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_c670,
                        crate::game_update::readers::world_root(e)
                    )
                    .into_ret()
                    .u32();
                    let camera = typed_call!(
                        crate::multibound::FAMILY,
                        0x0066_29f0,
                        crate::multibound::getters::multibound_of(e, crate::word_as(scene))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a7_1080,
                        crate::nimain::camera::window_point_to_ray(
                            e,
                            crate::word_as(camera),
                            crate::word_as(x),
                            crate::word_as(y),
                            crate::word_as(origin),
                            crate::word_as(direction),
                            crate::word_as(0u32)
                        )
                    );
                    if typed_call!(
                        crate::collision::FAMILY,
                        0x00e9_8e20,
                        crate::collision::pick_results::pick_objects(
                            e,
                            crate::word_as(pick),
                            crate::word_as(origin),
                            crate::word_as(direction),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let mut node = base + 0x70;
                        let mut index = 0u32;
                        loop {
                            let results = typed_call!(
                                crate::scripts::FAMILY,
                                0x0050_0940,
                                crate::scripts::run::plus_18(e, crate::word_as(pick))
                            )
                            .into_ret()
                            .u32();
                            let count = typed_call!(
                                crate::facegen::FAMILY,
                                0x0044_edb0,
                                crate::facegen::keyframe::word_at_10(e, crate::word_as(results))
                            )
                            .into_ret()
                            .u32();
                            if index >= count {
                                break;
                            }
                            let results = typed_call!(
                                crate::scripts::FAMILY,
                                0x0050_0940,
                                crate::scripts::run::plus_18(e, crate::word_as(pick))
                            )
                            .into_ret()
                            .u32();
                            let entry = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0096_8670,
                                crate::dispatch::refs::array_item(
                                    e,
                                    crate::word_as(results),
                                    crate::word_as(index)
                                )
                            )
                            .into_ret()
                            .u32();
                            let object = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0045_8b50,
                                crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(entry))
                            )
                            .into_ret()
                            .u32();
                            let reference = typed_call!(
                                crate::scene::FAMILY,
                                0x0056_f930,
                                crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
                            )
                            .into_ret()
                            .u32();
                            let seen = e.with_stack(4, |e, slot| {
                                e.mem.set_u32(slot.addr(), reference);
                                let seen = typed_call!(
                                    crate::forms::FAMILY,
                                    0x005f_65d0,
                                    crate::forms::record_values::get_offset(
                                        e,
                                        crate::word_as(list),
                                        crate::word_as(slot)
                                    )
                                )
                                .into_ret()
                                .bool();
                                if !seen {
                                    typed_call!(
                                        crate::ai::FAMILY,
                                        0x0090_5820,
                                        crate::ai::actor_state::highprocess_update_operator_new(
                                            e,
                                            crate::word_as(list),
                                            crate::word_as(slot)
                                        )
                                    );
                                }
                                seen
                            });
                            if !seen {
                                let same_item = node == 0 || {
                                    let item = typed_call!(
                                        leaf::FAMILY,
                                        0x0068_15c0,
                                        leaf::same_word(e, node)
                                    );
                                    e.mem.u32(item) == reference
                                };
                                if !same_item {
                                    same_as_before = false;
                                } else if same_as_before && node != 0 {
                                    node = typed_call!(
                                        leaf::FAMILY,
                                        0x0072_6070,
                                        leaf::word_at_4(e, node)
                                    );
                                }
                            }
                            index += 1;
                        }
                    }
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0047_0470,
                        crate::scene::containers::list_clear(e, crate::word_as(base + 0x70))
                    );
                    e.set(this, InterfaceManager::iCurrentPickIndex, 0);
                    if !same_as_before {
                        let mut node = list.addr();
                        while node != 0 {
                            let item =
                                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                            if e.mem.u32(item) == 0 {
                                break;
                            }
                            let item =
                                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                            typed_call!(
                                crate::ai::FAMILY,
                                0x0090_5820,
                                crate::ai::actor_state::highprocess_update_operator_new(
                                    e,
                                    crate::word_as(base + 0x70),
                                    crate::word_as(item)
                                )
                            );
                            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                        }
                    }
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0047_0470,
                        crate::scene::containers::list_clear(e, crate::word_as(list))
                    );
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0046_ffb0,
                        crate::scene::containers::list_destruct(e, crate::word_as(list))
                    );
                    typed_call!(
                        crate::collision::FAMILY,
                        0x00e9_8fa0,
                        crate::collision::pick_results::pick_destruct(e, crate::word_as(pick))
                    );
                });
            });
        });
    });
}

// Typed from 00710ad0
/// `InterfaceManager::DisplayCurrentPickRef` (Xbox PDB): the debug text
/// for the reference the console is looking at. Walks the pick list (`+0x70`)
/// to entry `iCurrentPickIndex`; with no entry clears `pPickRef` and prints
/// an empty line, otherwise sets `pPickRef` and prints its name and form id,
/// then (with `bFullHelp`) its script, current furniture, owner, count, the
/// furniture markers, lock, teleport door and flags. Lines the previous call
/// printed below the new last line are blanked.
pub fn interface_manager_display_current_pick_ref(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let base = this.addr();
    let mut pick = 0u32;
    let line_height = debug_text_line_height(e);
    let start_y = setting_value(e, DEBUG_TEXT_TOP_SETTING);
    let mut y = start_y + 0x1e;
    let mut index = 0i32;
    let mut node = base + 0x70;
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 || e.get(this, InterfaceManager::iCurrentPickIndex) < index {
            break;
        }
        pick = e.mem.u32(item);
        index += 1;
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if pick == 0 {
        e.set(this, InterfaceManager::pPickRef, 0);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_4d70,
            crate::interface::records::set_interface_manager_p_pick_ref(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        // The code works the line height out again here and does not use it.
        debug_text_line_height(e);
        let top = setting_value(e, DEBUG_TEXT_TOP_SETTING);
        debug_text_print_literal(e, EMPTY_TEXT, top);
    } else {
        with_string(e, |e, text| {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_4d70,
                crate::interface::records::set_interface_manager_p_pick_ref(
                    e,
                    crate::word_as(this),
                    crate::word_as(pick)
                )
            );
            e.set(this, InterfaceManager::pPickRef, pick);
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, pick));
            // JohnnyGuitar NVSE's seam at the call `0x710BFC` (the editor id for a reference with
            // no name, while its row is on).
            let name = match e.site(0x0071_0bfc, &[pick]) {
                Some(name) => name,
                None => typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(pick))
                )
                .into_ret()
                .u32(),
            };
            e.call(
                FORMAT_INTO_STRING,
                &args![text, FORMAT_NAME_AND_ID, name, form_id],
            );
            debug_text_print(e, text, start_y);
            if e.get(this, InterfaceManager::bFullHelp) != 0 {
                pick_ref_full_help(e, this, text, pick, &mut y, line_height);
            }
        });
    }
    let last = y;
    let bottom = e.global::<i32>(DEBUG_TEXT_BOTTOM);
    while y < bottom {
        debug_text_print_literal(e, EMPTY_TEXT, y);
        y += line_height;
    }
    e.set_global(DEBUG_TEXT_BOTTOM, last);
}

/// The word a setting holder keeps (`0043d4d0` returns a pointer to it).
fn setting_value(e: &mut Engine, holder: u32) -> i32 {
    let at = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    e.mem.u32(at) as i32
}

/// Line height of the debug text: the height of the font the setting
/// `011f33c8` minus one selects, plus 3.
fn debug_text_line_height(e: &mut Engine) -> i32 {
    let level = setting_value(e, FONT_LEVEL_SETTING);
    let fonts = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5b0,
        crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
    )
    .into_ret()
    .u32();
    let font = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5c0,
        crate::scripts::components::tesscriptfunctions_get_stride(
            e,
            crate::word_as(fonts),
            crate::word_as(level - 1)
        )
    )
    .into_ret()
    .u32();
    let height = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d580,
        crate::scripts::methods::tesscriptfunctions_get_offset(e, crate::word_as(font))
    )
    .into_ret()
    .f64();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, height)
    )
    .into_ret()
    .i32()
        + 3
}

/// Runs `body` with a `BSStringT` local (`004037b0` / `004037d0`).
fn with_string<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(8, |e, text| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        let result = body(e, text);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
        result
    })
}

/// Prints the text of the string `text` at column `640.0` (the global at
/// `0103a1c4`) and row `y`: `DebugText::Instance(1)->Print(text, x, y, 2, -1,
/// -1.0, 0, 0)`.
fn debug_text_print(e: &mut Engine, text: Ptr, y: i32) {
    let chars = ni_pointer_get(e, text.addr());
    debug_text_print_literal(e, chars, y);
}

fn debug_text_print_literal(e: &mut Engine, chars: u32, y: i32) {
    let x: f32 = e.global(DEBUG_TEXT_X);
    let colour: f32 = e.global(CURSOR_DIRECTION_Y);
    let instance = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d9e0,
        crate::dispatch::debug_text::instance(e, crate::word_as(1u32))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_f8b0,
        crate::dispatch::debug_queue::print(
            e,
            crate::word_as(instance),
            crate::word_as(chars),
            crate::word_as(x),
            crate::word_as(y as f32),
            crate::word_as(2u32),
            crate::word_as(-1i32),
            crate::word_as(colour),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

/// One formatted debug line: `format` fills `text`, then it is printed at
/// `*y`, and `*y` moves down a line.
fn pick_line(e: &mut Engine, text: Ptr, y: &mut i32, line_height: i32, words: &[u32]) {
    let mut call = vec![text.addr()];
    call.extend_from_slice(words);
    e.call(FORMAT_INTO_STRING, &call);
    debug_text_print(e, text, *y);
    *y += line_height;
}

/// The `bFullHelp` part of `DisplayCurrentPickRef`.
fn pick_ref_full_help(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    text: Ptr,
    pick: u32,
    y: &mut i32,
    line_height: i32,
) {
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(pick))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8800,
        crate::extra_data::access::script(e, crate::word_as(extra))
    )
    .into_ret()
    .u32()
        != 0
    {
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(pick)
            )
        )
        .into_ret()
        .u32();
        let script = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8800,
            crate::extra_data::access::script(e, crate::word_as(extra))
        )
        .into_ret()
        .u32();
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(pick)
            )
        )
        .into_ret()
        .u32();
        let script_again = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8800,
            crate::extra_data::access::script(e, crate::word_as(extra))
        )
        .into_ret()
        .u32();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, script_again));
        let name = e.vcall(script, 0x130, &args![]).u32();
        pick_line(
            e,
            text,
            y,
            line_height,
            &args![SCRIPT_NAME_FORMAT, name, id],
        );
    }
    if e.vcall(pick, 0x100, &args![]).bool() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, pick));
        if process != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, pick));
            if e.vcall(process, 0x4c8, &args![]).u32() != 0 {
                let first = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, pick));
                let second = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, pick));
                let furniture_a = e.vcall(second, 0x4c8, &args![]).u32();
                let furniture_b = e.vcall(first, 0x4c8, &args![]).u32();
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, furniture_b));
                let name = e.vcall(furniture_a, 0x130, &args![]).u32();
                pick_line(e, text, y, line_height, &args![FURNITURE_FORMAT, name, id]);
            }
        }
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(pick))
    )
    .into_ret()
    .u32()
        != 0
    {
        let owner = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(pick))
        )
        .into_ret()
        .u32();
        let owner_again = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(pick))
        )
        .into_ret()
        .u32();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner_again));
        let name = e.vcall(owner, 0x130, &args![]).u32();
        pick_line(e, text, y, line_height, &args![OWNER_FORMAT, name, id]);
    }
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(pick))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8770,
        crate::extra_data::access::count(e, crate::word_as(extra))
    )
    .into_ret()
    .u16() as i16
        != 1
    {
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(pick)
            )
        )
        .into_ret()
        .u32();
        let count = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8770,
            crate::extra_data::access::count(e, crate::word_as(extra))
        )
        .into_ret()
        .u16() as i16 as i32;
        pick_line(e, text, y, line_height, &args![COUNT_FORMAT, count]);
    }
    if e.vcall(pick, 0x100, &args![]).bool() {
        let actor = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(pick),
                crate::word_as(0u32),
                crate::word_as(FROM_TYPE),
                crate::word_as(ACTOR_TYPE),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if e.vcall(actor, 0x214, &args![]).u32() != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(process, 0x4c8, &args![]).u32() == 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let word = e.vcall(process, 0x4d0, &args![]).u32();
                pick_line(e, text, y, line_height, &args![ACTOR_PACKAGE_FORMAT, word]);
            } else {
                let a = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let b = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let c = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let furniture = e.vcall(c, 0x4c8, &args![]).u32();
                let word = e.vcall(a, 0x4d0, &args![]).u32();
                let other = e.vcall(b, 0x4c8, &args![]).u32();
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, other));
                let name = e.vcall(furniture, 0x130, &args![]).u32();
                pick_line(
                    e,
                    text,
                    y,
                    line_height,
                    &args![ACTOR_FURNITURE_FORMAT, name, id, word],
                );
            }
        }
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8680,
        crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(pick))
    )
    .into_ret()
    .bool()
    {
        pick_furniture_lines(e, text, pick, y, line_height);
    }
    pick_lock_and_door_lines(e, this, text, pick, y, line_height);
}

/// The furniture part: the heading angle and one line for each marker.
fn pick_furniture_lines(e: &mut Engine, text: Ptr, pick: u32, y: &mut i32, line_height: i32) {
    let direction = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(pick))
    )
    .into_ret()
    .u32();
    let z = e.mem.f32(direction + 8) as f64;
    let factor: f64 = e.global(RADIANS_TO_DEGREES);
    let degrees = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, z * factor)
    )
    .into_ret()
    .i32();
    pick_line(e, text, y, line_height, &args![HEADING_FORMAT, degrees]);
    e.with_stack(0x14, |e, marker| {
        typed_call!(
            crate::forms::FAMILY,
            0x0050_9890,
            crate::forms::methods::tesfurniture_initialize_offset(
                e,
                crate::word_as(marker),
                crate::word_as(0xffu32)
            )
        );
        let mut index = 0i32;
        while typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8500,
            crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_at_index(
                e,
                crate::word_as(pick),
                crate::word_as(index),
                crate::word_as(marker)
            )
        )
        .into_ret()
        .bool()
        {
            let furniture = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, pick));
            let marker_kind = typed_call!(
                crate::forms::FAMILY,
                0x0050_94b0,
                crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(marker))
            )
            .into_ret()
            .u32();
            let enabled = e
                .call(FURNITURE_GET_MARKER_ENABLED, &args![furniture, index])
                .bool();
            let is_sit = |e: &mut Engine| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_9510,
                    crate::forms::component_queries::tes_furniture_is_sit_marker(
                        e,
                        crate::word_as(marker_kind)
                    )
                )
                .into_ret()
                .bool()
            };
            if !enabled {
                let kind = if is_sit(e) { SIT_TEXT } else { SLEEP_TEXT };
                pick_line(
                    e,
                    text,
                    y,
                    line_height,
                    &args![DISABLED_MARKER_FORMAT, kind, marker_kind],
                );
            } else {
                let scale = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7400,
                    crate::cell_refs::refr_ownership::scale(
                        e,
                        crate::word_as(e.global::<u32>(PLAYER_SINGLETON))
                    )
                )
                .into_ret()
                .f32();
                let mut delta = [0f32; 3];
                e.with_stack(12, |e, out| {
                    let marker_pos = typed_call!(
                        crate::forms::FAMILY,
                        0x0050_94b0,
                        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(marker))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0050_9920,
                        crate::forms::record_values::tes_furniture_get_marker_target_offset(
                            e,
                            crate::word_as(furniture),
                            crate::word_as(out),
                            crate::word_as(marker_pos),
                            crate::word_as(scale)
                        )
                    );
                    for (i, d) in delta.iter_mut().enumerate() {
                        *d = e.mem.f32(out.addr() + 4 * i as u32);
                    }
                });
                let used = if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7f80,
                    crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_used(
                        e,
                        crate::word_as(pick),
                        crate::word_as(index),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    USED_TEXT
                } else {
                    UNUSED_TEXT
                };
                let kind = if is_sit(e) { SIT_TEXT } else { SLEEP_TEXT };
                let angle = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_99c0,
                    crate::forms::record_values::query_limit(
                        e,
                        crate::word_as(furniture),
                        crate::word_as(marker_kind)
                    )
                )
                .into_ret()
                .f64();
                let degrees = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, angle * e.global::<f64>(RADIANS_TO_DEGREES))
                )
                .into_ret()
                .i32();
                pick_line(
                    e,
                    text,
                    y,
                    line_height,
                    &args![
                        MARKER_FORMAT,
                        kind,
                        marker_kind,
                        delta[0] as f64,
                        delta[1] as f64,
                        delta[2] as f64,
                        degrees,
                        used
                    ],
                );
            }
            index += 1;
        }
    });
}

/// The lock, teleport door and flag lines.
fn pick_lock_and_door_lines(
    e: &mut Engine,
    _this: Ptr<InterfaceManager>,
    text: Ptr,
    pick: u32,
    y: &mut i32,
    line_height: i32,
) {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(pick))
    )
    .into_ret()
    .u32()
        != 0
    {
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(pick))
        )
        .into_ret()
        .u32();
        let locked = if typed_call!(
            crate::forms::FAMILY,
            0x0050_21a0,
            crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
        )
        .into_ret()
        .bool()
        {
            LOCKED_TEXT
        } else {
            UNLOCKED_TEXT
        };
        let level = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_09e0,
            crate::extra_data::objects::lock_level(e, crate::word_as(lock), crate::word_as(pick))
        )
        .into_ret()
        .u32();
        let holder = e.mem.u32(LOCK_LEVEL_TABLE + level * 4);
        let level_text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(holder))
        )
        .into_ret()
        .u32();
        pick_line(
            e,
            text,
            y,
            line_height,
            &args![LOCK_FORMAT, level_text, locked],
        );
        let key = e.mem.u32(lock + 4);
        if key != 0 {
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(key + 0x30))
            )
            .into_ret()
            .u32();
            pick_line(e, text, y, line_height, &args![KEY_FORMAT, name]);
        }
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(pick)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        let door = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(pick)
            )
        )
        .into_ret()
        .u32();
        let cell = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_a2b0,
            crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
                e,
                crate::word_as(door)
            )
        )
        .into_ret()
        .u32();
        let reference = ni_pointer_get(e, door);
        let mut cell_name = UNKNOWN_TEXT;
        let mut door_name = UNKNOWN_TEXT;
        let mut named = false;
        if cell != 0 {
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(cell + 0x18))
            )
            .into_ret()
            .u32();
            if name != 0 {
                cell_name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(cell + 0x18)
                    )
                )
                .into_ret()
                .u32();
                named = true;
            }
        }
        if !named && reference != 0 {
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(reference)
                )
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d460,
                crate::extra_data::packages::persistent_cell(e, crate::word_as(extra))
            )
            .into_ret()
            .u32()
                != 0
            {
                cell_name = PERSISTENT_TEXT;
            }
        }
        if reference != 0 {
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
            )
            .into_ret()
            .u32();
            if name != 0 {
                door_name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
            }
        }
        pick_line(
            e,
            text,
            y,
            line_height,
            &args![TELEPORT_FORMAT, cell_name, door_name],
        );
    }
    let flags = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_2d10,
        crate::cell_refs::components::tesobjectrefr_query_in_order_3(e, crate::word_as(pick))
    )
    .into_ret()
    .u32();
    if flags != 0 {
        e.with_stack(0x100, |e, buffer| {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(0x100u32),
                    crate::word_as(FLAGS_PREFIX)
                )
            );
            for (bit, suffix) in [
                (1u32, FLAG_TEXT_1),
                (2, FLAG_TEXT_2),
                (4, FLAG_TEXT_4),
                (8, FLAG_TEXT_8),
            ] {
                if flags & bit != 0 {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(0x100u32),
                            crate::word_as(suffix)
                        )
                    );
                }
            }
            let line = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(buffer)); words buffer ; unused 0u32);
            pick_line(e, text, y, line_height, &args![line]);
        });
    }
}

// Typed from 007118d0
/// Moves the cursor tile's node with the mouse or the controller's cursor
/// stick (only when the cursor is wanted: no controller or the mouse in
/// use, and not while the console steals it). The movement comes from the
/// two mouse axes (or the stick axes scaled by the setting at `011d8c5c`),
/// speeded up by the acceleration settings, converted to screen units, kept
/// inside the screen and stored in the node's translation; when the position
/// changed, `sCursorPos`, `bMouseInMotion` and the real cursor position
/// (`+0x38`, `+0x3c`, `+0x40`) are updated, and the node is updated.
pub fn fn_007118d0(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let controller = typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool();
    if controller && e.get(this, InterfaceManager::bShowMouse) == 0 {
        let console = typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
        )
        .addr();
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4020,
            crate::cell_refs::methods::get_offset(e, crate::word_as(console))
        )
        .into_ret()
        .bool()
        {
            return;
        }
    }
    with_scope_guard(e, 0xc51, |e| {
        let owner = e.global::<u32>(CONTROLS_OWNER);
        let controls = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        let controller = typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
        .into_ret()
        .bool();
        if controller && e.get(this, InterfaceManager::bShowMouse) == 0 {
            return;
        }
        if typed_call!(
            crate::interface::FAMILY,
            0x0071_1e00,
            crate::interface::unplaced_a_012::has_flag_bit3_at_4(e, crate::word_as(controls))
        )
        .into_ret()
        .u32()
            != 0
        {
            return;
        }
        let cursor = e.get(this, InterfaceManager::pCursor);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(0u32))
        );
        let cursor = e.get(this, InterfaceManager::pCursor);
        tile_set_int(e, cursor, 0xfa3, 1);
        let (mut mouse_x, mut mouse_y);
        if typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
        .into_ret()
        .bool()
            && e.get(this, InterfaceManager::bShowMouse) == 0
        {
            mouse_x = stick_axis(e, controls, 7);
            mouse_y = stick_axis(e, controls, 8);
            // 00711a01, 00711a20: FLD float, FMUL double, then `_ftol2`. Here and below each
            // step rounds with the running thread's control word.
            let stick_scale = float_holder_value(e, STICK_SCALE_HOLDER);
            let scaled = x87_mul(stick_scale, mouse_x as f64);
            mouse_x = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, scaled)
            )
            .into_ret()
            .i32();
            let stick_scale = float_holder_value(e, STICK_SCALE_HOLDER);
            let scaled = x87_mul(stick_scale, -(mouse_y as f64));
            mouse_y = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, scaled)
            )
            .into_ret()
            .i32();
        } else {
            mouse_x = e
                .call(CONTROLS_QUERY_00A239E0, &args![controls, 1u32])
                .i32();
            mouse_y = e
                .call(CONTROLS_QUERY_00A239E0, &args![controls, 2u32])
                .i32();
        }
        let mut speed = 1.0f32;
        if mouse_x != 0 || mouse_y != 0 {
            if typed_call!(
                crate::interface::FAMILY,
                0x0071_1da0,
                crate::interface::unplaced_a_012::foreground_mouse_base(
                    e,
                    crate::word_as(controls)
                )
            )
            .into_ret()
            .f64()
                > 0.0
            {
                let base = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_1da0,
                    crate::interface::unplaced_a_012::foreground_mouse_base(
                        e,
                        crate::word_as(controls)
                    )
                )
                .into_ret()
                .f64();
                let step = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_1d80,
                    crate::interface::unplaced_a_012::foreground_mouse_mult(
                        e,
                        crate::word_as(controls)
                    )
                )
                .into_ret()
                .f64();
                let level = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_1d60,
                    crate::interface::unplaced_a_012::byte_at_1b50(e, crate::word_as(controls))
                )
                .into_ret()
                .u8() as i8 as i32;
                let twenty: f64 = e.global(MOUSE_LEVEL_DIVISOR);
                // 711a95..711aa4.
                speed = x87_add(x87_mul(x87_div(level as f64, twenty), step), base) as f32;
            }
            if typed_call!(
                crate::interface::FAMILY,
                0x0071_1dc0,
                crate::interface::unplaced_a_012::foreground_mouse_accel_top(
                    e,
                    crate::word_as(controls)
                )
            )
            .into_ret()
            .f64()
                > 0.0
            {
                let bias = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_1de0,
                    crate::interface::unplaced_a_012::foreground_mouse_accel_base(
                        e,
                        crate::word_as(controls)
                    )
                )
                .into_ret()
                .f64();
                let abs_x = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ec_7d40,
                    crate::dispatch::methods::object_get_2(e, crate::word_as(mouse_x))
                )
                .into_ret()
                .i32();
                let abs_y = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ec_7d40,
                    crate::dispatch::methods::object_get_2(e, crate::word_as(mouse_y))
                )
                .into_ret()
                .i32();
                let total = abs_x.wrapping_add(abs_y);
                let divisor = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_1dc0,
                    crate::interface::unplaced_a_012::foreground_mouse_accel_top(
                        e,
                        crate::word_as(controls)
                    )
                )
                .into_ret()
                .f64();
                // 711ae6..711afd.
                let sum = x87_add(x87_div(total as f64, divisor), bias);
                speed = x87_mul(sum, x87_m32(speed.to_bits())) as f32;
            }
        }
        let cursor = e.get(this, InterfaceManager::pCursor);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        let translation = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
        )
        .addr();
        let old = [
            e.mem.f32(translation),
            e.mem.f32(translation + 4),
            e.mem.f32(translation + 8),
        ];
        let width = typed_call!(
            crate::interface::FAMILY,
            0x0071_5d40,
            crate::interface::interface_manager::interface_manager_get_screen_width(e)
        )
        .into_ret()
        .f64();
        let horizontal: f64 = e.global(CURSOR_HORIZONTAL_SCALE);
        // 711b2e..711b3d.
        let moved = x87_mul(
            x87_div(x87_mul(width, mouse_x as f64), horizontal),
            x87_m32(speed.to_bits()),
        );
        let moved_x = x87_add(moved, x87_m32(old[0].to_bits())) as f32;
        let half_width = clamp_edge(e, moved_x, EDGE_RIGHT, EDGE_LEFT);
        let tilt = tile_get_float(e, e.get(this, InterfaceManager::pCursor), 0xfad);
        let moved_y_part = tilt * e.global::<f64>(CURSOR_TILT_SCALE);
        let height = typed_call!(
            crate::interface::FAMILY,
            0x0071_5da0,
            crate::interface::interface_manager::fn_00715da0(e)
        )
        .into_ret()
        .f64();
        let vertical: f64 = e.global(CURSOR_VERTICAL_SCALE);
        // 711bba..711bcc.
        let moved = x87_mul(
            x87_div(x87_mul(height, mouse_y as f64), vertical),
            x87_m32(speed.to_bits()),
        );
        let moved_z = x87_sub(x87_m32(old[2].to_bits()), moved) as f32;
        let z = clamp_edge(e, moved_z, EDGE_TOP, EDGE_BOTTOM);
        let position = [half_width, moved_y_part as f32, z];
        let cursor = e.get(this, InterfaceManager::pCursor);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        e.with_stack(12, |e, vector| {
            for (i, v) in position.iter().enumerate() {
                e.mem.set_f32(vector.addr() + 4 * i as u32, *v);
            }
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(node),
                    crate::word_as(vector)
                )
            );
        });
        if e.mem.f32(this.addr() + 0x2c) != position[0]
            || e.mem.f32(this.addr() + 0x34) != position[2]
        {
            for (i, v) in position.iter().enumerate() {
                e.mem.set_f32(this.addr() + 0x2c + 4 * i as u32, *v);
            }
            e.set(this, InterfaceManager::bMouseInMotion, 1);
            let desktop_width = e.call(GET_DESKTOP_WIDTH, &args![]).f64();
            let width = typed_call!(
                crate::interface::FAMILY,
                0x0071_5d40,
                crate::interface::interface_manager::interface_manager_get_screen_width(e)
            )
            .into_ret()
            .f64();
            let cursor_x = x87_m32(e.mem.u32(this.addr() + 0x2c));
            let desktop_width_again = e.call(GET_DESKTOP_WIDTH, &args![]).f64();
            let two: f64 = e.global(TWO);
            // 711c97..711cbd.
            let product = x87_mul(x87_div(desktop_width, width), cursor_x);
            let real_x = x87_add(x87_div(desktop_width_again, two), product) as f32;
            e.mem.set_f32(this.addr() + 0x38, real_x);
            let cursor = e.get(this, InterfaceManager::pCursor);
            let tilt = tile_get_float(e, cursor, 0xfad);
            e.mem.set_f32(
                this.addr() + 0x3c,
                (x87_step(tilt) * e.global::<f64>(CURSOR_TILT_SCALE)).single(),
            );
            let desktop_height = e.call(GET_DESKTOP_HEIGHT, &args![]).f64();
            // 711cdc..711d12.
            let half_height = x87_div(desktop_height, e.global::<f64>(TWO));
            let desktop_height_again = e.call(GET_DESKTOP_HEIGHT, &args![]).f64();
            let screen_height = typed_call!(
                crate::interface::FAMILY,
                0x0071_5da0,
                crate::interface::interface_manager::fn_00715da0(e)
            )
            .into_ret()
            .f64();
            let cursor_z = x87_m32(e.mem.u32(this.addr() + 0x34));
            let product = x87_mul(x87_div(desktop_height_again, screen_height), cursor_z);
            let real_z = x87_sub(half_height, product) as f32;
            e.mem.set_f32(this.addr() + 0x40, real_z);
        }
        e.with_stack(12, |e, update_data| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update_data),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let cursor = e.get(this, InterfaceManager::pCursor);
            let node = typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
            );
        });
    });
}

/// `*holder` as a `float` widened to `double` (`00403e20` returns a pointer
/// to the float).
fn float_holder_value(e: &mut Engine, holder: u32) -> f64 {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    e.mem.f32(at) as f64
}

/// Clamps a cursor coordinate to the screen: `max(min(value, edge_high - 2),
/// edge_low - 2)` for x and `+ 1` for z, with the two clamp helpers
/// `0040ebd0` (min) and `00404010` (max).
fn clamp_edge(e: &mut Engine, value: f32, high: u32, low: u32) -> f32 {
    let high_edge = e.call(high, &args![]).f64();
    let margin: f64 = if high == EDGE_RIGHT {
        -e.global::<f64>(TWO)
    } else {
        e.global::<f64>(ONE_DOUBLE)
    };
    let upper = (high_edge + margin) as f32;
    let min = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(upper), crate::word_as(value))
    )
    .into_ret()
    .f32();
    let low_edge = e.call(low, &args![]).f64();
    let lower = (low_edge + margin) as f32;
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(lower), crate::word_as(min))
    )
    .into_ret()
    .f32()
}

/// The x87 test the fade code makes after `FCOMP`: true unless `value` is
/// below `limit` (an unordered compare counts as not below).
fn not_below(value: f64, limit: f64) -> bool {
    value.partial_cmp(&limit) != Some(std::cmp::Ordering::Less)
}

// Typed from 00712450
/// `InterfaceManager::RecursiveFade` (Xbox PDB): fades a scene graph node
/// and its children. `fade` is the fade being applied and `base_alpha` the
/// alpha handed down; a tile the node belongs to may replace the alpha with
/// its own (trait `0xfa9` over 255) or, when its trait `0xfab` is set, only
/// shows or hides itself (trait `0xfa3`) and stops. A geometry node with a
/// property of type 3 gets the faded value; the children are visited unless
/// the tile's trait `0xfaa` is `9000.0`.
pub fn interface_manager_recursive_fade(
    e: &mut Engine,
    _this: Ptr<InterfaceManager>,
    node: u32,
    fade: f32,
    base_alpha: f32,
) {
    with_scope_guard(e, 0xd2b, |e| {
        if node == 0 {
            return;
        }
        // Virtual slot `0xc` is the node's own `NiNode` view (null for
        // leaves); it is asked again below for the children.
        let mut owner = e.vcall(node, 0xc, &args![]).u32();
        let mut tile = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1630,
            crate::dispatch::tile_graph::get_tile_from_node(e, crate::word_as(owner))
        )
        .addr();
        while tile == 0 && owner != 0 {
            owner = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            tile = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1630,
                crate::dispatch::tile_graph::get_tile_from_node(e, crate::word_as(owner))
            )
            .addr();
        }
        let children = e.vcall(node, 0xc, &args![]).u32();
        let mut alpha = base_alpha;
        if tile != 0 {
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfabu32))
            )
            .into_ret()
            .bool()
            {
                let magnitude = typed_call!(
                    crate::pathing::FAMILY,
                    0x0040_8840,
                    crate::pathing::point::abs(e, crate::word_as(fade))
                )
                .into_ret()
                .f64();
                let shown = not_below(magnitude, e.global::<f64>(ONE_DOUBLE));
                tile_set_int(e, tile, 0xfa3, shown as u32);
                return;
            }
            let opacity = tile_get_float(e, tile, 0xfa9);
            alpha = (opacity / e.global::<f64>(TWO_FIFTY_FIVE)) as f32;
        }
        // Virtual slot `0x1c` is the node's geometry view.
        let geometry = e.vcall(node, 0x1c, &args![]).u32();
        if geometry != 0 {
            let magnitude = typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(fade))
            )
            .into_ret()
            .f64();
            let faded = if not_below(magnitude, e.global::<f64>(FADE_MINIMUM)) {
                let product = (fade as f64 * alpha as f64) as f32;
                let least = typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_ebd0,
                    crate::draw_f::helpers::float_min(
                        e,
                        crate::word_as(product),
                        crate::word_as(alpha)
                    )
                )
                .into_ret()
                .f32();
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4010,
                    crate::draw_f::helpers::float_max(
                        e,
                        crate::word_as(0.0f32),
                        crate::word_as(least)
                    )
                )
                .into_ret()
                .f32()
            } else {
                0.0
            };
            let kind = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8220,
                crate::cell_refs::fields::extradataobjects_return_constant(e)
            )
            .into_ret()
            .u32();
            let property = typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(geometry),
                    crate::word_as(kind)
                )
            )
            .into_ret()
            .u32();
            if property != 0 {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0082_1600,
                    crate::magic::methods::magicshaderhiteffect_set_step(
                        e,
                        crate::word_as(property),
                        crate::word_as(faded)
                    )
                );
            }
        }
        if children != 0 {
            if tile != 0 {
                let stop = tile_get_float(e, tile, 0xfaa);
                if stop == e.global::<f64>(FADE_STOP_VALUE) {
                    return;
                }
            }
            let mut index = 0u32;
            while index
                < typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b480,
                    crate::dispatch::scene::child_count(e, crate::word_as(children))
                )
                .into_ret()
                .u32()
            {
                let child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(
                        e,
                        crate::word_as(children),
                        crate::word_as(index)
                    )
                )
                .addr();
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_2450,
                    crate::interface::interface_manager::interface_manager_recursive_fade(
                        e,
                        crate::word_as(_this),
                        crate::word_as(child),
                        crate::word_as(fade),
                        crate::word_as(alpha)
                    )
                );
                index += 1;
            }
        }
    });
}

// Typed from 007126c0
/// Picks the tile under the pointer by casting a ray through the scene
/// graph (the interface scene graph, or the rendered menu's when one is
/// shown) and walking the results: each hit object is followed up to the
/// tile it belongs to, which must accept events, pass its pick rectangle
/// test when it has one, answer its own hit test (virtual slot `0x14`) and
/// have trait `0xfaf`. Unless `keep_exact_tile` is set a tile without trait
/// `0xfaa` is replaced by the first ancestor that has it. Returns the tile
/// (null when nothing was hit) and stores the character index of a text
/// tile (type `0x387`) in `iCharHit` (`0xffff` otherwise). The cursor root
/// is hidden during the pick.
pub fn fn_007126c0(e: &mut Engine, this: Ptr<InterfaceManager>, keep_exact_tile: u8) -> u32 {
    with_scope_guard(e, 0xd5c, |e| {
        let cursor_root = typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(
                e,
                crate::word_as(cursor_root),
                crate::word_as(1u32)
            )
        );
        let mut root = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let menu = e.get(this, InterfaceManager::pCurrentRenderedMenu);
        if menu != 0 {
            e.vcall(menu, 0x1c, &args![]);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4040,
                crate::cell_refs::operations::interface_manager_read_global(e)
            )
            .into_ret()
            .bool()
            {
                let top = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_4f00,
                    crate::interface::interface_manager::interface_manager_get_enter_stack_top(
                        e,
                        crate::word_as(this)
                    )
                )
                .into_ret()
                .u32();
                let rendered = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9030,
                    crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(top))
                )
                .into_ret()
                .u32();
                root = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_c7f0,
                    crate::scene::helpers::held_at_2c(e, crate::word_as(rendered))
                )
                .into_ret()
                .u32();
            }
        }
        e.with_stack(0x34, |e, pick| {
            typed_call!(
                crate::collision::FAMILY,
                0x00e9_8f20,
                crate::collision::pick_results::pick_construct(
                    e,
                    crate::word_as(pick),
                    crate::word_as(0u32),
                    crate::word_as(8u32)
                )
            );
            let found = pick_tile_search(e, this, keep_exact_tile != 0, root, pick);
            typed_call!(
                crate::collision::FAMILY,
                0x00e9_8fa0,
                crate::collision::pick_results::pick_destruct(e, crate::word_as(pick))
            );
            found
        })
    })
}

/// The body of [`fn_007126c0`] between the construction and the
/// destruction of its `NiPick`.
fn pick_tile_search(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    keep_exact_tile: bool,
    root: u32,
    pick: Ptr,
) -> u32 {
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2d20,
        crate::env::cast::set_pick_mode(e, crate::word_as(pick), crate::word_as(0u32))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8b30,
        crate::cell_refs::tes_p2::fn_00458b30(e, crate::word_as(pick), crate::word_as(1u32))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_5fc0,
        crate::interface::interface_ranges::fn_00705fc0(
            e,
            crate::word_as(pick),
            crate::word_as(root)
        )
    );
    let base = this.addr();
    e.with_stack(0xc, |e, origin| {
        e.with_stack(0xc, |e, direction| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
            // The pointer position (`+0x38`, `+0x40`) kept inside the
            // desktop.
            let desktop_width = e.call(GET_DESKTOP_WIDTH, &args![]).f32();
            let x = e.mem.f32(base + 0x38);
            let x = typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32), crate::word_as(x))).into_ret().f32();
            let mut x = typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(x), crate::word_as(desktop_width))).into_ret().f32();
            let desktop_height = e.call(GET_DESKTOP_HEIGHT, &args![]).f32();
            let y = e.mem.f32(base + 0x40);
            let y = typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32), crate::word_as(y))).into_ret().f32();
            let mut y = typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(y), crate::word_as(desktop_height))).into_ret().f32();
            let setting = typed_call!(crate::game_update::FAMILY, 0x0040_8d60, crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_HOLDER_011DB2CC))).into_ret().u32();
            if e.mem.u8(setting) != 0 {
                if e.get(this, InterfaceManager::bMouseOverRenderedMenu) != 0 {
                    x = e.get(this, InterfaceManager::field_4ac);
                    y = e.get(this, InterfaceManager::field_4b0);
                } else if typed_call!(crate::interface::FAMILY, 0x0071_7990, crate::interface::operations::interface_manager_is_current_rendered_menu_topmost(e)).into_ret().bool() {
                    return 0;
                }
            }
            if e.global::<u8>(VIEWPORT_RECT_ENABLED) != 0 {
                e.with_stack(0x10, |e, rect| {
                    let rect = typed_call!(crate::extra_data::FAMILY, 0x0041_4430, crate::extra_data::records::color_new(e, crate::word_as(rect), crate::word_as(0.0f32), crate::word_as(1.0f32), crate::word_as(1.0f32), crate::word_as(0.0f32))).into_ret().u32();
                    let scene = typed_call!(crate::ai_queries::FAMILY, 0x007f_a950, crate::ai_queries::queries::held_package(e, crate::word_as(this))).into_ret().u32();
                    let camera = typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(scene))).into_ret().u32();
                    typed_call!(crate::scene::FAMILY, 0x0071_2e60, crate::scene::frame::set_viewport(e, crate::word_as(camera), crate::word_as(rect)));
                });
            }
            let row = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, y as f64)).into_ret().i32();
            let column = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x as f64)).into_ret().i32();
            let scene = typed_call!(crate::ai_queries::FAMILY, 0x007f_a950, crate::ai_queries::queries::held_package(e, crate::word_as(this))).into_ret().u32();
            let camera = typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(scene))).into_ret().u32();
            typed_call!(crate::nimain::FAMILY, 0x00a7_1080, crate::nimain::camera::window_point_to_ray(e, crate::word_as(camera), crate::word_as(column), crate::word_as(row), crate::word_as(origin), crate::word_as(direction), crate::word_as(0u32)));
            let mut found = 0u32;
            if typed_call!(crate::collision::FAMILY, 0x00e9_8e20, crate::collision::pick_results::pick_objects(e, crate::word_as(pick), crate::word_as(origin), crate::word_as(direction), crate::word_as(0u32))).into_ret().bool()
            {
                found = pick_tile_results(e, this, keep_exact_tile, pick, x, y);
            }
            // Show the cursor again and tell the rendered menu.
            let cursor_root = typed_call!(crate::forms::FAMILY, 0x004f_d3c0, crate::forms::fields::read_u32_at_84(e, crate::word_as(this))).into_ret().u32();
            typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(cursor_root), crate::word_as(0u32)));
            let menu = e.get(this, InterfaceManager::pCurrentRenderedMenu);
            if menu != 0 {
                e.vcall(menu, 0x20, &args![]);
            }
            found
        })
    })
}

/// The walk over the pick results of [`fn_007126c0`]: returns the first
/// tile that qualifies, or null.
fn pick_tile_results(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    keep_exact_tile: bool,
    pick: Ptr,
    x: f32,
    y: f32,
) -> u32 {
    let mut index = 0i32;
    loop {
        let results = typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(pick))
        )
        .into_ret()
        .u32();
        let count = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(results))
        )
        .into_ret()
        .i32();
        if index >= count {
            return 0;
        }
        let results = typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(pick))
        )
        .into_ret()
        .u32();
        let entry = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(results), crate::word_as(index))
        )
        .into_ret()
        .u32();
        index += 1;
        // The node of the hit object, or of its parent.
        let hit = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(entry))
        )
        .into_ret()
        .u32();
        let mut node = if hit != 0 {
            let object = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8b50,
                crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(entry))
            )
            .into_ret()
            .u32();
            e.vcall(object, 0xc, &args![]).u32()
        } else {
            0
        };
        if node == 0 {
            let object = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8b50,
                crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(entry))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
            )
            .into_ret()
            .u32()
                != 0
            {
                let object = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8b50,
                    crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(entry))
                )
                .into_ret()
                .u32();
                let parent = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
                )
                .into_ret()
                .u32();
                node = e.vcall(parent, 0xc, &args![]).u32();
            }
        }
        let mut tile = 0;
        if node != 0 {
            tile = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1630,
                crate::dispatch::tile_graph::get_tile_from_node(e, crate::word_as(node))
            )
            .addr();
        }
        while tile == 0 && node != 0 {
            node = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            tile = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1630,
                crate::dispatch::tile_graph::get_tile_from_node(e, crate::word_as(node))
            )
            .addr();
        }
        if tile == 0 {
            continue;
        }
        if !typed_call!(
            crate::interface::FAMILY,
            0x0071_6910,
            crate::interface::control::interface_manager_tile_is_accepting_events(
                e,
                crate::word_as(this),
                crate::word_as(tile)
            )
        )
        .into_ret()
        .bool()
        {
            continue;
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfaeu32))
        )
        .into_ret()
        .bool()
            && typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
            )
            .into_ret()
            .u32()
                != 0
        {
            // The tile's menu tile says whether the position is scaled.
            let menu = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
            )
            .addr();
            let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
            let value = tile_get_float(e, menu_tile, 0xfaa);
            let scaled = value == e.global::<f64>(PICK_SCALED_TILE_VALUE);
            let image = typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_dd70,
                crate::cell_refs::lifecycle::bipedanim_call_member_field_9c(
                    e,
                    crate::word_as(image)
                )
            );
            let image = typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::multibound::FAMILY,
                0x0045_bc00,
                crate::multibound::getters::node_child(
                    e,
                    crate::word_as(image),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
                != 0
            {
                let kind = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8220,
                    crate::cell_refs::fields::extradataobjects_return_constant(e)
                )
                .into_ret()
                .u32();
                let image = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_c7f0,
                    crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
                )
                .into_ret()
                .u32();
                let child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(image), crate::word_as(0u32))
                )
                .addr();
                let property = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x00a5_9d30,
                    crate::cell_refs::scenegraph::get_property(
                        e,
                        crate::word_as(child),
                        crate::word_as(kind)
                    )
                )
                .into_ret()
                .u32();
                if property != 0 {
                    let rect = typed_call!(
                        crate::forms::FAMILY,
                        0x0050_d100,
                        crate::forms::fields::teslight_member_address_at_9c(
                            e,
                            crate::word_as(property)
                        )
                    )
                    .into_ret()
                    .u32();
                    // Left, top, right and bottom of the pick rectangle.
                    let mut bounds = [
                        e.mem.i32(rect),
                        e.mem.i32(rect + 4),
                        e.mem.i32(rect + 8),
                        e.mem.i32(rect + 0xc),
                    ];
                    let setting = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_8d60,
                        crate::game_update::readers::setting_byte(
                            e,
                            crate::word_as(SETTING_HOLDER_011DB2CC)
                        )
                    )
                    .into_ret()
                    .u32();
                    if e.mem.u8(setting) != 0
                        && e.get(this, InterfaceManager::bMouseOverRenderedMenu) != 0
                    {
                        let width = e.call(REAL_SCREEN_WIDTH, &args![]).f64();
                        let reference = e.call(SCREEN_WIDTH_CONSTANT, &args![]).f64();
                        let scale = (width / reference) as f32;
                        for slot in [0usize, 2, 1, 3] {
                            bounds[slot] = typed_call!(
                                crate::crt::FAMILY,
                                0x00ec_62c0,
                                crate::crt::math::ftol2_sse(e, bounds[slot] as f64 * scale as f64)
                            )
                            .into_ret()
                            .i32();
                        }
                    }
                    if bounds.iter().any(|bound| *bound != 0) {
                        let mut across = x;
                        if scaled {
                            let manager = typed_call!(
                                crate::game_update::FAMILY,
                                0x004b_7210,
                                crate::game_update::readers::platform_swap_word(e)
                            )
                            .into_ret()
                            .u32();
                            let factor = e.mem.f32(manager + 0x4d0);
                            across = (across as f64 * factor as f64) as f32;
                        }
                        let (across, down) = (across as f64, y as f64);
                        if across < bounds[0] as f64
                            || across >= bounds[2] as f64
                            || down < bounds[1] as f64
                            || down >= bounds[3] as f64
                        {
                            continue;
                        }
                    }
                }
            }
        }
        // The tile's own hit test (virtual slot `0x14`) with the pointer.
        if !e.vcall(tile, 0x14, &args![x, y]).bool() {
            continue;
        }
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfafu32))
        )
        .into_ret()
        .bool()
        {
            continue;
        }
        let mut chosen = tile;
        if !keep_exact_tile
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0e90,
                crate::dispatch::tile::get_value_q(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfaau32)
                )
            )
            .addr()
                == 0
        {
            let mut ancestor = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
            while ancestor != 0
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_0e90,
                    crate::dispatch::tile::get_value_q(
                        e,
                        crate::word_as(ancestor),
                        crate::word_as(0xfaau32)
                    )
                )
                .addr()
                    == 0
            {
                ancestor = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, ancestor));
            }
            if ancestor != 0 {
                chosen = ancestor;
            }
        }
        // Virtual slot `0xc` is the tile type; `0x387` is the text tile.
        let kind = e.vcall(chosen, 0xc, &args![]).u32();
        if kind == 0x387 {
            let word = typed_call!(
                crate::forms::FAMILY,
                0x0047_d3d0,
                crate::forms::actor_base_data::base_disposition(e, crate::word_as(entry))
            )
            .into_ret()
            .u32() as u16;
            e.set(this, InterfaceManager::iCharHit, word / 2);
        } else {
            e.set(this, InterfaceManager::iCharHit, 0xffff);
        }
        return chosen;
    }
}

// Typed from 00712e90
/// `InterfaceManager::CreateSceneGraph` (Xbox PDB): wraps `existing` (or a
/// new `SceneGraph` built from `name`) for the menus. Orients and shapes
/// its camera: the rotation rows `(0 0 1) (1 0 0) (0 1 0)`, the aspect
/// ratio of the renderer (divided by 4/3, kept at `+0x4d0`), an orthographic
/// frustum `1280 * aspect` wide and `960` high, and a translation that
/// centres it. For the 2D graph (`is_3d` zero) it also creates the
/// `InterfaceManager: Main Root` and `Cursor Root` nodes (`+0x80`, `+0x84`),
/// attaches them and registers the graph with the `FaderManager`; for the
/// 3D graph it sets the camera's field of view. Returns the graph.
pub fn interface_manager_create_scene_graph(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    existing: u32,
    name: u32,
    is_3d: u8,
) -> u32 {
    with_scope_guard(e, 0xe11, |e| {
        let mut graph = existing;
        if graph == 0 {
            graph = construct_new(e, NI_ALLOC, 0xc0, |e, block| {
                let name = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(name)); words name ; unused 0u32);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0087_8610,
                    crate::dispatch::misc_018::scene_graph_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(name),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .ptr()
            })
            .addr();
        }
        let renderer = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        )
        .into_ret()
        .u32();
        e.with_stack(0x24, |e, matrix| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
            typed_call!(
                crate::interface::FAMILY,
                0x0071_33b0,
                crate::interface::components::interfacemanager_initialize_stride(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(0u32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0071_33b0,
                crate::interface::components::interfacemanager_initialize_stride(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(1u32),
                    crate::word_as(1.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0071_33b0,
                crate::interface::components::interfacemanager_initialize_stride(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(2u32),
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(0.0f32)
                )
            );
            let camera = typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(graph))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(camera),
                    crate::word_as(matrix)
                )
            );
        });
        // The aspect ratio of the renderer against 4:3.
        let width = typed_call!(
            crate::scene::FAMILY,
            0x004d_ee10,
            crate::scene::frame::renderer_width(e, crate::word_as(renderer))
        )
        .into_ret()
        .u32();
        let height = typed_call!(
            crate::scene::FAMILY,
            0x004d_ee70,
            crate::scene::frame::renderer_height(e, crate::word_as(renderer))
        )
        .into_ret()
        .u32();
        let ratio = (width as f64 / height as f64) as f32;
        let aspect = (ratio as f64 / e.global::<f64>(ASPECT_DIVISOR)) as f32;
        e.set(this, InterfaceManager::field_4d0, aspect);
        let (right, top) = e.with_stack(0x1c, |e, frustum| {
            typed_call!(
                crate::culling::FAMILY,
                0x00a7_1b70,
                crate::culling::camera::frustum_new(
                    e,
                    crate::word_as(frustum),
                    crate::word_as(0u32)
                )
            );
            e.mem.set_u8(frustum.addr() + 0x18, 1);
            e.mem.set_f32(frustum.addr(), 0.0);
            let horizontal: f64 = e.global(CURSOR_HORIZONTAL_SCALE);
            let right = (aspect as f64 * horizontal) as f32;
            e.mem.set_f32(frustum.addr() + 4, right);
            let top: f32 = e.global(FRUSTUM_TOP);
            e.mem.set_f32(frustum.addr() + 8, top);
            e.mem.set_f32(frustum.addr() + 0xc, 0.0);
            e.mem.set_f32(frustum.addr() + 0x10, 0.0);
            let far: f32 = e.global(FRUSTUM_FAR);
            e.mem.set_f32(frustum.addr() + 0x14, far);
            let camera = typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(graph))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::culling::FAMILY,
                0x00a6_faf0,
                crate::culling::camera::set_view_frustum(
                    e,
                    crate::word_as(camera),
                    crate::word_as(frustum)
                )
            );
            (right, top)
        });
        // The camera is moved so that the frustum is centred.
        let half: f64 = e.global(HALF);
        let across = (-(right as f64) * half) as f32;
        let down = (-(top as f64) * half) as f32;
        e.with_stack(0xc, |e, position| {
            let position = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, position, across, 0.0f32, down)
            );
            let camera = typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(graph))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(camera),
                    crate::word_as(position)
                )
            );
        });
        if is_3d == 0 {
            let distance = e.get(this, InterfaceManager::fOneToOneDistance);
            let fader = e.global::<u32>(FADER_MANAGER);
            e.call(FADER_ADD_ROOT, &args![fader, graph, distance, 1u32]);
            let main_root = construct_new(e, NI_ALLOC, 0xac, |e, block| {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_ecb0,
                    crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
                )
                .into_ret()
                .ptr()
            });
            e.set(this, InterfaceManager::pInterfaceRoot, main_root.addr());
            attach_root(
                e,
                this,
                graph,
                InterfaceManager::pInterfaceRoot,
                MAIN_ROOT_NAME,
            );
            let cursor_root = construct_new(e, NI_ALLOC, 0xac, |e, block| {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_ecb0,
                    crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
                )
                .into_ret()
                .ptr()
            });
            e.set(this, InterfaceManager::pCursorRoot, cursor_root.addr());
            attach_root(
                e,
                this,
                graph,
                InterfaceManager::pCursorRoot,
                CURSOR_ROOT_NAME,
            );
            let distance = e.get(this, InterfaceManager::fOneToOneDistance);
            let fader = e.global::<u32>(FADER_MANAGER);
            e.call(FADER_ADD_ROOT, &args![fader, graph, distance, 0u32]);
        } else {
            typed_call!(
                crate::culling::FAMILY,
                0x00c5_2020,
                crate::culling::scene_graph::set_camera_fov(
                    e,
                    crate::word_as(graph),
                    crate::word_as(e.global::<f32>(FOV_3D)),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        graph
    })
}

/// Names the node in `root_field`, attaches it to `graph` (virtual slot
/// `0xdc`, second argument 1) and moves it down by the one-to-one distance.
fn attach_root(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    graph: u32,
    root_field: Field<InterfaceManager, u32>,
    name: u32,
) {
    let node = e.get(this, root_field);
    e.with_stack(4, |e, slot| {
        let handle = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(slot),
                crate::word_as(name)
            )
        )
        .addr();
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(handle))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(slot))
        );
    });
    e.vcall(graph, 0xdc, &args![node, 1u32]);
    // The node's translation is read (and not used) before it is set.
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
    );
    let distance = e.get(this, InterfaceManager::fOneToOneDistance);
    e.with_stack(0xc, |e, position| {
        let position = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, position, 0.0f32, distance, 0.0f32)
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node),
                crate::word_as(position)
            )
        );
    });
}

// Typed from 007133f0
/// Replaces the pipboy manager (`+0x174`): deletes the old one, builds a new
/// `FOPipboyManager` (0x170 bytes) and calls its virtual slot `0x24`.
pub fn fn_007133f0(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let old = e.get(this, InterfaceManager::pPipboy);
    if old != 0 {
        delete_virtual(e, old);
    }
    let pipboy = construct_new(e, OPERATOR_NEW, 0x170, |e, block| {
        typed_call!(
            crate::interface::FAMILY,
            0x007f_7a70,
            crate::interface::run_007f7770::fn_007f7a70(e, crate::word_as(block))
        )
        .into_ret()
        .ptr()
    });
    e.set(this, InterfaceManager::pPipboy, pipboy.addr());
    let pipboy = e.get(this, InterfaceManager::pPipboy);
    e.vcall(pipboy, 0x24, &args![]);
}

/// The byte a setting holder keeps (`00408d60` returns its address).
fn setting_flag(e: &mut Engine, holder: u32) -> bool {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    e.mem.u8(at) != 0
}

/// Waits for the rendering system's stage 1 (`(1, 0x17)`).
fn wait_rendering_stage(e: &mut Engine) {
    let system = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3130,
        crate::shader::tasks::wait_thread_stage(
            e,
            crate::word_as(system),
            crate::word_as(1u32),
            crate::word_as(0x17u32)
        )
    );
}

/// Accumulates the menu scene `scene` into the culling process, with the
/// manager's accumulator (`+0x8c`).
fn accumulate_menus(e: &mut Engine, this: Ptr<InterfaceManager>, scene: u32, culling: u32) {
    let accumulator = ni_pointer_get(e, this.addr() + 0x8c);
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(
            e,
            crate::word_as(culling),
            crate::word_as(accumulator)
        )
    );
    let camera = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(scene))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_bee0,
        crate::shader::shader_util::accumulate_scene(
            e,
            crate::word_as(camera),
            crate::word_as(scene),
            crate::word_as(culling)
        )
    );
}

/// Finishes the accumulation and detaches the accumulator.
fn finish_menus(e: &mut Engine, this: Ptr<InterfaceManager>, scene: u32, culling: u32) {
    let accumulator = ni_pointer_get(e, this.addr() + 0x8c);
    let camera = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(scene))
    )
    .into_ret()
    .u32();
    engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(accumulator)); words camera, accumulator ; unused 0u32);
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(e, crate::word_as(culling), crate::word_as(0u32))
    );
}

/// Shows a menu's image node when it is hidden; returns the menu when it
/// did (so it can be hidden again), else null.
fn show_hidden_menu(e: &mut Engine, menu: u32) -> u32 {
    if menu != 0
        && typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(menu))
        )
        .into_ret()
        .u32()
            != 0
    {
        let image = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(menu))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(image))
        )
        .into_ret()
        .bool()
        {
            let image = typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(menu))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(image), crate::word_as(1u32))
            );
            return menu;
        }
    }
    0
}

/// Hides the menu that [`show_hidden_menu`] showed, if its node is still
/// flagged.
fn hide_shown_menu(e: &mut Engine, menu: u32) {
    if menu != 0
        && typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(menu))
        )
        .into_ret()
        .u32()
            != 0
    {
        let image = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(menu))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(image))
        )
        .into_ret()
        .bool()
        {
            let image = typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(menu))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(image), crate::word_as(0u32))
            );
        }
    }
}

// Typed from 007134d0
/// Accumulates the menu scene graph into the culling process `culling`
/// (pushed on the process's stack for the duration) according to the three
/// settings at `011d8ba0` (A), `011db2cc` (B) and `011d8ab0`. A and B both
/// set: the scene graph is prepared (`00713c70` and the menu elements
/// isolated, unless the click runs multithreaded, which waits for the
/// rendering stage instead), the menus `0x421`, `0x40c` and `0x41f` are
/// shown while it accumulates, and the renderer's viewport is reset when it
/// is its own. Only one of them: the elements are isolated and accumulated
/// in the one or two passes that setting needs. Neither: a plain pass.
/// `_unused_1` is the second word the callers push.
pub fn fn_007134d0(e: &mut Engine, this: Ptr<InterfaceManager>, culling: u32, _unused_1: u32) {
    typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(culling),
            crate::word_as(1u32)
        )
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    let multithreaded = |e: &mut Engine| e.get(this, InterfaceManager::bClickMultithreaded) != 0;
    if setting_flag(e, SETTING_HOLDER_011D8BA0) && setting_flag(e, SETTING_HOLDER_011DB2CC) {
        let scene = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if multithreaded(e) {
            wait_rendering_stage(e);
        } else {
            if !e.call(MENU_MODE_IS_NOT_ONE, &args![this]).bool()
                && !e.call(IS_IN_GAME_LOADING_MENU_OPEN, &args![]).bool()
            {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_3c70,
                    crate::interface::operations::interfacemanager_update_get_setting_value(
                        e,
                        crate::word_as(this)
                    )
                );
            }
            if e.call(MENU_PREDICATE_007079F0, &args![this]).bool()
                && !e.call(IS_IN_GAME_LOADING_MENU_OPEN, &args![]).bool()
            {
                e.call(ISOLATE_MENU_ELEMENTS, &args![0u32, 0u32]);
            }
        }
        let first = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x421u32))
        )
        .into_ret()
        .u32();
        let second = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x40cu32))
        )
        .into_ret()
        .u32();
        let third = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x41fu32))
        )
        .into_ret()
        .u32();
        let first = show_hidden_menu(e, first);
        let second = show_hidden_menu(e, second);
        let third = show_hidden_menu(e, third);
        if !multithreaded(e) {
            accumulate_menus(e, this, scene, culling);
            let system = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_a970,
                crate::cell_refs::fields::teswater_return_constant_2(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::shader::FAMILY,
                0x00ba_30f0,
                crate::shader::tasks::set_thread_stage(
                    e,
                    crate::word_as(system),
                    crate::word_as(0u32),
                    crate::word_as(0x17u32)
                )
            );
            wait_rendering_stage(e);
        }
        let renderer_a = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        )
        .into_ret()
        .u32();
        let renderer_b = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        )
        .into_ret()
        .u32();
        let slot_c8 = e.vcall(renderer_b, 0xc8, &args![]).u32();
        let slot_cc = e.vcall(renderer_a, 0xcc, &args![]).u32();
        if slot_cc == slot_c8 {
            let camera = typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(scene))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0071_2e60,
                crate::scene::frame::set_viewport(
                    e,
                    crate::word_as(camera),
                    crate::word_as(VIEWPORT_RECT)
                )
            );
        }
        finish_menus(e, this, scene, culling);
        hide_shown_menu(e, first);
        hide_shown_menu(e, second);
        hide_shown_menu(e, third);
        if e.call(MENU_PREDICATE_007079F0, &args![this]).bool()
            && !e.call(IS_IN_GAME_LOADING_MENU_OPEN, &args![]).bool()
        {
            e.call(RESTORE_MENU_ELEMENTS, &args![]);
        }
        if setting_flag(e, SETTING_HOLDER_011D8AB0) {
            e.call(ISOLATE_MENU_ELEMENTS, &args![1u32, 0u32]);
            let scene = typed_call!(
                crate::ai_queries::FAMILY,
                0x007f_a950,
                crate::ai_queries::queries::held_package(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            accumulate_menus(e, this, scene, culling);
            finish_menus(e, this, scene, culling);
            e.call(RESTORE_MENU_ELEMENTS, &args![]);
        }
    } else if !setting_flag(e, SETTING_HOLDER_011D8BA0) && !setting_flag(e, SETTING_HOLDER_011DB2CC)
    {
        // Neither setting: one plain pass.
        if multithreaded(e) {
            wait_rendering_stage(e);
        }
        e.call(RESTORE_MENU_ELEMENTS, &args![]);
        let scene = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if !multithreaded(e) {
            accumulate_menus(e, this, scene, culling);
        }
        finish_menus(e, this, scene, culling);
    } else if !setting_flag(e, SETTING_HOLDER_011D8BA0) {
        // Only B: the isolated pass, then the rest.
        if multithreaded(e) {
            wait_rendering_stage(e);
        }
        e.call(ISOLATE_MENU_ELEMENTS, &args![1u32, 0u32]);
        let scene = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let camera = typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(scene))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::draw::FAMILY,
            0x004e_9bb0,
            crate::draw::packet::hand_camera(e, crate::word_as(renderer), crate::word_as(camera))
        );
        if !multithreaded(e) {
            accumulate_menus(e, this, scene, culling);
        }
        finish_menus(e, this, scene, culling);
        e.call(RESTORE_MENU_ELEMENTS, &args![]);
        e.call(ISOLATE_MENU_ELEMENTS, &args![0u32, 0u32]);
        let scene = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let camera = typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(scene))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::draw::FAMILY,
            0x004e_9bb0,
            crate::draw::packet::hand_camera(e, crate::word_as(renderer), crate::word_as(camera))
        );
        accumulate_menus(e, this, scene, culling);
        finish_menus(e, this, scene, culling);
        e.call(RESTORE_MENU_ELEMENTS, &args![]);
    } else if !setting_flag(e, SETTING_HOLDER_011DB2CC) {
        // Only A: elements isolated with both flags; the viewport is
        // reset when the renderer has no target of its own.
        if multithreaded(e) {
            wait_rendering_stage(e);
        }
        e.call(ISOLATE_MENU_ELEMENTS, &args![1u32, 1u32]);
        let scene = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let camera = typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(scene))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::draw::FAMILY,
            0x004e_9bb0,
            crate::draw::packet::hand_camera(e, crate::word_as(renderer), crate::word_as(camera))
        );
        if !multithreaded(e) {
            accumulate_menus(e, this, scene, culling);
        }
        let current = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        )
        .into_ret()
        .u32();
        if e.vcall(current, 0xcc, &args![]).u32() == 0 {
            let camera = typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(scene))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0071_2e60,
                crate::scene::frame::set_viewport(
                    e,
                    crate::word_as(camera),
                    crate::word_as(VIEWPORT_RECT)
                )
            );
        }
        finish_menus(e, this, scene, culling);
        e.call(RESTORE_MENU_ELEMENTS, &args![]);
    } else if multithreaded(e) {
        // Both settings set cannot reach here (the first branch took it).
        wait_rendering_stage(e);
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00c4_f2d0,
        crate::culling::bscullingprocess::fn_00c4f2d0(e, crate::word_as(culling))
    );
}

/// The renderer's device (`004dc020`, a COM object: its methods take the
/// device again as their first argument word).
fn render_device(e: &mut Engine) -> u32 {
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c020,
        crate::cell_refs::fields::renderer_read_u32_at_288(e, crate::word_as(renderer))
    )
    .addr()
}

/// Sets the device viewport from the rectangle at [`VIEWPORT_RECT`], scaled
/// to the size of the renderer's target (slot `0xd4` of the renderer):
/// `x = width * left`, `width * (right - left)`, `y = height * bottom`,
/// `height * (top - bottom)`, depth `0` to `1`.
fn set_viewport_from_rect(e: &mut Engine) {
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    let target = e.vcall(renderer, 0xd4, &args![]).u32();
    let width = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, target));
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    let target = e.vcall(renderer, 0xd4, &args![]).u32();
    let height = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
    let rect: Vec<f64> = (0..4)
        .map(|i| e.global::<f32>(VIEWPORT_RECT + 4 * i) as f64)
        .collect();
    let truncate = |value: f64| value.trunc() as i64 as i32;
    let x = truncate(width as f64 * rect[0]);
    let across = truncate((rect[1] - rect[0]) * width as f64);
    let y = truncate(height as f64 * rect[3]);
    let down = truncate((rect[2] - rect[3]) * height as f64);
    e.with_stack(0x18, |e, viewport| {
        let at = viewport.addr();
        e.mem.set_i32(at, x);
        e.mem.set_i32(at + 4, y);
        e.mem.set_i32(at + 8, across);
        e.mem.set_i32(at + 0xc, down);
        e.mem.set_f32(at + 0x10, 0.0);
        e.mem.set_f32(at + 0x14, 1.0);
        let device = render_device(e);
        e.vcall(device, 0xbc, &args![viewport]);
    });
}

/// Clears the two rectangles the render pass starts with: the renderer's
/// current clear rectangle is saved (slot `0xb4`), its colour set (slot
/// `0xac`), two strips are filled through [`fn_007148c0`] and the saved
/// rectangle is restored.
fn clear_menu_strips(e: &mut Engine) {
    e.with_stack(0x10, |e, saved| {
        e.with_stack(0x10, |e, strip| {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(saved),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32)
                )
            );
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            )
            .into_ret()
            .u32();
            e.vcall(renderer, 0xb4, &args![saved]);
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            )
            .into_ret()
            .u32();
            e.vcall(renderer, 0xac, &args![CLEAR_COLOR]);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(strip),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32)
                )
            );
            let top: f32 = e.global(CLEAR_RECT_ONE_TOP);
            for (i, v) in [0.0f32, top, 1.0, 0.0].iter().enumerate() {
                e.mem.set_f32(strip.addr() + 4 * i as u32, *v);
            }
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x0071_48c0,
                crate::interface::methods::interfacemanager_invoke_object_is_kind(
                    e,
                    crate::word_as(Ptr::<()>::new(renderer)),
                    crate::word_as(strip.addr()),
                    crate::word_as(1u32)
                )
            );
            let left: f32 = e.global(CLEAR_RECT_TWO_LEFT);
            for (i, v) in [left, 1.0f32, 1.0, 0.0].iter().enumerate() {
                e.mem.set_f32(strip.addr() + 4 * i as u32, *v);
            }
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x0071_48c0,
                crate::interface::methods::interfacemanager_invoke_object_is_kind(
                    e,
                    crate::word_as(Ptr::<()>::new(renderer)),
                    crate::word_as(strip.addr()),
                    crate::word_as(1u32)
                )
            );
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            )
            .into_ret()
            .u32();
            e.vcall(renderer, 0xac, &args![saved]);
        });
    });
}

/// Resets the device after the menus rendered: viewport to the render
/// target's size (the target is the renderer's slot `0xcc` or `0xc8`), the
/// render states and the sampler / texture bindings, then the 18
/// render-state counters ([`fn_00714a40`] ... `00714c40`) and the renderer
/// state object's saved values (slots `0xb0`/`0xb8`, `0x90`/`0x98`,
/// `0x80`/`0x88`).
fn reset_render_pass(e: &mut Engine) {
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    let mut target = e.vcall(renderer, 0xcc, &args![]).u32();
    if target == 0 {
        let renderer = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        )
        .into_ret()
        .u32();
        target = e.vcall(renderer, 0xc8, &args![]).u32();
    }
    let width = e.vcall(target, 0x8c, &args![0u32]).u32();
    let height = e.vcall(target, 0x90, &args![0u32]).u32();
    e.with_stack(0x1c, |e, region| {
        let at = region.addr();
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, width);
        e.mem.set_u32(at + 0xc, height);
        e.mem.set_f32(at + 0x10, 0.0);
        e.mem.set_f32(at + 0x14, 1.0);
        let device = render_device(e);
        e.vcall(device, 0xbc, &args![region]);
        e.with_stack(4, |e, saved| {
            e.mem.set_u32(saved.addr(), 0);
            let device = render_device(e);
            e.vcall(device, 0x160, &args![saved]);
            let device = render_device(e);
            e.vcall(device, 0xe4, &args![0x1bu32, 0u32]);
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            )
            .into_ret()
            .u32();
            let state = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_caf0,
                crate::cell_refs::fields::teswater_read_u32_at_8b8(e, crate::word_as(renderer))
            )
            .into_ret()
            .u32();
            e.vcall(state, 0x8c, &args![0u32, 0u32]);
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            )
            .into_ret()
            .u32();
            let state = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_caf0,
                crate::cell_refs::fields::teswater_read_u32_at_8b8(e, crate::word_as(renderer))
            )
            .into_ret()
            .u32();
            e.vcall(state, 0x7c, &args![0u32, 0u32]);
            let device = render_device(e);
            e.vcall(device, 0x1ac, &args![0u32]);
            let device = render_device(e);
            e.vcall(device, 0x170, &args![0u32]);
            let device = render_device(e);
            let value = e.mem.u32(saved.addr());
            e.vcall(device, 0x15c, &args![value]);
        });
    });
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4a40,
        crate::draw::group_c::release_z_enable(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4a60,
        crate::draw::group_c::release_z_write(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4a80,
        crate::draw::group_c::release_z_function(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4aa0,
        crate::draw::group_c::release_alpha_test(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4ac0,
        crate::draw::group_c::release_alpha_function(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4ae0,
        crate::draw::group_c::release_alpha_blend(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4b00,
        crate::draw::group_c::release_blend(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_ced0,
        crate::draw::group_c::release_color_write(e, crate::word_as(0u32))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_cb40,
        crate::draw::group_c::release_stencil(e, crate::word_as(0u32))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4b20,
        crate::draw::group_c::release_stencil_operations(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4b50,
        crate::draw::group_c::release_stencil_function(e, crate::word_as(0))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4b80,
        crate::draw::group_c::release_stencil_write_mask(e, crate::word_as(0))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_4bb0,
        crate::interface::components::interfacemanager_update_render_state(e, crate::word_as(0u32))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_4bd0,
        crate::interface::components::interfacemanager_set_render_counter(e, crate::word_as(0u32))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_b510,
        crate::draw::group_c::release_clip_planes(e, crate::word_as(0u32))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4bf0,
        crate::draw::group_c::release_depth_bias(e, crate::word_as(0))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_4c20,
        crate::interface::components::interfacemanager_update_render_state_2(
            e,
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_4c40,
        crate::interface::components::interfacemanager_update_render_state_3(
            e,
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_b730,
        crate::shader::render_targets::switch_mode(e)
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    let state = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_caf0,
        crate::cell_refs::fields::teswater_read_u32_at_8b8(e, crate::word_as(renderer))
    )
    .into_ret()
    .u32();
    for (get, set) in [(0xb0u32, 0xb8u32), (0x90, 0x98), (0x80, 0x88)] {
        let value = e.vcall(state, get, &args![]).u32();
        e.vcall(state, set, &args![value]);
    }
}

// Typed from 00713fb0
/// Renders the menus. When the render pass is active it sets the device
/// viewport from the custom rectangle (if enabled), the pass mode `(7, 0)`,
/// clears the menu strips (if the renderer's clear is enabled) and gives the
/// scene graph's camera the custom viewport rectangle. Then, guarded and
/// only when the interface scene graph exists, it builds a culling process
/// from the scene graph, flushes the worker object when its byte at `+0x1b0`
/// is set ([`fn_00714a00`]) and waits on it ([`fn_00714960`]), accumulates
/// the menus ([`fn_007134d0`]; the flag computed for its second word, which
/// it does not read, is the setting at `011db2cc` together with the mode
/// word `2` or a pipboy / rendered menu that is topmost) and, when the pass
/// was active, resets the device ([`reset_render_pass`]). Finally it
/// releases the worker object's semaphore ([`fn_00714900`]). `_unused_1`
/// and `_unused_2` are the two words the callers push.
///
/// Port-added: the whole draw (the viewport, the menu strips' clears, the menus' scenes, the
/// device's reset) is one native section of the interface when the run asks for them
/// (`NV_NATIVE_DRAW`; `engine_core::native_draw::pass`): the HUD and the tile menus in a frame
/// (`Interface::Click` `007028b0` from the main loop), the loading screen's (`ShowChanges`, and the
/// loading menu's thread `0078d490` while main loads) and the start menu's.
pub fn fn_00713fb0(e: &mut Engine, this: Ptr<InterfaceManager>, _unused_1: u32, _unused_2: u32) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Interface, |e| {
        render_menus_in(e, this)
    });
}

/// [`fn_00713fb0`]'s draw.
fn render_menus_in(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    let mut pass_active = false;
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_9510,
        crate::cell_refs::methods::teswater_test_render_global_object(e)
    )
    .into_ret()
    .bool()
    {
        if e.global::<u8>(VIEWPORT_RECT_ENABLED) != 0 {
            set_viewport_from_rect(e);
        }
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_b890,
            crate::shader::render_targets::begin_group(
                e,
                crate::word_as(7u32),
                crate::word_as(0u32)
            )
        );
        pass_active = true;
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_e080,
            crate::cell_refs::methods::renderer_read_global_eyefinity_flag(e)
        )
        .into_ret()
        .bool()
        {
            clear_menu_strips(e);
        }
        if e.global::<u8>(VIEWPORT_RECT_ENABLED) != 0 {
            let scene = typed_call!(
                crate::ai_queries::FAMILY,
                0x007f_a950,
                crate::ai_queries::queries::held_package(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let camera = typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(scene))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0071_2e60,
                crate::scene::frame::set_viewport(
                    e,
                    crate::word_as(camera),
                    crate::word_as(VIEWPORT_RECT)
                )
            );
        }
    }
    with_scope_guard(e, 0x1069, |e| {
        let scene = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if scene == 0 {
            return;
        }
        let source = typed_call!(
            crate::ai::FAMILY,
            0x008d_80e0,
            crate::ai::operations::dialogue_package_get_target_of_conversation(
                e,
                crate::word_as(scene)
            )
        )
        .addr();
        let word = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
        e.with_stack(0xc8, |e, culling| {
            typed_call!(crate::cell_refs::FAMILY, 0x004a_0eb0, crate::cell_refs::lifecycle::ni_pointer_construct(e, crate::word_as(culling), crate::word_as(word)));
            e.with_stack(4, |e, holder| {
                let node = typed_call!(crate::scene::FAMILY, 0x0055_85e0, crate::scene::frame::held_at_8(e, crate::word_as(renderer))).into_ret().u32();
                typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(holder), crate::word_as(node)));
                if typed_call!(crate::magic::FAMILY, 0x0068_3a60, crate::magic::fields::bstempeffectgeometrydecal_read_global_u32(e)).into_ret().u32() != 0 {
                    if engine_core::typed_call!(crate::interface::FAMILY, 0x0071_4a00, crate::interface::methods::interfacemanager_read_global_worker_object(e)) {
                        typed_call!(crate::geometry::FAMILY, 0x00a8_1a80, crate::geometry::nimain_lifecycle::flush_interface_object(e));
                    }
                    typed_call!(crate::interface::FAMILY, 0x0071_4960, crate::interface::operations::interfacemanager_query_worker_object(e, crate::word_as(0xffff_ffffu32)));
                }
                let topmost = setting_flag(e, SETTING_HOLDER_011DB2CC)
                    && (e.get(this, InterfaceManager::field_4bc) == 2
                        || ((typed_call!(crate::interface::FAMILY, 0x0071_78a0, crate::interface::interface_manager_p2::interface_manager_is_in_pipboy_menu(e)).into_ret().bool()
                            || e.get(this, InterfaceManager::bIsInRenderedMenu) != 0)
                            && typed_call!(crate::interface::FAMILY, 0x0071_7990, crate::interface::operations::interface_manager_is_current_rendered_menu_topmost(e)).into_ret().bool()));
                typed_call!(crate::interface::FAMILY, 0x0071_34d0, crate::interface::interface_manager::fn_007134d0(e, crate::word_as(this), crate::word_as(culling.addr()), crate::word_as(topmost as u32)));
                if pass_active {
                    reset_render_pass(e);
                }
                if typed_call!(crate::magic::FAMILY, 0x0068_3a60, crate::magic::fields::bstempeffectgeometrydecal_read_global_u32(e)).into_ret().u32() != 0 {
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_4900, crate::interface::operations::interfacemanager_read_global(e));
                }
                typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(holder)));
            });
            typed_call!(crate::scene::FAMILY, 0x004a_0f60, crate::scene::frame::culling_process_destruct(e, crate::word_as(culling)));
        });
    });
}
/// `Interface::CloseLoadingMenu` (Xbox PDB, `cdecl`) and
/// `Interface::HideMenus` (Xbox PDB, `cdecl`).
const CLOSE_LOADING_MENU: u32 = 0x0070_5e30;
const HIDE_MENUS: u32 = 0x0070_3610;
/// The class number of the loading menu.
const LOADING_MENU_CLASS: u32 = 0x3ef;
/// The class number of the console in the menu stack.
const CONSOLE_STACK_ENTRY: u32 = 3;
/// `() -> object`: the word at `011f91ac`, the object the menu stack tells
/// when its first or second entry is set, and `(object, byte)`, the call
/// that tells it.
const STACK_NOTIFY_OWNER_GET: u32 = 0x004e_3270;
const STACK_NOTIFY: u32 = 0x0071_23a0;
/// The text `AddToEnterStack` logs when the stack is full.
const STACK_FULL_MESSAGE: u32 = 0x0106_f2f0;
/// The renderer's width and height getters (`int` in `EAX`).
const RENDER_TARGET_WIDTH: u32 = 0x004d_c1f0;
const RENDER_TARGET_HEIGHT: u32 = 0x004d_c200;
/// `1280.0` and `960.0` as `float`s, the same as `double`s: the base
/// resolution of the interface.
const BASE_WIDTH_FLOAT: u32 = 0x0106_ec38;
const BASE_HEIGHT_FLOAT: u32 = 0x0106_f2dc;
const BASE_WIDTH_DOUBLE: u32 = 0x0106_e960;
const BASE_HEIGHT_DOUBLE: u32 = 0x0106_e7f8;
/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `3.0` (`double`), the offset added to the cursor position.
const CURSOR_X_OFFSET: u32 = 0x0102_1928;
/// The `NiPoint3` static the cursor code remembers the last position in,
/// and the guard byte word that tells whether its constructor has run.
const LAST_CURSOR_POINT: u32 = 0x011d_8c7c;
const LAST_CURSOR_POINT_GUARD: u32 = 0x011d_8c88;
/// Whether two points differ (`!(a == b)`, `004390c0` underneath):
/// `(point, other) -> bool`.
const POINT_NOT_EQUAL: u32 = 0x0043_9090;
/// The byte at `+0xc` of the manager (`cMenuMode`), read through a getter.
const MENU_MODE_BYTE_GETTER: u32 = 0x0042_4940;
/// `Tile::GetValue`-style lookup that returns the entry of a trait (or 0);
/// the entry's `float` at `+8` is read through `00488d50`.
const TILE_GET_TRAIT_ENTRY: u32 = 0x00a0_0f30;
const TRAIT_ENTRY_VALUE: u32 = 0x0048_8d50;
/// The second repeat delay holder (`REPEAT_DELAY_HOLDER_FIRST` is the first).
const REPEAT_DELAY_HOLDER_NEXT: u32 = 0x011d_8b88;
/// The string (`01020770`) the shown copy of an empty text falls back to.
const DISPLAY_FALLBACK_STRING: u32 = 0x0102_0770;
/// `BSStringT::GetLength` (the length, computed when not cached), `strcpy`
/// (`cdecl(dest, source)`) and `BSStringT::Set` (`(this, text)`).
const STRING_LENGTH: u32 = 0x0040_48e0;
const TEXT_COPY: u32 = 0x0040_46f0;
const STRING_SET: u32 = 0x0043_8390;
/// `(text_entry, text) -> bool`: whether the edited text may grow to that
/// text (`fn_00717230`, in another part of this unit).
const TEXT_ENTRY_ACCEPTS_TEXT: u32 = 0x0071_7230;

/// The word `index` of the menu stack (`iEnterStack`, ten words).
fn enter_stack_word(e: &Engine, this: Ptr<InterfaceManager>, index: u32) -> u32 {
    e.mem.u32(this.addr() + 0x114 + 4 * index)
}

fn set_enter_stack_word(e: &mut Engine, this: Ptr<InterfaceManager>, index: u32, value: u32) {
    e.mem.set_u32(this.addr() + 0x114 + 4 * index, value);
}

/// Index of the first empty word of the menu stack among the first
/// `limit`, or `limit`.
fn first_empty_enter_stack_word(e: &Engine, this: Ptr<InterfaceManager>, limit: u32) -> u32 {
    let mut index = 0;
    while index < limit && enter_stack_word(e, this, index) != 0 {
        index += 1;
    }
    index
}

/// Tells the object at `011f91ac` (when there is one) about the stack:
/// `007123a0(owner, 1)`; the caller has already checked the owner exists.
fn notify_stack_owner(e: &mut Engine, flag: u32) {
    let owner = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_23a0,
        crate::interface::unplaced_a_012::entry15_set_flag(
            e,
            crate::word_as(owner),
            crate::word_as(flag)
        )
    );
}

// Typed from 00714c60
/// `InterfaceManager::EmergencyCloseAllMenusAndBreakStuff` (Xbox PDB): walks
/// the menu stack from its last word to its first; every entry is closed
/// (the console is hidden, the loading menu is closed through its own call,
/// any other menu gets its virtual destructor with flag 1) and cleared. Then
/// the menus are hidden, `cMenuMode` becomes 4 and the byte at `0119f348`
/// is set.
pub fn interface_manager_emergency_close_all_menus_and_break_stuff(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
) {
    for index in (0..10u32).rev() {
        let class = enter_stack_word(e, this, index);
        if class == 0 {
            continue;
        }
        let tile = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
        )
        .into_ret()
        .u32();
        if tile == 0 {
            if class == CONSOLE_STACK_ENTRY
                && typed_call!(
                    crate::interface::FAMILY,
                    0x0071_b160,
                    crate::interface::menu_console::menu_console_instance(e, crate::word_as(0u32))
                )
                .addr()
                    != 0
            {
                let console = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_b160,
                    crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
                )
                .addr();
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_d580,
                    crate::interface::menu_console::menu_console_toggle_visible(
                        e,
                        crate::word_as(console)
                    )
                );
            }
        } else {
            let menu = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
            )
            .addr();
            if menu != 0 {
                let loading = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9030,
                    crate::dispatch::tile_graph::get_menu_by_class(
                        e,
                        crate::word_as(LOADING_MENU_CLASS)
                    )
                )
                .into_ret()
                .u32();
                if tile == loading {
                    e.call(CLOSE_LOADING_MENU, &args![]);
                } else {
                    delete_virtual(e, menu);
                }
            }
        }
        set_enter_stack_word(e, this, index, 0);
    }
    e.call(HIDE_MENUS, &args![]);
    e.set(this, InterfaceManager::cMenuMode, 4);
    e.set_global(START_MENU_ALLOWED, 1u8);
}

// Typed from 00714d90
/// `InterfaceManager::AddToEnterStack` (Xbox PDB): puts a menu class on the
/// menu stack and returns the slot it went to (`-1` when the stack is
/// full). Class 3 (the console) goes first and pushes the others down by
/// one, logging when the last of the nine words is lost; any other class
/// goes in the first free word. When the stack gets its first entry the mode
/// becomes 3, and the object at `011f91ac` is told (except for the class
/// `0x3e9` as the first entry); it is told too when the class `0x3e9`
/// becomes the first of two.
pub fn interface_manager_add_to_enter_stack(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    class: i32,
) -> i32 {
    if class == CONSOLE_STACK_ENTRY as i32 {
        let mut carried = enter_stack_word(e, this, 0);
        set_enter_stack_word(e, this, 0, CONSOLE_STACK_ENTRY);
        let mut index = 1;
        while index < 9 {
            let displaced = enter_stack_word(e, this, index);
            set_enter_stack_word(e, this, index, carried);
            carried = displaced;
            if displaced == 0 {
                break;
            }
            index += 1;
        }
        if index == 9 {
            e.call(LOG_WARNING, &args![STACK_FULL_MESSAGE]);
        }
        if index == 1 {
            e.set(this, InterfaceManager::cMenuMode, 3);
            if typed_call!(
                crate::game_update::FAMILY,
                0x004e_3270,
                crate::game_update::image_space::image_space_manager(e)
            )
            .into_ret()
            .u32()
                != 0
            {
                notify_stack_owner(e, 1);
            }
        }
        return index as i32;
    }
    let index = first_empty_enter_stack_word(e, this, 10);
    if index >= 10 {
        return -1;
    }
    set_enter_stack_word(e, this, index, class as u32);
    if index == 0 {
        e.set(this, InterfaceManager::cMenuMode, 3);
        if class != 0x3e9
            && typed_call!(
                crate::game_update::FAMILY,
                0x004e_3270,
                crate::game_update::image_space::image_space_manager(e)
            )
            .into_ret()
            .u32()
                != 0
        {
            notify_stack_owner(e, 1);
        }
    } else if index == 1
        && enter_stack_word(e, this, 0) == 0x3e9
        && typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        )
        .into_ret()
        .u32()
            != 0
    {
        notify_stack_owner(e, 1);
    }
    index as i32
}

// Typed from 00714f00
/// `InterfaceManager::GetEnterStackTop` (Xbox PDB): the last used word of
/// the menu stack (0 when it is empty; the last word when it is full).
pub fn interface_manager_get_enter_stack_top(e: &mut Engine, this: Ptr<InterfaceManager>) -> u32 {
    let index = first_empty_enter_stack_word(e, this, 10);
    if index < 10 {
        if index == 0 {
            0
        } else {
            e.mem.u32(this.addr() + 0x110 + 4 * index)
        }
    } else {
        e.mem.u32(this.addr() + 0x138)
    }
}

// Typed from 00714f90
/// Whether `class` is one of the ten words of the menu stack.
pub fn fn_00714f90(e: &mut Engine, this: Ptr<InterfaceManager>, class: i32) -> bool {
    (0..10u32).any(|index| {
        e.inline_helper()
            .call(0x0071_4f70, &engine_core::args![this, index])
            .u32()
            == class as u32
    })
}

// Typed from 00714fd0
/// `InterfaceManager::PopFromEnterStack` (Xbox PDB): takes a menu class off
/// the menu stack. Returns `-1` when the stack is empty or (without
/// `force`) the class is not on it, `-2` when (without `force`) it is on it
/// below an entry of class `0x3e9` or lower and is not the console. The
/// stack closes up over every word equal to `class`. Afterwards: a console
/// left alone on the stack is hidden and popped as well; an empty stack hides
/// the menus when the class was 1, sets `cMenuMode` to 4 and tells the object
/// at `011f91ac` (flag: the class is not `0x3e9`) and returns 0; otherwise the
/// object is told when `0x3e9` is the only entry, and the word under the
/// last used one is returned.
pub fn interface_manager_pop_from_enter_stack(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    class: i32,
    force: u8,
) -> i32 {
    if enter_stack_word(e, this, 0) == 0 {
        return -1;
    }
    let class_word = class as u32;
    if force == 0 {
        let mut found = false;
        let mut index = 0;
        while index < 10 && (!found || (enter_stack_word(e, this, index) as i32) <= 0x3e9) {
            if enter_stack_word(e, this, index) == class_word {
                found = true;
            }
            index += 1;
        }
        if found && index < 10 && class != CONSOLE_STACK_ENTRY as i32 {
            return -2;
        }
        if !found {
            return -1;
        }
    }
    let mut source = 0;
    let mut index = 0;
    while index < 10 {
        if enter_stack_word(e, this, index) == class_word {
            source += 1;
        }
        let word = enter_stack_word(e, this, source);
        set_enter_stack_word(e, this, index, word);
        if word == 0 {
            break;
        }
        index += 1;
        source += 1;
    }
    if enter_stack_word(e, this, 0) == CONSOLE_STACK_ENTRY && enter_stack_word(e, this, 1) == 0 {
        if typed_call!(
            crate::interface::FAMILY,
            0x0071_b160,
            crate::interface::menu_console::menu_console_instance(e, crate::word_as(0u32))
        )
        .addr()
            != 0
        {
            let console = typed_call!(
                crate::interface::FAMILY,
                0x0071_b160,
                crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
            )
            .addr();
            typed_call!(
                crate::interface::FAMILY,
                0x0071_d580,
                crate::interface::menu_console::menu_console_toggle_visible(
                    e,
                    crate::word_as(console)
                )
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0071_4fd0,
            crate::interface::interface_manager::interface_manager_pop_from_enter_stack(
                e,
                crate::word_as(this),
                crate::word_as(CONSOLE_STACK_ENTRY as i32),
                crate::word_as(0)
            )
        )
        .into_ret()
        .i32()
    } else if index < 1 {
        if class == 1 {
            e.call(HIDE_MENUS, &args![]);
        }
        e.set(this, InterfaceManager::cMenuMode, 4);
        notify_stack_owner(e, (class != 0x3e9) as u32);
        0
    } else {
        if index == 1 && enter_stack_word(e, this, 0) == 0x3e9 {
            notify_stack_owner(e, 1);
        }
        e.mem.u32(this.addr() + 0x110 + 4 * index) as i32
    }
}

// Typed from 007151b0
/// Puts the cursor at the fraction `(x_fraction, z_fraction)` of the
/// screen: the cursor node's position (kept at `+0x2c`, `+0x34`) becomes
/// `(width * x - width / 2, height / 2 - z * height)` in interface units, the
/// node is moved and updated, and the position in desktop units is worked
/// out. When it changed, it is kept in the static point at `011d8c7c`, the
/// tilt of the cursor sets its middle component, and the real position goes
/// to `+0x38 .. +0x40`; with the mouse shown the motion flag is set, and in
/// menu mode 2 the cursor node is shown and the cursor tile's trait `0xfa3`
/// is set. When the real position still differs from the stored one it is
/// scaled again the way `Idle` does. The first call constructs the static
/// point.
pub fn fn_007151b0(e: &mut Engine, this: Ptr<InterfaceManager>, x_fraction: f32, z_fraction: f32) {
    if e.global::<u32>(LAST_CURSOR_POINT_GUARD) & 1 == 0 {
        let guard = e.global::<u32>(LAST_CURSOR_POINT_GUARD);
        e.set_global(LAST_CURSOR_POINT_GUARD, guard | 1);
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, LAST_CURSOR_POINT)
        );
    }
    let base = this.addr();
    let two: f64 = e.global(TWO);
    let cursor = e.get(this, InterfaceManager::pCursor);
    let node = typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
    )
    .into_ret()
    .u32();
    let translation = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
    )
    .addr();
    for word in 0..3 {
        let value = e.mem.u32(translation + 4 * word);
        e.mem.set_u32(base + 0x2c + 4 * word, value);
    }
    let width = typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    )
    .into_ret()
    .f32() as f64;
    let scaled_x = (x87_step(width) * x_fraction as f64).value();
    let width = typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    )
    .into_ret()
    .f32() as f64;
    e.mem.set_f32(base + 0x2c, (scaled_x - width / two) as f32);
    let height = typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    )
    .into_ret()
    .f32() as f64;
    let scaled_z = (x87_step(height) * -z_fraction as f64).value();
    let height = typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    )
    .into_ret()
    .f32() as f64;
    e.mem.set_f32(base + 0x34, (height / two + scaled_z) as f32);
    let cursor = e.get(this, InterfaceManager::pCursor);
    let node = typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(base + 0x2c))
    );
    e.with_stack(12, |e, update_data| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update_data),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let cursor = e.get(this, InterfaceManager::pCursor);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
        );
    });
    e.with_stack(12, |e, point| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let offset: f64 = e.global(CURSOR_X_OFFSET);
        let shifted_x = (x87_step(e.mem.f32(base + 0x2c) as f64) + offset).value();
        let desktop_width = e.call(GET_DESKTOP_WIDTH, &args![]).f64();
        let width = typed_call!(
            crate::interface::FAMILY,
            0x0071_5d40,
            crate::interface::interface_manager::interface_manager_get_screen_width(e)
        )
        .into_ret()
        .f32() as f64;
        let scaled = (desktop_width / width) * shifted_x;
        let desktop_width = e.call(GET_DESKTOP_WIDTH, &args![]).f64();
        e.mem.set_f32(
            point.addr(),
            (x87_step(desktop_width) / two + scaled).single(),
        );
        e.mem.set_f32(point.addr() + 4, 0.0);
        let desktop_height = e.call(GET_DESKTOP_HEIGHT, &args![]).f64();
        let half_height = (x87_step(desktop_height) / two).value();
        let z = e.mem.f32(base + 0x34) as f64;
        let desktop_height = e.call(GET_DESKTOP_HEIGHT, &args![]).f64();
        let height = typed_call!(
            crate::interface::FAMILY,
            0x0071_5da0,
            crate::interface::interface_manager::fn_00715da0(e)
        )
        .into_ret()
        .f32() as f64;
        e.mem.set_f32(
            point.addr() + 8,
            (x87_step(half_height) - (x87_step(desktop_height) / height) * z).single(),
        );
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9090,
            crate::cell_refs::operations::multi_bound_marker_data_differs(
                e,
                crate::word_as(point),
                crate::word_as(LAST_CURSOR_POINT)
            )
        )
        .into_ret()
        .bool()
        {
            for word in 0..3 {
                let value = e.mem.u32(point.addr() + 4 * word);
                e.mem.set_u32(LAST_CURSOR_POINT + 4 * word, value);
            }
            let cursor = e.get(this, InterfaceManager::pCursor);
            let tilt = tile_get_float(e, cursor, 0xfad);
            let tilt_scale: f64 = e.global(CURSOR_TILT_SCALE);
            e.mem.set_f32(point.addr() + 4, (tilt * tilt_scale) as f32);
            for word in 0..3 {
                let value = e.mem.u32(point.addr() + 4 * word);
                e.mem.set_u32(base + 0x38 + 4 * word, value);
            }
            if !typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            )
            .into_ret()
            .bool()
                || e.get(this, InterfaceManager::bShowMouse) != 0
            {
                e.set(this, InterfaceManager::bMouseInMotion, 1);
                if typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_4940,
                    crate::extra_data::classes::byte_at_c(e, crate::word_as(this))
                )
                .into_ret()
                .u8() as i8
                    == 2
                {
                    let cursor = e.get(this, InterfaceManager::pCursor);
                    let node = typed_call!(
                        crate::scene::FAMILY,
                        0x0056_c7f0,
                        crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0045_0f90,
                        crate::scene::trees::set_app_culled(
                            e,
                            crate::word_as(node),
                            crate::word_as(0u32)
                        )
                    );
                    let cursor = e.get(this, InterfaceManager::pCursor);
                    tile_set_int(e, cursor, 0xfa3, 1);
                }
            }
        }
        let new_x = e.mem.f32(point.addr());
        let new_z = e.mem.f32(point.addr() + 8);
        if e.mem.f32(base + 0x38) != new_x || e.mem.f32(base + 0x40) != new_z {
            e.set(this, InterfaceManager::bMouseInMotion, 1);
            let desktop_width = e.call(GET_DESKTOP_WIDTH, &args![]).f64();
            let width = typed_call!(
                crate::interface::FAMILY,
                0x0071_5d40,
                crate::interface::interface_manager::interface_manager_get_screen_width(e)
            )
            .into_ret()
            .f32() as f64;
            let scaled =
                ((x87_step(desktop_width) / width) * e.mem.f32(base + 0x38) as f64).value();
            let desktop_width = e.call(GET_DESKTOP_WIDTH, &args![]).f64();
            e.mem
                .set_f32(base + 0x38, (desktop_width / two + scaled) as f32);
            let cursor = e.get(this, InterfaceManager::pCursor);
            let tilt = tile_get_float(e, cursor, 0xfad);
            let tilt_scale: f64 = e.global(CURSOR_TILT_SCALE);
            e.mem.set_f32(base + 0x3c, (tilt * tilt_scale) as f32);
            let desktop_height = e.call(GET_DESKTOP_HEIGHT, &args![]).f64();
            let half_height = (x87_step(desktop_height) / two).value();
            let desktop_height = e.call(GET_DESKTOP_HEIGHT, &args![]).f64();
            let height = typed_call!(
                crate::interface::FAMILY,
                0x0071_5da0,
                crate::interface::interface_manager::fn_00715da0(e)
            )
            .into_ret()
            .f32() as f64;
            let z = e.mem.f32(base + 0x40) as f64;
            e.mem.set_f32(
                base + 0x40,
                (half_height - (desktop_height / height) * z) as f32,
            );
        }
    });
}

// Typed from 007154b0
/// Turns a key event of the interface into the code the text entries take:
/// `event` 2 is a key release (shift, alt and control clear their bits of
/// `iModifierKeys`, shift also `bShiftDown`; the key repeat is reset) and 1 a
/// key press. A press asks the controls for the character of the scan code
/// with the shift state; Escape (`0x1b`) yields 0 unless `00715770` says a
/// text entry is up; backspace, the arrows, home, end, delete, page up/down
/// and enter yield the codes `0x8000000x` (and the arrows, backspace and
/// delete start the key repeat); the modifier keys set their bits; any other
/// key yields the character. Any other event yields 0.
pub fn fn_007154b0(e: &mut Engine, this: Ptr<InterfaceManager>, event: i32, key: i32) -> u32 {
    let modifiers = |e: &mut Engine, keep: Option<u32>, set: u32| {
        let value = e.get(this, InterfaceManager::iModifierKeys);
        let value = match keep {
            Some(mask) => value & mask as i32,
            None => value | set as i32,
        };
        e.set(this, InterfaceManager::iModifierKeys, value);
    };
    if event == 2 {
        if key == 0x2a || key == 0x36 {
            modifiers(e, Some(0xfffb), 0);
            e.set(this, InterfaceManager::bShiftDown, 0);
        } else if key == 0x38 || key == 0xb8 {
            modifiers(e, Some(0xfffe), 0);
        } else if key == 0x1d || key == 0x9d {
            modifiers(e, Some(0xfffd), 0);
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0071_66f0,
            crate::interface::lifecycle::interfacemanager_update_fade_clock_read(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        return 0;
    }
    if event != 1 {
        return 0;
    }
    let shift = e.get(this, InterfaceManager::bShiftDown) as u32;
    let controls_owner = e.global::<u32>(CONTROLS_OWNER);
    let controls = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(controls_owner))
    )
    .into_ret()
    .u32();
    let character = typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_38a0,
        crate::dispatch::unplaced_b_g2::controls_translate_key_code(
            e,
            crate::word_as(controls),
            crate::word_as(key),
            crate::word_as(shift)
        )
    )
    .into_ret()
    .u32();
    if character == 0x1b
        && !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5770,
            crate::interface::methods::interfacemanager_xui_is_up(e)
        )
    {
        0
    } else if character == 8 {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_66f0,
            crate::interface::lifecycle::interfacemanager_update_fade_clock_read(
                e,
                crate::word_as(this),
                crate::word_as(0x8000_0000u32)
            )
        );
        0x8000_0000
    } else if character == 0x7c {
        0
    } else if character == 0xd {
        0x8000_0008
    } else if key == 0x2a || key == 0x36 {
        modifiers(e, None, 4);
        e.set(this, InterfaceManager::bShiftDown, 1);
        // The key itself is not a character (the code falls out here).
        0
    } else if key == 0x38 || key == 0xb8 {
        modifiers(e, None, 1);
        0
    } else if key == 0x1d || key == 0x9d {
        modifiers(e, None, 2);
        0
    } else if let Some(&(_, code, repeats)) = TEXT_ENTRY_KEYS.iter().find(|(k, _, _)| *k == key) {
        if repeats {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_66f0,
                crate::interface::lifecycle::interfacemanager_update_fade_clock_read(
                    e,
                    crate::word_as(this),
                    crate::word_as(code)
                )
            );
        }
        code
    } else {
        character
    }
}

/// The scan codes `fn_007154b0` turns into editing codes: arrows (`0xcb`
/// left, `0xcd` right, `0xc8` up, `0xd0` down; these start the key repeat),
/// home `0xc7`, end `0xcf`, page down `0xd1`, page up `0xc9` and delete
/// `0xd3` (which starts it too).
const TEXT_ENTRY_KEYS: [(i32, u32, bool); 9] = [
    (0xcb, 0x8000_0001, true),
    (0xcd, 0x8000_0002, true),
    (0xc8, 0x8000_0003, true),
    (0xd0, 0x8000_0004, true),
    (0xc7, 0x8000_0005, false),
    (0xcf, 0x8000_0006, false),
    (0xd1, 0x8000_000a, false),
    (0xc9, 0x8000_0009, false),
    (0xd3, 0x8000_0007, true),
];

/// Tells the menu of `tile` that the pointer or focus left it: the tile's
/// trait `0xfc3` is cleared and `DoLeave(menu, id, tile)` is called with the
/// menu of the tile and the id in its trait `0xfaa`.
fn leave_tile(e: &mut Engine, this: Ptr<InterfaceManager>, tile: u32) {
    tile_set_int(e, tile, 0xfc3, 0);
    let id = tile_menu_id(e, tile);
    let menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_7ef0,
        crate::interface::interface_manager_p2::interface_manager_do_leave(
            e,
            crate::word_as(this),
            crate::word_as(menu),
            crate::word_as(id as u32),
            crate::word_as(tile)
        )
    );
}

/// Counts a focus change of the tile `tile` when its trait `0xfd6` is
/// positive: `iLastXDefault` goes up by one and becomes that trait.
fn count_focus_change(e: &mut Engine, this: Ptr<InterfaceManager>, tile: u32) {
    let value = tile_get_float(e, tile, 0xfd6);
    if value > e.global::<f64>(ZERO_DOUBLE) {
        let count = e.get(this, InterfaceManager::iLastXDefault).wrapping_add(1);
        e.set(this, InterfaceManager::iLastXDefault, count);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(tile),
                crate::word_as(0xfd6),
                crate::word_as(count)
            )
        );
    }
}

// Typed from 00715860
/// `InterfaceManager::SetCurrentFocusTarget` (Xbox PDB): moves the focus
/// (`pMouseOverTarget`) to `tile`. `trait_id` says which kind of focus it is:
/// `0xfc3` (the tile is entered; its menu is told with `DoEnter`, and with
/// `play_sound` the tile sound `0xfe8` plays) or `0xfc7` (the tile is
/// clicked: the sound named by its trait `0xfcb` plays with `play_sound`, its
/// trait `0xfc7` pulses, its menu is called through slot `0xc` with the id and
/// the tile, its children are updated, and the old focus is left unless it
/// is still visible and has trait `0xfaf`). A null tile clears the focus. The
/// tile under the pointer (`pOverTileTarget`) is left whenever a tile is
/// given.
pub fn interface_manager_set_current_focus_target(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    tile: u32,
    trait_id: u32,
    play_sound: u8,
) {
    let focus = e.get(this, InterfaceManager::pMouseOverTarget);
    if focus != 0 && focus != tile {
        count_focus_change(e, this, focus);
    }
    if tile != 0 {
        let over = e.get(this, InterfaceManager::pOverTileTarget);
        if over != 0 {
            leave_tile(e, this, over);
        }
        e.set(this, InterfaceManager::pOverTileTarget, 0);
        e.set(this, InterfaceManager::pOverTileMenu, 0);
    }
    if tile == 0 {
        let focus = e.get(this, InterfaceManager::pMouseOverTarget);
        if focus != 0 {
            leave_tile(e, this, focus);
        }
        e.inline_helper()
            .call(0x0071_57b0, &engine_core::args![this, 0u8]);
        e.set(this, InterfaceManager::pMouseOverTarget, 0);
    } else if trait_id == 0xfc3 && e.get(this, InterfaceManager::pMouseOverTarget) != tile {
        let focus = e.get(this, InterfaceManager::pMouseOverTarget);
        if focus != 0 {
            leave_tile(e, this, focus);
        }
        e.set(this, InterfaceManager::pMouseOverTarget, tile);
        count_focus_change(e, this, tile);
        tile_set_int(e, tile, 0xfc3, 1);
        if play_sound != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_b110,
                crate::dispatch::tile_graph::play_tile_sound(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfe8u32)
                )
            );
        }
        let id = tile_menu_id(e, tile);
        let menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
        )
        .addr();
        typed_call!(
            crate::interface::FAMILY,
            0x0071_7e70,
            crate::interface::interface_manager_p2::interface_manager_do_enter(
                e,
                crate::word_as(this),
                crate::word_as(menu),
                crate::word_as(id as u32),
                crate::word_as(tile)
            )
        );
    } else if trait_id == 0xfc7 {
        let sound = {
            let value = tile_get_float(e, tile, 0xfcb);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            )
            .into_ret()
            .i32()
        };
        if play_sound != 0 && sound != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(sound as u32)
                )
            );
        }
        tile_set_int(e, tile, 0xfc7, 1);
        tile_set_int(e, tile, 0xfc7, 0);
        let menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
        )
        .addr();
        let id = tile_menu_id(e, tile);
        e.vcall(menu, 0xc, &args![id as u32, tile]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4620,
            crate::dispatch::tile_graph::update_children(
                e,
                crate::word_as(tile),
                crate::word_as(0u32)
            )
        );
        let focus = e.get(this, InterfaceManager::pMouseOverTarget);
        if focus != 0 {
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_40a0,
                crate::dispatch::tile_graph::is_visible(e, crate::word_as(focus))
            )
            .into_ret()
            .bool()
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(focus),
                        crate::word_as(0xfafu32)
                    )
                )
                .into_ret()
                .bool()
            {
                return;
            }
            leave_tile(e, this, focus);
            e.inline_helper()
                .call(0x0071_57b0, &engine_core::args![this, 0u8]);
            e.set(this, InterfaceManager::pMouseOverTarget, 0);
        }
    }
}

// Typed from 00715c60
/// Sets the trait `trait_id` of `tile` to `value` as a float
/// (`Tile::SetFloat(trait, (float)value, true)`; the integer is unsigned).
pub fn fn_00715c60(e: &mut Engine, tile: u32, trait_id: u32, value: u32) {
    tile_set_float(e, tile, trait_id, (value as u64) as f32);
}

// Typed from 00715ca0
/// `InterfaceManager::GetDefaultFocus` (Xbox PDB): scans the menu for the
/// tile with the greatest focus (`ScanForMaxFocus`) and makes it the focus
/// (trait `0xfc3`, with sound); then, unless a 360 controller is in use
/// without the mouse, the cursor node is shown and its trait `0xfa3`
/// cleared. `bMouseInMotion` is cleared. With nothing found the focus is
/// cleared.
///
/// The seam at the found tile's focus change (`0x715CD5`, JohnnyGuitar's
/// `InputSwitchHook<0x715CD5>`, which replaces the call): words the call's (the manager, the tile, `0xfc3`,
/// 1); an answer means it made the call itself. Asked only while JG's events are in.
pub fn interface_manager_get_default_focus(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let found = e.with_stack(4, |e, best| {
        e.mem.set_u32(best.addr(), 0x8000_0000);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_60f0,
            crate::interface::interface_manager::interface_manager_scan_for_max_focus(
                e,
                crate::word_as(this),
                crate::word_as(best.addr()),
                crate::word_as(0)
            )
        )
        .into_ret()
        .u32()
    });
    if found == 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_5860,
            crate::interface::interface_manager::interface_manager_set_current_focus_target(
                e,
                crate::word_as(this),
                crate::word_as(0),
                crate::word_as(0xfc3),
                crate::word_as(1)
            )
        );
        return;
    }
    if !(e.jg_events()
        && e.site(0x0071_5cd5, &[this.addr(), found, 0xfc3, 1])
            .is_some())
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_5860,
            crate::interface::interface_manager::interface_manager_set_current_focus_target(
                e,
                crate::word_as(this),
                crate::word_as(found),
                crate::word_as(0xfc3),
                crate::word_as(1)
            )
        );
    }
    if !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
        || e.get(this, InterfaceManager::bShowMouse) != 0
    {
        let cursor = e.get(this, InterfaceManager::pCursor);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(cursor))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(1u32))
        );
        let cursor = e.get(this, InterfaceManager::pCursor);
        tile_set_int(e, cursor, 0xfa3, 0);
    }
    e.set(this, InterfaceManager::bMouseInMotion, 0);
}

/// `(float)width`, `(float)height` of the renderer as the screen-shape
/// functions read them.
fn render_target_size(e: &mut Engine) -> (f32, f32) {
    let width = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c1f0,
        crate::cell_refs::fields::renderer_read_render_width(e)
    )
    .into_ret()
    .i32() as f32;
    let height = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c200,
        crate::cell_refs::fields::renderer_read_render_height(e)
    )
    .into_ret()
    .i32() as f32;
    (width, height)
}

// Typed from 00715d40
/// `InterfaceManager::GetScreenWidth` (Xbox PDB, `float` in `ST0`): the
/// width of the interface space, `1280` unless the render target is wider
/// than tall, then `width / height * 960`.
pub fn interface_manager_get_screen_width(e: &mut Engine) -> f32 {
    let (width, height) = render_target_size(e);
    if height < width {
        let base: f64 = e.global(BASE_HEIGHT_DOUBLE);
        (x87_step(width as f64) / height as f64 * base).single()
    } else {
        e.global(BASE_WIDTH_FLOAT)
    }
}

// Typed from 00715da0
/// The height of the interface space (`float` in `ST0`): `960` unless the
/// render target is taller than wide, then `height / width * 1280`.
pub fn fn_00715da0(e: &mut Engine) -> f32 {
    let (width, height) = render_target_size(e);
    if width < height {
        let base: f64 = e.global(BASE_WIDTH_DOUBLE);
        (x87_step(height as f64) / width as f64 * base).single()
    } else {
        e.global(BASE_HEIGHT_FLOAT)
    }
}

/// `ftol(float of the trait entry)`: the integer value of the trait entry
/// `00488d50` reads.
fn trait_entry_int(e: &mut Engine, entry: u32) -> i32 {
    let value = typed_call!(
        crate::facegen::FAMILY,
        0x0048_8d50,
        crate::facegen::keyframe::get_time(e, crate::word_as(entry))
    )
    .into_ret()
    .f64();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

// Typed from 007160f0
/// `InterfaceManager::ScanForMaxFocus` (Xbox PDB): finds the tile with the
/// highest focus value (trait `0xfd6`) in the tree below `tile`, or, with
/// `tile` null, below the frontmost menu's tile (null when there is no menu,
/// or when it is a tile of type `0x389` whose menu is neither in state 1
/// nor 8). Returns null for an invisible tile (trait `0xfa3` clear). The best
/// value found is stored at `best` (the value there on entry is the one to
/// beat, `0x80000000` when the call is not a recursion). Equal values go to
/// the tile with the smaller order (trait `0xfac`). A tile with traits `0xfaf`
/// and `0xfa3` set competes with its children by its own `0xfd6` value.
pub fn interface_manager_scan_for_max_focus(
    e: &mut Engine,
    _this: Ptr<InterfaceManager>,
    best: u32,
    tile: u32,
) -> u32 {
    let mut found = 0u32;
    let mut best_value = e.mem.i32(best);
    let mut best_order = 0x7fff_ffffi32;
    e.mem.set_i32(best, i32::MIN);
    let mut tile = tile;
    if tile == 0 {
        let manager = typed_call!(
            crate::interface::FAMILY,
            0x0071_e290,
            crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        let frontmost = typed_call!(
            crate::interface::FAMILY,
            0x0072_0e60,
            crate::interface::menu_manager::menu_manager_get_frontmost_menu(
                e,
                crate::word_as(manager)
            )
        )
        .into_ret()
        .u32();
        if frontmost == 0 {
            return 0;
        }
        tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, frontmost));
        if e.vcall(tile, 0xc, &args![]).u32() == 0x389 {
            let menu = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
            )
            .addr();
            if typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(menu)
                )
            )
            .into_ret()
            .u32()
                != 1
            {
                let menu = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3c90,
                    crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
                )
                .addr();
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0059_bb30,
                    crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                        e,
                        crate::word_as(menu)
                    )
                )
                .into_ret()
                .u32()
                    != 8
                {
                    return 0;
                }
            }
        }
    }
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfa3u32))
    )
    .into_ret()
    .bool()
    {
        return 0;
    }
    let children = tile + 4;
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, children));
    e.with_stack(8, |e, cells| {
        let cursor = cells.addr();
        let child_best = cells.addr() + 4;
        e.mem.set_u32(cursor, first);
        while e.mem.u32(cursor) != 0 {
            let element = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(children), crate::word_as(cursor))
            )
            .into_ret()
            .u32();
            let child = e.mem.u32(element);
            e.mem.set_i32(child_best, i32::MIN);
            let candidate = typed_call!(
                crate::interface::FAMILY,
                0x0071_60f0,
                crate::interface::interface_manager::interface_manager_scan_for_max_focus(
                    e,
                    crate::word_as(_this),
                    crate::word_as(child_best),
                    crate::word_as(child)
                )
            )
            .into_ret()
            .u32();
            let value = e.mem.i32(child_best);
            if candidate != 0 && value > best_value {
                best_value = value;
                found = candidate;
            } else if candidate != 0 && value == best_value {
                let order = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_0e90,
                    crate::dispatch::tile::get_value_q(
                        e,
                        crate::word_as(candidate),
                        crate::word_as(0xfacu32)
                    )
                )
                .addr();
                if order != 0 {
                    let order = trait_entry_int(e, order);
                    if order < best_order {
                        best_order = order;
                        found = candidate;
                    }
                }
            }
        }
    });
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfafu32))
    )
    .into_ret()
    .bool()
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfa3u32))
        )
        .into_ret()
        .bool()
    {
        let entry = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0f30,
            crate::dispatch::tile::get_value(e, crate::word_as(tile), crate::word_as(0xfd6u32))
        )
        .addr();
        if entry != 0 {
            let own = trait_entry_int(e, entry);
            if own > best_value {
                best_value = own;
                found = tile;
            } else if own == best_value {
                let order = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_0e90,
                    crate::dispatch::tile::get_value_q(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfacu32)
                    )
                )
                .addr();
                if order != 0 {
                    let order = trait_entry_int(e, order);
                    if order < best_order {
                        found = tile;
                    }
                }
            }
        }
    }
    e.mem.set_i32(best, best_value);
    found
}

// Typed from 00716320
/// `InterfaceManager::UpdateAllTimers` (Xbox PDB): adds the frame time to
/// every timer of the list (divided by the rate of `00716440` while the
/// object at `011f2250` reports state 4) and removes (and frees) each timer
/// whose elapsed time has reached its end (`clamp(elapsed / end, 0, 1)` is 1).
pub fn interface_manager_update_all_timers(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let head = e.get(this, InterfaceManager::pTimers);
    let mut timer = e.mem.u32(head + 0x10);
    while timer != 0 {
        let frame_time = |e: &mut Engine| {
            typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(FADE_CLOCK))
            )
            .into_ret()
            .f64()
        };
        let elapsed = e.mem.f32(timer + 4) as f64;
        let state = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, WEAPON_STATE_OBJECT)
        )
        .into_ret()
        .i32();
        let elapsed = if state == 4 {
            let time = frame_time(e);
            let rate = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_6440,
                crate::interface::fields::interfacemanager_read_timer_rate(e)
            ) as f64;
            time / rate + elapsed
        } else {
            frame_time(e) + elapsed
        };
        e.mem.set_f32(timer + 4, elapsed as f32);
        let ratio = (e.mem.f32(timer + 4) as f64 / e.mem.f32(timer + 8) as f64) as f32;
        let least = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(1.0f32), crate::word_as(ratio))
        )
        .into_ret()
        .f32();
        let progress = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32), crate::word_as(least))
        )
        .into_ret()
        .f64();
        if progress == e.global::<f64>(ONE_DOUBLE) {
            let next = e.mem.u32(timer + 0x10);
            let previous = e.mem.u32(timer + 0xc);
            e.mem.set_u32(previous + 0x10, next);
            if next != 0 {
                e.mem.set_u32(next + 0xc, previous);
            }
            if next == 0 {
                let manager = typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_7210,
                    crate::game_update::readers::platform_swap_word(e)
                )
                .into_ret()
                .u32();
                let list = e.mem.u32(manager + 0x164);
                e.mem.set_u32(list + 0xc, previous);
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(timer))
            );
            timer = next;
        } else {
            timer = e.mem.u32(timer + 0x10);
        }
    }
}

// Typed from 007164c0
/// `InterfaceManager::NewTimer` (Xbox PDB, static): replaces the timer with
/// the index `index` by a new one (`ClearTimer`, then a new node from
/// [`timer_construct`]) whose end is `end`, at least 0, appended at the tail
/// of the list. The exception frame is not translated; the scope guard
/// carries the source line `0x145a`.
pub fn interface_manager_new_timer(e: &mut Engine, index: u32, end: f32) {
    with_scope_guard(e, 0x145a, |e| {
        e.inline_helper()
            .call(0x0071_65d0, &engine_core::args![index]);
        let timer = construct_new(e, OPERATOR_NEW, 0x14, |e, block| {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_a8a0,
                crate::interface::methods::timer_construct(e, crate::word_as(block.cast::<()>()))
            )
            .into_ret()
            .ptr::<()>()
            .cast()
        });
        // The compiled code stores through the result without a null check.
        e.set(timer.cast::<Timer>(), Timer::pIndex, index);
        let least = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(end), crate::word_as(0.0f32))
        )
        .into_ret()
        .f32();
        e.set(timer.cast::<Timer>(), Timer::fEnd, least);
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        let list = e.mem.u32(manager + 0x164);
        let tail = e.mem.u32(list + 0xc);
        e.set(timer.cast::<Timer>(), Timer::pPrev, tail);
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        let list = e.mem.u32(manager + 0x164);
        let tail = e.mem.u32(list + 0xc);
        e.mem.set_u32(tail + 0x10, timer.addr());
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        let list = e.mem.u32(manager + 0x164);
        e.mem.set_u32(list + 0xc, timer.addr());
    });
}

// Typed from 00716730
/// The key repeat: returns the key code to repeat now, or 0. Nothing
/// repeats while the first delay (`011d8b38`) is negative. A repeating
/// arrow code (`0x80000001` .. `0x80000004`) stops, returning 0, once the
/// controls say its key is no longer held. Otherwise the first repeat comes
/// when the time since the key went down reaches the first delay, later
/// ones when the time since the last reaches the second delay (`011d8b88`)
/// divided by `rate`.
pub fn fn_00716730(e: &mut Engine, this: Ptr<InterfaceManager>, rate: f32) -> u32 {
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(FADE_CLOCK))
    )
    .into_ret()
    .u32();
    let first_delay = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(REPEAT_DELAY_HOLDER_FIRST))
    )
    .into_ret()
    .u32();
    if e.mem.f32(first_delay) < 0.0 {
        return 0;
    }
    let repeating = e.get(this, InterfaceManager::iRepeatingKey) as u32;
    let mut released = false;
    for (code, key) in [
        (0x8000_0001u32, 0xcbu32),
        (0x8000_0002, 0xcd),
        (0x8000_0003, 0xc8),
        (0x8000_0004, 0xd0),
    ] {
        if repeating == code {
            let controls_owner = e.global::<u32>(CONTROLS_OWNER);
            let controls = typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(controls_owner))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4180,
                crate::game_update::controls::keyboard_state(
                    e,
                    crate::word_as(controls),
                    crate::word_as(key),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                released = true;
                break;
            }
        }
    }
    if released {
        e.set(this, InterfaceManager::iRepeatingKey, 0);
        return 0;
    }
    let last = e.mem.u32(this.addr() + 0x158);
    if last == 0 {
        let since = now.wrapping_sub(e.get(this, InterfaceManager::uKeyDownTime)) as f64;
        let first_delay = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(
                e,
                crate::word_as(REPEAT_DELAY_HOLDER_FIRST)
            )
        )
        .into_ret()
        .u32();
        // 00716888 TEST AH,0x41 / JNZ: the key repeats unless the delay is above the
        // time (a NaN delay repeats).
        if !(e.mem.f32(first_delay) as f64 > since) {
            e.mem.set_u32(this.addr() + 0x158, now);
            e.get(this, InterfaceManager::iRepeatingKey) as u32
        } else {
            0
        }
    } else {
        let since = now.wrapping_sub(last) as f64;
        let next_delay = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(REPEAT_DELAY_HOLDER_NEXT))
        )
        .into_ret()
        .u32();
        // FLD / FDIV float rate (007168d4, rounded to the thread's precision), then
        // 007168dc TEST AH,0x41 / JNZ as above.
        if !(x87_div(e.mem.f32(next_delay) as f64, rate as f64) > since) {
            e.mem.set_u32(this.addr() + 0x158, now);
            e.get(this, InterfaceManager::iRepeatingKey) as u32
        } else {
            0
        }
    }
}

/// Copies the text of the entry into the buffer at `buffer` (the empty
/// string when it has none) and returns its length.
fn text_entry_copy_text(e: &mut Engine, this: Ptr<TextEntry>, buffer: u32) -> i32 {
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 0
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_46f0,
            crate::dispatch::forward::effectitem_forward_2(
                e,
                crate::word_as(buffer),
                crate::word_as(EMPTY_TEXT)
            )
        );
    } else {
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_46f0,
            crate::dispatch::forward::effectitem_forward_2(
                e,
                crate::word_as(buffer),
                crate::word_as(text)
            )
        );
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
    )
    .into_ret()
    .i32()
}

/// Empties the text: the buffer gets a terminator at 0, the caret goes to
/// 0 and the text is set from the buffer.
fn text_entry_clear(e: &mut Engine, this: Ptr<TextEntry>, buffer: u32) {
    e.mem.set_u8(buffer, 0);
    e.set(this, TextEntry::cursor, 0);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    e.set(this, TextEntry::clears_text_on_edit, 0);
}

// Typed from 00716b00
/// Applies an editing code to the text of an active entry (the codes
/// `fn_007154b0` makes). Backspace and delete remove the character before or
/// at the caret, or empty the text when `clears_text_on_edit` is set; left,
/// right, home and end move the caret (and clear that flag); enter empties
/// the text when the flag is set and otherwise deactivates the entry; codes
/// `0x80000009` and `0x8000000a` only clear the flag, and `9` is ignored. Any
/// other code (including `0x80000003` and `0x80000004`) is inserted as its low
/// byte at the caret, if the entry has no width limit or the new text is
/// accepted by `00717230`.
pub fn fn_00716b00(e: &mut Engine, this: Ptr<TextEntry>, code: u32) {
    if e.get(this, TextEntry::active) == 0 {
        return;
    }
    e.with_stack(0x404, |e, buffer| {
        let buffer = buffer.addr();
        let mut length = text_entry_copy_text(e, this, buffer);
        let signed = code as i32;
        if signed == 9 {
            return;
        }
        let selector = code.wrapping_sub(0x8000_0000);
        if signed < 9 && selector <= 10 && selector != 3 && selector != 4 {
            match selector {
                0 | 7 => {
                    if e.get(this, TextEntry::clears_text_on_edit) != 0 {
                        text_entry_clear(e, this, buffer);
                    } else {
                        let cursor = e.get(this, TextEntry::cursor);
                        let backspace = selector == 0;
                        if (backspace && cursor > 0) || (!backspace && cursor < length) {
                            let from = if backspace { cursor - 1 } else { cursor };
                            for at in from..length {
                                let next = e.mem.u8(buffer + at as u32 + 1);
                                e.mem.set_u8(buffer + at as u32, next);
                            }
                            length -= 1;
                            if backspace {
                                e.set(this, TextEntry::cursor, cursor - 1);
                            }
                            e.mem.set_u8(buffer + length as u32, 0);
                            typed_call!(
                                crate::extra_data::FAMILY,
                                0x0043_8390,
                                crate::extra_data::object_templates::fn_00438390(
                                    e,
                                    crate::word_as(this),
                                    crate::word_as(buffer)
                                )
                            );
                        }
                    }
                }
                1 => {
                    let cursor = e.get(this, TextEntry::cursor);
                    if cursor > 0 {
                        e.set(this, TextEntry::cursor, cursor - 1);
                    }
                    e.set(this, TextEntry::clears_text_on_edit, 0);
                }
                2 => {
                    let cursor = e.get(this, TextEntry::cursor);
                    if cursor < length {
                        e.set(this, TextEntry::cursor, cursor + 1);
                    }
                    e.set(this, TextEntry::clears_text_on_edit, 0);
                }
                5 => {
                    e.set(this, TextEntry::cursor, 0);
                    e.set(this, TextEntry::clears_text_on_edit, 0);
                }
                6 => {
                    e.set(this, TextEntry::cursor, length);
                    e.set(this, TextEntry::clears_text_on_edit, 0);
                }
                8 => {
                    if e.get(this, TextEntry::clears_text_on_edit) != 0 {
                        text_entry_clear(e, this, buffer);
                    } else {
                        e.set(this, TextEntry::active, 0);
                    }
                }
                _ => e.set(this, TextEntry::clears_text_on_edit, 0),
            }
            return;
        }
        // Any other code: insert its low byte at the caret.
        if e.get(this, TextEntry::clears_text_on_edit) != 0 {
            length = 0;
            text_entry_clear(e, this, buffer);
        }
        let cursor = e.get(this, TextEntry::cursor);
        let mut at = length;
        while at > cursor {
            let previous = e.mem.u8(buffer + at as u32 - 1);
            e.mem.set_u8(buffer + at as u32, previous);
            at -= 1;
        }
        e.mem.set_u8(buffer + at as u32, code as u8);
        e.mem.set_u8(buffer + length as u32 + 1, 0);
        if e.get(this, TextEntry::max_width) == -1
            || typed_call!(
                crate::interface::FAMILY,
                0x0071_7230,
                crate::interface::control::interfacemanager_test_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(buffer)
                )
            )
            .into_ret()
            .bool()
        {
            let cursor = e.get(this, TextEntry::cursor);
            e.set(this, TextEntry::cursor, cursor + 1);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8390,
                crate::extra_data::object_templates::fn_00438390(
                    e,
                    crate::word_as(this),
                    crate::word_as(buffer)
                )
            );
        }
    });
}

// Typed from 007170a0
/// Rebuilds the shown copy of the text (the string at `+8`): the text with
/// the caret character (`|` or `0x7f`, by the caret phase) inserted at the
/// caret while the entry is active. An empty result is replaced by the string
/// at `01020770`. The answer is the shown text's pointer (`00559450` on it): the exe ends on
/// that call and keeps its `EAX` (`007e6700` passes it to the tile).
pub fn fn_007170a0(e: &mut Engine, this: Ptr<TextEntry>) -> u32 {
    e.with_stack(0x800, |e, scratch| {
        let source = scratch.addr();
        let shown = scratch.addr() + 0x400;
        let length = typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
        )
        .into_ret()
        .i32();
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            == 0
        {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_46f0,
                crate::dispatch::forward::effectitem_forward_2(
                    e,
                    crate::word_as(source),
                    crate::word_as(EMPTY_TEXT)
                )
            );
        } else {
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_46f0,
                crate::dispatch::forward::effectitem_forward_2(
                    e,
                    crate::word_as(source),
                    crate::word_as(text)
                )
            );
        }
        let mut out = 0u32;
        for at in 0..=length {
            if e.get(this, TextEntry::active) != 0 && at == e.get(this, TextEntry::cursor) {
                let caret = if e.get(this, TextEntry::caret_phase) != 0 {
                    0x7c
                } else {
                    0x7f
                };
                e.mem.set_u8(shown + out, caret);
                out += 1;
            }
            let character = e.mem.u8(source + at as u32);
            e.mem.set_u8(shown + out, character);
            out += 1;
        }
        e.mem.set_u8(shown + out, 0);
        let display = this.addr() + 8;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8390,
            crate::extra_data::object_templates::fn_00438390(
                e,
                crate::word_as(display),
                crate::word_as(shown)
            )
        );
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(display))
        )
        .into_ret()
        .u32()
            == 0
        {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8390,
                crate::extra_data::object_templates::fn_00438390(
                    e,
                    crate::word_as(display),
                    crate::word_as(DISPLAY_FALLBACK_STRING)
                )
            );
        }
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, display))
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_9fd0, interface_manager_initialize(i32, u8)),
        entry!(
            0x0070_a130,
            interface_manager_construct(Ptr<InterfaceManager>) -> Ptr<InterfaceManager>
        ),
        entry!(
            0x0070_a920,
            interface_manager_destruct(Ptr<InterfaceManager>)
        ),
        entry!(
            0x0070_adb0,
            interface_manager_init(Ptr<InterfaceManager>, u8)
        ),
        entry!(
            0x0070_b240,
            interface_manager_init_second(Ptr<InterfaceManager>)
        ),
        entry!(0x0070_c4a0, interface_manager_idle(Ptr<InterfaceManager>)),
        entry!(
            0x0070_ee80,
            interface_manager_update_pipboy(Ptr<InterfaceManager>)
        ),
        entry!(0x0070_f490, fn_0070f490(Ptr, i32) -> u32),
        entry!(0x0070_f4e0, fn_0070f4e0(Ptr<InterfaceManager>, u32, u32)),
        entry!(
            0x0070_f6e0,
            interface_manager_do_gamepad_event(Ptr<InterfaceManager>, i32)
        ),
        entry!(
            0x0071_0060,
            interface_manager_get_top_gamepad_button(Ptr<InterfaceManager>, u8, u8, Ptr) -> i32
        ),
        entry!(0x0071_0880, fn_00710880(Ptr<InterfaceManager>)),
        entry!(
            0x0071_0ad0,
            interface_manager_display_current_pick_ref(Ptr<InterfaceManager>)
        ),
        entry!(0x0071_18d0, fn_007118d0(Ptr<InterfaceManager>)),
        entry!(
            0x0071_2450,
            interface_manager_recursive_fade(Ptr<InterfaceManager>, u32, f32, f32)
        ),
        entry!(0x0071_26c0, fn_007126c0(Ptr<InterfaceManager>, u8) -> u32),
        entry!(
            0x0071_2e90,
            interface_manager_create_scene_graph(Ptr<InterfaceManager>, u32, u32, u8) -> u32
        ),
        entry!(0x0071_33f0, fn_007133f0(Ptr<InterfaceManager>)),
        entry!(0x0071_34d0, fn_007134d0(Ptr<InterfaceManager>, u32, u32)),
        entry!(0x0071_3fb0, fn_00713fb0(Ptr<InterfaceManager>, u32, u32)),
        entry!(
            0x0071_4c60,
            interface_manager_emergency_close_all_menus_and_break_stuff(Ptr<InterfaceManager>)
        ),
        entry!(
            0x0071_4d90,
            interface_manager_add_to_enter_stack(Ptr<InterfaceManager>, i32) -> i32
        ),
        entry!(
            0x0071_4f00,
            interface_manager_get_enter_stack_top(Ptr<InterfaceManager>) -> u32
        ),
        entry!(0x0071_4f90, fn_00714f90(Ptr<InterfaceManager>, i32) -> bool),
        entry!(
            0x0071_4fd0,
            interface_manager_pop_from_enter_stack(Ptr<InterfaceManager>, i32, u8) -> i32
        ),
        entry!(0x0071_51b0, fn_007151b0(Ptr<InterfaceManager>, f32, f32)),
        entry!(
            0x0071_54b0,
            fn_007154b0(Ptr<InterfaceManager>, i32, i32) -> u32
        ),
        entry!(
            0x0071_5860,
            interface_manager_set_current_focus_target(Ptr<InterfaceManager>, u32, u32, u8)
        ),
        entry!(0x0071_5c60, fn_00715c60(u32, u32, u32)),
        entry!(
            0x0071_5ca0,
            interface_manager_get_default_focus(Ptr<InterfaceManager>)
        ),
        entry!(0x0071_5d40, interface_manager_get_screen_width() -> f32),
        entry!(0x0071_5da0, fn_00715da0() -> f32),
        entry!(
            0x0071_60f0,
            interface_manager_scan_for_max_focus(Ptr<InterfaceManager>, u32, u32) -> u32
        ),
        entry!(
            0x0071_6320,
            interface_manager_update_all_timers(Ptr<InterfaceManager>)
        ),
        entry!(0x0071_64c0, interface_manager_new_timer(u32, f32)),
        entry!(0x0071_6730, fn_00716730(Ptr<InterfaceManager>, f32) -> u32),
        entry!(0x0071_6b00, fn_00716b00(Ptr<TextEntry>, u32)),
        entry!(0x0071_70a0, fn_007170a0(Ptr<TextEntry>) -> u32),
    ]
}
