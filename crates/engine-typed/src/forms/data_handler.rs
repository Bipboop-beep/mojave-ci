use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, NiTArray};
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESDataHandler` (Xbox PDB), 0x63C bytes on both builds. The lists
    /// are `BSSimpleList`s of pointers to the form class named in each doc.
    pub struct TESDataHandler: 0x63C {
        /// `cDLCFlags` (Xbox PDB): `char`.
        0x000 cDLCFlags: u8,
        /// `pObjectList` (Xbox PDB): `TESObjectList*`.
        0x004 pObjectList: Ptr,
        /// `listPackages` (Xbox PDB): `BSSimpleList<TESPackage *>`.
        0x008 listPackages: Inline<BSSimpleList>,
        /// `listWorldSpaces` (Xbox PDB): `BSSimpleList<TESWorldSpace *>`.
        0x010 listWorldSpaces: Inline<BSSimpleList>,
        /// `listClimates` (Xbox PDB): `BSSimpleList<TESClimate *>`.
        0x018 listClimates: Inline<BSSimpleList>,
        /// `listImageSpaces` (Xbox PDB): `BSSimpleList<TESImageSpace *>`.
        0x020 listImageSpaces: Inline<BSSimpleList>,
        /// `listImageSpaceModifiers` (Xbox PDB): `BSSimpleList<TESImageSpaceModifier *>`.
        0x028 listImageSpaceModifiers: Inline<BSSimpleList>,
        /// `listWeather` (Xbox PDB): `BSSimpleList<TESWeather *>`.
        0x030 listWeather: Inline<BSSimpleList>,
        /// `listEnchantmentItems` (Xbox PDB): `BSSimpleList<EnchantmentItem *>`.
        0x038 listEnchantmentItems: Inline<BSSimpleList>,
        /// `listSpellItems` (Xbox PDB): `BSSimpleList<SpellItem *>`.
        0x040 listSpellItems: Inline<BSSimpleList>,
        /// `listHeadParts` (Xbox PDB): `BSSimpleList<BGSHeadPart *>`.
        0x048 listHeadParts: Inline<BSSimpleList>,
        /// `listHair` (Xbox PDB): `BSSimpleList<TESHair *>`.
        0x050 listHair: Inline<BSSimpleList>,
        /// `listEyes` (Xbox PDB): `BSSimpleList<TESEyes *>`.
        0x058 listEyes: Inline<BSSimpleList>,
        /// `listRaces` (Xbox PDB): `BSSimpleList<TESRace *>`.
        0x060 listRaces: Inline<BSSimpleList>,
        /// `listZones` (Xbox PDB): `BSSimpleList<BGSEncounterZone *>`.
        0x068 listZones: Inline<BSSimpleList>,
        /// `listLandTexts` (Xbox PDB): `BSSimpleList<TESLandTexture *>`.
        0x070 listLandTexts: Inline<BSSimpleList>,
        /// `listCameraShots` (Xbox PDB): `BSSimpleList<BGSCameraShot *>`.
        0x078 listCameraShots: Inline<BSSimpleList>,
        /// `listClasses` (Xbox PDB): `BSSimpleList<TESClass *>`.
        0x080 listClasses: Inline<BSSimpleList>,
        /// `listFactions` (Xbox PDB): `BSSimpleList<TESFaction *>`.
        0x088 listFactions: Inline<BSSimpleList>,
        /// `listReputations` (Xbox PDB): `BSSimpleList<TESReputation *>`.
        0x090 listReputations: Inline<BSSimpleList>,
        /// `listChallenges` (Xbox PDB): `BSSimpleList<TESChallenge *>`.
        0x098 listChallenges: Inline<BSSimpleList>,
        /// `listRecipes` (Xbox PDB): `BSSimpleList<TESRecipe *>`.
        0x0A0 listRecipes: Inline<BSSimpleList>,
        /// `listRecipeCategories` (Xbox PDB): `BSSimpleList<TESRecipeCategory *>`.
        0x0A8 listRecipeCategories: Inline<BSSimpleList>,
        /// `listAmmoEffects` (Xbox PDB): `BSSimpleList<TESAmmoEffect *>`.
        0x0B0 listAmmoEffects: Inline<BSSimpleList>,
        /// `listCasinos` (Xbox PDB): `BSSimpleList<TESCasino *>`.
        0x0B8 listCasinos: Inline<BSSimpleList>,
        /// `listCaravanDecks` (Xbox PDB): `BSSimpleList<TESCaravanDeck *>`.
        0x0C0 listCaravanDecks: Inline<BSSimpleList>,
        /// `listScripts` (Xbox PDB): `BSSimpleList<Script *>`.
        0x0C8 listScripts: Inline<BSSimpleList>,
        /// `listSounds` (Xbox PDB): `BSSimpleList<TESSound *>`.
        0x0D0 listSounds: Inline<BSSimpleList>,
        /// `listAcousticSpaces` (Xbox PDB): `BSSimpleList<BGSAcousticSpace *>`.
        0x0D8 listAcousticSpaces: Inline<BSSimpleList>,
        /// `listRagdolls` (Xbox PDB): `BSSimpleList<BGSRagdoll *>`.
        0x0E0 listRagdolls: Inline<BSSimpleList>,
        /// `listGlobals` (Xbox PDB): `BSSimpleList<TESGlobal *>`.
        0x0E8 listGlobals: Inline<BSSimpleList>,
        /// `listVoiceTypes` (Xbox PDB): `BSSimpleList<BGSVoiceType *>`.
        0x0F0 listVoiceTypes: Inline<BSSimpleList>,
        /// `listImpactData` (Xbox PDB): `BSSimpleList<BGSImpactData *>`.
        0x0F8 listImpactData: Inline<BSSimpleList>,
        /// `listImpactDataSet` (Xbox PDB): `BSSimpleList<BGSImpactDataSet *>`.
        0x100 listImpactDataSet: Inline<BSSimpleList>,
        /// `listTopics` (Xbox PDB): `BSSimpleList<TESTopic *>`.
        0x108 listTopics: Inline<BSSimpleList>,
        /// `listTopicInfos` (Xbox PDB): `BSSimpleList<TESTopicInfo *>`.
        0x110 listTopicInfos: Inline<BSSimpleList>,
        /// `listQuests` (Xbox PDB): `BSSimpleList<TESQuest *>`.
        0x118 listQuests: Inline<BSSimpleList>,
        /// `listCombatStyles` (Xbox PDB): `BSSimpleList<TESCombatStyle *>`.
        0x120 listCombatStyles: Inline<BSSimpleList>,
        /// `listLoadScreens` (Xbox PDB): `BSSimpleList<TESLoadScreen *>`.
        0x128 listLoadScreens: Inline<BSSimpleList>,
        /// `listWater` (Xbox PDB): `BSSimpleList<TESWaterForm *>`.
        0x130 listWater: Inline<BSSimpleList>,
        /// `listEffectShaders` (Xbox PDB): `BSSimpleList<TESEffectShader *>`.
        0x138 listEffectShaders: Inline<BSSimpleList>,
        /// `listProjectiles` (Xbox PDB): `BSSimpleList<BGSProjectile *>`.
        0x140 listProjectiles: Inline<BSSimpleList>,
        /// `listExplosions` (Xbox PDB): `BSSimpleList<BGSExplosion *>`.
        0x148 listExplosions: Inline<BSSimpleList>,
        /// `listRadiation` (Xbox PDB): `BSSimpleList<BGSRadiationStage *>`.
        0x150 listRadiation: Inline<BSSimpleList>,
        /// `listDehydration` (Xbox PDB): `BSSimpleList<BGSDehydrationStage *>`.
        0x158 listDehydration: Inline<BSSimpleList>,
        /// `listHunger` (Xbox PDB): `BSSimpleList<BGSHungerStage *>`.
        0x160 listHunger: Inline<BSSimpleList>,
        /// `listSleepDeprevation` (Xbox PDB): `BSSimpleList<BGSSleepDeprevationStage *>`.
        0x168 listSleepDeprevation: Inline<BSSimpleList>,
        /// `listDebris` (Xbox PDB): `BSSimpleList<BGSDebris *>`.
        0x170 listDebris: Inline<BSSimpleList>,
        /// `listPerks` (Xbox PDB): `BSSimpleList<BGSPerk *>`.
        0x178 listPerks: Inline<BSSimpleList>,
        /// `listPartData` (Xbox PDB): `BSSimpleList<BGSBodyPartData *>`.
        0x180 listPartData: Inline<BSSimpleList>,
        /// `listNotes` (Xbox PDB): `BSSimpleList<BGSNote *>`.
        0x188 listNotes: Inline<BSSimpleList>,
        /// `listListForms` (Xbox PDB): `BSSimpleList<BGSListForm *>`.
        0x190 listListForms: Inline<BSSimpleList>,
        /// `listMenuIcons` (Xbox PDB): `BSSimpleList<BGSMenuIcon *>`.
        0x198 listMenuIcons: Inline<BSSimpleList>,
        /// `animObjects` (Xbox PDB): `BSSimpleList<TESObjectANIO *>`.
        0x1A0 animObjects: Inline<BSSimpleList>,
        /// `listMessages` (Xbox PDB): `BSSimpleList<BGSMessage *>`.
        0x1A8 listMessages: Inline<BSSimpleList>,
        /// `listLightingTemplates` (Xbox PDB): `BSSimpleList<BGSLightingTemplate *>`.
        0x1B0 listLightingTemplates: Inline<BSSimpleList>,
        /// `listMusicTypes` (Xbox PDB): `BSSimpleList<BGSMusicType *>`.
        0x1B8 listMusicTypes: Inline<BSSimpleList>,
        /// `listLoadScreenTypes` (Xbox PDB): `BSSimpleList<TESLoadScreenType *>`.
        0x1C0 listLoadScreenTypes: Inline<BSSimpleList>,
        /// `listMediaSets` (Xbox PDB): `BSSimpleList<MediaSet *>`.
        0x1C8 listMediaSets: Inline<BSSimpleList>,
        /// `listMediaLocationControllers` (Xbox PDB): `BSSimpleList<MediaLocationController *>`.
        0x1D0 listMediaLocationControllers: Inline<BSSimpleList>,
        /// `pRegionList` (Xbox PDB): `TESRegionList*`.
        0x1D8 pRegionList: Ptr,
        /// `arrayInteriorCells` (Xbox PDB): `NiTPrimitiveArray<TESObjectCELL *>`.
        0x1DC arrayInteriorCells: Inline<NiTArray>,
        /// `arrayAddonNodes` (Xbox PDB): `NiTPrimitiveArray<BGSAddonNode *>`.
        0x1EC arrayAddonNodes: Inline<NiTArray>,
        /// `listBadForms` (Xbox PDB): `NiTList<TESForm *>`.
        0x1FC listBadForms: Inline<()>,
        /// `iNextID` (Xbox PDB): `u32`.
        0x208 iNextID: u32,
        /// `pActiveFile` (Xbox PDB): `TESFile*`.
        0x20C pActiveFile: Ptr,
        /// `listFiles` (Xbox PDB): `BSSimpleList<TESFile *>`.
        0x210 listFiles: Inline<BSSimpleList>,
        /// `iNumCompile` (Xbox PDB): `u32`.
        0x218 iNumCompile: u32,
        /// `pFileIndex` (Xbox PDB): `TESFile*[1020]` (0x3FC bytes), the first slot.
        0x21C pFileIndex: Inline<()>,
        /// `bMasterSave` (Xbox PDB): `bool`.
        0x618 bMasterSave: bool,
        /// `bSaveLoadGame` (Xbox PDB): `bool`.
        0x619 bSaveLoadGame: bool,
        /// `bSaveLoad` (Xbox PDB): `bool`.
        0x61A bSaveLoad: bool,
        /// `bAutoSaving` (Xbox PDB): `bool`.
        0x61B bAutoSaving: bool,
        /// `bExportingPlugin` (Xbox PDB): `bool`.
        0x61C bExportingPlugin: bool,
        /// `bClearingData` (Xbox PDB): `bool`.
        0x61D bClearingData: bool,
        /// `bHasDesiredFiles` (Xbox PDB): `bool`.
        0x61E bHasDesiredFiles: bool,
        /// `bCheckingModels` (Xbox PDB): `bool`.
        0x61F bCheckingModels: bool,
        /// `bLoadingFiles` (Xbox PDB): `bool`.
        0x620 bLoadingFiles: bool,
        /// `bDontRemoveIDs` (Xbox PDB): `bool`.
        0x621 bDontRemoveIDs: bool,
        /// `ucGameSettingsLoadState` (Xbox PDB): `u8`.
        0x622 ucGameSettingsLoadState: u8,
        /// `pRegionDataManager` (Xbox PDB): `TESRegionDataManager*`.
        0x624 pRegionDataManager: Ptr,
        /// `pBarterContainer` (Xbox PDB): `InventoryChanges*`.
        0x628 pBarterContainer: Ptr,
        /// `pRecipeContainer` (Xbox PDB): `InventoryChanges*`.
        0x62C pRecipeContainer: Ptr,
        /// `pSpotterShader` (Xbox PDB): `TESEffectShader*`.
        0x630 pSpotterShader: Ptr,
        /// `pItemDetectedShader` (Xbox PDB): `TESEffectShader*`.
        0x634 pItemDetectedShader: Ptr,
        /// `pCateyeMobileShader` (Xbox PDB): `TESEffectShader*`.
        0x638 pCateyeMobileShader: Ptr,
    }
}
/// Vtable slots (byte offsets) of `TESForm`: `~TESForm` (deleting, flag),
/// `Load(file)`, `Save(file)`, `SaveEdit(file)`, `SetAltered(flag)`, a slot
/// the leak report calls with (0, 1) on forms of type 3, and the one it calls
/// to get a text for the log (the base version returns an empty string).
const FORM_VTABLE_DELETE: u32 = 0x10;
/// The logging `printf` (cdecl: format, then the arguments).
const LOG_MESSAGE: u32 = 0x005b_5e40;
/// The `TES` singleton (pointer variable).
const TES_SINGLETON: u32 = 0x011d_ea10;
/// The `PlayerCharacter` singleton (pointer variable).
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
/// The `TESIdleManager` singleton (pointer variable).
const IDLE_MANAGER: u32 = 0x011c_b6a0;
/// The `BGSCameraPathManager` singleton (pointer variable).
const CAMERA_PATH_MANAGER: u32 = 0x011c_a700;

// Session 2 (`00461270` to `00462ec0`): more callees and data.
/// The `TESDataHandler` singleton (pointer variable), which some functions
/// read instead of using their own `this`.
const DATA_HANDLER_SINGLETON: u32 = 0x011c_3f2c;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout Shared\TESDataHandler.cpp"`.
const SOURCE_FILE: u32 = 0x0101_86b8;

