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
const FORM_VTABLE_SLOT_128: u32 = 0x128;
const FORM_VTABLE_SLOT_130: u32 = 0x130;
/// The logging `printf` (cdecl: format, then the arguments).
const LOG_MESSAGE: u32 = 0x005b_5e40;

// Singletons and globals (the exe addresses of the variables).
/// `TESForm::pAllForms` (pointer variable).
const ALL_FORMS_MAP: u32 = 0x011c_54c0;
/// The form list the clear empties first (pointer).
const FORM_LIST: u32 = 0x011c_54c4;
/// The `TES` singleton (pointer variable).
const TES_SINGLETON: u32 = 0x011d_ea10;
/// The `PlayerCharacter` singleton (pointer variable).
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
/// The `Main` singleton, asked which idle-manager reset to run (pointer).
const MAIN_SINGLETON: u32 = 0x011d_ea0c;
/// The `TESIdleManager` singleton (pointer variable).
const IDLE_MANAGER: u32 = 0x011c_b6a0;
/// The `BGSCameraPathManager` singleton (pointer variable).
const CAMERA_PATH_MANAGER: u32 = 0x011c_a700;
/// A word the clear zeroes; nothing in the executable reads it.
const LOADED_DATA_WORD: u32 = 0x011c_b96c;
/// The default water form.
const DEFAULT_WATER_TYPE: u32 = 0x011c_a53c;
/// The words `ClearData` clears at its end (`0x011ca220` to `0x011ca26c`,
/// without `0x011ca24c` and `0x011ca264`).
const CLEARED_WORDS: [u32; 18] = [
    0x011c_a220,
    0x011c_a224,
    0x011c_a228,
    0x011c_a22c,
    0x011c_a230,
    0x011c_a234,
    0x011c_a238,
    0x011c_a23c,
    0x011c_a240,
    0x011c_a244,
    0x011c_a248,
    0x011c_a250,
    0x011c_a254,
    0x011c_a258,
    0x011c_a25c,
    0x011c_a260,
    0x011c_a268,
    0x011c_a26c,
];

// Strings.
/// `"UNKNOWN"`.
const UNKNOWN_FILE_NAME: u32 = 0x0101_5890;
/// `"FORMS: Form '%s' (%08X) of type %s in file '%s' was not freed."`.
const FORM_LEAKED_FORMAT: u32 = 0x0101_8630;
/// `"FORMS: Forms were leaked during ClearData. Check Warnings file for more info."`.
const FORMS_LEAKED_MESSAGE: u32 = 0x0101_85e0;

