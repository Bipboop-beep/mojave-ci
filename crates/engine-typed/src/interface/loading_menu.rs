use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, BSStringT, NiColorA, NiTPointerList};
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `LoadingMenu` (Xbox PDB), 0x5c0 bytes on the Xbox (the PC size was
    /// not confirmed; the last field used ends at 0x5c0). Offsets checked
    /// against the PC code.
    pub struct LoadingMenu: 0x5c0 {
        /// Vtable (slot `0x00` `~Menu`, `0x04` `AttachTileByID`, `0x34`
        /// `GetClass`).
        0x00 vtable: u32,
        /// `pMenu` (Xbox PDB): `TileMenu*`.
        0x04 pMenu: Ptr,
        /// `rLoadScreenTypeTextWindowFaces` (Xbox PDB), a `tagRECT`: `left`.
        0xC0 faceLeft: i32,
        /// `top` of the same rectangle.
        0xC4 faceTop: i32,
        /// `right` of the same rectangle.
        0xC8 faceRight: i32,
        /// `bottom` of the same rectangle.
        0xCC faceBottom: i32,
        /// `StatsTilesList` (Xbox PDB): `NiTPointerList<Tile*>`.
        0xD0 StatsTilesList: Inline<NiTPointerList>,
        /// `ObjectiveTilesList` (Xbox PDB).
        0xDC ObjectiveTilesList: Inline<NiTPointerList>,
        /// `XPProgressTilesList` (Xbox PDB).
        0xE8 XPProgressTilesList: Inline<NiTPointerList>,
        /// `TipTilesList` (Xbox PDB).
        0xF4 TipTilesList: Inline<NiTPointerList>,
        /// `TipTilesList02` (Xbox PDB).
        0x100 TipTilesList02: Inline<NiTPointerList>,
        /// `strBuffer` (Xbox PDB): `BSStringT<char>`.
        0x1B8 strBuffer: Inline<BSStringT>,
        /// `SaveBackgroundColor` (Xbox PDB): `NiColorA`.
        0x1C0 SaveBackgroundColor: Inline<NiColorA>,
        /// `LoadScreens` (Xbox PDB): `BSSimpleList<TESLoadScreen*>`.
        0x1D0 LoadScreens: Inline<BSSimpleList>,
        /// `pNextLoadScreen` (Xbox PDB): the list node after the current one.
        0x1D8 pNextLoadScreen: Ptr,
        /// `pCurrentLoadScreen` (Xbox PDB): `TESLoadScreen*`.
        0x1DC pCurrentLoadScreen: Ptr,
        /// `uiNextBackgroundSwap` (Xbox PDB): tick count of the next swap.
        0x1E0 uiNextBackgroundSwap: u32,
        /// `uiFadeInComplete` (Xbox PDB).
        0x1E4 uiFadeInComplete: u32,
        /// `pLocation` (Xbox PDB): `TESForm*` the screen list was built for.
        0x1E8 pLocation: Ptr,
        /// `pSlide1TSP` (Xbox PDB): `TileShaderProperty*`.
        0x1EC pSlide1TSP: Ptr,
        /// `pSlide2TSP` (Xbox PDB).
        0x1F0 pSlide2TSP: Ptr,
        /// `m_nHoldTextureIndex` (Xbox PDB).
        0x21C m_nHoldTextureIndex: u32,
        /// `usFlags` (Xbox PDB): bits are tested and set through `00458110`
        /// and `00458080` (bit number as argument). Bits seen: 0 the list has
        /// one screen only, 1 slide toggle, 2 audio made multi-threaded,
        /// 3 re-show, 4 fade state, 5 overlay mode, 6 tips enabled,
        /// 7 first screen pending, 8 single screen, 9 interior location.
        0x222 usFlags: u16,
        /// `m_TileCrossFadeStartTime` (Xbox PDB).
        0x5B4 m_TileCrossFadeStartTime: u32,
        /// `m_SlideCount` (Xbox PDB).
        0x5B8 m_SlideCount: u32,
        /// `m_DelayedTipMatteUpdate` (Xbox PDB): bits 0 and 1 ask `Update`
        /// to copy a tip tile's values to its matte tile.
        0x5BC m_DelayedTipMatteUpdate: u32,
    }
}

layout! {
    /// `LoadingMenuThread` (Xbox PDB), `BSThread` derived. The PC object is
    /// 0x4c bytes (`Create` allocates that); the semaphores sit at `0x30` and
    /// `0x3c` (the Xbox PDB has them 0x10 higher).
    pub struct LoadingMenuThread: 0x4c {
        /// Vtable (`0x010740ac`: slot `0` the scalar deleting destructor).
        0x00 vtable: u32,
        /// `bFlagSuspend` (Xbox PDB): the thread was asked to suspend itself.
        0x48 bFlagSuspend: u8,
        /// `bFlagSuspended` (Xbox PDB): the thread is waiting on its semaphore.
        0x49 bFlagSuspended: u8,
        /// `bExit` (Xbox PDB): the thread was asked to end.
        0x4A bExit: u8,
    }
}

// ----- layout -----

/// Vtable of `LoadingMenu` (the destructor stores it as its first act).
pub(crate) const LOADING_MENU_VTABLE: u32 = 0x0107_3ebc;
/// Class of the menu `_Create` closes first (`0x3f4`).
pub(crate) const REPLACED_MENU_CLASS: u32 = 0x3f4;

/// `pTiles` (Xbox PDB): the tile pointers by byte offset from the menu, 38
/// words from `+0x28`; `AttachTileByID` fills them. Slots used by the
/// translations (the roles are read from how the code uses them):
pub(crate) const TILES: u32 = 0x28;
/// Number of tile slots `AttachTileByID` accepts.
pub(crate) const TILE_COUNT: i32 = 0x26;
/// The tile with the 3D model that holds the two slide nodes.
pub(crate) const SLOT_MODEL: u32 = 0x28;
/// Text tile fed by `78aec0` from a setting.
pub(crate) const SLOT_STATUS_TEXT: u32 = 0x34;
/// The loading wheel (the code warns when it has no model).
pub(crate) const SLOT_WHEEL: u32 = 0x54;
/// Description text tile.
pub(crate) const SLOT_DESCRIPTION: u32 = 0x5c;
/// Tile that `78aec0` sets the 0x1004/0x1005 values of.
pub(crate) const SLOT_SCALED: u32 = 0x50;
/// The two background tiles that fade in and out alternately.
pub(crate) const SLOT_FADE_A: u32 = 0xa8;
pub(crate) const SLOT_FADE_B: u32 = 0xac;
/// The two tip text tiles and the matte tiles `Update` copies them to.
pub(crate) const SLOT_TIP_A: u32 = 0xb0;
pub(crate) const SLOT_TIP_B: u32 = 0xb4;
pub(crate) const SLOT_MATTE_A: u32 = 0xb8;
pub(crate) const SLOT_MATTE_B: u32 = 0xbc;
/// `m_pHoldTextures` (Xbox PDB): 16 `NiPointer<NiTexture>` on the Xbox; the
/// PC code walks and wraps at 4 (one word each).
pub(crate) const HOLD_TEXTURES: u32 = 0x20c;
pub(crate) const HOLD_TEXTURE_COUNT: u32 = 4;
/// `InitialSlideSound` and `SlideSound` (Xbox PDB): `BSSoundHandle`, 12 bytes.
pub(crate) const INITIAL_SLIDE_SOUND: u32 = 0x1f4;
pub(crate) const SLIDE_SOUND: u32 = 0x200;

// ----- globals -----

/// `LoadingMenu::pMe` (Xbox PDB): the one loading menu.
pub(crate) const MENU_INSTANCE: u32 = 0x011d_a0c0;
/// Byte set once `Update` has started the loading music.
pub(crate) const MUSIC_STARTED: u32 = 0x011d_a0c9;
/// `LoadingMenu::bInitialLoad` (Xbox PDB): the game's first load.
pub(crate) const INITIAL_LOAD: u32 = 0x011a_0294;
/// `LoadingMenu::bDoTileUpdate` (Xbox PDB).
pub(crate) const DO_TILE_UPDATE: u32 = 0x011a_0295;
/// Byte cleared by the destructor and tested by `00788ab0` and `_Create`.
pub(crate) const MENU_REPLACED: u32 = 0x011d_8907;
/// Word: pointer to the object whose `+0xe4c` holds the loading movie.
const MOVIE_OWNER: u32 = 0x011d_ea3c;
/// Word: pointer to the movie player.
const MOVIE_PLAYER: u32 = 0x0126_fac4;
/// Word: object tested with `00678ce0` (byte at `+2`) for overlay mode.
const OVERLAY_OWNER: u32 = 0x011d_ea0c;
/// Word: object tested with `0042ce10` (flag `0x2` at `+0x244`).
const SKIP_OWNER: u32 = 0x011d_df38;
/// Word: the object `004568c0` (texture creation) is called on.
const TEXTURE_OWNER: u32 = 0x011d_ea10;
/// Word: object whose `QMultiBoundRadius`-named getter (`00526ac0`, float in
/// ST0) `_Create` and `Update` compare with 0.
const VALUE_OWNER: u32 = 0x011c_3f3c;
/// Floats `Update` stores when it starts the music.
const MUSIC_LEVEL_A: u32 = 0x011d_d300;
const MUSIC_LEVEL_B: u32 = 0x011d_d338;

// ----- settings (the INI setting objects; `00403df0` reads a string) -----

const SETTING_SCALE: u32 = 0x011d_2ad8;
const SETTING_MUSIC_PATH: u32 = 0x011d_e740;
const SETTING_TITLE_MUSIC: u32 = 0x011d_a0f0;
const SETTING_FIRST_SCREEN: u32 = 0x011d_a1b0;
/// Three words per `SettingT` in the screen setting array at `0x011da1b0`.
const SETTING_STRIDE: u32 = 12;
const SETTING_MAX_SCREENS: u32 = 0x011d_a138;
const SETTING_INTERVAL_XUI: u32 = 0x011d_a190;
const SETTING_INTERVAL_INITIAL: u32 = 0x011d_a158;
const SETTING_INTERVAL_DEFAULT: u32 = 0x011d_a1a0;
const SETTING_DESCRIPTION: u32 = 0x011d_3000;
const SETTING_TEXT_60: u32 = 0x011d_40f0;
const SETTING_TEXT_64: u32 = 0x011d_2358;
const SETTING_MUSIC_VOLUME: u32 = 0x011d_ed5c;

// ----- constants in .rdata -----

/// Two `double`s the `0xfa7` value of the menu tile is compared with.
const MENU_MODE_A: u32 = 0x0107_04f0;
const MENU_MODE_B: u32 = 0x0107_04e8;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `pi / 2` (`float`).
const HALF_PI: u32 = 0x0101_ff38;
/// `float` the slide model is scaled by.
const SLIDE_SCALE: u32 = 0x0107_3f20;
/// `double`s the tip matte tile values are moved by (15.0, 30.0).
const MATTE_OFFSET_DOWN: u32 = 0x0101_5a38;
const MATTE_OFFSET_UP: u32 = 0x0101_db88;
/// `double`: cross fade progress per millisecond.
const FADE_PER_MS: u32 = 0x0107_3fb8;
/// `double` 255.0.
const BYTE_SCALE: u32 = 0x0101_e568;
/// `double` 1000.0.
const MS_PER_SECOND: u32 = 0x0101_7b70;
/// `float` both music levels are set to.
const MUSIC_LEVEL: u32 = 0x0101_8180;
/// `float` 255.0: the alpha the second fade tile is set to.
const ALPHA_FULL: u32 = 0x0102_3cd8;
const SLIDE_ONE: u32 = 0x0107_3f2c;
const SLIDE_TWO: u32 = 0x0107_3f24;
const WHEEL_WARNING: u32 = 0x0107_3f34;
const SEQUENCE_WARNING: u32 = 0x0107_3f68;
const MUSIC_PATH_FORMAT: u32 = 0x0107_3f9c;
const TEXTURE_PATH_FORMAT: u32 = 0x0101_dcc4;
const TEXTURES_DIRECTORY: u32 = 0x0101_7f88;
const SCREEN_PATH_FORMAT: u32 = 0x0107_4028;
const LOADING_SCREEN_PATH_FORMAT: u32 = 0x0107_400c;
const MAIN_DIRECTORY: u32 = 0x0105_c2b0;
const LOADING_DIRECTORY: u32 = 0x0107_403c;
/// Source file name the profiler guard in `0078a3e0` is given (with line
/// `0x423`).
const SOURCE_FILE_NAME: u32 = 0x0107_3fc0;
/// Sequence names `Update` plays, by flag bit 1, and the intro one.
const SEQUENCE_ODD: u32 = 0x0104_8458;
const SEQUENCE_EVEN: u32 = 0x0104_844c;
const SEQUENCE_INTRO: u32 = 0x0104_8444;
/// Address the destructor and `_Create` pass to the decal manager's vtable
/// slot `0xac`.
const DECAL_TARGET: u32 = 0x011a_9bd0;

// ----- callees outside this file, by exe address -----