/// `_stricmp(a, b)` (cdecl wrapper).
const STRING_COMPARE: u32 = 0x0040_4dc0;
/// `sprintf_s(destination, size, format, ...)` (cdecl wrapper).
const FORMAT_S: u32 = 0x0040_6d00;
/// The sort key the cell sort compares (`this` is a cell).
const CELL_SORT_KEY: u32 = 0x0045_1cb0;
/// Opens the file's header and answers a status: 0 when it worked, else a
/// code (2 when the file cannot be opened). No name in the map.
const FILE_OPEN_HEADER: u32 = 0x0047_1400;
const FIND_FIRST_FILE_A: u32 = 0x00fd_f070;
const FIND_NEXT_FILE_A: u32 = 0x00fd_f068;
const FIND_CLOSE: u32 = 0x00fd_f064;
/// `INVALID_HANDLE_VALUE`.
const INVALID_HANDLE: u32 = 0xffff_ffff;
const FIND_DATA_SIZE_HIGH: u32 = 0x1c;
const FIND_DATA_SIZE_LOW: u32 = 0x20;
const FIND_DATA_FILE_NAME: u32 = 0x2c;
/// `PROJ` and `EXPL`: `fn_004698a0` hands these to `0046a080` / `0046a190`.
const FORM_TYPE_PROJECTILE: u32 = 0x33;
const FORM_TYPE_EXPLOSION: u32 = 0x51;