/// Empties a form list the way `ClearData` does: while the list's first
/// item is not null, removes the first node and destroys the item through
/// its vtable (slot `0x10`, the scalar deleting destructor, with the flag 1).
fn drain_list(e: &mut Engine, list: Ptr<BSSimpleList>) {
    loop {
        let head_item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let item = e.mem.u32(head_item);
        if item == 0 {
            break;
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
        e.vcall(item, FORM_VTABLE_DELETE, &args![1u32]);
    }
}

/// `drain_list` without destroying the items: removes every node of the list
/// (`listTopicInfos`, whose items the topics own).
fn pop_list(e: &mut Engine, list: Ptr<BSSimpleList>) {
    loop {
        let head_item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        if e.mem.u32(head_item) == 0 {
            break;
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 0045dfe0
/// `TESDataHandler::ClearData`: destroys everything the data handler loaded, in a fixed order.
pub fn tes_data_handler_clear_data(e: &mut Engine, this: Ptr<TESDataHandler>) -> bool {
    e.set(this, TESDataHandler::bClearingData, true);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_4e50,
        crate::forms::plugin_loading::clean_up_bad_forms(e, crate::word_as(this))
    );
    let object: u32 = e.global(FORM_LIST);
    typed_call!(
        crate::forms::FAMILY,
        0x0086_3db0,
        crate::forms::component_queries::tessaveloadgame_release(e, crate::word_as(object))
    );
    let tes: u32 = e.global(TES_SINGLETON);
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
    typed_call!(
        crate::forms::FAMILY,
        0x0046_0170,
        crate::forms::fields::tes_write_u32_at_88(e, crate::word_as(Ptr::<()>::new(tes)))
    );
    let tes_object = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b5d0,
        crate::dispatch::scene::loaded_lock(e, crate::word_as(tes))
    )
    .addr();
    typed_call!(
        crate::forms::FAMILY,
        0x004e_e920,
        crate::forms::run_004ee920::fn_004ee920(e, crate::word_as(tes_object))
    );
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_8d70,
        crate::garbage::collect::garbage_collector_clear_all(e, 0)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004f_f190,
        crate::dispatch::forward::bgs_talking_activator_clear_radio_station_list(e)
    );
    let player: u32 = e.global(PLAYER_SINGLETON);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_2f90,
        crate::ai::methods::player_character_remove_player_map_marker(e, crate::word_as(player))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004c_1c40,
        crate::forms::methods::inventorychanges_destruct(e)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0059_3210,
        crate::forms::methods::initialize_globals_3(e)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0058_d710,
        crate::forms::bgs_default_object_manager::dispose(e)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_0190,
        crate::forms::methods::tesdatahandler_initialize_globals_flag_2(e)
    );
    drain_list(e, this.at(TESDataHandler::listScripts));
    drain_list(e, this.at(TESDataHandler::listListForms));
    drain_list(e, this.at(TESDataHandler::listMenuIcons));
    drain_list(e, this.at(TESDataHandler::listHeadParts));
    drain_list(e, this.at(TESDataHandler::listHair));
    drain_list(e, this.at(TESDataHandler::listEyes));
    drain_list(e, this.at(TESDataHandler::listRaces));
    e.set_global(LOADED_DATA_WORD, 0u32);
    drain_list(e, this.at(TESDataHandler::listZones));
    drain_list(e, this.at(TESDataHandler::listClimates));
    drain_list(e, this.at(TESDataHandler::listWeather));
    drain_list(e, this.at(TESDataHandler::listClasses));
    drain_list(e, this.at(TESDataHandler::listFactions));
    drain_list(e, this.at(TESDataHandler::listChallenges));
    drain_list(e, this.at(TESDataHandler::listReputations));
    drain_list(e, this.at(TESDataHandler::listRecipes));
    drain_list(e, this.at(TESDataHandler::listCasinos));
    drain_list(e, this.at(TESDataHandler::listRecipeCategories));
    drain_list(e, this.at(TESDataHandler::listAmmoEffects));
    drain_list(e, this.at(TESDataHandler::listGlobals));
    drain_list(e, this.at(TESDataHandler::listVoiceTypes));
    drain_list(e, this.at(TESDataHandler::listImpactData));
    drain_list(e, this.at(TESDataHandler::listImpactDataSet));
    drain_list(e, this.at(TESDataHandler::listQuests));
    drain_list(e, this.at(TESDataHandler::listTopics));
    typed_call!(
        crate::forms::FAMILY,
        0x0061_a270,
        crate::forms::unplaced_a_006::clear_default_topics(e)
    );
    pop_list(e, this.at(TESDataHandler::listTopicInfos));
    let cell_count = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(
            e,
            crate::word_as(this.at(TESDataHandler::arrayInteriorCells))
        )
    )
    .into_ret()
    .i32();
    for index in 0..cell_count {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.at(TESDataHandler::arrayInteriorCells), index)
        );
        let cell = e.mem.u32(slot);
        if cell != 0 {
            e.vcall(cell, 0x10, &args![1u32]);
        }
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0096_ad30,
        crate::ai::run_0096ad00::fn_0096ad30(
            e,
            crate::word_as(this.at(TESDataHandler::arrayInteriorCells)),
            crate::word_as(0u32)
        )
    );
    drain_list(e, this.at(TESDataHandler::listWorldSpaces));
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_8d70,
        crate::garbage::collect::garbage_collector_clear_all(e, 0)
    );
    drain_list(e, this.at(TESDataHandler::listSounds));
    let list = typed_call!(
        crate::forms::FAMILY,
        0x0046_0090,
        crate::forms::lifecycle::tesdatahandler_address_of_list_music_types(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .ptr();
    drain_list(e, list);
    let list = typed_call!(
        crate::forms::FAMILY,
        0x0046_00b0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_media_sets(e, crate::word_as(this))
    )
    .into_ret()
    .ptr();
    drain_list(e, list);
    let list = typed_call!(
        crate::forms::FAMILY,
        0x0046_00d0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_media_location_controllers(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .ptr();
    drain_list(e, list);
    drain_list(e, this.at(TESDataHandler::listAcousticSpaces));
    drain_list(e, this.at(TESDataHandler::listLandTexts));
    drain_list(e, this.at(TESDataHandler::listMessages));
    let player_character: u32 = e.global(PLAYER_SINGLETON);
    if player_character != 0 {
        e.vcall(player_character, 0x10, &args![1u32]);
    }
    e.set_global(PLAYER_SINGLETON, 0u32);
    drain_list(e, this.at(TESDataHandler::listImageSpaces));
    drain_list(e, this.at(TESDataHandler::listImageSpaceModifiers));
    let object_list = e.get(this, TESDataHandler::pObjectList);
    typed_call!(
        crate::forms::FAMILY,
        0x0051_02e0,
        crate::forms::run_0050fe50::fn_005102e0(e, crate::word_as(object_list))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(
            e,
            crate::word_as(this.at(TESDataHandler::arrayAddonNodes))
        )
    );
    drain_list(e, this.at(TESDataHandler::listSpellItems));
    drain_list(e, this.at(TESDataHandler::listEnchantmentItems));
    drain_list(e, this.at(TESDataHandler::listPackages));
    drain_list(e, this.at(TESDataHandler::listCombatStyles));
    drain_list(e, this.at(TESDataHandler::listLoadScreens));
    drain_list(e, this.at(TESDataHandler::listLoadScreenTypes));
    drain_list(e, this.at(TESDataHandler::listWater));
    e.set_global(DEFAULT_WATER_TYPE, 0u32);
    drain_list(e, this.at(TESDataHandler::animObjects));
    drain_list(e, this.at(TESDataHandler::listEffectShaders));
    drain_list(e, this.at(TESDataHandler::listProjectiles));
    drain_list(e, this.at(TESDataHandler::listExplosions));
    drain_list(e, this.at(TESDataHandler::listDebris));
    drain_list(e, this.at(TESDataHandler::listPerks));
    drain_list(e, this.at(TESDataHandler::listRadiation));
    drain_list(e, this.at(TESDataHandler::listDehydration));
    drain_list(e, this.at(TESDataHandler::listHunger));
    drain_list(e, this.at(TESDataHandler::listSleepDeprevation));
    drain_list(e, this.at(TESDataHandler::listPartData));
    // `TES` reset calls.
    let region_list = e.get(this, TESDataHandler::pRegionList);
    typed_call!(
        crate::forms::FAMILY,
        0x004f_6640,
        crate::forms::region::clear_region_list(e, crate::word_as(region_list))
    );
    let navmesh_obstacles = typed_call!(
        crate::pathing::FAMILY,
        0x006c_0720,
        crate::pathing::obstacle_manager::instance(e)
    )
    .addr();
    typed_call!(
        crate::pathing::FAMILY,
        0x006c_09f0,
        crate::pathing::obstacle_manager::clear_all_obstacles(e, crate::word_as(navmesh_obstacles))
    );
    let tes: u32 = e.global(TES_SINGLETON);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_af00,
        crate::cell_refs::tes_p2::tes_get_nav_mesh_info_map(e, crate::word_as(tes))
    )
    .addr()
        != 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_afb0,
            crate::cell_refs::tes_p2::tes_set_nav_mesh_info_map(
                e,
                crate::word_as(tes),
                crate::word_as(0u32)
            )
        );
    }
    let object: u32 = e.global(MAIN_SINGLETON);
    if object == 0
        || !typed_call!(
            crate::forms::FAMILY,
            0x004f_6de0,
            crate::forms::region::data_ignored(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
    {
        let idle_manager: u32 = e.global(IDLE_MANAGER);
        typed_call!(
            crate::forms::FAMILY,
            0x005f_fd20,
            crate::forms::idle_manager::release_all(e, crate::word_as(idle_manager))
        );
    } else {
        let idle_manager: u32 = e.global(IDLE_MANAGER);
        typed_call!(
            crate::forms::FAMILY,
            0x0060_0030,
            crate::forms::idle_manager::clear_root_forms(e, crate::word_as(idle_manager))
        );
    }
    let camera_path_manager: u32 = e.global(CAMERA_PATH_MANAGER);
    typed_call!(
        crate::forms::FAMILY,
        0x0058_ba40,
        crate::forms::bgscamerapathmanager::bgs_camera_path_manager_destroy_root_path_array_forms(
            e,
            crate::word_as(camera_path_manager)
        )
    );
    drain_list(e, this.at(TESDataHandler::listCameraShots));
    drain_list(e, this.at(TESDataHandler::listLightingTemplates));
    typed_call!(
        crate::magic::FAMILY,
        0x0040_8de0,
        crate::magic::effect_setting_collection::reset(e)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0066_f110,
        crate::forms::actorvalue::fn_0066f110(e)
    );
    drain_list(e, this.at(TESDataHandler::listNotes));
    drain_list(e, this.at(TESDataHandler::listRagdolls));
    drain_list(e, this.at(TESDataHandler::listCaravanDecks));
    if e.global::<u32>(ALL_FORMS_MAP) != 0 {
        report_leaked_forms(e);
    }

    // The file index: forget every loaded file.
    let file_count = e.get(this, TESDataHandler::iNumCompile);
    for index in 0..file_count {
        e.mem
            .set_u32(this.at(TESDataHandler::pFileIndex).addr() + 4 * index, 0);
    }
    e.set(this, TESDataHandler::iNumCompile, 0);

    let active_file = e.get(this, TESDataHandler::pActiveFile);
    if !e.get(this, TESDataHandler::bSaveLoadGame) && !active_file.is_null() {
        if typed_call!(
            crate::forms::FAMILY,
            0x0046_00f0,
            crate::forms::lifecycle::tesdatahandler_get_b_master_save(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            == 0
        {
            let active_file = e.get(this, TESDataHandler::pActiveFile);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_1d90,
                crate::forms::components::tesfile_clear_flag_active(
                    e,
                    crate::word_as(active_file),
                    crate::word_as(0u32)
                )
            );
        }
        let active_file = e.get(this, TESDataHandler::pActiveFile);
        if !active_file.is_null() {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_01a0,
                crate::forms::destroy::tesdatahandler_scalar_deleting_destructor(
                    e,
                    crate::word_as(active_file),
                    crate::word_as(1u32)
                )
            );
        }
        e.set(this, TESDataHandler::pActiveFile, Ptr::NULL);
        e.set(this, TESDataHandler::iNextID, 0x800);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_0160,
        crate::forms::methods::tesdatahandler_initialize_globals_flag(e)
    );
    for word in CLEARED_WORDS {
        e.set_global(word, 0u32);
    }
    e.set(this, TESDataHandler::bClearingData, false);
    e.set(this, TESDataHandler::pItemDetectedShader, Ptr::NULL);
    e.set(this, TESDataHandler::pSpotterShader, Ptr::NULL);
    e.set(this, TESDataHandler::pCateyeMobileShader, Ptr::NULL);
    true
}

/// The leak report at the end of `ClearData`: walks `TESForm::pAllForms`
/// with warnings disabled around it. A form of type 3 is
/// released through `00460110` and its virtual `0x128` (arguments 0 and 1);
/// any other is logged (`FORMS: Form '%s' (%08X) of type %s in file '%s' was
/// not freed.`, with the file of the form's last source file or `UNKNOWN`)
/// and removed from the map with `SetAt(key, 0)`. If any was logged, a final
/// message says so.
fn report_leaked_forms(e: &mut Engine) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b2b0,
        crate::cell_refs::methods::message_handler_inc_disable_warning_count(
            e,
            crate::word_as(1u32)
        )
    );
    let mut leaked = false;
    e.with_stack(12, |e, locals| {
        // position, key, form: the three out parameters of `GetNext`.
        let position = locals.addr();
        let key = locals.addr() + 4;
        let form_slot = locals.addr() + 8;
        e.mem.set_u32(form_slot, 0);
        e.mem.set_u32(key, 0);
        let all_forms: u32 = e.global(ALL_FORMS_MAP);
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(all_forms))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            let all_forms: u32 = e.global(ALL_FORMS_MAP);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(all_forms),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(form_slot)
                )
            );
            let form = e.mem.u32(form_slot);
            if form == 0 {
                continue;
            }
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )
            .into_ret()
            .u32()
                == 3
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_0110,
                    crate::forms::operations::tesdatahandler_invoke_form_list_clear(
                        e,
                        crate::word_as(Ptr::<()>::new(form))
                    )
                );
                e.vcall(form, FORM_VTABLE_SLOT_128, &args![0u32, 1u32]);
                continue;
            }
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(form), crate::word_as(-1i32))
            )
            .into_ret()
            .u32();
            let file_name = if file != 0 {
                let file = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4e60,
                    crate::forms::tesform::get_file(e, crate::word_as(form), crate::word_as(-1i32))
                )
                .into_ret()
                .u32();
                let name = typed_call!(
                    crate::scene::FAMILY,
                    0x0089_1170,
                    crate::scene::frame::member_at_20(e, crate::word_as(file))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_4f30,
                    crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(name))
                )
                .into_ret()
                .u32()
            } else {
                UNKNOWN_FILE_NAME
            };
            let type_name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_0e30,
                crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                    e,
                    crate::word_as(form)
                )
            )
            .into_ret()
            .u32();
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            // The 0 the code pushes before this call is not an argument (the
            // callee does not pop it; see the module notes).
            let editor_id = e.vcall(form, FORM_VTABLE_SLOT_130, &args![]).u32();
            let editor_id = typed_call!(
                crate::forms::FAMILY,
                0x0046_4f30,
                crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(editor_id))
            )
            .into_ret()
            .u32();
            e.call(
                LOG_MESSAGE,
                &args![FORM_LEAKED_FORMAT, editor_id, form_id, type_name, file_name],
            );
            let key_value = e.mem.u32(key);
            let all_forms: u32 = e.global(ALL_FORMS_MAP);
            typed_call!(
                crate::save::FAMILY,
                0x0084_4700,
                crate::save::refs::set_at(
                    e,
                    crate::word_as(all_forms),
                    crate::word_as(key_value),
                    crate::word_as(0u32)
                )
            );
            leaked = true;
        }
    });
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b2b0,
        crate::cell_refs::methods::message_handler_inc_disable_warning_count(
            e,
            crate::word_as(0u32)
        )
    );
    if leaked {
        e.call(LOG_MESSAGE, &args![FORMS_LEAKED_MESSAGE]);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0045_dfe0,
        tes_data_handler_clear_data(Ptr<TESDataHandler>) -> bool
    )]
}
