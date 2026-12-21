use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, BSSimpleList, NiPoint3};
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `PlayerCharacter` (Xbox PDB), 0xE50 bytes on PC. Only the fields the
    /// translations use are listed; each is at the PDB offset minus 0x10.
    /// Members that are objects embedded by value are `Inline<..>`: their
    /// address is what the code uses.
    pub struct PlayerCharacter: 0xE50 {
        /// `pCurrentProcess` (Xbox PDB, `MobileObject`).
        0x68 pCurrentProcess: Ptr,
        /// `pMyKiller` (Xbox PDB, `Actor`).
        0xC0 pMyKiller: Ptr,
        /// `PlayerAchievements` (Xbox PDB): three `AchievementInstance` of
        /// 0xC bytes (a flag byte, a word, a flag byte).
        0x1C8 PlayerAchievements: Inline<()>,
        /// `pQueuedTargetLoc` (Xbox PDB).
        0x1EC pQueuedTargetLoc: Ptr,
        /// `pQueuedWeaponAttach` (Xbox PDB).
        0x1F0 pQueuedWeaponAttach: Ptr,
        /// `fTimeSinceLastAmmoRegenTick` (Xbox PDB).
        0x1F4 fTimeSinceLastAmmoRegenTick: f32,
        /// `cShotsSinceLastAmmoRegen` (Xbox PDB).
        0x1F8 cShotsSinceLastAmmoRegen: u8,
        /// `iSandmanDetection` (Xbox PDB).
        0x1FC iSandmanDetection: u32,
        /// `iCombatPersue` (Xbox PDB).
        0x200 iCombatPersue: u32,
        /// `bTravelUseDoor` (Xbox PDB).
        0x204 bTravelUseDoor: bool,
        /// `bOnElevator` (Xbox PDB).
        0x205 bOnElevator: bool,
        /// `pClosestConversation` (Xbox PDB).
        0x208 pClosestConversation: Ptr,
        /// `btransporting` (Xbox PDB).
        0x20C btransporting: bool,
        /// `pActiveEffectList` (Xbox PDB): `BSSimpleList<ActiveEffect *> *`.
        0x210 pActiveEffectList: Ptr,
        /// `pCurrentSpell` (Xbox PDB).
        0x214 pCurrentSpell: Ptr,
        /// `pDesiredTarget` (Xbox PDB).
        0x218 pDesiredTarget: Ptr,
        /// `pCameraCaster` (Xbox PDB): `CameraCaster *`.
        0x21C pCameraCaster: Ptr,
        /// `pAIConversationRunning` (Xbox PDB).
        0x224 pAIConversationRunning: Ptr,
        /// `iNumberofStealWarnings` (Xbox PDB).
        0x228 iNumberofStealWarnings: u32,
        /// `fStealWarningTimer` (Xbox PDB).
        0x22C fStealWarningTimer: f32,
        /// `iNumberofPickpocketWarnings` (Xbox PDB).
        0x230 iNumberofPickpocketWarnings: u32,
        /// `fPickPocketWarningTimer` (Xbox PDB).
        0x234 fPickPocketWarningTimer: f32,
        /// `EatDrinkItems` (Xbox PDB): `BSSimpleList<MagicItem *> *`.
        0x238 EatDrinkItems: Ptr,
        /// `QueuedWornEnchantments` (Xbox PDB): `BSSimpleList<TESBoundObject *> *`.
        0x23C QueuedWornEnchantments: Ptr,
        /// `bShowQuestItemsInInventory` (Xbox PDB).
        0x240 bShowQuestItemsInInventory: bool,
        /// `TemporaryActorValueModifiers` (Xbox PDB): 77 floats.
        0x244 TemporaryActorValueModifiers: Inline<()>,
        /// `ScriptActorValueModifiers` (Xbox PDB): 77 floats.
        0x378 ScriptActorValueModifiers: Inline<()>,
        /// `fHealthModifier` (Xbox PDB).
        0x4AC fHealthModifier: f32,
        /// `DamageActorValueModifiers` (Xbox PDB): 77 floats.
        0x4B0 DamageActorValueModifiers: Inline<()>,
        /// `listNotes` (Xbox PDB): `BSSimpleList<BGSNote *>`.
        0x5E4 listNotes: Inline<BSSimpleList>,
        /// `pIronsightsDOFInstance` (Xbox PDB).
        0x5EC pIronsightsDOFInstance: Ptr,
        /// `pVatsDOFInstance` (Xbox PDB).
        0x5F0 pVatsDOFInstance: Ptr,
        /// `pVatsDRBInstance` (Xbox PDB).
        0x5F4 pVatsDRBInstance: Ptr,
        /// `bHostileDetection` (Xbox PDB).
        0x5F8 bHostileDetection: bool,
        /// `bIsAcousticSpaceTransition` (Xbox PDB).
        0x5F9 bIsAcousticSpaceTransition: bool,
        /// `pListOfTeammates` (Xbox PDB): `BSSimpleList<Actor *>`.
        0x5FC pListOfTeammates: Inline<BSSimpleList>,
        /// `pLastExtDoorActivated` (Xbox PDB).
        0x604 pLastExtDoorActivated: Ptr,
        /// `bSpeaking` (Xbox PDB).
        0x608 bSpeaking: bool,
        /// `pListofActions` (Xbox PDB): `BSSimpleList<PlayerActionObject *> *`.
        0x60C pListofActions: Ptr,
        /// `pListofCasinoData` (Xbox PDB): `BSSimpleList<CasinoData *> *`.
        0x610 pListofCasinoData: Ptr,
        /// `pInactiveListofCaravanCards` (Xbox PDB).
        0x614 pInactiveListofCaravanCards: Ptr,
        /// `pActiveListofCaravanCards` (Xbox PDB).
        0x618 pActiveListofCaravanCards: Ptr,
        /// `iCaravanCapWinnings` (Xbox PDB).
        0x61C iCaravanCapWinnings: u32,
        /// `iCaravanCapLosses` (Xbox PDB).
        0x620 iCaravanCapLosses: u32,
        /// `iCaravanWinnings` (Xbox PDB).
        0x624 iCaravanWinnings: u32,
        /// `iCaravanLosses` (Xbox PDB).
        0x628 iCaravanLosses: u32,
        /// `iCaravanLargestWinning` (Xbox PDB).
        0x62C iCaravanLargestWinning: u32,
        /// `iCasinoCheatLevel` (Xbox PDB).
        0x630 iCasinoCheatLevel: u32,
        /// `spGrabSpring` (Xbox PDB): an embedded `NiPointer`.
        0x634 spGrabSpring: Inline<()>,
        /// `pGrabbedObject` (Xbox PDB).
        0x638 pGrabbedObject: Ptr,
        /// `eGrabType` (Xbox PDB).
        0x63C eGrabType: u32,
        /// `fGrabObjectWeight` (Xbox PDB).
        0x640 fGrabObjectWeight: f32,
        /// `fGrabDistance` (Xbox PDB).
        0x644 fGrabDistance: f32,
        /// `bsave3rdPerson` (Xbox PDB).
        0x648 bsave3rdPerson: bool,
        /// `b3rdPersonSaved` (Xbox PDB).
        0x649 b3rdPersonSaved: bool,
        /// `b3rdPerson` (Xbox PDB).
        0x64A b3rdPerson: bool,
        /// `bActually3rdPerson` (Xbox PDB).
        0x64B bActually3rdPerson: bool,
        /// `bWant3rdPerson` (Xbox PDB).
        0x64C bWant3rdPerson: bool,
        /// `bTemp3rdPerson` (Xbox PDB).
        0x64D bTemp3rdPerson: bool,
        /// `bTemp3rdPersonSwitchBack` (Xbox PDB).
        0x64E bTemp3rdPersonSwitchBack: bool,
        /// `bTemp1stPerson` (Xbox PDB).
        0x64F bTemp1stPerson: bool,
        /// `bTemp1stPersonSwitchBack` (Xbox PDB).
        0x650 bTemp1stPersonSwitchBack: bool,
        /// `bAlwaysRun` (Xbox PDB).
        0x651 bAlwaysRun: bool,
        /// `bAutoMove` (Xbox PDB).
        0x652 bAutoMove: bool,
        /// `iSleepTime` (Xbox PDB).
        0x654 iSleepTime: u32,
        /// `bIsSleeping` (Xbox PDB).
        0x658 bIsSleeping: bool,
        /// `fsecondRunning` (Xbox PDB).
        0x660 fsecondRunning: f32,
        /// `fsecondSwimming` (Xbox PDB).
        0x664 fsecondSwimming: f32,
        /// `fsecondSneaking` (Xbox PDB).
        0x668 fsecondSneaking: f32,
        /// `bActorinSneakRange` (Xbox PDB).
        0x66C bActorinSneakRange: bool,
        /// `bCanFastTravel` (Xbox PDB).
        0x66D bCanFastTravel: bool,
        /// `bCanWait` (Xbox PDB).
        0x66E bCanWait: bool,
        /// `fWorldFOV` (Xbox PDB).
        0x670 fWorldFOV: f32,
        /// `f1stPersonFOV` (Xbox PDB).
        0x674 f1stPersonFOV: f32,
        /// `f3rdPersonFOV` (Xbox PDB).
        0x678 f3rdPersonFOV: f32,
        /// `iNumberTraining` (Xbox PDB).
        0x67C iNumberTraining: u32,
        /// `ucControlsDisabled` (Xbox PDB).
        0x680 ucControlsDisabled: u8,
        /// `bBlockActivate` (Xbox PDB).
        0x681 bBlockActivate: bool,
        /// `fBlockActivateTimer` (Xbox PDB).
        0x684 fBlockActivateTimer: f32,
        /// `p1stPersonBipedAnim` (Xbox PDB).
        0x68C p1stPersonBipedAnim: Ptr,
        /// `p1stPersonAnimation` (Xbox PDB).
        0x690 p1stPersonAnimation: Ptr,
        /// `sp1stPerson3D` (Xbox PDB): an embedded `NiPointer`.
        0x694 sp1stPerson3D: Inline<()>,
        /// `fEyeHeight` (Xbox PDB).
        0x698 fEyeHeight: f32,
        /// `spInventoryPC` (Xbox PDB): an embedded `NiPointer`.
        0x69C spInventoryPC: Inline<()>,
        /// `pInventoryAnimation` (Xbox PDB).
        0x6A0 pInventoryAnimation: Ptr,
        /// `pInventoryWeaponEffect` (Xbox PDB).
        0x6A4 pInventoryWeaponEffect: Ptr,
        /// `listTopics` (Xbox PDB): `BSSimpleList<TESTopic *>`.
        0x6A8 listTopics: Inline<BSSimpleList>,
        /// `listQuestLog` (Xbox PDB).
        0x6B0 listQuestLog: Inline<BSSimpleList>,
        /// `pActiveQuest` (Xbox PDB).
        0x6B8 pActiveQuest: Ptr,
        /// `listObjectives` (Xbox PDB).
        0x6BC listObjectives: Inline<BSSimpleList>,
        /// `listQuestTargets` (Xbox PDB).
        0x6C4 listQuestTargets: Inline<BSSimpleList>,
        /// `bGreetingPlayer` (Xbox PDB).
        0x6CC bGreetingPlayer: bool,
        /// `ihourstosleep` (Xbox PDB).
        0x6D4 ihourstosleep: u32,
        /// `cMurder` (Xbox PDB).
        0x6D8 cMurder: u8,
        /// `iAmountStolenSold` (Xbox PDB).
        0x6DC iAmountStolenSold: u32,
        /// `fSortActorDistanceTimer` (Xbox PDB).
        0x6E0 fSortActorDistanceTimer: f32,
        /// `fSitHeadingDelta` (Xbox PDB).
        0x6E4 fSitHeadingDelta: f32,
        /// `bBeenAttacked` (Xbox PDB).
        0x6E8 bBeenAttacked: bool,
        /// `pSelectedSpell` (Xbox PDB).
        0x6EC pSelectedSpell: Ptr,
        /// `pSelectedScroll` (Xbox PDB).
        0x6F0 pSelectedScroll: Ptr,
        /// `pPlayerMapMarker` (Xbox PDB).
        0x6F4 pPlayerMapMarker: Ptr,
        /// `PlayerMarkerPath` (Xbox PDB): an embedded `TeleportPath`.
        0x6F8 PlayerMarkerPath: Inline<()>,
        /// `fProjectileReleaseTimer` (Xbox PDB).
        0x730 fProjectileReleaseTimer: f32,
        /// `iNumAdvance` (Xbox PDB).
        0x734 iNumAdvance: u32,
        /// `eskilladvance` (Xbox PDB).
        0x738 eskilladvance: u32,
        /// `pDefaultClass` (Xbox PDB).
        0x73C pDefaultClass: Ptr,
        /// `pClassBasedOn` (Xbox PDB).
        0x740 pClassBasedOn: Ptr,
        /// `pCrimeCounts` (Xbox PDB): five words.
        0x744 pCrimeCounts: Inline<()>,
        /// `pPendingPoison` (Xbox PDB).
        0x758 pPendingPoison: Ptr,
        /// `bChargen` (Xbox PDB).
        0x75C bChargen: bool,
        /// `bAllowEGMCacheClear` (Xbox PDB).
        0x75D bAllowEGMCacheClear: bool,
        /// `bTelekinesisSelected` (Xbox PDB).
        0x75E bTelekinesisSelected: bool,
        /// `pOccupiedRegion` (Xbox PDB).
        0x760 pOccupiedRegion: Ptr,
        /// `m_AllOccupiedRegions` (Xbox PDB): an embedded `TESRegionList`.
        0x764 m_AllOccupiedRegions: Inline<()>,
        /// `CurrentRegionSoundList` (Xbox PDB).
        0x774 CurrentRegionSoundList: Inline<BSSimpleList>,
        /// `StatusSoundHandle` (Xbox PDB): an embedded `BSSoundHandle`.
        0x77C StatusSoundHandle: Inline<()>,
        /// `pInitialStateBuffer` (Xbox PDB).
        0x788 pInitialStateBuffer: Ptr,
        /// `iTotalPlayingTime` (Xbox PDB).
        0x790 iTotalPlayingTime: u32,
        /// `iCharacterSeed` (Xbox PDB).
        0x794 iCharacterSeed: u32,
        /// `bAiControlledToPos` (Xbox PDB).
        0x798 bAiControlledToPos: bool,
        /// `bAiControlledFromPos` (Xbox PDB).
        0x799 bAiControlledFromPos: bool,
        /// `bAiControlledActivate` (Xbox PDB).
        0x79A bAiControlledActivate: bool,
        /// `bAiControlledPackage` (Xbox PDB).
        0x79B bAiControlledPackage: bool,
        /// `bInBorderContainedCell` (Xbox PDB).
        0x79C bInBorderContainedCell: bool,
        /// `bReturnToLastKnownGoodPosition` (Xbox PDB).
        0x79D bReturnToLastKnownGoodPosition: bool,
        /// `LastKnownGoodPosition` (Xbox PDB).
        0x7A0 LastKnownGoodPosition: Inline<NiPoint3>,
        /// `pLastKnownGoodLocation` (Xbox PDB).
        0x7AC pLastKnownGoodLocation: Ptr,
        /// `pBorderRegions` (Xbox PDB).
        0x7B0 pBorderRegions: Ptr,
        /// `pLastKnownMusicType` (Xbox PDB).
        0x7B4 pLastKnownMusicType: Ptr,
        /// `eDifficultyLevel` (Xbox PDB).
        0x7B8 eDifficultyLevel: u32,
        /// `eKillCameraSetting` (Xbox PDB).
        0x7C0 eKillCameraSetting: u32,
        /// `bBeingChased` (Xbox PDB).
        0x7C4 bBeingChased: bool,
        /// `bIsYoung` (Xbox PDB).
        0x7C5 bIsYoung: bool,
        /// `bIsToddler` (Xbox PDB).
        0x7C6 bIsToddler: bool,
        /// `bCanUsePowerArmor` (Xbox PDB).
        0x7C7 bCanUsePowerArmor: bool,
        /// `MapMarkerList` (Xbox PDB).
        0x7C8 MapMarkerList: Inline<BSSimpleList>,
        /// `pMapWorld` (Xbox PDB).
        0x7D0 pMapWorld: Ptr,
        /// `AudioMarkerList` (Xbox PDB).
        0x7D4 AudioMarkerList: Inline<BSSimpleList>,
        /// `pClosestAudioMarkerInfo` (Xbox PDB).
        0x7DC pClosestAudioMarkerInfo: Ptr,
        /// `fUFOCameraHeading` (Xbox PDB).
        0x7E0 fUFOCameraHeading: f32,
        /// `fUFOCameraPitch` (Xbox PDB).
        0x7E4 fUFOCameraPitch: f32,
        /// `UFOCameraPos` (Xbox PDB).
        0x7E8 UFOCameraPos: Inline<NiPoint3>,
        /// `iSelectedSpellCastSoundID` (Xbox PDB).
        0x7F4 iSelectedSpellCastSoundID: u32,
        /// `SelectedSpellCastSound` (Xbox PDB): an embedded `BSSoundHandle`.
        0x7F8 SelectedSpellCastSound: Inline<()>,
        /// `MagicFailureSounds` (Xbox PDB): six `BSSoundHandle` of 0xC bytes.
        0x804 MagicFailureSounds: Inline<()>,
        /// `DroppedRefList` (Xbox PDB): `BSSimpleList<TESObjectREFR *>`.
        0x84C DroppedRefList: Inline<BSSimpleList>,
        /// `RandomDoorSpaceMap` (Xbox PDB): an embedded `NiTMap`.
        0x854 RandomDoorSpaceMap: Inline<()>,
        /// `sp1stPersonLight` (Xbox PDB): an embedded `NiPointer`.
        0x864 sp1stPersonLight: Inline<()>,
        /// `sp3rdPersonLight` (Xbox PDB): an embedded `NiPointer`.
        0x868 sp3rdPersonLight: Inline<()>,
        /// `fDropAngleMod` (Xbox PDB).
        0x870 fDropAngleMod: f32,
        /// `fLastDropAngleMod` (Xbox PDB).
        0x874 fLastDropAngleMod: f32,
        /// `CharacterProgressionInfo` (Xbox PDB): an embedded `CharacterProgression`.
        0x878 CharacterProgressionInfo: Inline<()>,
        /// `Perks` (Xbox PDB): `BSSimpleList<PerkRankData *>`.
        0x87C Perks: Inline<BSSimpleList>,
        /// `PerkEntryLists` (Xbox PDB): 74 lists of 8 bytes.
        0x884 PerkEntryLists: Inline<BSSimpleList>,
        /// `CompanionPerks` (Xbox PDB).
        0xAD4 CompanionPerks: Inline<BSSimpleList>,
        /// `CompanionPerkEntryLists` (Xbox PDB): 74 lists of 8 bytes.
        0xADC CompanionPerkEntryLists: Inline<BSSimpleList>,
        /// `pAutoAimActor` (Xbox PDB).
        0xD2C pAutoAimActor: Ptr,
        /// `BulletAutoAim` (Xbox PDB).
        0xD30 BulletAutoAim: Inline<NiPoint3>,
        /// `spTargeted3D` (Xbox PDB): an embedded `NiPointer`.
        0xD3C spTargeted3D: Inline<()>,
        /// `bTarget3DDistant` (Xbox PDB).
        0xD40 bTarget3DDistant: bool,
        /// `pPlayersTargetActor` (Xbox PDB).
        0xD44 pPlayersTargetActor: Ptr,
        /// `pListofPercievedActors` (Xbox PDB).
        0xD48 pListofPercievedActors: Ptr,
        /// `fMenuModeButtonTimer` (Xbox PDB).
        0xD4C fMenuModeButtonTimer: f32,
        /// `fAmmoSwapButtonTimer` (Xbox PDB).
        0xD50 fAmmoSwapButtonTimer: f32,
        /// `bMenuModeButtonClicked` (Xbox PDB).
        0xD54 bMenuModeButtonClicked: bool,
        /// `kCamera3rdPersonShoulderOffset` (Xbox PDB).
        0xD58 kCamera3rdPersonShoulderOffset: Inline<NiPoint3>,
        /// `pCombatGroup` (Xbox PDB): `CombatGroup *`.
        0xD64 pCombatGroup: Ptr,
        /// `iTeammateCount` (Xbox PDB).
        0xD68 iTeammateCount: u32,
        /// `fCombatTimer` (Xbox PDB).
        0xD6C fCombatTimer: f32,
        /// `fYieldTimer` (Xbox PDB).
        0xD70 fYieldTimer: f32,
        /// `pWobbleNodes` (Xbox PDB): 0x60 bytes of node pointers.
        0xD74 pWobbleNodes: Inline<()>,
        /// `Cached1stPersonCameraPos` (Xbox PDB).
        0xDD4 Cached1stPersonCameraPos: Inline<NiPoint3>,
        /// `CachedWorldCameraPos` (Xbox PDB).
        0xDE0 CachedWorldCameraPos: Inline<NiPoint3>,
        /// `spCameraRigidBody` (Xbox PDB): an embedded `NiPointer`.
        0xDEC spCameraRigidBody: Inline<()>,
        /// `bPlayerInCombat` (Xbox PDB).
        0xDF0 bPlayerInCombat: bool,
        /// `bAllCombatTargetsSearching` (Xbox PDB).
        0xDF1 bAllCombatTargetsSearching: bool,
        /// `RockItLauncherAmmoList` (Xbox PDB): `BSSimpleArray<ItemChange *, 1024>`.
        0xDF4 RockItLauncherAmmoList: Inline<BSSimpleArray>,
        /// `bNightVisionOn` (Xbox PDB).
        0xE08 bNightVisionOn: bool,
        /// `pReputationUpdate` (Xbox PDB).
        0xE0C pReputationUpdate: Ptr,
        /// `fTimeInSlowMoCam` (Xbox PDB).
        0xE18 fTimeInSlowMoCam: f32,
        /// `fKillCamCooldown` (Xbox PDB).
        0xE1C fKillCamCooldown: f32,
        /// `bIgnoresGTM` (Xbox PDB).
        0xE20 bIgnoresGTM: bool,
        /// `bTurboISM` (Xbox PDB).
        0xE21 bTurboISM: bool,
        /// `fLastHelloTime` (Xbox PDB).
        0xE24 fLastHelloTime: f32,
        /// `fCounterAttackTimer` (Xbox PDB).
        0xE28 fCounterAttackTimer: f32,
        /// `bCounterAttackCamera` (Xbox PDB).
        0xE2C bCounterAttackCamera: bool,
        /// `bHasCateyeActive` (Xbox PDB).
        0xE2D bHasCateyeActive: bool,
        /// `bHasSpotterActive` (Xbox PDB).
        0xE2E bHasSpotterActive: bool,
        /// `fCheckForItems` (Xbox PDB).
        0xE30 fCheckForItems: f32,
        /// `bAlwaysHardcore` (Xbox PDB).
        0xE38 bAlwaysHardcore: bool,
        /// `HotKeyLastAmmo` (Xbox PDB): `BSSimpleArray<TESAmmo *, 1024>`.
        0xE3C HotKeyLastAmmo: Inline<BSSimpleArray>,
        /// PC only (not in the Xbox PDB): set to 0 by the constructor.
        0xE4C pcOnlyWord: u32,
    }
}

/// `_ftol2_sse` (`00ec62c0`): truncates the float in ST0 to an integer in
/// EAX; the uniform form passes it as a leading `f64` argument.
pub(crate) const FTOL: u32 = 0x00ec_62c0;
const UPDATE_FRAME_LOCALS: u32 = 0x560;

/// The address of the local at the (negative) frame offset `offset`.
fn local(frame: u32, offset: i32) -> u32 {
    frame
        .wrapping_add(UPDATE_FRAME_LOCALS)
        .wrapping_add(offset as u32)
}

/// The address `offset` bytes into the player.
fn at(this: Ptr<PlayerCharacter>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

// ---------------------------------------------------------------------
// Globals
// ---------------------------------------------------------------------

/// `PlayerCharacter *`.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The global object whose word at `+0x68` (read through `008d8520`) is handed
/// to `Sky::Update` and whose `00451530` test guards the border-region check.
const SKY_HOLDER_POINTER: u32 = 0x011d_ea10;
/// The `ModelLoader` singleton pointer (`ECX` of `ModelLoader::LoadFile`).
const MODEL_LOADER_POINTER: u32 = 0x011c_3b3c;
/// The object `0042ce10` is called on at the start of `Load3D`.
const LOAD_STATE_POINTER: u32 = 0x011d_df38;
/// The `TESIdleManager` singleton pointer (`ECX` of `GetRootFilenameList`).
const IDLE_MANAGER_POINTER: u32 = 0x011c_b6a0;
/// The calendar singleton.
const CALENDAR: u32 = 0x011d_e7b8;
/// The `ProcessLists` singleton.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The object whose float getter (`0084d030`) feeds `Sky::Update`.
const TIMER_SOURCE_011F6394: u32 = 0x011f_6394;
/// The lock object taken by `0040fbf0` and released by `0040fba0`, and the
/// byte that says the processing under it is enabled.
const PROCESS_LOCK: u32 = 0x011f_11a0;
/// The globals `0094e1d0`, `0094eaf0` and `0094eb40` fill with nodes found by
/// name (slot `0x9c`) in the player's models: the node named by `0094ead0`, the
/// "Camera1st" node, the "Camera3rd" node and the "Bip" node (the names are
/// the ones of the error messages).
const NODE_BY_EAD0_SLOT: u32 = 0x011e_07cc;
const NODE_CAMERA_1ST_SLOT: u32 = 0x011e_07d0;
const NODE_CAMERA_3RD_SLOT: u32 = 0x011e_07d4;
const NODE_BIP_SLOT: u32 = 0x011e_07d8;
/// The byte `00950090` returns, and the vanity-mode globals `009500a0` resets.
const VANITY_ACTIVE: u32 = 0x011e_07b8;
const VANITY_RESTORED_VALUE: u32 = 0x011e_0b5c;
const VANITY_VALUE_07DC: u32 = 0x011e_07dc;
/// The region that `0094cae0` found to hold sounds, kept for the sound code.
const CURRENT_REGION_WITH_SOUNDS: u32 = 0x011d_d380;
/// The `char *` table indexed by the reason argument of `ExportProgressData`.
const REASON_NAME_TABLE: u32 = 0x011a_3b44;
/// The `char *` table indexed by the value of `0087f4c0` (the sex of the player).
const SEX_NAME_TABLE: u32 = 0x0119_9e8c;
/// The `char *` table indexed by the cause word (`+0x10`) of the death extra data.
const CAUSE_NAME_TABLE: u32 = 0x0118_4a7c;
/// The game version string and the build-name buffer written to the export.
const GAME_VERSION_TEXT: u32 = 0x0107_6e68;
const BUILD_NAME_BUFFER: u32 = 0x011c_5fa0;
const UNKNOWN_TEXT: u32 = 0x0101_5890;
/// The nine words (a 3x3 matrix) `Load3D` copies and hands to `MultipleMatrixByRace`.
const LOAD_3D_MATRIX: u32 = 0x011a_9448;
/// The word `ExportProgressData` passes as the second argument of the file's
/// slot `0x14` (seek).
const EXPORT_SEEK_MODE: u32 = 0x010a_2488;

// Settings: objects whose text (`00403df0`), float (`00403e20`) or integer
// (`0043d4d0`) value the code reads. They are constructed at start-up (zero in
// the exe's data), so their names are the roles the code gives them.
/// Its text is the path of the player's 1st-person model.
const MODEL_PATH_SETTING: u32 = 0x011c_dd78;
/// Its text is the directory prefix of the progress-data file.
const EXPORT_DIRECTORY_SETTING: u32 = 0x011e_09d4;
// The karma is kept within the lower and upper limit; a change of the size of
// the threshold or more shows the big message. Each message is an icon and a
// text setting.
const KARMA_LOWER_LIMIT_SETTING: u32 = 0x011c_dd6c;
const KARMA_UPPER_LIMIT_SETTING: u32 = 0x011c_d644;
const KARMA_MESSAGE_THRESHOLD_SETTING: u32 = 0x011d_26ac;
const KARMA_LOSS_BIG_ICON_SETTING: u32 = 0x011d_42c4;
const KARMA_LOSS_BIG_TEXT_SETTING: u32 = 0x011d_4a14;
const KARMA_LOSS_ICON_SETTING: u32 = 0x011d_2cd0;
const KARMA_LOSS_TEXT_SETTING: u32 = 0x011d_3420;
const KARMA_GAIN_ICON_SETTING: u32 = 0x011d_3e38;
const KARMA_GAIN_TEXT_SETTING: u32 = 0x011d_1fb0;
const KARMA_GAIN_BIG_ICON_SETTING: u32 = 0x011d_3b14;
const KARMA_GAIN_BIG_TEXT_SETTING: u32 = 0x011d_3c70;
/// The text of the message shown by `ReturnToLastKnownGoodPosition`.
const RETURN_MESSAGE_SETTING: u32 = 0x011d_50bc;
/// A boolean setting read by `0094cae0` through `00408d60`.
const BORDER_REGION_SETTING: u32 = 0x011e_08e0;

// Float and double constants in the exe's data.
/// `2.0f`: the display time of the on-screen messages.
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
/// `-FLT_MAX`: the water height when the cell has none.
const NO_WATER_HEIGHT: u32 = 0x0101_5f5c;
/// `4096.0` (`double`): the size of an exterior cell in world units.
const CELL_SIZE: u32 = 0x0101_7a10;
/// `2048.0` (`double`): the border distance limit.
const BORDER_DISTANCE_LIMIT: u32 = 0x0101_6968;
/// The sphere radius of the camera body (`float`, `0.001`).
const CAMERA_SPHERE_RADIUS: u32 = 0x0101_7d00;

// Strings in the exe's data.
const SOURCE_FILE_NAME: u32 = 0x0108_a8e0;
const SAD_ICON_PATH: u32 = 0x0102_08a0;
const EMPTY_QUOTE_TEXT: u32 = 0x0102_1184;
const SOUND_KARMA_UP: u32 = 0x0108_b2d0;
const SOUND_KARMA_DOWN: u32 = 0x0108_b2dc;
const FORMAT_TEXT: u32 = 0x0108_b2b4;
const FORMAT_INT: u32 = 0x0108_b2b0;
const FORMAT_EXPORT_PATH: u32 = 0x0108_b2b8;
const FORMAT_PERK: u32 = 0x0108_b2a0;
const TEXT_CLOSE_QUOTE: u32 = 0x0108_b29c;
const TEXT_EMPTY_QUOTES: u32 = 0x0108_b298;
const FORMAT_TWO_FLOATS: u32 = 0x0108_b28c;
const FORMAT_ONE_FLOAT: u32 = 0x0108_b284;
const FORMAT_QUEST: u32 = 0x0108_b278;
const FORMAT_CELL_WORLD: u32 = 0x0108_b264;
const FORMAT_CELL_UNKNOWN_WORLD: u32 = 0x0108_b248;
const FORMAT_NAME_ID: u32 = 0x0108_b23c;
const TEXT_NONE: u32 = 0x0108_b234;
const FORMAT_CAUSE_OBJECT: u32 = 0x0108_b224;
const TEXT_UNKNOWN_CAUSE: u32 = 0x0108_b214;
const TEXT_UNKNOWN_OBJECT: u32 = 0x0108_b204;
const FORMAT_LEVELLED_BOTH: u32 = 0x0108_b1ec;
const FORMAT_LEVELLED_ORIGINAL_ONLY: u32 = 0x0108_b1d4;
const FORMAT_LEVELLED_TEMPLATE_ONLY: u32 = 0x0108_b1bc;
const TEXT_UNKNOWN_LEVELLED: u32 = 0x0108_b1a4;
const TEXT_NO_WEAPON: u32 = 0x0108_b198;
const TEXT_UNKNOWN_KILLER: u32 = 0x0108_b188;
const TEXT_LINE_END: u32 = 0x0101_f520;
const FORMAT_MISSING_CAMERA_1ST: u32 = 0x0108_b110;
const FORMAT_MISSING_BIP: u32 = 0x0108_b0f8;
const FORMAT_MISSING_CAMERA_3RD: u32 = 0x0108_b0b8;
const TODDLER_SUFFIX: u32 = 0x0108_b0d8;
const FEMALE_SUFFIX: u32 = 0x0101_6f38;
const MALE_SUFFIX: u32 = 0x0101_6f1c;
/// `008c45e0`: `ECX` = the actor, two words, the address of an out word and a
/// flag byte; returns a bool.
const SPELL_CHECK: u32 = 0x008c_45e0;
/// `PlayerCharacter::IsGodMode` (Xbox PDB).
const IS_GOD_MODE: u32 = 0x0095_26b0;
/// `005b5e40` (`cdecl`): logs one message.
const LOG_MESSAGE: u32 = 0x005b_5e40;
const DELETE_ANIMATION: u32 = 0x0041_8d20;
/// `NiPointer` assignment (`0066b0d0`): `ECX` = the pointer slot, the new
/// object.
const SMART_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// Reads the word at `+4` of the object in `ECX` (0 for a null `ECX`):
/// `00403df0`, used on settings to get their text.
const SETTING_TEXT: u32 = 0x0040_3df0;
/// Returns its first stack word (`00464f30`).
const IDENTITY: u32 = 0x0046_4f30;
/// `00483710` (11 bytes): called on the player by `00950030` and on sound
/// handles by `RewardKarma`.
const RELEASE_HANDLE: u32 = 0x0048_3710;
/// `sprintf` (`00406d00`, `cdecl`) and the `BSString` append `BSStringT<char>::operator+=`
/// (Xbox PDB name of `00404820`).
const SPRINTF: u32 = 0x0040_6d00;
const STRING_APPEND: u32 = 0x0040_4820;
const LIST_CLEAR: u32 = 0x0047_0470;
/// `MobileObject::GetCurrentParentCell`-style getter `008d6f30`: the player's
/// parent cell.
const PARENT_CELL_OF: u32 = 0x008d_6f30;
/// The extra data list of a reference (`005d43c0`).
const EXTRA_LIST_OF: u32 = 0x005d_43c0;
/// `BaseExtraList::GetExtraData` (Xbox PDB name of `00410220`).
const GET_EXTRA_DATA: u32 = 0x0041_0220;
/// The base form of a reference (`004181e0`).
const BASE_FORM_OF: u32 = 0x0041_81e0;
/// The form type byte of a form (`00401170`).
const FORM_TYPE_OF: u32 = 0x0040_1170;
/// `operator new(size)` (`cdecl`).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// The setting getters: `00403e20` (float pointer) and `0043d4d0` (int
/// pointer); `ECX` = the setting.
const SETTING_FLOAT_POINTER: u32 = 0x0040_3e20;
const SETTING_INT_POINTER: u32 = 0x0043_d4d0;

// Constants of the functions from `00952b30` on.
/// `Bip01 Speaker`, the node `FocusOnActor` looks for when there is no head.
const SPEAKER_NODE_NAME: u32 = 0x0108_b3a4;
/// The log text of `FocusOnActor` for an actor without a head node.
const FORMAT_FOCUS_WITHOUT_HEAD: u32 = 0x0108_b338;
/// The last actor `FocusOnActor` warned about.
const FOCUS_LAST_WARNED_ACTOR: u32 = 0x011e_0d3c;
/// The blend of the previous `FocusOnActor` call (`float`).
const FOCUS_BLEND: u32 = 0x011e_0d48;
/// The ratio (`float`) and the angle limit (`float`) derived from the head's
/// bound, kept between calls.
const FOCUS_RATIO: u32 = 0x011e_0d44;
const FOCUS_ANGLE_LIMIT: u32 = 0x011e_0d40;
/// The bytes that say the pitch (`0d39`) and the yaw (`0d38`) are turning.
const FOCUS_PITCH_TURNING: u32 = 0x011e_0d39;
const FOCUS_YAW_TURNING: u32 = 0x011e_0d38;
/// The heading and the looking angle saved before the camera refresh.
const FOCUS_SAVED_HEADING: u32 = 0x011e_076c;
const FOCUS_SAVED_LOOKING: u32 = 0x011e_0764;
/// The `float` (32.0 in the exe's data) the bound of a head-less node gets.
const FOCUS_BOUND_RADIUS: u32 = 0x0101_e340;
/// `100.0` (`double`).
const HUNDRED: u32 = 0x0101_7a40;
/// `44.0` and `25.0` (`double`s): the distance base and scale of the field of
/// view `FocusOnActor` sets.
const FOCUS_DISTANCE_BASE: u32 = 0x0103_57e8;
const FOCUS_DISTANCE_SCALE: u32 = 0x0104_f2f0;
/// `pi`, `2 * pi` and `-pi` as `double`s (the exe's truncated values).
const PI_DOUBLE: u32 = 0x0101_ff40;
const TWO_PI_DOUBLE: u32 = 0x0101_ff48;
const MINUS_PI_DOUBLE: u32 = 0x0101_ff58;
/// `pi / 180` (`double`).
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
// Settings `FocusOnActor` reads (floats).
const HEAD_HEIGHT_SETTING: u32 = 0x011e_08d0;
const HEAD_DISTANCE_FACTOR_SETTING: u32 = 0x011e_0b84;
const FOCUS_MAXIMUM_SETTING: u32 = 0x0120_3150;
const FOCUS_SMOOTHING_SETTING: u32 = 0x011d_3ee0;
const FOCUS_RATE_SETTING: u32 = 0x011e_0958;
const PITCH_START_SETTING: u32 = 0x011e_094c;
const PITCH_STOP_SETTING: u32 = 0x011e_0900;
const YAW_START_SETTING: u32 = 0x011e_0b28;
const YAW_STOP_SETTING: u32 = 0x011e_08c4;
/// The actor `fn_00953ff0` found to blame for a theft.
const STEAL_ACTOR: u32 = 0x011e_07a4;
/// `##NifRound`, the node hidden when the current ammo is dropped.
const ROUND_NODE_NAME: u32 = 0x0108_9a7c;
/// The save-load object (`TESSaveLoadGame`) pointer and its debug setting.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_SIZE_DEBUG_SETTING: u32 = 0x011d_e4e8;
/// The texts of the `GetSaveSize()` and `SaveGame()` debug reports: with a
/// world space record, and without.
const FORMAT_SAVE_SIZE_FORM: u32 = 0x0101_2cb0;
const FORMAT_SAVE_SIZE: u32 = 0x0101_2c78;
const SAVE_SIZE_FORMATS: (u32, u32) = (FORMAT_SAVE_SIZE_FORM, FORMAT_SAVE_SIZE);
const FORMAT_SAVE_GAME_FORM: u32 = 0x0101_53a0;
const FORMAT_SAVE_GAME: u32 = 0x0101_536c;
/// The log text for a save block longer than 16 bits.
const FORMAT_BLOCK_TOO_BIG: u32 = 0x0101_5318;
/// Form pointers the save writes as ids (globals).
const SAVED_FORM_011E0784: u32 = 0x011e_0784;
const SAVED_FORM_011E078C: u32 = 0x011e_078c;
/// `__RTDynamicCast` and the two type descriptors the selected spell is cast
/// between.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RTTI_CAST_SOURCE: u32 = 0x0118_3140;
const RTTI_CAST_TARGET: u32 = 0x0118_3060;
/// The element count of a `BSSimpleList` (`005ae380`, `ECX` = the list).
const LIST_COUNT: u32 = 0x005a_e380;
/// Type descriptors the load casts forms to (source `01183028`, a `TESForm`).
const RTTI_LOAD_SOURCE: u32 = 0x0118_3028;
const RTTI_LOAD_REGION: u32 = 0x0118_99b4;
const RTTI_LOAD_FORM_0604: u32 = 0x0118_41cc;
const RTTI_LOAD_REGION_DATA: u32 = 0x0118_629c;
const RTTI_LOAD_QUEST: u32 = 0x0118_6500;
const RTTI_LOAD_TOPIC: u32 = 0x0118_4720;
const RTTI_LOAD_FIRE_NODE: u32 = 0x0118_6424;
/// The global tested after the perk list is loaded.
const LOADED_PERK_FLAG: u32 = 0x011e_07b4;
/// The log texts of the load: wrong block header (with and without the form
/// being loaded), buffer overrun and underrun (the same).
const FORMAT_BLOCK_HEADER_FORM: u32 = 0x0101_5718;
const FORMAT_BLOCK_HEADER: u32 = 0x0101_56a8;
const FORMAT_OVERRUN_FORM: u32 = 0x0101_5588;
const FORMAT_UNDERRUN_FORM: u32 = 0x0101_5500;
const FORMAT_OVERRUN: u32 = 0x0101_54a0;
const FORMAT_UNDERRUN: u32 = 0x0101_5440;
/// Appends the item whose address is the argument to a `BSSimpleList`
/// (`005ae3d0`, `ECX` = the list).
const LIST_APPEND: u32 = 0x005a_e3d0;
/// Type descriptors the second load pass casts to.
const RTTI_RESOLVE_0208: u32 = 0x0119_9c3c;
const RTTI_SPELL_INTERFACE: u32 = 0x0118_395c;
const RTTI_MAGIC_ITEM_FORM: u32 = 0x0118_30e8;
const RTTI_RESOLVE_SCROLL: u32 = 0x0118_a650;
const RTTI_RESOLVE_0758: u32 = 0x0118_30cc;
/// More type descriptors of the buffer load: the list at `+0x5e4`, the perk
/// entries and the effect items.
const RTTI_LOAD_LIST_05E4: u32 = 0x0118_640c;
const RTTI_LOAD_PERK: u32 = 0x0118_61dc;
const RTTI_LOAD_EFFECT_ITEM: u32 = 0x0118_c5c4;
/// The object `0084a810` is called on for the flagged first-person data, and
/// the holder that finds a combat group by id (`00991d60`).
const STATISTICS_OBJECT: u32 = 0x011d_df38;
const COMBAT_HOLDER: u32 = 0x011f_1958;
/// The type descriptor of the forms at `+0xd2c`, `+0xd44` and the `+0xd48`
/// list; the two heartbeat settings (floats) and sound names.
const RTTI_RESOLVE_0D2C: u32 = 0x0118_46d4;
const HEARTBEAT_UPPER_SETTING: u32 = 0x011d_00b4;
const HEARTBEAT_LOWER_SETTING: u32 = 0x011d_04a8;
const HEARTBEAT_SOUND_ALP: u32 = 0x0108_af40;
const HEARTBEAT_SOUND_BLP: u32 = 0x0108_af28;
/// Camera values `fn_0095c9c0` resets: a float (`0768`), the saved alpha
/// (`011a3b34`, set to -1.0) and a word (`0788`); the `float` (5.0) the
/// player's timer at `+0x684` restarts with; the two view offset settings.
const CAMERA_VALUE_0768: u32 = 0x011e_0768;
const INVENTORY_ALPHA_SAVE: u32 = 0x011a_3b34;
const CAMERA_WORD_0788: u32 = 0x011e_0788;
const DEFAULT_TIMER_VALUE: u32 = 0x0101_712c;
const VIEW_OFFSET_SETTING_A: u32 = 0x0120_315c;
const VIEW_OFFSET_SETTING_B: u32 = 0x0120_3168;

/// Offset of the `ActorValueOwner` sub-object in `PlayerCharacter`.
const ACTOR_VALUE_OWNER: u32 = 0xa4;
/// Offset of the `CharacterProgression` sub-object.
const CHARACTER_PROGRESSION: u32 = 0x878;

/// The word at `+4` of a setting object (its text pointer), `00403df0`.
fn setting_text(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32()
}

/// An integer setting (`0043d4d0` gives the address of its value).
fn setting_int(e: &mut Engine, setting: u32) -> i32 {
    let at = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.i32(at)
}

/// The value slot of the list node (`006815c0`).
fn list_item_slot(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}

/// The next node (`00726070`).
fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// Whether the list head is empty (`008256d0`).
fn list_is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

/// The form id (`0084e3a0`).
fn form_id_of(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object))
}

/// The pointer of the actor's process (`this + 0x68`).
fn process_of(e: &Engine, this: Ptr<PlayerCharacter>) -> u32 {
    e.get(this, PlayerCharacter::pCurrentProcess).addr()
}

// Typed from 0094c6c0
/// `PlayerCharacter::SpellLearned` (Xbox PDB): for a spell whose type (slot
/// `0x18` of its interface at `+0x18`) is 0, 4, 2 or 3, walks the effect list
/// that starts at `+0x28` (a node whose list head is tested with `008256d0`)
/// and, for every entry that has an item, calls `00407e00` on the object
/// `00825c00` gives for that item with `0x200000` and 1. `this` is not used.
pub fn player_character_spell_learned(e: &mut Engine, _this: Ptr<PlayerCharacter>, spell: Ptr) {
    let interface = spell.addr().wrapping_add(0x18);
    let kinds = [0i32, 4, 2, 3];
    let mut matches = false;
    for expected in kinds {
        if e.vcall(interface, 0x18, &args![]).i32() == expected {
            matches = true;
            break;
        }
    }
    if !matches {
        return;
    }
    let mut node = spell.addr();
    while node != 0 {
        let head = node.wrapping_add(0x28);
        if list_is_empty(e, head) {
            break;
        }
        let slot = list_item_slot(e, head);
        let item = e.mem.u32(slot);
        if item != 0 {
            let target = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(item))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::magic::FAMILY,
                0x0040_7e00,
                crate::magic::effect_setting::set_flags(
                    e,
                    crate::word_as(target),
                    crate::word_as(0x0020_0000u32),
                    crate::word_as(1u32)
                )
            );
        }
        let next = list_next(e, head);
        node = if next == 0 {
            0
        } else {
            next.wrapping_sub(0x28)
        };
    }
}

// Typed from 0094c800
/// Calls `008c45e0(this, first, second, &code, flag)`; stores the code it
/// reports at `out` when `out` is not null. The result is false when that call
/// failed with code 5; otherwise it is true when
/// `PlayerCharacter::IsGodMode` is, and else the call's own result.
pub fn fn_0094c800(e: &mut Engine, this: Ptr, first: u32, second: u32, out: Ptr, flag: u8) -> u8 {
    // The exe's frame (`SUB ESP,0x10` under `EBP`): the code at +8 (`EBP-0x8`).
    let (ok, reported) = e.with_stack(0x10, |e, frame| {
        let code = frame.addr() + 8;
        e.mem.set_u32(code, 0);
        let ok = typed_call!(
            crate::ai::FAMILY,
            0x008c_45e0,
            crate::ai::actor_magic::caster_can_cast(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(code),
                crate::word_as(flag)
            )
        )
        .into_ret()
        .u8();
        (ok, e.mem.u32(code))
    });
    if !out.is_null() {
        e.mem.set_u32(out.addr(), reported);
    }
    if ok == 0 && reported == 5 {
        return 0;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0095_26b0,
        crate::ai::methods::player_character_is_god_mode(e)
    )
    .into_ret()
    .bool()
    {
        1
    } else {
        ok
    }
}

// Typed from 0094c950
/// Selects a scroll (`pSelectedScroll`, `+0x6f0`). A scroll for which
/// `00726070(scroll + 0x74)` gives nothing clears the selection without
/// touching the selected spell. Otherwise a changed selection stores the
/// scroll and selects the spell `00726070(scroll + 0x74) + 0x18` (or none for
/// no scroll); removing the scroll also clears the selected spell first.
pub fn fn_0094c950(e: &mut Engine, this: Ptr<PlayerCharacter>, scroll: Ptr) {
    if !scroll.is_null() && list_next(e, scroll.addr().wrapping_add(0x74)) == 0 {
        e.set(this, PlayerCharacter::pSelectedScroll, Ptr::NULL);
        return;
    }
    let current = e.get(this, PlayerCharacter::pSelectedScroll);
    if !current.is_null() && current == scroll {
        return;
    }
    if !current.is_null() && scroll.is_null() {
        typed_call!(
            crate::ai::FAMILY,
            0x0094_c8e0,
            crate::ai::methods::player_character_set_selected_spell(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    e.set(this, PlayerCharacter::pSelectedScroll, scroll);
    let stored = e.get(this, PlayerCharacter::pSelectedScroll);
    if stored.is_null() {
        typed_call!(
            crate::ai::FAMILY,
            0x0094_c8e0,
            crate::ai::methods::player_character_set_selected_spell(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    } else {
        let spell = list_next(e, stored.addr().wrapping_add(0x74));
        let interface = if spell == 0 {
            0
        } else {
            spell.wrapping_add(0x18)
        };
        typed_call!(
            crate::ai::FAMILY,
            0x0094_c8e0,
            crate::ai::methods::player_character_set_selected_spell(
                e,
                crate::word_as(this),
                crate::word_as(interface)
            )
        );
    }
}

// ---------------------------------------------------------------------
// The parent-cell change handler
// ---------------------------------------------------------------------

/// Stack frame of `0094cae0`: the distances below its 16-byte aligned `EBP` (`SUB ESP,0x25c`
/// under the exception record and `EBX`, then `ESI` and the record link; the music pair is
/// the by-value argument copy built under that, after the pushed 1).
const FRAME_CORNER_A: u32 = 0x1ac;
const FRAME_CORNER_B: u32 = 0x1b4;
const FRAME_CORNER_C: u32 = 0x1bc;
const FRAME_CORNER_D: u32 = 0x1c4;
const FRAME_REGION_LIST: u32 = 0x1cc;
const FRAME_PLAYER_POINT: u32 = 0x1f4;
const FRAME_REGION_VARIABLE: u32 = 0x1d8;
const FRAME_ITEM_VARIABLE: u32 = 0x1ec;
const FRAME_POSITION_COPY: u32 = 0x15c;
const FRAME_DISTANCE_COPY: u32 = 0x234;
const FRAME_OUT_BUFFER: u32 = 0x150;
const FRAME_CINFO: u32 = 0x120;
const FRAME_MUSIC_PAIR: u32 = 0x280;
const FRAME_SIZE: u32 = 0x280;

/// The region data of a region (`009611e0` gives the data list, `004f35b0`
/// finds the entry of the given kind).
fn region_data(e: &mut Engine, region: u32, kind: u32) -> u32 {
    let list = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(region))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x004f_35b0,
        crate::forms::region::find_data(e, crate::word_as(list), crate::word_as(kind))
    )
    .into_ret()
    .u32()
}

/// Whether the region data is the kind that `004f1540` answers true for.
fn region_data_flag(e: &mut Engine, data: u32) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x004f_1540,
        crate::dispatch::refs::extra_kind(e, crate::word_as(data))
    )
    .into_ret()
    .bool()
}

/// The priority byte of region data (`005bb4d0`).
fn region_data_priority(e: &mut Engine, data: u32) -> u8 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(data))
    )
    .into_ret()
    .u8()
}

// Typed from 0094cae0
/// Handles a change of the player's parent cell: hands the new cell to
/// `00930700`, then rebuilds the player's region bookkeeping from the cell
/// (`008d6f30` gives the parent cell the rest of the function works on). Does
/// nothing when `cell` is already the parent cell.
///
/// - Unless `0094dba0` says otherwise, hands the water height of the cell (or
///   the "no water" constant `-FLT_MAX`) to `0062f8f0`.
/// - Calls `00421e40(extra list of the player, 0)` and `00930700(player,
///   cell)`. For no cell it then clears the list at `+0x774`
///   (`CurrentRegionSoundList`), calls `FalloutAudio::UpdateRegionSounds` and
///   stops.
/// - For a cell it stores `005474b0(cell, 0)` in `pLastKnownMusicType`
///   (`+0x7b4`), passes the cell's `004543c0` object on (`0045cd60`,
///   `004893c0`), calls virtual slot `0x1fc` of the player, adds decals
///   (`DecalCaster::Add`) for the values of `00622bb0` and `00622ba0`, and, when
///   `00822510(+0xdec, 0)` says so, builds the camera body: a `bhkSphereShape`
///   (`fn_0094dbb0`), a `bhkRigidBodyCinfo` and a `bhkRigidBody` stored in
///   `spCameraRigidBody`.
/// - It then walks the cell's region list. For every region that applies and
///   has an entry containing the player's position it records the region in
///   the occupied region list (`+0x764`), collects the sounds of the best
///   region data of kind 7 into `+0x774` and `0x011dd380`, sets
///   `bInBorderContainedCell` (`+0x79c`) when all four corners of the cell are
///   inside, updates the occupied region (`+0x760`, through `0093a7a0`) by
///   the flag and priority of the region data of kind 3, and adds border
///   regions to `pBorderRegions` (`+0x7b0`).
/// - It sets `bReturnToLastKnownGoodPosition` (`+0x79d`) when the border check
///   setting is on, the world space has a border region and no border region
///   was found, and the last known good location is another cell, another
///   world space, or too far from the player's position (2048 units).
/// - Finally it hands the music of the occupied region (kind 4 data, slot
///   `0x2c`) to `00705420`, calls `00947d80` and `ResetMapMarkerStructList`,
///   ends the regions that were left (kind 8 data, `004f2480`) and adds the
///   references of the regions entered to the cell (`AddReference`,
///   `004f24e0`).
///
/// C++ exception unwinding is not translated.
pub fn fn_0094cae0(e: &mut Engine, this: Ptr<PlayerCharacter>, cell: Ptr) {
    let player = this.addr();
    let cell = cell.addr();
    let parent = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    if cell == parent {
        return;
    }
    // The seam at `0x0094CB35` (JIP LN NVSE's PCCellChange), before the water flag's read:
    // words the cell the player leaves; the answer is not used.
    if e.hook_users(engine_core::extend::Hook::PCCellChange) != 0 {
        e.site(0x0094_cb35, &[parent]);
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_dba0,
        crate::ai::fields::playercharacter_read_skip_water_height_flag(e)
    ) == 0
    {
        let water = if cell != 0
            && typed_call!(
                crate::scene::FAMILY,
                0x0045_18e0,
                crate::scene::frame::cell_has_water(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_71e0,
                crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                    e,
                    crate::word_as(cell)
                )
            )
            .into_ret()
            .f32()
        } else {
            e.global::<f32>(NO_WATER_HEIGHT)
        };
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_f8f0,
            crate::env::water::set_contact_height(e, crate::word_as(water))
        );
    }
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1e40,
        crate::extra_data::followers::set_multibound_ref(
            e,
            crate::word_as(extra),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0093_0700,
        crate::ai::mobile_object::set_parent_cell(e, crate::word_as(player), crate::word_as(cell))
    );
    if cell == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(player + 0x774))
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_d7c0,
            crate::main_unit::resource_management::fallout_audio_update_region_sounds(e)
        );
        return;
    }

    e.with_stack(FRAME_SIZE + 0x10, |e, raw| {
        let ebp = (raw.addr() + FRAME_SIZE + 0xf) & !0xf;
        let list_local = ebp - FRAME_REGION_LIST;
        let player_point = ebp - FRAME_PLAYER_POINT;
        let region_variable = ebp - FRAME_REGION_VARIABLE;
        let item_variable = ebp - FRAME_ITEM_VARIABLE;

        if !typed_call!(crate::game_update::FAMILY, 0x0042_5fd0, crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))).into_ret().bool() {
            typed_call!(crate::ai::FAMILY, 0x0093_a7a0, crate::ai::records::set_player_character_p_occupied_region(e, crate::word_as(player), crate::word_as(0u32)));
        }
        typed_call!(crate::cell_refs::FAMILY, 0x0057_43f0, crate::cell_refs::fields::tesobjectrefr_write_global_u8_1(e));
        let music = typed_call!(crate::cell_refs::FAMILY, 0x0054_74b0, crate::cell_refs::reference_lifecycle::tesobjectcell_update_cell_extra_data_list(e, crate::word_as(cell), crate::word_as(0u32))).into_ret().u32();
        e.mem.set_u32(player + 0x7b4, music);
        let interior = typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))).into_ret().u32();
        if interior != 0 {
            let lighting = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, interior));
            typed_call!(crate::forms::FAMILY, 0x0048_93c0, crate::forms::records::set_tes_model_c_flags(e, crate::word_as(lighting), crate::word_as(1u32)));
        }
        e.vcall(player, 0x1fc, &args![0u32]);

        // Decals for the two values `00622bb0` and `00622ba0` give.
        for getter in [0x0062_2bb0u32, 0x0062_2ba0] {
            let current = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(player))).into_ret().u32();
            if current != 0 && {
                let current = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(player))).into_ret().u32();
                typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(current))).into_ret().u32() != 0
            } {
                let value = e.call(getter, &args![]).f32();
                if engine_core::typed_call!(crate::havok::FAMILY, 0x0062_2a70, crate::havok::decal_caster::cached_caster(e, crate::word_as(value), crate::word_as(0u32))) != 0 {
                    let current = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(player))).into_ret().u32();
                    let lighting = typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(current))).into_ret().u32();
                    let value = e.call(getter, &args![]).f32();
                    let decal = engine_core::typed_call!(crate::havok::FAMILY, 0x0062_2a70, crate::havok::decal_caster::cached_caster(e, crate::word_as(value), crate::word_as(1u32)));
                    typed_call!(crate::havok::FAMILY, 0x0062_31a0, crate::havok::decal_caster::decal_caster_add(e, crate::word_as(decal), crate::word_as(lighting)));
                }
            }
        }

        // The camera body.
        if typed_call!(crate::scene::FAMILY, 0x0082_2510, crate::scene::frame::word_equals(e, crate::word_as(player + 0xdec), crate::word_as(0u32))).into_ret().bool() {
            let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))).into_ret().u32();
            let sphere = if block != 0 {
                typed_call!(crate::ai::FAMILY, 0x0094_dbb0, crate::ai::methods::playercharacter_construct_2(e, crate::word_as(Ptr::<()>::new(block)))).addr()
            } else {
                0
            };
            let radius = e.global::<f32>(CAMERA_SPHERE_RADIUS);
            typed_call!(crate::cell_refs::FAMILY, 0x0056_ea00, crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes(e, crate::word_as(sphere), crate::word_as(radius)));
            let cinfo = ebp - FRAME_CINFO;
            typed_call!(crate::havok::FAMILY, 0x00c8_f510, crate::havok::components::bhk_rigid_body_cinfo_construct(e, crate::word_as(cinfo)));
            typed_call!(crate::refr_3d::FAMILY, 0x0056_f110, crate::refr_3d::collision::fn_0056f110(e, crate::word_as(cinfo), crate::word_as(sphere)));
            let flags: u32 = 0x0003_0000 | 0x21;
            typed_call!(crate::refr_3d::FAMILY, 0x0056_f0f0, crate::refr_3d::collision::fn_0056f0f0(e, crate::word_as(cinfo), crate::word_as(flags)));
            let body_block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x1cu32))).into_ret().u32();
            let body = if body_block != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x0056_d380, crate::cell_refs::havok_members::rigid_body_new(e, crate::word_as(body_block), crate::word_as(cinfo))).addr()
            } else {
                0
            };
            typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(player + 0xdec), crate::word_as(body)));
            let body_ptr = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, player + 0xdec)
            );
            typed_call!(crate::cell_refs::FAMILY, 0x0056_1580, crate::cell_refs::methods::tesobjectrefr_invoke_body_entity(e, crate::word_as(body_ptr), crate::word_as(1u32)));
            let body_ptr = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, player + 0xdec)
            );
            e.vcall(body_ptr, 0xe4, &args![4u32]);
            let body_ptr = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, player + 0xdec)
            );
            let motion = typed_call!(crate::scene::FAMILY, 0x004a_e700, crate::scene::containers::proxy_field(e, crate::word_as(body_ptr))).into_ret().u32();
            typed_call!(crate::ai::FAMILY, 0x0094_db80, crate::ai::fields::playercharacter_write_u8_at_1a(e, crate::word_as(Ptr::<()>::new(motion)), crate::word_as(9u8)));
            let out_buffer = ebp - FRAME_OUT_BUFFER;
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, out_buffer));
            let position = e.vcall(player, 0x1f4, &args![]).u32();
            let copy = ebp - FRAME_POSITION_COPY;
            for word in 0..3 {
                let value = e.mem.u32(position + 4 * word);
                e.mem.set_u32(copy + 4 * word, value);
            }
            typed_call!(crate::dispatch::FAMILY, 0x004a_3e00, crate::dispatch::math::havok_vector(e, crate::word_as(out_buffer), crate::word_as(copy)));
            let body_ptr = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, player + 0xdec)
            );
            typed_call!(crate::cell_refs::FAMILY, 0x0056_10f0, crate::cell_refs::object_refr::fn_005610f0(e, crate::word_as(body_ptr), crate::word_as(copy)));
            typed_call!(crate::cell_refs::FAMILY, 0x0056_d730, crate::cell_refs::operations::tesobjectrefr_invoke(e, crate::word_as(cinfo)));
        }
        let body_ptr = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, player + 0xdec)
        );
        let current = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(player))).into_ret().u32();
        let current_interior = typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(current))).into_ret().u32();
        e.vcall(body_ptr, 0x9c, &args![current_interior]);

        // Whether the player is in a state that keeps the sky as it is.
        let mut flag = typed_call!(crate::cell_refs::FAMILY, 0x0043_7bd0, crate::cell_refs::methods::extradataobjects_test_reference_kind(e, crate::word_as(player))).into_ret().bool();
        if !flag {
            flag = e.vcall(player, 0x22c, &args![0u32]).bool();
        }
        if !flag {
            flag = e.vcall(player, 0x2e8, &args![]).bool();
        }
        if !flag {
            flag = e.vcall(player, 0x230, &args![]).bool();
        }
        let reset = !flag && !typed_call!(crate::game_update::FAMILY, 0x005a_1e50, crate::game_update::readers::byte_658(e, crate::word_as(player))).into_ret().bool();
        if reset {
            e.vcall(player, 0x494, &args![]);
        }
        let loader = e.global::<u32>(MODEL_LOADER_POINTER);
        e.call(0x0044_6b50, &args![loader, 0u32]);
        let climate = typed_call!(crate::cell_refs::FAMILY, 0x0054_75b0, crate::cell_refs::components::tesobjectcell_query_cell_flag_80(e, crate::word_as(cell))).into_ret().u32();
        let sky = typed_call!(crate::game_update::FAMILY, 0x0046_dd00, crate::game_update::cell_frame::sky_instance(e)).into_ret().u32();
        engine_core::typed_call!(crate::sky::FAMILY, 0x0063_c8f0, crate::sky::state::set_climate(e, crate::word_as(sky), crate::word_as(climate), crate::word_as(0u32)));
        let weather = typed_call!(crate::cell_refs::FAMILY, 0x0054_7680, crate::cell_refs::components::tesobjectcell_query_world_space_get_cell_form(e, crate::word_as(cell))).addr();
        let weather = typed_call!(crate::scripts::FAMILY, 0x0050_0940, crate::scripts::run::plus_18(e, crate::word_as(weather))).into_ret().u32();
        typed_call!(crate::shader::FAMILY, 0x00b4_f430, crate::shader::manager::update_image_space(e, crate::word_as(weather)));
        let world_space = typed_call!(crate::cell_refs::FAMILY, 0x0054_ddd0, crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))).into_ret().u32();
        let mut found_border = false;
        e.mem.set_u8(player + 0x79c, 0);

        let border_regions = e.mem.u32(player + 0x7b0);
        if border_regions != 0 {
            e.call(0x005e_03d0, &args![border_regions]);
            let border_regions = e.mem.u32(player + 0x7b0);
            if border_regions != 0 {
                e.vcall(border_regions, 0, &args![1u32]);
            }
            e.mem.set_u32(player + 0x7b0, 0);
        }

        // The four corners of the cell.
        let cell_x = typed_call!(crate::game_update::FAMILY, 0x0054_4c30, crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))).into_ret().i32();
        let cell_y = typed_call!(crate::game_update::FAMILY, 0x0054_4c60, crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))).into_ret().i32();
        let cell_size: f64 = e.global(CELL_SIZE);
        let west = (cell_x << 12) as f32;
        let east = (west as f64 + cell_size) as f32;
        let south = (cell_y << 12) as f32;
        let north = (south as f64 + cell_size) as f32;
        for (corner, x, y) in [
            (FRAME_CORNER_A, west, south),
            (FRAME_CORNER_B, west, north),
            (FRAME_CORNER_C, east, south),
            (FRAME_CORNER_D, east, north),
        ] {
            typed_call!(crate::forms::FAMILY, 0x004f_7070, crate::forms::region::construct_point_at(e, crate::word_as(ebp - corner), crate::word_as(x), crate::word_as(y)));
        }

        typed_call!(crate::scene::FAMILY, 0x0047_0470, crate::scene::containers::list_clear(e, crate::word_as(player + 0x774)));
        e.set_global(CURRENT_REGION_WITH_SOUNDS, 0u32);
        typed_call!(crate::ai::FAMILY, 0x0096_a2d0, crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list_local)));

        // The regions the player was in.
        let mut node = if player.wrapping_add(0x764) == 0 {
            0
        } else {
            player + 0x768
        };
        while node != 0 {
            let slot = list_item_slot(e, node);
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = list_item_slot(e, node);
            let region = e.mem.u32(slot);
            e.mem.set_u32(region_variable, region);
            if region != 0 {
                typed_call!(crate::forms::FAMILY, 0x005a_e3d0, crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(e, crate::word_as(list_local), crate::word_as(region_variable)));
            }
            node = list_next(e, node);
        }
        typed_call!(crate::scene::FAMILY, 0x0047_0470, crate::scene::containers::list_clear(e, crate::word_as(player + 0x768)));

        // The regions of the new cell.
        let mut best = 0u32;
        let region_list = typed_call!(crate::cell_refs::FAMILY, 0x0054_7110, crate::cell_refs::components::tes_object_cell_get_region_list(e, crate::word_as(cell), crate::word_as(1u32))).addr();
        let mut region_node = if region_list != 0 { region_list + 4 } else { 0 };
        while region_node != 0 {
            let slot = list_item_slot(e, region_node);
            let item = e.mem.u32(slot);
            if item == 0 {
                break;
            }
            e.mem.set_u32(item_variable, item);
            let position = typed_call!(crate::scene::FAMILY, 0x0089_1170, crate::scene::frame::member_at_20(e, crate::word_as(player))).into_ret().u32();
            typed_call!(crate::forms::FAMILY, 0x004f_7030, crate::forms::region::construct_point_from_floats(e, crate::word_as(player_point), crate::word_as(position + 0x10)));

            let skip = typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, item)) || {
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
                let wrong_world = form != 0 && {
                    let again = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
                    let world = typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(player))).into_ret().u32();
                    again != world
                };
                wrong_world || {
                    let regions = typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(item))).into_ret().u32();
                    regions == 0 || {
                        let regions = typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(item))).into_ret().u32();
                        list_is_empty(e, regions)
                    }
                }
            };
            if skip {
                region_node = list_next(e, region_node);
                continue;
            }

            let mut done = false;
            let mut entry_node = typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(item))).into_ret().u32();
            while !done && entry_node != 0 {
                let slot = list_item_slot(e, entry_node);
                let entry = e.mem.u32(slot);
                if entry == 0 {
                    break;
                }
                if typed_call!(crate::forms::FAMILY, 0x004f_8360, crate::forms::unplaced_a_004::polygon_contains_point(e, crate::word_as(entry), crate::word_as(player_point))).into_ret().bool() {
                    typed_call!(crate::forms::FAMILY, 0x004f_6600, crate::forms::region::add_region(e, crate::word_as(player + 0x764), crate::word_as(item)));
                    if typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(list_local), crate::word_as(item_variable))).into_ret().bool()
                    {
                        typed_call!(crate::ai::FAMILY, 0x0090_5330, crate::ai::combat_behavior::remove_list_item_by_pointer(e, crate::word_as(list_local), crate::word_as(item_variable)));
                    }
                    let data = region_data(e, item, 7);
                    if data != 0 {
                        if region_data_flag(e, data) {
                            let replace = if best == 0 {
                                true
                            } else if best == data {
                                false
                            } else {
                                let old = region_data_priority(e, best);
                                let new = region_data_priority(e, data);
                                old < new
                            };
                            if replace {
                                typed_call!(crate::scene::FAMILY, 0x0047_0470, crate::scene::containers::list_clear(e, crate::word_as(player + 0x774)));
                                best = data;
                            }
                        }
                        if best == 0 || best == data {
                            let mut sound_node = typed_call!(crate::animation::FAMILY, 0x0048_d150, crate::animation::transform::rotate_of(e, crate::word_as(data))).addr();
                            while sound_node != 0 {
                                let slot = list_item_slot(e, sound_node);
                                if e.mem.u32(slot) == 0 {
                                    break;
                                }
                                let slot = list_item_slot(e, sound_node);
                                typed_call!(crate::forms::FAMILY, 0x005a_e3d0, crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(e, crate::word_as(player + 0x774), crate::word_as(slot)));
                                sound_node = list_next(e, sound_node);
                            }
                            if e.vcall(data, 0x30, &args![]).u32() != 0 {
                                e.set_global(CURRENT_REGION_WITH_SOUNDS, data);
                            }
                        }
                    }
                    if typed_call!(crate::cell_refs::FAMILY, 0x0054_9580, crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(item))).into_ret().bool() {
                        found_border = true;
                        let corners = [
                            FRAME_CORNER_A,
                            FRAME_CORNER_B,
                            FRAME_CORNER_C,
                            FRAME_CORNER_D,
                        ];
                        let mut all = true;
                        for corner in corners {
                            if !typed_call!(crate::forms::FAMILY, 0x004f_8360, crate::forms::unplaced_a_004::polygon_contains_point(e, crate::word_as(entry), crate::word_as(ebp - corner))).into_ret().bool() {
                                all = false;
                                break;
                            }
                        }
                        if all {
                            e.mem.set_u8(player + 0x79c, 1);
                        }
                    }
                    let occupied = e.mem.u32(player + 0x760);
                    if occupied != 0 {
                        let occupied_data = region_data(e, occupied, 3);
                        let new_data = region_data(e, item, 3);
                        if new_data != 0 {
                            let mut change = false;
                            if occupied_data == 0 {
                                change = true;
                            } else {
                                let new_flag = region_data_flag(e, new_data);
                                if new_flag && !region_data_flag(e, occupied_data) {
                                    change = true;
                                } else {
                                    let new_flag = region_data_flag(e, new_data);
                                    let old_flag = region_data_flag(e, occupied_data);
                                    if new_flag == old_flag {
                                        let new_priority = region_data_priority(e, new_data);
                                        let old_priority = region_data_priority(e, occupied_data);
                                        if new_priority > old_priority {
                                            change = true;
                                        }
                                    }
                                }
                            }
                            if change {
                                typed_call!(crate::ai::FAMILY, 0x0093_a7a0, crate::ai::records::set_player_character_p_occupied_region(e, crate::word_as(player), crate::word_as(item)));
                            }
                        }
                    } else {
                        typed_call!(crate::ai::FAMILY, 0x0093_a7a0, crate::ai::records::set_player_character_p_occupied_region(e, crate::word_as(player), crate::word_as(item)));
                    }
                    done = true;
                }
                entry_node = list_next(e, entry_node);
            }
            if typed_call!(crate::cell_refs::FAMILY, 0x0054_9580, crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(item))).into_ret().bool() {
                if e.mem.u32(player + 0x7b0) == 0 {
                    let block = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))).into_ret().u32();
                    let array = if block != 0 {
                        typed_call!(crate::ai::FAMILY, 0x0096_a640, crate::ai::playercharacter_p4::fn_0096a640(e, crate::word_as(block), crate::word_as(1u32), crate::word_as(1u32))).addr()
                    } else {
                        0
                    };
                    e.mem.set_u32(player + 0x7b0, array);
                }
                let array = e.mem.u32(player + 0x7b0);
                typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e, crate::word_as(array), crate::word_as(item_variable)));
            }
            region_node = list_next(e, region_node);
        }

        // The border check.
        let border_enabled = {
            let at = typed_call!(crate::game_update::FAMILY, 0x0040_8d60, crate::game_update::readers::setting_byte(e, crate::word_as(BORDER_REGION_SETTING))).into_ret().u32();
            e.mem.u8(at) != 0
        };
        if border_enabled
            && world_space != 0
            && typed_call!(crate::cell_refs::FAMILY, 0x0058_6260, crate::cell_refs::records::tes_world_space_get_has_border_region(e, crate::word_as(world_space))).into_ret().bool()
            && !{
                let holder = e.global::<u32>(SKY_HOLDER_POINTER);
                typed_call!(crate::game_update::FAMILY, 0x0045_1530, crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(holder))).into_ret().bool()
            }
            && !found_border
        {
            let mut exterior_cell = 0u32;
            let mut world = 0u32;
            let location = e.mem.u32(player + 0x7ac);
            if location != 0 {
                let kind = typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(location))).into_ret().i32();
                if kind == 0x39 {
                    exterior_cell = location;
                } else if kind == 0x41 {
                    world = location;
                }
            }
            let left_exterior = exterior_cell != 0 && exterior_cell != cell;
            let other_world =
                !left_exterior && world != 0 && world != typed_call!(crate::cell_refs::FAMILY, 0x0054_ddd0, crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))).into_ret().u32();
            if left_exterior || other_world {
                e.mem.set_u8(player + 0x79d, 1);
            } else {
                let position = e.vcall(player, 0x1f4, &args![]).u32();
                let copy = ebp - FRAME_DISTANCE_COPY;
                for word in 0..3 {
                    let value = e.mem.u32(position + 4 * word);
                    e.mem.set_u32(copy + 4 * word, value);
                }
                typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(copy), crate::word_as(player + 0x7a0)));
                let distance = typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(copy))).into_ret().f64();
                let limit: f64 = e.global(BORDER_DISTANCE_LIMIT);
                if distance > limit {
                    e.mem.set_u8(player + 0x79d, 1);
                }
            }
        }

        // The music type of the occupied region.
        let occupied = e.mem.u32(player + 0x760);
        let music_data = if occupied != 0 {
            region_data(e, occupied, 4)
        } else {
            0
        };
        let music_value = if music_data != 0 {
            e.vcall(music_data, 0x2c, &args![]).u32()
        } else {
            0
        };
        let pair = ebp - FRAME_MUSIC_PAIR;
        typed_call!(crate::magic::FAMILY, 0x0040_c0e0, crate::magic::lifecycle::construct(e, crate::word_as(pair), crate::word_as(music_value)));
        let first = e.mem.u32(pair);
        let second = e.mem.u32(pair + 4);
        let occupied = e.mem.u32(player + 0x760);
        e.call(0x0070_5420, &args![occupied, first, second, 1u32]);
        typed_call!(crate::ai::FAMILY, 0x0094_7d80, crate::ai::player_character::fn_00947d80(e, crate::word_as(player)));
        typed_call!(crate::ai::FAMILY, 0x0094_80c0, crate::ai::player_character::player_character_reset_map_marker_struct_list(e, crate::word_as(player)));

        // The regions that were left.
        let mut node = list_local;
        while node != 0 {
            let slot = list_item_slot(e, node);
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = list_item_slot(e, node);
            let region = e.mem.u32(slot);
            if region != 0 {
                let data = region_data(e, region, 8);
                if data != 0 {
                    typed_call!(crate::forms::FAMILY, 0x004f_2480, crate::forms::region::set_imposters_visible(e, crate::word_as(data), crate::word_as(0u32), crate::word_as(0u32)));
                }
            }
            node = list_next(e, node);
        }

        // The regions entered: add their references to the cell.
        let mut node = if player.wrapping_add(0x764) == 0 {
            0
        } else {
            player + 0x768
        };
        while node != 0 {
            let slot = list_item_slot(e, node);
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = list_item_slot(e, node);
            let region = e.mem.u32(slot);
            if region != 0 {
                let data = region_data(e, region, 8);
                if data != 0 {
                    let mut reference_node = typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(data))).into_ret().u32();
                    while reference_node != 0 {
                        let slot = list_item_slot(e, reference_node);
                        if e.mem.u32(slot) != 0 {
                            let slot = list_item_slot(e, reference_node);
                            let reference = e.mem.u32(slot);
                            let parent = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(player))).into_ret().u32();
                            typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(parent), crate::word_as(reference), crate::word_as(0u32)));
                            let slot = list_item_slot(e, reference_node);
                            let reference = e.mem.u32(slot);
                            typed_call!(crate::forms::FAMILY, 0x004f_24e0, crate::forms::region::set_imposter_visible(e, crate::word_as(reference), crate::word_as(1u32), crate::word_as(0u32)));
                        }
                        reference_node = list_next(e, reference_node);
                    }
                }
            }
            node = list_next(e, node);
        }
        typed_call!(crate::scene::FAMILY, 0x0047_0470, crate::scene::containers::list_clear(e, crate::word_as(list_local)));
        typed_call!(crate::scene::FAMILY, 0x0046_ffb0, crate::scene::containers::list_destruct(e, crate::word_as(list_local)));
    });
}

// Typed from 0094dbe0
/// `PlayerCharacter::ReturnToLastKnownGoodPosition` (Xbox PDB): does nothing
/// without a last known good location (`+0x7ac`). It shows the "sad vault
/// boy" message (`007052f0`), then
/// - with `use_position_functions`: moves the player to that location with
///   `PositionPlayer` (`0093c200`, for a cell) or `PositionPlayerExterior`
///   (`0093cce0`, for a world space), using the position `00430830` gives for
///   it and the stored position (`fn_0094df30`);
/// - otherwise: sets the position directly (the water-height check on the
///   character controller, `SetLocationOnReference`, the controller's
///   `SetPosition`), re-parents the player into the cell found from the
///   location (virtual slot `0x228` of the player, twice), resets the
///   collision objects of both biped bodies and zeroes their velocities.
pub fn player_character_return_to_last_known_good_position(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    use_position_functions: bool,
) {
    let player = this.addr();
    if e.get(this, PlayerCharacter::pLastKnownGoodLocation)
        .is_null()
    {
        return;
    }
    let message = setting_text(e, RETURN_MESSAGE_SETTING);
    let seconds = e.global::<f32>(MESSAGE_SECONDS);
    e.call(
        0x0070_52f0,
        &args![message, 0u32, SAD_ICON_PATH, 0u32, seconds, 0u32],
    );

    let mut cell = 0u32;
    let mut world = 0u32;
    let location = e.get(this, PlayerCharacter::pLastKnownGoodLocation).addr();
    if location != 0 {
        let kind = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(location))
        )
        .into_ret()
        .i32();
        if kind == 0x39 {
            cell = location;
        } else if kind == 0x41 {
            world = location;
        }
    }

    if use_position_functions {
        // The exe's frame (`SUB ESP,0x64` under `EBP`) keeps the stored position at
        // `EBP-0x4c` (+0x18) on the world path and at `EBP-0x58` (+0xc) on the cell path.
        let (target, function, stored_at) = if world != 0 {
            (world, 0x0093_cce0u32, 0x18)
        } else if cell != 0 {
            (cell, 0x0093_c200u32, 0xc)
        } else {
            return;
        };
        let position = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let wanted = [
            e.mem.u32(position),
            e.mem.u32(position + 4),
            e.mem.u32(position + 8),
        ];
        let known = e.with_stack(0x64, |e, frame| {
            let stored = frame.addr() + stored_at;
            let known = e
                .inline_helper()
                .call(0x0094_df30, &engine_core::args![this, stored])
                .ptr::<()>();
            [
                e.mem.u32(known.addr()),
                e.mem.u32(known.addr() + 4),
                e.mem.u32(known.addr() + 8),
            ]
        });
        e.call(
            function,
            &args![
                player, known[0], known[1], known[2], wanted[0], wanted[1], wanted[2], target, 0u32
            ],
        );
        return;
    }

    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    if controller != 0
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0088_b0c0,
            crate::cell_refs::methods::tes_test_offset(e, crate::word_as(controller))
        )
        .into_ret()
        .bool()
    {
        let reference = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(player))
        )
        .addr();
        let height = e.mem.u32(reference + 8);
        e.mem.set_u32(player + 0x7a8, height);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5830,
        crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
            e,
            crate::word_as(player),
            crate::word_as(player + 0x7a0)
        )
    );
    if controller != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_20e0,
            crate::cell_refs::object_refr::bhk_character_controller_set_position(
                e,
                crate::word_as(controller),
                crate::word_as(player + 0x7a0)
            )
        );
    }
    let mut target_cell = 0u32;
    let mut target_world = 0u32;
    let location = e.get(this, PlayerCharacter::pLastKnownGoodLocation).addr();
    if location != 0 {
        let kind = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(location))
        )
        .into_ret()
        .i32();
        if kind == 0x39 {
            target_cell = location;
        } else if kind == 0x41 {
            target_world = location;
        }
    }
    if target_world != 0 {
        let x = e.mem.f32(player + 0x7a0);
        let x = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x))
        )
        .into_ret()
        .i32()
            >> 12;
        let y = e.mem.f32(player + 0x7a4);
        let y = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(y))
        )
        .into_ret()
        .i32()
            >> 12;
        let source = e.global::<u32>(0x011c_3f2c);
        target_cell = typed_call!(
            crate::forms::FAMILY,
            0x0046_1c20,
            crate::forms::components::tesdatahandler_query_log_message(
                e,
                crate::word_as(source),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(target_world),
                crate::word_as(0u32)
            )
        )
        .addr();
    }
    if target_cell != 0 {
        e.vcall(player, 0x228, &args![target_cell]);
        e.vcall(player, 0x228, &args![target_cell]);
    }
    let bodies = [
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(0u32))
        )
        .into_ret()
        .u32(),
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(1u32))
        )
        .into_ret()
        .u32(),
    ];
    for body in bodies {
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(body),
                crate::word_as(player + 0x7a0)
            )
        );
    }
    for body in bodies {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_bd00,
            crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
                e,
                crate::word_as(body),
                crate::word_as(1u32)
            )
        );
    }
    // The same frame: the zero vectors at `EBP-0x20` (+0x44) and `EBP-0x14` (+0x50).
    e.with_stack(0x64, |e, frame| {
        for (body, zero_at) in bodies.into_iter().zip([0x44, 0x50]) {
            let zero = frame.addr() + zero_at;
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(zero),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(body), crate::word_as(zero))
            );
        }
    });
}

// Typed from 0094e1d0
/// `PlayerCharacter::Load3D` (Xbox PDB): loads the player's 3D.
///
/// - Opens the debug scope (`00404eb0`, size `0x34`, line `0x2458` of
///   `PlayerCharacter.cpp`) and closes it at the end.
/// - Unless `0042ce10(load state)` or the byte at `0x011d8907` say otherwise,
///   looks for a worn item in the 20 slots of the inventory changes; with
///   none it calls `006047c0` on the base form, and with items but none worn
///   in slot 6 it creates the default item for slot 6 (`004c8220`) and
///   equips it (virtual slot `0x184`).
/// - Loads the model named by the model-path setting (`ModelLoader::LoadFile`),
///   stores it in `sp1stPerson3D`, finds the bone root and the two camera
///   nodes by name (logging an error for a missing one), positions the model,
///   builds the `BipedAnim` and `Animation` objects (stored at `+0x68c` and
///   `+0x690`), runs the base `0087e060` with `b3rdPerson` set, clears the
///   animation group, builds the animation file list (the model's `.kf` list
///   plus the locomotion idle animations for toddlers and for the sex of the
///   player), starts the animation, then updates the third person camera
///   node, process, lighting and character-controller proxy and finally
///   updates the biped bodies. Returns the node `0087e060` returned.
///
/// C++ exception unwinding and the stack cookie are not translated.
pub fn player_character_load_3d(e: &mut Engine, this: Ptr<PlayerCharacter>, flag: u8) -> u32 {
    let player = this.addr();
    // The exe's frame (`SUB ESP,0x204` under the exception record, then `ESI`, `EDI` and the
    // record link): the scope at `EBP-0x40` (+0x1dc), the zero vector at `EBP-0x58` (+0x1c4),
    // the matrix copy at `EBP-0x3c` (+0x1e0), the rotated matrix at `EBP-0x1c8` (+0x54), the
    // path buffer at `EBP-0x16c` (+0xb0) and the built word at `EBP-0x1dc` (+0x40).
    e.with_stack(0x21c, |e, frame| {
        let scope = frame.addr() + 0x1dc;
        typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(0x34u32), crate::word_as(1u32), crate::word_as(SOURCE_FILE_NAME), crate::word_as(0x2458u32)));
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
        let load_state = e.global::<u32>(LOAD_STATE_POINTER);
        let skip =
            typed_call!(crate::extra_data::FAMILY, 0x0042_ce10, crate::extra_data::classes::flag_2_of_244(e, crate::word_as(load_state))).into_ret().bool() || e.global::<u8>(0x011d_8907) != 0;
        if !skip {
            let mut nothing_worn = true;
            let inventory = typed_call!(crate::forms::FAMILY, 0x004b_f220, crate::forms::component_queries::inventory_changes_get_inventory_changes(e, crate::word_as(player))).into_ret().u32();
            if inventory != 0 {
                for slot in 0..0x14u32 {
                    let worn = typed_call!(crate::forms::FAMILY, 0x004c_8c10, crate::forms::inventory_stacks::worn_item_at_slot(e, crate::word_as(inventory), crate::word_as(slot), crate::word_as(0u32))).into_ret().u32();
                    if worn != 0 {
                        nothing_worn = false;
                        typed_call!(crate::cell_refs::FAMILY, 0x0044_59e0, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(e, crate::word_as(worn), crate::word_as(1u32)));
                        break;
                    }
                }
            }
            if nothing_worn {
                e.call(0x0060_47c0, &args![form, player, 1u32, 1u32, 0u32, 0u32]);
            } else if inventory != 0 {
                let worn = typed_call!(crate::forms::FAMILY, 0x004c_8c10, crate::forms::inventory_stacks::worn_item_at_slot(e, crate::word_as(inventory), crate::word_as(6u32), crate::word_as(0u32))).into_ret().u32();
                if worn == 0 {
                    let base = typed_call!(crate::extra_data::FAMILY, 0x0041_81e0, crate::extra_data::access::save_form(e, crate::word_as(player))).into_ret().u32();
                    let item = typed_call!(crate::forms::FAMILY, 0x004c_8220, crate::forms::actor_inventory::best_slot_armor(e, crate::word_as(inventory), crate::word_as(base), crate::word_as(6u32), crate::word_as(1u32))).into_ret().u32();
                    if item != 0 {
                        let name = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                        let mut extra = 0;
                        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) != 0 {
                            let pointer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                            let slot = list_item_slot(e, pointer);
                            extra = e.mem.u32(slot);
                        }
                        e.vcall(player, 0x184, &args![name, 1u32, extra, 0u32]);
                        typed_call!(crate::cell_refs::FAMILY, 0x0044_59e0, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(e, crate::word_as(item), crate::word_as(1u32)));
                    }
                } else {
                    typed_call!(crate::cell_refs::FAMILY, 0x0044_59e0, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(e, crate::word_as(worn), crate::word_as(1u32)));
                }
            }
        }

        // JIP LN NVSE's game patch G38 (step 3.9 GP, `GeneratePlayerNodeHook` at `0x94E4A1`):
        // the first-person model copied from the model loader's cached load, in place of the
        // load and its flag call; the seam answers the copy (none: the exe's load). One load
        // while JIP is not installed.
        let copied = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            e.site(0x0094_e4a1, &[player])
        } else {
            None
        };
        let model = match copied {
            Some(model) => model,
            None => {
                let path = setting_text(e, MODEL_PATH_SETTING);
                let path = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(path)); words path ; unused 0u32);
                let loader = e.global::<u32>(MODEL_LOADER_POINTER);
                let model = typed_call!(crate::cell_refs::FAMILY, 0x0044_7080, crate::cell_refs::model_requests::model_loader_load_file(e, crate::word_as(loader), crate::word_as(path), crate::word_as(3u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32))).addr();
                typed_call!(crate::dispatch::FAMILY, 0x0054_68b0, crate::dispatch::forward::tesobjectcell_forward_node_set_flag_bits_2(e, crate::word_as(model), crate::word_as(1u32)));
                model
            }
        };
        typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(player + 0x694), crate::word_as(model)));
        for (name, slot) in [
            (engine_core::typed_call!(crate::ai::FAMILY, 0x0094_ead0, crate::ai::fields::playercharacter_read_node_name_ead0(e)), NODE_BY_EAD0_SLOT),
            (engine_core::typed_call!(crate::ai::FAMILY, 0x0094_eae0, crate::ai::fields::playercharacter_read_node_name_eae0(e)), NODE_CAMERA_1ST_SLOT),
            (engine_core::typed_call!(crate::ai::FAMILY, 0x0094_eac0, crate::ai::fields::playercharacter_read_node_name_eac0(e)), NODE_BIP_SLOT),
        ] {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, player + 0x694));
            let found = e.vcall(node, 0x9c, &args![name]).u32();
            e.set_global(slot, found);
        }
        if e.global::<u32>(NODE_CAMERA_1ST_SLOT) == 0 {
            let text = setting_text(e, MODEL_PATH_SETTING);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words FORMAT_MISSING_CAMERA_1ST, text);
        }
        if e.global::<u32>(NODE_BIP_SLOT) == 0 {
            let text = setting_text(e, MODEL_PATH_SETTING);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words FORMAT_MISSING_BIP, text);
        }
        let zero = frame.addr() + 0x1c4;
        typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(zero), crate::word_as(0.0f32), crate::word_as(0u32), crate::word_as(0u32)));
        typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(model), crate::word_as(zero)));
        // JIP LN NVSE's game patch G38 (step 3.9 GP, `SafeWrite16(0x94E5F6, 0x18EB)`): a jump over
        // the eye height read from the first-person camera node; the seam answers to skip it.
        let skip_eye_height = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
            && e.site(0x0094_e5f6, &[player]).is_some();
        if !skip_eye_height {
            let camera = e.global::<u32>(NODE_CAMERA_1ST_SLOT);
            let at = typed_call!(crate::draw::FAMILY, 0x0045_bb80, crate::draw::packet::world_translate(e, crate::word_as(camera))).into_ret().u32();
            let height = e.mem.f32(at + 8);
            e.set(this, PlayerCharacter::fEyeHeight, height);
        }

        let matrix_copy = frame.addr() + 0x1e0;
        let matrix_result = frame.addr() + 0x54;
        for word in 0..9u32 {
            let value = e.mem.u32(LOAD_3D_MATRIX + 4 * word);
            e.mem.set_u32(matrix_copy + 4 * word, value);
        }
        let rotated = typed_call!(crate::refr_3d::FAMILY, 0x0056_fac0, crate::refr_3d::collision::tes_object_refr_multiple_matrix_by_race(e, crate::word_as(player), crate::word_as(matrix_result), crate::word_as(matrix_copy))).addr();
        typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(model), crate::word_as(rotated)));

        let block = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0x2b4u32))).into_ret().u32();
        let biped = if block != 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x004a_aca0, crate::cell_refs::components::biped_anim_biped_anim(e, crate::word_as(block), crate::word_as(player), crate::word_as(model))).addr()
        } else {
            0
        };
        e.set(this, PlayerCharacter::p1stPersonBipedAnim, Ptr::new(biped));
        let block = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0x13cu32))).into_ret().u32();
        let animation = if block != 0 {
            typed_call!(crate::animation::FAMILY, 0x0048_f810, crate::animation::anim_object::animation_construct(e, crate::word_as(block))).addr()
        } else {
            0
        };
        e.set(
            this,
            PlayerCharacter::p1stPersonAnimation,
            Ptr::new(animation),
        );

        let third_person = e.mem.u8(this.addr() + PlayerCharacter::b3rdPerson.off);
        e.set(this, PlayerCharacter::b3rdPerson, true);
        let node = typed_call!(crate::ai::FAMILY, 0x0087_e060, crate::ai::actor_core::load_3d(e, crate::word_as(player), crate::word_as(flag))).into_ret().u32();
        e.mem
            .set_u8(this.addr() + PlayerCharacter::b3rdPerson.off, third_person);

        let current = typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), crate::word_as(0u32))).into_ret().u32();
        typed_call!(crate::animation::FAMILY, 0x0049_6080, crate::animation::anim_object::clear_group(e, crate::word_as(current), crate::word_as(0u32), crate::word_as(0.0f32)));

        let path = setting_text(e, MODEL_PATH_SETTING);
        let path = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(path)); words path ; unused 0u32);
        let loader = e.global::<u32>(MODEL_LOADER_POINTER);
        let list = typed_call!(crate::cell_refs::FAMILY, 0x0044_7330, crate::cell_refs::model_requests::model_loader_build_kf_file_list(e, crate::word_as(loader), crate::word_as(path), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0xcu32))).into_ret().u32();
        let path = setting_text(e, MODEL_PATH_SETTING);
        let path = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(path)); words path ; unused 0u32);
        let buffer = frame.addr() + 0xb0;
        typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), crate::word_as(0x104u32), crate::word_as(path)));
        let last_separator = typed_call!(crate::dispatch::FAMILY, 0x0040_ab30, crate::dispatch::forward::magicitem_forward_crt_strrchr(e, crate::word_as(buffer), crate::word_as(0x5cu32))).addr();
        let room = 0x103u32.wrapping_sub(last_separator.wrapping_sub(buffer));
        let idle_manager = e.global::<u32>(IDLE_MANAGER_POINTER);
        if typed_call!(crate::main_unit::FAMILY, 0x0083_97d0, crate::main_unit::fields::impactmixer_read_u8_at_7c6(e, crate::word_as(player))).into_ret().bool() {
            typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(last_separator), crate::word_as(room), crate::word_as(TODDLER_SUFFIX)));
            let root = e
                .call(0x0060_0700, &args![idle_manager, buffer, 0u32])
                .u32();
            let loader = e.global::<u32>(MODEL_LOADER_POINTER);
            typed_call!(crate::cell_refs::FAMILY, 0x0044_7850, crate::cell_refs::reference_streams::model_loader_copy_filename_list(e, crate::word_as(loader), crate::word_as(root), crate::word_as(list)));
        }
        let suffix = if typed_call!(crate::ai::FAMILY, 0x0087_f4c0, crate::ai::actor_core_values::base_sex(e, crate::word_as(player))).into_ret().i32() == 1 {
            FEMALE_SUFFIX
        } else {
            MALE_SUFFIX
        };
        typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(last_separator), crate::word_as(room), crate::word_as(suffix)));
        let root = e
            .call(0x0060_0700, &args![idle_manager, buffer, 0u32])
            .u32();
        let loader = e.global::<u32>(MODEL_LOADER_POINTER);
        typed_call!(crate::cell_refs::FAMILY, 0x0044_7850, crate::cell_refs::reference_streams::model_loader_copy_filename_list(e, crate::word_as(loader), crate::word_as(root), crate::word_as(list)));

        let animation = e.get(this, PlayerCharacter::p1stPersonAnimation);
        typed_call!(crate::animation::FAMILY, 0x0048_ffd0, crate::animation::anim_object::animation_setup(e, crate::word_as(animation), crate::word_as(list), crate::word_as(model), crate::word_as(player), crate::word_as(1u32)));
        let first = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        let second = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        // 0094e8ee..0094e91d: the two 0s are pushed before GetCurrentWeapon (slot 0x148, no
        // stack words); they are SetCurrentWeapon's (slot 0x160) group and force.
        let result = e.vcall(first, 0x148, &args![]).u32();
        e.vcall(second, 0x160, &args![result, 0u32, 0u32]);
        typed_call!(crate::ai::FAMILY, 0x0094_eaf0, crate::ai::methods::playercharacter_update_slot(e, crate::word_as(this.cast::<()>()), crate::word_as(Ptr::<()>::new(node)), crate::word_as(true)));
        if e.global::<u32>(NODE_CAMERA_3RD_SLOT) == 0 {
            let name = typed_call!(crate::refr_3d::FAMILY, 0x0057_15d0, crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(player))).into_ret().u32();
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words FORMAT_MISSING_CAMERA_3RD, name);
        }
        typed_call!(crate::ai::FAMILY, 0x008c_2e50, crate::ai::actor_magic::preload_permanent_magic(e, crate::word_as(player)));
        let process = process_of(e, this);
        e.vcall(process, 0x470, &args![]);
        typed_call!(crate::ai::FAMILY, 0x008b_0bd0, crate::ai::actor_reactions::init_lighting_property(e, crate::word_as(player), crate::word_as(model)));
        e.vcall(player, 0x1c4, &args![]);
        let controller = typed_call!(crate::ai::FAMILY, 0x0093_06d0, crate::ai::mobile_object::char_controller(e, crate::word_as(player))).into_ret().u32();
        let proxy = if controller != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x0062_1ad0, crate::havok::camera_caster::controller_world(e, crate::word_as(controller)))
        } else {
            0
        };
        if proxy != 0 {
            let out = frame.addr() + 0x40;
            let built = e.call(0x0070_c440, &args![controller, out]).u32();
            let value = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(built))).into_ret().u32();
            e.vcall(proxy, 0xd0, &args![node, 1u32, 0u32, value, 0u32]);
        }
        e.call(0x0070_59d0, &args![]);
        if e.get(this, PlayerCharacter::bIsToddler) {
            e.set(this, PlayerCharacter::bIsToddler, false);
            typed_call!(crate::ai::FAMILY, 0x0096_97c0, crate::ai::playercharacter_p4::fn_009697c0(e, crate::word_as(player), crate::word_as(1u32)));
        }
        for which in 0..2u32 {
            let biped = typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), crate::word_as(which))).into_ret().u32();
            let pointer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, biped));
            typed_call!(crate::ai::FAMILY, 0x0093_80e0, crate::ai::run_009380e0::fn_009380e0(e, crate::word_as(pointer)));
        }
        typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
        node
    })
}

// ---------------------------------------------------------------------
// ExportProgressData
// ---------------------------------------------------------------------

/// `BSStringT::operator=`-style formatter `00406f60` (`cdecl`, variadic):
/// formats into the string `text`.
fn format_into(e: &mut Engine, text: u32, rest: &[u32]) {
    let mut words = vec![text];
    words.extend_from_slice(rest);
    e.call(0x0040_6f60, &words);
}

/// Writes the string to the file (virtual slot `0x38` of the file with the
/// string and the flag 1).
fn write_text(e: &mut Engine, file: u32, text: u32) {
    e.vcall(file, 0x38, &args![text, 1u32]);
}

/// Formats `rest` into `text` and writes it to the file.
fn format_and_write(e: &mut Engine, file: u32, text: u32, rest: &[u32]) {
    format_into(e, text, rest);
    write_text(e, file, text);
}

/// The text of a name (`00408da0`, `ECX` = form + `0x18`).
fn name_of_form(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(form.wrapping_add(0x18))
        )
    )
    .into_ret()
    .u32()
}

/// Resets the string to `"` (a quote), `004037f0`.
fn reset_to_quote(e: &mut Engine, text: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(text),
            crate::word_as(EMPTY_QUOTE_TEXT),
            crate::word_as(0u32)
        )
    );
}

// Typed from 0094ed40
/// `PlayerCharacter::ExportProgressData` (Xbox PDB): writes a tab-separated
/// progress line to `"<export directory>ProgressData_1.txt"`: build name,
/// version, calendar value, the reason (indexed by `reason`), the player's
/// name and location, sex, level, karma, perks, skills and attributes
/// (base and current), inventory, weight, reputation values, quest log,
/// the 43 counters of `005a3370`, the cell, and, for reason 1 (death), the
/// cause, killer and weapon data. Returns nothing; does nothing when the file
/// cannot be opened. C++ exception unwinding and the stack cookie are not
/// translated.
pub fn player_character_export_progress_data(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    reason: i32,
) {
    let player = this.addr();
    // The exe's frame (`SUB ESP,0x39c` under the exception record, then the record link): the
    // path at `EBP-0x12c` (+0x280), the text at `EBP-0x20` (+0x38c), the perk line at `EBP-0x254`
    // (+0x158), the quest line at `EBP-0x36c` (+0x40), the two floats at `EBP-0x140` (+0x26c)
    // and `EBP-0x138` (+0x274).
    e.with_stack(0x3ac, |e, frame| {
        let directory = setting_text(e, EXPORT_DIRECTORY_SETTING);
        let path = frame.addr() + 0x280;
        e.call(
            SPRINTF,
            &args![path, 0x104u32, FORMAT_EXPORT_PATH, directory],
        );
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x158u32))
        )
        .into_ret()
        .u32();
        let file = if block != 0 {
            typed_call!(
                crate::archives::FAMILY,
                0x00b0_0260,
                crate::archives::files::construct(
                    e,
                    crate::word_as(block),
                    crate::word_as(path),
                    crate::word_as(1u32),
                    crate::word_as(0x4000u32),
                    crate::word_as(0u32)
                )
            )
            .addr()
        } else {
            0
        };
        if file == 0
            || !typed_call!(
                crate::ai::FAMILY,
                0x0089_05f0,
                crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(file))
            )
            .into_ret()
            .bool()
        {
            return;
        }
        let seek = e.global::<u32>(EXPORT_SEEK_MODE);
        e.vcall(file, 0x14, &args![0u32, seek]);
        let text = frame.addr() + 0x38c;
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        let _form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));

        let owner = player + ACTOR_VALUE_OWNER;
        if e.mem.i8(BUILD_NAME_BUFFER) != 0 {
            format_and_write(e, file, text, &args![FORMAT_TEXT, BUILD_NAME_BUFFER]);
        } else {
            format_and_write(e, file, text, &args![FORMAT_TEXT, UNKNOWN_TEXT]);
        }
        format_and_write(e, file, text, &args![FORMAT_TEXT, GAME_VERSION_TEXT]);
        let calendar_value = typed_call!(
            crate::dispatch::FAMILY,
            0x0086_7e30,
            crate::dispatch::misc_018::fn_00867e30(e, crate::word_as(CALENDAR))
        )
        .into_ret()
        .u32();
        format_and_write(e, file, text, &args![FORMAT_INT, calendar_value]);
        let reason_name = e
            .mem
            .u32(REASON_NAME_TABLE.wrapping_add((reason as u32).wrapping_mul(4)));
        format_and_write(e, file, text, &args![FORMAT_TEXT, reason_name]);
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        format_and_write(e, file, text, &args![FORMAT_TEXT, name]);
        let location = e.vcall(player, 0x37c, &args![]).u32();
        let location_name = name_of_form(e, location);
        format_and_write(e, file, text, &args![FORMAT_TEXT, location_name]);
        let sex = typed_call!(
            crate::ai::FAMILY,
            0x0087_f4c0,
            crate::ai::actor_core_values::base_sex(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let sex_name = e.mem.u32(SEX_NAME_TABLE.wrapping_add(sex.wrapping_mul(4)));
        format_and_write(e, file, text, &args![FORMAT_TEXT, sex_name]);
        let level = typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
        )
        .into_ret()
        .u16() as u32;
        format_and_write(e, file, text, &args![FORMAT_INT, level]);
        let experience = e.vcall(owner, 0x8, &args![0x18u32]).u32();
        format_and_write(e, file, text, &args![FORMAT_INT, experience]);

        // The perks, as `"name (id)-rank,name (id)-rank,"`.
        reset_to_quote(e, text);
        let mut node = player + 0x87c;
        while node != 0 && !list_is_empty(e, node) {
            let slot = list_item_slot(e, node);
            let entry = e.mem.u32(slot);
            node = list_next(e, node);
            if e.mem.u32(entry) != 0 {
                let rank = e.mem.u8(entry + 4) as u32;
                let perk = e.mem.u32(entry);
                let id = form_id_of(e, perk);
                let perk_name = name_of_form(e, perk);
                let buffer = frame.addr() + 0x158;
                e.call(
                    SPRINTF,
                    &args![buffer, 0x104u32, FORMAT_PERK, perk_name, id, rank],
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_4820,
                    crate::magic::operations::bs_string_append(
                        e,
                        crate::word_as(text),
                        crate::word_as(buffer)
                    )
                );
            }
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(text),
                crate::word_as(TEXT_CLOSE_QUOTE)
            )
        );
        write_text(e, file, text);

        for index in 0..0xeu32 {
            let value = e.vcall(owner, 0x8, &args![index + 0x20]).u32();
            format_and_write(e, file, text, &args![FORMAT_INT, value]);
        }
        for index in 0..7u32 {
            let value = e.vcall(owner, 0x0, &args![index + 5]).u32();
            format_and_write(e, file, text, &args![FORMAT_INT, value]);
            let value = e.vcall(owner, 0x8, &args![index + 5]).u32();
            format_and_write(e, file, text, &args![FORMAT_INT, value]);
        }
        for index in 0..0x14u32 {
            let value = e.vcall(owner, 0x0, &args![index + 0xc]).u32();
            format_and_write(e, file, text, &args![FORMAT_INT, value]);
            let value = e.vcall(owner, 0x8, &args![index + 0xc]).u32();
            format_and_write(e, file, text, &args![FORMAT_INT, value]);
        }

        // The inventory.
        let inventory = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .u32();
        if inventory != 0 {
            reset_to_quote(e, text);
            typed_call!(
                crate::forms::FAMILY,
                0x004d_4530,
                crate::forms::inventory_stacks::visit_item_stacks(
                    e,
                    crate::word_as(inventory),
                    crate::word_as(0x0094_ec90u32),
                    crate::word_as(text),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_4820,
                crate::magic::operations::bs_string_append(
                    e,
                    crate::word_as(text),
                    crate::word_as(TEXT_CLOSE_QUOTE)
                )
            );
        } else {
            format_into(e, text, &args![TEXT_EMPTY_QUOTES]);
        }
        write_text(e, file, text);

        let (first_at, second_at) = (frame.addr() + 0x26c, frame.addr() + 0x274);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_abe0,
            crate::ai::process_actions::actor_value_owner_update_actor_value_owner_base(
                e,
                crate::word_as(player),
                crate::word_as(first_at),
                crate::word_as(second_at)
            )
        );
        let first = e.mem.f32(first_at) as f64;
        let second = e.mem.f32(second_at) as f64;
        format_and_write(e, file, text, &args![FORMAT_TWO_FLOATS, first, second]);
        let weight = if inventory != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004d_0f40,
                crate::forms::inventory_stacks::sum_inventory_value(
                    e,
                    crate::word_as(inventory),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        format_and_write(e, file, text, &args![FORMAT_INT, weight]);
        let value = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7d50,
            crate::cell_refs::components::tesobjectrefr_query_get_extra_list(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .u32();
        format_and_write(e, file, text, &args![FORMAT_INT, value]);
        let speed = e.vcall(player, 0x43c, &args![]).f64();
        format_and_write(e, file, text, &args![FORMAT_ONE_FLOAT, speed]);

        // The quest log.
        reset_to_quote(e, text);
        let mut node = player + 0x6b0;
        while node != 0 && !list_is_empty(e, node) {
            let slot = list_item_slot(e, node);
            let item = e.mem.u32(slot);
            node = list_next(e, node);
            if typed_call!(
                crate::scripts::FAMILY,
                0x0060_fd70,
                crate::scripts::quest_stages::stage_item_completes(e, crate::word_as(item))
            )
            .into_ret()
            .bool()
                && typed_call!(
                    crate::forms::FAMILY,
                    0x005e_3fa0,
                    crate::forms::run_005e::explosion_id(e, crate::word_as(item))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let quest = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_3fa0,
                    crate::forms::run_005e::explosion_id(e, crate::word_as(item))
                )
                .into_ret()
                .u32();
                let quest_again = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_3fa0,
                    crate::forms::run_005e::explosion_id(e, crate::word_as(item))
                )
                .into_ret()
                .u32();
                let id = form_id_of(e, quest_again);
                let quest_name = e.vcall(quest, 0x138, &args![]).u32();
                let buffer = frame.addr() + 0x40;
                e.call(
                    SPRINTF,
                    &args![buffer, 0x104u32, FORMAT_QUEST, quest_name, id],
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_4820,
                    crate::magic::operations::bs_string_append(
                        e,
                        crate::word_as(text),
                        crate::word_as(buffer)
                    )
                );
            }
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(text),
                crate::word_as(TEXT_CLOSE_QUOTE)
            )
        );
        write_text(e, file, text);

        for index in 0..0x2bu32 {
            let value = typed_call!(
                crate::scripts::FAMILY,
                0x005a_3370,
                crate::scripts::conditions_p2::fn_005a3370(e, crate::word_as(index))
            )
            .into_ret()
            .u32();
            format_and_write(e, file, text, &args![FORMAT_INT, value]);
        }

        // The cell.
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        if cell != 0 {
            if typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                let id = form_id_of(e, cell);
                let cell_name = name_of_form(e, cell);
                format_into(e, text, &args![FORMAT_NAME_ID, cell_name, id]);
            } else {
                let world = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
                )
                .into_ret()
                .u32();
                if world != 0 {
                    let id = form_id_of(e, cell);
                    let y = typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c60,
                        crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .u32();
                    let x = typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c30,
                        crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .u32();
                    let world_name = name_of_form(e, world);
                    format_into(e, text, &args![FORMAT_CELL_WORLD, world_name, x, y, id]);
                } else {
                    let id = form_id_of(e, cell);
                    let y = typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c60,
                        crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .u32();
                    let x = typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c30,
                        crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .u32();
                    format_into(e, text, &args![FORMAT_CELL_UNKNOWN_WORLD, x, y, id]);
                }
            }
        } else {
            format_into(e, text, &args![TEXT_NONE]);
        }
        write_text(e, file, text);

        if reason == 1 {
            let extra_list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(player)
                )
            )
            .into_ret()
            .u32();
            let extra = typed_call!(
                crate::dispatch::FAMILY,
                0x0041_0220,
                crate::dispatch::extra::get_extra_data(
                    e,
                    crate::word_as(extra_list),
                    crate::word_as(0x5fu32)
                )
            )
            .addr();
            if extra != 0 {
                let cause = e.mem.i32(extra + 0x10);
                if cause != -1 {
                    let cause_name = e
                        .mem
                        .u32(CAUSE_NAME_TABLE.wrapping_add((cause as u32).wrapping_mul(4)));
                    format_into(e, text, &args![FORMAT_TEXT, cause_name]);
                } else {
                    format_into(e, text, &args![TEXT_NONE]);
                }
                write_text(e, file, text);
                let object = e.mem.u32(extra + 0x14);
                if object != 0 {
                    let id = form_id_of(e, object);
                    let object_name = e.vcall(object, 0x130, &args![]).u32();
                    let object_text = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_0e30,
                        crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                            e,
                            crate::word_as(object)
                        )
                    )
                    .into_ret()
                    .u32();
                    format_into(
                        e,
                        text,
                        &args![FORMAT_CAUSE_OBJECT, object_text, object_name, id],
                    );
                } else {
                    format_into(e, text, &args![TEXT_NONE]);
                }
            } else {
                format_and_write(e, file, text, &args![TEXT_UNKNOWN_CAUSE]);
                format_and_write(e, file, text, &args![TEXT_UNKNOWN_OBJECT]);
            }

            let killer = e.get(this, PlayerCharacter::pMyKiller).addr();
            if killer != 0 {
                let id = form_id_of(e, killer);
                let killer_name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(killer))
                )
                .into_ret()
                .u32();
                format_and_write(e, file, text, &args![FORMAT_NAME_ID, killer_name, id]);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_af40,
                    crate::cell_refs::refr_members::leveled_or_templated(e, crate::word_as(killer))
                )
                .into_ret()
                .bool()
                {
                    let extra_list = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(killer)
                        )
                    )
                    .into_ret()
                    .u32();
                    let original = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_16f0,
                        crate::extra_data::followers::lev_crea_original_base(
                            e,
                            crate::word_as(extra_list)
                        )
                    )
                    .into_ret()
                    .u32();
                    let extra_list = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(killer)
                        )
                    )
                    .into_ret()
                    .u32();
                    let template = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_1720,
                        crate::extra_data::followers::leveled_creature_word(
                            e,
                            crate::word_as(extra_list)
                        )
                    )
                    .into_ret()
                    .u32();
                    if original != 0 && template != 0 {
                        let template_id = form_id_of(e, template);
                        let template_name = e.vcall(template, 0x130, &args![]).u32();
                        let original_id = form_id_of(e, original);
                        let original_name = e.vcall(original, 0x130, &args![]).u32();
                        format_into(
                            e,
                            text,
                            &args![
                                FORMAT_LEVELLED_BOTH,
                                original_name,
                                original_id,
                                template_name,
                                template_id
                            ],
                        );
                    } else if original != 0 {
                        let original_id = form_id_of(e, original);
                        let original_name = e.vcall(original, 0x130, &args![]).u32();
                        format_into(
                            e,
                            text,
                            &args![FORMAT_LEVELLED_ORIGINAL_ONLY, original_name, original_id],
                        );
                    } else if template != 0 {
                        let template_id = form_id_of(e, template);
                        let template_name = e.vcall(template, 0x130, &args![]).u32();
                        format_into(
                            e,
                            text,
                            &args![FORMAT_LEVELLED_TEMPLATE_ONLY, template_name, template_id],
                        );
                    } else {
                        format_into(e, text, &args![TEXT_UNKNOWN_LEVELLED]);
                    }
                } else {
                    let base = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(killer))
                    )
                    .into_ret()
                    .u32();
                    let base_again = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(killer))
                    )
                    .into_ret()
                    .u32();
                    let id = form_id_of(e, base_again);
                    let base_name = e.vcall(base, 0x130, &args![]).u32();
                    format_into(e, text, &args![FORMAT_NAME_ID, base_name, id]);
                }
                write_text(e, file, text);
                let damage = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8ad0,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_actor_field_108(
                        e,
                        crate::word_as(killer)
                    )
                )
                .into_ret()
                .f64();
                format_and_write(e, file, text, &args![FORMAT_ONE_FLOAT, damage]);
                let weapon = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_1710,
                    crate::ai::actor_update::current_weapon(e, crate::word_as(killer))
                )
                .into_ret()
                .u32();
                if weapon != 0 {
                    let id = form_id_of(e, weapon);
                    let weapon_name = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0040_8da0,
                        crate::cell_refs::methods::mapmarkerdata_get_offset(
                            e,
                            crate::word_as(weapon + 0x30)
                        )
                    )
                    .into_ret()
                    .u32();
                    format_into(e, text, &args![FORMAT_NAME_ID, weapon_name, id]);
                } else {
                    format_into(e, text, &args![TEXT_NO_WEAPON]);
                }
                write_text(e, file, text);
            } else {
                format_and_write(e, file, text, &args![TEXT_UNKNOWN_KILLER]);
            }
        }

        format_and_write(e, file, text, &args![TEXT_LINE_END]);
        typed_call!(
            crate::archives::FAMILY,
            0x00af_fd10,
            crate::archives::files::close(e, crate::word_as(file))
        );
        e.vcall(file, 0, &args![1u32]);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 0094fd30
/// `PlayerCharacter::RewardKarma` (Xbox PDB): changes the karma (actor value
/// `0x17`) by `delta`. The change is first limited so that the new karma stays
/// within the lower and upper limit settings, a message (a big one when the
/// change reaches the message threshold setting) is shown and the sound
/// `UIKarmaUp` or `UIKarmaDown` is played; the actor value is changed (virtual
/// slot `0x3a8` of the player) unless the karma already sits at the limit in
/// the direction of the change.
pub fn player_character_reward_karma(e: &mut Engine, this: Ptr<PlayerCharacter>, delta: i32) {
    let player = this.addr();
    let owner = player + ACTOR_VALUE_OWNER;
    let karma = e.vcall(owner, 0x8, &args![0x17u32]).i32();
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(player))
    );
    let karma_value = e.vcall(owner, 0xc, &args![0x17u32]).f32();
    typed_call!(
        crate::forms::FAMILY,
        0x0047_e040,
        crate::forms::actor_base_data::alignment_for_karma(e, crate::word_as(karma_value))
    );
    let mut delta = delta;

    let show = |e: &mut Engine, icon: u32, text: u32| {
        let icon = setting_text(e, icon);
        let text = setting_text(e, text);
        let seconds = e.global::<f32>(MESSAGE_SECONDS);
        e.call(0x0070_52f0, &args![text, 0u32, icon, 0u32, seconds, 0u32]);
    };

    let sound = if delta < 0 {
        let lower = setting_int(e, KARMA_LOWER_LIMIT_SETTING);
        if karma.wrapping_add(delta) < lower {
            delta = lower.wrapping_sub(karma);
        }
        let threshold = setting_int(e, KARMA_MESSAGE_THRESHOLD_SETTING);
        if delta < threshold.wrapping_neg() {
            show(e, KARMA_LOSS_BIG_ICON_SETTING, KARMA_LOSS_BIG_TEXT_SETTING);
        } else {
            show(e, KARMA_LOSS_ICON_SETTING, KARMA_LOSS_TEXT_SETTING);
        }
        SOUND_KARMA_DOWN
    } else {
        let upper = setting_int(e, KARMA_UPPER_LIMIT_SETTING);
        if karma.wrapping_add(delta) > upper {
            delta = upper.wrapping_sub(karma);
        }
        let threshold = setting_int(e, KARMA_MESSAGE_THRESHOLD_SETTING);
        if delta < threshold {
            show(e, KARMA_GAIN_ICON_SETTING, KARMA_GAIN_TEXT_SETTING);
        } else {
            show(e, KARMA_GAIN_BIG_ICON_SETTING, KARMA_GAIN_BIG_TEXT_SETTING);
        }
        SOUND_KARMA_UP
    };

    // `BSSoundHandle` locals: the handle and the temporary the lookup fills. The exe's frame
    // (`SUB ESP,0x4c` under the exception record, then `ESI` and the record link) has a pair
    // for each branch: `EBP-0x20` (+0x40) and `EBP-0x38` (+0x28) for the loss, `EBP-0x2c`
    // (+0x34) and `EBP-0x44` (+0x1c) for the gain.
    e.with_stack(0x60, |e, frame| {
        let (handle, temporary) = if sound == SOUND_KARMA_DOWN {
            (frame.addr() + 0x40, frame.addr() + 0x28)
        } else {
            (frame.addr() + 0x34, frame.addr() + 0x1c)
        };
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let found = e
            .call(0x00ad_7550, &args![audio, temporary, sound, 0x121u32])
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(found)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });

    let upper = setting_int(e, KARMA_UPPER_LIMIT_SETTING);
    let upper_ok = delta <= 0 || karma < upper;
    let lower = setting_int(e, KARMA_LOWER_LIMIT_SETTING);
    let lower_ok = delta >= 0 || karma > lower;
    if upper_ok && lower_ok {
        e.vcall(player, 0x3a8, &args![0x17u32, delta, 0u32]);
    }
}
/// Two flags that make `SetFirstPerson` apply the switch at once.
const CAMERA_SWITCH_FLAG_011F21D0: u32 = 0x011f_21d0;
/// The byte that keeps `UpdateTemp1stPerson` from testing the iron sights.
const IRON_SIGHTS_SKIP_FLAG: u32 = 0x011e_0780;
/// The global object that `0044ddc0` and `009c8cc0` are called on.
const OBJECT_011F2250: u32 = 0x011f_2250;
/// `-1.0` (`float`).
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
/// `0.0`, `1.0` and `-1.0` as `double` constants of the exe.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
/// The float `00952290` moves towards its target, the angle it computes, and
/// a float set to 1.0 before `Actor::UpdateAlpha` (`008c4640`).
const ZOOM_FACTOR: u32 = 0x011a_3b68;
const LOOK_ANGLE: u32 = 0x011e_0770;
const INVENTORY_ALPHA: u32 = 0x011a_3b38;
/// Settings read by `00952290`: the target when not zoomed (float), the
/// duration of the zoom in and of the zoom out.
const ZOOM_TARGET_SETTING: u32 = 0x011c_dcb0;
const ZOOM_IN_SECONDS_SETTING: u32 = 0x011c_d620;
const ZOOM_OUT_SECONDS_SETTING: u32 = 0x011c_de38;
/// The table of 11 idle-folder names `CloneInventory3D` lists animations in
/// (index 1 to 11).
const IDLE_NAME_TABLE: u32 = 0x0119_77a4;
/// Type information used by the dynamic cast `00653270`.
const CAST_TYPE_011D5BF8: u32 = 0x011d_5bf8;
/// The word handed to `00440460` on the inventory model.
const INVENTORY_MODEL_ARGUMENT: u32 = 0x011f_426c;
/// Strings of `CloneInventory3D`: the format of the model path, the idle
/// file name, the folder names and the file-list formats.
const FORMAT_MODEL_PATH: u32 = 0x0101_9f08;
const TEXT_MT_IDLE: u32 = 0x0101_6fa0;
const TEXT_MESHES: u32 = 0x0101_dccc;
const FORMAT_DATA_PATH: u32 = 0x0101_fb74;
const FORMAT_IDLE_PATH: u32 = 0x0108_b320;
const FORMAT_IDLE_NAME: u32 = 0x0108_b314;
const FORMAT_TORCH_IDLE_PATH: u32 = 0x0108_b2f8;
const FORMAT_TORCH_IDLE_NAME: u32 = 0x0108_b2e8;

/// `NiPointer` dereference (`00559450`): the object the smart pointer at
/// `slot` holds.
fn pointer_target(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 00950660
/// `PlayerCharacter::Resurrect` (Xbox PDB): resets the health modifier,
/// replaces the player's process by a new `HighProcess` (the old one is
/// destroyed through its virtual destructor; the process lists are told
/// twice), rebuilds the character controller's camera caster, and runs
/// `Actor::Resurrect` (`0089f780`) and `InitAnimation` (`005659f0`). The
/// three words the caller pushes are not read. C++ exception unwinding is not
/// translated.
pub fn player_character_resurrect(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    let player = this.addr();
    e.set(this, PlayerCharacter::fHealthModifier, 0.0);
    e.call(0x0070_4e10, &args![0x10u32]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(PROCESS_LOCK), crate::word_as(0u32))
    );
    let old = process_of(e, this);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0xb4u32))
    )
    .into_ret()
    .u32();
    let base = if block != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0090_6dc0,
            crate::ai::process_tasks::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.set(this, PlayerCharacter::pCurrentProcess, Ptr::new(base));
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x46cu32))
    )
    .into_ret()
    .u32();
    let high = if block != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7510,
            crate::ai::high_process::high_process_high_process(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    let current = process_of(e, this);
    e.vcall(high, 4, &args![current]);
    let process_type = typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d470,
        crate::ai::process_lists::remove_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(player),
            crate::word_as(process_type)
        )
    );
    let old = process_of(e, this);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    e.set(this, PlayerCharacter::pCurrentProcess, Ptr::new(high));
    let process_type = typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d470,
        crate::ai::process_lists::remove_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(player),
            crate::word_as(process_type)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(PROCESS_LOCK))
    );
    e.vcall(player, 0x1c4, &args![]);
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    if controller != 0 {
        // The exe's frame (`SUB ESP,0x50` under the exception record, then the record link):
        // the built word at `EBP-0x1c` (+0x44).
        let caster = e.with_stack(0x60, |e, frame| {
            let out = frame.addr() + 0x44;
            e.call(0x0070_c440, &args![controller, out]);
            let value = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(out))
            )
            .into_ret()
            .u32();
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
            )
            .into_ret()
            .u32();
            if block != 0 {
                let at = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, crate::word_as(0x011e_0934u32))
                )
                .into_ret()
                .u32();
                let seconds = e.mem.f32(at);
                typed_call!(
                    crate::havok::FAMILY,
                    0x0062_0850,
                    crate::havok::camera_caster::camera_caster_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(seconds),
                        crate::word_as(value)
                    )
                )
                .addr()
            } else {
                0
            }
        });
        e.mem.set_u32(player + 0x21c, caster);
    } else {
        e.mem.set_u32(player + 0x21c, 0);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0089_f780,
        crate::ai::actor_p3::actor_resurrect(
            e,
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_59f0,
        crate::cell_refs::refr_animation::init_animation(e, crate::word_as(player))
    );
}

// Typed from 00950c20
/// `PlayerCharacter::CloneInventory3D` (Xbox PDB). With `create` non-zero
/// and no inventory model yet (the `NiPointer` at `+0x69c`), clones the
/// player's own 3D into it: removes the forces and controllers, clones with
/// a `NiCloningProcess`, culls it, gives it the properties and the matrix of
/// the race, finds the nodes whose names the exe keeps and hides or shows
/// them, builds an `Animation` (`+0x6a0`) from the idle files found next to
/// the model (`Meshes` folder, the 11 idle names, plain and torch idles) and
/// plays the first-person idle. With `create` 0 and a model present, destroys
/// the animation, hides the two named nodes of the model, clears the pointer
/// and destroys the object at `+0x6a4` (`00820bf0`). C++ exception unwinding
/// and the stack cookie are not translated.
pub fn player_character_clone_inventory_3d(e: &mut Engine, this: Ptr<PlayerCharacter>, create: u8) {
    let player = this.addr();
    let slot = player + 0x69c;
    let present = pointer_target(e, slot) != 0;
    if create != 0 {
        if !present && clone_inventory_3d_create(e, this) {
            return;
        }
    } else if present {
        clone_inventory_3d_destroy(e, this);
    }
    pointer_target(e, slot);
}

/// The creating branch of `CloneInventory3D`. Returns true when it ended
/// early (the model path has no folder), which skips the final
/// `NiPointer` dereference.
fn clone_inventory_3d_create(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    let player = this.addr();
    let slot = player + 0x69c;
    let saved_flag = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_1900,
        crate::ai::fields::playercharacter_read_inventory_clone_flag(e)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0095_1910,
        crate::ai::fields::playercharacter_write_inventory_clone_flag(e, crate::word_as(1u8))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0097_4c30,
        crate::ai::process_lists::fn_00974c30(e, crate::word_as(PROCESS_LISTS))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0097_4420,
        crate::ai::process_lists::update_temp_effects(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(0.0f32)
        )
    );
    let controller = e.vcall(player, 0x1d0, &args![]).u32();
    typed_call!(crate::havok::FAMILY, 0x00cb_9650, crate::havok::constraints_and_entities::bhkforcecontroller_link::bhk_force_controller_remove_force(e, crate::word_as(controller)));
    let own = typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    typed_call!(crate::havok::FAMILY, 0x00cb_9650, crate::havok::constraints_and_entities::bhkforcecontroller_link::bhk_force_controller_remove_force(e, crate::word_as(own)));
    let own = typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let controllers = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(own))
    )
    .addr();
    // The exe's frame (`SUB ESP,0x354` under the exception record, then `ESI`, `EDI` and the
    // record link): the kept controllers at `EBP-0x24` (+0x348), the cloning process at
    // `EBP-0x2a4` (+0xc8), the matrix at `EBP-0x168` (+0x204), the rotated matrix at `EBP-0x2ec`
    // (+0x80), the holder at `EBP-0x18` (+0x354), the folder at `EBP-0x274` (+0xf8), the path at
    // `EBP-0x134` (+0x238) and the list words at `EBP-0x2b8` (+0xb4) and `EBP-0x2bc` (+0xb0).
    e.with_stack(0x36c, |e, frame| {
        // `NiPointer` local: the controllers of the player's own 3D.
        let kept_controllers = frame.addr() + 0x348;
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(kept_controllers),
                crate::word_as(controllers)
            )
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_c050,
            crate::nimain::object_net::remove_all_controllers(e, crate::word_as(own))
        );
        // `NiCloningProcess` local, built with scale 1.0.
        let cloning = frame.addr() + 0xc8;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d050,
            crate::cell_refs::operations::bipedanim_query_argument(
                e,
                crate::word_as(cloning),
                crate::word_as(1.0f32)
            )
        );
        let clone = typed_call!(
            crate::nimain::FAMILY,
            0x00a5_d2c0,
            crate::nimain::object::clone_with_process(
                e,
                crate::word_as(own),
                crate::word_as(cloning)
            )
        )
        .addr();
        let clone_node = if clone != 0 {
            e.vcall(clone, 0xc, &args![]).u32()
        } else {
            0
        };
        if clone_node != 0 {
            let scene = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_f150,
                crate::scene_node::lists::find_and_cull_light(
                    e,
                    crate::word_as(scene),
                    crate::word_as(clone_node),
                    crate::word_as(0u32)
                )
            );
        }
        let held = pointer_target(e, kept_controllers);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_c000,
            crate::scene::node::set_controllers(e, crate::word_as(own), crate::word_as(held))
        );
        let clone_node = if clone != 0 {
            e.vcall(clone, 0xc, &args![]).u32()
        } else {
            0
        };
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(slot),
                crate::word_as(clone_node)
            )
        );
        let model = pointer_target(e, slot);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_c050,
            crate::nimain::object_net::remove_all_controllers(e, crate::word_as(model))
        );
        let model = pointer_target(e, slot);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_9160,
            crate::animation::clear::clear_controllers_interpolators(e, crate::word_as(model))
        );
        let property = typed_call!(
            crate::magic::FAMILY,
            0x0040_df90,
            crate::magic::fields::return_zero_1(e)
        )
        .into_ret()
        .u32();
        let model = pointer_target(e, slot);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b230,
            crate::nimain::av_object::remove_property_discard(
                e,
                crate::word_as(model),
                crate::word_as(property)
            )
        );
        let model = pointer_target(e, slot);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(model))
        );
        let model = pointer_target(e, slot);
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_bb30,
            crate::shader::shader_util::fade_alpha(
                e,
                crate::word_as(model),
                crate::word_as(1.0f32)
            )
        );
        let model = pointer_target(e, slot);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_1940,
            crate::ai::player_character_p2::fn_00951940(
                e,
                crate::word_as(this.cast::<()>()),
                crate::word_as(model)
            )
        );
        let model = pointer_target(e, slot);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(model),
                crate::word_as(INVENTORY_MODEL_ARGUMENT)
            )
        );
        let model = pointer_target(e, slot);
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
        typed_call!(
            crate::forms::FAMILY,
            0x0060_62e0,
            crate::forms::actor_inventory::update_face_visibility(
                e,
                crate::word_as(form),
                crate::word_as(player),
                crate::word_as(model)
            )
        );
        let matrix = frame.addr() + 0x204;
        let rotated_out = frame.addr() + 0x80;
        for word in 0..9u32 {
            let value = e.mem.u32(LOAD_3D_MATRIX + 4 * word);
            e.mem.set_u32(matrix + 4 * word, value);
        }
        let rotated = typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_fac0,
            crate::refr_3d::collision::tes_object_refr_multiple_matrix_by_race(
                e,
                crate::word_as(player),
                crate::word_as(rotated_out),
                crate::word_as(matrix)
            )
        )
        .addr();
        let model = pointer_target(e, slot);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(model),
                crate::word_as(rotated)
            )
        );
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0x1c0u32))
        )
        .into_ret()
        .u32();
        let made = if block != 0 {
            typed_call!(
                crate::facegen::FAMILY,
                0x0064_9680,
                crate::facegen::unplaced_a_009::anim_data_construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        // `NiPointer` local holding the new object.
        let holder = frame.addr() + 0x354;
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(holder), crate::word_as(made))
        );
        let model = pointer_target(e, slot);
        let name = typed_call!(
            crate::ai::FAMILY,
            0x008d_3f70,
            crate::ai::character::animation_word_a(e)
        )
        .into_ret()
        .u32();
        let found = e.vcall(model, 0x9c, &args![name]).u32();
        let cast = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(CAST_TYPE_011D5BF8),
                crate::word_as(found)
            )
        )
        .into_ret()
        .u32();
        if cast != 0 {
            let held = pointer_target(e, holder);
            e.vcall(cast, 0x104, &args![held]);
        }
        let model = pointer_target(e, slot);
        let name = typed_call!(
            crate::ai::FAMILY,
            0x008d_3f80,
            crate::ai::character::animation_word_b(e)
        )
        .into_ret()
        .u32();
        let found = e.vcall(model, 0x9c, &args![name]).u32();
        let cast = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(CAST_TYPE_011D5BF8),
                crate::word_as(found)
            )
        )
        .into_ret()
        .u32();
        if cast != 0 {
            let held = pointer_target(e, holder);
            e.vcall(cast, 0x104, &args![held]);
            typed_call!(
                crate::facegen::FAMILY,
                0x0066_3050,
                crate::facegen::apply::morph_pass(e, crate::word_as(cast), crate::word_as(1u32))
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(holder), crate::word_as(0u32))
        );
        // The children of the nodes named by `00951920` and `00499b70`.
        for name_getter in [0u32, 1u32] {
            let model = pointer_target(e, slot);
            let name = if name_getter == 0 {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0095_1920,
                    crate::ai::fields::playercharacter_read_node_name_1(e)
                )
            } else {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_9b70,
                    crate::animation::save_game::fn_00499b70(e)
                )
                .into_ret()
                .u32()
            };
            let found = e.vcall(model, 0x9c, &args![name]).u32();
            let node = if found != 0 {
                e.vcall(found, 0xc, &args![]).u32()
            } else {
                0
            };
            if node != 0 {
                let mut index = 0u32;
                while index
                    < typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b480,
                        crate::dispatch::scene::child_count(e, crate::word_as(node))
                    )
                    .into_ret()
                    .u32()
                {
                    e.vcall(node, 0xf0, &args![index]);
                    index += 1;
                }
            }
        }
        let model = pointer_target(e, slot);
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_8770,
            crate::shader::lighting_textures::set_refraction(
                e,
                crate::word_as(model),
                crate::word_as(0u32),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0.0f32),
                crate::word_as(0u32)
            )
        );
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x13cu32))
        )
        .into_ret()
        .u32();
        let animation = if block != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x0048_f810,
                crate::animation::anim_object::animation_construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(player + 0x6a0, animation);
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
        let model_name = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_15d0,
            crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let folder = frame.addr() + 0xf8;
        e.call(
            0x0040_6d00,
            &args![folder, 0x104u32, FORMAT_MODEL_PATH, model_name],
        );
        let separator = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(folder),
                crate::word_as(0x5cu32)
            )
        )
        .addr();
        if separator == 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(holder))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d270,
                crate::cell_refs::operations::ni_cloning_process_destructor(
                    e,
                    crate::word_as(cloning)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(kept_controllers))
            );
            return true;
        }
        let remaining = 0x104u32.wrapping_sub(separator.wrapping_sub(folder));
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(separator),
                crate::word_as(remaining),
                crate::word_as(TEXT_MT_IDLE)
            )
        );
        let path = frame.addr() + 0x238;
        e.call(
            0x0040_6d00,
            &args![path, 0x104u32, FORMAT_DATA_PATH, TEXT_MESHES, folder],
        );
        let model_name = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_15d0,
            crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let loader = e.global::<u32>(MODEL_LOADER_POINTER);
        let files = typed_call!(
            crate::dispatch::FAMILY,
            0x0044_7300,
            crate::dispatch::forward::model_loader_build_file_list(
                e,
                crate::word_as(loader),
                crate::word_as(path),
                crate::word_as(model_name),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u8(separator, 0);
        for index in 1..12u32 {
            let idle_name = e.mem.u32(IDLE_NAME_TABLE + 4 * index);
            for (path_format, name_format, word_at) in [
                (FORMAT_IDLE_PATH, FORMAT_IDLE_NAME, 0xb4),
                (FORMAT_TORCH_IDLE_PATH, FORMAT_TORCH_IDLE_NAME, 0xb0),
            ] {
                e.call(
                    0x0040_6d00,
                    &args![path, 0x104u32, path_format, TEXT_MESHES, folder, idle_name],
                );
                let files_object = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_f6e0,
                    crate::forms::object::file_finder(e)
                )
                .into_ret()
                .u32();
                let exists = typed_call!(
                    crate::archives::FAMILY,
                    0x00af_e0d0,
                    crate::archives::finder::find(
                        e,
                        crate::word_as(files_object),
                        crate::word_as(path),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0xffff_ffffu32)
                    )
                )
                .into_ret()
                .u32();
                if exists != 0 {
                    let copy = typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, crate::word_as(0x104u32))
                    )
                    .into_ret()
                    .u32();
                    let model_name = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_15d0,
                        crate::refr_3d::set_3d::tes_object_refr_get_model(
                            e,
                            crate::word_as(player)
                        )
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(copy),
                            crate::word_as(0x104u32),
                            crate::word_as(model_name)
                        )
                    );
                    let backslash = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_ab30,
                        crate::dispatch::forward::magicitem_forward_crt_strrchr(
                            e,
                            crate::word_as(copy),
                            crate::word_as(0x5cu32)
                        )
                    )
                    .addr();
                    if backslash != 0 {
                        let name_at = backslash + 1;
                        let remaining =
                            0x104u32.wrapping_sub(name_at.wrapping_sub(copy).wrapping_add(1));
                        e.call(
                            0x0040_6d00,
                            &args![name_at, remaining, name_format, idle_name],
                        );
                        let word = frame.addr() + word_at;
                        e.mem.set_u32(word, copy);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0090_5820,
                            crate::ai::actor_state::highprocess_update_operator_new(
                                e,
                                crate::word_as(files),
                                crate::word_as(word)
                            )
                        );
                    }
                }
            }
        }
        let animation = e.mem.u32(player + 0x6a0);
        let model = pointer_target(e, slot);
        typed_call!(
            crate::animation::FAMILY,
            0x0048_ffd0,
            crate::animation::anim_object::animation_setup(
                e,
                crate::word_as(animation),
                crate::word_as(files),
                crate::word_as(model),
                crate::word_as(player),
                crate::word_as(1u32)
            )
        );
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8250,
            crate::extra_data::access::light(e, crate::word_as(extra))
        );
        let model = pointer_target(e, slot);
        e.vcall(model, 0xbc, &args![]);
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            e.vcall(process, 0x580, &args![1u32, 0u32, 0u32]);
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0095_1910,
            crate::ai::fields::playercharacter_write_inventory_clone_flag(
                e,
                crate::word_as(saved_flag)
            )
        );
        let model = pointer_target(e, slot);
        let name = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_1930,
            crate::ai::fields::playercharacter_read_node_name_2(e)
        );
        let found = e.vcall(model, 0x9c, &args![name]).u32();
        if found != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(found), crate::word_as(1u32))
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d270,
            crate::cell_refs::operations::ni_cloning_process_destructor(e, crate::word_as(cloning))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(kept_controllers))
        );
        false
    })
}

/// The destroying branch of `CloneInventory3D`.
fn clone_inventory_3d_destroy(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let player = this.addr();
    let slot = player + 0x69c;
    let animation = e.get(this, PlayerCharacter::pInventoryAnimation).addr();
    if animation != 0 {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8d20,
            crate::extra_data::access::anim_delete(
                e,
                crate::word_as(animation),
                crate::word_as(1u32)
            )
        );
    }
    e.set(this, PlayerCharacter::pInventoryAnimation, Ptr::NULL);
    for name_getter in [0x008d_3f70u32, 0x008d_3f80u32] {
        let model = pointer_target(e, slot);
        let name = e.call(name_getter, &args![]).u32();
        let found = e.vcall(model, 0x9c, &args![name]).u32();
        let cast = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(CAST_TYPE_011D5BF8),
                crate::word_as(found)
            )
        )
        .into_ret()
        .u32();
        if cast != 0 {
            typed_call!(
                crate::facegen::FAMILY,
                0x0066_3050,
                crate::facegen::apply::morph_pass(e, crate::word_as(cast), crate::word_as(1u32))
            );
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(0u32))
    );
    let object = typed_call!(
        crate::magic::FAMILY,
        0x0082_0bf0,
        crate::magic::fields::magicshaderhiteffect_read_u32_at_6a4(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
        typed_call!(
            crate::ai::FAMILY,
            0x0092_9220,
            crate::ai::fields::middlehighprocess_write_u32_at_6a4(
                e,
                crate::word_as(player),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 00951940
/// Strips a node tree for the inventory view: for `node` (a `NiNode`) and,
/// recursively, every child: removes the controllers that `0043b300` does
/// not accept (the table at `0x011f36ec`), clears the collision object
/// (`NiAVObject::SetCollisionObject`, `0062bc90` with 0), and un-culls
/// the child (`00450f90(child, 0)`); recursion goes through the child's
/// virtual slot `0xc`. `ECX` (`this`) is not used.
pub fn fn_00951940(e: &mut Engine, _this: Ptr, node: u32) {
    if node == 0 {
        return;
    }
    let mut controller = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(node))
    )
    .addr();
    while controller != 0 {
        let next = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(controller))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(0x011f_36ecu32),
                crate::word_as(controller)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_c480,
                crate::nimain::object_net::remove_controller(
                    e,
                    crate::word_as(node),
                    crate::word_as(controller)
                )
            );
        }
        controller = next;
    }
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_bc90,
        crate::env::collision::set_collision(e, crate::word_as(node), crate::word_as(0u32))
    );
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(node))
        )
        .into_ret()
        .u32()
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
        )
        .addr();
        if child != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(child), crate::word_as(0u32))
            );
            let child_node = e.vcall(child, 0xc, &args![]).u32();
            if child_node != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0095_1940,
                    crate::ai::player_character_p2::fn_00951940(
                        e,
                        crate::word_as(_this),
                        crate::word_as(child_node)
                    )
                );
            }
        }
        index += 1;
    }
}

// Typed from 00951a10
/// Switches the player between the first-person model and the player's own
/// 3D: `hide_first_person` non-zero shows the own 3D. Does nothing unless
/// both models exist, and (when `hide_first_person` is non-zero) the player
/// cannot use the temporary camera (slot `0x22c`, `bTemp3rdPerson`).
/// Culls and un-culls the two models, picks the scope visibility from the
/// weapon (iron sights), places the first-person model's matrix, moves the
/// weapon sounds (idle and attack handles) between the two, swaps the
/// animation controllers' sequences when `008c4560` says so, lets the
/// lighting follow (`008b0bd0`) and refreshes the process (slot `0x580`).
/// C++ exception unwinding is not translated.
pub fn fn_00951a10(e: &mut Engine, this: Ptr<PlayerCharacter>, hide_first_person: u8) {
    let player = this.addr();
    let flag = hide_first_person;
    if typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(1u32))
    )
    .into_ret()
    .u32()
        == 0
        || typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
        )
        .into_ret()
        .u32()
            == 0
    {
        return;
    }
    if flag != 0
        && (e.vcall(player, 0x22c, &args![0u32]).bool()
            || e.get(this, PlayerCharacter::bTemp3rdPerson))
    {
        return;
    }
    let own = typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let own_flag = typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(own))
    )
    .into_ret()
    .u8();
    let first = typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    let first_flag = typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(first))
    )
    .into_ret()
    .u8();
    if own_flag != first_flag {
        if flag == 0 {
            let own = typed_call!(
                crate::ai::FAMILY,
                0x0095_0bb0,
                crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(own))
            )
            .into_ret()
            .u8()
                == 0
            {
                return;
            }
        }
        if flag != 0 {
            let first = typed_call!(
                crate::ai::FAMILY,
                0x0095_0bb0,
                crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(1u32))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(first))
            )
            .into_ret()
            .u8()
                == 0
            {
                e.mem.set_u8(player + 0x64b, 0);
                return;
            }
        }
    }
    // The exe's frame (`SUB ESP,0xb8` under the exception record, then `ESI` and the record
    // link): the scope float at `EBP-0x1c` (+0xb0), the rotation at `EBP-0x48` (+0x84), the
    // rotated matrix at `EBP-0xac` (+0x20), the zero vector at `EBP-0x60` (+0x6c), the sound
    // handle at `EBP-0x54` (+0x78) when hiding and at `EBP-0x6c` (+0x60) otherwise, and the
    // controller pointer at `EBP-0x88` (+0x44).
    e.with_stack(0xcc, |e, frame| {
        let own = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(
                e,
                crate::word_as(own),
                crate::word_as(u32::from(flag))
            )
        );
        let mut show_scope = false;
        let mut handled = false;
        if flag != 0
            && e.mem.u8(player + 0x64f) != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x008b_bc10,
                crate::ai::actor_p6::iron_sights(e, crate::word_as(player))
            )
            .into_ret()
            .bool()
        {
            let process = process_of(e, this);
            if e.vcall(process, 0x148, &args![]).u32() != 0 {
                let process = process_of(e, this);
                let item = e.vcall(process, 0x148, &args![]).u32();
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_4e60,
                    crate::forms::fields::member_address_at_1e8(e, crate::word_as(form))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0048_cee0,
                    crate::forms::component_parts::string_part_length(e, crate::word_as(form))
                )
                .into_ret()
                .u32()
                    != 0
                {
                    handled = true;
                    let process = process_of(e, this);
                    let item = e.vcall(process, 0x148, &args![]).u32();
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                    let local = frame.addr() + 0xb0;
                    e.mem.set_f32(local, 0.0);
                    if !typed_call!(
                        crate::game_update::FAMILY,
                        0x004a_d030,
                        crate::game_update::readers::biped_flag_2000(e, crate::word_as(form))
                    )
                    .into_ret()
                    .bool()
                    {
                        show_scope = true;
                    } else {
                        let process = process_of(e, this);
                        let item = e.vcall(process, 0x148, &args![]).u32();
                        if typed_call!(
                            crate::forms::FAMILY,
                            0x004b_d8d0,
                            crate::forms::component_queries::item_change_has_mod_effect_active(
                                e,
                                crate::word_as(item),
                                crate::word_as(0xeu32),
                                crate::word_as(local)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            show_scope = true;
                        }
                    }
                }
            }
        }
        if show_scope {
            e.call(0x0070_9c40, &args![1u32]);
        }
        if !handled {
            let first = typed_call!(
                crate::ai::FAMILY,
                0x0095_0bb0,
                crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(1u32))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(
                    e,
                    crate::word_as(first),
                    crate::word_as(u32::from(flag == 0))
                )
            );
        }
        e.mem.set_u8(player + 0x64b, u8::from(flag == 0));
        if flag != 0 {
            let own = typed_call!(
                crate::ai::FAMILY,
                0x0095_0bb0,
                crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
            )
            .into_ret()
            .u32();
            let argument = e.vcall(player, 0x1f4, &args![]).u32();
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(own),
                    crate::word_as(argument)
                )
            );
            let rotation = frame.addr() + 0x84;
            let rotated_out = frame.addr() + 0x20;
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
            let angle = e.vcall(player, 0x2bc, &args![0u32]).f64() as f32;
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0c90,
                crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                    e,
                    crate::word_as(rotation),
                    crate::word_as(angle)
                )
            );
            let rotated = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fac0,
                crate::refr_3d::collision::tes_object_refr_multiple_matrix_by_race(
                    e,
                    crate::word_as(player),
                    crate::word_as(rotated_out),
                    crate::word_as(rotation)
                )
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(own),
                    crate::word_as(rotated)
                )
            );
            e.set_global(INVENTORY_ALPHA, 1.0f32);
            typed_call!(
                crate::ai::FAMILY,
                0x008c_4640,
                crate::ai::actor_magic::update_alpha(e, crate::word_as(player))
            );
            let animation = typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if animation != 0 {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_3900,
                    crate::animation::anim_object::update_movement(
                        e,
                        crate::word_as(animation),
                        crate::word_as(player)
                    )
                );
            } else {
                let vector = frame.addr() + 0x6c;
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(vector),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(own), crate::word_as(vector))
                );
            }
        }
        // The weapon sounds: the idle and the attack handle of the extra data.
        let handle = frame.addr() + if flag != 0 { 0x78 } else { 0x60 };
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        for getter in [0x0041_89c0u32, 0x0041_8a00u32] {
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(player)
                )
            )
            .into_ret()
            .u32();
            e.call(getter, &args![extra, handle]);
            if typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8fa0,
                    crate::bs_audio::handle::fn_00ad8fa0(
                        e,
                        crate::word_as(handle),
                        crate::word_as(u32::from(flag != 0))
                    )
                );
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
        e.vcall(player, 0x210, &args![0u32]);
        if typed_call!(
            crate::ai::FAMILY,
            0x008c_4560,
            crate::ai::actor_update::process_byte_3d8(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            let own_animation = typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(
                    e,
                    crate::word_as(this),
                    crate::word_as(u32::from(flag == 0))
                )
            )
            .into_ret()
            .u32();
            let other_animation = typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(
                    e,
                    crate::word_as(this),
                    crate::word_as(u32::from(flag))
                )
            )
            .into_ret()
            .u32();
            let mut sequences = [0u32; 2];
            for (index, animation) in [own_animation, other_animation].into_iter().enumerate() {
                let manager = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6940,
                    crate::animation::helpers::manager_of(e, crate::word_as(animation))
                )
                .into_ret()
                .u32();
                let manager = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_7bd0,
                    crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(manager))
                )
                .into_ret()
                .u32();
                let name = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_9b70,
                    crate::animation::save_game::fn_00499b70(e)
                )
                .into_ret()
                .u32();
                let found = e.vcall(manager, 0x8c, &args![name]).u32();
                sequences[index] = if found != 0 {
                    e.vcall(found, 0xc, &args![]).u32()
                } else {
                    0
                };
            }
            let (from, to) = (sequences[0], sequences[1]);
            if from != 0 && to != 0 {
                let mut index = 0u32;
                while index
                    < typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b480,
                        crate::dispatch::scene::child_count(e, crate::word_as(from))
                    )
                    .into_ret()
                    .u32()
                {
                    let pointer = frame.addr() + 0x44;
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0063_3c90,
                        crate::animation::queued::pointer_init(
                            e,
                            crate::word_as(pointer),
                            crate::word_as(0u32)
                        )
                    );
                    e.vcall(from, 0xec, &args![index, pointer]);
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0052_aa80,
                        crate::forms::fallout_shared::word_differs(
                            e,
                            crate::word_as(pointer),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let target = pointer_target(e, pointer);
                        e.vcall(to, 0xdc, &args![target, 1u32]);
                    }
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_cec0,
                        crate::dispatch::refs::release_held(e, crate::word_as(pointer))
                    );
                    index += 1;
                }
            }
        }
        let mut lighting = e.vcall(player, 0x1d0, &args![]).u32();
        if flag != 0 {
            lighting = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(lighting), crate::word_as(0u32))
            )
            .addr();
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(player))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008b_0bd0,
            crate::ai::actor_reactions::init_lighting_property(
                e,
                crate::word_as(player),
                crate::word_as(lighting)
            )
        );
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        e.vcall(process, 0x580, &args![1u32, 1u32, 0u32]);
    });
}

// Typed from 00952290
/// Moves the first-person zoom factor (`0x011a3b68`) towards its target and
/// orients the first-person model. The target is the setting `0x011cdcb0`,
/// or `1.0` when the current animation group's type is in `0x18..=0xa8` (and
/// the animation action is not 4), the Pipboy is active, or the iron sights
/// are up. The factor moves by `frame time / duration * (target - factor)`
/// (duration: setting `0x011cd620`, or `0x011cde38` when the target is
/// `1.0`) and is clamped to the target. The look angle `0x011e0770` is the
/// angle between the player's look direction and the horizontal
/// (`004f6e40` of the clamped dot product), scaled by `1 - target`; the
/// matrix of the model (or of the node `0x011e07cc`) is rebuilt from it.
pub fn fn_00952290(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let player = this.addr();
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(ZOOM_TARGET_SETTING))
    )
    .into_ret()
    .u32();
    let mut target = e.mem.f32(at);
    let animation = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    if animation == 0 {
        return;
    }
    let group = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_01b0,
        crate::extra_data::objects::sequence_word(
            e,
            crate::word_as(animation),
            crate::word_as(4u32)
        )
    )
    .into_ret()
    .u16();
    let group_type = typed_call!(
        crate::animation::FAMILY,
        0x005f_2440,
        crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group)))
    )
    .into_ret()
    .i32();
    let action = typed_call!(
        crate::ai::FAMILY,
        0x008a_7570,
        crate::ai::actor_steps::anim_action(e, crate::word_as(player))
    )
    .into_ret()
    .i32();
    if (action != 4 && (0x18..=0xa8).contains(&group_type))
        || (action != 4
            && typed_call!(
                crate::ai::FAMILY,
                0x0096_7ae0,
                crate::ai::playercharacter_p4::player_character_is_pipboy_active(
                    e,
                    crate::word_as(player)
                )
            )
            .into_ret()
            .bool())
        || typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
    {
        target = 1.0;
    }
    let mut zoom = e.global::<f32>(ZOOM_FACTOR);
    if target != zoom {
        let at = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(ZOOM_IN_SECONDS_SETTING))
        )
        .into_ret()
        .u32();
        let mut duration = e.mem.f32(at);
        if f64::from(target) == e.global::<f64>(ONE_DOUBLE) {
            let at = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(ZOOM_OUT_SECONDS_SETTING)
                )
            )
            .into_ret()
            .u32();
            duration = e.mem.f32(at);
        }
        let distance = (x87_step(f64::from(target)) - f64::from(zoom)).value();
        let frame = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(TIMER_SOURCE_011F6394))
        )
        .into_ret()
        .f64();
        let step = (x87_step(frame) / f64::from(duration) * distance).single();
        zoom = (f64::from(zoom) + f64::from(step)) as f32;
        e.set_global(ZOOM_FACTOR, zoom);
        let zero = e.global::<f64>(ZERO_DOUBLE);
        if (f64::from(step) < zero && target > zoom) || (f64::from(step) > zero && target < zoom) {
            e.set_global(ZOOM_FACTOR, target);
        }
        target = e.global::<f32>(ZOOM_FACTOR);
    }
    // Matrices (9 floats), vectors (3 floats) and the temporaries the game
    // keeps on its stack: the exe's frame (`SUB ESP,0x12c` under `EBP`, then `ESI` and `EDI`)
    // has them at `EBP-0x24`, `-0xc0`, `-0x8c`, `-0x68`, `-0xf0`, `-0x120`, `-0x98`, `-0x3c`
    // and `-0xfc`.
    e.with_stack(0x134, |e, frame| {
        let matrix_a = frame.addr() + 0x110;
        let matrix_b = frame.addr() + 0x74;
        let matrix_c = frame.addr() + 0xa8;
        let matrix_d = frame.addr() + 0xcc;
        let scratch_1 = frame.addr() + 0x44;
        let scratch_2 = frame.addr() + 0x14;
        let up = frame.addr() + 0x9c;
        let flat = frame.addr() + 0xf8;
        let rotated_up = frame.addr() + 0x38;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix_a));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix_b));
        let pitch = e.vcall(player, 0x2bc, &args![0u32]).f64() as f32;
        let node = e.global::<u32>(NODE_BY_EAD0_SLOT);
        if node != 0 {
            let look = typed_call!(
                crate::ai::FAMILY,
                0x0093_1d70,
                crate::ai::movement::looking(e, crate::word_as(player))
            )
            .into_ret()
            .f32();
            typed_call!(
                crate::forms::FAMILY,
                0x0052_4ac0,
                crate::forms::impact_records::nimatrix3_make_x_rotation(
                    e,
                    crate::word_as(matrix_a),
                    crate::word_as(look)
                )
            );
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0c90,
                crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                    e,
                    crate::word_as(matrix_a),
                    crate::word_as(pitch)
                )
            );
            let look = typed_call!(
                crate::ai::FAMILY,
                0x0093_1d70,
                crate::ai::movement::looking(e, crate::word_as(player))
            )
            .into_ret()
            .f32();
            typed_call!(
                crate::forms::FAMILY,
                0x0052_4ac0,
                crate::forms::impact_records::nimatrix3_make_x_rotation(
                    e,
                    crate::word_as(matrix_b),
                    crate::word_as(look)
                )
            );
            let product = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_f8d0,
                crate::dispatch::math::multiply(
                    e,
                    crate::word_as(matrix_a),
                    crate::word_as(scratch_1),
                    crate::word_as(matrix_b)
                )
            )
            .addr();
            copy_words(e, product, matrix_a, 9);
        }
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, up, 0.0f32, 1.0f32, 0.0f32)
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, flat));
        let rotated = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(matrix_a),
                crate::word_as(rotated_up),
                crate::word_as(up)
            )
        )
        .addr();
        copy_words(e, rotated, up, 3);
        copy_words(e, up, flat, 3);
        e.mem.set_f32(flat + 8, 0.0);
        let mut dot = typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, up, flat));
        if f64::from(dot) < e.global::<f64>(MINUS_ONE_DOUBLE) {
            dot = e.global::<f32>(MINUS_ONE_FLOAT);
        }
        if f64::from(dot) > e.global::<f64>(ONE_DOUBLE) {
            dot = 1.0;
        }
        let angle = typed_call!(
            crate::forms::FAMILY,
            0x004f_6e40,
            crate::forms::region::float_acos(e, crate::word_as(dot))
        )
        .into_ret()
        .f32();
        e.set_global(LOOK_ANGLE, angle);
        let scaled = ((x87_step(1.0) - f64::from(target)) * f64::from(angle)).single();
        e.set_global(LOOK_ANGLE, scaled);
        if e.mem.f32(up + 8) < e.mem.f32(flat + 8) {
            let flipped =
                (x87_step(f64::from(scaled)) * e.global::<f64>(MINUS_ONE_DOUBLE)).single();
            e.set_global(LOOK_ANGLE, flipped);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix_c));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix_d));
        let angle = e.global::<f32>(LOOK_ANGLE);
        typed_call!(
            crate::forms::FAMILY,
            0x0052_4ac0,
            crate::forms::impact_records::nimatrix3_make_x_rotation(
                e,
                crate::word_as(matrix_c),
                crate::word_as(angle)
            )
        );
        copy_words(e, matrix_a, matrix_d, 9);
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(matrix_d),
                crate::word_as(scratch_2),
                crate::word_as(matrix_c)
            )
        )
        .addr();
        copy_words(e, product, matrix_d, 9);
        if node != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(matrix_d)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0c90,
                crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                    e,
                    crate::word_as(matrix_a),
                    crate::word_as(pitch)
                )
            );
            let model = pointer_target(e, player + 0x694);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(model),
                    crate::word_as(matrix_a)
                )
            );
        } else {
            let model = pointer_target(e, player + 0x694);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(model),
                    crate::word_as(matrix_a)
                )
            );
        }
    });
}

/// Copies `count` words from `from` to `to` (`REP MOVSD`).
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

// Typed from 009527b0
/// Adds every item of the list starting at `list` (a `BSSimpleList` node)
/// to the player's topic list with `00952830(item, 0, 1)` (no refresh each
/// time), and refreshes once (`0061a5a0(1, list head)`) if any was new.
pub fn fn_009527b0(e: &mut Engine, this: Ptr<PlayerCharacter>, list: u32) {
    if list == 0 {
        return;
    }
    let mut added = false;
    let mut node = list;
    while node != 0 {
        let item_slot = list_item_slot(e, node);
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        if e.inline_helper()
            .call(0x0095_2830, &engine_core::args![this, item, 0, 1])
            .bool()
        {
            added = true;
        }
        node = list_next(e, node);
    }
    if added {
        let head = typed_call!(
            crate::forms::FAMILY,
            0x0046_4e30,
            crate::forms::fields::tesdatahandler_member_address_at_6a8(e, crate::word_as(this))
        )
        .addr();
        e.call(0x0061_a5a0, &args![1u32, head]);
    }
}

// Typed from 00952b30
/// Walks the list at `+0x6bc` and returns the first entry whose `0044edb0`
/// equals the active quest (`+0x6b8`) and whose `007af430` is 1, or 0.
pub fn fn_00952b30(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let active = e.get(this, PlayerCharacter::pActiveQuest).addr();
    let mut node = this.addr() + 0x6bc;
    while node != 0 {
        let item_slot = list_item_slot(e, node);
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        if typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(item))
        )
        .into_ret()
        .u32()
            == active
            && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item)) == 1
        {
            return item;
        }
        node = list_next(e, node);
    }
    0
}

/// JIP MiniMap's seams at the two calls of the path to the target (0x952C69 in
/// `CheckForQuestTargetUpdate`, 0x952F6B in `SetPlayerMapMarker`; JIP's `UpdatePlacedMarkerHook`,
/// written there by `InitMiniMap`: its flag, then the same call).
pub(crate) const JIP_PLACED_MARKER_CHECK: u32 = 0x0095_2c69;
pub(crate) const JIP_PLACED_MARKER_SET: u32 = 0x0095_2f6b;

/// The seam at `site`: no words, no answer; asked only while JIP is installed.
fn jip_placed_marker(e: &mut Engine, site: u32) {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(site, &[]);
    }
}

// Typed from 00952c30
/// `PlayerCharacter::CheckForQuestTargetUpdate` (Xbox PDB): marks the target
/// list dirty (`+0x206`) when `reference` is the player (after rebuilding the
/// path to the target at `+0x6f4` into `+0x6f8`), or when it is the
/// reference of one of the current quest targets (`006101b0(target, 1)`), or
/// when it holds an inventory (`0055d310`, `004bf220`) for which `004cfe20`
/// accepts its form id.
pub fn player_character_check_for_quest_target_update(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    reference: u32,
) {
    let player = this.addr();
    if reference == e.global::<u32>(PLAYER_POINTER) {
        let target = e.mem.u32(player + 0x6f4);
        if target != 0 {
            jip_placed_marker(e, JIP_PLACED_MARKER_CHECK);
            e.inline_helper().call(
                0x0095_2d60,
                &engine_core::args![this, target, player + 0x6f8, 0u32],
            );
        }
        e.mem.set_u8(player + 0x206, 1);
    }
    let mut list = typed_call!(
        crate::ai::FAMILY,
        0x0095_2ba0,
        crate::ai::methods::player_character_get_current_target_list(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    while list != 0 {
        let item_slot = list_item_slot(e, list);
        if e.mem.u32(item_slot) == 0 || e.mem.u8(player + 0x206) != 0 {
            break;
        }
        let item_slot = list_item_slot(e, list);
        let target = e.mem.u32(item_slot);
        list = list_next(e, list);
        let found = typed_call!(
            crate::scripts::FAMILY,
            0x0061_01b0,
            crate::scripts::quest_records::quest_target_get_reference(
                e,
                crate::word_as(target),
                crate::word_as(1u32)
            )
        )
        .addr();
        if found == reference {
            e.mem.set_u8(player + 0x206, 1);
        }
        if found != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d310,
                crate::cell_refs::script::has_container(e, crate::word_as(found))
            )
            .into_ret()
            .u32()
                != 0
        {
            let container = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d310,
                crate::cell_refs::script::has_container(e, crate::word_as(found))
            )
            .into_ret()
            .u32();
            if container != 0 {
                let changes = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_f220,
                    crate::forms::component_queries::inventory_changes_get_inventory_changes(
                        e,
                        crate::word_as(found)
                    )
                )
                .into_ret()
                .u32();
                if changes != 0 {
                    let form_id = form_id_of(e, found);
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x004c_fe20,
                        crate::forms::inventory_stacks::lookup_by_form_id(
                            e,
                            crate::word_as(changes),
                            crate::word_as(form_id)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        e.mem.set_u8(player + 0x206, 1);
                    }
                }
            }
        }
    }
}

// Typed from 00952e60
/// `PlayerCharacter::SetPlayerMapMarker` (Xbox PDB): creates the map marker
/// reference (`+0x6f4`, a `TESObjectREFR` of `0x68` bytes built by `0055a2f0`
/// and given the base object stored at `011ca248` by `00575690`) when there
/// is none, moves it to the position (`0049eea0`), puts it into the cell or
/// worldspace `place` (`0087ce80`; for a form of type `0x39` directly, for
/// type `0x41` the object `005f36f0` returns, when not null), and rebuilds
/// the path to it into `+0x6f8`. The exception frame is not translated.
pub fn player_character_set_player_map_marker(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    x: f32,
    y: f32,
    z: f32,
    place: u32,
) {
    let player = this.addr();
    if e.mem.u32(player + 0x6f4) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x68u32))
        )
        .into_ret()
        .u32();
        let marker = if block == 0 {
            0
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_a2f0,
                crate::cell_refs::operations::tes_object_refr_tes_object_refr(
                    e,
                    crate::word_as(block)
                )
            )
            .addr()
        };
        e.mem.set_u32(player + 0x6f4, marker);
        let base = e.global::<u32>(0x011c_a248);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5690,
            crate::cell_refs::operations::tes_object_refr_set_object_reference(
                e,
                crate::word_as(marker),
                crate::word_as(base)
            )
        );
    }
    let marker = e.mem.u32(player + 0x6f4);
    e.with_stack(12, |e, position| {
        e.mem.set_f32(position.addr(), x);
        e.mem.set_f32(position.addr() + 4, y);
        e.mem.set_f32(position.addr() + 8, z);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_eea0,
            crate::cell_refs::reference_lifecycle::bgsautowater_initialize_offset(
                e,
                crate::word_as(marker),
                crate::word_as(position.addr())
            )
        );
    });
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(place))
    )
    .into_ret()
    .u32()
        == 0x39
    {
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_ce80,
            crate::task_queue::interface::fn_0087ce80(
                e,
                crate::word_as(marker),
                crate::word_as(place)
            )
        );
    } else if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(place))
    )
    .into_ret()
    .u32()
        == 0x41
    {
        let cell = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(place))
        )
        .into_ret()
        .u32();
        if cell != 0 {
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_ce80,
                crate::task_queue::interface::fn_0087ce80(
                    e,
                    crate::word_as(marker),
                    crate::word_as(cell)
                )
            );
        }
    }
    let marker = e.mem.u32(player + 0x6f4);
    jip_placed_marker(e, JIP_PLACED_MARKER_SET);
    e.inline_helper().call(
        0x0095_2d60,
        &engine_core::args![this, marker, player + 0x6f8, 0u32],
    );
}

// Typed from 00953060
/// `PlayerCharacter::FocusOnActor` (Xbox PDB): turns the camera and the
/// player towards the head of `actor` (dialogue). `strength` is clamped to
/// `0..=1` and stored in `011e0d48` at the end. The blend read back from there
/// is the previous call's and decides how fast the turn is (every read,
/// 009533d2 to 009539ce, comes before that one write, 00953bfe): at `0` the
/// angle limit `011e0d40` is derived from the head's bound; below `1` the step
/// is the frame time over `(1 - blend) * setting`, capped at 1. Nothing happens without an actor,
/// or when the actor is in another cell (another world space outside).
/// The head is the node `008a30f0` names or the node named `Bip01 Speaker`;
/// an actor with neither logs once. With `skip_turn == 0` the pitch
/// (`00931e50`) and the yaw (`00931d30`, or `+0x6e4` when slot `0x214` says
/// so) are turned, then the first-person camera is refreshed. Without
/// face-gen animation data the field of view is set by `00950610` from the
/// distance. The exception frame is not translated.
pub fn player_character_focus_on_actor(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor: u32,
    strength: f32,
    skip_turn: u8,
) {
    let player = this.addr();
    if actor == 0 {
        return;
    }
    let mut blend = if strength < 0.0 { 0.0 } else { strength };
    if blend > 1.0 {
        blend = 1.0;
    }
    if e.global::<u8>(VANITY_ACTIVE) != 0 {
        e.inline_helper()
            .call(0x0095_00a0, &engine_core::args![this]);
        let hide = u8::from(!e.get(this, PlayerCharacter::b3rdPerson));
        typed_call!(
            crate::ai::FAMILY,
            0x0095_1a10,
            crate::ai::player_character_p2::fn_00951a10(
                e,
                crate::word_as(this),
                crate::word_as(hide)
            )
        );
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    let mut interior = false;
    if cell != 0 {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        interior = typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool();
    }
    if interior {
        let actor_cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let player_cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        if actor_cell != player_cell {
            return;
        }
    } else {
        let actor_world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        let player_world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .u32();
        if actor_world != player_world {
            return;
        }
    }
    e.with_stack(0x50, |e, frame| {
        // The frame: the vector from the head to the camera, the head
        // position, the head's bound, a zero point and two results.
        let delta = frame.addr();
        let head_position = frame.addr() + 0x0c;
        let bound = frame.addr() + 0x18;
        let zero_point = frame.addr() + 0x28;
        let angle_vector_a = frame.addr() + 0x34;
        let angle_vector_b = frame.addr() + 0x40;
        let camera_node = e.global::<u32>(NODE_CAMERA_1ST_SLOT);
        let camera_position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(camera_node))
        )
        .into_ret()
        .u32();
        for i in 0..3 {
            let word = e.mem.u32(camera_position + i * 4);
            e.mem.set_u32(delta + i * 4, word);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, head_position));
        let mut has_face_animation = false;
        let mut head_found = true;
        let target = if typed_call!(
            crate::forms::FAMILY,
            0x0057_4900,
            crate::forms::unplaced_a_005::inventory::ref_byte_at_81(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            let base = typed_call!(
                crate::forms::FAMILY,
                0x005e_3fa0,
                crate::forms::run_005e::explosion_id(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            e.vcall(base, 0x1d0, &args![]).u32()
        } else {
            e.vcall(actor, 0x1d0, &args![]).u32()
        };
        if target != 0 {
            let head = e.vcall(actor, 0x1b0, &args![0u32]).u32();
            let mut found = 0;
            if head == 0 {
                let head_name = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_30f0,
                    crate::ai::actor_p3::fn_008a30f0(e)
                )
                .into_ret()
                .u32();
                let looked_up = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_de00,
                    crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                        e,
                        crate::word_as(target),
                        crate::word_as(head_name)
                    )
                )
                .addr();
                found = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3270,
                    crate::dispatch::scene::cast_if(
                        e,
                        crate::word_as(0x011f_4428u32),
                        crate::word_as(looked_up)
                    )
                )
                .into_ret()
                .u32();
            }
            let speaker_name = {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(4u32))
                )
                .into_ret()
                .u32();
                if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_8170,
                        crate::cell_refs::methods::fixed_string_construct(
                            e,
                            crate::word_as(block),
                            crate::word_as(SPEAKER_NODE_NAME)
                        )
                    )
                    .addr()
                }
            };
            if found == 0 {
                let name = speaker_name;
                let looked_up = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_de00,
                    crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                        e,
                        crate::word_as(target),
                        crate::word_as(name)
                    )
                )
                .addr();
                found = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3270,
                    crate::dispatch::scene::cast_if(
                        e,
                        crate::word_as(0x011f_4428u32),
                        crate::word_as(looked_up)
                    )
                )
                .into_ret()
                .u32();
            }
            if head == 0 && found == 0 {
                if e.global::<u32>(FOCUS_LAST_WARNED_ACTOR) != actor {
                    let model = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_15d0,
                        crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .u32();
                    e.call(LOG_MESSAGE, &args![FORMAT_FOCUS_WITHOUT_HEAD, model]);
                }
                e.set_global(FOCUS_LAST_WARNED_ACTOR, actor);
                head_found = false;
            } else {
                if head != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0045_6610,
                        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(head))
                    )
                    .into_ret()
                    .bool()
                {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0045_0f90,
                        crate::scene::trees::set_app_culled(
                            e,
                            crate::word_as(head),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0043_d410,
                        crate::game_update::frame::update_data_new(
                            e,
                            crate::word_as(zero_point),
                            crate::word_as(0u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_9c60,
                        crate::scene::walk::update(
                            e,
                            crate::word_as(head),
                            crate::word_as(zero_point)
                        )
                    );
                    e.vcall(head, 0xbc, &args![]);
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0045_0f90,
                        crate::scene::trees::set_app_culled(
                            e,
                            crate::word_as(head),
                            crate::word_as(1u32)
                        )
                    );
                }
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_40d0,
                    crate::havok::collision_listener::construct_record(e, crate::word_as(bound))
                );
                if head != 0 {
                    let world_bound =
                        typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, head));
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_5250,
                        crate::cell_refs::reference_queries::bgsprimitive_initialize_offset(
                            e,
                            crate::word_as(bound),
                            crate::word_as(world_bound)
                        )
                    );
                } else {
                    let position = typed_call!(
                        crate::draw::FAMILY,
                        0x0045_bb80,
                        crate::draw::packet::world_translate(e, crate::word_as(found))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0098_ddd0,
                        crate::ai::combat_behavior::combatgroup_initialize(
                            e,
                            crate::word_as(bound),
                            crate::word_as(position)
                        )
                    );
                    let radius = e.global::<u32>(FOCUS_BOUND_RADIUS);
                    typed_call!(
                        crate::sky::FAMILY,
                        0x0063_f790,
                        crate::sky::runs::store_float_at_0c(
                            e,
                            crate::word_as(bound),
                            crate::word_as(radius)
                        )
                    );
                }
                let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
                for i in 0..3 {
                    let word = e.mem.u32(center + i * 4);
                    e.mem.set_u32(head_position + i * 4, word);
                }
                let height = setting_float(e, HEAD_HEIGHT_SETTING);
                let z = e.mem.f32(head_position + 8);
                e.mem
                    .set_f32(head_position + 8, (f64::from(z) + f64::from(height)) as f32);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_78c0,
                    crate::cell_refs::tes::fn_004578c0(
                        e,
                        crate::word_as(delta),
                        crate::word_as(head_position)
                    )
                );
                let owner = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_c670,
                    crate::game_update::readers::world_root(e)
                )
                .into_ret()
                .u32();
                let animation_data = typed_call!(
                    crate::multibound::FAMILY,
                    0x0066_29f0,
                    crate::multibound::getters::multibound_of(e, crate::word_as(owner))
                )
                .into_ret()
                .u32();
                if animation_data != 0 {
                    has_face_animation = true;
                    let previous = e.global::<f32>(FOCUS_BLEND);
                    focus_ease_view(e, this, bound, delta, previous);
                }
            }
            if skip_turn == 0 && head_found {
                let previous = e.global::<f32>(FOCUS_BLEND);
                focus_turn(e, this, delta, angle_vector_a, angle_vector_b, previous);
            }
            if !has_face_animation {
                let distance = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(delta))
                )
                .into_ret()
                .f64();
                let scaled = ((x87_step(distance) - e.global::<f64>(FOCUS_DISTANCE_BASE))
                    / e.global::<f64>(HUNDRED)
                    * e.global::<f64>(FOCUS_DISTANCE_SCALE))
                .value();
                let whole = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, scaled)
                )
                .into_ret()
                .i32();
                typed_call!(
                    crate::ai::FAMILY,
                    0x0095_0610,
                    crate::ai::lifecycle::playercharacter_update_f_fov(
                        e,
                        crate::word_as(this),
                        crate::word_as((whole + 0xf) as f32)
                    )
                );
            }
        }
        e.set_global(FOCUS_BLEND, blend);
    });
}

/// The frame time: `0084d030` reads the float at `+0xc` of the timer object
/// `011f6394` (the game also pushes a `1.0`, which it ignores).
fn focus_frame_time(e: &mut Engine) -> f64 {
    typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TIMER_SOURCE_011F6394))
    )
    .into_ret()
    .f64()
}

/// A float setting (`00403e20` gives the address of its value).
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.f32(at)
}

/// The step `min(frame_time / ((1 - blend) * setting), 1)` of `FocusOnActor`
/// (`0040ebd0` is `min`; its second word is the `1.0` the game pushed for
/// the frame-time getter, which ignores it).
fn focus_step(e: &mut Engine, blend: f32) -> f64 {
    let frame_time = focus_frame_time(e);
    let smoothing = setting_float(e, FOCUS_SMOOTHING_SETTING);
    let ratio = (x87_step(frame_time)
        / ((x87_step(1.0) - f64::from(blend)) * f64::from(smoothing)))
    .single();
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(ratio), crate::word_as(1.0f32))
    )
    .into_ret()
    .f64()
}

/// The part of `FocusOnActor` that eases the view offsets `+0x670` and
/// `+0x674` towards the angle limit derived from the head's bound.
fn focus_ease_view(e: &mut Engine, this: Ptr<PlayerCharacter>, bound: u32, delta: u32, blend: f32) {
    let player = this.addr();
    if blend == 0.0 {
        let radius = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(bound))
        )
        .into_ret()
        .f64();
        let factor = setting_float(e, HEAD_DISTANCE_FACTOR_SETTING);
        let product = (x87_step(f64::from(factor)) * radius).value();
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(delta))
        )
        .into_ret()
        .f64();
        let ratio = (product / distance) as f32;
        e.set_global(FOCUS_RATIO, ratio);
        let angle = typed_call!(
            crate::dispatch::FAMILY,
            0x005d_c330,
            crate::dispatch::forward::tesscriptfunctions_forward_4(e, crate::word_as(ratio))
        )
        .into_ret()
        .f64();
        let limit = (x87_step(angle) * e.global::<f64>(HUNDRED)).single();
        e.set_global(FOCUS_ANGLE_LIMIT, limit);
        let maximum = setting_float(e, FOCUS_MAXIMUM_SETTING);
        if limit > maximum {
            e.set_global(FOCUS_ANGLE_LIMIT, maximum);
        }
    }
    let limit = e.global::<f32>(FOCUS_ANGLE_LIMIT);
    let first = e.mem.f32(player + 0x670);
    let second = e.mem.f32(player + 0x674);
    let first_diff = (f64::from(limit) - f64::from(first)) as f32;
    let second_diff = (f64::from(limit) - f64::from(second)) as f32;
    let step = focus_step(e, blend);
    let first_new = step * f64::from(first_diff) + f64::from(e.mem.f32(player + 0x670));
    e.mem.set_f32(player + 0x670, first_new as f32);
    let step = focus_step(e, blend);
    let second_new = step * f64::from(second_diff) + f64::from(e.mem.f32(player + 0x674));
    e.mem.set_f32(player + 0x674, second_new as f32);
}

/// Wraps an angle into `-pi..=pi` with the exe's constants (`0101ff40`,
/// `0101ff48`, `0101ff58`), storing as `float` after every step.
fn focus_wrap_angle(e: &mut Engine, mut angle: f32) -> f32 {
    let pi = e.global::<f64>(PI_DOUBLE);
    let two_pi = e.global::<f64>(TWO_PI_DOUBLE);
    let minus_pi = e.global::<f64>(MINUS_PI_DOUBLE);
    while f64::from(angle) > pi {
        angle = (f64::from(angle) - two_pi) as f32;
    }
    while f64::from(angle) < minus_pi {
        angle = (f64::from(angle) + two_pi) as f32;
    }
    angle
}

/// The turn by `turn` radians: `step * turn` below full blend, otherwise
/// `frame_time * (turn * rate)`.
fn focus_turn_amount(e: &mut Engine, blend: f32, turn: f32) -> f64 {
    if blend < 1.0 {
        focus_step(e, blend) * f64::from(turn)
    } else {
        let rate = setting_float(e, FOCUS_RATE_SETTING);
        let scaled = f64::from(turn) * f64::from(rate);
        focus_frame_time(e) * scaled
    }
}

/// The turning half of `FocusOnActor`: the pitch step, the yaw step, then the
/// first-person camera refresh.
fn focus_turn(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    delta: u32,
    angle_vector_a: u32,
    angle_vector_b: u32,
    blend: f32,
) {
    let player = this.addr();
    let degrees = e.global::<f64>(DEGREES_TO_RADIANS);
    let look_rate = (f64::from(e.mem.f32(player + 0x674))
        / f64::from(setting_float(e, FOCUS_MAXIMUM_SETTING))) as f32;
    // Pitch.
    let distance = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(delta))
    )
    .into_ret()
    .f64();
    let sine = (x87_step(f64::from(e.mem.f32(delta + 8))) / distance).single();
    let wanted_pitch = typed_call!(
        crate::scene::FAMILY,
        0x004b_5510,
        crate::scene::unplaced_a_004::asinf_outer(e, crate::word_as(sine))
    )
    .into_ret()
    .f64() as f32;
    let looking = typed_call!(
        crate::ai::FAMILY,
        0x0093_1d70,
        crate::ai::movement::looking(e, crate::word_as(player))
    )
    .into_ret()
    .f64();
    let turn = (x87_step(f64::from(wanted_pitch)) - looking).single();
    let size = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(turn))
    )
    .into_ret()
    .f64();
    let threshold = (x87_step(f64::from(setting_float(e, PITCH_START_SETTING)))
        * degrees
        * f64::from(look_rate))
    .value();
    if threshold < size {
        e.set_global(FOCUS_PITCH_TURNING, 1u8);
    }
    if blend < 1.0 {
        e.set_global(FOCUS_PITCH_TURNING, 1u8);
    }
    if e.global::<u8>(FOCUS_PITCH_TURNING) != 0 {
        let amount = focus_turn_amount(e, blend, turn) as f32;
        typed_call!(
            crate::ai::FAMILY,
            0x0093_1e50,
            crate::ai::mobile_object::look_by(e, crate::word_as(player), crate::word_as(amount))
        );
        let size = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(turn))
        )
        .into_ret()
        .f64();
        let threshold = (x87_step(f64::from(setting_float(e, PITCH_STOP_SETTING)))
            * degrees
            * f64::from(look_rate))
        .value();
        if threshold > size {
            e.set_global(FOCUS_PITCH_TURNING, 0u8);
        }
    }
    // Yaw.
    let vector = typed_call!(
        crate::pathing::FAMILY,
        0x004a_0bd0,
        crate::pathing::point::negated(e, crate::word_as(delta), crate::word_as(angle_vector_a))
    )
    .addr();
    let z_angle = typed_call!(
        crate::forms::FAMILY,
        0x004b_13c0,
        crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(vector))
    )
    .into_ret()
    .f64();
    let heading = e.vcall(player, 0x2bc, &args![0u32]).f64();
    let mut turn = focus_wrap_angle(e, (x87_step(z_angle) - heading).single());
    let size = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(turn))
    )
    .into_ret()
    .f64();
    let threshold =
        (x87_step(f64::from(setting_float(e, YAW_START_SETTING))) * degrees * f64::from(look_rate))
            .value();
    if threshold < size {
        e.set_global(FOCUS_YAW_TURNING, 1u8);
    }
    if blend < 1.0 {
        e.set_global(FOCUS_YAW_TURNING, 1u8);
    }
    if e.global::<u8>(FOCUS_YAW_TURNING) != 0 {
        if e.vcall(player, 0x214, &args![]).u32() == 0 {
            let amount = focus_turn_amount(e, blend, turn) as f32;
            typed_call!(
                crate::ai::FAMILY,
                0x0093_1d30,
                crate::ai::mobile_object::turn_by(
                    e,
                    crate::word_as(player),
                    crate::word_as(amount)
                )
            );
        } else {
            let vector = typed_call!(
                crate::pathing::FAMILY,
                0x004a_0bd0,
                crate::pathing::point::negated(
                    e,
                    crate::word_as(delta),
                    crate::word_as(angle_vector_b)
                )
            )
            .addr();
            let z_angle = typed_call!(
                crate::forms::FAMILY,
                0x004b_13c0,
                crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(vector))
            )
            .into_ret()
            .f64();
            let heading = typed_call!(
                crate::ai::FAMILY,
                0x008b_d7b0,
                crate::ai::movement::heading(e, crate::word_as(player), crate::word_as(0u32))
            )
            .into_ret()
            .f64();
            let current = e.mem.f32(player + 0x6e4);
            turn = focus_wrap_angle(
                e,
                ((x87_step(z_angle) - heading) - f64::from(current)).single(),
            );
            let amount = focus_turn_amount(e, blend, turn);
            let updated = amount + f64::from(e.mem.f32(player + 0x6e4));
            e.mem.set_f32(player + 0x6e4, updated as f32);
        }
        let size = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(turn))
        )
        .into_ret()
        .f64();
        let threshold = (x87_step(f64::from(setting_float(e, YAW_STOP_SETTING)))
            * degrees
            * f64::from(look_rate))
        .value();
        if threshold > size {
            e.set_global(FOCUS_YAW_TURNING, 0u8);
        }
    }
    // The camera refresh.
    let heading = e.vcall(player, 0x2bc, &args![0u32]).f64();
    e.set_global(FOCUS_SAVED_HEADING, heading as f32);
    let looking = typed_call!(
        crate::ai::FAMILY,
        0x0093_1d70,
        crate::ai::movement::looking(e, crate::word_as(player))
    )
    .into_ret()
    .f64();
    e.set_global(FOCUS_SAVED_LOOKING, looking as f32);
    typed_call!(
        crate::game_update::FAMILY,
        0x0095_0110,
        crate::game_update::player_steps::set_first_person(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );
    e.inline_helper().call(0x0095_0290, &args![this]);
    typed_call!(
        crate::game_update::FAMILY,
        0x0095_03d0,
        crate::game_update::player_steps::update_temp_third_person(e, crate::word_as(this))
    );
    let camera = e.mem.u32(player + 0x190);
    typed_call!(
        crate::ai::FAMILY,
        0x009e_a3b0,
        crate::ai::methods::playermover_clear_move_mode_2(
            e,
            crate::word_as(camera),
            crate::word_as(0x3fu32)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_6210,
        crate::havok::methods::bhk_world_reset_step_accumulators(e)
    );
    e.mem.set_u8(player + 0x64a, 1);
    e.vcall(player, 0x1e0, &args![]);
    typed_call!(
        crate::ai::FAMILY,
        0x0089_5110,
        crate::ai::actor_p3::actor_pick_animations(
            e,
            crate::word_as(player),
            crate::word_as(1.0f32),
            crate::word_as(1.0f32)
        )
    );
    let animation = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x0088_85e0,
        crate::game_update::player_steps::update_animation_movement(
            e,
            crate::word_as(player),
            crate::word_as(animation),
            crate::word_as(0.0f32)
        )
    );
    e.mem.set_u8(player + 0x64a, 0);
    let frame_time = focus_frame_time(e) as f32;
    typed_call!(
        crate::ai::FAMILY,
        0x008d_3550,
        crate::ai::character::update(e, crate::word_as(player), crate::word_as(frame_time))
    );
    let frame_time = focus_frame_time(e) as f32;
    let first_person = u8::from(e.mem.u8(player + 0x64a) == 0);
    let animation = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(first_person))
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x0088_85e0,
        crate::game_update::player_steps::update_animation_movement(
            e,
            crate::word_as(player),
            crate::word_as(animation),
            crate::word_as(frame_time)
        )
    );
}

// Typed from 00953ff0
/// The player takes `count` of the reference `item` (pick-up). The base
/// object (`007af430`) of form type `0x28` must pass `0047bcf0`, one of type
/// `0x29` must pass `004c94d0`, other types go on. Then: `008aded0(base, 1,
/// 0)`, `00c6a270(item's slot 0x1d0, 1, 1, 0)`; every actor of the
/// `ProcessLists` list `0096f450(form id, player)` is told with `00881620`
/// (the player when its `00881650` is the item, else null) and the list is
/// freed; unless a menu is visible (`00702680(0x3f1, 0)`, `00705020`,
/// `00705000`) the ownership is handled (stealing raises the alarm through
/// `008bfa40`, then the owner is set from or removed from the extra data);
/// a form of type `0x28` that is the process's current item (slot `0x14c`)
/// adds `count` to the count of the item in slot `0x148` and `0x14c`;
/// `00574b30` does the transfer; the weapon's ammo regeneration may start the
/// reload (slot `0x3ec`); a reference that was fully taken is destroyed
/// through its slot `0x10`.
pub fn fn_00953ff0(e: &mut Engine, this: Ptr<PlayerCharacter>, item: u32, count: u32, flag: u8) {
    let player = this.addr();
    let mut flag = flag;
    let mut touched_item = false;
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )
    .into_ret()
    .u32();
    // JIP LN NVSE's G75 at `0x0095400F` (`HotkeyFixPlayerActivateHook`; group GH1's row and
    // handler, a fix row): after the type read, the seam with the picked-up reference (JIP's
    // `ClearExtraHotkeyIfUsed` takes its extra list, `+0x44`); its answer is not used. One
    // load while the row is off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0095_400f, &[item]);
    }
    if kind == 0x28 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_bcf0,
            crate::forms::fields::test_bit_7_at_100(e, crate::word_as(base))
        )
        .into_ret()
        .bool()
        {
            return;
        }
    } else if kind == 0x29 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
        if !typed_call!(
            crate::forms::FAMILY,
            0x004c_94d0,
            crate::forms::fields::inventorychanges_test_bit_1_at_ac(e, crate::word_as(base))
        )
        .into_ret()
        .bool()
        {
            return;
        }
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
    typed_call!(
        crate::ai::FAMILY,
        0x008a_ded0,
        crate::ai::actor_melee::play_pickup_sound(
            e,
            crate::word_as(this),
            crate::word_as(base),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    let slot = e.vcall(item, 0x1d0, &args![]).u32();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a270,
        crate::havok::display_streams::bhk_world_activate(
            e,
            crate::word_as(slot),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    let form_id = form_id_of(e, item);
    let list = typed_call!(
        crate::ai::FAMILY,
        0x0096_f450,
        crate::ai::process_lists::collect_actors_for(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(form_id),
            crate::word_as(player)
        )
    )
    .into_ret()
    .u32();
    let mut node = list;
    while node != 0 {
        let item_slot = list_item_slot(e, node);
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = list_item_slot(e, node);
        let actor = e.mem.u32(item_slot);
        if actor != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0088_1650,
                crate::ai::actor_core_packages::current_package_target(e, crate::word_as(actor))
            )
            .into_ret()
            .u32()
                == item
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0088_1620,
                crate::ai::actor_core_packages::set_current_target(
                    e,
                    crate::word_as(actor),
                    crate::word_as(player)
                )
            );
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0088_1620,
                crate::ai::actor_core_packages::set_current_target(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0u32)
                )
            );
        }
        node = list_next(e, node);
    }
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32))
        );
    }
    let file = typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(item), crate::word_as(0xffff_ffffu32))
    )
    .into_ret()
    .u32();
    if !e.call(0x0070_2680, &args![0x3f1u32, 0u32]).bool()
        && !e.call(0x0070_5020, &args![]).bool()
        && !e.call(0x0070_5000, &args![]).bool()
    {
        let owner = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        let mut keep_ownership = false;
        if owner != 0
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_85e0,
                crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                    e,
                    crate::word_as(item),
                    crate::word_as(player),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool()
        {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            )
            .into_ret()
            .u32()
                != 0x33
            {
                let thief = typed_call!(
                    crate::ai::FAMILY,
                    0x0097_3ab0,
                    crate::ai::process_lists::owner_actor_of(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(item)
                    )
                )
                .into_ret()
                .u32();
                e.set_global(STEAL_ACTOR, thief);
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0046_0250,
                    crate::forms::fields::tesdatahandler_test_bit_0_at_8(e, crate::word_as(item))
                )
                .into_ret()
                .bool()
                    || file != 0
                    || typed_call!(
                        crate::game_update::FAMILY,
                        0x0057_2d30,
                        crate::game_update::script_blocks::has_action(
                            e,
                            crate::word_as(item),
                            crate::word_as(2u32)
                        )
                    )
                    .into_ret()
                    .bool()
                {
                    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008b_fa40,
                        crate::ai::actor_p7::steal_alarm(
                            e,
                            crate::word_as(this),
                            crate::word_as(item),
                            crate::word_as(base),
                            crate::word_as(count),
                            crate::word_as(0u32),
                            crate::word_as(owner)
                        )
                    );
                } else if thief != 0 {
                    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008b_fa40,
                        crate::ai::actor_p7::steal_alarm(
                            e,
                            crate::word_as(this),
                            crate::word_as(thief),
                            crate::word_as(base),
                            crate::word_as(count),
                            crate::word_as(0u32),
                            crate::word_as(owner)
                        )
                    );
                }
                let evil = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_8790,
                    crate::cell_refs::reference_updates::tes_object_refr_is_owner_evil(
                        e,
                        crate::word_as(item),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .bool();
                let extra = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(item)
                    )
                )
                .into_ret()
                .u32();
                if !evil {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_9700,
                        crate::extra_data::access::set_ownership(
                            e,
                            crate::word_as(extra),
                            crate::word_as(owner)
                        )
                    );
                } else {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_aed0,
                        crate::extra_data::setters::remove_ownership(e, crate::word_as(extra))
                    );
                }
                keep_ownership = true;
            }
        }
        if !keep_ownership {
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(item)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_aed0,
                crate::extra_data::setters::remove_ownership(e, crate::word_as(extra))
            );
        }
    } else {
        // A menu is visible: nothing about ownership is touched.
    }
    let process = process_of(e, this);
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )
    .into_ret()
    .u32();
    if kind == 0x28 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
        if typed_call!(
            crate::forms::FAMILY,
            0x004c_0bf0,
            crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(base))
        )
        .into_ret()
        .bool()
            && e.vcall(process, 0x14c, &args![]).u32() != 0
        {
            let current = e.vcall(process, 0x14c, &args![]).u32();
            if base == typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, current)) {
                if e.vcall(process, 0x148, &args![]).u32() != 0 {
                    let entry = e.vcall(process, 0x148, &args![]).u32();
                    let total = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                        .wrapping_add(count);
                    let entry = e.vcall(process, 0x148, &args![]).u32();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x006e_cd40,
                        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(entry),
                            crate::word_as(total)
                        )
                    );
                }
                if e.vcall(process, 0x14c, &args![]).u32() != 0 {
                    let entry = e.vcall(process, 0x14c, &args![]).u32();
                    let total = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                        .wrapping_add(count);
                    let entry = e.vcall(process, 0x14c, &args![]).u32();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x006e_cd40,
                        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(entry),
                            crate::word_as(total)
                        )
                    );
                }
                touched_item = true;
            }
        }
    } else if kind == 0x29 {
        flag = 0;
    }
    let mut taken_whole = false;
    if typed_call!(
        crate::forms::FAMILY,
        0x0046_0250,
        crate::forms::fields::tesdatahandler_test_bit_0_at_8(e, crate::word_as(item))
    )
    .into_ret()
    .bool()
        || file != 0
    {
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2230,
            crate::refr_3d::queries::tes_object_refr_mark_as_picked_up(e, crate::word_as(item))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0057_4b30,
            crate::forms::unplaced_a_005::inventory::ref_pick_up_item(
                e,
                crate::word_as(this),
                crate::word_as(item),
                crate::word_as(count),
                crate::word_as(u32::from(flag)),
                crate::word_as(u32::from(touched_item))
            )
        );
    } else if typed_call!(
        crate::game_update::FAMILY,
        0x0057_2d30,
        crate::game_update::script_blocks::has_action(
            e,
            crate::word_as(item),
            crate::word_as(2u32)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2230,
            crate::refr_3d::queries::tes_object_refr_mark_as_picked_up(e, crate::word_as(item))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0057_4b30,
            crate::forms::unplaced_a_005::inventory::ref_pick_up_item(
                e,
                crate::word_as(this),
                crate::word_as(item),
                crate::word_as(count),
                crate::word_as(0u32),
                crate::word_as(u32::from(touched_item))
            )
        );
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0057_4b30,
            crate::forms::unplaced_a_005::inventory::ref_pick_up_item(
                e,
                crate::word_as(this),
                crate::word_as(item),
                crate::word_as(count),
                crate::word_as(0u32),
                crate::word_as(u32::from(touched_item))
            )
        );
        taken_whole = true;
    }
    let mut skip = false;
    if e.vcall(process, 0x14c, &args![]).u32() != 0 {
        let entry = e.vcall(process, 0x14c, &args![]).u32();
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry)) != 0 {
            skip = true;
        }
    }
    if !skip && e.vcall(process, 0x148, &args![]).u32() != 0 && item != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
        let player_pointer = e.global::<u32>(PLAYER_POINTER);
        let entry = e.vcall(process, 0x148, &args![]).u32();
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let ammo = e.call(0x0052_5980, &args![form, player_pointer]).u32();
        if base == ammo {
            let entry = e.vcall(process, 0x148, &args![]).u32();
            let modded = e.call(0x004b_da70, &args![entry, 6u32]).u8();
            let entry = e.vcall(process, 0x148, &args![]).u32();
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let regeneration = typed_call!(
                crate::interface::FAMILY,
                0x0070_9430,
                crate::interface::control::tes_object_weap_get_ammo_regen_rate(
                    e,
                    crate::word_as(form),
                    crate::word_as(u32::from(modded))
                )
            )
            .into_ret()
            .f64();
            if regeneration <= 0.0 {
                let entry = e.vcall(process, 0x148, &args![]).u32();
                let modded = e.call(0x004b_da70, &args![entry, 2u32]).u8();
                let drawn = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_16d0,
                    crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(this))
                )
                .into_ret()
                .bool();
                let mode = if drawn { 2u32 } else { 0 };
                let entry = e.vcall(process, 0x148, &args![]).u32();
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                e.vcall(player, 0x3ec, &args![form, mode, u32::from(modded), 0u32]);
            }
        }
    }
    if taken_whole && item != 0 {
        e.vcall(item, 0x10, &args![1u32]);
    }
}

// Typed from 00954610
/// Drops `count` of `item` (a base form) from the player: quits VATS
/// playback (`009c8950(011f2250, 0, 0)`), then, when `007043c0` says so and
/// the player has a parent cell, lets slot `0x17c` do the whole drop at the
/// position `00551110(cell)` or `00551180(cell, player)` gives (returning 0);
/// otherwise, for ammunition (type `0x29`) that is the current ammo of the
/// weapon `008a1710` returns, empties the ammo count and hides the two
/// `##NifRound` nodes of the first-person biped. The remembered item
/// (`+0x1f0`) is forgotten when it is the dropped one and worn (`00418ab0`).
/// The reference slot `0x17c` creates (the base form only when slot `0xe4`
/// of `item` says so) is placed at the physics body (`1d0`) or put on the
/// player's pending list (`+0x84c`) and flagged (`00954910`, `00564d20`);
/// `008aded0(base, 0, 0)` closes it. Returns the reference.
pub fn fn_00954610(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    item: u32,
    extra: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
) -> u32 {
    let player = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x009c_8950,
        crate::ai::vats::vats_quit_vats_playback(
            e,
            crate::word_as(OBJECT_011F2250),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    let mut skip_ammo = false;
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_43c0,
        crate::interface::interface_ranges::fn_007043c0(e)
    )
    .into_ret()
    .bool()
        && cell != 0
    {
        let mut position = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_1110,
            crate::cell_refs::cell_walks::first_marker_reference(e, crate::word_as(cell))
        )
        .into_ret()
        .u32();
        if position == 0 {
            position = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_1180,
                crate::cell_refs::cell_walks::new_marker_reference(
                    e,
                    crate::word_as(cell),
                    crate::word_as(player)
                )
            )
            .into_ret()
            .u32();
        }
        if position != 0 {
            e.vcall(
                player,
                0x17c,
                &args![item, extra, third, 0u32, 0u32, position, 0u32, 0u32, 1u32, 0u32],
            );
            return 0;
        }
        skip_ammo = true;
    }
    if !skip_ammo
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(item))
        )
        .into_ret()
        .u32()
            == 0x29
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_1710,
            crate::ai::actor_update::current_weapon(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
    {
        let weapon = typed_call!(
            crate::ai::FAMILY,
            0x008a_1710,
            crate::ai::actor_update::current_weapon(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let player_pointer = e.global::<u32>(PLAYER_POINTER);
        if e.call(0x0052_5980, &args![weapon, player_pointer]).u32() == item {
            let process = process_of(e, this);
            let entry = e.vcall(process, 0x14c, &args![]).u32();
            typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(entry),
                    crate::word_as(0u32)
                )
            );
            for person in [0u32, 0u32] {
                let biped = typed_call!(
                    crate::ai::FAMILY,
                    0x0095_0bb0,
                    crate::ai::actor_update::player_3d(
                        e,
                        crate::word_as(this),
                        crate::word_as(person)
                    )
                )
                .into_ret()
                .u32();
                let node = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_ae30,
                    crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                        e,
                        crate::word_as(biped),
                        crate::word_as(ROUND_NODE_NAME)
                    )
                )
                .addr();
                if node != 0 {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0045_0f90,
                        crate::scene::trees::set_app_culled(
                            e,
                            crate::word_as(node),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
        }
    }
    let remembered = e.mem.u32(player + 0x1f0);
    if remembered != 0
        && item == remembered
        && extra != 0
        && typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8ab0,
            crate::extra_data::access::worn(e, crate::word_as(extra), crate::word_as(0u32))
        )
        .into_ret()
        .bool()
    {
        e.mem.set_u32(player + 0x1f0, 0);
    }
    let selected = if e.vcall(item, 0xe4, &args![]).bool() {
        item
    } else {
        0
    };
    let reference = e
        .vcall(
            player,
            0x17c,
            &args![selected, extra, third, 0u32, 1u32, 0u32, fourth, fifth, 1u32, 0u32],
        )
        .u32();
    if reference != 0 {
        let body = e.vcall(reference, 0x1d0, &args![]).u32();
        if body != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_a040,
                crate::havok::display_streams::set_request_byte(
                    e,
                    crate::word_as(body),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(1u32)
                )
            );
            // The exe's frame (`SUB ESP,0x40` under `EBP`): the difference at `EBP-0x3c` (+4), the
            // zero point at `EBP-0x30` (+0x10), the position at `EBP-0x24` (+0x1c).
            e.with_stack(0x40, |e, frame| {
                let scratch = frame.addr() + 4;
                let zero_point = frame.addr() + 0x10;
                let position = frame.addr() + 0x1c;
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(zero_point),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(body), crate::word_as(zero_point))
                );
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a040,
                    crate::havok::display_streams::set_request_byte(
                        e,
                        crate::word_as(body),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(1u32)
                    )
                );
                let source = e.vcall(reference, 0x1f4, &args![]).u32();
                for i in 0..3 {
                    let word = e.mem.u32(source + i * 4);
                    e.mem.set_u32(position + i * 4, word);
                }
                let world_bound =
                    typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, body));
                let center =
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, world_bound));
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(position),
                        crate::word_as(scratch),
                        crate::word_as(center)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(
                        e,
                        crate::word_as(position),
                        crate::word_as(scratch)
                    )
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(body),
                        crate::word_as(position)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5830,
                    crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                        e,
                        crate::word_as(reference),
                        crate::word_as(position)
                    )
                );
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_bd00,
                    crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
                        e,
                        crate::word_as(body),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a270,
                    crate::havok::display_streams::bhk_world_activate(
                        e,
                        crate::word_as(body),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
            });
        } else {
            // The same frame: the reference word at `EBP-0x8` (+0x38).
            e.with_stack(0x40, |e, frame| {
                let word = frame.addr() + 0x38;
                e.mem.set_u32(word, reference);
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(player + 0x84c),
                        crate::word_as(word)
                    )
                );
            });
            typed_call!(
                crate::game_update::FAMILY,
                0x0095_4910,
                crate::game_update::player_steps::set_flag_400000(
                    e,
                    crate::word_as(reference),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4d20,
                crate::cell_refs::refr_lifecycle::set_form_flag_100000(
                    e,
                    crate::word_as(reference),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008a_ded0,
            crate::ai::actor_melee::play_pickup_sound(
                e,
                crate::word_as(this),
                crate::word_as(selected),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    reference
}

// Typed from 00954a70
/// Whether the player is the reason `actor` stands in its current package
/// (`mode` selects the check; see the two branches). False first when slot
/// `0x22c(0)`, `00440da0`, slot `0x234` or `00437bf0` say so. Tells the
/// process's holder (`008d8520`) about the actor (slot `0x24(actor, 1)`).
/// `this` is not used.
pub fn fn_00954a70(e: &mut Engine, _this: Ptr, actor: u32, mode: u8) -> u8 {
    let player_pointer = e.global::<u32>(PLAYER_POINTER);
    if e.vcall(actor, 0x22c, &args![0u32]).bool()
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        || e.vcall(actor, 0x234, &args![]).bool()
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bf0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind_2(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .bool()
    {
        return 0;
    }
    let holder = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(holder, 0x24, &args![actor, 1u32]);
    let package = typed_call!(
        crate::ai::FAMILY,
        0x0088_1510,
        crate::ai::actor_core_packages::package_set_as_current(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let holder = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let acquire = holder + 4;
    if mode != 0 {
        let mut target = 0;
        if acquire != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquire)) != 0
        {
            target = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquire));
            if target == 0 {
                let package_target =
                    typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                let object = typed_call!(
                    crate::forms::FAMILY,
                    0x0068_0050,
                    crate::forms::package_target::targ_object(e, crate::word_as(package_target))
                )
                .into_ret()
                .u32();
                if object != 0 {
                    let player_base = typed_call!(
                        leaf::FAMILY,
                        0x007a_f430,
                        leaf::word_at_20(e, player_pointer)
                    );
                    if object == player_base {
                        target = player_pointer;
                    }
                }
            }
        }
        let location_is_player = package != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0067_6140,
                crate::forms::package_place::location_reference(
                    e,
                    crate::word_as(package),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32()
                == player_pointer;
        if !location_is_player {
            if target != player_pointer {
                let holder = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if e.vcall(holder, 0x128, &args![]).u32() != player_pointer {
                    return 0;
                }
            }
            if typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                == 9
            {
                return 0;
            }
        }
        if target == player_pointer {
            u8::from(
                !typed_call!(
                    crate::ai::FAMILY,
                    0x008a_6210,
                    crate::ai::actor_alert::is_waiting(e, crate::word_as(actor))
                )
                .into_ret()
                .bool(),
            )
        } else {
            1
        }
    } else {
        if package == 0 {
            return 0;
        }
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            != 1
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                != 7
        {
            return 0;
        }
        if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) == 0 {
            return 0;
        }
        let holder = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let acquire = holder + 4;
        let mut target = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquire));
        if target == 0 {
            let package_target =
                typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
            let object = typed_call!(
                crate::forms::FAMILY,
                0x0068_0050,
                crate::forms::package_target::targ_object(e, crate::word_as(package_target))
            )
            .into_ret()
            .u32();
            if object != 0 {
                let player_base = typed_call!(
                    leaf::FAMILY,
                    0x007a_f430,
                    leaf::word_at_20(e, player_pointer)
                );
                if object == player_base {
                    target = player_pointer;
                }
            }
        }
        if target == player_pointer {
            u8::from(
                !typed_call!(
                    crate::ai::FAMILY,
                    0x008a_6290,
                    crate::ai::actor_alert::package_flag_10000(e, crate::word_as(package))
                )
                .into_ret()
                .bool(),
            )
        } else {
            0
        }
    }
}

/// `GetSaveSize()` debug report of `fn_00954d40`: when the setting at
/// `011de4e8` is on, logs the size computed so far with the world space
/// record of the save-load object (form id, name through slot `0x130`, flags
/// at `+5`) or without it, and the source line.
fn save_size_report(e: &mut Engine, formats: (u32, u32), size: i32, line: u32) {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_SIZE_DEBUG_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(at) == 0 {
        return;
    }
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    let record = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(save_load))
    )
    .into_ret()
    .u32();
    if record != 0 {
        let form_id = e.mem.u32(record);
        let form_type = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        )
        .into_ret()
        .u32();
        let name = e.vcall(form_type, 0x130, &args![]).u32();
        let flags = e.mem.u32(record + 5);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words formats.0, size as u32, form_id, name, flags, line, SOURCE_FILE_NAME);
    } else {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words formats.1, size as u32, line, SOURCE_FILE_NAME);
    }
}

/// The save game version (`008df040` of the save-load object), a byte.
fn save_version(e: &mut Engine) -> u32 {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    u32::from(
        typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
        )
        .into_ret()
        .u8(),
    )
}

/// `total + amount`, wrapped to 16 bits as the game's `word` accumulator.
fn add16(total: u16, amount: u32) -> u16 {
    u32::from(total).wrapping_add(amount) as u16
}

// Typed from 00954d40
/// The number of bytes the player's save data takes for the save format
/// version, `flags` being the save flags (its bit `0x10000000` adds the
/// first-person animation's data, `0049aa20`). Every field of the format is
/// added with the version that introduced it (`008df040` of the save-load
/// object `011de45c`), the variable parts by their counts (`005ae380` of the
/// lists, `0084e3a0`, `008d32b0`, `00805a00`, `008d54e0`, `00609c70`,
/// `005f6ed0` and the length of the name `0055d520`). With the debug setting
/// `011de4e8` on, the sizes before and after the base part are logged
/// ("GetSaveSize(): ..."). The result is a 16-bit sum.
pub fn fn_00954d40(e: &mut Engine, this: Ptr<PlayerCharacter>, flags: u32) -> u16 {
    let player = this.addr();
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    let mut total: u16 = 0;
    if typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
    .into_ret()
    .bool()
    {
        total = add16(total, 4);
        total = add16(total, 2);
    }
    total = add16(total, 0x134);
    total = add16(total, 0x134);
    if save_version(e) >= 0x31 {
        total = add16(total, 0x134);
    }
    total = add16(total, 4);
    save_size_report(e, SAVE_SIZE_FORMATS, i32::from(total), 0x3248);
    let base = typed_call!(
        crate::ai::FAMILY,
        0x008d_32b0,
        crate::ai::character::forward_8a9020(e, crate::word_as(this), crate::word_as(flags))
    )
    .into_ret()
    .u16();
    total = add16(total, u32::from(base));
    let after_base = total;
    if typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
    .into_ret()
    .bool()
    {
        total = add16(total, 4);
        total = add16(total, 2);
    }
    if flags & 0x1000_0000 != 0 {
        let animation = e.mem.u32(player + 0x690);
        let size = typed_call!(
            crate::animation::FAMILY,
            0x0049_aa20,
            crate::animation::save_game::fn_0049aa20(
                e,
                crate::word_as(this),
                crate::word_as(animation)
            )
        )
        .into_ret()
        .u16();
        total = add16(total, u32::from(size));
    }
    // Fields present in every version, in the order of the format.
    for amount in [
        1u32, 1, 1, 1, 4, 4, 4, 4, 1, 1, 4, 4, 1, 4, 1, 4, 0xc, 4, 4, 4, 4, 1, 4, 1, 1, 4, 4, 1,
    ] {
        total = add16(total, amount);
    }
    if save_version(e) >= 0x28 && save_version(e) < 0x2d {
        total = add16(total, 0xc);
        total = add16(total, 0xc);
    }
    if save_version(e) >= 0x39 {
        total = add16(total, 0xac);
        total = add16(total, 0x14);
    }
    if save_version(e) >= 0x3f {
        total = add16(total, 1);
    }
    if save_version(e) >= 0x40 {
        total = add16(total, 4);
        total = add16(total, 4);
        total = add16(total, 4);
    }
    if save_version(e) >= 0x49 {
        total = add16(total, 4);
        total = add16(total, 1);
    }
    save_version(e);
    if save_version(e) >= 0x71 {
        total = add16(total, 1);
        total = add16(total, 1);
        total = add16(total, 4);
        total = add16(total, 4);
    }
    if save_version(e) >= 0x78 {
        total = add16(total, 1);
    }
    if save_version(e) >= 0x7a {
        total = add16(total, 4);
    }
    for _ in 0..10 {
        total = add16(total, 4);
    }
    if save_version(e) >= 0x28 && save_version(e) < 0x2d {
        total = add16(total, 4);
    }
    for (version, amount) in [
        (0x40u32, 4u32),
        (0x42, 4),
        (0x57, 4),
        (0x60, 4),
        (0x63, 2),
        (0x6c, 4),
    ] {
        if save_version(e) >= version {
            total = add16(total, amount);
        }
    }
    if save_version(e) >= 0x6f {
        total = add16(total, 2);
        let count = typed_call!(
            leaf::FAMILY,
            0x0084_e3a0,
            leaf::word_at_c(e, player + 0x854)
        );
        total = add16(total, count.wrapping_mul(5));
    }
    if save_version(e) >= 0x73 {
        total = add16(total, 2);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(0x011e_0ae8u32))
        )
        .into_ret()
        .u32();
        total = add16(total, count.wrapping_mul(4));
    }
    if save_version(e) >= 0x7a {
        total = add16(total, 2);
        let list = e.mem.u32(player + 0x610);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        total = add16(total, count.wrapping_mul(8));
    }
    if save_version(e) >= 0x7a {
        total = add16(total, 2);
        let list = e.mem.u32(player + 0x614);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        total = add16(total, count.wrapping_mul(4));
        total = add16(total, 2);
        let list = e.mem.u32(player + 0x618);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        total = add16(total, count.wrapping_mul(4));
        total = add16(total, 0x14);
    }
    let size = typed_call!(
        crate::magic::FAMILY,
        0x0080_5a00,
        crate::magic::active_effect::fn_00805a00(
            e,
            crate::word_as(e.mem.u32(player + 0x210)),
            crate::word_as(this)
        )
    )
    .into_ret()
    .u16();
    total = add16(total, u32::from(size));
    let size = typed_call!(
        crate::ai::FAMILY,
        0x008d_54e0,
        crate::ai::run_008d53f0::fn_008d54e0(
            e,
            crate::word_as(player + CHARACTER_PROGRESSION),
            crate::word_as(flags)
        )
    )
    .into_ret()
    .u16();
    total = add16(total, u32::from(size));
    total = add16(total, 4);
    total = add16(total, 2);
    let count = typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(player + 0x6a8))
    )
    .into_ret()
    .u32();
    total = add16(total, count.wrapping_mul(4));
    total = add16(total, 2);
    let count = typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(player + 0x6b0))
    )
    .into_ret()
    .u32();
    total = add16(total, count.wrapping_mul(6));
    let count = typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(player + 0x6bc))
    )
    .into_ret()
    .u32();
    total = add16(total, count.wrapping_mul(5));
    let extra = typed_call!(
        crate::magic::FAMILY,
        0x0040_8c30,
        crate::magic::effect_setting_collection::save_size(e)
    )
    .into_ret()
    .u32();
    total = add16(total, extra);
    let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0060_9c70,
        crate::forms::actor_inventory::legacy_face_data_size(
            e,
            crate::word_as(base_form),
            crate::word_as(this)
        )
    )
    .into_ret()
    .u16();
    total = add16(total, u32::from(size));
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let length = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(name))
    )
    .into_ret()
    .u32();
    let length_byte = length.wrapping_add(1) as u8;
    total = add16(total, u32::from(length_byte) + 1);
    if save_version(e) >= 0x2c {
        let base_object = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let fire_node = typed_call!(
            crate::ai::FAMILY,
            0x0050_2430,
            crate::ai::actor_step::fire_node(e, crate::word_as(base_object))
        )
        .into_ret()
        .u32();
        let at = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0a9cu32))
        )
        .into_ret()
        .u32();
        let wanted = e.mem.u32(at);
        let holder = e.global::<u32>(0x011c_3f2c);
        let matching = typed_call!(
            crate::forms::FAMILY,
            0x0046_15a0,
            crate::forms::components::tesdatahandler_query_class_type_descriptor(
                e,
                crate::word_as(holder),
                crate::word_as(wanted)
            )
        )
        .addr();
        total = add16(total, 4);
        if fire_node != 0 && fire_node == matching {
            let size = typed_call!(
                crate::forms::FAMILY,
                0x005f_6ed0,
                crate::forms::entry_conditions::query_string_text(e, crate::word_as(fire_node))
            )
            .into_ret()
            .u16();
            total = add16(total, u32::from(size));
        }
    }
    if save_version(e) >= 0x45 {
        total = add16(total, 4);
    }
    save_size_report(
        e,
        SAVE_SIZE_FORMATS,
        i32::from(total) - i32::from(after_base),
        0x3365,
    );
    total
}

/// `TESForm::SaveGameDataOLD` (`00484ce0`): writes `size` bytes at `ptr`.
fn save_data(e: &mut Engine, this: u32, ptr: u32, size: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(ptr),
            crate::word_as(size)
        )
    );
}

/// `TESForm::SaveNumericID` (`00484d20`): writes the form id at `ptr`.
fn save_numeric_id(e: &mut Engine, this: u32, ptr: u32, size: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4d20,
        crate::forms::tesform::save_numeric_id(
            e,
            crate::word_as(this),
            crate::word_as(ptr),
            crate::word_as(size)
        )
    );
}

/// Saves the low `size` bytes of `value` through a temporary word in game
/// memory (`SaveGameDataOLD`).
fn save_value(e: &mut Engine, this: u32, value: u32, size: u32) {
    let word = e.mem.alloc(4);
    e.mem.set_u32(word, value);
    save_data(e, this, word, size);
    e.mem.free(word);
}

/// Saves a form id held in a temporary word (`SaveNumericID`).
fn save_id_value(e: &mut Engine, this: u32, value: u32) {
    let word = e.mem.alloc(4);
    e.mem.set_u32(word, value);
    save_numeric_id(e, this, word, 4);
    e.mem.free(word);
}

/// Saves the form id of `form`, or 0 for a null form.
fn save_form_id(e: &mut Engine, this: u32, form: u32) {
    let id = if form != 0 { form_id_of(e, form) } else { 0 };
    save_id_value(e, this, id);
}

/// Raw write of the save-load object (`008579b0`): `size` bytes at `ptr`.
fn save_raw(e: &mut Engine, ptr: u32, size: u32) {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(save_load),
            crate::word_as(ptr),
            crate::word_as(size)
        )
    );
}

/// The current write position of the save-load object (`00825c00`).
fn save_position(e: &mut Engine) -> u32 {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(save_load))
    )
    .into_ret()
    .u32()
}

/// Starts a save block when the save game uses blocks (`00862110`): writes the
/// marker `BLOK` and a zero length word, and returns the position of that
/// word (0 when no block is used).
fn save_block_begin(e: &mut Engine) -> u32 {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    if !typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
    .into_ret()
    .bool()
    {
        return 0;
    }
    let marker = e.mem.alloc(4);
    e.mem.set_u32(marker, 0x424c_4f4b);
    save_raw(e, marker, 4);
    e.mem.free(marker);
    let block = save_position(e);
    let length = e.mem.alloc(4);
    e.mem.set_u32(length, 0);
    save_raw(e, length, 2);
    e.mem.free(length);
    block
}

/// Ends the block that `save_block_begin` started at `block`: stores the
/// number of bytes written since (and logs when it does not fit 16 bits).
fn save_block_end(e: &mut Engine, block: u32, line: u32) {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    if !typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let position = save_position(e);
    if position > block.wrapping_add(0xffff) {
        e.call(
            LOG_MESSAGE,
            &args![FORMAT_BLOCK_TOO_BIG, SOURCE_FILE_NAME, line],
        );
    }
    e.mem.set_u16(block, position.wrapping_sub(block) as u16);
}

/// The list entries `fn_00955620` writes as `count` then one id per entry:
/// the entries of the `BSSimpleList` at `head`, each as `SaveGameDataOLD`
/// of the form id (`0084e3a0`) of the entry.
fn save_form_list(e: &mut Engine, this: u32, head: u32) {
    let count = typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(head))
    )
    .into_ret()
    .u32();
    save_value(e, this, count, 4);
    let mut node = head;
    while node != 0 {
        let item_slot = list_item_slot(e, node);
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        let id = form_id_of(e, item);
        save_value(e, this, id, 4);
        node = list_next(e, node);
    }
}

// Typed from 00955620
/// Writes the player's save data (`SaveGame`, the error text calls it
/// `SaveGame()`): first the actor value modifiers (`+0x244`, `+0x378`,
/// `+0x4b0` from version 0x31, `+0x4ac`), then the base class
/// (`008d32f0(flags)`) and the player's own fields in the order of the
/// format, each added with the version that introduced it (the sizes are the
/// ones `fn_00954d40` adds). Bytes go through `TESForm::SaveGameDataOLD`
/// (`00484ce0`), form ids through `SaveNumericID` (`00484d20`), raw words
/// through `008579b0`; two blocks (`save_block_begin`) bracket the base part
/// and the player part when the save game uses blocks. With the debug
/// setting `011de4e8` on, the sizes are logged. The quest target loop
/// (`>= 0x63`) is compiled into a loop over a null list, so it writes only
/// its zero count (the compiler folded the head to zero). The exception
/// frame is not translated.
pub fn fn_00955620(e: &mut Engine, this: Ptr<PlayerCharacter>, flags: u32) {
    let player = this.addr();
    let formats = (FORMAT_SAVE_GAME_FORM, FORMAT_SAVE_GAME);
    let mut debug_start = save_position(e);
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_SIZE_DEBUG_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(at) != 0 {
        debug_start = save_position(e);
    }
    let first_block = save_block_begin(e);
    save_data(e, player, player + 0x244, 0x134);
    save_data(e, player, player + 0x378, 0x134);
    if save_version(e) >= 0x31 {
        save_data(e, player, player + 0x4b0, 0x134);
    }
    save_data(e, player, player + 0x4ac, 4);
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_SIZE_DEBUG_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(at) != 0 {
        let position = save_position(e);
        save_size_report(
            e,
            formats,
            position.wrapping_sub(debug_start) as i32,
            0x3378,
        );
    }
    save_block_end(e, first_block, 0x3378);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_32f0,
        crate::ai::character::forward_8a9380(e, crate::word_as(this), crate::word_as(flags))
    );

    let mut second_start = save_position(e);
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_SIZE_DEBUG_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(at) != 0 {
        second_start = save_position(e);
    }
    let second_block = save_block_begin(e);
    if flags & 0x1000_0000 != 0 {
        let animation = e.mem.u32(player + 0x690);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_aa80,
            crate::animation::save_game::animation_save_animation(
                e,
                crate::word_as(this),
                crate::word_as(animation)
            )
        );
    }
    let marker = e.mem.u32(player + 0x6f4);
    let position_source = if marker == 0 {
        INVENTORY_MODEL_ARGUMENT
    } else {
        e.vcall(marker, 0x1f4, &args![]).u32()
    };
    // The exe's frame (`SUB ESP,0x228` under `EBP`): the position copy at `EBP-0x40` (+0x1e8).
    e.with_stack(0x228, |e, frame| {
        let position = frame.addr() + 0x1e8;
        for i in 0..3 {
            let word = e.mem.u32(position_source + i * 4);
            e.mem.set_u32(position + i * 4, word);
        }
        for (offset, size) in [
            (0x64au32, 1u32),
            (0x64d, 1),
            (0x651, 1),
            (0x652, 1),
            (0x654, 4),
            (0x660, 4),
            (0x664, 4),
            (0x668, 4),
            (0x66c, 1),
            (0x6cc, 1),
            (0x6d0, 4),
            (0x6d4, 4),
            (0x6d8, 1),
            (0x6dc, 4),
            (0x6e8, 1),
            (0x6e4, 4),
        ] {
            save_data(e, player, player + offset, size);
        }
        save_data(e, player, position, 0xc);
    });
    for (offset, size) in [(0x698u32, 4u32), (0x67c, 4), (0x734, 4)] {
        save_data(e, player, player + offset, size);
    }
    save_raw(e, player + 0x738, 4);
    for (offset, size) in [
        (0x658u32, 1u32),
        (0x65c, 4),
        (0x75c, 1),
        (0x75e, 1),
        (0x730, 4),
        (0x790, 4),
        (0x680, 1),
    ] {
        save_data(e, player, player + offset, size);
    }
    if save_version(e) >= 0x28 && save_version(e) < 0x2d {
        save_data(e, player, player + 0x7a0, 0xc);
        save_data(e, player, player + 0x7a0, 0xc);
    }
    if save_version(e) >= 0x39 {
        // The same frame: the block at `EBP-0xf0` (+0x138).
        e.with_stack(0x228, |e, frame| {
            let buffer = frame.addr() + 0x138;
            typed_call!(
                crate::forms::FAMILY,
                0x004d_5f60,
                crate::forms::miscstats::fn_004d5f60(e, crate::word_as(buffer))
            );
            save_data(e, player, buffer, 0xac);
        });
        save_data(e, player, player + 0x744, 0x14);
    }
    if save_version(e) >= 0x3f {
        save_data(e, player, player + 0x7c4, 1);
    }
    if save_version(e) >= 0x40 {
        save_raw(e, player + 0x63c, 4);
        save_data(e, player, player + 0x640, 4);
        save_data(e, player, player + 0x644, 4);
    }
    if save_version(e) >= 0x49 {
        save_data(e, player, player + 0x200, 4);
        save_data(e, player, player + 0x240, 1);
    }
    save_version(e);
    if save_version(e) >= 0x71 {
        save_data(e, player, player + 0x64e, 1);
        save_data(e, player, player + 0x66d, 1);
        save_data(e, player, player + 0x794, 4);
        save_numeric_id(e, player, player + 0x7f4, 4);
    }
    if save_version(e) >= 0x78 {
        let iron_sights = typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(this))
        )
        .into_ret()
        .u8();
        save_value(e, player, u32::from(iron_sights), 1);
    }
    if save_version(e) >= 0x7a {
        save_data(e, player, VANITY_RESTORED_VALUE, 4);
    }
    if save_version(e) >= 0x7a {
        // The per-perk style list: count, then three fields per entry.
        let head = typed_call!(
            crate::forms::FAMILY,
            0x005a_6260,
            crate::forms::globals::player_list(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let count = typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(head))
        )
        .into_ret()
        .u32();
        save_value(e, player, count, 4);
        let mut node = head;
        while node != 0 {
            let item_slot = list_item_slot(e, node);
            if e.mem.u32(item_slot) == 0 {
                break;
            }
            let item_slot = list_item_slot(e, node);
            let entry = e.mem.u32(item_slot);
            let first = e.mem.u32(entry);
            save_value(e, player, first, 4);
            let item_slot = list_item_slot(e, node);
            let entry = e.mem.u32(item_slot);
            save_data(e, player, entry + 4, 4);
            let item_slot = list_item_slot(e, node);
            let entry = e.mem.u32(item_slot);
            save_data(e, player, entry + 8, 2);
            node = list_next(e, node);
        }
    }
    if save_version(e) >= 0x7a {
        let first_list = typed_call!(
            crate::interface::FAMILY,
            0x0073_cba0,
            crate::interface::caravan_menu::fn_0073cba0(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        save_form_list(e, player, first_list);
        let second_list = typed_call!(
            crate::interface::FAMILY,
            0x0073_cbc0,
            crate::interface::caravan_menu::fn_0073cbc0(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        save_form_list(e, player, second_list);
        for offset in [0x61cu32, 0x620, 0x624, 0x628, 0x62c] {
            save_data(e, player, player + offset, 4);
        }
    }
    // The form ids: the form at +0x208 (`011e0784` next), the selected spell
    // (checked with a dynamic cast), the magic item and target, the occupied
    // region, the selected scroll and two more.
    let form = e.mem.u32(player + 0x208);
    save_form_id(e, player, form);
    let form = e.global::<u32>(SAVED_FORM_011E0784);
    save_form_id(e, player, form);
    let mut spell_id = 0;
    let selected_spell = e.mem.u32(player + 0x6ec);
    if selected_spell != 0 {
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(selected_spell),
                crate::word_as(0u32),
                crate::word_as(RTTI_CAST_SOURCE),
                crate::word_as(RTTI_CAST_TARGET),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if cast != 0 {
            spell_id = form_id_of(e, cast);
        }
    }
    save_id_value(e, player, spell_id);
    let magic_item = e.mem.u32(player + 0x214);
    let id = if magic_item != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_a1e0,
            crate::magic::effect_processing::magic_item_get_magic_item_form_id(
                e,
                crate::word_as(magic_item)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    save_id_value(e, player, id);
    let magic_target = e.mem.u32(player + 0x218);
    let id = if magic_target != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0082_54c0,
            crate::magic::magic_target::target_form_id(e, crate::word_as(magic_target))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    save_id_value(e, player, id);
    for offset in [0x760u32, 0x6f0, 0x73c, 0x758] {
        let form = e.mem.u32(player + offset);
        save_form_id(e, player, form);
    }
    if save_version(e) >= 0x28 && save_version(e) < 0x2d {
        let form = e.mem.u32(player + 0x7ac);
        save_form_id(e, player, form);
    }
    if save_version(e) >= 0x40 {
        let form = e.mem.u32(player + 0x638);
        save_form_id(e, player, form);
    }
    if save_version(e) >= 0x42 {
        let form = e.global::<u32>(SAVED_FORM_011E078C);
        save_form_id(e, player, form);
    }
    if save_version(e) >= 0x57 {
        let form = e.mem.u32(player + 0x604);
        save_form_id(e, player, form);
    }
    if save_version(e) >= 0x60 {
        let mut id = 0;
        let marker = e.mem.u32(player + 0x6f4);
        if marker != 0 {
            let mut place = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(marker)
                )
            )
            .into_ret()
            .u32();
            if place == 0 {
                place = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(marker))
                )
                .into_ret()
                .u32();
            }
            if place != 0 {
                id = form_id_of(e, place);
            }
        }
        save_id_value(e, player, id);
    }
    if save_version(e) >= 0x63 {
        // The loop over the (folded to null) list writes nothing; the count
        // word, zero, is stored over the placeholder.
        let count_position = save_position(e);
        save_value(e, player, 0, 2);
        e.mem.set_u16(count_position, 0);
    }
    if save_version(e) >= 0x6c {
        let mut id = 0;
        let region = e.mem.u32(player + 0x760);
        if region != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(region)
                )
            )
            .into_ret()
            .u32()
                != 0
        {
            let region_data = typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(region)
                )
            )
            .into_ret()
            .u32();
            id = form_id_of(e, region_data);
        }
        save_id_value(e, player, id);
    }
    if save_version(e) >= 0x6f {
        let table = player + 0x854;
        let count = form_id_of(e, table);
        save_value(e, player, count & 0xffff, 2);
        // The same frame: the cursor at `EBP-0x168` (+0xc0), the value at `EBP-0x174` (+0xb4), the
        // flag byte at `EBP-0x175` (+0xb3).
        e.with_stack(0x228, |e, frame| {
            let iterator = frame.addr() + 0xc0;
            let value = frame.addr() + 0xb4;
            let flag = frame.addr() + 0xb3;
            let cursor = typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(table))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(iterator, cursor);
            while e.mem.u32(iterator) != 0 {
                e.mem.set_u32(value, 0);
                e.mem.set_u8(flag, 0);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a400,
                    crate::ai::playercharacter_p4::fn_0096a400(
                        e,
                        crate::word_as(table),
                        crate::word_as(iterator),
                        crate::word_as(value),
                        crate::word_as(flag)
                    )
                );
                save_numeric_id(e, player, value, 4);
                save_data(e, player, flag, 1);
            }
        });
    }
    if save_version(e) >= 0x73 {
        let count_position = save_position(e);
        save_value(e, player, 0, 2);
        let mut count: u16 = 0;
        let mut node = 0x011e_0ae8;
        while node != 0 && !list_is_empty(e, node) {
            let item_slot = list_item_slot(e, node);
            let item = e.mem.u32(item_slot);
            let id = if item != 0 { form_id_of(e, item) } else { 0 };
            save_id_value(e, player, id);
            count = count.wrapping_add(1);
            node = list_next(e, node);
        }
        e.mem.set_u16(count_position, count);
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0080_5b40,
        crate::magic::active_effect::fn_00805b40(
            e,
            crate::word_as(e.mem.u32(player + 0x210)),
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_5510,
        crate::ai::methods::invoke_save_data(
            e,
            crate::word_as(player + CHARACTER_PROGRESSION),
            crate::word_as(flags)
        )
    );
    let quest = e.mem.u32(player + 0x6b8);
    save_form_id(e, player, quest);

    // The topic list.
    let count_position = save_position(e);
    save_value(e, player, 0, 2);
    let mut count: u16 = 0;
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0046_4e30,
        crate::forms::fields::tesdatahandler_member_address_at_6a8(e, crate::word_as(this))
    )
    .addr();
    while node != 0 && !list_is_empty(e, node) {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        let id = form_id_of(e, item);
        save_id_value(e, player, id);
        count = count.wrapping_add(1);
        node = list_next(e, node);
    }
    e.mem.set_u16(count_position, count);

    // The quest log.
    let count_position = save_position(e);
    save_value(e, player, 0, 2);
    let mut count: u16 = 0;
    let mut node = player + 0x6b0;
    while node != 0 && !list_is_empty(e, node) {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        let quest = typed_call!(
            crate::forms::FAMILY,
            0x005e_3fa0,
            crate::forms::run_005e::explosion_id(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        let id = form_id_of(e, quest);
        let mut stage_done = 0u8;
        let stage = typed_call!(
            crate::scripts::FAMILY,
            0x005d_c980,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_64(e, crate::word_as(item))
        )
        .into_ret()
        .u8();
        let mut stage_list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(quest)
            )
        )
        .into_ret()
        .u32();
        while stage_list != 0 && !list_is_empty(e, stage_list) {
            let item_slot = list_item_slot(e, stage_list);
            let candidate = e.mem.u32(item_slot);
            let found = typed_call!(
                crate::scripts::FAMILY,
                0x0060_f2c0,
                crate::scripts::quest_records::stage_find_item(
                    e,
                    crate::word_as(candidate),
                    crate::word_as(u32::from(stage))
                )
            )
            .into_ret()
            .u32();
            if item == found {
                stage_done = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_73f0,
                    crate::ai::movement::byte_at_0(e, crate::word_as(candidate))
                )
                .into_ret()
                .u8();
                break;
            }
            stage_list = list_next(e, stage_list);
        }
        save_id_value(e, player, id);
        save_value(e, player, u32::from(stage_done), 1);
        save_value(e, player, u32::from(stage), 1);
        count = count.wrapping_add(1);
        node = list_next(e, node);
    }
    e.mem.set_u16(count_position, count);

    // The quest targets.
    let count_position = save_position(e);
    save_value(e, player, 0, 2);
    let mut count: u16 = 0;
    let mut node = player + 0x6bc;
    while node != 0 && !list_is_empty(e, node) {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        let quest = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        let id = form_id_of(e, quest);
        let delta = list_next(e, item);
        save_id_value(e, player, id);
        save_value(e, player, delta, 4);
        count = count.wrapping_add(1);
        node = list_next(e, node);
    }
    e.mem.set_u16(count_position, count);

    // The base object's data and the name.
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    typed_call!(
        crate::forms::FAMILY,
        0x0060_9d60,
        crate::forms::actor_inventory::save_legacy_face_data(
            e,
            crate::word_as(base),
            crate::word_as(this)
        )
    );
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let length = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(name))
    )
    .into_ret()
    .u32();
    let length_byte = length.wrapping_add(1) as u8;
    save_value(e, player, u32::from(length_byte), 1);
    save_data(e, player, name, u32::from(length_byte));
    if save_version(e) >= 0x2c {
        let base_object = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let fire_node = typed_call!(
            crate::ai::FAMILY,
            0x0050_2430,
            crate::ai::actor_step::fire_node(e, crate::word_as(base_object))
        )
        .into_ret()
        .u32();
        let at = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0a9cu32))
        )
        .into_ret()
        .u32();
        let wanted = e.mem.u32(at);
        let holder = e.global::<u32>(0x011c_3f2c);
        let matching = typed_call!(
            crate::forms::FAMILY,
            0x0046_15a0,
            crate::forms::components::tesdatahandler_query_class_type_descriptor(
                e,
                crate::word_as(holder),
                crate::word_as(wanted)
            )
        )
        .addr();
        save_form_id(e, player, fire_node);
        if fire_node != 0 && fire_node == matching {
            typed_call!(
                crate::forms::FAMILY,
                0x005f_6f70,
                crate::forms::entry_conditions::update_buffer_write(e, crate::word_as(fire_node))
            );
        }
    }
    if save_version(e) >= 0x45 {
        let form = e.mem.u32(player + 0x740);
        save_form_id(e, player, form);
    }
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_SIZE_DEBUG_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(at) != 0 {
        let position = save_position(e);
        save_size_report(
            e,
            formats,
            position.wrapping_sub(second_start) as i32,
            0x3592,
        );
    }
    save_block_end(e, second_block, 0x3592);
}

/// `TESForm::LoadGameDataOLD` (`00484d00`): reads `size` bytes to `ptr`.
fn load_data(e: &mut Engine, this: u32, ptr: u32, size: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(ptr),
            crate::word_as(size)
        )
    );
}

/// `TESForm::LoadNumericID` (`00484d40`): reads a saved form id to `ptr`.
fn load_numeric_id(e: &mut Engine, this: u32, ptr: u32, size: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4d40,
        crate::forms::tesform::load_numeric_id(
            e,
            crate::word_as(this),
            crate::word_as(ptr),
            crate::word_as(size)
        )
    );
}

/// Reads `size` bytes (1, 2 or 4) through a temporary word.
fn load_value(e: &mut Engine, this: u32, size: u32) -> u32 {
    let word = e.mem.alloc(4);
    e.mem.set_u32(word, 0);
    load_data(e, this, word, size);
    let value = match size {
        1 => u32::from(e.mem.u8(word)),
        2 => u32::from(e.mem.u16(word)),
        _ => e.mem.u32(word),
    };
    e.mem.free(word);
    value
}

/// Reads a saved form id through a temporary word (`LoadNumericID`).
fn load_id_value(e: &mut Engine, this: u32) -> u32 {
    let word = e.mem.alloc(4);
    e.mem.set_u32(word, 0);
    load_numeric_id(e, this, word, 4);
    let value = e.mem.u32(word);
    e.mem.free(word);
    value
}

/// The form with the loaded id, cast with `__RTDynamicCast` from the `TESForm`
/// type descriptor `01183028` to `target` (`004839c0` finds the form).
fn load_cast_form(e: &mut Engine, id: u32, target: u32) -> u32 {
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(RTTI_LOAD_SOURCE),
            crate::word_as(target),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// Raw read of the save-load object (`008579e0`).
fn load_raw(e: &mut Engine, ptr: u32, size: u32) {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(save_load),
            crate::word_as(ptr),
            crate::word_as(size)
        )
    );
}

/// Skips `size` bytes of the save game (`00857bd0`).
fn load_skip(e: &mut Engine, size: u32) {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_7bd0,
        crate::forms::methods::tessaveloadgame_set_m_p_buffer(
            e,
            crate::word_as(save_load),
            crate::word_as(size)
        )
    );
}

/// Starts a block when the save game uses blocks: reads and checks the
/// marker (`BLOK`; a wrong one is logged with the form being loaded,
/// `004fd3c0`), then the length word. Returns the position after the marker
/// and the length (zeroes without blocks).
fn load_block_begin(e: &mut Engine, line: u32) -> (u32, u32) {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    if !typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
    .into_ret()
    .bool()
    {
        return (0, 0);
    }
    let word = e.mem.alloc(4);
    load_raw(e, word, 4);
    if e.mem.u32(word) != 0x424c_4f4b {
        let record = typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(save_load))
        )
        .into_ret()
        .u32();
        if record != 0 {
            let form_id = e.mem.u32(record);
            let form_type = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
            )
            .into_ret()
            .u32();
            let version = u32::from(e.mem.u8(record + 9));
            let flags = e.mem.u32(record + 5);
            let name = e.vcall(form_type, 0x130, &args![]).u32();
            e.call(
                LOG_MESSAGE,
                &args![
                    FORMAT_BLOCK_HEADER_FORM,
                    SOURCE_FILE_NAME,
                    line,
                    form_id,
                    name,
                    version,
                    flags
                ],
            );
        } else {
            let version = u32::from(
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_f040,
                    crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
                )
                .into_ret()
                .u8(),
            );
            e.call(
                LOG_MESSAGE,
                &args![FORMAT_BLOCK_HEADER, SOURCE_FILE_NAME, line, version],
            );
        }
    }
    let position = save_position(e);
    e.mem.set_u32(word, 0);
    load_raw(e, word, 2);
    let length = u32::from(e.mem.u16(word));
    e.mem.free(word);
    (position, length)
}

/// Ends a block started by `load_block_begin`: when the save game uses
/// blocks and the read position is not at `start + length`, logs the
/// overrun or underrun in bytes (with the form being loaded when known).
fn load_block_end(e: &mut Engine, start: u32, length: u32, line: u32) {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    if !typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let position = save_position(e);
    let record = typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(save_load))
    )
    .into_ret()
    .u32();
    let expected = length.wrapping_add(start);
    if record != 0 {
        let form_id = e.mem.u32(record);
        let form_type = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        )
        .into_ret()
        .u32();
        if position != expected {
            let version = u32::from(e.mem.u8(record + 9));
            let flags = e.mem.u32(record + 5);
            let name = e.vcall(form_type, 0x130, &args![]).u32();
            let (format, difference) = if position > expected {
                (FORMAT_OVERRUN_FORM, position - expected)
            } else {
                (FORMAT_UNDERRUN_FORM, expected - position)
            };
            e.call(
                LOG_MESSAGE,
                &args![
                    format,
                    difference,
                    SOURCE_FILE_NAME,
                    line,
                    form_id,
                    name,
                    version,
                    flags
                ],
            );
        }
    } else if position != expected {
        let version = u32::from(
            typed_call!(
                crate::ai::FAMILY,
                0x008d_f040,
                crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
            )
            .into_ret()
            .u8(),
        );
        let (format, difference) = if position > expected {
            (FORMAT_OVERRUN, position - expected)
        } else {
            (FORMAT_UNDERRUN, expected - position)
        };
        e.call(
            LOG_MESSAGE,
            &args![format, difference, SOURCE_FILE_NAME, line, version],
        );
    }
}

// Typed from 00956f70
/// Reads the player's save data (`LoadGame`): the mirror of `fn_00955620`.
/// Actor value modifiers (`+0x244`, `+0x378`, `+0x4b0`; `0x130` bytes each
/// before version 0x3b, `0x134` after), the base class (`008d3310(flags,
/// second)`), then the player's fields in the order the save wrote them,
/// each read when the version is high enough; the fields of versions that
/// dropped them are skipped (`00857bd0`). Form ids (`LoadNumericID`) are
/// resolved with `004839c0` and cast with `__RTDynamicCast` to the type the
/// field holds. Lists are rebuilt with `00905820` / `005ae3d0` after being
/// cleared (`00470470`). The two blocks are checked for over- and
/// underruns (line numbers 0x35b6, 0x35ba, 0x37c8). The exception frame is
/// not translated.
pub fn fn_00956f70(e: &mut Engine, this: Ptr<PlayerCharacter>, flags: u32, second: u32) {
    let player = this.addr();
    let (first_start, first_length) = load_block_begin(e, 0x359e);
    if save_version(e) < 0x3b {
        load_data(e, player, player + 0x244, 0x130);
        load_data(e, player, player + 0x378, 0x130);
        if save_version(e) >= 0x31 {
            load_data(e, player, player + 0x4b0, 0x130);
        }
    } else {
        load_data(e, player, player + 0x244, 0x134);
        load_data(e, player, player + 0x378, 0x134);
        load_data(e, player, player + 0x4b0, 0x134);
    }
    load_data(e, player, player + 0x4ac, 4);
    load_block_end(e, first_start, first_length, 0x35b6);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_3310,
        crate::ai::character::forward_8a9940(
            e,
            crate::word_as(this),
            crate::word_as(flags),
            crate::word_as(second)
        )
    );

    let (second_start, second_length) = load_block_begin(e, 0x35ba);
    if flags & 0x1000_0000 != 0 {
        let animation = e.mem.u32(player + 0x690);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_ab00,
            crate::animation::save_game::fn_0049ab00(
                e,
                crate::word_as(this),
                crate::word_as(animation)
            )
        );
    }
    // The exe's frame (`SUB ESP,0x31c` under the exception record, then the record link): the
    // position at `EBP-0x38` (+0x2f4), the block at `EBP-0xfc` (+0x230), the list words at
    // `EBP-0x104` (+0x228), `EBP-0x114` (+0x218), `EBP-0x320` (+0xc), `EBP-0x1a0` (+0x18c),
    // `EBP-0x1c4` (+0x168) and `EBP-0x1dc` (+0x150), the name at `EBP-0x2ec` (+0x40).
    e.with_stack(0x32c, |e, frame| {
        let position = frame.addr() + 0x2f4;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        for (offset, size) in [
            (0x64au32, 1u32),
            (0x64d, 1),
            (0x651, 1),
            (0x652, 1),
            (0x654, 4),
            (0x660, 4),
            (0x664, 4),
            (0x668, 4),
            (0x66c, 1),
            (0x6cc, 1),
            (0x6d0, 4),
            (0x6d4, 4),
            (0x6d8, 1),
            (0x6dc, 4),
            (0x6e8, 1),
            (0x6e4, 4),
        ] {
            load_data(e, player, player + offset, size);
        }
        load_data(e, player, position, 0xc);
        for (offset, size) in [(0x698u32, 4u32), (0x67c, 4), (0x734, 4)] {
            load_data(e, player, player + offset, size);
        }
        load_raw(e, player + 0x738, 4);
        for (offset, size) in [
            (0x658u32, 1u32),
            (0x65c, 4),
            (0x75c, 1),
            (0x75e, 1),
            (0x730, 4),
        ] {
            load_data(e, player, player + offset, size);
        }
        if save_version(e) >= 0x1d {
            load_data(e, player, player + 0x790, 4);
        }
        if save_version(e) >= 0x22 {
            load_data(e, player, player + 0x680, 1);
        }
        if save_version(e) >= 0x28 && save_version(e) < 0x2d {
            load_skip(e, 1);
            load_data(e, player, player + 0x7a0, 0xc);
            load_data(e, player, player + 0x7a0, 0xc);
        }
        if save_version(e) >= 0x35 && save_version(e) < 0x71 {
            load_skip(e, 4);
        }
        if save_version(e) >= 0x39 {
            let buffer = frame.addr() + 0x230;
            load_data(e, player, buffer, 0xac);
            typed_call!(
                crate::forms::FAMILY,
                0x004d_5f20,
                crate::forms::miscstats::fn_004d5f20(e, crate::word_as(buffer))
            );
            load_data(e, player, player + 0x744, 0x14);
        }
        if save_version(e) >= 0x3f {
            load_data(e, player, player + 0x7c4, 1);
        }
        if save_version(e) >= 0x40 {
            load_raw(e, player + 0x63c, 4);
            load_data(e, player, player + 0x640, 4);
            load_data(e, player, player + 0x644, 4);
        }
        if save_version(e) >= 0x49 {
            load_data(e, player, player + 0x200, 4);
            load_data(e, player, player + 0x240, 1);
        }
        if save_version(e) >= 0x4a && save_version(e) < 0x59 {
            load_skip(e, 8);
        }
        if save_version(e) >= 0x59 && save_version(e) < 0x5a {
            load_skip(e, 4);
        }
        save_version(e);
        if save_version(e) >= 0x71 {
            load_data(e, player, player + 0x64e, 1);
            load_data(e, player, player + 0x66d, 1);
            load_data(e, player, player + 0x794, 4);
            load_numeric_id(e, player, player + 0x7f4, 4);
        }
        if save_version(e) >= 0x78 {
            let iron_sights = load_value(e, player, 1);
            typed_call!(
                crate::ai::FAMILY,
                0x008b_b650,
                crate::ai::actor_p6::set_iron_sights(
                    e,
                    crate::word_as(this),
                    crate::word_as(iron_sights),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        if save_version(e) >= 0x7a {
            load_data(e, player, VANITY_RESTORED_VALUE, 4);
        }
        if save_version(e) >= 0x7a {
            let count = load_value(e, player, 4) as i32;
            let mut index = 0;
            while index < count {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
                )
                .into_ret()
                .u32();
                let entry = if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0073_3f50,
                        crate::interface::blackjack_menu::fn_00733f50(e, crate::word_as(block))
                    )
                    .addr()
                };
                load_data(e, player, entry, 4);
                load_data(e, player, entry + 4, 4);
                load_data(e, player, entry + 8, 2);
                let list = e.mem.u32(player + 0x610);
                let slot = frame.addr() + 0x228;
                e.mem.set_u32(slot, entry);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(list),
                        crate::word_as(slot)
                    )
                );
                index += 1;
            }
            if e.global::<u32>(LOADED_PERK_FLAG) != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_9ac0,
                    crate::ai::playercharacter_p4::fn_00969ac0(e, crate::word_as(this))
                );
            }
        }
        if save_version(e) >= 0x7a {
            let first_list = e.mem.u32(player + 0x614);
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(first_list))
            );
            let second_list = e.mem.u32(player + 0x618);
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(second_list))
            );
            for list_offset in [0x614u32, 0x618] {
                let count = load_value(e, player, 4) as i32;
                let mut index = 0;
                while index < count {
                    let id = load_value(e, player, 4);
                    let form = typed_call!(
                        crate::forms::FAMILY,
                        0x0048_39c0,
                        crate::forms::tesform::form_by_id(e, crate::word_as(id))
                    )
                    .into_ret()
                    .u32();
                    let list = e.mem.u32(player + list_offset);
                    let slot = frame.addr() + 0x218;
                    e.mem.set_u32(slot, form);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            crate::word_as(list),
                            crate::word_as(slot)
                        )
                    );
                    index += 1;
                }
            }
            for offset in [0x61cu32, 0x620, 0x624, 0x628, 0x62c] {
                load_data(e, player, player + offset, 4);
            }
        }
        let id = load_id_value(e, player);
        e.mem.set_u32(player + 0x208, id);
        let id = load_id_value(e, player);
        e.set_global(SAVED_FORM_011E0784, id);
        typed_call!(
            crate::ai::FAMILY,
            0x0094_c8e0,
            crate::ai::methods::player_character_set_selected_spell(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        let id = load_id_value(e, player);
        e.mem.set_u32(player + 0x6ec, id);
        let id = load_id_value(e, player);
        e.mem.set_u32(player + 0x214, id);
        let id = load_id_value(e, player);
        e.mem.set_u32(player + 0x218, id);
        let id = load_id_value(e, player);
        let region = load_cast_form(e, id, RTTI_LOAD_REGION);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_a7a0,
            crate::ai::records::set_player_character_p_occupied_region(
                e,
                crate::word_as(this),
                crate::word_as(region)
            )
        );
        let id = load_id_value(e, player);
        e.mem.set_u32(player + 0x6f0, id);
        let id = load_id_value(e, player);
        e.mem.set_u32(player + 0x73c, id);
        let id = load_id_value(e, player);
        e.mem.set_u32(player + 0x758, id);
        if save_version(e) >= 0x28 && save_version(e) < 0x2d {
            let id = load_id_value(e, player);
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(player + 0x7ac, form);
        }
        if save_version(e) >= 0x40 {
            let id = load_id_value(e, player);
            e.mem.set_u32(player + 0x638, id);
        }
        if save_version(e) >= 0x42 {
            let id = load_id_value(e, player);
            e.set_global(SAVED_FORM_011E078C, id);
        }
        if save_version(e) >= 0x57 {
            let id = load_id_value(e, player);
            let form = load_cast_form(e, id, RTTI_LOAD_FORM_0604);
            e.mem.set_u32(player + 0x604, form);
        }
        if save_version(e) >= 0x60 {
            let id = load_id_value(e, player);
            let place = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(player + 0x6f4, 0);
            if place != 0 {
                let x = e.mem.f32(position);
                let y = e.mem.f32(position + 4);
                let z = e.mem.f32(position + 8);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0095_2e60,
                    crate::ai::player_character_p2::player_character_set_player_map_marker(
                        e,
                        crate::word_as(this),
                        crate::word_as(x),
                        crate::word_as(y),
                        crate::word_as(z),
                        crate::word_as(place)
                    )
                );
            }
        }
        if save_version(e) >= 0x63 {
            let count = load_value(e, player, 2);
            let mut index = 0;
            while index < count {
                load_id_value(e, player);
                index += 1;
            }
        }
        if save_version(e) >= 0x6c {
            let id = load_id_value(e, player);
            let object = load_cast_form(e, id, RTTI_LOAD_REGION_DATA);
            let region = e.mem.u32(player + 0x760);
            if region != 0 && object != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_37c0,
                    crate::dispatch::refs::set_date(
                        e,
                        crate::word_as(region),
                        crate::word_as(object)
                    )
                );
            }
        }
        if save_version(e) >= 0x6f {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0043_8af0,
                crate::forms::shared_queries::clear_buckets(e, crate::word_as(player + 0x854))
            );
            let count = load_value(e, player, 2);
            let mut index = 0;
            while index < count {
                let id = load_id_value(e, player);
                let flag = load_value(e, player, 1);
                if id != 0 {
                    typed_call!(
                        crate::save::FAMILY,
                        0x0084_d310,
                        crate::save::global_data::fn_0084d310(
                            e,
                            crate::word_as(player + 0x854),
                            crate::word_as(id),
                            crate::word_as(flag)
                        )
                    );
                }
                index += 1;
            }
        }
        if save_version(e) >= 0x73 {
            let count = load_value(e, player, 2);
            let mut index = 0;
            while index < count {
                let id = load_id_value(e, player);
                let slot = frame.addr() + 0xc;
                e.mem.set_u32(slot, id);
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(0x011e_0ae8u32),
                        crate::word_as(slot)
                    )
                );
                index += 1;
            }
        }
        let progress = e.mem.u32(player + 0x210);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_5d40,
            crate::magic::active_effect::fn_00805d40(
                e,
                crate::word_as(progress),
                crate::word_as(this)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008d_5550,
            crate::ai::methods::tes_form_load_game_data_old(
                e,
                crate::word_as(player + CHARACTER_PROGRESSION),
                crate::word_as(flags),
                crate::word_as(second)
            )
        );
        let id = load_id_value(e, player);
        if id != 0 {
            let quest = load_cast_form(e, id, RTTI_LOAD_QUEST);
            e.mem.set_u32(player + 0x6b8, quest);
            if quest != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0060_f110,
                    crate::forms::quest_log::set_quest_targets(
                        e,
                        crate::word_as(quest),
                        crate::word_as(player + 0x6c4),
                        crate::word_as(player + 0x6bc)
                    )
                );
            }
        } else {
            e.mem.set_u32(player + 0x6b8, 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(player + 0x6a8))
        );
        let count = load_value(e, player, 2);
        let mut index = 0;
        while index < count {
            let id = load_id_value(e, player);
            let topic = load_cast_form(e, id, RTTI_LOAD_TOPIC);
            if topic != 0 {
                let slot = frame.addr() + 0x18c;
                e.mem.set_u32(slot, topic);
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(player + 0x6a8),
                        crate::word_as(slot)
                    )
                );
            }
            index += 1;
        }
        let head = typed_call!(
            crate::forms::FAMILY,
            0x0046_4e30,
            crate::forms::fields::tesdatahandler_member_address_at_6a8(e, crate::word_as(this))
        )
        .addr();
        e.call(0x0061_a5a0, &args![1u32, head]);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(player + 0x6b0))
        );
        let count = load_value(e, player, 2);
        let mut index = 0;
        while index < count {
            let id = load_id_value(e, player);
            let stage_done = load_value(e, player, 1);
            let stage = load_value(e, player, 1);
            let quest = load_cast_form(e, id, RTTI_LOAD_QUEST);
            if quest != 0 {
                let entry = typed_call!(
                    crate::forms::FAMILY,
                    0x0060_db40,
                    crate::forms::record_values::query_stage_list(
                        e,
                        crate::word_as(quest),
                        crate::word_as(stage_done)
                    )
                )
                .into_ret()
                .u32();
                if entry != 0 {
                    let item = typed_call!(
                        crate::scripts::FAMILY,
                        0x0060_f2c0,
                        crate::scripts::quest_records::stage_find_item(
                            e,
                            crate::word_as(entry),
                            crate::word_as(stage)
                        )
                    )
                    .into_ret()
                    .u32();
                    if item != 0 {
                        let slot = frame.addr() + 0x168;
                        e.mem.set_u32(slot, item);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0090_5820,
                            crate::ai::actor_state::highprocess_update_operator_new(
                                e,
                                crate::word_as(player + 0x6b0),
                                crate::word_as(slot)
                            )
                        );
                    }
                }
            }
            index += 1;
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(player + 0x6bc))
        );
        let count = load_value(e, player, 2);
        let mut index = 0;
        while index < count {
            let id = load_id_value(e, player);
            let delta = load_value(e, player, 4);
            let quest = load_cast_form(e, id, RTTI_LOAD_QUEST);
            if quest != 0 {
                let target = typed_call!(
                    crate::scripts::FAMILY,
                    0x0060_c8e0,
                    crate::scripts::quest::fn_0060c8e0(
                        e,
                        crate::word_as(quest),
                        crate::word_as(delta)
                    )
                )
                .into_ret()
                .u32();
                if target != 0 {
                    let slot = frame.addr() + 0x150;
                    e.mem.set_u32(slot, target);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            crate::word_as(player + 0x6bc),
                            crate::word_as(slot)
                        )
                    );
                }
            }
            index += 1;
        }
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        typed_call!(
            crate::forms::FAMILY,
            0x0060_9f60,
            crate::forms::actor_inventory::load_legacy_face_data(
                e,
                crate::word_as(base),
                crate::word_as(this)
            )
        );
        let length = load_value(e, player, 1);
        let name = frame.addr() + 0x40;
        e.mem.set_u32(name, 0);
        load_data(e, player, name, length);
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_9100,
            crate::forms::lifecycle::tessoundfile_set_sound_file(
                e,
                crate::word_as(base + 0xd0),
                crate::word_as(name)
            )
        );
        if save_version(e) >= 0x2c {
            let base_object = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let at = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0a9cu32))
            )
            .into_ret()
            .u32();
            let wanted = e.mem.u32(at);
            let holder = e.global::<u32>(0x011c_3f2c);
            let matching = typed_call!(
                crate::forms::FAMILY,
                0x0046_15a0,
                crate::forms::components::tesdatahandler_query_class_type_descriptor(
                    e,
                    crate::word_as(holder),
                    crate::word_as(wanted)
                )
            )
            .addr();
            let id = load_id_value(e, player);
            let fire_node = load_cast_form(e, id, RTTI_LOAD_FIRE_NODE);
            if fire_node != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0060_1c70,
                    crate::forms::methods::add_change_set_p_cl(
                        e,
                        crate::word_as(base_object),
                        crate::word_as(fire_node)
                    )
                );
            }
            if fire_node != 0 && fire_node == matching {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_7050,
                    crate::forms::shared_queries::load_sound_paths(e, crate::word_as(fire_node))
                );
            }
        }
        if save_version(e) >= 0x45 {
            let id = load_id_value(e, player);
            if id != 0 {
                let form = load_cast_form(e, id, RTTI_LOAD_FIRE_NODE);
                e.mem.set_u32(player + 0x740, form);
            }
        }
        load_block_end(e, second_start, second_length, 0x37c8);
    });
}

// Typed from 00958990
/// The second pass of loading the player: turns the form ids that
/// `fn_00956f70` stored into pointers. After `008d3380(first, second)` the
/// form at `+0x208`, the global `011e0784`, the selected spell (`+0x6ec`,
/// cleared first, then set through `SetSelectedSpell` from the spell or
/// scroll interface of the form), the magic item (`0040a250`) and target
/// (`00825550`) by numeric id, the selected scroll, the forms at `+0x73c`,
/// `+0x758`, `+0x638` (from version 0x40) and the global `011e078c` (from
/// version 0x42) are resolved with `004839c0` and `__RTDynamicCast`. From
/// version 0x73 the global list `011e0ae8` is resolved the same way and the
/// entries that do not resolve are removed (`0063f7b0` for the first node,
/// `00905330` after the previous one). The list loop of version 0x63 and up
/// walks a list the compiler folded to null and does nothing. Finally
/// `008060e0`, slot `0x58` of the process, `0060a890`,
/// `0093a5f0(false)`, `0093a6f0(false)`, `0095f590` (controls disabled
/// flag, `+0x680`) and `008d0600(first, second)` of the progression.
pub fn fn_00958990(e: &mut Engine, this: Ptr<PlayerCharacter>, first: u32, second: u32) {
    let player = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_3380,
        crate::ai::character::forward_8aa4c0(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let id = e.mem.u32(player + 0x208);
    if id != 0 {
        let form = load_cast_form(e, id, RTTI_RESOLVE_0208);
        e.mem.set_u32(player + 0x208, form);
    }
    let id = e.global::<u32>(SAVED_FORM_011E0784);
    if id != 0 {
        let form = load_cast_form(e, id, RTTI_LOAD_FORM_0604);
        e.set_global(SAVED_FORM_011E0784, form);
    }
    let spell = e.mem.u32(player + 0x6ec);
    e.mem.set_u32(player + 0x6ec, 0);
    if spell != 0 {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(spell))
        )
        .into_ret()
        .u32();
        let as_spell = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(RTTI_LOAD_SOURCE),
                crate::word_as(RTTI_SPELL_INTERFACE),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let as_scroll_item = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(RTTI_LOAD_SOURCE),
                crate::word_as(RTTI_MAGIC_ITEM_FORM),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if as_spell != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0094_c8e0,
                crate::ai::methods::player_character_set_selected_spell(
                    e,
                    crate::word_as(this),
                    crate::word_as(as_spell + 0x18)
                )
            );
        } else if as_scroll_item != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0094_c8e0,
                crate::ai::methods::player_character_set_selected_spell(
                    e,
                    crate::word_as(this),
                    crate::word_as(as_scroll_item + 0x30)
                )
            );
        }
    }
    let magic_item = e.mem.u32(player + 0x214);
    if magic_item != 0 {
        let resolved = typed_call!(
            crate::magic::FAMILY,
            0x0040_a250,
            crate::magic::effect_processing::magic_item_get_magic_item_by_numeric_id(
                e,
                crate::word_as(magic_item)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(player + 0x214, resolved);
    }
    let magic_target = e.mem.u32(player + 0x218);
    if magic_target != 0 {
        let resolved = typed_call!(
            crate::magic::FAMILY,
            0x0082_5550,
            crate::magic::magic_target::target_by_form_id(e, crate::word_as(magic_target))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(player + 0x218, resolved);
    }
    let scroll = e.mem.u32(player + 0x6f0);
    if scroll != 0 {
        let form = load_cast_form(e, scroll, RTTI_RESOLVE_SCROLL);
        typed_call!(
            crate::ai::FAMILY,
            0x0094_c950,
            crate::ai::player_character_p2::fn_0094c950(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(form))
            )
        );
    }
    for (offset, target) in [(0x73cu32, RTTI_LOAD_FIRE_NODE), (0x758, RTTI_RESOLVE_0758)] {
        let id = e.mem.u32(player + offset);
        if id != 0 {
            let form = load_cast_form(e, id, target);
            e.mem.set_u32(player + offset, form);
        }
    }
    if save_version(e) >= 0x40 {
        let id = e.mem.u32(player + 0x638);
        if id != 0 {
            let form = load_cast_form(e, id, RTTI_LOAD_FORM_0604);
            e.mem.set_u32(player + 0x638, form);
        }
    }
    if save_version(e) >= 0x42 {
        let id = e.global::<u32>(SAVED_FORM_011E078C);
        if id != 0 {
            let form = load_cast_form(e, id, RTTI_LOAD_FORM_0604);
            e.set_global(SAVED_FORM_011E078C, form);
        }
    }
    save_version(e);
    if save_version(e) >= 0x73 {
        // The exe's frame (`SUB ESP,0x6c` under `EBP`): the resolved form at `EBP-0x58` (+0x14),
        // the id to remove at `EBP-0x60` (+0xc).
        e.with_stack(0x6c, |e, frame| {
            let mut node = 0x011e_0ae8;
            let mut previous = 0;
            while node != 0 && !list_is_empty(e, node) {
                let item_slot = list_item_slot(e, node);
                let id = e.mem.u32(item_slot);
                let mut resolved = 0;
                if id != 0 {
                    resolved = load_cast_form(e, id, RTTI_LOAD_FORM_0604);
                    let word = frame.addr() + 0x14;
                    e.mem.set_u32(word, resolved);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(node),
                            crate::word_as(word)
                        )
                    );
                }
                if resolved == 0 {
                    if previous == 0 {
                        typed_call!(
                            crate::sky::FAMILY,
                            0x0063_f7b0,
                            crate::sky::runs::pop_first_node(e, crate::word_as(node))
                        );
                    } else {
                        let word = frame.addr() + 0xc;
                        e.mem.set_u32(word, id);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0090_5330,
                            crate::ai::combat_behavior::remove_list_item_by_pointer(
                                e,
                                crate::word_as(previous),
                                crate::word_as(word)
                            )
                        );
                        node = list_next(e, previous);
                    }
                } else {
                    previous = node;
                    node = list_next(e, node);
                }
            }
        });
    }
    let progress = e.mem.u32(player + 0x210);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_60e0,
        crate::magic::active_effect::fn_008060e0(e, crate::word_as(progress), crate::word_as(this))
    );
    let process = process_of(e, this);
    e.vcall(process, 0x58, &args![]);
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    typed_call!(
        crate::forms::FAMILY,
        0x0060_a890,
        crate::forms::actor_inventory::refresh_first_person_model(
            e,
            crate::word_as(base),
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0093_a5f0,
        crate::ai::operations::playercharacter_update_b_ai_controlled_to_pos(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0093_a6f0,
        crate::ai::operations::playercharacter_update_b_ai_controlled_from_pos(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let disabled = e.mem.u8(player + 0x680);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_f590,
        crate::ai::methods::player_character_set_controls_disabled(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(disabled))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(player + CHARACTER_PROGRESSION),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

/// `BGSSaveGameBuffer::SaveGameData`-style write (`00865e50`): `size` bytes
/// at `ptr`, into the buffer `buffer`.
fn buffer_write(e: &mut Engine, buffer: u32, ptr: u32, size: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(ptr),
            crate::word_as(size),
            crate::word_as(0u32)
        )
    );
}

/// Writes the low `size` bytes of `value` through a temporary word.
fn buffer_write_value(e: &mut Engine, buffer: u32, value: u32, size: u32) {
    let word = e.mem.alloc(4);
    e.mem.set_u32(word, value);
    buffer_write(e, buffer, word, size);
    e.mem.free(word);
}

/// `BGSSaveGameBuffer::SaveFormID` (`00865df0`).
fn buffer_form_id(e: &mut Engine, buffer: u32, form: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(
            e,
            crate::word_as(buffer),
            crate::word_as(form),
            crate::word_as(0u32)
        )
    );
}

/// `BGSSaveGameBuffer::StartVariableSizedValue` (`00865f20`).
fn buffer_start_sized(e: &mut Engine, buffer: u32) -> u32 {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32()
}

/// `BGSSaveGameBuffer::SaveVariableSizedValue` (`00865ff0`): stores `count`
/// over the placeholder `start` returned.
fn buffer_finish_sized(e: &mut Engine, buffer: u32, count: u32, start: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(start)
        )
    );
}

/// A counted list of the save buffer: for every node of the list starting at
/// `head` (walked until the node is null) whose item is not null,
/// `write_item` stores the item and returns whether it counts; the count is
/// stored over the placeholder at the end.
fn buffer_write_list(
    e: &mut Engine,
    buffer: u32,
    head: u32,
    mut write_item: impl FnMut(&mut Engine, u32) -> bool,
) {
    let mut count = 0u32;
    let start = buffer_start_sized(e, buffer);
    let mut node = head;
    while node != 0 {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        if item != 0 && write_item(e, item) {
            count += 1;
        }
        node = list_next(e, node);
    }
    buffer_finish_sized(e, buffer, count, start);
}

// Typed from 009590f0
/// Writes the player's save data into the save game buffer `buffer`
/// (`BGSSaveGameBuffer`, the PC format): the three actor value modifier
/// arrays (`0x4d` floats each, `+0x244`, `+0x378`, `+0x4b0`) and `+0x4ac`,
/// the base class (`008d33a0`), the first-person animation (`0049ab40`) when
/// the buffer's flags (`00428110`, `004280f0`) ask for it, the player's
/// fields, `008d5660` of the progression, the form ids the player refers to,
/// the topic list (skipping the entries `00619410` rejects), the list at
/// `+0x5e4`, the item array at `+0xdf4` (`004bed60` for each), the lists at
/// `+0xd48`, `+0x87c`, `+0x60c`, `+0x610`, `+0x614`, `+0x618`, the quest log
/// (`+0x6b0`), the quest targets (`+0x6bc`), the active effects (`00806a10`),
/// the combat group count, two floats (`008d1cf0`, `008d1d00`), the list at
/// `+0xad4`, two bytes (`004d1360`, `005a6050`), `+0x66e`, eight form ids
/// (`004bfb30`) and the pending script references (`005aa930`). Each counted
/// list stores its count over a placeholder (`StartVariableSizedValue`).
pub fn fn_009590f0(e: &mut Engine, this: Ptr<PlayerCharacter>, buffer: u32) {
    let player = this.addr();
    for base in [0x244u32, 0x378, 0x4b0] {
        for index in 0..0x4du32 {
            buffer_write(e, buffer, player + base + index * 4, 4);
        }
    }
    buffer_write(e, buffer, player + 0x4ac, 4);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_33a0,
        crate::ai::character::save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    // The exe's frame (`SUB ESP,0x13c` under `EBP`): the flag holder at `EBP-0x124` (+0x18).
    let wanted = e.with_stack(0x13c, |e, frame| {
        let flag_holder = frame.addr() + 0x18;
        let flags = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(flag_holder)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(flags),
                crate::word_as(0x1000_0000u32)
            )
        )
        .into_ret()
        .bool()
    });
    if wanted {
        let start = buffer_start_sized(e, buffer);
        let before = form_id_of(e, buffer);
        let animation = e.mem.u32(player + 0x690);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_ab40,
            crate::animation::buffers::fn_0049ab40(
                e,
                crate::word_as(animation),
                crate::word_as(buffer)
            )
        );
        let after = form_id_of(e, buffer);
        buffer_finish_sized(e, buffer, after.wrapping_sub(before), start);
    }
    for (offset, size) in [
        (0x64au32, 1u32),
        (0x64d, 1),
        (0x651, 1),
        (0x652, 1),
        (0x654, 4),
        (0x660, 4),
        (0x664, 4),
        (0x668, 4),
        (0x66c, 1),
        (0x6cc, 1),
        (0x6d0, 4),
        (0x6d4, 4),
        (0x6d8, 1),
        (0x6dc, 4),
        (0x6e8, 1),
        (0x681, 1),
        (0x7c5, 1),
        (0x7c6, 1),
    ] {
        buffer_write(e, buffer, player + offset, size);
    }
    let marker = e.mem.u32(player + 0x6f4);
    let position_source = if marker == 0 {
        INVENTORY_MODEL_ARGUMENT
    } else {
        e.vcall(marker, 0x1f4, &args![]).u32()
    };
    // The same frame: the position copy at `EBP-0xc` (+0x130).
    e.with_stack(0x13c, |e, frame| {
        let position = frame.addr() + 0x130;
        for i in 0..3 {
            let word = e.mem.u32(position_source + i * 4);
            e.mem.set_u32(position + i * 4, word);
        }
        buffer_write(e, buffer, player + 0x6e4, 4);
        buffer_write(e, buffer, position, 0xc);
    });
    for (offset, size) in [
        (0x698u32, 4u32),
        (0x67c, 4),
        (0x738, 4),
        (0x658, 1),
        (0x65c, 4),
        (0x674, 4),
        (0x670, 4),
        (0x75c, 1),
        (0x730, 4),
        (0x790, 4),
        (0x680, 1),
        (0x7c4, 1),
        (0x63c, 4),
        (0x640, 4),
        (0x644, 4),
        (0x200, 4),
        (0x240, 1),
        (0x64e, 1),
        (0x66d, 1),
        (0x794, 4),
    ] {
        buffer_write(e, buffer, player + offset, size);
    }
    buffer_write(e, buffer, VANITY_RESTORED_VALUE, 4);
    for (offset, size) in [
        (0xd6cu32, 4u32),
        (0xd70, 4),
        (0x228, 4),
        (0x22c, 4),
        (0x230, 4),
        (0x234, 4),
        (0x608, 1),
        (0xdf2, 1),
        (0x64f, 1),
        (0x650, 1),
        (0x7c7, 1),
        (0x5f8, 1),
        (0x1fc, 4),
        (0x684, 4),
    ] {
        buffer_write(e, buffer, player + offset, size);
    }
    for index in 0..5u32 {
        buffer_write(e, buffer, player + 0x744 + index * 4, 4);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008d_5660,
        crate::ai::operations::invoke(
            e,
            crate::word_as(player + CHARACTER_PROGRESSION),
            crate::word_as(buffer)
        )
    );

    // The form ids.
    let mut marker_place = 0;
    let marker = e.mem.u32(player + 0x6f4);
    if marker != 0 {
        marker_place = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(marker)
            )
        )
        .into_ret()
        .u32();
        if marker_place == 0 {
            marker_place = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(marker))
            )
            .into_ret()
            .u32();
        }
    }
    let quest = e.mem.u32(player + 0x6b8);
    buffer_form_id(e, buffer, quest);
    let form = e.mem.u32(player + 0x73c);
    buffer_form_id(e, buffer, form);
    buffer_form_id(e, buffer, marker_place);
    let region = e.mem.u32(player + 0x760);
    buffer_form_id(e, buffer, region);
    let region_data = if e.mem.u32(player + 0x760) != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(region)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    buffer_form_id(e, buffer, region_data);
    for offset in [0x208u32, 0x224, 0x638, 0x604, 0xd2c, 0xd44] {
        let form = e.mem.u32(player + offset);
        buffer_form_id(e, buffer, form);
    }

    // The counted lists.
    buffer_write_list(e, buffer, player + 0x6a8, |e, item| {
        if typed_call!(
            crate::forms::FAMILY,
            0x0061_9410,
            crate::forms::methods::testopic_get_offset(e, crate::word_as(item))
        )
        .into_ret()
        .bool()
        {
            false
        } else {
            buffer_form_id(e, buffer, item);
            true
        }
    });
    buffer_write_list(e, buffer, player + 0x5e4, |e, item| {
        buffer_form_id(e, buffer, item);
        true
    });
    let items = player + 0xdf4;
    let item_count = if items == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, items))
    };
    typed_call!(
        crate::save::FAMILY,
        0x0086_5f60,
        crate::save::savegame_buffer::save_variable_sized_value(
            e,
            crate::word_as(buffer),
            crate::word_as(item_count)
        )
    );
    let mut index = 0;
    while index < item_count {
        let slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(items), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let entry = e.mem.u32(slot);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_ed60,
            crate::forms::record_streams::item_change_save_game(
                e,
                crate::word_as(entry),
                crate::word_as(buffer)
            )
        );
        index += 1;
    }
    let list = e.mem.u32(player + 0xd48);
    buffer_write_list(e, buffer, list, |e, item| {
        let form = e.mem.u32(item);
        buffer_form_id(e, buffer, form);
        buffer_write(e, buffer, item + 4, 1);
        buffer_write(e, buffer, item + 5, 1);
        true
    });
    buffer_write_list(e, buffer, player + 0x87c, |e, item| {
        let form = e.mem.u32(item);
        buffer_form_id(e, buffer, form);
        buffer_write(e, buffer, item + 4, 1);
        true
    });
    let list = e.mem.u32(player + 0x60c);
    buffer_write_list(e, buffer, list, |e, item| {
        buffer_write(e, buffer, item, 4);
        buffer_write(e, buffer, item + 4, 4);
        let form = e.mem.u32(item + 8);
        buffer_form_id(e, buffer, form);
        true
    });
    let list = e.mem.u32(player + 0x610);
    buffer_write_list(e, buffer, list, |e, item| {
        buffer_write(e, buffer, item, 4);
        buffer_write(e, buffer, item + 4, 4);
        buffer_write(e, buffer, item + 8, 2);
        true
    });
    for list_offset in [0x614u32, 0x618] {
        let list = e.mem.u32(player + list_offset);
        buffer_write_list(e, buffer, list, |e, item| {
            buffer_form_id(e, buffer, item);
            true
        });
    }
    for offset in [0x61cu32, 0x620, 0x624, 0x628, 0x62c] {
        buffer_write(e, buffer, player + offset, 4);
    }
    buffer_write_list(e, buffer, player + 0x6b0, |e, item| {
        let quest = typed_call!(
            crate::forms::FAMILY,
            0x005e_3fa0,
            crate::forms::run_005e::explosion_id(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        let stage_done = typed_call!(
            crate::forms::FAMILY,
            0x0060_f1a0,
            crate::forms::record_values::query_stage_list_2(
                e,
                crate::word_as(quest),
                crate::word_as(item)
            )
        )
        .into_ret()
        .u8();
        let stage = typed_call!(
            crate::scripts::FAMILY,
            0x005d_c980,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_64(e, crate::word_as(item))
        )
        .into_ret()
        .u8();
        buffer_form_id(e, buffer, quest);
        buffer_write_value(e, buffer, u32::from(stage_done), 1);
        buffer_write_value(e, buffer, u32::from(stage), 1);
        true
    });
    buffer_write_list(e, buffer, player + 0x6bc, |e, item| {
        let quest = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        let delta = list_next(e, item);
        buffer_form_id(e, buffer, quest);
        buffer_write_value(e, buffer, delta, 4);
        true
    });
    let progress = e.mem.u32(player + 0x210);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6a10,
        crate::magic::active_effect::active_effect_save_active_effect_list(
            e,
            crate::word_as(buffer),
            crate::word_as(progress)
        )
    );
    let group = e.mem.u32(player + 0xd64);
    let group_count = if group == 0 { 0 } else { list_next(e, group) };
    buffer_write_value(e, buffer, group_count, 4);
    let first = typed_call!(
        crate::ai::FAMILY,
        0x008d_1cf0,
        crate::ai::run_008d1b30::value(e)
    )
    .into_ret()
    .f32();
    let second = typed_call!(
        crate::ai::FAMILY,
        0x008d_1d00,
        crate::ai::run_008d1b30::time_left(e)
    )
    .into_ret()
    .f32();
    buffer_write_value(e, buffer, first.to_bits(), 4);
    buffer_write_value(e, buffer, second.to_bits(), 4);
    buffer_write_list(e, buffer, player + 0xad4, |e, item| {
        let form = e.mem.u32(item);
        buffer_form_id(e, buffer, form);
        buffer_write(e, buffer, item + 4, 1);
        true
    });
    let first_byte = typed_call!(
        crate::scripts::FAMILY,
        0x005a_6050,
        crate::scripts::conditions_p2b::fn_005a6050(e, crate::word_as(this))
    )
    .into_ret()
    .u8();
    let second_byte = typed_call!(
        crate::game_update::FAMILY,
        0x004d_1360,
        crate::game_update::readers::weight_mode_one(e, crate::word_as(this))
    )
    .into_ret()
    .u8();
    buffer_write_value(e, buffer, u32::from(second_byte), 1);
    buffer_write_value(e, buffer, u32::from(first_byte), 1);
    buffer_write(e, buffer, player + 0x66e, 1);
    for index in 0..8u32 {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x004b_fb30,
            crate::forms::component_queries::inventorychanges_query_hot_key_table_entry(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        )
        .into_ret()
        .u32();
        let id = if form != 0 { form_id_of(e, form) } else { 0 };
        buffer_write_value(e, buffer, id, 4);
    }
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_a930,
        crate::scripts::tesscript::script_save_pending_references(e, crate::word_as(buffer))
    );
}

/// `BGSLoadGameBuffer` raw read (`00864980`): `size` bytes to `ptr`.
fn buffer_read(e: &mut Engine, buffer: u32, ptr: u32, size: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(ptr),
            crate::word_as(size)
        )
    );
}

/// Reads `size` bytes (1, 2 or 4) through a temporary word.
fn buffer_read_value(e: &mut Engine, buffer: u32, size: u32) -> u32 {
    let word = e.mem.alloc(4);
    e.mem.set_u32(word, 0);
    buffer_read(e, buffer, word, size);
    let value = match size {
        1 => u32::from(e.mem.u8(word)),
        2 => u32::from(e.mem.u16(word)),
        _ => e.mem.u32(word),
    };
    e.mem.free(word);
    value
}

/// `BGSLoadGameBuffer::LoadFormID` (`008648a0`), cast to `target` as the
/// callers do (`004839c0`, then `__RTDynamicCast` from the `TESForm` type).
fn buffer_read_form(e: &mut Engine, buffer: u32, target: u32) -> u32 {
    let id = typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    load_cast_form(e, id, target)
}

/// `BGSLoadGameBuffer::LoadVariableSizedValue` (`00864a60`).
fn buffer_read_count(e: &mut Engine, buffer: u32) -> u32 {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32()
}

/// The version the load buffer reads (slot 0 of its vtable).
fn buffer_version(e: &mut Engine, buffer: u32) -> u32 {
    u32::from(e.vcall(buffer, 0, &args![]).u8())
}

/// Appends `item` to the list object `list` (`005ae3d0` / `00905820`).
fn append_item(e: &mut Engine, append: u32, list: u32, item: u32) {
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, item);
    e.call(append, &args![list, slot]);
    e.mem.free(slot);
}

/// Creates the heap list a player field holds when it has none (`0096a2d0`
/// on a new 8-byte block) and stores it at `+offset`.
fn create_list_field(e: &mut Engine, player: u32, offset: u32) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
    )
    .into_ret()
    .u32();
    let list = if block == 0 {
        0
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    };
    e.mem.set_u32(player + offset, list);
}

/// Removes the entries of the embedded list at `head` whose first word is
/// null (they are freed) or that are null, the way the load does after
/// reading it: `0063f7b0` for the first node, `00905330` after the previous
/// one otherwise.
fn purge_dead_entries(e: &mut Engine, head: u32) {
    let mut node = head;
    let mut previous = 0;
    while node != 0 && !list_is_empty(e, node) {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        let mut dead = false;
        if item != 0 {
            if e.mem.u32(item) == 0 {
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(item))
                );
                dead = true;
            }
        } else {
            dead = true;
        }
        if dead {
            if previous != 0 {
                let item_slot = list_item_slot(e, node);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(item_slot)
                    )
                );
                node = list_next(e, previous);
            } else {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            }
        } else {
            previous = node;
            node = list_next(e, node);
        }
    }
}

// Typed from 0095a3b0
/// Reads the player's save data from the load buffer `buffer`
/// (`BGSLoadGameBuffer`, the PC format): the mirror of `fn_009590f0`, with
/// the buffer's version (slot 0 of its vtable) gating the later additions.
/// It stops the sound handle at `+0x77c` first, reads the three actor value
/// arrays and `+0x4ac`, the base class (`008d33f0`), the flagged first-person
/// data (`0084a810`), the player's fields (a changed byte `+0x7c5` clears the
/// NPC's head), then form ids resolved with `004839c0` and
/// `__RTDynamicCast`, and rebuilds the topic list, the lists at `+0x5e4`,
/// `+0xd48`, `+0x87c`, `+0x60c`, `+0x610`, `+0x614`, `+0x618`, `+0xad4`,
/// the quest log, the quest targets and the item array (`+0xdf4`).
/// The exception frame is not translated.
pub fn fn_0095a3b0(e: &mut Engine, this: Ptr<PlayerCharacter>, buffer: u32) {
    let player = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x0095_90d0,
        crate::ai::fields::playercharacter_write_u8_at_e39(
            e,
            crate::word_as(this),
            crate::word_as(1u8)
        )
    );
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_88f0,
        crate::bs_audio::handle::stop(e, crate::word_as(player + 0x77c))
    );
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8d10,
        crate::bs_audio::handle::release(e, crate::word_as(player + 0x77c))
    );
    for base in [0x244u32, 0x378, 0x4b0] {
        for index in 0..0x4du32 {
            buffer_read(e, buffer, player + base + index * 4, 4);
        }
    }
    buffer_read(e, buffer, player + 0x4ac, 4);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_33f0,
        crate::ai::character::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    // The exe's frame (`SUB ESP,0x1f0` under the exception record, then the record link): the
    // flag holder at `EBP-0x134` (+0xcc).
    let wanted = e.with_stack(0x200, |e, frame| {
        let flag_holder = frame.addr() + 0xcc;
        let flags = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(flag_holder)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(flags),
                crate::word_as(0x1000_0000u32)
            )
        )
        .into_ret()
        .bool()
    });
    if wanted {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let statistics = e.global::<u32>(STATISTICS_OBJECT);
        typed_call!(
            crate::save::FAMILY,
            0x0084_a810,
            crate::save::game::bgssaveloadgame_queue_sub_buffer(
                e,
                crate::word_as(statistics),
                crate::word_as(0u32),
                crate::word_as(buffer),
                crate::word_as(base)
            )
        );
    }
    for (offset, size) in [
        (0x64au32, 1u32),
        (0x64d, 1),
        (0x651, 1),
        (0x652, 1),
        (0x654, 4),
        (0x660, 4),
        (0x664, 4),
        (0x668, 4),
        (0x66c, 1),
        (0x6cc, 1),
        (0x6d0, 4),
        (0x6d4, 4),
        (0x6d8, 1),
        (0x6dc, 4),
        (0x6e8, 1),
        (0x681, 1),
    ] {
        buffer_read(e, buffer, player + offset, size);
    }
    let old_byte = e.mem.u8(player + 0x7c5);
    buffer_read(e, buffer, player + 0x7c5, 1);
    if e.mem.u8(player + 0x7c5) != old_byte && e.vcall(player, 0x1d0, &args![]).u32() != 0 {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_d560,
            crate::scripts::lifecycle::tes_npc_clear_head(e, crate::word_as(base))
        );
        let holder = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(holder, 0x468, &args![8u32]);
    }
    buffer_read(e, buffer, player + 0x7c6, 1);
    // The same frame: the position at `EBP-0x1c` (+0x1e4); its words are kept for the map
    // marker below.
    let position = e.with_stack(0x200, |e, frame| {
        let position = frame.addr() + 0x1e4;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        buffer_read(e, buffer, player + 0x6e4, 4);
        buffer_read(e, buffer, position, 0xc);
        [0u32, 4, 8].map(|at| e.mem.u32(position + at))
    });
    for (offset, size) in [
        (0x698u32, 4u32),
        (0x67c, 4),
        (0x738, 4),
        (0x658, 1),
        (0x65c, 4),
        (0x674, 4),
        (0x670, 4),
        (0x75c, 1),
        (0x730, 4),
        (0x790, 4),
        (0x680, 1),
        (0x7c4, 1),
        (0x63c, 4),
        (0x640, 4),
        (0x644, 4),
        (0x200, 4),
        (0x240, 1),
        (0x64e, 1),
        (0x66d, 1),
        (0x794, 4),
    ] {
        buffer_read(e, buffer, player + offset, size);
    }
    buffer_read(e, buffer, VANITY_RESTORED_VALUE, 4);
    for (offset, size) in [
        (0xd6cu32, 4u32),
        (0xd70, 4),
        (0x228, 4),
        (0x22c, 4),
        (0x230, 4),
        (0x234, 4),
        (0x608, 1),
        (0xdf2, 1),
    ] {
        buffer_read(e, buffer, player + offset, size);
    }
    if buffer_version(e, buffer) >= 0xd {
        buffer_read(e, buffer, player + 0x64f, 1);
        buffer_read(e, buffer, player + 0x650, 1);
    }
    if buffer_version(e, buffer) >= 0x10 {
        buffer_read(e, buffer, player + 0x7c7, 1);
    }
    if buffer_version(e, buffer) >= 0x12 {
        buffer_read(e, buffer, player + 0x5f8, 1);
    }
    if buffer_version(e, buffer) >= 0x15 {
        buffer_read(e, buffer, player + 0x1fc, 4);
        buffer_read(e, buffer, player + 0x684, 4);
        for index in 0..5u32 {
            buffer_read(e, buffer, player + 0x744 + index * 4, 4);
        }
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008d_5680,
        crate::ai::operations::invoke_2(
            e,
            crate::word_as(player + CHARACTER_PROGRESSION),
            crate::word_as(buffer)
        )
    );

    // The form ids.
    let quest = buffer_read_form(e, buffer, RTTI_LOAD_QUEST);
    e.mem.set_u32(player + 0x6b8, quest);
    let form = buffer_read_form(e, buffer, RTTI_LOAD_FIRE_NODE);
    e.mem.set_u32(player + 0x73c, form);
    let id = typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let place = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(player + 0x6f4, 0);
    if place != 0 {
        let [x, y, z] = position.map(f32::from_bits);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_2e60,
            crate::ai::player_character_p2::player_character_set_player_map_marker(
                e,
                crate::word_as(this),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                crate::word_as(place)
            )
        );
    }
    let region = buffer_read_form(e, buffer, RTTI_LOAD_REGION);
    e.mem.set_u32(player + 0x760, region);
    let region_data = buffer_read_form(e, buffer, RTTI_LOAD_REGION_DATA);
    if e.mem.u32(player + 0x760) != 0 && region_data != 0 {
        let region = e.mem.u32(player + 0x760);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_37c0,
            crate::dispatch::refs::set_date(e, crate::word_as(region), crate::word_as(region_data))
        );
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(player + 0x208)
        )
    );
    if buffer_version(e, buffer) >= 0x12 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(player + 0x224)
            )
        );
    }
    for offset in [0x638u32, 0x604, 0xd2c, 0xd44] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(player + offset)
            )
        );
    }
    let count = buffer_read_count(e, buffer);
    let mut index = 0;
    while index < count {
        let topic = buffer_read_form(e, buffer, RTTI_LOAD_TOPIC);
        if topic != 0 {
            append_item(e, LIST_APPEND, player + 0x6a8, topic);
        }
        index += 1;
    }
    e.call(0x0061_a5a0, &args![1u32, player + 0x6a8]);
    let count = buffer_read_count(e, buffer);
    let mut index = 0;
    while index < count {
        let form = buffer_read_form(e, buffer, RTTI_LOAD_LIST_05E4);
        if form != 0 {
            append_item(e, 0x0090_5820, player + 0x5e4, form);
        }
        index += 1;
    }
    let count = buffer_read_count(e, buffer);
    typed_call!(
        crate::ai::FAMILY,
        0x006f_2290,
        crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(
            e,
            crate::word_as(player + 0xdf4),
            crate::word_as(count),
            crate::word_as(1u32)
        )
    );
    let mut index = 0;
    while index < count {
        let slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(
                e,
                crate::word_as(player + 0xdf4),
                crate::word_as(index)
            )
        )
        .into_ret()
        .u32();
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
        )
        .into_ret()
        .u32();
        let entry = if block == 0 {
            0
        } else {
            typed_call!(
                crate::forms::FAMILY,
                0x0076_b630,
                crate::forms::lifecycle::item_change_item_change_ov3(e, crate::word_as(block))
            )
            .addr()
        };
        e.mem.set_u32(slot, entry);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_ee00,
            crate::forms::inventory_stacks::load_stack_buffer(
                e,
                crate::word_as(entry),
                crate::word_as(buffer)
            )
        );
        index += 1;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0096_9110,
        crate::ai::playercharacter_p4::player_character_reset_rock_it_ammo_weight(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );
    e.call(0x0096_7290, &args![this]);

    // The list at +0xd48 (items of a form pointer and two bytes).
    let count = buffer_read_count(e, buffer);
    if count != 0 {
        create_list_field(e, player, 0xd48);
        let mut index = 0;
        while index < count {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
            )
            .into_ret()
            .u32();
            let entry = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_81b0,
                    crate::forms::lifecycle::bgsdestructibleobjectform_initialize_field_4(
                        e,
                        crate::word_as(block)
                    )
                )
                .addr()
            };
            typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(entry)
                )
            );
            buffer_read(e, buffer, entry + 4, 1);
            buffer_read(e, buffer, entry + 5, 1);
            let list = e.mem.u32(player + 0xd48);
            append_item(e, LIST_APPEND, list, entry);
            index += 1;
        }
    }
    // The perk list (+0x87c).
    let count = buffer_read_count(e, buffer);
    let mut index = 0;
    while index < count {
        let entry = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
        )
        .into_ret()
        .u32();
        let form = buffer_read_form(e, buffer, RTTI_LOAD_PERK);
        e.mem.set_u32(entry, form);
        buffer_read(e, buffer, entry + 4, 1);
        append_item(e, LIST_APPEND, player + 0x87c, entry);
        index += 1;
    }
    purge_dead_entries(e, player + 0x87c);
    // The list at +0x60c.
    let count = buffer_read_count(e, buffer);
    if count != 0 {
        if e.mem.u32(player + 0x60c) != 0 {
            let list = e.mem.u32(player + 0x60c);
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
        } else {
            create_list_field(e, player, 0x60c);
        }
        let mut index = 0;
        while index < count {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
            )
            .into_ret()
            .u32();
            let entry = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0078_d900,
                    crate::interface::interface_ranges::fn_0078d900(e, crate::word_as(block))
                )
                .addr()
            };
            buffer_read(e, buffer, entry, 4);
            buffer_read(e, buffer, entry + 4, 4);
            typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(entry + 8)
                )
            );
            let list = e.mem.u32(player + 0x60c);
            append_item(e, LIST_APPEND, list, entry);
            index += 1;
        }
    }
    // The list at +0x610: the old entries are freed first.
    if e.mem.u32(player + 0x610) != 0 {
        let list = e.mem.u32(player + 0x610);
        let mut node = list;
        while node != 0 {
            let item_slot = list_item_slot(e, node);
            let item = e.mem.u32(item_slot);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(item))
            );
            node = list_next(e, node);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
    }
    if e.mem.u32(player + 0x610) != 0 {
        let list = e.mem.u32(player + 0x610);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
    }
    let count = buffer_read_count(e, buffer);
    if count != 0 {
        if e.mem.u32(player + 0x610) == 0 {
            create_list_field(e, player, 0x610);
        }
        let mut index = 0;
        while index < count {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
            )
            .into_ret()
            .u32();
            let entry = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_3f50,
                    crate::interface::blackjack_menu::fn_00733f50(e, crate::word_as(block))
                )
                .addr()
            };
            buffer_read(e, buffer, entry, 4);
            buffer_read(e, buffer, entry + 4, 4);
            buffer_read(e, buffer, entry + 8, 2);
            let list = e.mem.u32(player + 0x610);
            append_item(e, LIST_APPEND, list, entry);
            index += 1;
        }
    }
    if e.global::<u32>(LOADED_PERK_FLAG) != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_9ac0,
            crate::ai::playercharacter_p4::fn_00969ac0(e, crate::word_as(this))
        );
    }
    // The lists at +0x614 and +0x618 hold objects that are destroyed
    // through their slot 0x10 before the list is rebuilt.
    for list_offset in [0x614u32, 0x618] {
        if e.mem.u32(player + list_offset) != 0 {
            let mut node = e.mem.u32(player + list_offset);
            while node != 0 {
                let item_slot = list_item_slot(e, node);
                let item = e.mem.u32(item_slot);
                if item != 0 {
                    e.vcall(item, 0x10, &args![1u32]);
                }
                node = list_next(e, node);
            }
            let list = e.mem.u32(player + list_offset);
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
        }
        if e.mem.u32(player + list_offset) != 0 {
            let list = e.mem.u32(player + list_offset);
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
        }
        let count = buffer_read_count(e, buffer);
        if count != 0 {
            if e.mem.u32(player + list_offset) == 0 {
                create_list_field(e, player, list_offset);
            }
            let mut index = 0;
            while index < count {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0xbcu32))
                )
                .into_ret()
                .u32();
                if block != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0059_a370,
                        crate::forms::caravan::card_construct(e, crate::word_as(block))
                    );
                }
                let object = buffer_read_form(e, buffer, RTTI_LOAD_EFFECT_ITEM);
                let list = e.mem.u32(player + list_offset);
                append_item(e, LIST_APPEND, list, object);
                index += 1;
            }
        }
    }
    for offset in [0x61cu32, 0x620, 0x624, 0x628, 0x62c] {
        buffer_read(e, buffer, player + offset, 4);
    }
    // The quest log and the quest targets.
    let count = buffer_read_count(e, buffer);
    let mut index = 0;
    while index < count {
        let quest = buffer_read_form(e, buffer, RTTI_LOAD_QUEST);
        let stage_done = buffer_read_value(e, buffer, 1);
        let stage = buffer_read_value(e, buffer, 1);
        if quest != 0 {
            let entry = typed_call!(
                crate::forms::FAMILY,
                0x0060_db40,
                crate::forms::record_values::query_stage_list(
                    e,
                    crate::word_as(quest),
                    crate::word_as(stage_done)
                )
            )
            .into_ret()
            .u32();
            if entry != 0 {
                let item = typed_call!(
                    crate::scripts::FAMILY,
                    0x0060_f2c0,
                    crate::scripts::quest_records::stage_find_item(
                        e,
                        crate::word_as(entry),
                        crate::word_as(stage)
                    )
                )
                .into_ret()
                .u32();
                if item != 0 {
                    append_item(e, 0x0090_5820, player + 0x6b0, item);
                }
            }
        }
        index += 1;
    }
    let count = buffer_read_count(e, buffer);
    let mut index = 0;
    while index < count {
        let quest = buffer_read_form(e, buffer, RTTI_LOAD_QUEST);
        let delta = buffer_read_value(e, buffer, 4);
        if quest != 0 {
            let target = typed_call!(
                crate::scripts::FAMILY,
                0x0060_c8e0,
                crate::scripts::quest::fn_0060c8e0(e, crate::word_as(quest), crate::word_as(delta))
            )
            .into_ret()
            .u32();
            if target != 0 {
                append_item(e, 0x0090_5820, player + 0x6bc, target);
            }
        }
        index += 1;
    }
    let progress = e.mem.u32(player + 0x210);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6a90,
        crate::magic::active_effect::active_effect_load_active_effect_list(
            e,
            crate::word_as(buffer),
            crate::word_as(progress)
        )
    );
    let group_id = buffer_read_value(e, buffer, 4);
    if group_id != 0 {
        let holder = e.global::<u32>(COMBAT_HOLDER);
        let group = typed_call!(
            crate::ai::FAMILY,
            0x0099_1d60,
            crate::ai::combat_behavior::query_offset(
                e,
                crate::word_as(holder),
                crate::word_as(group_id)
            )
        )
        .addr();
        e.mem.set_u32(player + 0xd64, group);
    }
    if buffer_version(e, buffer) >= 8 {
        let first = buffer_read_value(e, buffer, 4);
        let second = buffer_read_value(e, buffer, 4);
        typed_call!(
            crate::ai::FAMILY,
            0x008d_1d10,
            crate::ai::run_008d1b30::set_values(e, crate::word_as(first), crate::word_as(second))
        );
    }
    if buffer_version(e, buffer) >= 0x16 {
        let count = buffer_read_count(e, buffer);
        let mut index = 0;
        while index < count {
            let entry = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
            )
            .into_ret()
            .u32();
            let form = buffer_read_form(e, buffer, RTTI_LOAD_PERK);
            e.mem.set_u32(entry, form);
            buffer_read(e, buffer, entry + 4, 1);
            append_item(e, LIST_APPEND, player + 0xad4, entry);
            index += 1;
        }
        purge_dead_entries(e, player + 0xad4);
    }
    if buffer_version(e, buffer) >= 0x17 {
        let hardcore_flag = 1u32;
        // The same frame: the hardcore byte at `EBP-0x11d` (+0xe3), the enabled byte at
        // `EBP-0x11e` (+0xe2).
        let (hardcore, enabled) = e.with_stack(0x200, |e, frame| {
            let (hardcore_at, enabled_at) = (frame.addr() + 0xe3, frame.addr() + 0xe2);
            e.mem.set_u8(hardcore_at, 0);
            e.mem.set_u8(enabled_at, hardcore_flag as u8);
            buffer_read(e, buffer, hardcore_at, 1);
            buffer_read(e, buffer, enabled_at, 1);
            (u32::from(e.mem.u8(hardcore_at)), e.mem.u8(enabled_at))
        });
        typed_call!(
            crate::ai::FAMILY,
            0x0096_9e90,
            crate::ai::playercharacter_p4::player_character_set_hardcore(
                e,
                crate::word_as(this),
                crate::word_as(hardcore),
                crate::word_as(1u32)
            )
        );
        if enabled == 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x005d_e9b0,
                crate::scripts::fields::tesscriptfunctions_write_u8_at_e38(e, crate::word_as(this))
            );
        }
    }
    if buffer_version(e, buffer) >= 0x19 {
        buffer_read(e, buffer, player + 0x66e, 1);
    }
    if buffer_version(e, buffer) >= 0x1a {
        for index in 0..8u32 {
            let id = buffer_read_value(e, buffer, 4);
            let form = if id != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(id))
                )
                .into_ret()
                .u32()
            } else {
                0
            };
            typed_call!(
                crate::forms::FAMILY,
                0x004b_fb70,
                crate::forms::file_records::inventorychanges_update_hot_key_table_set(
                    e,
                    crate::word_as(this),
                    crate::word_as(index),
                    crate::word_as(form)
                )
            );
        }
        let holder = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if holder != 0 {
            let holder = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            if e.vcall(holder, 0x148, &args![]).u32() != 0 {
                let holder = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                e.vcall(holder, 0x168, &args![0u32]);
                let first = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                let second = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                let entry = e.vcall(first, 0x148, &args![]).u32();
                let modded = e.call(0x004b_da70, &args![entry, 2u32]).u8();
                let entry = e.vcall(second, 0x148, &args![]).u32();
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                e.vcall(player, 0x3ec, &args![form, 0u32, u32::from(modded), 1u32]);
            }
        }
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0094_62c0,
        crate::ai::player_character::player_character_ammo_swap_helper(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    if buffer_version(e, buffer) >= 0x1b {
        typed_call!(
            crate::scripts::FAMILY,
            0x005a_aaf0,
            crate::scripts::tesscript::script_load_pending_references(e, crate::word_as(buffer))
        );
    }
}

/// Plays the heartbeat sound `name` on the player's sound handle (`+0x77c`):
/// asks the audio singleton (`00453a70`) for a handle by name
/// (`00ad7550`, 0x31), assigns it (`00418900`), releases the temporary
/// (`00483710`) and plays it (`00ad8830(true)`).
fn play_heartbeat(e: &mut Engine, player: u32, name: u32) {
    e.with_stack(12, |e, handle| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let found = e
            .call(0x00ad_7550, &args![audio, handle, name, 0x31u32])
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(player + 0x77c),
                crate::word_as(found)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(player + 0x77c), crate::word_as(1u32))
        );
    });
}

// Typed from 0095c0a0
/// The last pass of loading the player in the buffer format (the mirror of
/// the id resolution of `fn_00958990`): `008d34b0(buffer)`, then the form
/// ids at `+0x208` and `+0x224` (from version 0x12) go through `0084aa90` of
/// the object `011ddf38` and a cast, the forms at `+0x638`, `+0x604`,
/// `+0xd2c`, `+0xd44` are resolved with `004839c0` and a cast (null stays
/// null), the list at `+0xd48` is resolved and purged of entries that do not
/// resolve to a base object (`007af430`), the list at `+0x60c` is resolved
/// and each target flagged (`00564db0(true)`), then `0095f590` (controls
/// byte `+0x680`), `00806b00(buffer, +0x210)`, the perks (`005eb980`) and the
/// matrix `011a9448` for the camera node. The ratio of actor value `0x10`
/// (slots `0xc` and `0x20` of the `ActorValueOwner`) starts the
/// `UIHealthHeartbeatALP` or `BLP` sound when it is below the two settings.
/// Finally, when the buffer's flags (`00428110`, `0042ce30`) say so,
/// `006047c0` on the base object and slot `0x464` of the process.
/// The exception frame is not translated.
pub fn fn_0095c0a0(e: &mut Engine, this: Ptr<PlayerCharacter>, buffer: u32) {
    let player = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_34b0,
        crate::ai::character::forward_8abc40(e, crate::word_as(this), crate::word_as(buffer))
    );
    let statistics = e.global::<u32>(STATISTICS_OBJECT);
    let old_id = e.mem.u32(player + 0x208);
    let resolved = typed_call!(
        crate::save::FAMILY,
        0x0084_aa90,
        crate::save::game::fn_0084aa90(e, crate::word_as(statistics), crate::word_as(old_id))
    )
    .into_ret()
    .u32();
    let form = if resolved == 0 {
        0
    } else {
        load_cast_form(e, resolved, RTTI_RESOLVE_0208)
    };
    e.mem.set_u32(player + 0x208, form);
    if buffer_version(e, buffer) >= 0x12 {
        let old_id = e.mem.u32(player + 0x224);
        let resolved = typed_call!(
            crate::save::FAMILY,
            0x0084_aa90,
            crate::save::game::fn_0084aa90(e, crate::word_as(statistics), crate::word_as(old_id))
        )
        .into_ret()
        .u32();
        let form = if resolved == 0 {
            0
        } else {
            load_cast_form(e, resolved, RTTI_RESOLVE_0208)
        };
        e.mem.set_u32(player + 0x224, form);
    }
    for (offset, target) in [
        (0x638u32, RTTI_LOAD_FORM_0604),
        (0x604, RTTI_LOAD_FORM_0604),
        (0xd2c, RTTI_RESOLVE_0D2C),
        (0xd44, RTTI_RESOLVE_0D2C),
    ] {
        let id = e.mem.u32(player + offset);
        let form = if id == 0 {
            0
        } else {
            load_cast_form(e, id, target)
        };
        e.mem.set_u32(player + offset, form);
    }
    // The list at +0xd48: resolve every entry, drop the ones without a base.
    let mut node = e.mem.u32(player + 0xd48);
    let mut previous = 0;
    while node != 0 && !list_is_empty(e, node) {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        let mut dead = false;
        if item == 0 {
            dead = true;
        } else {
            let id = e.mem.u32(item);
            let form = if id == 0 {
                0
            } else {
                load_cast_form(e, id, RTTI_RESOLVE_0D2C)
            };
            e.mem.set_u32(item, form);
            if form == 0 || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form)) == 0 {
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(item))
                );
                dead = true;
            }
        }
        if dead {
            if previous != 0 {
                let item_slot = list_item_slot(e, node);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(item_slot)
                    )
                );
                node = list_next(e, previous);
            } else {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            }
        } else {
            previous = node;
            node = list_next(e, node);
        }
    }
    // The list at +0x60c: resolve the target of every entry.
    let mut node = e.mem.u32(player + 0x60c);
    while node != 0 {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        if item != 0 {
            let id = e.mem.u32(item + 8);
            let form = if id == 0 {
                0
            } else {
                load_cast_form(e, id, RTTI_LOAD_FORM_0604)
            };
            e.mem.set_u32(item + 8, form);
            if form != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_4db0,
                    crate::cell_refs::refr_lifecycle::set_targeted(
                        e,
                        crate::word_as(form),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        node = list_next(e, node);
    }
    let disabled = e.mem.u8(player + 0x680);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_f590,
        crate::ai::methods::player_character_set_controls_disabled(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(disabled))
        )
    );
    let progress = e.mem.u32(player + 0x210);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6b00,
        crate::magic::active_effect::fn_00806b00(
            e,
            crate::word_as(buffer),
            crate::word_as(progress)
        )
    );
    let mut node = player + 0x87c;
    while node != 0 {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        if item != 0 && e.mem.u32(item) != 0 {
            let perk = e.mem.u32(item);
            let rank = u32::from(e.mem.u8(item + 4));
            typed_call!(
                crate::forms::FAMILY,
                0x005e_b980,
                crate::forms::record_values::bgsperk_invoke_entry_rank(
                    e,
                    crate::word_as(perk),
                    crate::word_as(this),
                    crate::word_as(rank),
                    crate::word_as(0u32)
                )
            );
        }
        node = list_next(e, node);
    }
    let camera_node = e.global::<u32>(NODE_CAMERA_1ST_SLOT);
    if camera_node != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(camera_node),
                crate::word_as(LOAD_3D_MATRIX)
            )
        );
    }
    let owner = player + ACTOR_VALUE_OWNER;
    let current = e.vcall(owner, 0xc, &args![0x10u32]).f64();
    let maximum = e.vcall(owner, 0x20, &args![0x10u32]).f64();
    let ratio = (current / maximum) as f32;
    let upper = setting_float(e, HEARTBEAT_UPPER_SETTING);
    let lower = setting_float(e, HEARTBEAT_LOWER_SETTING);
    let above_upper = upper < ratio;
    let above_lower = lower < ratio;
    if !above_upper && above_lower {
        play_heartbeat(e, player, HEARTBEAT_SOUND_ALP);
    } else if lower >= ratio {
        play_heartbeat(e, player, HEARTBEAT_SOUND_BLP);
    }
    if e.vcall(player, 0x1d0, &args![]).u32() != 0 {
        // The exe's frame (`SUB ESP,0x90` under the exception record, then the record link): the
        // flag holders at `EBP-0x5c` (+0x44) and `EBP-0x60` (+0x40).
        e.with_stack(0xa0, |e, frame| {
            let flags = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_8110,
                crate::extra_data::classes::save_kind_to(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(frame.addr() + 0x44)
                )
            )
            .into_ret()
            .u32();
            let first = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_80f0,
                crate::extra_data::classes::has_any(
                    e,
                    crate::word_as(flags),
                    crate::word_as(0x0800_0020u32)
                )
            )
            .into_ret()
            .bool();
            if !first {
                let flags = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce30,
                    crate::extra_data::classes::buffer_flags_to(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(frame.addr() + 0x40)
                    )
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_80f0,
                    crate::extra_data::classes::has_any(
                        e,
                        crate::word_as(flags),
                        crate::word_as(0x0800_0020u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    let base = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    e.call(0x0060_47c0, &args![base, this, 1u32, 1u32, 0u32, 1u32]);
                    let process = process_of(e, this);
                    if process != 0 && e.vcall(process, 0x478, &args![]).bool() {
                        e.vcall(process, 0x464, &args![this]);
                    }
                }
            }
        });
    }
}

// Typed from 0095c9c0
/// Resets the player to its start state before a revert (`Revert` of the
/// save game): `008d34f0`, the first-person animation (`0049bb70`) when the
/// buffer's flags (`0042ce30`) have bit `0x10000000`, the biped
/// (`00c81db0`), the field of view (`00567490(1.0)`) with bit `0x10`, the
/// globals (`011e0784`, `011e078c`, vanity, camera values), the player's
/// bytes and words, the lists (`00470470` on `+0x610`, `+0x614`, `+0x618`,
/// the global `011e0ae8`, `+0x84c`, `+0x6a8`, `+0x6bc`, `+0x6b0`, `+0x5e4`,
/// `+0x6c4`), the modifier arrays, the objects of the lists at `+0x60c`,
/// `+0x87c`, `+0xad4`, the map marker, and finally the quest topics are
/// rebuilt from the list `004612e0` (`011c3f2c`) with `00619410`.
/// The exception frame is not translated.
pub fn fn_0095c9c0(e: &mut Engine, this: Ptr<PlayerCharacter>, buffer: u32) {
    let player = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_34f0,
        crate::ai::character::reset(e, crate::word_as(this), crate::word_as(buffer))
    );
    // The exe's frame (`SUB ESP,0x44` under `EBP`): the flag holders at `EBP-0x20` (+0x24) and
    // `EBP-0x24` (+0x20).
    let wanted = e.with_stack(0x44, |e, frame| {
        let flags = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce30,
            crate::extra_data::classes::buffer_flags_to(
                e,
                crate::word_as(buffer),
                crate::word_as(frame.addr() + 0x24)
            )
        )
        .into_ret()
        .u32();
        let wanted = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(flags),
                crate::word_as(0x1000_0000u32)
            )
        )
        .into_ret()
        .bool();
        if wanted && e.mem.u32(player + 0x690) != 0 {
            let animation = e.mem.u32(player + 0x690);
            typed_call!(
                crate::animation::FAMILY,
                0x0049_bb70,
                crate::animation::bs_group::fn_0049bb70(
                    e,
                    crate::word_as(animation),
                    crate::word_as(buffer)
                )
            );
        }
        let biped = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_1db0,
            crate::havok::blend::fn_00c81db0(e, crate::word_as(biped), crate::word_as(0u32))
        );
        let flags = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce30,
            crate::extra_data::classes::buffer_flags_to(
                e,
                crate::word_as(buffer),
                crate::word_as(frame.addr() + 0x20)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(0x10u32))
        )
        .into_ret()
        .bool()
    });
    if wanted {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7490,
            crate::cell_refs::refr_models::fn_00567490(
                e,
                crate::word_as(this),
                crate::word_as(1.0f32)
            )
        );
    }
    e.set_global(SAVED_FORM_011E0784, 0u32);
    e.set_global(SAVED_FORM_011E078C, 0u32);
    e.inline_helper()
        .call(0x0095_00a0, &engine_core::args![this]);
    e.mem.set_u8(player + 0x608, 0);
    e.set_global(VANITY_VALUE_07DC, 0.0f32);
    e.set_global(CAMERA_VALUE_0768, 0.0f32);
    let minus_one = e.global::<f32>(MINUS_ONE_FLOAT);
    e.set_global(INVENTORY_ALPHA_SAVE, minus_one);
    e.set_global(IRON_SIGHTS_SKIP_FLAG, 0u8);
    e.set_global(CAMERA_WORD_0788, 0u32);
    e.mem.set_u8(player + 0x66e, 1);
    e.mem.set_u8(player + 0x64a, 0);
    e.mem.set_u8(player + 0x64c, 0);
    e.mem.set_u32(player + 0xd64, 0);
    e.mem.set_u32(player + 0xd68, 0);
    e.mem.set_f32(player + 0xd6c, 0.0);
    e.mem.set_f32(player + 0xd70, 0.0);
    for offset in [0x798u32, 0x799, 0x79a, 0x79b, 0x681] {
        e.mem.set_u8(player + offset, 0);
    }
    e.mem.set_u8(player + 0x75d, 1);
    let default_value = e.global::<f32>(DEFAULT_TIMER_VALUE);
    e.mem.set_f32(player + 0x684, default_value);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_2d00,
        crate::cell_refs::fields::tesobjectrefr_test_bit_2_at_28(e, crate::word_as(buffer))
    )
    .into_ret()
    .bool()
    {
        e.mem.set_u8(player + 0x7c5, 0);
    }
    for offset in [0x7c6u32, 0x7c7, 0x5f8, 0x680, 0x64d, 0x64e, 0x64f, 0x650] {
        e.mem.set_u8(player + offset, 0);
    }
    e.set_global(CAMERA_SWITCH_FLAG_011F21D0, 0u8);
    e.mem.set_u8(player + 0x7c7, 0);
    let first = setting_float(e, VIEW_OFFSET_SETTING_A);
    e.mem.set_f32(player + 0x670, first);
    let second = setting_float(e, VIEW_OFFSET_SETTING_B);
    e.mem.set_f32(player + 0x674, second);
    e.mem.set_u32(player + 0x228, 0);
    e.mem.set_f32(player + 0x22c, 0.0);
    e.mem.set_u32(player + 0x230, 0);
    e.mem.set_f32(player + 0x234, 0.0);
    e.mem.set_u8(player + 0x608, 0);
    e.mem.set_u8(player + 0xdf2, 0);
    e.mem.set_u32(player + 0x654, 0);
    e.mem.set_f32(player + 0x6e4, 0.0);
    for index in 0..5u32 {
        e.mem.set_u32(player + 0x744 + index * 4, 0);
    }
    for offset in [0x610u32, 0x614, 0x618] {
        let list = e.mem.u32(player + offset);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
    }
    for offset in [0x61cu32, 0x620, 0x624, 0x628, 0x62c, 0x1fc] {
        e.mem.set_u32(player + offset, 0);
    }
    e.mem.set_f32(player + 0x684, default_value);
    e.mem.set_u32(player + 0x790, 0);
    typed_call!(
        crate::save::FAMILY,
        0x0085_1d10,
        crate::save::manager::fn_00851d10(e, crate::word_as(this))
    );
    e.mem.set_f32(player + 0x4ac, 0.0);
    for index in 0..0x4du32 {
        e.mem.set_f32(player + 0x244 + index * 4, 0.0);
        e.mem.set_f32(player + 0x378 + index * 4, 0.0);
        e.mem.set_f32(player + 0x4b0 + index * 4, 0.0);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(0x011e_0ae8u32))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0085_1d10,
        crate::save::manager::fn_00851d10(e, crate::word_as(this))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_1280,
        crate::ai::methods::playercharacter_release(e, crate::word_as(this))
    );
    for offset in [0x84cu32, 0x6a8, 0x6bc, 0x6b0, 0x5e4, 0x6c4] {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(player + offset))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0096_90a0,
        crate::ai::playercharacter_p4::player_character_clear_rock_it_ammo(e, crate::word_as(this))
    );
    e.call(0x0096_7290, &args![this]);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_56a0,
        crate::ai::operations::invoke_3(
            e,
            crate::word_as(player + CHARACTER_PROGRESSION),
            crate::word_as(buffer)
        )
    );
    e.mem.set_u32(player + 0x208, 0);
    e.mem.set_u32(player + 0x224, 0);
    e.mem.set_u32(player + 0x1f0, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_2f90,
        crate::ai::methods::player_character_remove_player_map_marker(e, crate::word_as(this))
    );
    e.mem.set_u32(player + 0x604, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0010,
        crate::ai::records::set_player_character_b_chargen(
            e,
            crate::word_as(this),
            crate::word_as(0u8)
        )
    );
    // The list at +0x60c: free the objects, then the list itself.
    while e.mem.u32(player + 0x60c) != 0 {
        let list = e.mem.u32(player + 0x60c);
        let item_slot = list_item_slot(e, list);
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let list = e.mem.u32(player + 0x60c);
        let item_slot = list_item_slot(e, list);
        let item = e.mem.u32(item_slot);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        let list = e.mem.u32(player + 0x60c);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    let list = e.mem.u32(player + 0x60c);
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32))
        );
    }
    e.mem.set_u32(player + 0x60c, 0);
    for (list_head, first_extra, extra_count) in
        [(0x87cu32, 0x884u32, 0x4au32), (0xad4, 0xadc, 0x4a)]
    {
        let mut node = player + list_head;
        while node != 0 {
            let item_slot = list_item_slot(e, node);
            let item = e.mem.u32(item_slot);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(item))
            );
            node = list_next(e, node);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(player + list_head))
        );
        for index in 0..extra_count {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(
                    e,
                    crate::word_as(player + first_extra + index * 8)
                )
            );
        }
    }
    let name_buffer = e.mem.u32(player + 0x1ec);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(name_buffer))
    );
    e.mem.set_u32(player + 0x1ec, 0);
    e.mem.set_u8(player + 0xe38, 1);
    e.mem.set_u32(player + 0xe0c, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x008b_bbf0,
        crate::ai::actor_p6::set_sighting_node(e, crate::word_as(this), crate::word_as(0u32))
    );
    let progress = e.mem.u32(player + 0x210);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6ba0,
        crate::magic::active_effect::active_effect_revert_active_effect_list(
            e,
            crate::word_as(buffer),
            crate::word_as(progress)
        )
    );
    let holder = e.global::<u32>(0x011c_3f2c);
    let mut node = e.call(0x0046_12e0, &args![holder]).u32();
    while node != 0 {
        let item_slot = list_item_slot(e, node);
        let item = e.mem.u32(item_slot);
        if item != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0061_9410,
                crate::forms::methods::testopic_get_offset(e, crate::word_as(item))
            )
            .into_ret()
            .bool()
        {
            append_item(e, LIST_APPEND, player + 0x6a8, item);
        }
        node = list_next(e, node);
    }
    let head = typed_call!(
        crate::forms::FAMILY,
        0x0046_4e30,
        crate::forms::fields::tesdatahandler_member_address_at_6a8(e, crate::word_as(this))
    )
    .addr();
    e.call(0x0061_a5a0, &args![1u32, head]);
    typed_call!(
        crate::ai::FAMILY,
        0x0094_7d10,
        crate::ai::player_character::fn_00947d10(e, crate::word_as(this))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0094_8050,
        crate::ai::player_character::player_character_clear_map_marker_struct_list(
            e,
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0052_4d70,
        crate::forms::file_records::tesobjectweap_clear_offset(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005a_ae20, crate::scripts::tesscript::fn_005aae20(e); words buffer);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0094_c6c0,
            player_character_spell_learned(Ptr<PlayerCharacter>, Ptr)
        ),
        entry!(0x0094_c800, fn_0094c800(Ptr, u32, u32, Ptr, u8) -> u8),
        entry!(0x0094_c950, fn_0094c950(Ptr<PlayerCharacter>, Ptr)),
        entry!(0x0094_cae0, fn_0094cae0(Ptr<PlayerCharacter>, Ptr)),
        entry!(
            0x0094_dbe0,
            player_character_return_to_last_known_good_position(Ptr<PlayerCharacter>, bool)
        ),
        entry!(
            0x0094_e1d0,
            player_character_load_3d(Ptr<PlayerCharacter>, u8) -> u32
        ),
        entry!(
            0x0094_ed40,
            player_character_export_progress_data(Ptr<PlayerCharacter>, i32)
        ),
        entry!(
            0x0094_fd30,
            player_character_reward_karma(Ptr<PlayerCharacter>, i32)
        ),
        entry!(
            0x0095_0660,
            player_character_resurrect(Ptr<PlayerCharacter>, u32, u32, u32)
        ),
        entry!(
            0x0095_0c20,
            player_character_clone_inventory_3d(Ptr<PlayerCharacter>, u8)
        ),
        entry!(0x0095_1940, fn_00951940(Ptr, u32)),
        entry!(0x0095_1a10, fn_00951a10(Ptr<PlayerCharacter>, u8)),
        entry!(0x0095_2290, fn_00952290(Ptr<PlayerCharacter>)),
        entry!(0x0095_27b0, fn_009527b0(Ptr<PlayerCharacter>, u32)),
        entry!(0x0095_2b30, fn_00952b30(Ptr<PlayerCharacter>) -> u32),
        entry!(
            0x0095_2c30,
            player_character_check_for_quest_target_update(Ptr<PlayerCharacter>, u32)
        ),
        entry!(
            0x0095_2e60,
            player_character_set_player_map_marker(Ptr<PlayerCharacter>, f32, f32, f32, u32)
        ),
        entry!(
            0x0095_3060,
            player_character_focus_on_actor(Ptr<PlayerCharacter>, u32, f32, u8)
        ),
        entry!(0x0095_3ff0, fn_00953ff0(Ptr<PlayerCharacter>, u32, u32, u8)),
        entry!(
            0x0095_4610,
            fn_00954610(Ptr<PlayerCharacter>, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0095_4a70, fn_00954a70(Ptr, u32, u8) -> u8),
        entry!(0x0095_4d40, fn_00954d40(Ptr<PlayerCharacter>, u32) -> u16),
        entry!(0x0095_5620, fn_00955620(Ptr<PlayerCharacter>, u32)),
        entry!(0x0095_6f70, fn_00956f70(Ptr<PlayerCharacter>, u32, u32)),
        entry!(0x0095_8990, fn_00958990(Ptr<PlayerCharacter>, u32, u32)),
        entry!(0x0095_90f0, fn_009590f0(Ptr<PlayerCharacter>, u32)),
        entry!(0x0095_a3b0, fn_0095a3b0(Ptr<PlayerCharacter>, u32)),
        entry!(0x0095_c0a0, fn_0095c0a0(Ptr<PlayerCharacter>, u32)),
        entry!(0x0095_c9c0, fn_0095c9c0(Ptr<PlayerCharacter>, u32)),
    ]
}