/// Tests / sets bit `bit` of the 16-bit word at `this + 0x222`.
const FLAG_TEST: u32 = 0x0045_8110;
const FLAG_SET: u32 = 0x0045_8080;
/// Milliseconds (`timeGetTime` wrapper).
const TICK_COUNT: u32 = 0x0045_7fe0;
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `__ehvec_dtor` (`00ec5fce`): array, element size, count, destructor.
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const NI_POINTER_SET: u32 = 0x0066_b0d0;
const NI_POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
const NI_POINTER_NEW: u32 = 0x0063_3c90;
/// `BSTexturePalette::RemoveTexture` (Xbox PDB).
const REMOVE_TEXTURE: u32 = 0x00a6_1f30;
/// Getters of the globals at `0x011d8a80`, `0x011f4748` and `0x011f6d98`.
const PLAYER_GETTER: u32 = 0x004b_7210;
const DECAL_MANAGER_GETTER: u32 = 0x0043_c4b0;
const AUDIO_GETTER: u32 = 0x0045_3a70;
/// Decal manager calls that bracket the tile changes.
const DECAL_BEGIN: u32 = 0x004a_0370;
const DECAL_END: u32 = 0x004a_03c0;
/// `BSSoundHandle` calls.
const SOUND_STOP: u32 = 0x00ad_88f0;
const SOUND_RELEASE: u32 = 0x00ad_8d10;
const SOUND_DESTRUCTOR: u32 = 0x0048_3710;
/// Destructors: `BSSimpleList`, `NiTPointerList`, `BSStringT`, and the
/// `Menu` base body.
const SIMPLE_LIST_DESTRUCTOR: u32 = 0x0046_ffb0;
const POINTER_LIST_DESTRUCTOR: u32 = 0x004a_1a30;
const STRING_DESTRUCTOR: u32 = 0x0040_37d0;
const MENU_BASE_DESTRUCTOR: u32 = 0x00a1_c520;
/// `NiTPointerList`: remove all, and add (the item is passed by address).
const POINTER_LIST_CLEAR: u32 = 0x004e_d900;
const POINTER_LIST_ADD: u32 = 0x004e_d8c0;
const POINTER_LIST_STEP: u32 = 0x0057_cbe0;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_PUSH: u32 = 0x005a_e3d0;
const LIST_ADD: u32 = 0x0090_5820;
const LIST_FREE_NODES: u32 = 0x0047_0470;
/// Tile calls: value getter (`float` in ST0), value setter, string setter,
/// `IsTrue`, `IsVisible`, `UpdateAll`, `GetMaximumDepth`, `GetMenuByClass`,
/// `GetMenu`, `ReadFile`, `Menu::SetMenuTile`.
const TILE_GET_VALUE: u32 = 0x00a0_11b0;
const TILE_SET_VALUE: u32 = 0x00a0_12d0;
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_IS_VISIBLE: u32 = 0x00a0_40a0;
const TILE_UPDATE_ALL: u32 = 0x00a0_4200;
const TILE_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
/// Sets a tile value from an integer (`float(value)`, flag 1).
const TILE_SET_INT: u32 = 0x0070_0320;
/// `Tile3D` calls: play a sequence by name, show frame, and the update of a
/// model node; the tile's model (the word at `+0x2c`).
const TILE_PLAY_SEQUENCE: u32 = 0x00a2_0cc0;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const TILE_MODEL: u32 = 0x0056_c7f0;
/// `NiUpdateData` constructor (time, two bytes), 12 bytes.
const UPDATE_DATA_NEW: u32 = 0x0043_d410;
/// Sets tile value `id` (second argument) from a word (interface manager
/// helper that forwards to `TILE_SET_VALUE`).
const TILE_SET_ID_VALUE: u32 = 0x0071_5c60;
/// Setting value getters: address of the value (`00403e20`), string
/// (`00403df0`), `float` in ST0 (`00450410`), address of an unsigned value
/// (`0043d4d0`).
const SETTING_VALUE_POINTER: u32 = 0x0040_3e20;
const SETTING_STRING: u32 = 0x0040_3df0;
const SETTING_FLOAT: u32 = 0x0045_0410;
const SETTING_INT_POINTER: u32 = 0x0043_d4d0;
/// String length, `memset`, `snprintf`, and the `BSStringT` formatter.
const STRING_LENGTH: u32 = 0x0044_a670;
const MEMSET: u32 = 0x0040_3d30;
const SNPRINTF: u32 = 0x0040_6d00;
const STRING_FORMAT: u32 = 0x0040_6f60;
/// CRT character conversion used by the name hash.
const CHAR_CONVERT: u32 = 0x00ec_67aa;
/// `_ftol2_sse`: truncates the `f64` in the first two words.
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
/// Works on the `float` at the pointer; called with the bounds 0.0 and 1.0.
const CLAMP_FLOAT: u32 = 0x0053_30e0;
/// Form calls: type byte, name of the object at `+0x18`, name comparison,
/// set path, set temporary, flags word, "is temporary" test.
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_NAME: u32 = 0x0040_8da0;
const SET_PATH: u32 = 0x0048_9100;
const SET_TEMPORARY: u32 = 0x0048_4490;
const IS_TEMPORARY: u32 = 0x0040_77c0;
/// Load screen calls: constructor, type, match for a location, generic
/// test, random index, minimum.
/// Bytes of a `TESLoadScreen` (`operator new` argument).
const LOAD_SCREEN_SIZE: u32 = 0x40;
const LOAD_SCREEN_NEW: u32 = 0x005a_66e0;
const LOAD_SCREEN_TYPE: u32 = 0x005a_7130;
/// Temporary candidate `BSSimpleArray` (0x10 bytes, vtable `0107410c`):
/// constructor and destructor (in this unit, after
/// `0078b3f0`).
const CANDIDATE_LIST_NEW: u32 = 0x0078_d880;
/// `LoadingMenu::BuildCandidateList` (`0078ac60`), called by address: JIP LN's
/// `bLoadScreenFix` (O16, step 3.9) wraps it (overridable.tsv).
const BUILD_CANDIDATES: u32 = 0x0078_ac60;
/// JIP LN's O16 seam (`PickLoadScreenHook`, step 3.9) in place of the list
/// lock test (`call 0078a930`) before the second pass without the location.
const PICK_LOAD_SCREEN_SITE: u32 = 0x0078_a79b;
const CANDIDATE_LIST_DESTRUCTOR: u32 = 0x0078_d8b0;
/// Misc state queries and actions.
const XUI_IS_UP: u32 = 0x0070_edf0;
const OVERLAY_TEST: u32 = 0x0067_8ce0;
const SKIP_TEST: u32 = 0x0042_ce10;
const SET_MENU_MODE: u32 = 0x0077_1700;
const SET_INFO_FOR_REF: u32 = 0x0077_5a00;
const SET_CROSSHAIR_TARGET_TYPE: u32 = 0x0070_3860;
const SET_CURRENT_SPELL: u32 = 0x0041_fd00;
const PLAYER_BYTE: u32 = 0x0042_4940;
const PLAYING_SEQUENCE: u32 = 0x00ec_17c0;
const STOP_MOVIE: u32 = 0x00ec_25e0;
const START_SEQUENCE: u32 = 0x00ec_16d0;
const MOVIE_RELEASE: u32 = 0x0060_c9c0;
const MENU_SHOW_CHANGES: u32 = 0x0078_d080;
const LOCATION_FLAG: u32 = 0x0042_5fd0;
const REFR_GET_INTERIOR: u32 = 0x0057_5d10;
const TEXTURE_LOAD: u32 = 0x0045_68c0;
const TEXTURE_APPLY: u32 = 0x00bb_7a10;
const PROFILE_GUARD_NEW: u32 = 0x0040_4eb0;
const PROFILE_GUARD_DESTRUCTOR: u32 = 0x0040_4ee0;
/// Vtable slots: `GetObjectByName` and the node cast.
const OBJECT_BY_NAME_SLOT: u32 = 0x9c;
const AS_NODE_SLOT: u32 = 0x0c;
const NODE_CHILD: u32 = 0x0045_bc00;
const NODE_PROPERTY: u32 = 0x00a5_9d30;
const PROPERTY_ID: u32 = 0x0043_8220;
const FIXED_STRING_NEW: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCTOR: u32 = 0x0043_81b0;
const MODEL_SET_SCALE: u32 = 0x0044_0490;
const MODEL_SET_ROTATION: u32 = 0x0064_04b0;
const MODEL_SHOW: u32 = 0x0045_0f90;
const LOG_LINE: u32 = 0x005b_5e40;
const REAL_SCREEN_WIDTH: u32 = 0x0070_6e40;
const REAL_SCREEN_HEIGHT: u32 = 0x0070_6e10;
const AUDIO_IS_ACTIVE: u32 = 0x004f_1540;
const AUDIO_IS_MULTI_THREADED: u32 = 0x005b_b4d0;
const AUDIO_SET_MULTI_THREADED: u32 = 0x00ad_7230;
const AUDIO_FLUSH: u32 = 0x00ad_7740;
const AUDIO_MUTE_TYPE: u32 = 0x00ad_8480;
const AUDIO_FADE: u32 = 0x005d_1740;
const MUSIC_FADE_OUT: u32 = 0x0083_0680;
const MUSIC_PLAY: u32 = 0x0083_00c0;
const MUSIC_UPDATE: u32 = 0x0083_0660;
const MUSIC_REFRESH: u32 = 0x0082_fb70;
const CREDITS_SET_FLAG: u32 = 0x0076_1460;
const SLEEP_TICK: u32 = 0x0040_fca0;
/// `QMultiBoundRadius`-named getter (`00526ac0`, `float` in ST0).
const VALUE_GETTER: u32 = 0x0052_6ac0;
/// Getters on the model tile: the word at `+0x3c`, the word at `+0x38`, and
/// the call that takes them.
const TILE_SEQUENCE: u32 = 0x0063_9b40;
const TILE_TARGET: u32 = 0x009e_32d0;
const TILE_SEQUENCE_CALL: u32 = 0x0047_b220;

// Calls into this unit's later functions (translated by a later session).
const HIDE_ALL_BUT: u32 = 0x0078_cbd0;
const FADE_STEP: u32 = 0x0078_cc50;
const SET_TILE_FADE: u32 = 0x0078_ce10;
const SUSPEND_BACKGROUND_THREAD: u32 = 0x0078_cfc0;
const GROUP_VISIBLE_0078B6A0: u32 = 0x0078_b6a0;
const GROUP_VISIBLE_0078B650: u32 = 0x0078_b650;
const GROUP_VISIBLE_0078B6F0: u32 = 0x0078_b6f0;
const GROUP_VISIBLE_0078B7C0: u32 = 0x0078_b7c0;
const CALC_FACES: u32 = 0x0078_bb40;
const ANNOUNCE_SCREEN: u32 = 0x0078_bb60;

// ----- the second half of the unit: tile slots, thread layout, callees -----

/// Tile slots (byte offsets from the menu) the placement routines tell apart.
/// The roles are read from how the code lays them out.
/// The tile whose children are the left column of the stats rows.
pub(crate) const SLOT_STATS_COLUMN_A: u32 = 0x6c;
/// The tile whose children are the right column of the stats rows.
pub(crate) const SLOT_STATS_COLUMN_B: u32 = 0x70;
/// The tile whose value `0xfb0` is the height the stats rows share.
pub(crate) const SLOT_STATS_AREA: u32 = 0xa4;
/// The tile the objective layout positions (`0078bf80`).
pub(crate) const SLOT_OBJECTIVE: u32 = 0x94;
/// The experience bar tile (`0078c210`).
pub(crate) const SLOT_XP_BAR: u32 = 0x68;
/// The experience text tile (`0078c210`).
pub(crate) const SLOT_XP_TEXT: u32 = 0x64;
/// The tile `0078ce10` fades inverted, and the target of the fade-in image.
pub(crate) const SLOT_FADE_IMAGE: u32 = 0x58;
/// `DefaultTileSettings` (Xbox PDB): `LoadScreenDefaultProperties[38]`, 0x18
/// bytes each (`nOriginX`, `nOriginY`, `nHeight`, `nWidth`, `eFontType`,
/// `eJustification`), one per tile slot, read by the layout routines.
pub(crate) const DEFAULT_TILE_SETTINGS: u32 = 0x224;
pub(crate) const DEFAULT_TILE_SETTINGS_STRIDE: u32 = 0x18;

/// `BackgroundThreadSema` (Xbox PDB), a `BSSemaphore` (3 words: count, handle,
/// maximum) at this offset of the thread; the thread waits on it.
pub(crate) const BACKGROUND_SEMAPHORE: u32 = 0x30;
/// `MainThreadSema` (Xbox PDB): the thread releases it when it suspends, the
/// caller of `SuspendBackgroundThread` waits on it.
pub(crate) const MAIN_SEMAPHORE: u32 = 0x3c;
/// Float `FadeStep` computes once (a function-local `static`: the value of
/// tile value `0xfc1` of the menu tile times 1000) and its guard word.
const FADE_DURATION: u32 = 0x011d_a1f0;
const FADE_DURATION_GUARD: u32 = 0x011d_a1f4;
/// Byte set while `ShowChanges` redraws.
const REDRAWING: u32 = 0x011c_70f8;
/// The critical section `ShowChanges` takes first, and the recursive lock
/// object `0078d1f0` takes (owner thread id, count).
const REDRAW_SECTION: u32 = 0x011f_4380;
/// Format string `"%d"` of the XP layout.
const INT_FORMAT: u32 = 0x0102_0774;
/// `"WARNING: LoadingMenu::CalcLoadScreenTypeTextWindowVerts() received a
/// NULL apData."`
const NULL_DATA_WARNING: u32 = 0x0107_4048;
/// `double`s: 1280.0 and 960.0 (the design resolution) and 2.0.
const DESIGN_WIDTH: u32 = 0x0106_e960;
const DESIGN_HEIGHT: u32 = 0x0106_e7f8;
const TWO: u32 = 0x0101_1590;
/// Type number of the tile kind `0078ce10` fades through its model.
const MODEL_TILE_TYPE: u32 = 0x388;

// Callees outside this file used by the second half.
/// Step of the children list of a tile (the list object is at `tile + 4`; its
/// first node is the word `00726070` returns): returns the address of the
/// item and advances the iterator at the pointer (item at `+8`, next at `+4`).
const CHILD_STEP: u32 = 0x0068_3520;
/// `Tile::AddNeedsUpdate` (Xbox PDB) and `Tile::RecursiveRotationUpdate`.
const TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;
const TILE_ROTATION_UPDATE: u32 = 0x00a0_b520;
/// `float` in ST0: screen width (`InterfaceManager::GetScreenWidth`, Xbox
/// PDB) and height, and the two insets subtracted from them (each reads one
/// of two INI integers by a mode test).
const SCREEN_WIDTH: u32 = 0x0071_5d40;
const SCREEN_HEIGHT: u32 = 0x0071_5da0;
const INSET_X: u32 = 0x0071_77c0;
const INSET_Y: u32 = 0x0071_7820;
/// `float` max and min of two `float` stack arguments (cdecl).
const FLOAT_MAX: u32 = 0x0040_4010;
const FLOAT_MIN: u32 = 0x0040_ebd0;
/// Font manager: the global getter (`0x011f33f8`), the `float` at `+0x2c` of
/// a font, and `FontManager::CalculateStringDimensions` (Xbox PDB; writes a
/// size of three floats into its first argument and returns it).
const FONT_MANAGER: u32 = 0x005b_d5b0;
const FONT_VALUE: u32 = 0x0075_9450;
const STRING_DIMENSIONS: u32 = 0x00a1_b020;
const IMAGE_SET_SOURCE_TEXTURE: u32 = 0x00a2_0610;
/// Passes a fade `float` to the shader property of a model object.
const MODEL_FADE: u32 = 0x0082_1600;
/// The number of children of a node and the child at an index.
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
/// Slot of the type number in a tile's vtable, and the slot of the cast that
/// answers non-null for objects that carry the shader property.
const TILE_TYPE_SLOT: u32 = 0x0c;
const HAS_PROPERTY_SLOT: u32 = 0x18;
const BS_THREAD_SET_PRIORITY: u32 = 0x00aa_6560;
/// `BSSemaphore` calls: release (`ReleaseSemaphore`), wait
/// (`WaitForSingleObject`) and the destructor body.
const SEMAPHORE_RELEASE: u32 = 0x0044_2550;
const SEMAPHORE_WAIT: u32 = 0x0044_24e0;
/// `ShowChanges` callees: the getter of the section `0044b130` (try to
/// lock) and `0082f1f0` (unlock) work on, the redraw flush, the render
/// system getter and its calls.
const REDRAW_SECTION_GETTER: u32 = 0x0071_3d70;
const SECTION_TRY_LOCK: u32 = 0x0044_b130;
const SECTION_UNLOCK: u32 = 0x0082_f1f0;
const REDRAW_FLUSH: u32 = 0x0045_2530;
const RENDER_SYSTEM: u32 = 0x004e_a970;
const RENDER_BEGIN: u32 = 0x00ba_2f30;
const RENDER_END: u32 = 0x00ba_2fa0;
const RENDER_STAGE_A: u32 = 0x00ba_30f0;
const RENDER_STAGE_B: u32 = 0x00ba_3130;
const RENDER_SCENE: u32 = 0x0071_3fb0;

// ----- small helpers -----

fn now(e: &mut Engine) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    )
    .into_ret()
    .u32()
}

/// Whether bit `bit` of the state word is set (`00458110`).
fn flag(e: &mut Engine, this: Ptr<LoadingMenu>, bit: u32) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8110,
        crate::cell_refs::tes_p2::fn_00458110(e, crate::word_as(this), crate::word_as(bit))
    )
    .into_ret()
    .bool()
}

/// Sets or clears bit `bit` of the state word (`00458080`).
fn set_flag(e: &mut Engine, this: Ptr<LoadingMenu>, bit: u32, value: u8) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8080,
        crate::cell_refs::tes_p2::fn_00458080(
            e,
            crate::word_as(this),
            crate::word_as(bit),
            crate::word_as(value)
        )
    );
}

/// The tile pointer stored at byte offset `offset` of the menu.
fn tile(e: &Engine, this: Ptr<LoadingMenu>, offset: u32) -> u32 {
    e.mem.u32(this.addr() + offset)
}

fn load_screens(this: Ptr<LoadingMenu>) -> u32 {
    this.at(LoadingMenu::LoadScreens).addr()
}

fn string_buffer(this: Ptr<LoadingMenu>) -> u32 {
    this.at(LoadingMenu::strBuffer).addr()
}

fn tile_value(e: &mut Engine, tile: u32, id: u32) -> f32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(id))
    )
    .into_ret()
    .f32()
}

fn set_tile_value(e: &mut Engine, tile: u32, id: u32, value: f32, flag: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile),
            crate::word_as(id),
            crate::word_as(value),
            crate::word_as(flag)
        )
    );
}

fn set_tile_int(e: &mut Engine, tile: u32, id: u32, value: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(id),
            crate::word_as(value)
        )
    );
}

fn set_tile_string(e: &mut Engine, tile: u32, id: u32, text: u32, flag: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(id),
            crate::word_as(text),
            crate::word_as(flag)
        )
    );
}

/// The `TESLoadScreen` held by the list node `node` (`006815c0` returns the
/// address of the item word).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(setting)
        )
    )
    .into_ret()
    .f32()
}

fn setting_string(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32()
}

/// An unsigned INI setting's value (`0043d4d0` returns its address).
fn setting_int(e: &mut Engine, setting: u32) -> u32 {
    let pointer = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u32(pointer)
}