// Words of the exe's data that the record loaders keep between records.
/// The cell `fn_00467bd0` is loading references into (`CELL` records set it).
const LOADING_CELL: u32 = 0x011c_3f30;
/// The sum of the form counts of the files being loaded and the number of
/// records read so far (the progress of "Loading Files").
const LOAD_FORM_TOTAL: u32 = 0x011c_3f24;
const LOAD_FORM_DONE: u32 = 0x011c_3f28;
/// The byte `CleanUpBadForms` and `fn_00463070` read and clear.
const BAD_FORMS_FLAG: u32 = 0x011c_54b9;
/// Two objects whose text pointer (`+4`, read by `00403df0`) is the message
/// `fn_00463070` logs.
const MASTER_WARNING_TEXT: u32 = 0x011c_4024;
const MASTER_SUMMARY_TEXT: u32 = 0x011c_4048;
/// The object whose `00867890` runs between two of the form lists.
const OBJECT_011DE7B8: u32 = 0x011d_e7b8;
/// `"Data\\%s*.bsa"` and `"DATA\\%s"`.
const BSA_SEARCH_FORMAT: u32 = 0x0101_8834;
const BSA_PATH_FORMAT: u32 = 0x0101_882c;
/// Slot `0x88` of the forms in the lists of `fn_00463070`.
const VTABLE_SLOT_88: u32 = 0x88;
/// `TESFaction::CheckFactionReactions()` (Xbox PDB).
const FACTION_CHECK_REACTIONS: u32 = 0x005f_d850;
const STEP_61A5A0: u32 = 0x0061_a5a0;
const ARCHIVE_BASE_NAME: u32 = 0x000;
const ARCHIVE_SEARCH: u32 = 0x104;
const ARCHIVE_PATH: u32 = 0x208;
const ARCHIVE_FIND_DATA: u32 = 0x30c;
const ARCHIVE_FRAME_SIZE: u32 = 0x44c;

// ---------------------------------------------------------------------------
// Session 2: `00461270` to `00462ec0`.
// ---------------------------------------------------------------------------

/// Enters the allocation scope of a function (`kind` is the first argument
/// of the scope constructor, `line` the source line of the scope): the
/// 4-byte scope object the game keeps on its stack.
fn scope_enter(e: &mut Engine, kind: u32, line: u32) -> Ptr {
    let scope = Ptr::new(e.mem.alloc(4));
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(scope),
            crate::word_as(kind),
            crate::word_as(1u32),
            crate::word_as(SOURCE_FILE),
            crate::word_as(line)
        )
    );
    scope
}

/// Destroys the scope object and frees its block.
fn scope_leave(e: &mut Engine, scope: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(scope))
    );
    e.mem.free(scope.addr());
}

/// The item of a list node: `*` of the item slot address `006815c0` returns.
fn list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

// Typed from 004619b0
/// Compacts `arrayInteriorCells`, then sorts it by selection: for each index
/// it finds the smallest later (or equal) element by comparing the keys
/// `00451cb0` gives (`_stricmp`; a null element is replaced by any element),
/// and swaps it in with two `SetAt` calls.
pub fn fn_004619b0(e: &mut Engine, this: Ptr<TESDataHandler>) {
    let cells = this.at(TESDataHandler::arrayInteriorCells);
    typed_call!(
        crate::forms::FAMILY,
        0x0060_0bc0,
        crate::forms::unplaced_a_006::idle_array_compact(e, crate::word_as(cells))
    );
    let count = typed_call!(
        crate::dispatch::FAMILY,
        0x0099_38b0,
        crate::dispatch::scene::esize(e, crate::word_as(cells))
    )
    .into_ret()
    .i32();
    let mut i = 0i32;
    while i < count - 1 {
        let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, cells, i));
        let original = e.mem.u32(slot);
        let mut best = original;
        let mut best_index = i;
        let mut j = i + 1;
        while j < count {
            let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, cells, j));
            let candidate = e.mem.u32(slot);
            if best != 0 && candidate != 0 {
                let best_key = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_1cb0,
                    crate::cell_refs::tes_rest::fn_00451cb0(e, crate::word_as(best))
                );
                let candidate_key = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_1cb0,
                    crate::cell_refs::tes_rest::fn_00451cb0(e, crate::word_as(candidate))
                );
                if e.call(STRING_COMPARE, &args![candidate_key, best_key])
                    .i32()
                    < 0
                {
                    best = candidate;
                    best_index = j;
                }
            } else if best == 0 {
                best = candidate;
                best_index = j;
            }
            j += 1;
        }
        if best != 0 && best != original {
            e.with_stack(8, |e, words| {
                let best_slot = words.addr();
                let original_slot = words.addr() + 4;
                e.mem.set_u32(best_slot, best);
                e.mem.set_u32(original_slot, original);
                typed_call!(
                    crate::process::FAMILY,
                    0x0096_ae90,
                    crate::process::array::set_element(
                        e,
                        crate::word_as(cells),
                        crate::word_as(i),
                        crate::word_as(best_slot)
                    )
                );
                typed_call!(
                    crate::process::FAMILY,
                    0x0096_ae90,
                    crate::process::array::set_element(
                        e,
                        crate::word_as(cells),
                        crate::word_as(best_index),
                        crate::word_as(original_slot)
                    )
                );
            });
        }
        i += 1;
    }
}