fn model_of(e: &mut Engine, tile: u32) -> u32 {
    typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
    )
    .into_ret()
    .u32()
}

fn xui_is_up(e: &mut Engine) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_edf0,
        crate::dispatch::xui::xui_up(e)
    )
    .into_ret()
    .bool()
}

fn overlay_active(e: &mut Engine) -> bool {
    let owner = e.mem.u32(OVERLAY_OWNER);
    typed_call!(
        crate::forms::FAMILY,
        0x0067_8ce0,
        crate::forms::schedule::date(e, crate::word_as(owner))
    )
    .into_ret()
    .bool()
}

fn audio_instance(e: &mut Engine) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32()
}

/// Updates the decal manager around a tile change: the pair of calls
/// `004a0370` / `004a03c0` on the manager the global getter returns.
fn decals_begin(e: &mut Engine) {
    let manager = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    e.call(DECAL_BEGIN, &args![manager]);
}

fn decals_end(e: &mut Engine) {
    let manager = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    e.call(DECAL_END, &args![manager]);
}

/// The rotation call both model setups make: `pi/2`, axis `(1, 0, 0)`.
fn rotate_half_pi(e: &mut Engine, model: u32) {
    let angle: f32 = e.global(HALF_PI);
    typed_call!(
        crate::sky::FAMILY,
        0x0064_04b0,
        crate::sky::runs::extra_data_floats(
            e,
            crate::word_as(model),
            crate::word_as(angle),
            crate::word_as(1.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32)
        )
    );
}

/// A `float` clamped through `005330e0`, which works on the float at the
/// pointer it gets (called with the bounds 0.0 and 1.0).
fn clamp_unit(e: &mut Engine, value: f32) -> f32 {
    e.with_stack(4, |e, cell| {
        e.mem.set_f32(cell.addr(), value);
        typed_call!(
            crate::game_update::FAMILY,
            0x0053_30e0,
            crate::game_update::image_space::clamp(
                e,
                crate::word_as(cell),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32)
            )
        );
        e.mem.f32(cell.addr())
    })
}

/// `_ftol2_sse` on a value the game holds in ST0.
fn float_to_int(e: &mut Engine, value: f64) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .u32()
}

// Typed from 007887a0
/// The destructor body of `LoadingMenu` (no Xbox PDB name on the map): stops
/// the background thread, releases the hold textures, stops the loading
/// music and sounds, clears `pMe` and the loading movie, destroys the
/// members and runs the `Menu` base destructor. The exception-unwinding
/// states are not translated.
pub fn fn_007887a0(e: &mut Engine, this: Ptr<LoadingMenu>) {
    e.set(this, LoadingMenu::vtable, LOADING_MENU_VTABLE);
    typed_call!(
        crate::interface::FAMILY,
        0x0078_cfc0,
        crate::interface::operations::loading_menu_suspend_background_thread(e)
    );
    for index in 0..HOLD_TEXTURE_COUNT {
        let pointer = this.addr() + HOLD_TEXTURES + index * 4;
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
            let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            typed_call!(
                crate::render::FAMILY,
                0x00a6_1f30,
                crate::render::texture_palette::remove_texture(e, crate::word_as(texture))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(pointer),
                    crate::word_as(0u32)
                )
            );
        }
    }
    e.mem.set_u8(MENU_REPLACED, 0);
    let manager = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    e.vcall(
        manager,
        0xac,
        &args![this.at(LoadingMenu::SaveBackgroundColor)],
    );
    let mut stop_music = xui_is_up(e);
    if !stop_music && e.mem.u8(INITIAL_LOAD) != 0 {
        let volume = setting_string(e, SETTING_MUSIC_VOLUME);
        stop_music = e.mem.i8(volume) != 0;
    }
    if stop_music {
        let audio = audio_instance(e);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x004f_1540,
            crate::dispatch::refs::extra_kind(e, crate::word_as(audio))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::audio::FAMILY,
                0x0083_0680,
                crate::audio::media::fn_00830680(e, crate::word_as(4000u32), crate::word_as(0u32))
            );
        }
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_8aa0,
        crate::interface::fields::loadingmenu_read_switch_byte(e)
    ) != 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_8a90,
            crate::interface::fields::loadingmenu_write_switch_byte(e, crate::word_as(0u8))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0076_1460,
            crate::interface::fields::creditsmenu_write_global_u8(e, crate::word_as(0u32))
        );
        typed_call!(
            crate::audio::FAMILY,
            0x0083_0680,
            crate::audio::media::fn_00830680(e, crate::word_as(4000u32), crate::word_as(0u32))
        );
    }
    if flag(e, this, 2) {
        let audio = audio_instance(e);
        if typed_call!(
            crate::scripts::FAMILY,
            0x005b_b4d0,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
        )
        .into_ret()
        .bool()
        {
            let audio = audio_instance(e);
            e.call(AUDIO_SET_MULTI_THREADED, &args![audio, 0u32]);
        }
    }
    let audio = audio_instance(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x005d_1740,
        crate::dispatch::forward::tesscriptfunctions_forward_2(
            e,
            crate::word_as(audio),
            crate::word_as(1000u32)
        )
    );
    e.mem.set_u8(INITIAL_LOAD, 0);
    typed_call!(
        crate::interface::FAMILY,
        0x0078_a940,
        crate::interface::loading_menu::fn_0078a940(e, crate::word_as(this))
    );
    let slide_sound = this.addr() + SLIDE_SOUND;
    let initial_sound = this.addr() + INITIAL_SLIDE_SOUND;
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_88f0,
        crate::bs_audio::handle::stop(e, crate::word_as(slide_sound))
    );
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8d10,
        crate::bs_audio::handle::release(e, crate::word_as(slide_sound))
    );
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8d10,
        crate::bs_audio::handle::release(e, crate::word_as(initial_sound))
    );
    e.set(this, LoadingMenu::pLocation, Ptr::NULL);
    e.mem.set_u32(MENU_INSTANCE, 0);
    let owner = e.mem.u32(MOVIE_OWNER);
    if owner != 0 && e.mem.u32(owner + 0xe4c) != 0 {
        let movie = e.mem.u32(owner + 0xe4c);
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_c9c0,
            crate::scripts::quest::fn_0060c9c0(e, crate::word_as(movie), crate::word_as(1u32))
        );
        e.mem.set_u32(owner + 0xe4c, 0);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.addr() + HOLD_TEXTURES),
            crate::word_as(4u32),
            crate::word_as(HOLD_TEXTURE_COUNT),
            crate::word_as(NI_POINTER_DESTRUCTOR)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(slide_sound))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(initial_sound))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(load_screens(this)))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string_buffer(this)))
    );
    for list in [
        this.at(LoadingMenu::TipTilesList02),
        this.at(LoadingMenu::TipTilesList),
        this.at(LoadingMenu::XPProgressTilesList),
        this.at(LoadingMenu::ObjectiveTilesList),
        this.at(LoadingMenu::StatsTilesList),
    ] {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1a30,
            crate::cell_refs::operations::bgsdecalmanager_destruct(e, crate::word_as(list))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

/// Clears the tile list at `list` (offset in the menu) and adds the tile
/// slots at `slots` (offsets from the menu), each passed by address as
/// `NiTPointerList::AddItem` takes it.
fn fill_tile_list(e: &mut Engine, this: Ptr<LoadingMenu>, list: u32, slots: &[u32]) {
    e.call(POINTER_LIST_CLEAR, &args![this.addr() + list]);
    for slot in slots {
        typed_call!(
            crate::scene::FAMILY,
            0x004e_d8c0,
            crate::scene::unplaced_a_004::list_push_item(
                e,
                crate::word_as(this.addr() + list),
                crate::word_as(this.addr() + slot)
            )
        );
    }
}

// Typed from 00788f30
/// Fills `StatsTilesList` with the tile slots `+0x6c` and `+0x70`.
pub fn fn_00788f30(e: &mut Engine, this: Ptr<LoadingMenu>) {
    fill_tile_list(e, this, LoadingMenu::StatsTilesList.off, &[0x6c, 0x70]);
}

// Typed from 00788f80
/// Fills `ObjectiveTilesList` with the slots `+0x94`, `+0x34` and `+0x60`.
pub fn fn_00788f80(e: &mut Engine, this: Ptr<LoadingMenu>) {
    fill_tile_list(
        e,
        this,
        LoadingMenu::ObjectiveTilesList.off,
        &[0x94, 0x34, 0x60],
    );
}

// Typed from 00788fe0
/// Fills `XPProgressTilesList` with the slots `+0x68`, `+0x98`, `+0x9c`,
/// `+0x64`, `+0x50` and `+0xa0`.
pub fn fn_00788fe0(e: &mut Engine, this: Ptr<LoadingMenu>) {
    fill_tile_list(
        e,
        this,
        LoadingMenu::XPProgressTilesList.off,
        &[0x68, 0x98, 0x9c, 0x64, 0x50, 0xa0],
    );
}

// Typed from 00789080
/// Fills `TipTilesList` with the slot `+0xb0` and `TipTilesList02` with
/// `+0xb4`.
pub fn fn_00789080(e: &mut Engine, this: Ptr<LoadingMenu>) {
    fill_tile_list(e, this, LoadingMenu::TipTilesList.off, &[SLOT_TIP_A]);
    fill_tile_list(e, this, LoadingMenu::TipTilesList02.off, &[SLOT_TIP_B]);
}

/// The object the virtual `GetObjectByName` (slot `0x9c`) of `model` finds
/// for `name`, which the game passes as a temporary `NiFixedString` on its
/// stack.
fn find_object(e: &mut Engine, model: u32, name: u32) -> u32 {
    e.with_stack(4, |e, fixed| {
        let fixed_string = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(fixed),
                crate::word_as(name)
            )
        )
        .addr();
        let object = e
            .vcall(model, OBJECT_BY_NAME_SLOT, &args![fixed_string])
            .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
        );
        object
    })
}

/// The shader property (`NiAVObject::GetProperty`) of a slide object: of its
/// first child when the object is a node, else of the object itself.
fn slide_property(e: &mut Engine, object: u32, is_node: bool) -> u32 {
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8220,
        crate::cell_refs::fields::extradataobjects_return_constant(e)
    )
    .into_ret()
    .u32();
    if is_node {
        let child = typed_call!(
            crate::multibound::FAMILY,
            0x0045_bc00,
            crate::multibound::getters::node_child(e, crate::word_as(object), crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(child),
                crate::word_as(property)
            )
        )
        .into_ret()
        .u32()
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(property)
            )
        )
        .into_ret()
        .u32()
    }
}

/// Switches the audio system to multi-threaded mode when it is not yet and
/// records that in state bit 2.
fn make_audio_multi_threaded(e: &mut Engine, this: Ptr<LoadingMenu>) {
    let instance = audio_instance(e);
    if !typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(instance))
    )
    .into_ret()
    .bool()
    {
        let instance = audio_instance(e);
        e.call(AUDIO_SET_MULTI_THREADED, &args![instance, 1u32]);
        set_flag(e, this, 2, 1);
    }
}

// Typed from 007890e0
/// `LoadingMenu::_Create` (Xbox PDB): second stage of building the menu.
/// Fixes the depth value of the menu tile, makes the player's current spell
/// `2` unless its byte is `3`, sets the HUD mode, closes the `0x3f4` menu,
/// then either hides everything (initial load or a nonzero value) or lays
/// out for an interior/exterior chosen from the location's form type, sets up
/// the wheel and the two slide models, builds the load-screen list and
/// starts the audio.
pub fn loading_menu_create_impl(e: &mut Engine, this: Ptr<LoadingMenu>, location: u32) {
    e.set(this, LoadingMenu::uiNextBackgroundSwap, 0);
    let menu_tile = e.get(this, LoadingMenu::pMenu).addr();
    let mode = tile_value(e, menu_tile, 0xfa7) as f64;
    if mode == e.global::<f64>(MENU_MODE_A) || mode == e.global::<f64>(MENU_MODE_B) {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f32();
        set_tile_value(e, menu_tile, 0xfad, depth, 1);
    }
    let player = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_4940,
        crate::extra_data::classes::byte_at_c(e, crate::word_as(player))
    )
    .into_ret()
    .u8() as i8
        != 3
    {
        let player = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(player),
                crate::word_as(2u32)
            )
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0077_1700,
        crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(5u32))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0077_5a00,
        crate::interface::hud_main_menu::hud_main_menu_set_info_for_ref(
            e,
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.call(SET_CROSSHAIR_TARGET_TYPE, &args![0u32]);
    if e.mem.u32(MOVIE_OWNER) != 0 {
        let player = e.mem.u32(MOVIE_PLAYER);
        if !typed_call!(
            crate::draw::FAMILY,
            0x00ec_17c0,
            crate::draw::movie::sequence_active(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            let player = e.mem.u32(MOVIE_PLAYER);
            typed_call!(
                crate::draw::FAMILY,
                0x00ec_25e0,
                crate::draw::movie::stop(e, crate::word_as(player))
            );
        }
    }
    let replaced = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(REPLACED_MENU_CLASS))
    )
    .into_ret()
    .u32();
    if replaced != 0 {
        e.vcall(replaced, 0, &args![1u32]);
    }
    e.set(this, LoadingMenu::pLocation, Ptr::new(location));
    // 00789222: the value is read only when the initial-load byte is clear (JNZ past it).
    let hide_all = e.mem.u8(INITIAL_LOAD) != 0 || {
        let value_owner = e.mem.u32(VALUE_OWNER);
        let value = typed_call!(
            crate::multibound::FAMILY,
            0x0052_6ac0,
            crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(value_owner))
        )
        .into_ret()
        .f32() as f64;
        value != e.global::<f64>(ZERO)
    };
    if hide_all {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_cbd0,
            crate::interface::loading_menu::loading_menu_hide_all_but(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    } else if e.mem.u8(MENU_REPLACED) != 0 || overlay_active(e) {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_afa0,
            crate::interface::components::loadingmenu_invoke_argument(
                e,
                crate::word_as(this),
                crate::word_as(0u8)
            )
        );
        decals_begin(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0078_a230,
            crate::interface::operations::loadingmenu_invoke_tile_show_frame(
                e,
                crate::word_as(this)
            )
        );
        decals_end(e);
    } else {
        let location = e.get(this, LoadingMenu::pLocation).addr();
        let skip_owner = e.mem.u32(SKIP_OWNER);
        if location != 0
            && !typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(skip_owner))
            )
            .into_ret()
            .bool()
        {
            let form_type = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(location))
            )
            .into_ret()
            .u32();
            match form_type.wrapping_sub(0x39) {
                0 => {
                    let interior = typed_call!(
                        crate::game_update::FAMILY,
                        0x0042_5fd0,
                        crate::game_update::frame::cell_is_interior(e, crate::word_as(location))
                    )
                    .into_ret()
                    .u8();
                    set_flag(e, this, 9, interior);
                }
                1..=7 | 0x30 => {
                    let interior = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_5d10,
                        crate::cell_refs::reference_streams::tes_object_refr_get_interior(
                            e,
                            crate::word_as(location)
                        )
                    )
                    .into_ret()
                    .u8();
                    set_flag(e, this, 9, interior);
                }
                _ => {}
            }
        }
        if flag(e, this, 9) {
            typed_call!(
                crate::interface::FAMILY,
                0x0078_cbd0,
                crate::interface::loading_menu::loading_menu_hide_all_but(
                    e,
                    crate::word_as(this),
                    crate::word_as(0xbu32),
                    crate::word_as(0u32)
                )
            );
            set_flag(e, this, 4, 0);
            let fade_in = now(e);
            e.set(this, LoadingMenu::uiFadeInComplete, fade_in);
            e.mem.set_u8(DO_TILE_UPDATE, 1);
        } else {
            typed_call!(
                crate::interface::FAMILY,
                0x0078_afa0,
                crate::interface::components::loadingmenu_invoke_argument(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u8)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0078_aec0,
                crate::interface::components::loadingmenu_invoke_skip_test(e, crate::word_as(this))
            );
        }
        decals_begin(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0078_a230,
            crate::interface::operations::loadingmenu_invoke_tile_show_frame(
                e,
                crate::word_as(this)
            )
        );
        decals_end(e);
    }
    let manager = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    e.vcall(manager, 0xac, &args![DECAL_TARGET]);
    let wheel_tile = tile(e, this, SLOT_WHEEL);
    if model_of(e, wheel_tile) != 0 {
        let scale = setting_float(e, SETTING_SCALE);
        let node = model_of(e, wheel_tile);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(scale))
        );
        let value_pointer = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_SCALE))
        )
        .into_ret()
        .u32();
        let value = e.mem.f32(value_pointer);
        set_tile_value(e, wheel_tile, 0x1004, value, 1);
        let node = model_of(e, wheel_tile);
        rotate_half_pi(e, node);
    } else {
        e.call(LOG_LINE, &args![0x12u32, WHEEL_WARNING]);
    }
    if !flag(e, this, 9) {
        let model_tile = tile(e, this, SLOT_MODEL);
        let model = model_of(e, model_tile);
        let slide_one = find_object(e, model, SLIDE_ONE);
        let as_node = e.vcall(slide_one, AS_NODE_SLOT, &args![]).u32();
        if as_node != 0 {
            let property = slide_property(e, as_node, true);
            e.set(this, LoadingMenu::pSlide1TSP, Ptr::new(property));
            let model = model_of(e, model_tile);
            let slide_two = find_object(e, model, SLIDE_TWO);
            let property = slide_property(e, slide_two, true);
            e.set(this, LoadingMenu::pSlide2TSP, Ptr::new(property));
        } else {
            let property = slide_property(e, slide_one, false);
            e.set(this, LoadingMenu::pSlide1TSP, Ptr::new(property));
            let model = model_of(e, model_tile);
            let slide_two = find_object(e, model, SLIDE_TWO);
            let property = slide_property(e, slide_two, false);
            e.set(this, LoadingMenu::pSlide2TSP, Ptr::new(property));
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0078_a5a0,
            crate::interface::loading_menu::loading_menu_make_load_screen_list(
                e,
                crate::word_as(this)
            )
        );
        if e.mem.u8(INITIAL_LOAD) == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0078_a280,
                crate::interface::loading_menu::fn_0078a280(
                    e,
                    crate::word_as(this),
                    crate::word_as(0)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0078_a9f0,
                crate::interface::loading_menu::fn_0078a9f0(e, crate::word_as(this))
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0078_a3e0,
                crate::interface::loading_menu::fn_0078a3e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(0)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0078_abd0,
                crate::interface::loading_menu::fn_0078abd0(e, crate::word_as(this))
            );
        }
        let slide_scale: f32 = e.global(SLIDE_SCALE);
        let node = model_of(e, model_tile);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(slide_scale))
        );
        let node = model_of(e, model_tile);
        rotate_half_pi(e, node);
        let width = e.call(REAL_SCREEN_WIDTH, &args![]).f32() as f64;
        let height = e.call(REAL_SCREEN_HEIGHT, &args![]).f32() as f64;
        set_tile_value(e, model_tile, 0x1004, (width / height) as f32, 1);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_0cc0,
            crate::dispatch::tile_3d::play(
                e,
                crate::word_as(model_tile),
                crate::word_as(SEQUENCE_INTRO)
            )
        );
        e.with_stack(12, |e, update_data| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update_data),
                    crate::word_as(0.0f32),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
            let node = model_of(e, model_tile);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
            );
        });
        typed_call!(
            crate::interface::FAMILY,
            0x0078_cc50,
            crate::interface::loading_menu::fn_0078cc50(e, crate::word_as(this))
        );
        e.set(this, LoadingMenu::uiFadeInComplete, 0);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0078_d080,
        crate::interface::loading_menu::loading_menu_show_changes(e)
    );
    let mut handled = false;
    if e.mem.u8(INITIAL_LOAD) != 0 || location == 0 {
        let instance = audio_instance(e);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x004f_1540,
            crate::dispatch::refs::extra_kind(e, crate::word_as(instance))
        )
        .into_ret()
        .bool()
        {
            let volume = setting_string(e, SETTING_MUSIC_VOLUME);
            if e.mem.i8(volume) == 0 {
                make_audio_multi_threaded(e, this);
                handled = true;
            }
        }
    }
    if !handled && e.mem.u8(INITIAL_LOAD) == 0 {
        let instance = audio_instance(e);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x004f_1540,
            crate::dispatch::refs::extra_kind(e, crate::word_as(instance))
        )
        .into_ret()
        .bool()
        {
            make_audio_multi_threaded(e, this);
            let instance = audio_instance(e);
            e.call(AUDIO_MUTE_TYPE, &args![instance, 2u32, 1000u32, 6000u32]);
        }
    }
    e.set(this, LoadingMenu::m_TileCrossFadeStartTime, 0);
    let model_tile = tile(e, this, SLOT_MODEL);
    let model = model_of(e, model_tile);
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(model), crate::word_as(1u32))
    );
}