// Typed from 00463070
/// Loads the plugin files of `listFiles` (the load of the game's data): not
/// named by the Xbox PDB map. `flag` is the byte argument; when it is not 0
/// the compile count is reset first and the default objects are not
/// generated, only the files that `0044edb0` and `bCached` accept are loaded.
///
/// 1. Sets `bSaveLoad`; resets the `TES` singleton (`004539a0(0, 0)`, the
///    `+0x88` word when `flag` is 0, `008d7dc0(0)`, `00450d80`) and the byte
///    at `0x011c54b9`. When a save game is being loaded builds the index
///    table of the active file. For every file with bit 2 of `m_Flags`
///    (`00471cd0`) reads its header (`00471400`), builds its index table and
///    checks its masters: a master whose version is too high is skipped, a
///    missing one logs "Unable to find masterfile" (`Error`), clears
///    `bSaveLoad` and returns false.
/// 2. Warnings are disabled while the files to compile are chosen: files
///    without bit 2 are destroyed and removed from the list; the active
///    file is remembered in `pActiveFile`; the others are appended to
///    `pFileIndex` (`iNumCompile`, at most 0xFE), with their compile index.
///    A non-master file with something wrong in its masters (`00471af0`,
///    only when `bMasterSave` is false) logs the message at `0x011c4024`.
///    `iNextID` becomes `0xFF000800` and the active file is appended last.
/// 3. Opens every file to compile and sums their form counts in
///    `0x011c3f24`; opens the `Data\<name>*.bsa` archives of each file with
///    masters.
/// 4. With `bLoadingFiles` set loads every file (`fn_00467780`, which also
///    reports errors with `0046a330`), generating the default objects first
///    when `flag` is 0 (`0046a370`), with the large buffer of the master files
///    bracketed by `SetMasterFileLargeBuffer(-3)` / `(-1)`.
/// 5. Runs virtual `0x88` on the forms of 30-odd lists in a fixed order
///    (the two `fn_00463070` tables below and the special cases between),
///    sets the default shaders from `BGSDefaultObjectManager`, and finishes
///    with `TESFaction::CheckFactionReactions`, `0046fb50`, clearing the
///    cell word and `bSaveLoad`.
///
/// Returns true unless a master file is missing. The compiler's exception
/// frame is not translated.
pub fn fn_00463070(e: &mut Engine, this: Ptr<TESDataHandler>, flag: u8) -> bool {
    let scope = scope_enter(e, 0x16, 0x13ba);
    e.set(this, TESDataHandler::bSaveLoad, true);
    if flag != 0 {
        e.set(this, TESDataHandler::iNumCompile, 0);
    }
    let tes = e.global::<u32>(TES_SINGLETON);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_39a0,
        crate::game_update::tes_helpers::reset(
            e,
            crate::word_as(tes),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    if flag == 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0046_0170,
            crate::forms::fields::tes_write_u32_at_88(e, crate::word_as(Ptr::<()>::new(tes)))
        );
    }
    let tes = e.global::<u32>(TES_SINGLETON);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_7dc0,
        crate::ai::records::low_process_set_item_being_used(
            e,
            crate::word_as(tes),
            crate::word_as(0u32)
        )
    );
    let tes = e.global::<u32>(TES_SINGLETON);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0d80,
        crate::cell_refs::methods::tes_initialize_i_current_grid_x(e, crate::word_as(tes))
    );
    e.set_global(BAD_FORMS_FLAG, 0u8);

    // 1. Header and index table of every selected file.
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    if e.get(this, TESDataHandler::bSaveLoadGame) {
        let active = e.get(this, TESDataHandler::pActiveFile).addr();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1400,
            crate::forms::plugin_loading::load_plugin_header(e, crate::word_as(active))
        );
        let files: Ptr = typed_call!(
            crate::forms::FAMILY,
            0x0045_dfc0,
            crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
        )
        .into_ret()
        .ptr();
        typed_call!(
            crate::forms::FAMILY,
            0x0047_1870,
            crate::forms::plugin_loading::gen_index_table(
                e,
                crate::word_as(active),
                crate::word_as(files),
                crate::word_as(1u32)
            )
        );
    }
    while node != 0 && list_item(e, node) != 0 {
        let file = list_item(e, node);
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_1cd0,
            crate::forms::operations::tesfile_address_of_flag_bit_4(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_1400,
                crate::forms::plugin_loading::load_plugin_header(e, crate::word_as(file))
            );
            let files: Ptr = typed_call!(
                crate::forms::FAMILY,
                0x0045_dfc0,
                crate::forms::lifecycle::tesdatahandler_address_of_list_files(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .ptr();
            typed_call!(
                crate::forms::FAMILY,
                0x0047_1870,
                crate::forms::plugin_loading::gen_index_table(
                    e,
                    crate::word_as(file),
                    crate::word_as(files),
                    crate::word_as(1u32)
                )
            );
            if !typed_call!(
                crate::forms::FAMILY,
                0x0047_38a0,
                crate::forms::plugin_loading::is_file_version_too_high(e, crate::word_as(file))
            )
            .into_ret()
            .bool()
            {
                let count = typed_call!(
                    crate::forms::FAMILY,
                    0x0047_1ad0,
                    crate::forms::operations::tesfile_query(e, crate::word_as(file))
                )
                .into_ret()
                .u32();
                let mut index = 0u32;
                while index < count {
                    let master = typed_call!(
                        crate::forms::FAMILY,
                        0x0047_1a10,
                        crate::forms::plugin_loading::get_index_file(
                            e,
                            crate::word_as(file),
                            crate::word_as(index + 1)
                        )
                    )
                    .addr();
                    let mut accepted = false;
                    if master != 0
                        && !typed_call!(
                            crate::forms::FAMILY,
                            0x0047_38a0,
                            crate::forms::plugin_loading::is_file_version_too_high(
                                e,
                                crate::word_as(master)
                            )
                        )
                        .into_ret()
                        .bool()
                    {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_1d00,
                            crate::forms::components::tesfile_clear_flag_bit_4(
                                e,
                                crate::word_as(master),
                                crate::word_as(1u32)
                            )
                        );
                        accepted = true;
                    }
                    if !accepted {
                        // `Error` ("Unable to find masterfile: %s" with the name of the
                        // master, or the "<unknown>" text when it has none; the name is
                        // asked for twice, to choose the text and as its argument).
                        if typed_call!(
                            crate::forms::FAMILY,
                            0x0047_1a60,
                            crate::forms::plugin_loading::nth_master_name(
                                e,
                                crate::word_as(file),
                                crate::word_as(index + 1)
                            )
                        )
                        .into_ret()
                        .u32()
                            != 0
                        {
                            typed_call!(
                                crate::forms::FAMILY,
                                0x0047_1a60,
                                crate::forms::plugin_loading::nth_master_name(
                                    e,
                                    crate::word_as(file),
                                    crate::word_as(index + 1)
                                )
                            );
                        }
                        e.call(0x0040_fbe0, &args![]);
                        e.set(this, TESDataHandler::bSaveLoad, false);
                        scope_leave(e, scope);
                        return false;
                    }
                    index += 1;
                }
            } else {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_1d00,
                    crate::forms::components::tesfile_clear_flag_bit_4(
                        e,
                        crate::word_as(file),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    // 2. The files to compile.
    let mut warned = false;
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b2b0,
        crate::cell_refs::methods::message_handler_inc_disable_warning_count(
            e,
            crate::word_as(1u32)
        )
    );
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    let mut previous = 0u32;
    while node != 0 && list_item(e, node) != 0 {
        let file = list_item(e, node);
        let mut destroy = false;
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_1cd0,
            crate::forms::operations::tesfile_address_of_flag_bit_4(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            destroy = true;
        } else {
            if !typed_call!(
                crate::forms::FAMILY,
                0x0047_1c20,
                crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
            )
            .into_ret()
            .bool()
                && !e.get(this, TESDataHandler::bMasterSave)
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0047_1af0,
                    crate::forms::plugin_loading::master_size_matches(e, crate::word_as(file))
                )
                .into_ret()
                .bool()
            {
                warned = true;
                let name = typed_call!(
                    crate::scene::FAMILY,
                    0x0089_1170,
                    crate::scene::frame::member_at_20(e, crate::word_as(file))
                )
                .into_ret()
                .u32();
                let name = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_4f30,
                    crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(name))
                )
                .into_ret()
                .u32();
                let message = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(
                        e,
                        crate::word_as(MASTER_WARNING_TEXT)
                    )
                )
                .into_ret()
                .u32();
                e.call(LOG_MESSAGE, &args![message, name]);
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_1d60,
                crate::forms::operations::tes_file_get_active(e, crate::word_as(file))
            )
            .into_ret()
            .bool()
            {
                e.set(this, TESDataHandler::pActiveFile, Ptr::new(file));
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                continue;
            }
            add_file_to_compile(e, this, file);
        }
        if !destroy {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        } else {
            if file != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01a0,
                    crate::forms::destroy::tesdatahandler_scalar_deleting_destructor(
                        e,
                        crate::word_as(Ptr::<()>::new(file)),
                        crate::word_as(1u32)
                    )
                );
            }
            if previous == 0 {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            } else {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(slot)
                    )
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            }
        }
    }
    e.set(this, TESDataHandler::iNextID, 0xff00_0800);
    if warned {
        let message = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MASTER_SUMMARY_TEXT))
        )
        .into_ret()
        .u32();
        e.call(LOG_MESSAGE, &args![message]);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b2b0,
        crate::cell_refs::methods::message_handler_inc_disable_warning_count(
            e,
            crate::word_as(0u32)
        )
    );
    let active = e.get(this, TESDataHandler::pActiveFile).addr();
    if active != 0 {
        add_file_to_compile(e, this, active);
    }

    // 3. Open the files, then their archives.
    e.set_global(LOAD_FORM_TOTAL, 0u32);
    let mut index = 0u32;
    while index < e.get(this, TESDataHandler::iNumCompile) {
        let file = compiled_file(e, this, index);
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_0c70,
            crate::forms::operations::tes_file_open_tes(
                e,
                crate::word_as(file),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_a330,
                crate::forms::methods::tesdatahandler_invoke_warnings_file_name(
                    e,
                    crate::word_as(this),
                    crate::word_as(4u32)
                )
            );
        } else {
            let forms = typed_call!(
                crate::forms::FAMILY,
                0x0046_4dd0,
                crate::forms::fields::tesdatahandler_read_u32_at_3e0(
                    e,
                    crate::word_as(Ptr::<()>::new(file))
                )
            )
            .into_ret()
            .u32();
            let total = e.global::<u32>(LOAD_FORM_TOTAL);
            e.set_global(LOAD_FORM_TOTAL, forms.wrapping_add(total));
        }
        index += 1;
    }
    let mut index = 0u32;
    while index < e.get(this, TESDataHandler::iNumCompile) {
        let scope = scope_enter(e, 0x13, 0x1532);
        let file = compiled_file(e, this, index);
        let masters: Ptr = typed_call!(
            crate::forms::FAMILY,
            0x0046_4df0,
            crate::forms::fields::tesdatahandler_member_address_at_3ec(
                e,
                crate::word_as(Ptr::<()>::new(file))
            )
        )
        .into_ret()
        .ptr();
        if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, masters)) {
            open_file_archives(e, file);
        }
        scope_leave(e, scope);
        index += 1;
    }

    // 4. Load the records of every file.
    typed_call!(
        crate::forms::FAMILY,
        0x0046_4d30,
        crate::forms::fields::tesdatahandler_write_u8_at_620(
            e,
            crate::word_as(this),
            crate::word_as(1u8)
        )
    );
    if flag == 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0046_a370,
            crate::forms::plugin_loading::generate_default_objects(e, crate::word_as(this))
        );
    }
    e.set_global(LOAD_FORM_DONE, 0u32);
    e.inline_helper()
        .call(0x0046_50a0, &args![this, 0xffff_fffdu32]);
    let mut index = 0u32;
    while index < e.get(this, TESDataHandler::iNumCompile) {
        let file = compiled_file(e, this, index);
        let first = index == 0;
        let wanted = flag == 0
            || (typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(file))
            )
            .into_ret()
            .u32()
                != 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0046_4db0,
                    crate::forms::fields::tesdatahandler_read_u8_at_428(
                        e,
                        crate::word_as(Ptr::<()>::new(file))
                    )
                )
                .into_ret()
                .u8()
                    != 0);
        if wanted
            && !typed_call!(
                crate::forms::FAMILY,
                0x0046_7780,
                crate::forms::plugin_loading::load_file_records(
                    e,
                    crate::word_as(this),
                    crate::word_as(file),
                    crate::word_as(first as u8)
                )
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_a330,
                crate::forms::methods::tesdatahandler_invoke_warnings_file_name(
                    e,
                    crate::word_as(this),
                    crate::word_as(3u32)
                )
            );
        }
        index += 1;
    }
    let singleton = e.global::<u32>(DATA_HANDLER_SINGLETON);
    e.inline_helper()
        .call(0x0046_50a0, &args![singleton, 0xffff_ffffu32]);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_4d30,
        crate::forms::fields::tesdatahandler_write_u8_at_620(
            e,
            crate::word_as(this),
            crate::word_as(0u8)
        )
    );

    // 5. Virtual 0x88 on the loaded forms.
    for getter in POST_LOAD_LISTS_1 {
        let list = list_of(e, this, getter);
        call_slot_88(e, list, NullItem::Stop);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_7890,
        crate::save::run_00867510::fn_00867890(e, crate::word_as(OBJECT_011DE7B8))
    );
    let list = list_of(e, this, 0x0046_12e0);
    call_slot_88(e, list, NullItem::Stop);
    typed_call!(
        crate::forms::FAMILY,
        0x0061_ba10,
        crate::forms::unplaced_a_006::sort_topics_for_quest(e, crate::word_as(0u32))
    );
    let player = e.global::<u32>(PLAYER_SINGLETON);
    let player_part: Ptr = typed_call!(
        crate::forms::FAMILY,
        0x0046_4e30,
        crate::forms::fields::tesdatahandler_member_address_at_6a8(
            e,
            crate::word_as(Ptr::<()>::new(player))
        )
    )
    .into_ret()
    .ptr();
    e.call(STEP_61A5A0, &args![1u32, player_part]);
    let object_list = e.get(this, TESDataHandler::pObjectList).addr();
    let mut object = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, object_list));
    while object != 0 {
        e.vcall(object, VTABLE_SLOT_88, &args![]);
        object = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
    }
    let object_list = e.get(this, TESDataHandler::pObjectList).addr();
    let mut object = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, object_list));
    while object != 0 {
        let form_type = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
        )
        .into_ret()
        .i32();
        if form_type > 0x29 && form_type < 0x2c {
            e.vcall(object + 0x30, FORM_VTABLE_DELETE, &args![0u32]);
        }
        object = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
    }
    let mut holder = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_69d0,
        crate::extra_data::records::word_1d8(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    while holder != 0 {
        let list = holder + 4;
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            break;
        }
        let item = list_item(e, list);
        e.vcall(item, VTABLE_SLOT_88, &args![]);
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
        holder = if next == 0 { 0 } else { next - 4 };
    }
    let mut node = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(this))
    )
    .into_ret()
    .ptr::<()>()
    .addr();
    while node != 0 {
        list_item(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let tes = e.global::<u32>(TES_SINGLETON);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_af00,
        crate::cell_refs::tes_p2::tes_get_nav_mesh_info_map(e, crate::word_as(tes))
    )
    .addr()
        != 0
    {
        let tes = e.global::<u32>(TES_SINGLETON);
        let map = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_af00,
            crate::cell_refs::tes_p2::tes_get_nav_mesh_info_map(e, crate::word_as(tes))
        )
        .addr();
        e.vcall(map, VTABLE_SLOT_88, &args![]);
    }
    let cells = this.at(TESDataHandler::arrayInteriorCells).addr();
    let count = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(cells))
    )
    .into_ret()
    .i32();
    for index in 0..count {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, cells, index)
        );
        let cell = e.mem.u32(slot);
        if cell != 0 {
            e.vcall(cell, VTABLE_SLOT_88, &args![]);
        }
    }
    let list = list_of(e, this, 0x0046_0140);
    call_slot_88(e, list, NullItem::Skip);
    let list = list_of(e, this, 0x0046_1250);
    call_slot_88(e, list, NullItem::Stop);
    let manager = typed_call!(
        crate::forms::FAMILY,
        0x0058_d680,
        crate::forms::bgs_default_object_manager::instance(e)
    )
    .into_ret()
    .u32();
    e.vcall(manager, VTABLE_SLOT_88, &args![]);
    let shader_setters: [(u32, u32); 3] = [
        (0x1f, 0x0046_4d50),
        (0x20, 0x0046_4d70),
        (0x21, 0x0046_4d90),
    ];
    for (default_object, setter) in shader_setters {
        typed_call!(
            crate::forms::FAMILY,
            0x0058_d680,
            crate::forms::bgs_default_object_manager::instance(e)
        );
        let object = typed_call!(
            crate::forms::FAMILY,
            0x0058_db10,
            crate::forms::bgs_default_object_manager::get_default_object(
                e,
                crate::word_as(default_object)
            )
        )
        .into_ret()
        .ptr::<()>();
        if !object.is_null() {
            let singleton = e.global::<u32>(DATA_HANDLER_SINGLETON);
            e.call(setter, &args![singleton, object]);
        }
    }
    let list = list_of(e, this, 0x009d_9f40);
    call_slot_88(e, list, NullItem::Stop);
    let list = list_of(e, this, 0x0046_1270);
    call_slot_88(e, list, NullItem::Stop);
    let idle_manager = e.global::<u32>(IDLE_MANAGER);
    typed_call!(
        crate::forms::FAMILY,
        0x005f_fc20,
        crate::forms::idle_manager::init_loaded_idles(e, crate::word_as(idle_manager))
    );
    let camera_path_manager = e.global::<u32>(CAMERA_PATH_MANAGER);
    typed_call!(
        crate::forms::FAMILY,
        0x0058_b970,
        crate::forms::bgscamerapathmanager::fn_0058b970(e, crate::word_as(camera_path_manager))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_8df0,
        crate::magic::effect_setting_collection::for_each_slot_88(e)
    );
    for getter in POST_LOAD_LISTS_2 {
        let list = list_of(e, this, getter);
        call_slot_88(e, list, NullItem::Skip);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_d850,
        crate::forms::factions::check_reactions(e)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0046_fb50,
        crate::forms::plugin_loading::sort_classes_and_races(e, crate::word_as(this))
    );
    e.set_global(LOADING_CELL, 0u32);
    let player = e.global::<u32>(PLAYER_SINGLETON);
    let player_part: Ptr = typed_call!(
        crate::forms::FAMILY,
        0x0046_4e10,
        crate::forms::fields::tesdatahandler_member_address_at_878(
            e,
            crate::word_as(Ptr::<()>::new(player))
        )
    )
    .into_ret()
    .ptr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_50e0,
        crate::ai::methods::invoke_held_run(e, crate::word_as(player_part))
    );
    e.set(this, TESDataHandler::bSaveLoad, false);
    scope_leave(e, scope);
    true
}

/// The getters of the first run of lists whose forms get virtual `0x88`
/// after the files are loaded, in the order of `fn_00463070`. Each takes the
/// handler (`this`) and answers the address of a form list (the ones the
/// linker folded with other classes' accessors are in other units).
const POST_LOAD_LISTS_1: [u32; 32] = [
    0x0043_6aa0,
    0x0046_1110,
    0x004e_a950,
    0x0062_4700,
    0x0046_1130,
    0x0087_1a30,
    0x009c_1a50,
    0x0040_77e0,
    0x0046_1150,
    0x0050_3650,
    0x0098_4250,
    0x0051_4f30,
    0x0045_5600,
    0x0046_10b0,
    0x0087_4670,
    0x0046_1010,
    0x0046_11f0,
    0x0046_0ff0,
    0x0046_1030,
    0x0050_6390,
    0x0062_d2f0,
    0x0046_1050,
    0x0046_0fb0,
    0x0046_1070,
    0x0046_1290,
    0x0046_1090,
    0x0045_a730,
    0x0046_10f0,
    0x0046_1230,
    0x0045_a330,
    0x0046_11d0,
    0x004a_0d10,
];

/// The getters of the last run: lists whose null items are skipped.
const POST_LOAD_LISTS_2: [u32; 8] = [
    0x0041_d8a0,
    0x0087_eaa0,
    0x0046_1170,
    0x0046_10d0,
    0x0046_0090,
    0x0046_00b0,
    0x0046_00d0,
    0x0041_3f40,
];