/// Copies the tip tile `source` values `0xfa2` (minus 15.0) and `0xfb0`
/// (plus 30.0) to the matte tile `target`.
fn copy_tip_matte(e: &mut Engine, this: Ptr<LoadingMenu>, source: u32, target: u32) {
    let source = tile(e, this, source);
    let target = tile(e, this, target);
    let first = (tile_value(e, source, 0xfa2) as f64 - e.global::<f64>(MATTE_OFFSET_DOWN)) as f32;
    set_tile_value(e, target, 0xfa2, first, 1);
    let second = (tile_value(e, source, 0xfb0) as f64 + e.global::<f64>(MATTE_OFFSET_UP)) as f32;
    set_tile_value(e, target, 0xfb0, second, 1);
}

/// Starts the title music: formats `Data\Music\Special\%s.mp3` with the
/// title music setting and hands it to the music player.
fn start_title_music(e: &mut Engine) {
    e.with_stack(0x40, |e, buffer| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(0x40u32)
            )
        );
        let name = setting_string(e, SETTING_TITLE_MUSIC);
        e.call(SNPRINTF, &args![buffer, 0x40u32, MUSIC_PATH_FORMAT, name]);
        typed_call!(
            crate::interface::FAMILY,
            0x0076_1460,
            crate::interface::fields::creditsmenu_write_global_u8(e, crate::word_as(1u32))
        );
        typed_call!(
            crate::audio::FAMILY,
            0x0083_00c0,
            crate::audio::media::fn_008300c0(
                e,
                crate::word_as(8u32),
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0.0f32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::audio::FAMILY,
            0x0083_0660,
            crate::audio::media::fn_00830660(e)
        );
        let level: f32 = e.global(MUSIC_LEVEL);
        e.set_global(MUSIC_LEVEL_A, level);
        e.set_global(MUSIC_LEVEL_B, level);
    });
}

// Typed from 00789820
/// `LoadingMenu::Update` (Xbox PDB), no arguments: once per frame. Applies
/// the delayed tip matte copies, cross fades the two background tiles by the
/// time since `m_TileCrossFadeStartTime`, during the first 3 s starts the
/// title music on the initial load, afterwards swaps to the next load screen
/// when its time has come (or plays the next slide sequence), and finally
/// refreshes the wheel and the audio.
///
/// The wait for `0x011dea10` (while the initial load is shown and no swap
/// time is set) spins on `Sleep(5)`; it ends when the loading thread sets
/// the word, which a one-thread engine never does by itself.
pub fn loading_menu_update(e: &mut Engine, this: Ptr<LoadingMenu>) {
    e.mem.set_u8(DO_TILE_UPDATE, 1);
    let pending = e.get(this, LoadingMenu::m_DelayedTipMatteUpdate);
    if pending & 1 != 0 {
        e.set(this, LoadingMenu::m_DelayedTipMatteUpdate, pending & !1);
        copy_tip_matte(e, this, SLOT_TIP_A, SLOT_MATTE_A);
    }
    let pending = e.get(this, LoadingMenu::m_DelayedTipMatteUpdate);
    if pending & 2 != 0 {
        e.set(this, LoadingMenu::m_DelayedTipMatteUpdate, pending & !2);
        copy_tip_matte(e, this, SLOT_TIP_B, SLOT_MATTE_B);
    }
    let time = now(e);
    if !flag(e, this, 4) {
        let start = e.get(this, LoadingMenu::m_TileCrossFadeStartTime);
        let delta = time.wrapping_sub(start);
        let mut fade = (delta as f64 * e.global::<f64>(FADE_PER_MS)) as f32;
        if start == 0 {
            fade = 1.0;
        }
        fade = clamp_unit(e, fade);
        if e.get(this, LoadingMenu::m_SlideCount) % 2 == 0 {
            fade = (1.0 - fade as f64) as f32;
        }
        let incoming = clamp_unit(e, fade);
        let fade_a = tile(e, this, SLOT_FADE_A);
        if fade_a != 0 {
            let alpha = float_to_int(e, incoming as f64 * e.global::<f64>(BYTE_SCALE));
            set_tile_int(e, fade_a, 0xfa9, alpha);
        }
        let outgoing = clamp_unit(e, (1.0 - fade as f64) as f32);
        let fade_b = tile(e, this, SLOT_FADE_B);
        if fade_b != 0 {
            let alpha = float_to_int(e, outgoing as f64 * e.global::<f64>(BYTE_SCALE));
            set_tile_int(e, fade_b, 0xfa9, alpha);
        }
        let current = e.get(this, LoadingMenu::pCurrentLoadScreen).addr();
        e.inline_helper()
            .call(0x0078_afc0, &args![this, current, incoming, 1i32]);
        let next = e.get(this, LoadingMenu::pNextLoadScreen).addr();
        let next_screen = node_item(e, next);
        e.inline_helper()
            .call(0x0078_afc0, &args![this, next_screen, outgoing, 2i32]);
        e.mem.set_u8(DO_TILE_UPDATE, 1);
    }
    let elapsed = time.wrapping_sub(e.get(this, LoadingMenu::m_TileCrossFadeStartTime));
    if elapsed < 3000 {
        let wheel = tile(e, this, SLOT_WHEEL);
        // The title music starts once: with a music path set (first branch)
        // the movie player also starts it; with none (second branch) only the
        // music player does.
        let music_path_set = |e: &mut Engine| {
            let path = setting_string(e, SETTING_MUSIC_PATH);
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(path))
            )
            .into_ret()
            .u32()
                != 0
        };
        if e.mem.u8(INITIAL_LOAD) != 0
            && !flag(e, this, 0)
            && !playing_sequence(e)
            && music_path_set(e)
            && e.mem.u8(MUSIC_STARTED) == 0
        {
            start_title_music(e);
            let model_tile = tile(e, this, SLOT_MODEL);
            let model = model_of(e, model_tile);
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(model), crate::word_as(1u32))
            );
            let fade_a = tile(e, this, SLOT_FADE_A);
            set_tile_value(e, fade_a, 0xfa9, 0.0, 1);
            let full: f32 = e.global(ALPHA_FULL);
            let fade_b = tile(e, this, SLOT_FADE_B);
            set_tile_value(e, fade_b, 0xfa9, full, 1);
            let path = setting_string(e, SETTING_MUSIC_PATH);
            let player = e.mem.u32(MOVIE_PLAYER);
            typed_call!(
                crate::draw::FAMILY,
                0x00ec_16d0,
                crate::draw::movie::start_sequence(
                    e,
                    crate::word_as(player),
                    crate::word_as(path),
                    crate::word_as(0u32),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0.0f32)
                )
            );
            e.mem.set_u8(MUSIC_STARTED, 1);
            set_tile_int(e, wheel, 0xfa3, 1);
            e.mem.set_u8(DO_TILE_UPDATE, 1);
        } else if e.mem.u8(INITIAL_LOAD) != 0
            && !flag(e, this, 0)
            && !playing_sequence(e)
            && e.mem.u8(MUSIC_STARTED) == 0
            && !music_path_set(e)
        {
            start_title_music(e);
            e.mem.set_u8(MUSIC_STARTED, 1);
        }
    } else if e.get(this, LoadingMenu::uiNextBackgroundSwap) == 0 {
        if e.mem.u8(INITIAL_LOAD) != 0 {
            while e.mem.u32(TEXTURE_OWNER) == 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_fca0,
                    crate::dispatch::forward::forward_sleep_import(e, crate::word_as(5u32))
                );
            }
            let slide = e.get(this, LoadingMenu::pSlide1TSP).addr();
            typed_call!(
                crate::interface::FAMILY,
                0x0078_a3e0,
                crate::interface::loading_menu::fn_0078a3e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(slide)
                )
            );
        }
        if e.get(this, LoadingMenu::uiFadeInComplete) == 0 && flag(e, this, 4) {
            typed_call!(
                crate::interface::FAMILY,
                0x0078_cc50,
                crate::interface::loading_menu::fn_0078cc50(e, crate::word_as(this))
            );
        } else {
            let fade_in = now(e);
            e.set(this, LoadingMenu::uiFadeInComplete, fade_in);
        }
        let fade_in = e.get(this, LoadingMenu::uiFadeInComplete);
        e.set(this, LoadingMenu::uiNextBackgroundSwap, fade_in);
    } else if flag(e, this, 4) {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_cc50,
            crate::interface::loading_menu::fn_0078cc50(e, crate::word_as(this))
        );
    } else if !flag(e, this, 9) && now(e) >= e.get(this, LoadingMenu::uiNextBackgroundSwap) {
        swap_load_screen(e, this);
    }
    let wheel = tile(e, this, SLOT_WHEEL);
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_40a0,
        crate::dispatch::tile_graph::is_visible(e, crate::word_as(wheel))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_a230,
            crate::interface::operations::loadingmenu_invoke_tile_show_frame(
                e,
                crate::word_as(this)
            )
        );
    }
    let instance = audio_instance(e);
    e.call(AUDIO_FLUSH, &args![instance, 1u32]);
    typed_call!(
        crate::audio::FAMILY,
        0x0082_fb70,
        crate::audio::media::fn_0082fb70(e)
    );
}

fn playing_sequence(e: &mut Engine) -> bool {
    let player = e.mem.u32(MOVIE_PLAYER);
    typed_call!(
        crate::draw::FAMILY,
        0x00ec_17c0,
        crate::draw::movie::sequence_active(e, crate::word_as(player))
    )
    .into_ret()
    .bool()
}

/// The part of `Update` that runs when the swap time has come: with the
/// model tile's sequence finished it moves on to the next screen, otherwise
/// it plays the next slide sequence.
fn swap_load_screen(e: &mut Engine, this: Ptr<LoadingMenu>) {
    let model_tile = tile(e, this, SLOT_MODEL);
    if typed_call!(
        crate::interface::FAMILY,
        0x0078_a1f0,
        crate::interface::methods::loadingmenu_test_sequence_state(e, crate::word_as(model_tile))
    )
    .into_ret()
    .bool()
    {
        if e.mem.u8(INITIAL_LOAD) == 0 {
            let value_owner = e.mem.u32(VALUE_OWNER);
            let value = typed_call!(
                crate::multibound::FAMILY,
                0x0052_6ac0,
                crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(value_owner))
            )
            .into_ret()
            .f32() as f64;
            if value == e.global::<f64>(ZERO) && !xui_is_up(e) {
                let tip = tile(e, this, SLOT_TIP_A);
                if !flag(e, this, 3)
                    || typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1230,
                        crate::dispatch::tile::is_true(
                            e,
                            crate::word_as(tip),
                            crate::word_as(0xfa3u32)
                        )
                    )
                    .into_ret()
                    .bool()
                {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0078_a280,
                        crate::interface::loading_menu::fn_0078a280(
                            e,
                            crate::word_as(this),
                            crate::word_as(0)
                        )
                    );
                }
            }
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0078_a9f0,
            crate::interface::loading_menu::fn_0078a9f0(e, crate::word_as(this))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0078_a3e0,
            crate::interface::loading_menu::fn_0078a3e0(e, crate::word_as(this), crate::word_as(0))
        );
        let sequence = typed_call!(
            crate::sky::FAMILY,
            0x0063_9b40,
            crate::sky::precipitation::word_at_3c(e, crate::word_as(model_tile))
        )
        .into_ret()
        .u32();
        let target = typed_call!(
            crate::ai::FAMILY,
            0x009e_32d0,
            crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                e,
                crate::word_as(model_tile)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::game_update::FAMILY,
            0x0047_b220,
            crate::game_update::cell_frame::manager_finish_sequence(
                e,
                crate::word_as(target),
                crate::word_as(sequence),
                crate::word_as(0.0f32)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0078_abd0,
            crate::interface::loading_menu::fn_0078abd0(e, crate::word_as(this))
        );
        let next = e.get(this, LoadingMenu::pNextLoadScreen).addr();
        if e.mem.u8(INITIAL_LOAD) != 0 && next == load_screens(this) {
            set_flag(e, this, 0, 1);
        }
        return;
    }
    if e.mem.u8(INITIAL_LOAD) != 0 && flag(e, this, 0) {
        return;
    }
    if flag(e, this, 3) || flag(e, this, 8) {
        return;
    }
    let time = now(e);
    e.set(this, LoadingMenu::uiNextBackgroundSwap, time);
    typed_call!(
        crate::interface::FAMILY,
        0x0078_a1c0,
        crate::interface::loading_menu::fn_0078a1c0(e, crate::word_as(this), crate::word_as(1))
    );
    let sequence = if flag(e, this, 1) {
        SEQUENCE_ODD
    } else {
        SEQUENCE_EVEN
    };
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_0cc0,
        crate::dispatch::tile_3d::play(e, crate::word_as(model_tile), crate::word_as(sequence))
    )
    .into_ret()
    .bool()
    {
        let time = now(e);
        e.set(this, LoadingMenu::m_TileCrossFadeStartTime, time);
        let count = e.get(this, LoadingMenu::m_SlideCount);
        e.set(this, LoadingMenu::m_SlideCount, count.wrapping_add(1));
        if flag(e, this, 7) {
            let screens = typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(load_screens(this)))
            )
            .into_ret()
            .u32();
            set_flag(e, this, 8, (screens == 1) as u8);
            set_flag(e, this, 7, 0);
        }
        e.with_stack(12, |e, update_data| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update_data),
                    crate::word_as(0.0f32),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
            let node = model_of(e, model_tile);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
            );
        });
    } else {
        let sequence = if flag(e, this, 1) {
            SEQUENCE_ODD
        } else {
            SEQUENCE_EVEN
        };
        e.call(LOG_LINE, &args![SEQUENCE_WARNING, sequence]);
    }
}

// Typed from 0078a1c0
/// Toggles bit `bit` of the state word (`usFlags`).
pub fn fn_0078a1c0(e: &mut Engine, this: Ptr<LoadingMenu>, bit: u32) {
    let flags = e.get(this, LoadingMenu::usFlags);
    let toggled = flags ^ (1u32 << (bit & 31)) as u16;
    e.set(this, LoadingMenu::usFlags, toggled);
}

// Typed from 0078a280
/// Sets the description text of the next load screen on one of the two tip
/// tiles, alternating by `m_SlideCount`, and asks `Update` (bit 0 or 1 of
/// `m_DelayedTipMatteUpdate`) to copy it to the matte; also sets the
/// description tile from a setting. The word argument is not used. The name
/// hash it computes from the screen's name (times 33 plus the converted
/// character, modulo 100000) is not used either, but the conversion calls
/// are made.
pub fn fn_0078a280(e: &mut Engine, this: Ptr<LoadingMenu>, _unused_0: u32) {
    let next = e.get(this, LoadingMenu::pNextLoadScreen).addr();
    let screen = node_item(e, next);
    let mut name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(screen + 0x18))
    )
    .into_ret()
    .u32();
    let mut hash: u32 = 0;
    while e.mem.i8(name) != 0 {
        let character = e.mem.i8(name) as i32;
        let converted = typed_call!(
            crate::crt::FAMILY,
            0x00ec_67aa,
            crate::crt::string::tolower(e, crate::word_as(character))
        )
        .into_ret()
        .u32();
        hash = (hash << 5).wrapping_add(hash).wrapping_add(converted);
        name += 1;
    }
    let _name_hash = hash % 100_000;
    let (tip, bit) = if e.get(this, LoadingMenu::m_SlideCount) % 2 == 0 {
        (SLOT_TIP_A, 1)
    } else {
        (SLOT_TIP_B, 2)
    };
    let pending = e.get(this, LoadingMenu::m_DelayedTipMatteUpdate);
    e.set(this, LoadingMenu::m_DelayedTipMatteUpdate, pending | bit);
    let next = e.get(this, LoadingMenu::pNextLoadScreen).addr();
    let screen = node_item(e, next);
    // `TESDescription::GetText`-like: vtable slot 0x10 of the sub-object at
    // +0x24 with (0, 'DESC').
    let text = e
        .vcall(screen + 0x24, 0x10, &args![0u32, 0x4353_4544u32])
        .u32();
    let tip_tile = tile(e, this, tip);
    set_tile_string(e, tip_tile, 0xfc4, text, 1);
    let description = setting_string(e, SETTING_DESCRIPTION);
    let description_tile = tile(e, this, SLOT_DESCRIPTION);
    set_tile_string(e, description_tile, 0xfc4, description, 1);
    e.mem.set_u8(DO_TILE_UPDATE, 1);
}

// Typed from 0078a3e0
/// Loads the texture `Textures\<name of the next load screen>` into the next
/// ring-buffer slot of `m_pHoldTextures` (releasing the texture that slot
/// held) and applies it to the fading tile that is next (`+0xa8` for even
/// `m_SlideCount`, else `+0xac`; virtual slot `0x20` of that tile gives the
/// shader property). The word argument is overwritten before it is read. The
/// profiler guard (`00404eb0` with line `0x423`) is created and destroyed
/// around it.
pub fn fn_0078a3e0(e: &mut Engine, this: Ptr<LoadingMenu>, _unused_0: u32) {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0xdu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE_NAME),
                crate::word_as(0x423u32)
            )
        );
        let next = e.get(this, LoadingMenu::pNextLoadScreen).addr();
        let screen = node_item(e, next);
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(screen + 0x18))
        )
        .into_ret()
        .u32();
        e.call(
            STRING_FORMAT,
            &args![
                string_buffer(this),
                TEXTURE_PATH_FORMAT,
                TEXTURES_DIRECTORY,
                name
            ],
        );
        e.with_stack(4, |e, texture| {
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(texture),
                    crate::word_as(0u32)
                )
            );
            let path = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, string_buffer(this))
            );
            let owner = e.mem.u32(TEXTURE_OWNER);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_68c0,
                crate::cell_refs::tes::tes_create_texture_image(
                    e,
                    crate::word_as(owner),
                    crate::word_as(path),
                    crate::word_as(texture),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let index = e.get(this, LoadingMenu::m_nHoldTextureIndex);
            let slot = this.addr() + HOLD_TEXTURES + index * 4;
            let next_index = index.wrapping_add(1);
            e.set(this, LoadingMenu::m_nHoldTextureIndex, next_index);
            if next_index >= HOLD_TEXTURE_COUNT {
                e.set(this, LoadingMenu::m_nHoldTextureIndex, 0);
            }
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
                let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                typed_call!(
                    crate::render::FAMILY,
                    0x00a6_1f30,
                    crate::render::texture_palette::remove_texture(e, crate::word_as(held))
                );
            }
            let loaded = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(slot),
                    crate::word_as(loaded)
                )
            );
            let fading = if e.get(this, LoadingMenu::m_SlideCount) % 2 == 0 {
                tile(e, this, SLOT_FADE_A)
            } else {
                tile(e, this, SLOT_FADE_B)
            };
            let property = e.vcall(fading, 0x20, &args![]).u32();
            if property != 0 {
                let loaded = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
                typed_call!(
                    crate::shader::FAMILY,
                    0x00bb_7a10,
                    crate::shader::tile_property::set_texture(
                        e,
                        crate::word_as(property),
                        crate::word_as(loaded)
                    )
                );
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(texture))
            );
        });
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

/// A new temporary `TESLoadScreen` whose path is the text in `strBuffer`.
fn new_load_screen(e: &mut Engine, this: Ptr<LoadingMenu>) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(LOAD_SCREEN_SIZE))
    )
    .into_ret()
    .u32();
    let screen = if block != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x005a_66e0,
            crate::forms::lifecycle::tesloadscreen_tesloadscreen(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    let path = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, string_buffer(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(screen + 0x18),
            crate::word_as(path)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(screen))
    );
    screen
}

/// Appends `screen` to the menu's screen list with `add` (`LIST_ADD` or
/// `LIST_PUSH`, which take the address of a word holding the item).
fn add_load_screen(e: &mut Engine, this: Ptr<LoadingMenu>, add: u32, screen: u32) {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), screen);
        e.call(add, &args![load_screens(this), cell]);
    });
}

// Typed from 0078a5a0
/// `LoadingMenu::MakeLoadScreenList` (Xbox PDB): rebuilds `LoadScreens`.
/// A non-empty list is cleared first. On the initial load (and no XUI) it
/// builds one screen per setting from `Interface\Loading\<setting>.dds`
/// (or `Main` for the last), starting at the third when a music path is
/// set; otherwise it collects the candidates for the location and picks
/// from them (`BuildCandidateList`, `0078adc0`, once more without a
/// location when too few were found). An empty list gets one default
/// screen. Then the first screen becomes current and is shown (`0078b3f0`).
pub fn loading_menu_make_load_screen_list(e: &mut Engine, this: Ptr<LoadingMenu>) {
    let mut cleared = false;
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, load_screens(this))
    ) {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_a940,
            crate::interface::loading_menu::fn_0078a940(e, crate::word_as(this))
        );
        cleared = true;
    }
    let overlay = xui_is_up(e) || overlay_active(e);
    set_flag(e, this, 5, overlay as u8);
    if e.mem.u8(INITIAL_LOAD) != 0 && !xui_is_up(e) {
        let music = setting_string(e, SETTING_MUSIC_PATH);
        let start = if typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(music))
        )
        .into_ret()
        .u32()
            != 0
        {
            3
        } else {
            0
        };
        e.with_stack(4, |e, index| {
            e.mem.set_i32(index.addr(), start);
            while e.mem.i32(index.addr()) < 5 {
                let position = e.mem.i32(index.addr());
                let directory = if position == 4 {
                    MAIN_DIRECTORY
                } else {
                    LOADING_DIRECTORY
                };
                let name =
                    setting_string(e, SETTING_FIRST_SCREEN + position as u32 * SETTING_STRIDE);
                e.call(
                    STRING_FORMAT,
                    &args![string_buffer(this), SCREEN_PATH_FORMAT, directory, name],
                );
                let screen = new_load_screen(e, this);
                add_load_screen(e, this, LIST_ADD, screen);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0078_a910,
                    crate::interface::lifecycle::loadingmenu_get_field_1(
                        e,
                        crate::word_as(index.addr()),
                        crate::word_as(0u32)
                    )
                );
            }
        });
    } else {
        e.with_stack(0x10, |e, candidates| {
            typed_call!(
                crate::interface::FAMILY,
                0x0078_d880,
                crate::interface::lifecycle::loadingmenu_construct_2(e, crate::word_as(candidates))
            );
            e.call(BUILD_CANDIDATES, &args![this, candidates]);
            e.inline_helper()
                .call(0x0078_adc0, &engine_core::args![this, candidates.addr()]);
            if e.get(this, LoadingMenu::pLocation).addr() != 0 {
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x005a_e380,
                    crate::ai::vats::vats_get_count(e, crate::word_as(load_screens(this)))
                )
                .into_ret()
                .u32();
                let limit = setting_int(e, SETTING_MAX_SCREENS);
                if count < limit && !second_pass_held(e, this) {
                    e.set(this, LoadingMenu::pLocation, Ptr::NULL);
                    e.call(BUILD_CANDIDATES, &args![this, candidates]);
                    e.inline_helper()
                        .call(0x0078_adc0, &engine_core::args![this, candidates.addr()]);
                }
            }
            typed_call!(
                crate::interface::FAMILY,
                0x0078_d8b0,
                crate::interface::lifecycle::loadingmenu_destruct_2(e, crate::word_as(candidates))
            );
        });
    }
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, load_screens(this))
    ) {
        let name = setting_string(e, SETTING_FIRST_SCREEN);
        e.call(
            STRING_FORMAT,
            &args![string_buffer(this), LOADING_SCREEN_PATH_FORMAT, name],
        );
        let screen = new_load_screen(e, this);
        add_load_screen(e, this, LIST_PUSH, screen);
    }
    if cleared {
        let model_tile = tile(e, this, SLOT_MODEL);
        if !typed_call!(
            crate::interface::FAMILY,
            0x0078_a1f0,
            crate::interface::methods::loadingmenu_test_sequence_state(
                e,
                crate::word_as(model_tile)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::interface::FAMILY,
                0x0078_a3e0,
                crate::interface::loading_menu::fn_0078a3e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(0)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0078_abd0,
                crate::interface::loading_menu::fn_0078abd0(e, crate::word_as(this))
            );
        }
    }
    set_flag(e, this, 7, 1);
    let first = node_item(e, load_screens(this));
    e.set(this, LoadingMenu::pCurrentLoadScreen, Ptr::new(first));
    typed_call!(
        crate::interface::FAMILY,
        0x0078_bb40,
        crate::interface::operations::loadingmenu_invoke_p_current_load_screen(
            e,
            crate::word_as(this)
        )
    );
    let current = e.get(this, LoadingMenu::pCurrentLoadScreen).addr();
    typed_call!(
        crate::interface::FAMILY,
        0x0078_b3f0,
        crate::interface::loading_menu::fn_0078b3f0(
            e,
            crate::word_as(this),
            crate::word_as(current),
            crate::word_as(1)
        )
    );
}

/// Whether `MakeLoadScreenList`'s second pass (without the location) is held
/// back: the list lock (`0078a930`, at `0x78A79B`); with JIP LN's
/// `bLoadScreenFix` (O16) its seam's answer (non-zero: held) takes the
/// lock test's place, and with no answer the lock test stands.
fn second_pass_held(e: &mut Engine, this: Ptr<LoadingMenu>) -> bool {
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::LOAD_SCREEN_FIX != 0 {
        e.site(PICK_LOAD_SCREEN_SITE, &[this.addr()])
    } else {
        None
    };
    match jip {
        Some(held) => held != 0,
        None => engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_a930,
            crate::interface::fields::loadingmenu_read_list_locked(e)
        ),
    }
}

// Typed from 0078a940
/// Deletes the temporary load screens (flag `0x4000`, `004077c0`) of
/// `LoadScreens` through their virtual slot `0x10` (argument 1), frees the
/// list nodes and resets `pNextLoadScreen` to the list head.
pub fn fn_0078a940(e: &mut Engine, this: Ptr<LoadingMenu>) {
    let mut node = load_screens(this);
    while node != 0 {
        let screen = node_item(e, node);
        if screen == 0 {
            break;
        }
        if typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(screen))
        )
        .into_ret()
        .bool()
        {
            let screen = node_item(e, node);
            if screen != 0 {
                e.vcall(screen, 0x10, &args![1u32]);
            }
        }
        node = next_node(e, node);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(load_screens(this)))
    );
    e.set(
        this,
        LoadingMenu::pNextLoadScreen,
        Ptr::new(load_screens(this)),
    );
}

// Typed from 0078a9f0
/// Advances to the next load screen: the current one becomes the item of
/// `pNextLoadScreen`, which moves on (wrapping to the list head) and, when
/// its item is not null, `0078bb60` gets the former current screen.
pub fn fn_0078a9f0(e: &mut Engine, this: Ptr<LoadingMenu>) {
    let next = e.get(this, LoadingMenu::pNextLoadScreen).addr();
    let screen = node_item(e, next);
    e.set(this, LoadingMenu::pCurrentLoadScreen, Ptr::new(screen));
    let following = next_node(e, next);
    e.set(this, LoadingMenu::pNextLoadScreen, Ptr::new(following));
    if following == 0 {
        e.set(
            this,
            LoadingMenu::pNextLoadScreen,
            Ptr::new(load_screens(this)),
        );
    }
    let next = e.get(this, LoadingMenu::pNextLoadScreen).addr();
    if next != 0 {
        let item = node_item(e, next);
        if item != 0 {
            let current = e.get(this, LoadingMenu::pCurrentLoadScreen).addr();
            typed_call!(
                crate::interface::FAMILY,
                0x0078_bb60,
                crate::interface::menu_navigation::loadingmenu_update_load_screen_type_folded(
                    e,
                    crate::word_as(this),
                    crate::word_as(current)
                )
            );
        }
    }
}