/// What a loop over a form list does with a node whose item is null.
#[derive(Clone, Copy, PartialEq)]
enum NullItem {
    /// Ends the loop.
    Stop,
    /// Goes on with the next node.
    Skip,
}

/// The address of the form list that `getter` answers for `this`: the
/// getters in this file are called directly, the others by address.
fn list_of(e: &mut Engine, this: Ptr<TESDataHandler>, getter: u32) -> u32 {
    match getter {
        0x0046_0090 => typed_call!(
            crate::forms::FAMILY,
            0x0046_0090,
            crate::forms::lifecycle::tesdatahandler_address_of_list_music_types(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_00b0 => typed_call!(
            crate::forms::FAMILY,
            0x0046_00b0,
            crate::forms::lifecycle::tesdatahandler_address_of_list_media_sets(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_00d0 => typed_call!(
            crate::forms::FAMILY,
            0x0046_00d0,
            crate::forms::lifecycle::tesdatahandler_address_of_list_media_location_controllers(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_0140 => typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(this))
        )
        .into_ret()
        .ptr::<()>()
        .addr(),
        0x0046_1010 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1010,
            crate::forms::lifecycle::tesdatahandler_address_of_list_projectiles(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_1030 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1030,
            crate::forms::lifecycle::tesdatahandler_address_of_list_radiation(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_1050 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1050,
            crate::forms::lifecycle::tesdatahandler_address_of_list_sleep_deprevation(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_1090 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1090,
            crate::forms::lifecycle::tesdatahandler_address_of_anim_objects(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_10b0 => typed_call!(
            crate::forms::FAMILY,
            0x0046_10b0,
            crate::forms::lifecycle::tesdatahandler_address_of_list_combat_styles(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_1170 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1170,
            crate::forms::lifecycle::tesdatahandler_address_of_list_acoustic_spaces(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_11d0 => typed_call!(
            crate::forms::FAMILY,
            0x0046_11d0,
            crate::forms::lifecycle::tesdatahandler_address_of_list_impact_data(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_11f0 => typed_call!(
            crate::forms::FAMILY,
            0x0046_11f0,
            crate::forms::lifecycle::tesdatahandler_address_of_list_notes(e, crate::word_as(this))
        )
        .addr(),
        0x0046_1230 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1230,
            crate::forms::lifecycle::tesdatahandler_address_of_list_list_forms(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_1250 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1250,
            crate::forms::lifecycle::tesdatahandler_address_of_list_messages(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_1270 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1270,
            crate::forms::lifecycle::tesdatahandler_address_of_list_lighting_templates(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        0x0046_1290 => typed_call!(
            crate::forms::FAMILY,
            0x0046_1290,
            crate::forms::lifecycle::tesdatahandler_address_of_list_load_screen_types(
                e,
                crate::word_as(this)
            )
        )
        .addr(),
        _ => e.call(getter, &args![this]).u32(),
    }
}

/// Calls virtual `0x88` (no arguments) on the item of each node of the list
/// that starts at `node`.
fn call_slot_88(e: &mut Engine, mut node: u32, null_item: NullItem) {
    while node != 0 {
        let item = list_item(e, node);
        if item != 0 {
            e.vcall(item, VTABLE_SLOT_88, &args![]);
        } else if null_item == NullItem::Stop {
            break;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// The file at `index` of `pFileIndex`.
fn compiled_file(e: &mut Engine, this: Ptr<TESDataHandler>, index: u32) -> u32 {
    e.mem
        .u32(this.at(TESDataHandler::pFileIndex).addr() + index * 4)
}

/// Appends `file` to `pFileIndex`, gives it the next compile index
/// (`TESFile` `00473210` takes the old count as a byte) and reports
/// "Too many selected files to compile!" (`Error`) from 0xFF files on.
fn add_file_to_compile(e: &mut Engine, this: Ptr<TESDataHandler>, file: u32) {
    let count = e.get(this, TESDataHandler::iNumCompile);
    e.mem
        .set_u32(this.at(TESDataHandler::pFileIndex).addr() + count * 4, file);
    e.set(this, TESDataHandler::iNumCompile, count.wrapping_add(1));
    typed_call!(
        crate::forms::FAMILY,
        0x0047_3210,
        crate::forms::methods::tesfile_initialize_file_header_info(
            e,
            crate::word_as(file),
            crate::word_as(count & 0xff)
        )
    );
    if e.get(this, TESDataHandler::iNumCompile) >= 0xff {
        e.call(0x0040_fbe0, &args![]);
    }
}

/// Opens the `Data\<name>*.bsa` archives of `file` (its name without the
/// extension): for every found file that is not empty, `DATA\<name>` is
/// opened through `ArchiveManager::OpenArchive` unless `00af5320` says it is
/// already open.
fn open_file_archives(e: &mut Engine, file: u32) {
    let name = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    e.with_stack(ARCHIVE_FRAME_SIZE, |e, frame| {
        let base_name = frame.addr() + ARCHIVE_BASE_NAME;
        let search = frame.addr() + ARCHIVE_SEARCH;
        let find_data = frame.addr() + ARCHIVE_FIND_DATA;
        let path = frame.addr() + ARCHIVE_PATH;
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(base_name),
                crate::word_as(0x104u32),
                crate::word_as(name)
            )
        );
        let dot = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(base_name),
                crate::word_as(0x2eu32)
            )
        )
        .addr();
        if dot != 0 {
            e.mem.set_u8(dot, 0);
        }
        e.call(
            FORMAT_S,
            &args![search, 0x104u32, BSA_SEARCH_FORMAT, base_name],
        );
        let handle = e.call(FIND_FIRST_FILE_A, &args![search, find_data]).u32();
        if handle != INVALID_HANDLE {
            loop {
                let size_high = e.mem.u32(find_data + FIND_DATA_SIZE_HIGH);
                let size_low = e.mem.u32(find_data + FIND_DATA_SIZE_LOW);
                if size_high != 0 || size_low != 0 {
                    e.call(
                        FORMAT_S,
                        &args![
                            path,
                            0x104u32,
                            BSA_PATH_FORMAT,
                            find_data + FIND_DATA_FILE_NAME
                        ],
                    );
                    if typed_call!(
                        crate::archives::FAMILY,
                        0x00af_5320,
                        crate::archives::registry::find_by_name(e, crate::word_as(path))
                    )
                    .into_ret()
                    .u32()
                        == 0
                    {
                        let is_override = archive_override_seam(e, path).unwrap_or(0);
                        typed_call!(
                            crate::archives::FAMILY,
                            0x00af_4be0,
                            crate::archives::opening::open_archive(
                                e,
                                crate::word_as(path),
                                crate::word_as(0u32),
                                crate::word_as(is_override)
                            )
                        );
                    }
                }
                if e.call(FIND_NEXT_FILE_A, &args![handle, find_data]).u32() == 0 {
                    break;
                }
            }
            e.call(FIND_CLOSE, &args![handle]);
        }
    });
}

/// The call of `ArchiveManager::OpenArchive` (`00af4be0`) at `0x463855` in
/// [`open_file_archives`] (its third word, "is an override", 0 in the exe). JIP LN NVSE's G130
/// (a fix, the row `NV_JIP_GAME_PATCHES`; JIP puts it in only when `Data\*.override` files exist)
/// calls its `LoadBSAFileHook` there, which sets that word to whether the archive has such a
/// file: the seam at `0x463855` answers the word, asked with the archive's path. With the word's
/// `FIXES` bit clear: one load, then none (the exe's 0).
#[inline]
fn archive_override_seam(e: &mut Engine, path: u32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        return e.site(0x0046_3855, &[path]);
    }
    None
}

// Callees and data of the placement of projectiles and explosions.
/// `009bca60`: creates a projectile (cdecl, 16 words) and `009ac9c0`: creates
/// an explosion (cdecl, 16 words).
const PROJECTILE_CREATE: u32 = 0x009b_ca60;
const EXPLOSION_CREATE: u32 = 0x009a_c9c0;
/// `"CELLS: Trying to create an explosion in an unloaded cell: %i, %i."`.
const UNLOADED_CELL_FORMAT: u32 = 0x0101_8c08;
/// Form ids of the base forms for which an explosion is created with the
/// player as the cause.
const PLAYER_EXPLOSION_FORM_IDS: [u32; 3] = [0x000c_def0, 0x0016_af00, 0x0017_2fbd];

// Typed from 0046a080
/// Creates a projectile for `base_form` (a `PROJ` form, else null is
/// returned) at `position` (three floats) with `rotation` (three floats): the
/// target cell is `cell` unless `world_space` is not null, then it is the
/// cell of that world space at the position (the position as integers, `>>
/// 12`; a log message when there is none). With no target cell the answer is
/// null; else it is the answer of `009bca60` (16 words: the base form, three
/// zeros, the position, the rotation z and x, four zeros, two floats `0.0`,
/// the cell). `this` is not read. Called by `004698a0`.
pub fn fn_0046a080(
    e: &mut Engine,
    _this: Ptr<TESDataHandler>,
    base_form: u32,
    position: Ptr,
    rotation: Ptr,
    cell: u32,
    world_space: u32,
) -> u32 {
    if base_form == 0
        || typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base_form))
        )
        .into_ret()
        .u32()
            != FORM_TYPE_PROJECTILE
    {
        return 0;
    }
    let target_cell = if world_space != 0 {
        let x = e.mem.u32(position.addr());
        let x = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x))
        )
        .into_ret()
        .i32()
            >> 12;
        let y = e.mem.u32(position.addr() + 4);
        let y = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(y))
        )
        .into_ret()
        .i32()
            >> 12;
        let found = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_75a0,
            crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                e,
                crate::word_as(world_space),
                crate::word_as(x),
                crate::word_as(y)
            )
        )
        .addr();
        if found == 0 {
            e.call(LOG_MESSAGE, &args![UNLOADED_CELL_FORMAT, x, y]);
        }
        found
    } else {
        cell
    };
    if target_cell == 0 {
        return 0;
    }
    let position_words: Vec<u32> = (0..3).map(|i| e.mem.u32(position.addr() + 4 * i)).collect();
    let rotation_x = e.mem.u32(rotation.addr());
    let rotation_z = e.mem.u32(rotation.addr() + 8);
    e.call(
        PROJECTILE_CREATE,
        &args![
            base_form,
            0u32,
            0u32,
            0u32,
            position_words[0],
            position_words[1],
            position_words[2],
            rotation_z,
            rotation_x,
            0u32,
            0u32,
            0u32,
            0u32,
            0.0f32,
            0.0f32,
            target_cell
        ],
    )
    .u32()
}

// Typed from 0046a190
/// Creates an explosion for `base_form` (an `EXPL` form, else null is
/// returned), the same way `fn_0046a080` places a projectile: the target
/// cell is `cell` or, with a world space, the cell at the position (a log
/// message when there is none and the player is in another world space). The
/// rotation (three floats, z first) builds a matrix; the cause is the player
/// when the form id is one of [`PLAYER_EXPLOSION_FORM_IDS`], else none. The
/// answer is that of `009ac9c0` (the base form, the cause, 0, the cell, the
/// position, the nine matrix words). Without a target cell but with a world
/// space the new explosion is made persistent and its extra data list gets
/// the persistent cell of the world space (`005f36f0`, a word at `+0x34`).
/// `this` is not read.
pub fn fn_0046a190(
    e: &mut Engine,
    _this: Ptr<TESDataHandler>,
    base_form: u32,
    position: Ptr,
    rotation: Ptr,
    cell: u32,
    world_space: u32,
) -> u32 {
    if base_form == 0
        || typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base_form))
        )
        .into_ret()
        .u32()
            != FORM_TYPE_EXPLOSION
    {
        return 0;
    }
    let target_cell = if world_space != 0 {
        let x = e.mem.u32(position.addr());
        let x = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x))
        )
        .into_ret()
        .i32()
            >> 12;
        let y = e.mem.u32(position.addr() + 4);
        let y = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(y))
        )
        .into_ret()
        .i32()
            >> 12;
        let found = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_75a0,
            crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                e,
                crate::word_as(world_space),
                crate::word_as(x),
                crate::word_as(y)
            )
        )
        .addr();
        if found == 0 {
            let player = e.global::<u32>(PLAYER_SINGLETON);
            let player_world_space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(player)
                )
            )
            .into_ret()
            .u32();
            if world_space != player_world_space {
                e.call(LOG_MESSAGE, &args![UNLOADED_CELL_FORMAT, x, y]);
            }
        }
        found
    } else {
        cell
    };
    let rotation_words: Vec<u32> = (0..3).map(|i| e.mem.u32(rotation.addr() + 4 * i)).collect();
    let position_words: Vec<u32> = (0..3).map(|i| e.mem.u32(position.addr() + 4 * i)).collect();
    let explosion = e.with_stack(0x24, |e, matrix| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9780,
            crate::nimain::matrix3::from_euler_angles_zyx(
                e,
                crate::word_as(matrix),
                crate::word_as(rotation_words[2]),
                crate::word_as(rotation_words[1]),
                crate::word_as(rotation_words[0])
            )
        );
        let mut cause = 0u32;
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base_form));
        if PLAYER_EXPLOSION_FORM_IDS.contains(&form_id) {
            cause = e.global::<u32>(PLAYER_SINGLETON);
        }
        let mut words = args![base_form, cause, 0u32, target_cell];
        words.extend(&position_words);
        for i in 0..9 {
            let word = e.mem.u32(matrix.addr() + 4 * i);
            words.push(word);
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_c9c0,
            crate::ai::explosion::fn_009ac9c0(
                e,
                crate::word_as(words[0]),
                crate::word_as(words[1]),
                crate::word_as(words[2]),
                crate::word_as(words[3]),
                crate::word_as(words[4]),
                crate::word_as(words[5]),
                crate::word_as(words[6]),
                crate::word_as(words[7]),
                crate::word_as(words[8]),
                crate::word_as(words[9]),
                crate::word_as(words[10]),
                crate::word_as(words[11]),
                crate::word_as(words[12]),
                crate::word_as(words[13]),
                crate::word_as(words[14]),
                crate::word_as(words[15])
            )
        )
        .addr()
    });
    if target_cell == 0 && world_space != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_5480,
            crate::cell_refs::refr_animation::set_ref_persists(
                e,
                crate::word_as(explosion),
                crate::word_as(1u32)
            )
        );
        let persistent_cell = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(world_space))
        )
        .into_ret()
        .u32();
        let extra_list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(explosion)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d390,
            crate::extra_data::packages::set_persistent_cell(
                e,
                crate::word_as(extra_list),
                crate::word_as(persistent_cell)
            )
        );
    }
    explosion
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0046_19b0, fn_004619b0(Ptr<TESDataHandler>)),
        entry!(0x0046_3070, fn_00463070(Ptr<TESDataHandler>, u8) -> bool),
        entry!(
            0x0046_a080,
            fn_0046a080(Ptr<TESDataHandler>, u32, Ptr, Ptr, u32, u32) -> u32
        ),
        entry!(
            0x0046_a190,
            fn_0046a190(Ptr<TESDataHandler>, u32, Ptr, Ptr, u32, u32) -> u32
        ),
    ]
}