// Typed from 0078abd0
/// Sets the next swap time to now plus an interval from the settings
/// (`0x011da190` while an XUI is up, `0x011da158` on the initial load, else
/// `0x011da1a0`), in seconds times 1000 truncated.
pub fn fn_0078abd0(e: &mut Engine, this: Ptr<LoadingMenu>) {
    let interval = if xui_is_up(e) {
        setting_float(e, SETTING_INTERVAL_XUI)
    } else if e.mem.u8(INITIAL_LOAD) != 0 {
        setting_float(e, SETTING_INTERVAL_INITIAL)
    } else {
        setting_float(e, SETTING_INTERVAL_DEFAULT)
    };
    let time = now(e);
    let milliseconds = (interval as f64 * e.global::<f64>(MS_PER_SECOND)) as i64;
    e.set(
        this,
        LoadingMenu::uiNextBackgroundSwap,
        time.wrapping_add(milliseconds as u32),
    );
}

/// The load screen `item`, or when null the current next screen's (else the
/// first of the list); null when there is none.
fn screen_or_default(e: &mut Engine, this: Ptr<LoadingMenu>, item: u32) -> u32 {
    if item != 0 {
        return item;
    }
    let next = e.get(this, LoadingMenu::pNextLoadScreen).addr();
    if next != 0 {
        node_item(e, next)
    } else {
        node_item(e, load_screens(this))
    }
}

/// Walks the `NiTPointerList` at offset `list` of the menu; for each
/// non-null tile sets its `0xfa3` value to 1 when it is 0, then calls
/// `0078ce10(this, tile, value)`.
fn fade_tile_list(e: &mut Engine, this: Ptr<LoadingMenu>, list: u32, value: f32) {
    let list = this.addr() + list;
    e.with_stack(4, |e, iterator| {
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.mem.set_u32(iterator.addr(), head);
        while e.mem.u32(iterator.addr()) != 0 {
            let element = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(iterator))
            )
            .into_ret()
            .u32();
            let tile = e.mem.u32(element);
            if tile != 0 {
                if tile_value(e, tile, 0xfa3) as f64 == e.global::<f64>(ZERO) {
                    set_tile_int(e, tile, 0xfa3, 1);
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0078_ce10,
                    crate::interface::loading_menu::fn_0078ce10(
                        e,
                        crate::word_as(this),
                        crate::word_as(tile),
                        crate::word_as(value)
                    )
                );
            }
        }
    });
}

// Typed from 0078b100
/// With `mode` 1: fades the tiles of `StatsTilesList` (`fade_tile_list`).
pub fn fn_0078b100(e: &mut Engine, this: Ptr<LoadingMenu>, value: f32, mode: i32) {
    if mode == 1 {
        fade_tile_list(e, this, LoadingMenu::StatsTilesList.off, value);
    }
}

// Typed from 0078b190
/// With `mode` 1: fades the tiles of `ObjectiveTilesList`.
pub fn fn_0078b190(e: &mut Engine, this: Ptr<LoadingMenu>, value: f32, mode: i32) {
    if mode == 1 {
        fade_tile_list(e, this, LoadingMenu::ObjectiveTilesList.off, value);
    }
}

// Typed from 0078b220
/// With `mode` 1: fades the tiles of `TipTilesList` and then the tile at
/// `+0xb8`; with `mode` 2 the tiles of `TipTilesList02` and then `+0xbc`.
pub fn fn_0078b220(e: &mut Engine, this: Ptr<LoadingMenu>, value: f32, mode: i32) {
    if mode == 1 {
        fade_tile_list(e, this, LoadingMenu::TipTilesList.off, value);
        let matte = tile(e, this, SLOT_MATTE_A);
        typed_call!(
            crate::interface::FAMILY,
            0x0078_ce10,
            crate::interface::loading_menu::fn_0078ce10(
                e,
                crate::word_as(this),
                crate::word_as(matte),
                crate::word_as(value)
            )
        );
    }
    if mode == 2 {
        fade_tile_list(e, this, LoadingMenu::TipTilesList02.off, value);
        let matte = tile(e, this, SLOT_MATTE_B);
        typed_call!(
            crate::interface::FAMILY,
            0x0078_ce10,
            crate::interface::loading_menu::fn_0078ce10(
                e,
                crate::word_as(this),
                crate::word_as(matte),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 0078b360
/// With `mode` 1: fades the tiles of `XPProgressTilesList`.
pub fn fn_0078b360(e: &mut Engine, this: Ptr<LoadingMenu>, value: f32, mode: i32) {
    if mode == 1 {
        fade_tile_list(e, this, LoadingMenu::XPProgressTilesList.off, value);
    }
}

// Typed from 0078b3f0
/// With tips enabled (bit 6): shows (`show` nonzero) the tile groups of
/// the load screen `item` (default as in `0078afc0`) by calling the four
/// group routines `0078b6a0`, `0078b650`, `0078b6f0` and `0078b7c0`: the
/// group of the screen's type gets `show`, the others the opposite (screen
/// type 2: `b6a0`, 4: `b650`, 3: `b6f0`, 1: `b7c0`; any other type hides
/// all). With `show` 0 all four get `show`.
pub fn fn_0078b3f0(e: &mut Engine, this: Ptr<LoadingMenu>, item: u32, show: u8) {
    if !flag(e, this, 6) {
        return;
    }
    let item = screen_or_default(e, this, item);
    if item == 0 {
        return;
    }
    let other = (show == 0) as u8;
    let groups = if show == 0 {
        [show; 4]
    } else {
        match typed_call!(
            crate::forms::FAMILY,
            0x005a_7130,
            crate::forms::load_screen::object_word(e, crate::word_as(item))
        )
        .into_ret()
        .u32()
        {
            1 => [other, other, other, show],
            2 => [show, other, other, other],
            3 => [other, other, show, other],
            4 => [other, show, other, other],
            _ => [0; 4],
        }
    };
    typed_call!(
        crate::interface::FAMILY,
        0x0078_b6a0,
        crate::interface::loading_menu::fn_0078b6a0(
            e,
            crate::word_as(this),
            crate::word_as(groups[0])
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0078_b650,
        crate::interface::loading_menu::fn_0078b650(
            e,
            crate::word_as(this),
            crate::word_as(groups[1])
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0078_b6f0,
        crate::interface::loading_menu::fn_0078b6f0(
            e,
            crate::word_as(this),
            crate::word_as(groups[2])
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0078_b7c0,
        crate::interface::loading_menu::fn_0078b7c0(
            e,
            crate::word_as(this),
            crate::word_as(groups[3])
        )
    );
}

// ----- second half: helpers -----

/// `FISTP` with the truncating rounding mode the compiler sets (control word
/// `| 0xc00`) into 32 bits: the integer indefinite `0x80000000` when the
/// value does not fit.
fn truncate_to_i32(value: f64) -> i32 {
    if value.is_nan() || value >= 2147483648.0 || value < -2147483648.0 {
        i32::MIN
    } else {
        value.trunc() as i32
    }
}

/// The same into 64 bits (`FISTP qword`), returning the low word the code
/// keeps: `0` (the low word of the indefinite `0x8000000000000000`) when the
/// value does not fit.
fn truncate_to_i64_low(value: f64) -> u32 {
    if value.is_nan() || value >= 9.223_372_036_854_776e18 || value < -9.223_372_036_854_776e18 {
        0
    } else {
        value.trunc() as i64 as u32
    }
}

/// Walks the `NiTPointerList` at `list` the way the game's loops do: the
/// head from `NiPointer` getter `00559450`, then the step `0057cbe0`, which
/// returns the address of the element and advances the iterator; `visit` gets
/// the element's word.
fn for_each_in_list(e: &mut Engine, list: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    e.with_stack(4, |e, iterator| {
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.mem.set_u32(iterator.addr(), head);
        while e.mem.u32(iterator.addr()) != 0 {
            let element = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(iterator))
            )
            .into_ret()
            .u32();
            let item = e.mem.u32(element);
            visit(e, item);
        }
    });
}

/// Sets value `0xfa3` of every tile of the list at offset `list` of the menu
/// to `value` (the walkers behind `0078b650`, `0078b6a0`, `0078b7c0`). The
/// game does not test the tiles for null here.
fn set_list_value(e: &mut Engine, this: Ptr<LoadingMenu>, list: u32, value: u8) {
    for_each_in_list(e, this.addr() + list, |e, item| {
        set_tile_int(e, item, 0xfa3, value as u32);
    });
}

/// `Tile::AddNeedsUpdate(8)` on `tile`.
fn add_needs_update(e: &mut Engine, tile: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(
            e,
            crate::word_as(tile),
            crate::word_as(8u32)
        )
    );
}

/// The data block word at `offset` (`LoadScreenDefaultProperties`-like block
/// of a load screen type, `0078bc60`).
fn data_word(e: &Engine, data: u32, offset: u32) -> u32 {
    e.mem.u32(data + offset)
}

/// The `float` of the data block at `offset`.
fn data_float(e: &Engine, data: u32, offset: u32) -> f32 {
    e.mem.f32(data + offset)
}

/// Sets the three `float` values `0xfb2`, `0xfb3`, `0xfb4` of `tile` from the
/// data block words at `+0x1c`, `+0x20`, `+0x24`.
fn set_block_values(e: &mut Engine, tile: u32, data: u32) {
    for (id, offset) in [(0xfb2u32, 0x1cu32), (0xfb3, 0x20), (0xfb4, 0x24)] {
        let value = data_float(e, data, offset);
        set_tile_value(e, tile, id, value, 1);
    }
}

/// `left`, `top`, `right`, `bottom` of the text window rectangle.
fn face_rect(e: &mut Engine, this: Ptr<LoadingMenu>) -> (i32, i32, i32, i32) {
    (
        e.get(this, LoadingMenu::faceLeft),
        e.get(this, LoadingMenu::faceTop),
        e.get(this, LoadingMenu::faceRight),
        e.get(this, LoadingMenu::faceBottom),
    )
}

/// The size `FontManager::CalculateStringDimensions` (`00a1b020`) writes into
/// a 12-byte block for `text` in the font `font`, wrapped at `width`; the
/// font manager is the global one (`005bd5b0`). Returns the three `float`s.
fn string_dimensions(e: &mut Engine, text: u32, font: u32, width: f32) -> [f32; 3] {
    e.with_stack(12, |e, out| {
        let manager = typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5b0,
            crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_b020,
            crate::dispatch::text_layout::manager_calculate_string_dimensions(
                e,
                crate::word_as(manager),
                crate::word_as(out),
                crate::word_as(text),
                crate::word_as(font),
                crate::word_as(width),
                crate::word_as(0u32)
            )
        );
        [
            e.mem.f32(out.addr()),
            e.mem.f32(out.addr() + 4),
            e.mem.f32(out.addr() + 8),
        ]
    })
}

// Typed from 0078b650
/// Sets value `0xfa3` of every tile of `StatsTilesList` to `value`.
pub fn fn_0078b650(e: &mut Engine, this: Ptr<LoadingMenu>, value: u8) {
    set_list_value(e, this, LoadingMenu::StatsTilesList.off, value);
}

// Typed from 0078b6a0
/// Sets value `0xfa3` of every tile of `ObjectiveTilesList` to `value`.
pub fn fn_0078b6a0(e: &mut Engine, this: Ptr<LoadingMenu>, value: u8) {
    set_list_value(e, this, LoadingMenu::ObjectiveTilesList.off, value);
}

// Typed from 0078b6f0
/// Sets value `0xfa3` of every non-null tile of `TipTilesList` and
/// `TipTilesList02` to `value`, then of the two matte tiles (`+0xb8`,
/// `+0xbc`, not tested for null).
pub fn fn_0078b6f0(e: &mut Engine, this: Ptr<LoadingMenu>, value: u8) {
    for list in [
        LoadingMenu::TipTilesList.off,
        LoadingMenu::TipTilesList02.off,
    ] {
        for_each_in_list(e, this.addr() + list, |e, item| {
            if item != 0 {
                set_tile_int(e, item, 0xfa3, value as u32);
            }
        });
    }
    let matte_a = tile(e, this, SLOT_MATTE_A);
    set_tile_int(e, matte_a, 0xfa3, value as u32);
    let matte_b = tile(e, this, SLOT_MATTE_B);
    set_tile_int(e, matte_b, 0xfa3, value as u32);
}

// Typed from 0078b7c0
/// Sets value `0xfa3` of every tile of `XPProgressTilesList` to `value`.
pub fn fn_0078b7c0(e: &mut Engine, this: Ptr<LoadingMenu>, value: u8) {
    set_list_value(e, this, LoadingMenu::XPProgressTilesList.off, value);
}

// Typed from 0078b810
/// Records the placement every attached tile has in the menu file into
/// `DefaultTileSettings` (one 0x18-byte record per slot): the truncated
/// values `0xfa1`, `0xfa2`, `0xfb0`, `0xfb1`, `0xfb9` (the last of them as
/// the word at `+0x10`), and the low byte of the truncated value `0xfb7`.
/// An empty slot gets `0, 0, 0, 0, 1` and the byte `4`.
pub fn fn_0078b810(e: &mut Engine, this: Ptr<LoadingMenu>) {
    for index in 0..TILE_COUNT as u32 {
        let (mut origin_x, mut origin_y, mut height, mut width) = (0u32, 0u32, 0u32, 0u32);
        let (mut font, mut justification) = (1u32, 4u8);
        let slot = tile(e, this, TILES + index * 4);
        if slot != 0 {
            let value = tile_value(e, slot, 0xfa1);
            origin_x = float_to_int(e, value as f64);
            let value = tile_value(e, slot, 0xfa2);
            origin_y = float_to_int(e, value as f64);
            let value = tile_value(e, slot, 0xfb0);
            height = float_to_int(e, value as f64);
            let value = tile_value(e, slot, 0xfb1);
            width = float_to_int(e, value as f64);
            let value = tile_value(e, slot, 0xfb9);
            font = float_to_int(e, value as f64);
            let value = tile_value(e, slot, 0xfb7);
            justification = truncate_to_i32(value as f64) as u8;
        }
        let record = this.addr() + DEFAULT_TILE_SETTINGS + index * DEFAULT_TILE_SETTINGS_STRIDE;
        e.mem.set_u32(record, origin_x);
        e.mem.set_u32(record + 4, origin_y);
        e.mem.set_u32(record + 8, height);
        e.mem.set_u32(record + 12, width);
        e.mem.set_u32(record + 16, font);
        e.mem.set_u8(record + 20, justification);
    }
}

// Typed from 0078b9b0
/// `LoadingMenu::CalcLoadScreenTypeTextWindowFaces` (Xbox PDB): converts the
/// text window of a load screen type (`data`: a flag word, then left, top,
/// width and height in the 1280 x 960 design space) into the screen
/// rectangle `rLoadScreenTypeTextWindowFaces`, clamped to the screen less
/// its insets. Logs a warning for null `data`. Nothing happens when the
/// flag word is 0. (The height is divided by the 1280 constant too, as the
/// code does.)
pub fn loading_menu_calc_load_screen_type_text_window_faces(
    e: &mut Engine,
    this: Ptr<LoadingMenu>,
    data: u32,
) {
    if data == 0 {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words NULL_DATA_WARNING);
        return;
    }
    let screen_width = typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    )
    .into_ret()
    .f32();
    let screen_height = typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    )
    .into_ret()
    .f32();
    let inset = typed_call!(
        crate::interface::FAMILY,
        0x0071_77c0,
        crate::interface::interface_manager_p2::fn_007177c0(e)
    )
    .into_ret()
    .f32();
    let max_right = (screen_width as f64 - inset as f64) as f32;
    let inset = typed_call!(
        crate::interface::FAMILY,
        0x0071_7820,
        crate::interface::control::interfacemanager_query_record(e)
    )
    .into_ret()
    .f32();
    let max_bottom = (screen_height as f64 - inset as f64) as f32;
    let design_width: f64 = e.global(DESIGN_WIDTH);
    let design_height: f64 = e.global(DESIGN_HEIGHT);
    let left =
        (x87_step(data_word(e, data, 4) as f64) / design_width * screen_width as f64).single();
    let top =
        (x87_step(data_word(e, data, 8) as f64) / design_height * screen_height as f64).single();
    let width =
        (x87_step(data_word(e, data, 12) as f64) / design_width * screen_width as f64).single();
    let height =
        (x87_step(data_word(e, data, 16) as f64) / design_width * screen_height as f64).single();
    if data_word(e, data, 0) == 0 {
        return;
    }
    let inset = typed_call!(
        crate::interface::FAMILY,
        0x0071_77c0,
        crate::interface::interface_manager_p2::fn_007177c0(e)
    )
    .into_ret()
    .f32();
    let value = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(left), crate::word_as(inset))
    )
    .into_ret()
    .f32();
    let result = float_to_int(e, value as f64);
    e.set(this, LoadingMenu::faceLeft, result as i32);
    let inset = typed_call!(
        crate::interface::FAMILY,
        0x0071_7820,
        crate::interface::control::interfacemanager_query_record(e)
    )
    .into_ret()
    .f32();
    let value = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(top), crate::word_as(inset))
    )
    .into_ret()
    .f32();
    let result = float_to_int(e, value as f64);
    e.set(this, LoadingMenu::faceTop, result as i32);
    let sum = (e.get(this, LoadingMenu::faceLeft) as f64 + width as f64) as f32;
    let value = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(sum), crate::word_as(max_right))
    )
    .into_ret()
    .f32();
    let result = float_to_int(e, value as f64);
    e.set(this, LoadingMenu::faceRight, result as i32);
    let sum = (e.get(this, LoadingMenu::faceTop) as f64 + height as f64) as f32;
    let value = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(sum), crate::word_as(max_bottom))
    )
    .into_ret()
    .f32();
    let result = float_to_int(e, value as f64);
    e.set(this, LoadingMenu::faceBottom, result as i32);
}

// Typed from 0078bc80
/// `LoadingMenu::InitStatsTilesSettings` (Xbox PDB): lays out the stats
/// screen from the settings block `data`. Places the stats area tile
/// (`+0xa4`) at the text window rectangle, sets the font, values and colour
/// of the two column tiles (`+0x6c`, `+0x70`; the second block of values goes
/// to `+0x6c` again, as the code does), then walks the children of both
/// columns together: while the row number is at most the count in `data+0x54`
/// the two children are put at the running y position (the area height
/// divided by the count per row) and shown, the others are hidden. Ends by
/// setting `0xffa` of the area tile and updating its rotation.
pub fn loading_menu_init_stats_tiles_settings(e: &mut Engine, this: Ptr<LoadingMenu>, data: u32) {
    let (left, top, right, bottom) = face_rect(e, this);
    let area = tile(e, this, SLOT_STATS_AREA);
    set_tile_value(e, area, 0xfa1, left as f32, 1);
    set_tile_value(e, area, 0xfb1, right.wrapping_sub(left) as f32, 1);
    set_tile_value(e, area, 0xfa2, top as f32, 1);
    set_tile_value(e, area, 0xfb0, bottom.wrapping_sub(top) as f32, 1);
    let column_a = tile(e, this, SLOT_STATS_COLUMN_A);
    let column_b = tile(e, this, SLOT_STATS_COLUMN_B);
    set_tile_int(e, column_a, 0xfb9, data_word(e, data, 0x18));
    set_block_values(e, column_a, data);
    set_tile_int(e, column_b, 0xfb9, data_word(e, data, 0x40));
    for (id, offset) in [(0xfb2u32, 0x44u32), (0xfb3, 0x48), (0xfb4, 0x4c)] {
        let value = data_float(e, data, offset);
        set_tile_value(e, column_a, id, value, 1);
    }
    let area_height = tile_value(e, area, 0xfb0);
    let count = data_word(e, data, 0x54);
    let step = (area_height as f64 / count as f64) as f32;
    let mut y = 0.0f32;
    let mut row = 1u32;
    e.with_stack(8, |e, iterators| {
        let first_a = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, column_a + 4));
        let first_b = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, column_b + 4));
        e.mem.set_u32(iterators.addr(), first_a);
        e.mem.set_u32(iterators.addr() + 4, first_b);
        while e.mem.u32(iterators.addr()) != 0 && e.mem.u32(iterators.addr() + 4) != 0 {
            let item = typed_call!(
                crate::magic::FAMILY,
                0x0068_3520,
                crate::magic::methods::bstempeffectdebris_get_step(
                    e,
                    crate::word_as(column_a + 4),
                    crate::word_as(iterators.addr())
                )
            )
            .into_ret()
            .u32();
            let child_a = e.mem.u32(item);
            let item = typed_call!(
                crate::magic::FAMILY,
                0x0068_3520,
                crate::magic::methods::bstempeffectdebris_get_step(
                    e,
                    crate::word_as(column_b + 4),
                    crate::word_as(iterators.addr() + 4)
                )
            )
            .into_ret()
            .u32();
            let child_b = e.mem.u32(item);
            if child_a != 0 && child_b != 0 {
                let shown = row <= count;
                if shown {
                    set_tile_value(e, child_a, 0xfa2, y, 1);
                    set_tile_value(e, child_b, 0xfa2, y, 1);
                    y = (y as f64 + step as f64) as f32;
                    add_needs_update(e, child_a);
                    add_needs_update(e, child_b);
                    row += 1;
                }
                set_tile_int(e, child_a, 0xfa3, shown as u32);
                set_tile_int(e, child_b, 0xfa3, shown as u32);
            }
        }
    });
    let rotation = data_float(e, data, 0x14);
    set_tile_value(e, area, 0xffa, rotation, 1);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_b520,
        crate::dispatch::tile_graph::recursive_rotation_update(e, crate::word_as(area))
    );
}

// Typed from 0078bf80
/// Lays out the objective screen from the settings block `data`: for each
/// tile of `ObjectiveTilesList`, the tile at `+0x94` gets the text window's
/// x (by justification `data+0x28`: 1 left, 2 centre, 4 right), width,
/// `0xfba` (its own width), y, font `data+0x18`, justification, the block
/// values and `0xff5 = -1`, and an update; the tile at `+0x34` gets only its
/// y from the height `CalculateStringDimensions` measures for the text of
/// the setting `011d40f0` in that font and the window width. The rotation
/// (`data+0x14`) of the `+0x94` tile is set last.
pub fn fn_0078bf80(e: &mut Engine, this: Ptr<LoadingMenu>, data: u32) {
    // The font object of the type (`005bd5b0`'s table indexed by `data+0x18`)
    // is read for its value `00759450` (`float` at +0x2c); the result is not
    // used afterwards.
    let manager = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5b0,
        crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
    )
    .into_ret()
    .u32();
    let font = e
        .mem
        .u32(manager.wrapping_add(data_word(e, data, 0x18).wrapping_mul(4)));
    typed_call!(
        crate::interface::FAMILY,
        0x0075_9450,
        crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(font))
    );
    let objective = tile(e, this, SLOT_OBJECTIVE);
    let status = tile(e, this, SLOT_STATUS_TEXT);
    for_each_in_list(
        e,
        this.addr() + LoadingMenu::ObjectiveTilesList.off,
        |e, item| {
            if item == 0 {
                return;
            }
            let (left, top, right, _) = face_rect(e, this);
            let width = right.wrapping_sub(left);
            if item == objective {
                let mut x = 0.0f32;
                match data_word(e, data, 0x28) {
                    1 => x = left as f32,
                    2 => {
                        let half: f64 = e.global(TWO);
                        x = (x87_step(left as f64) + x87_step(width as f64) / half).single();
                    }
                    4 => x = right as f32,
                    _ => {}
                }
                set_tile_value(e, item, 0xfa1, x, 1);
                set_tile_value(e, item, 0xfb1, width as f32, 1);
                let own_width = tile_value(e, item, 0xfb1);
                set_tile_value(e, item, 0xfba, own_width, 1);
                set_tile_value(e, item, 0xfa2, top as f32, 1);
                set_tile_int(e, item, 0xfb9, data_word(e, data, 0x18));
                let justification = data_word(e, data, 0x28);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_5c60,
                    crate::interface::interface_manager::fn_00715c60(
                        e,
                        crate::word_as(item),
                        crate::word_as(0xfb7u32),
                        crate::word_as(justification)
                    )
                );
                set_block_values(e, item, data);
                set_tile_int(e, item, 0xff5, 0xffff_ffff);
                add_needs_update(e, item);
            } else if item == status {
                let text = setting_string(e, SETTING_TEXT_60);
                let font = data_word(e, data, 0x18);
                let size = string_dimensions(e, text, font, width as f32);
                set_tile_value(e, item, 0xfa2, size[1], 1);
            }
        },
    );
    let objective = tile(e, this, SLOT_OBJECTIVE);
    let rotation = data_float(e, data, 0x14);
    set_tile_value(e, objective, 0xffa, rotation, 1);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_b520,
        crate::dispatch::tile_graph::recursive_rotation_update(e, crate::word_as(objective))
    );
}

// Typed from 0078c210
/// Lays out the experience screen from the settings block `data`, for each
/// tile of `XPProgressTilesList`: the bar tile (`+0x68`) gets the window's
/// x, width, `0xfba`, y and height from the rectangle (less its own x and y);
/// the text tile (`+0x64`) gets x (by justification `data+0x28`: 1 at 0,
/// 2 half the width, 4 the width), the justification value, the font, the
/// width, `0xfba` and the height of the text of setting `011d2358`; the
/// tile at `+0x50` gets the x of the first number (`0x1005` printed with
/// `%d`) and a width that leaves room for the second (`0x1006`). Every tile
/// but the bar then gets the block values, `0xff5 = -1` and an update. The
/// rotation (`data+0x14`) of the bar tile is set last.
pub fn fn_0078c210(e: &mut Engine, this: Ptr<LoadingMenu>, data: u32) {
    let bar = tile(e, this, SLOT_XP_BAR);
    let text_tile = tile(e, this, SLOT_XP_TEXT);
    let numbers = tile(e, this, SLOT_SCALED);
    for_each_in_list(
        e,
        this.addr() + LoadingMenu::XPProgressTilesList.off,
        |e, item| {
            if item == 0 {
                return;
            }
            let (left, top, right, bottom) = face_rect(e, this);
            let width = right.wrapping_sub(left);
            if item == bar {
                set_tile_value(e, item, 0xfa1, left as f32, 1);
                let x = tile_value(e, item, 0xfa1);
                set_tile_value(e, item, 0xfb1, (right as f64 - x as f64) as f32, 1);
                let own_width = tile_value(e, item, 0xfb1);
                set_tile_value(e, item, 0xfba, own_width, 1);
                set_tile_value(e, item, 0xfa2, top as f32, 1);
                let y = tile_value(e, item, 0xfa2);
                set_tile_value(e, item, 0xfb0, (bottom as f64 - y as f64) as f32, 1);
                return;
            }
            if item == text_tile {
                let mut x = 0.0f32;
                match data_word(e, data, 0x28) {
                    1 => x = 0.0,
                    2 => {
                        let half: f64 = e.global(TWO);
                        x = (x87_step(width as f64) / half).single();
                    }
                    4 => x = width as f32,
                    _ => {}
                }
                set_tile_value(e, item, 0xfa1, x, 1);
                let justification = data_word(e, data, 0x28);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_5c60,
                    crate::interface::interface_manager::fn_00715c60(
                        e,
                        crate::word_as(item),
                        crate::word_as(0xfb7u32),
                        crate::word_as(justification)
                    )
                );
                set_tile_int(e, item, 0xfb9, data_word(e, data, 0x18));
                set_tile_value(e, item, 0xfb1, width as f32, 1);
                let own_width = tile_value(e, item, 0xfb1);
                set_tile_value(e, item, 0xfba, own_width, 1);
                let wrap = tile_value(e, item, 0xfba);
                let text = setting_string(e, SETTING_TEXT_64);
                let font = data_word(e, data, 0x18);
                let size = string_dimensions(e, text, font, wrap);
                set_tile_value(e, item, 0xfb0, size[1], 1);
            } else if item == numbers {
                let first = tile_value(e, item, 0x1005);
                let first_number = truncate_to_i64_low(first as f64);
                let first_width = e.with_stack(0x104, |e, buffer| {
                    e.call(SNPRINTF, &args![buffer, 0x104u32, INT_FORMAT, first_number]);
                    let wrap = tile_value(e, item, 0xfba);
                    let font = data_word(e, data, 0x18);
                    string_dimensions(e, buffer.addr(), font, wrap)[0]
                });
                set_tile_value(e, item, 0xfa1, first_width, 1);
                let second = tile_value(e, item, 0x1006);
                let second_number = truncate_to_i64_low(second as f64);
                let second_width = e.with_stack(0x104, |e, buffer| {
                    e.call(
                        SNPRINTF,
                        &args![buffer, 0x104u32, INT_FORMAT, second_number],
                    );
                    let half: f64 = e.global(TWO);
                    let wrap = ((x87_step(width as f64) - first_width as f64) / half).single();
                    let font = data_word(e, data, 0x18);
                    string_dimensions(e, buffer.addr(), font, wrap)[0]
                });
                let remaining = ((x87_step(width as f64)
                    - (x87_step(first_width as f64) + first_width as f64))
                    - second_width as f64)
                    .single();
                set_tile_value(e, item, 0xfb1, remaining, 1);
            }
            set_block_values(e, item, data);
            set_tile_int(e, item, 0xff5, 0xffff_ffff);
            add_needs_update(e, item);
        },
    );
    let bar = tile(e, this, SLOT_XP_BAR);
    let rotation = data_float(e, data, 0x14);
    set_tile_value(e, bar, 0xffa, rotation, 1);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_b520,
        crate::dispatch::tile_graph::recursive_rotation_update(e, crate::word_as(bar))
    );
}

/// Puts one tip tile at the text window: x by justification `data+0x28`
/// (1 left, 2 centre, 4 right), the window width and height, y, the rotation
/// (`data+0x14`), the font, the justification value, the block values,
/// `0xff5 = -1` and an update.
fn place_tip_tile(e: &mut Engine, this: Ptr<LoadingMenu>, data: u32, item: u32) {
    let (left, top, right, bottom) = face_rect(e, this);
    let mut x = 0.0f32;
    match data_word(e, data, 0x28) {
        1 => x = left as f32,
        2 => {
            let half: f64 = e.global(TWO);
            x = (x87_step(left as f64) + x87_step(right.wrapping_sub(left) as f64) / half).single();
        }
        4 => x = right as f32,
        _ => {}
    }
    set_tile_value(e, item, 0xfa1, x, 1);
    set_tile_value(e, item, 0xfb1, right.wrapping_sub(left) as f32, 1);
    let width = tile_value(e, item, 0xfb1);
    set_tile_value(e, item, 0xfba, width, 1);
    set_tile_value(e, item, 0xfa2, top as f32, 1);
    let y = tile_value(e, item, 0xfa2);
    set_tile_value(e, item, 0xfb0, (bottom as f64 - y as f64) as f32, 1);
    let height = tile_value(e, item, 0xfb0);
    set_tile_value(e, item, 0xfbb, height, 1);
    let rotation = data_float(e, data, 0x14);
    set_tile_value(e, item, 0xffa, rotation, 1);
    set_tile_int(e, item, 0xfb9, data_word(e, data, 0x18));
    let justification = data_word(e, data, 0x28);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(item),
            crate::word_as(0xfb7u32),
            crate::word_as(justification)
        )
    );
    set_block_values(e, item, data);
    set_tile_int(e, item, 0xff5, 0xffff_ffff);
    add_needs_update(e, item);
}

// Typed from 0078c770
/// Lays out the tip screen from the settings block `data`: every non-null
/// tile of `TipTilesList` and then of `TipTilesList02` is placed at the text
/// window (`place_tip_tile`).
pub fn fn_0078c770(e: &mut Engine, this: Ptr<LoadingMenu>, data: u32) {
    for list in [
        LoadingMenu::TipTilesList.off,
        LoadingMenu::TipTilesList02.off,
    ] {
        for_each_in_list(e, this.addr() + list, |e, item| {
            if item != 0 {
                place_tip_tile(e, this, data, item);
            }
        });
    }
}

// Typed from 0078cbd0
/// `LoadingMenu::HideAllBut` (Xbox PDB): sets value `0xfa3` of every attached
/// tile slot to 1 for the slot `selected` (and, for `selected` 0, also
/// slots `0x20` and `0x21`) and to 0 for the others (without the update
/// flag, and without testing the slots for null), then sets state bit 6 to
/// `value`.
pub fn loading_menu_hide_all_but(e: &mut Engine, this: Ptr<LoadingMenu>, selected: i32, value: u8) {
    for index in 0..TILE_COUNT {
        let shown = index == selected || (selected == 0 && (index == 0x20 || index == 0x21));
        let slot = tile(e, this, TILES + index as u32 * 4);
        set_tile_value(e, slot, 0xfa3, shown as u32 as f32, 0);
    }
    set_flag(e, this, 6, value);
}

// Typed from 0078cc50
/// One step of the fade-in of the menu tile. The first call computes the fade
/// duration (value `0xfc1` of the menu tile times 1000) into a function-local
/// `static float`. While `uiFadeInComplete` is 0 it is set: when the rendered
/// texture exists or this is the initial load, the texture is given to the
/// fade image tile and the end is now plus the duration; else the end is now.
/// Before the end the menu tile is faded (`0078ce10`) by 1 - remaining /
/// duration; at the end it is set to 1, state bit 4 is cleared and
/// `m_SlideCount` is incremented.
pub fn fn_0078cc50(e: &mut Engine, this: Ptr<LoadingMenu>) {
    if e.global::<u32>(FADE_DURATION_GUARD) & 1 == 0 {
        let guard: u32 = e.global(FADE_DURATION_GUARD);
        e.set_global(FADE_DURATION_GUARD, guard | 1);
        let menu_tile = e.get(this, LoadingMenu::pMenu).addr();
        let seconds = tile_value(e, menu_tile, 0xfc1);
        let thousand: f64 = e.global(MS_PER_SECOND);
        e.set_global(
            FADE_DURATION,
            (x87_step(seconds as f64) * thousand).single(),
        );
    }
    if e.get(this, LoadingMenu::uiFadeInComplete) == 0 {
        let owner = e.mem.u32(OVERLAY_OWNER);
        let texture = typed_call!(
            crate::interface::FAMILY,
            0x0078_cdf0,
            crate::interface::methods::loadingmenu_get_texture(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        if texture != 0 || e.mem.u8(INITIAL_LOAD) != 0 {
            let owner = e.mem.u32(OVERLAY_OWNER);
            let texture = typed_call!(
                crate::interface::FAMILY,
                0x0078_cdf0,
                crate::interface::methods::loadingmenu_get_texture(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            let image = tile(e, this, SLOT_FADE_IMAGE);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a2_0610,
                crate::dispatch::tile_image::set_source_texture(
                    e,
                    crate::word_as(image),
                    crate::word_as(texture)
                )
            );
            let ticks = now(e);
            let duration: f32 = e.global(FADE_DURATION);
            let end = truncate_to_i64_low((x87_step(ticks as f64) + duration as f64).value());
            e.set(this, LoadingMenu::uiFadeInComplete, end);
        } else {
            let ticks = now(e);
            e.set(this, LoadingMenu::uiFadeInComplete, ticks);
        }
    }
    let ticks = now(e);
    let end = e.get(this, LoadingMenu::uiFadeInComplete);
    let menu_tile = e.get(this, LoadingMenu::pMenu).addr();
    if ticks < end {
        let ticks = now(e);
        let remaining = end.wrapping_sub(ticks);
        let duration: f32 = e.global(FADE_DURATION);
        let value = (x87_step(1.0) - x87_step(remaining as f64) / duration as f64).single();
        typed_call!(
            crate::interface::FAMILY,
            0x0078_ce10,
            crate::interface::loading_menu::fn_0078ce10(
                e,
                crate::word_as(this),
                crate::word_as(menu_tile),
                crate::word_as(value)
            )
        );
    } else {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_ce10,
            crate::interface::loading_menu::fn_0078ce10(
                e,
                crate::word_as(this),
                crate::word_as(menu_tile),
                crate::word_as(1.0)
            )
        );
        set_flag(e, this, 4, 0);
        let count = e.get(this, LoadingMenu::m_SlideCount);
        e.set(this, LoadingMenu::m_SlideCount, count.wrapping_add(1));
    }
}

// Typed from 0078ce10
/// Fades `tile` and its children to `value` (clamped to 0..1, through the
/// min/max helpers). Nothing for a null tile or the tile at `+0xac`. A tile
/// of type `0x388` (virtual slot `0xc`) is faded through its model
/// (`0078cf10`); any other gets value `0xfa9` = `value * 255` (inverted
/// first when it is the tile at `+0x58`), `bDoTileUpdate` is set and the
/// children are faded the same way.
pub fn fn_0078ce10(e: &mut Engine, this: Ptr<LoadingMenu>, item: u32, value: f32) {
    if item == 0 || item == tile(e, this, SLOT_FADE_B) {
        return;
    }
    let value = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(value), crate::word_as(1.0f32))
    )
    .into_ret()
    .f32();
    let mut value = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(value), crate::word_as(0.0f32))
    )
    .into_ret()
    .f32();
    if e.vcall(item, TILE_TYPE_SLOT, &args![]).u32() == MODEL_TILE_TYPE {
        let model = model_of(e, item);
        typed_call!(
            crate::interface::FAMILY,
            0x0078_cf10,
            crate::interface::loading_menu::fn_0078cf10(
                e,
                crate::word_as(this),
                crate::word_as(model),
                crate::word_as(value)
            )
        );
        return;
    }
    if item == tile(e, this, SLOT_FADE_IMAGE) {
        value = (1.0 - value as f64) as f32;
    }
    let scale: f64 = e.global(BYTE_SCALE);
    set_tile_value(e, item, 0xfa9, (value as f64 * scale) as f32, 1);
    e.mem.set_u8(DO_TILE_UPDATE, 1);
    let list = item + 4;
    e.with_stack(4, |e, iterator| {
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.mem.set_u32(iterator.addr(), head);
        while e.mem.u32(iterator.addr()) != 0 {
            let element = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(iterator))
            )
            .into_ret()
            .u32();
            let child = e.mem.u32(element);
            typed_call!(
                crate::interface::FAMILY,
                0x0078_ce10,
                crate::interface::loading_menu::fn_0078ce10(
                    e,
                    crate::word_as(this),
                    crate::word_as(child),
                    crate::word_as(value)
                )
            );
        }
    });
}

// Typed from 0078cf10
/// Passes `value` to the shader property of `node` and, first, of every child
/// when the node's cast (virtual slot `0xc`) gives a node. The property is
/// looked up (`NiAVObject::GetProperty`) with the id `00438220` when the
/// object's slot `0x18` answers non-null.
pub fn fn_0078cf10(e: &mut Engine, _this: Ptr<LoadingMenu>, node: u32, value: f32) {
    if node == 0 {
        return;
    }
    let children = e.vcall(node, AS_NODE_SLOT, &args![]).u32();
    let mut index = 0u32;
    while children != 0
        && index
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
            crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))
        )
        .addr();
        typed_call!(
            crate::interface::FAMILY,
            0x0078_cf10,
            crate::interface::loading_menu::fn_0078cf10(
                e,
                crate::word_as(_this),
                crate::word_as(child),
                crate::word_as(value)
            )
        );
        index += 1;
    }
    if e.vcall(node, HAS_PROPERTY_SLOT, &args![]).u32() != 0 {
        let property_id = typed_call!(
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
                crate::word_as(node),
                crate::word_as(property_id)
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
                    crate::word_as(value)
                )
            );
        }
    }
}

// Typed from 0078d080
/// `LoadingMenu::ShowChanges` (Xbox PDB): redraws the loading menu from the
/// background thread. Between the decal manager's begin and end calls it
/// takes the render section (`0044b130` on `00713d70`'s object) and the
/// redraw critical section `011f4380`; when it cannot, it releases what it
/// has and stops. When tiles changed (`bDoTileUpdate`) it needs the redraw
/// lock `011f4480` too (`0078d1f0`). It then updates all tiles (when they
/// changed), flushes, steps both render stages 1 to 22 of the render
/// system, renders the scene with the redraw flag set, and releases the
/// locks.
pub fn loading_menu_show_changes(e: &mut Engine) {
    decals_begin(e);
    let section = typed_call!(
        crate::interface::FAMILY,
        0x0071_3d70,
        crate::interface::fields::interfacemanager_return_constant(e)
    )
    .into_ret()
    .u32();
    if !typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b130,
        crate::cell_refs::methods::modelloader_test_try_enter_critical_section(
            e,
            crate::word_as(section)
        )
    )
    .into_ret()
    .bool()
    {
        decals_end(e);
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0078_d1d0,
        crate::dispatch::forward::loadingmenu_forward_try_enter_critical_section(
            e,
            crate::word_as(Ptr::<()>::new(REDRAW_SECTION))
        )
    )
    .into_ret()
    .i32()
        == 0
    {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_f1f0,
            crate::main_unit::lifecycle::invoke_leave_critical_section(e, crate::word_as(section))
        );
        decals_end(e);
        return;
    }
    if e.mem.u8(DO_TILE_UPDATE) != 0
        && !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_d1f0,
            crate::interface::operations::loadingmenu_test_redraw_lock(e)
        )
    {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_f1f0,
            crate::main_unit::lifecycle::invoke_leave_critical_section(
                e,
                crate::word_as(REDRAW_SECTION)
            )
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_f1f0,
            crate::main_unit::lifecycle::invoke_leave_critical_section(e, crate::word_as(section))
        );
        decals_end(e);
        return;
    }
    if e.mem.u8(DO_TILE_UPDATE) != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4200,
            crate::dispatch::tile_graph::update_all(e, crate::word_as(1u32))
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_2530,
            crate::game_update::tes_cells::unlock_cleanup(e)
        );
    }
    let system = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_2f30,
        crate::shader::tasks::start_threads(e, crate::word_as(system))
    );
    for stage in 1..0x17u32 {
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
                crate::word_as(stage)
            )
        );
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
                crate::word_as(stage)
            )
        );
    }
    e.mem.set_u8(REDRAWING, 1);
    let player = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_3fb0,
        crate::interface::interface_manager::fn_00713fb0(
            e,
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u8(REDRAWING, 0);
    let system = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_2fa0,
        crate::shader::tasks::wait_threads(e, crate::word_as(system))
    );
    decals_end(e);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(e, crate::word_as(section))
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(
            e,
            crate::word_as(REDRAW_SECTION)
        )
    );
}

// Typed from 0078d490
/// `LoadingMenuThread::ThreadProc` (Xbox PDB): the loop of the background
/// thread; returns 0 once `bExit` is set. Each round: sleeps until the
/// scheduled tick when it is ahead; then, unless asked to suspend, schedules
/// the next round 0x32 ms ahead. When asked to suspend (`bFlagSuspend`), and
/// not (during the initial load, with the string setting `011ded5c` empty,
/// and `0078a1f0` true for the model tile of the menu), it releases the main
/// semaphore, sets `bFlagSuspended`, waits on its own semaphore, restores
/// priority -1 and clears `bFlagSuspended`. Every round ends with
/// `Update` on the menu and `ShowChanges`.
pub fn loading_menu_thread_thread_proc(e: &mut Engine, this: Ptr<LoadingMenuThread>) -> u32 {
    let mut next_round = now(e);
    loop {
        if e.get(this, LoadingMenuThread::bExit) == 1 {
            return 0;
        }
        if now(e) < next_round {
            let ticks = now(e);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_fca0,
                crate::dispatch::forward::forward_sleep_import(
                    e,
                    crate::word_as(next_round.wrapping_sub(ticks))
                )
            );
        }
        let mut suspend = e.get(this, LoadingMenuThread::bFlagSuspend) != 0;
        if suspend && e.mem.u8(INITIAL_LOAD) != 0 {
            let text = setting_string(e, SETTING_MUSIC_VOLUME);
            if e.mem.u8(text) as i8 == 0 {
                let menu = e.mem.u32(MENU_INSTANCE);
                let model_tile = e.mem.u32(menu + SLOT_MODEL);
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0078_a1f0,
                    crate::interface::methods::loadingmenu_test_sequence_state(
                        e,
                        crate::word_as(model_tile)
                    )
                )
                .into_ret()
                .bool()
                {
                    suspend = false;
                }
            }
        }
        if suspend {
            e.call(SEMAPHORE_RELEASE, &args![this.addr() + MAIN_SEMAPHORE]);
            e.set(this, LoadingMenuThread::bFlagSuspended, 1u8);
            e.call(SEMAPHORE_WAIT, &args![this.addr() + BACKGROUND_SEMAPHORE]);
            typed_call!(
                crate::bs_core::FAMILY,
                0x00aa_6560,
                crate::bs_core::bsthread_xenon::bs_thread_set_thread_priority(
                    e,
                    crate::word_as(this),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            e.set(this, LoadingMenuThread::bFlagSuspended, 0u8);
        } else {
            next_round = now(e).wrapping_add(0x32);
        }
        let menu = Ptr::<LoadingMenu>::new(e.mem.u32(MENU_INSTANCE));
        typed_call!(
            crate::interface::FAMILY,
            0x0078_9820,
            crate::interface::loading_menu::loading_menu_update(e, crate::word_as(menu))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0078_d080,
            crate::interface::loading_menu::loading_menu_show_changes(e)
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0078_87a0, fn_007887a0(Ptr<LoadingMenu>)),
        entry!(0x0078_8f30, fn_00788f30(Ptr<LoadingMenu>)),
        entry!(0x0078_8f80, fn_00788f80(Ptr<LoadingMenu>)),
        entry!(0x0078_8fe0, fn_00788fe0(Ptr<LoadingMenu>)),
        entry!(0x0078_9080, fn_00789080(Ptr<LoadingMenu>)),
        entry!(0x0078_90e0, loading_menu_create_impl(Ptr<LoadingMenu>, u32)),
        entry!(0x0078_9820, loading_menu_update(Ptr<LoadingMenu>)),
        entry!(0x0078_a1c0, fn_0078a1c0(Ptr<LoadingMenu>, u32)),
        entry!(0x0078_a280, fn_0078a280(Ptr<LoadingMenu>, u32)),
        entry!(0x0078_a3e0, fn_0078a3e0(Ptr<LoadingMenu>, u32)),
        entry!(
            0x0078_a5a0,
            loading_menu_make_load_screen_list(Ptr<LoadingMenu>)
        ),
        entry!(0x0078_a940, fn_0078a940(Ptr<LoadingMenu>)),
        entry!(0x0078_a9f0, fn_0078a9f0(Ptr<LoadingMenu>)),
        entry!(0x0078_abd0, fn_0078abd0(Ptr<LoadingMenu>)),
        entry!(0x0078_b100, fn_0078b100(Ptr<LoadingMenu>, f32, i32)),
        entry!(0x0078_b190, fn_0078b190(Ptr<LoadingMenu>, f32, i32)),
        entry!(0x0078_b220, fn_0078b220(Ptr<LoadingMenu>, f32, i32)),
        entry!(0x0078_b360, fn_0078b360(Ptr<LoadingMenu>, f32, i32)),
        entry!(0x0078_b3f0, fn_0078b3f0(Ptr<LoadingMenu>, u32, u8)),
        entry!(0x0078_b650, fn_0078b650(Ptr<LoadingMenu>, u8)),
        entry!(0x0078_b6a0, fn_0078b6a0(Ptr<LoadingMenu>, u8)),
        entry!(0x0078_b6f0, fn_0078b6f0(Ptr<LoadingMenu>, u8)),
        entry!(0x0078_b7c0, fn_0078b7c0(Ptr<LoadingMenu>, u8)),
        entry!(0x0078_b810, fn_0078b810(Ptr<LoadingMenu>)),
        entry!(
            0x0078_b9b0,
            loading_menu_calc_load_screen_type_text_window_faces(Ptr<LoadingMenu>, u32)
        ),
        entry!(
            0x0078_bc80,
            loading_menu_init_stats_tiles_settings(Ptr<LoadingMenu>, u32)
        ),
        entry!(0x0078_bf80, fn_0078bf80(Ptr<LoadingMenu>, u32)),
        entry!(0x0078_c210, fn_0078c210(Ptr<LoadingMenu>, u32)),
        entry!(0x0078_c770, fn_0078c770(Ptr<LoadingMenu>, u32)),
        entry!(
            0x0078_cbd0,
            loading_menu_hide_all_but(Ptr<LoadingMenu>, i32, u8)
        ),
        entry!(0x0078_cc50, fn_0078cc50(Ptr<LoadingMenu>)),
        entry!(0x0078_ce10, fn_0078ce10(Ptr<LoadingMenu>, u32, f32)),
        entry!(0x0078_cf10, fn_0078cf10(Ptr<LoadingMenu>, u32, f32)),
        entry!(0x0078_d080, loading_menu_show_changes()),
        entry!(
            0x0078_d490,
            loading_menu_thread_thread_proc(Ptr<LoadingMenuThread>) -> u32
        ),
    ]
}
