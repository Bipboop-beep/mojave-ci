use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, BSSimpleList, NiPoint3};
use engine_core::units::crt::glue::alloca16_esp;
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

/// The address `offset` bytes into the player.
fn at(this: Ptr<PlayerCharacter>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// `PlayerCharacter::pSingleton`: the global holding the player's pointer.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// `__RTDynamicCast` (cdecl): `(object, vfdelta, source type, target type, is reference)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The `TESForm` type descriptor.
const TYPE_TES_FORM: u32 = 0x0118_3108;
/// The `MagicItem` type descriptor (`MagicItem` cast target of the queued
/// enchantment and eat/drink code).
const TYPE_MAGIC_ITEM: u32 = 0x0118_39b4;
/// The type descriptor the equip code casts to (`0x1183998`).
const TYPE_EQUIPPABLE: u32 = 0x0118_3998;
/// Value pointer of a setting object (`Setting` at `ECX`): a pointer to its
/// `char*`/`float` value.
const SETTING_STRING: u32 = 0x0040_3df0;
const SETTING_FLOAT: u32 = 0x0040_3e20;
/// Deleting destructor `(object, 1)` of a list/object (`operator delete` included).
const SCALAR_DELETE: u32 = 0x0044_59e0;
const LIST_DELETE: u32 = 0x0047_02f0;
/// `BSSimpleList::Clear`-style `(list)`: frees the items of the list.
const LIST_CLEAR_ITEMS: u32 = 0x0047_0470;
/// `ItemChange::ItemChange` `(this, object, count)` (Xbox PDB).
const ITEM_CHANGE_NEW: u32 = 0x004b_c550;
/// `operator new` `(size)`, cdecl.
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `ItemChange::GetHotKey` (Xbox PDB): the hot key index, -1 if none.
const ITEM_CHANGE_GET_HOT_KEY: u32 = 0x004b_d7a0;
/// `ItemChange::HasModEffectActive_ov2` (Xbox PDB) `(this, mod index)`.
const ITEM_CHANGE_HAS_MOD: u32 = 0x004b_da70;
/// `InventoryChanges::GetInventoryChanges` (Xbox PDB), cdecl `(actor)`.
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
/// `InventoryChanges::GetObjectCount` (Xbox PDB) `(changes, object)`.
const INVENTORY_GET_OBJECT_COUNT: u32 = 0x004c_8f30;
/// `InventoryChanges::GetInventoryItem` (Xbox PDB) `(changes, object, flag)`.
const INVENTORY_GET_ITEM: u32 = 0x004d_0650;
/// Looks up the object bound to a hot key: `(table, hot key)`.
const HOT_KEY_TO_OBJECT: u32 = 0x004b_fb30;
/// `TESObjectWEAP::GetCurrentAmmo` (Xbox PDB) `(weapon, player)`.
const WEAPON_GET_CURRENT_AMMO: u32 = 0x0052_5980;
/// `TESObjectWEAP::GetFormClipRounds` (Xbox PDB) `(weapon, flag)`.
const WEAPON_GET_CLIP_ROUNDS: u32 = 0x004f_e160;
/// `(weapon, flag)`: the animation group index of the weapon's attack.
const WEAPON_GET_ATTACK_ANIM_BASE: u32 = 0x0051_e2a0;
/// The player's table of hot keys (`ECX` of [`HOT_KEY_TO_OBJECT`]).
const HOT_KEY_TABLE: u32 = 0x011d_ea3c;
/// `min`-like helper `(a, b)`, cdecl (returns the smaller).
const MIN_COUNT: u32 = 0x004a_8f20;
/// `Actor::QueueEquipObject` (Xbox PDB) `(actor, object, count, 0, 1, 0, 0)`.
const ACTOR_QUEUE_EQUIP_OBJECT: u32 = 0x0088_c650;
/// `Actor::GetAnimGroup` (Xbox PDB) `(actor, index, 0, 0, animation)`.
const ACTOR_GET_ANIM_GROUP: u32 = 0x0089_7910;
/// `TESAnimGroup::GetType` (Xbox PDB), cdecl `(group)`.
const ANIM_GROUP_GET_TYPE: u32 = 0x005f_2440;
/// `Actor::SetAnimAction` (Xbox PDB) `(actor, action, value)`.
const ACTOR_SET_ANIM_ACTION: u32 = 0x008a_73e0;
/// `Actor::PlayAnimGroup`-style `(actor, group)` used after an equip.
const ACTOR_RELEASE_ANIM_GROUP: u32 = 0x008a_8820;
/// `PlayerCharacter::GetAnimation` (Xbox PDB) `(player, first person)`.
const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
/// `Animation::PlayGroup` (Xbox PDB) `(animation, group, 1, -1, -1)`.
const ANIMATION_PLAY_GROUP: u32 = 0x0049_4740;
/// `Animation::BlendOut` (Xbox PDB) `(animation, group, flag)`.
const ANIMATION_BLEND_OUT: u32 = 0x0049_94f0;
/// `(animation, 4)`: the animation's current action value.
const ANIMATION_GET_ACTION: u32 = 0x0049_1040;
/// `CombatProcedureAttackMelee::Initialize` (Xbox PDB) name on the folded
/// body `(item change, 0)`: installs the item change as the process's
/// equipped item.
const PROCESS_SET_EQUIPPED_FOLLOWUP: u32 = 0x006e_cd40;
/// `MagicTarget` helpers (`this` is the `MagicTarget` subobject at +0x94).
const MAGIC_TARGET_ADD_EFFECT_ITEM: u32 = 0x0082_4110;
const MAGIC_TARGET_REFRESH: u32 = 0x0082_55a0;
/// `MagicTarget::UpdateTarget` (Xbox PDB) `(target, float)`.
const MAGIC_TARGET_UPDATE_TARGET: u32 = 0x0082_3c40;
/// `Actor::CastAlchemy` (Xbox PDB) `(actor, item, flag)`.
const ACTOR_CAST_ALCHEMY: u32 = 0x008c_2090;
/// `VATS::GetCount` (Xbox PDB) `(item)` on the item's +0x10 member.
const ITEM_GET_STACK_LIMIT: u32 = 0x005a_e380;
/// Appends an item to a list `(list, &item)`.
const LIST_APPEND: u32 = 0x005a_e3d0;
/// `(list, &item)`: true when the list contains the item.
const LIST_CONTAINS: u32 = 0x005f_65d0;
/// The float the eat/drink code passes to `UpdateTarget`.
const UPDATE_TARGET_VALUE: u32 = 0x0101_3ea4;

/// Number of `TemporaryActorValueModifiers` entries.
const ACTOR_VALUE_MODIFIER_COUNT: u32 = 0x4d;
/// Offset of the `MagicCaster` base (`GetMagicCaster`'s subobject).
const MAGIC_CASTER_OFFSET: u32 = 0x88;
/// Offset of the `MagicTarget` base.
const MAGIC_TARGET_OFFSET: u32 = 0x94;

/// The process object of the player (`this->pCurrentProcess`).
fn process(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    e.get(this, PlayerCharacter::pCurrentProcess).addr()
}

/// Virtual call `slot` of the player's process.
fn process_slot(e: &mut Engine, this: Ptr<PlayerCharacter>, slot: u32, args: &[u32]) -> u32 {
    let process = process(e, this);
    e.vcall(process, slot, args).u32()
}

/// `__RTDynamicCast(object, 0, TESForm type, target, 0)`.
fn dynamic_cast_form(e: &mut Engine, object: u32, target: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(target),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 0095d0b0
/// `PlayerCharacter::AddEatDrinkItem` (Xbox PDB): casts the item at once, or
/// for a form whose virtual at +0x18 answers 7 first queues it on the
/// eat/drink list when fewer than 100 such items are queued. Then it tells
/// the `MagicTarget` base to take the item and update. Always true.
pub fn player_character_add_eat_drink_item(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    item: Ptr,
) -> bool {
    let kind = e.vcall(item.addr(), 0x18, &args![]).u32();
    if kind == 7 {
        let limit = 100;
        if typed_call!(
            crate::ai::FAMILY,
            0x0095_d160,
            crate::ai::player_character_p3::fn_0095d160(e, crate::word_as(this))
        )
        .into_ret()
        .i32()
            < limit
        {
            let list = e.get(this, PlayerCharacter::EatDrinkItems);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), item.addr());
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(list),
                        crate::word_as(slot)
                    )
                );
            });
            typed_call!(
                crate::ai::FAMILY,
                0x008c_2090,
                crate::ai::actor_magic::cast_alchemy(
                    e,
                    crate::word_as(this),
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            );
        }
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_2090,
            crate::ai::actor_magic::cast_alchemy(
                e,
                crate::word_as(this),
                crate::word_as(item),
                crate::word_as(1u32)
            )
        );
    }
    let target = this.byte_add(MAGIC_TARGET_OFFSET);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0082_4110,
        crate::dispatch::unplaced_b_g1::vats_camera::magic_target_update_effects_of_kind(
            e,
            crate::word_as(target),
            crate::word_as(item)
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0082_55a0,
        crate::magic::magic_target_base::evaluate_effect_conditions(e, crate::word_as(target))
    );
    let value: f32 = e.global(UPDATE_TARGET_VALUE);
    typed_call!(
        crate::magic::FAMILY,
        0x0082_3c40,
        crate::magic::magic_target::update_target(e, crate::word_as(target), crate::word_as(value))
    );
    true
}

/// `0095d160`'s fixed frame under `EBP` (`SUB ESP,0x44`), the entries of each of
/// its two `_alloca16` tables (the local at `EBP-8`), and the whole block: the
/// fixed locals, both tables and up to 0xf bytes of alignment pad under each.
const EAT_DRINK_FIXED_LOCALS: u32 = 0x44;
const EAT_DRINK_TABLE_SIZE: u32 = 100;
const EAT_DRINK_FRAME_SIZE: u32 = EAT_DRINK_FIXED_LOCALS + 2 * (EAT_DRINK_TABLE_SIZE * 4) + 0x20;

// Typed from 0095d160
/// Counts the eat/drink items already queued. A first pass counts every
/// listed item whose virtual at +0x18 answers 7; a second pass walks the
/// `MagicTarget` base's list (virtual at +8), keeping up to 100 distinct such
/// items in a table with a per-item count (limited by the item's own stack
/// limit), and the result is the total of the first pass plus the units the
/// second pass added.
///
/// The frame is the exe's: `EBP` is the top of one `with_stack` block of
/// [`EAT_DRINK_FRAME_SIZE`] bytes, the fixed locals sit under it (`SUB ESP,0x44`;
/// the form whose address goes to the list's contains test at `EBP-0x20`) and the
/// two tables come from `_alloca16` (`00ec5ec0`, twice, with the local count
/// `[EBP-8]` = 100 times 4): each is placed where the probe puts it,
/// [`alloca16_esp`] of the `ESP` before the call (first `EBP-0x44`, then the
/// first table), so their addresses and 16-byte alignment are the exe's. The
/// block has room for both tables and both alignment pads; the epilogue's
/// `LEA ESP,[EBP-0x44]` dropping them is the block's end. The `/GS` cookie at
/// `EBP-0x2c` is not written.
pub fn fn_0095d160(e: &mut Engine, this: Ptr<PlayerCharacter>) -> i32 {
    e.with_stack(EAT_DRINK_FRAME_SIZE, |e, block| {
        let ebp = block.addr() + EAT_DRINK_FRAME_SIZE;
        let mut total: i32 = 0;
        let mut node = e.get(this, PlayerCharacter::EatDrinkItems).addr();
        while node != 0 {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let item = e.mem.u32(slot);
                if e.vcall(item, 0x18, &args![]).u32() == 7 {
                    total += 1;
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }

        // Two `_alloca16` tables of 100 dwords: the distinct items and their counts.
        let items = alloca16_esp(ebp - EAT_DRINK_FIXED_LOCALS, EAT_DRINK_TABLE_SIZE * 4);
        let counts = alloca16_esp(items, EAT_DRINK_TABLE_SIZE * 4);
        for i in 0..EAT_DRINK_TABLE_SIZE {
            e.mem.set_u32(items + i * 4, 0);
            e.mem.set_u32(counts + i * 4, 0);
        }
        let target = this.addr() + MAGIC_TARGET_OFFSET;
        let mut node = e.vcall(target, 0x8, &args![]).u32();
        while node != 0 {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let form = if e.mem.u32(slot) == 0 {
                0
            } else {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let object = e.mem.u32(slot);
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object))
            };
            if form != 0 && e.vcall(form, 0x18, &args![]).u32() == 7 {
                let queued = e.get(this, PlayerCharacter::EatDrinkItems).addr() != 0 && {
                    let list = e.get(this, PlayerCharacter::EatDrinkItems);
                    let cell = ebp - 0x20;
                    e.mem.set_u32(cell, form);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005f_65d0,
                        crate::forms::record_values::get_offset(
                            e,
                            crate::word_as(list),
                            crate::word_as(cell)
                        )
                    )
                    .into_ret()
                    .bool()
                };
                if !queued {
                    let mut placed = false;
                    let mut index = 0;
                    while index < EAT_DRINK_TABLE_SIZE && !placed {
                        let entry = e.mem.u32(items + index * 4);
                        if entry == 0 {
                            e.mem.set_u32(items + index * 4, form);
                            e.mem.set_u32(counts + index * 4, 1);
                            total += 1;
                            placed = true;
                        } else if entry == form {
                            let limit = typed_call!(
                                crate::ai::FAMILY,
                                0x005a_e380,
                                crate::ai::vats::vats_get_count(e, crate::word_as(form + 0x10))
                            )
                            .into_ret()
                            .u32();
                            let count = e.mem.u32(counts + index * 4);
                            if count < limit {
                                e.mem.set_u32(counts + index * 4, count + 1);
                                placed = true;
                            }
                        }
                        index += 1;
                    }
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        total
    })
}

/// The part of the equip functions that looks the item's hot key up: if
/// `item` is not the current ammo and has a hot key bound to another object,
/// that object replaces `current`. Returns the (possibly replaced) object.
fn equip_hot_key_replacement(e: &mut Engine, inventory: u32, item: Ptr, current: u32) -> u32 {
    let mut current = current;
    let item_change = typed_call!(
        crate::forms::FAMILY,
        0x004d_0650,
        crate::forms::inventory_stacks::inventory_changes_get_inventory_item(
            e,
            crate::word_as(inventory),
            crate::word_as(item),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let hot_key = typed_call!(
        crate::forms::FAMILY,
        0x004b_d7a0,
        crate::forms::component_queries::item_change_get_hot_key(e, crate::word_as(item_change))
    )
    .into_ret()
    .i32();
    if hot_key >= 0 {
        let hot_key = typed_call!(
            crate::forms::FAMILY,
            0x004b_d7a0,
            crate::forms::component_queries::item_change_get_hot_key(
                e,
                crate::word_as(item_change)
            )
        )
        .into_ret()
        .u32();
        let table = e.global::<u32>(HOT_KEY_TABLE);
        let replacement = typed_call!(
            crate::forms::FAMILY,
            0x004b_fb30,
            crate::forms::component_queries::inventorychanges_query_hot_key_table_entry(
                e,
                crate::word_as(table),
                crate::word_as(hot_key)
            )
        )
        .into_ret()
        .u32();
        if replacement != 0 {
            current = replacement;
        }
    }
    if item_change != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item_change),
                crate::word_as(1u32)
            )
        );
    }
    current
}

/// Builds `ItemChange(object, count)` in a fresh 0xc-byte block, null when
/// the allocation fails.
fn new_item_change(e: &mut Engine, object: u32, count: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c550,
            crate::forms::component_queries::item_change_item_change(
                e,
                crate::word_as(block),
                crate::word_as(object),
                crate::word_as(count)
            )
        )
        .addr()
    }
}

// Typed from 0095d450
/// Equips `item` for the player through the hot key logic. `mode` 0 queues
/// the equip, 1 plays the animation group `item`'s attack base minus 0x17
/// when the actor has it, 2 starts that group and sets animation action
/// 0x11. Returns false when nothing is done (unknown mode, or the same
/// item and count are already equipped). The exception frame is not
/// translated.
pub fn fn_0095d450(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    item: Ptr,
    mode: u32,
    flag: u8,
    use_count: u8,
) -> bool {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let mut current = e.call(WEAPON_GET_CURRENT_AMMO, &args![item, player]).u32();
    let inventory = typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    let _held = typed_call!(
        crate::dispatch::FAMILY,
        0x004c_8f30,
        crate::dispatch::refs::item_count(e, crate::word_as(inventory), crate::word_as(current))
    )
    .into_ret()
    .u32();
    let equipped_before = process_slot(e, this, 0x148, &args![]);
    let mut equipped_change = process_slot(e, this, 0x14c, &args![]);
    typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(0u32))
    );

    if item.addr() != 0 && current != 0 && item.addr() != current {
        current = equip_hot_key_replacement(e, inventory, item, current);
    }
    let mut count = typed_call!(
        crate::dispatch::FAMILY,
        0x004c_8f30,
        crate::dispatch::refs::item_count(e, crate::word_as(inventory), crate::word_as(current))
    )
    .into_ret()
    .u32();

    if equipped_change == 0
        || typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, equipped_change)
        ) != current
    {
        let change = new_item_change(e, current, count);
        process_slot(e, this, 0x168, &args![change]);
        let installed = process_slot(e, this, 0x14c, &args![]);
        typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(installed),
                crate::word_as(0u32)
            )
        );
        equipped_change = change;
    }

    if equipped_before != 0 && equipped_change != 0 {
        let have = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, equipped_change)
        );
        let has_mod = e
            .call(ITEM_CHANGE_HAS_MOD, &args![equipped_before, 2u32])
            .u8();
        let clip = typed_call!(
            crate::forms::FAMILY,
            0x004f_e160,
            crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                e,
                crate::word_as(item),
                crate::word_as(u32::from(has_mod))
            )
        )
        .into_ret()
        .u32();
        if have == clip {
            return false;
        }
        if count
            == typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, equipped_change)
            )
        {
            return false;
        }
    }

    if item.addr() != 0 && current != item.addr() {
        let clip = typed_call!(
            crate::forms::FAMILY,
            0x004f_e160,
            crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                e,
                crate::word_as(item),
                crate::word_as(u32::from(flag))
            )
        )
        .into_ret()
        .u32();
        count = typed_call!(
            crate::forms::FAMILY,
            0x004a_8f20,
            crate::forms::methods::object_get_2(e, crate::word_as(count), crate::word_as(clip))
        )
        .into_ret()
        .u32();
    }

    match mode {
        0 => {
            let mut equip_count = 1u32;
            let process_change = process_slot(e, this, 0x14c, &args![]);
            if process_change != 0 {
                let again = process_slot(e, this, 0x14c, &args![]);
                equip_count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, again))
                    .wrapping_add(1);
            }
            if use_count != 0 {
                equip_count = count;
            }
            typed_call!(
                crate::ai::FAMILY,
                0x0088_c650,
                crate::ai::actor_p2_equip::queue_equip_object(
                    e,
                    crate::word_as(this),
                    crate::word_as(current),
                    crate::word_as(equip_count),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            true
        }
        1 => {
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
            let base = typed_call!(
                crate::forms::FAMILY,
                0x0051_e2a0,
                crate::forms::fallout_shared::weapon_byte_plus_b1(
                    e,
                    crate::word_as(item),
                    crate::word_as(u32::from(flag))
                )
            )
            .into_ret()
            .u32();
            let index = base.wrapping_sub(0x17);
            let group = typed_call!(
                crate::ai::FAMILY,
                0x0089_7910,
                crate::ai::actor_p3::actor_get_anim_group(
                    e,
                    crate::word_as(this),
                    crate::word_as(index),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(animation)
                )
            )
            .into_ret()
            .u16();
            if typed_call!(
                crate::animation::FAMILY,
                0x005f_2440,
                crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group)))
            )
            .into_ret()
            .u32()
                == index
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_8820,
                    crate::ai::actor_ammo::set_word_122(
                        e,
                        crate::word_as(animation),
                        crate::word_as(u32::from(group))
                    )
                );
            }
            true
        }
        2 => {
            let base = typed_call!(
                crate::forms::FAMILY,
                0x0051_e2a0,
                crate::forms::fallout_shared::weapon_byte_plus_b1(
                    e,
                    crate::word_as(item),
                    crate::word_as(u32::from(flag))
                )
            )
            .into_ret()
            .u32();
            let index = base.wrapping_sub(0x17);
            let group = typed_call!(
                crate::ai::FAMILY,
                0x0089_7910,
                crate::ai::actor_p3::actor_get_anim_group(
                    e,
                    crate::word_as(this),
                    crate::word_as(index),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u16();
            if typed_call!(
                crate::animation::FAMILY,
                0x005f_2440,
                crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group)))
            )
            .into_ret()
            .u32()
                == index
            {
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
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_4740,
                    crate::animation::anim_object::play_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(u32::from(group)),
                        crate::word_as(1u32),
                        crate::word_as(-1i32),
                        crate::word_as(-1i32)
                    )
                );
                e.vcall(this.addr(), 0x4b0, &args![u32::from(group), 1u32]);
                let action = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(4u32)
                    )
                )
                .addr();
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_73e0,
                    crate::ai::actor_packages::set_anim_action(
                        e,
                        crate::word_as(this),
                        crate::word_as(0x11u32),
                        crate::word_as(action)
                    )
                );
            }
            true
        }
        _ => false,
    }
}

/// Makes a new `ItemChange(object, count)` the process's equipped item (the
/// process's virtual at +0x168), then lets the process's current item
/// change (virtual at +0x14c) follow up.
fn install_item_change(e: &mut Engine, this: Ptr<PlayerCharacter>, object: u32, count: u32) -> u32 {
    let change = new_item_change(e, object, count);
    process_slot(e, this, 0x168, &args![change]);
    let installed = process_slot(e, this, 0x14c, &args![]);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(installed),
            crate::word_as(0u32)
        )
    );
    change
}

// Typed from 0095d850
/// Equips `item` like [`fn_0095d450`] but also accepts an item that has no
/// current-ammo object when its kind (`00446390`) is 0xa to 0xd, then makes
/// the stack the player carries current and plays or queues the equip.
/// `mode` 2 first starts the attack animation group when the equipped count
/// differs, `mode` 1 afterwards plays or blends the group. Returns false
/// when there is nothing to equip, or the same item and count are already
/// equipped. The exception frame is not translated.
pub fn fn_0095d850(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    item: Ptr,
    mode: u32,
    flag: u8,
) -> bool {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let mut current = e.call(WEAPON_GET_CURRENT_AMMO, &args![item, player]).u32();
    let equipped_before = process_slot(e, this, 0x148, &args![]);
    if current == 0 {
        let is_kind = |e: &mut Engine, kind: u32| {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(item))
            )
            .into_ret()
            .u32()
                == kind
        };
        if is_kind(e, 0xa) || is_kind(e, 0xb) || is_kind(e, 0xc) || is_kind(e, 0xd) {
            current = item.addr();
        }
    }
    if current == 0 {
        return false;
    }
    let inventory = typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if item.addr() != 0 && current != 0 && current != item.addr() {
        current = equip_hot_key_replacement(e, inventory, item, current);
    }
    let mut count = typed_call!(
        crate::dispatch::FAMILY,
        0x004c_8f30,
        crate::dispatch::refs::item_count(e, crate::word_as(inventory), crate::word_as(current))
    )
    .into_ret()
    .u32();

    let equipped_change = process_slot(e, this, 0x14c, &args![]);
    if equipped_change == 0
        || typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, equipped_change)
        ) != current
    {
        install_item_change(e, this, current, count);
    }
    if item.addr() != 0 && current != item.addr() {
        let clip = typed_call!(
            crate::forms::FAMILY,
            0x004f_e160,
            crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                e,
                crate::word_as(item),
                crate::word_as(u32::from(flag))
            )
        )
        .into_ret()
        .u32();
        count = typed_call!(
            crate::forms::FAMILY,
            0x004a_8f20,
            crate::forms::methods::object_get_2(e, crate::word_as(count), crate::word_as(clip))
        )
        .into_ret()
        .u32();
    }

    if mode == 2 && process_slot(e, this, 0x14c, &args![]) != 0 {
        let has_mod = e
            .call(ITEM_CHANGE_HAS_MOD, &args![equipped_before, 2u32])
            .u8();
        let clip = typed_call!(
            crate::forms::FAMILY,
            0x004f_e160,
            crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                e,
                crate::word_as(item),
                crate::word_as(u32::from(has_mod))
            )
        )
        .into_ret()
        .u32();
        let change = process_slot(e, this, 0x14c, &args![]);
        let equipped_count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change));
        if clip != equipped_count {
            let change = process_slot(e, this, 0x14c, &args![]);
            if count != typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change)) {
                let index = typed_call!(
                    crate::forms::FAMILY,
                    0x0051_e2a0,
                    crate::forms::fallout_shared::weapon_byte_plus_b1(
                        e,
                        crate::word_as(item),
                        crate::word_as(u32::from(flag))
                    )
                )
                .into_ret()
                .u32();
                let group = typed_call!(
                    crate::ai::FAMILY,
                    0x0089_7910,
                    crate::ai::actor_p3::actor_get_anim_group(
                        e,
                        crate::word_as(this),
                        crate::word_as(index),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u16();
                if typed_call!(
                    crate::animation::FAMILY,
                    0x005f_2440,
                    crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group)))
                )
                .into_ret()
                .u32()
                    == index
                {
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
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_4740,
                        crate::animation::anim_object::play_group(
                            e,
                            crate::word_as(animation),
                            crate::word_as(u32::from(group)),
                            crate::word_as(1u32),
                            crate::word_as(-1i32),
                            crate::word_as(-1i32)
                        )
                    );
                    e.vcall(this.addr(), 0x4b0, &args![u32::from(group), 1u32]);
                    let action = typed_call!(
                        crate::animation::FAMILY,
                        0x0049_1040,
                        crate::animation::anim_object::current_sequence_of_group(
                            e,
                            crate::word_as(animation),
                            crate::word_as(4u32)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008a_73e0,
                        crate::ai::actor_packages::set_anim_action(
                            e,
                            crate::word_as(this),
                            crate::word_as(9u32),
                            crate::word_as(action)
                        )
                    );
                }
            }
        }
    }

    if count == 0 {
        return false;
    }
    let change = process_slot(e, this, 0x14c, &args![]);
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change)) != 0 {
        if equipped_before == 0 {
            return false;
        }
        let has_mod = e
            .call(ITEM_CHANGE_HAS_MOD, &args![equipped_before, 2u32])
            .u8();
        let clip = typed_call!(
            crate::forms::FAMILY,
            0x004f_e160,
            crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                e,
                crate::word_as(item),
                crate::word_as(u32::from(has_mod))
            )
        )
        .into_ret()
        .u32();
        let change = process_slot(e, this, 0x14c, &args![]);
        let loaded = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change));
        if clip == loaded {
            return false;
        }
        let change = process_slot(e, this, 0x14c, &args![]);
        if count == typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change)) {
            return false;
        }
    }

    let queue_equip = |e: &mut Engine| {
        typed_call!(
            crate::ai::FAMILY,
            0x0088_c650,
            crate::ai::actor_p2_equip::queue_equip_object(
                e,
                crate::word_as(this),
                crate::word_as(current),
                crate::word_as(count),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    };
    if current == item.addr() {
        e.call(SET_BYTE_AT_4, &args![current, 0x29u32]);
        let process = process(e, this);
        let queue = process == 0
            || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
                .into_ret()
                .i32()
                > 1
            || e.call(INTERFACE_IS_IN_MENU_MODE, &args![]).bool()
            || {
                let object = e.global::<u32>(POINTER_011DDF38);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce10,
                    crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
                )
                .into_ret()
                .bool()
            };
        if queue {
            queue_equip(e);
        }
        e.call(SET_BYTE_AT_4, &args![current, 0x28u32]);
    } else {
        queue_equip(e);
    }

    if mode == 1 {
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
        let index = typed_call!(
            crate::forms::FAMILY,
            0x0051_e2a0,
            crate::forms::fallout_shared::weapon_byte_plus_b1(
                e,
                crate::word_as(item),
                crate::word_as(u32::from(flag))
            )
        )
        .into_ret()
        .u32();
        let group = typed_call!(
            crate::ai::FAMILY,
            0x0089_7910,
            crate::ai::actor_p3::actor_get_anim_group(
                e,
                crate::word_as(this),
                crate::word_as(index),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(animation)
            )
        )
        .into_ret()
        .u16();
        if typed_call!(
            crate::animation::FAMILY,
            0x005f_2440,
            crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group)))
        )
        .into_ret()
        .u32()
            == index
        {
            if typed_call!(
                crate::forms::FAMILY,
                0x0052_4b40,
                crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(item))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_94f0,
                    crate::animation::clear::blend_out(
                        e,
                        crate::word_as(animation),
                        crate::word_as(5u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_94f0,
                    crate::animation::clear::blend_out(
                        e,
                        crate::word_as(animation),
                        crate::word_as(6u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_4740,
                    crate::animation::anim_object::play_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(u32::from(group)),
                        crate::word_as(1u32),
                        crate::word_as(-1i32),
                        crate::word_as(-1i32)
                    )
                );
                e.vcall(this.addr(), 0x4b0, &args![u32::from(group), 1u32]);
                let action = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(4u32)
                    )
                )
                .addr();
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_73e0,
                    crate::ai::actor_packages::set_anim_action(
                        e,
                        crate::word_as(this),
                        crate::word_as(9u32),
                        crate::word_as(action)
                    )
                );
            } else {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_8820,
                    crate::ai::actor_ammo::set_word_122(
                        e,
                        crate::word_as(animation),
                        crate::word_as(u32::from(group))
                    )
                );
            }
        }
    }
    let skip = typed_call!(
        crate::game_update::FAMILY,
        0x0052_5430,
        crate::game_update::readers::word_8_set(e, crate::word_as(OBJECT_011F2250))
    )
    .into_ret()
    .bool();
    if !skip {
        e.vcall(this.addr(), 0x340, &args![9u32]);
    }
    true
}

// Typed from 0095ddc0
/// Returns 0 without a process or without the process's item change
/// (virtual at +0x14c); 100 when god mode is on and demigod mode is off;
/// else whatever `008a89a0` answers for `argument`.
pub fn fn_0095ddc0(e: &mut Engine, this: Ptr<PlayerCharacter>, argument: u32) -> i32 {
    if process(e, this) == 0 || process_slot(e, this, 0x14c, &args![]) == 0 {
        return 0;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0095_26b0,
        crate::ai::methods::player_character_is_god_mode(e)
    )
    .into_ret()
    .bool()
        && !typed_call!(
            crate::ai::FAMILY,
            0x0095_26f0,
            crate::ai::methods::player_character_is_demigod_mode(e)
        )
        .into_ret()
        .bool()
    {
        return 100;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008a_89a0,
        crate::ai::actor_ammo::use_ammo(e, crate::word_as(this), crate::word_as(argument))
    )
    .into_ret()
    .i32()
}

/// Value of a float setting object: the game reads the `float` the setting's
/// value pointer (`00403e20`) returns.
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.f32(value)
}

/// Moves `value` toward `target` by `step` (the compare/step/clamp of the
/// field-of-view update), without overshooting. Returns the new value.
fn approach(value: f32, target: f32, step: f32) -> f32 {
    let mut value = value;
    if target < value {
        value = (value as f64 - step as f64) as f32;
        if target > value {
            value = target;
        }
    } else if target > value {
        value = (value as f64 + step as f64) as f32;
        if target < value {
            value = target;
        }
    }
    value
}

/// Like [`approach`], also answering whether the target was reached (equal,
/// unordered, or the step overshot and the value was clamped to it).
fn approach_reporting(value: f32, target: f32, step: f32) -> (f32, bool) {
    let mut value = value;
    if target < value {
        value = (value as f64 - step as f64) as f32;
        if target > value {
            return (target, true);
        }
        (value, false)
    } else if target > value {
        value = (value as f64 + step as f64) as f32;
        if target < value {
            return (target, true);
        }
        (value, false)
    } else {
        (value, true)
    }
}

// Typed from 0095de30
/// Per-frame update of the player's two fields of view (`fWorldFOV` at
/// +0x670, `f1stPersonFOV` at +0x674). Does nothing unless the setting at
/// `011e097c` is on. With the Pipboy active it resets both to their
/// defaults. In the normal case it picks target values (the defaults, or
/// the zoomed ones when an iron sight is raised and the camera state asks
/// for it) and moves the fields toward them by `delta * 30 / (setting)`
/// per call; in the camera states 2 and 3 with a camera object present it
/// drives two `PlayerCharacter` spring objects (created on first use, 0x1a0
/// bytes each) instead. `011a3b31` is set while the fields are still moving
/// or settled and cleared while a spring runs. The exception frame is not
/// translated.
pub fn fn_0095de30(e: &mut Engine, this: Ptr<PlayerCharacter>, delta: f32) {
    let enabled = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_011E097C))
    )
    .into_ret()
    .u32();
    if e.mem.u8(enabled) == 0 {
        return;
    }
    let held = process_slot(e, this, 0x148, &args![]);
    let held_object = if held != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held))
    } else {
        0
    };
    let default_world = setting_float(e, SETTING_0120315C);
    let default_first_person = setting_float(e, SETTING_01203168);
    let default_second = setting_float(e, SETTING_01203174);
    let mut zoom = setting_float(e, SETTING_011E0970);
    let divisor = setting_float(e, SETTING_011CE870);
    // A local the game initializes to 1.0 is never read.
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let target = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0071_2e60,
        crate::scene::frame::set_viewport(
            e,
            crate::word_as(target),
            crate::word_as(SOURCE_011AD840)
        )
    );

    if held_object != 0 && process_slot(e, this, 0x454, &args![]) as u8 != 0 {
        let base = typed_call!(
            crate::forms::FAMILY,
            0x0050_8070,
            crate::forms::fields::read_f32_at_110(e, crate::word_as(held_object))
        )
        .into_ret()
        .f32();
        zoom = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(base))
        )
        .into_ret()
        .f32();
        let ammo = process_slot(e, this, 0x148, &args![]);
        let bonus = e.with_stack(4, |e, cell| {
            e.mem.set_f32(cell.addr(), 0.0);
            let found = typed_call!(
                crate::forms::FAMILY,
                0x004b_d8d0,
                crate::forms::component_queries::item_change_has_mod_effect_active(
                    e,
                    crate::word_as(ammo),
                    crate::word_as(0xeu32),
                    crate::word_as(cell)
                )
            )
            .into_ret()
            .bool();
            found.then(|| e.mem.f32(cell.addr()))
        });
        if let Some(bonus) = bonus {
            zoom = (zoom as f64 - bonus as f64) as f32;
        }
    }

    if typed_call!(
        crate::ai::FAMILY,
        0x0096_7ae0,
        crate::ai::playercharacter_p4::player_character_is_pipboy_active(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        if typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x008b_b650,
                crate::ai::actor_p6::set_iron_sights(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        e.set(this, PlayerCharacter::f1stPersonFOV, default_second);
        e.set(this, PlayerCharacter::fWorldFOV, default_world);
        return;
    }

    if e.mem.u8(FLAG_011E07B8) != 0 && e.mem.u8(FOV_MOVING_FLAG) != 0 {
        let camera = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        )
        .into_ret()
        .u32();
        let current = typed_call!(
            crate::ai::FAMILY,
            0x0099_e040,
            crate::ai::fields::combatstate_read_f32_at_bc(e, crate::word_as(camera))
        )
        .into_ret()
        .f32();
        if default_world != current {
            typed_call!(
                crate::ai::FAMILY,
                0x0095_0610,
                crate::ai::lifecycle::playercharacter_update_f_fov(
                    e,
                    crate::word_as(this),
                    crate::word_as(default_world)
                )
            );
        }
        return;
    }

    let mut world_target = default_world;
    let mut first_person_target = default_first_person;
    let step_scale: f64 = e.global(DOUBLE_30);
    let step = ((x87_step(delta as f64) * step_scale) / divisor as f64).single();

    let zoom_limit: f64 = e.global(DOUBLE_5);
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_bc10,
        crate::ai::actor_p6::iron_sights(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
        && zoom as f64 > zoom_limit
    {
        let state_is_9 = typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(this))
        )
        .into_ret()
        .i32()
            == 9;
        let state_is_x11 = !state_is_9
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(this))
            )
            .into_ret()
            .i32()
                == 0x11;
        let camera_state_4 = (state_is_9 || state_is_x11)
            && typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, OBJECT_011F2250)
            )
            .into_ret()
            .i32()
                == 4;
        if !(state_is_9 || state_is_x11) || camera_state_4 {
            world_target = zoom;
            first_person_target = ((x87_step(zoom as f64) / default_world as f64)
                * default_first_person as f64)
                .single();
        }
    }

    let camera_mode = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, OBJECT_011F2250)
    )
    .into_ret()
    .i32();
    let object_21cc = e.global::<u32>(POINTER_011F21CC);
    let spring_case = (camera_mode == 2
        || (camera_mode != 2
            && typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, OBJECT_011F2250)
            )
            .into_ret()
            .i32()
                == 3))
        && object_21cc != 0
        && e.mem.u8(this.addr() + PlayerCharacter::bWant3rdPerson.off)
            == e.mem.u8(this.addr() + PlayerCharacter::b3rdPerson.off);

    if spring_case {
        let node = e.vcall(object_21cc, 0x1d0, &args![]).u32();
        let node_data = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node_data));
        let owner = e.global::<u32>(POINTER_011E07D0);
        let anchor = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        let length = e.with_stack(0x10, |e, offset| {
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(anchor),
                    crate::word_as(offset),
                    crate::word_as(slot)
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(offset))
            )
            .into_ret()
            .f32()
        });
        let node_scale = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(node_data))
        )
        .into_ret()
        .f32();
        let multiplier = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0410,
            crate::cell_refs::methods::tes_query_setting_value_address_float(
                e,
                crate::word_as(SETTING_011E0B84)
            )
        )
        .into_ret()
        .f32();
        let phase = ((x87_step(multiplier as f64) * node_scale as f64) / length as f64).single();
        let near = setting_float(e, SETTING_011CE5A0);
        let far = setting_float(e, SETTING_011CE344);
        let spread = (near as f64 - far as f64) as f32;
        let range = setting_float(e, SETTING_011CFE2C);
        let mut ratio = (length as f64 / range as f64) as f32;
        if ratio as f64 > e.global::<f64>(DOUBLE_ONE) {
            ratio = 1.0;
        }
        let base = setting_float(e, SETTING_011CE344);
        let blend = (x87_step(spread as f64) * ratio as f64 + base as f64).single();
        let wave = typed_call!(
            crate::dispatch::FAMILY,
            0x005d_c330,
            crate::dispatch::forward::tesscriptfunctions_forward_4(e, crate::word_as(phase))
        )
        .into_ret()
        .f32();
        world_target = (wave as f64 * blend as f64) as f32;
        let floor = setting_float(e, SETTING_011CEA44);
        if floor > world_target {
            world_target = floor;
        }
        first_person_target = world_target;
        let ceiling = setting_float(e, SETTING_01203150);
        if ceiling <= first_person_target {
            first_person_target = ceiling;
        }

        // Function-local statics: the two spring objects, created on first use.
        for (guard_bit, holder) in [
            (1u32, FIRST_STATE_OBJECT_SLOT),
            (2u32, SECOND_STATE_OBJECT_SLOT),
        ] {
            let guard = e.mem.u32(STATE_OBJECT_GUARD);
            if guard & guard_bit == 0 {
                e.mem.set_u32(STATE_OBJECT_GUARD, guard | guard_bit);
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0x1a0u32))
                )
                .into_ret()
                .u32();
                let object = if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0093_9880,
                        crate::ai::lifecycle::playercharacter_construct(e, crate::word_as(block))
                    )
                    .addr()
                };
                e.mem.set_u32(holder, object);
            }
        }
        let first_object = e.mem.u32(FIRST_STATE_OBJECT_SLOT);
        let second_object = e.mem.u32(SECOND_STATE_OBJECT_SLOT);
        if e.mem.u32(LAST_OBJECT_011E0D4C) != object_21cc {
            let mut rate: f32 = e.global(DEFAULT_VALUE_01016264);
            if typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, OBJECT_011F2250)
            )
            .into_ret()
            .i32()
                == 1
            {
                rate = setting_float(e, SETTING_011D48DC);
            } else if typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, OBJECT_011F2250)
            )
            .into_ret()
            .i32()
                == 2
            {
                rate = setting_float(e, SETTING_011D4A2C);
            }
            let world = e.get(this, PlayerCharacter::fWorldFOV);
            typed_call!(
                crate::ai::FAMILY,
                0x0094_6020,
                crate::ai::player_character::timed_curve_start(
                    e,
                    crate::word_as(first_object),
                    crate::word_as(world),
                    crate::word_as(world_target),
                    crate::word_as(rate)
                )
            );
            let first_person = e.get(this, PlayerCharacter::f1stPersonFOV);
            typed_call!(
                crate::ai::FAMILY,
                0x0094_6020,
                crate::ai::player_character::timed_curve_start(
                    e,
                    crate::word_as(second_object),
                    crate::word_as(first_person),
                    crate::word_as(first_person_target),
                    crate::word_as(rate)
                )
            );
            e.mem.set_u32(LAST_OBJECT_011E0D4C, object_21cc);
        }
        let time = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(OBJECT_011F6394))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::ai::FAMILY,
            0x0094_6140,
            crate::ai::process_actions::timed_curve_advance(
                e,
                crate::word_as(first_object),
                crate::word_as(time)
            )
        );
        let time = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(OBJECT_011F6394))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::ai::FAMILY,
            0x0094_6140,
            crate::ai::process_actions::timed_curve_advance(
                e,
                crate::word_as(second_object),
                crate::word_as(time)
            )
        );
        let world = typed_call!(
            crate::ai::FAMILY,
            0x0094_6190,
            crate::ai::process_actions::timed_curve_value(e, crate::word_as(first_object))
        )
        .into_ret()
        .f32();
        e.set(this, PlayerCharacter::fWorldFOV, world);
        let first_person = typed_call!(
            crate::ai::FAMILY,
            0x0094_6190,
            crate::ai::process_actions::timed_curve_value(e, crate::word_as(second_object))
        )
        .into_ret()
        .f32();
        e.set(this, PlayerCharacter::f1stPersonFOV, first_person);
        if typed_call!(
            crate::ai::FAMILY,
            0x0094_6280,
            crate::ai::process_actions::timed_curve_is_over(e, crate::word_as(second_object))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::interface::FAMILY,
                0x007f_3bd0,
                crate::interface::operations::vatsmenu_set_vats_menu(e, crate::word_as(1u32))
            );
            e.mem.set_u8(FOV_MOVING_FLAG, 1);
        } else {
            typed_call!(
                crate::interface::FAMILY,
                0x007f_3bd0,
                crate::interface::operations::vatsmenu_set_vats_menu(e, crate::word_as(0u32))
            );
            e.mem.set_u8(FOV_MOVING_FLAG, 0);
        }
        return;
    }

    if typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, OBJECT_011F2250)
    )
    .into_ret()
    .i32()
        == 4
    {
        e.mem.set_u32(LAST_OBJECT_011E0D4C, 0);
        e.set(this, PlayerCharacter::fWorldFOV, world_target);
        e.set(this, PlayerCharacter::f1stPersonFOV, first_person_target);
        e.mem.set_u8(FOV_MOVING_FLAG, 1);
        return;
    }

    e.mem.set_u32(LAST_OBJECT_011E0D4C, 0);
    let world = e.get(this, PlayerCharacter::fWorldFOV);
    e.set(
        this,
        PlayerCharacter::fWorldFOV,
        approach(world, world_target, step),
    );
    let first_person = e.get(this, PlayerCharacter::f1stPersonFOV);
    let (first_person, reached) = approach_reporting(first_person, first_person_target, step);
    e.set(this, PlayerCharacter::f1stPersonFOV, first_person);
    e.mem.set_u8(FOV_MOVING_FLAG, reached as u8);
}

/// Shows the message box the skill-advance code uses: `text`, the callback
/// [`fn_0095e900`] (`0095e900`), the button count and button texts (a
/// zero-terminated list), as the game pushes them.
fn show_message_box(e: &mut Engine, text: u32, buttons: &[u32]) {
    let mut words = args![
        text,
        0u32,
        0u32,
        0x0095_e900u32,
        buttons.len() as u32,
        0x17u32
    ];
    words.extend(args![0.0f32, 0.0f32]);
    words.extend_from_slice(buttons);
    words.push(0);
    e.call(FUNCTION_00703E80, &words);
}

/// The failure message of [`fn_0095e6f0`]: setting `0011d38b8` is the only
/// button, `message_setting` the text.
fn show_skill_failure_message(e: &mut Engine, message_setting: u32) {
    let button = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_011D38B8))
    )
    .into_ret()
    .u32();
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(message_setting))
    )
    .into_ret()
    .u32();
    show_message_box(e, text, &[button]);
}

// Typed from 0095e6f0
/// Starts an advance of the item the player holds: with `item` zero nothing
/// happens. Otherwise the process's held change (virtual at +0x148) must
/// cast to the type at `01183998`, have a kind of 0x2d or 0x26 and no
/// poison; if not, a message box with one of the settings texts is shown.
/// When all holds, `pPendingPoison` (+0x758) is set to `item` and a message
/// box with two buttons asks for confirmation (its callback is
/// [`fn_0095e900`]).
pub fn fn_0095e6f0(e: &mut Engine, this: Ptr<PlayerCharacter>, item: u32) {
    if item == 0 {
        return;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let held = e.vcall(process, 0x148, &args![]).u32();
    let weapon = if held != 0 {
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
        dynamic_cast_form(e, object, TYPE_EQUIPPABLE)
    } else {
        0
    };
    if weapon == 0 {
        show_skill_failure_message(e, SETTING_011D2748);
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_85e0,
        crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
    )
    .into_ret()
    .i32()
        != 0x2d
        && typed_call!(
            crate::ai::FAMILY,
            0x008d_85e0,
            crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
        )
        .into_ret()
        .i32()
            != 0x26
    {
        show_skill_failure_message(e, SETTING_011D2748);
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x004b_dcc0,
        crate::forms::component_queries::item_change_get_poison(e, crate::word_as(held))
    )
    .into_ret()
    .u32()
        != 0
    {
        show_skill_failure_message(e, SETTING_011D2814);
        return;
    }
    e.set(this, PlayerCharacter::pPendingPoison, Ptr::new(item));
    let name = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_011D4E94))
    )
    .into_ret()
    .u32();
    let weapon_name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(weapon + 0x30))
    )
    .into_ret()
    .u32();
    e.with_stack(0x110, |e, buffer| {
        e.call(SPRINTF, &args![buffer, FORMAT_0108B3B4, name, weapon_name]);
        let first = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_011D3684))
        )
        .into_ret()
        .u32();
        let second = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_011D34F8))
        )
        .into_ret()
        .u32();
        show_message_box(e, buffer.addr(), &[second, first]);
    });
}

// Typed from 0095eb10
/// `PlayerCharacter::RemoveQueuedEnchantment` (Xbox PDB): for a form of
/// type 0x18 or 0x1a with a queued enchantment list, casts it like
/// [`fn_0095ea30`]; when the base at +0x94 knows the cast's inner
/// pointer (`00822b90`), asks it to drop `form` (`008248e0`). Then removes
/// `form` from the list (`00905330` with the address of the argument) and
/// frees the list once it is empty.
pub fn player_character_remove_queued_enchantment(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    form: Ptr,
) {
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    if kind != 0x18
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )
        .into_ret()
        .u32()
            != 0x1a
    {
        return;
    }
    if e.get(this, PlayerCharacter::QueuedWornEnchantments)
        .is_null()
    {
        return;
    }
    let cast = dynamic_cast_form(e, form.addr(), TYPE_MAGIC_ITEM);
    let field = if cast != 0 {
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast))
    } else {
        0
    };
    if field == 0 {
        return;
    }
    let inner = field + 0x18;
    let target = this.byte_add(MAGIC_TARGET_OFFSET);
    if typed_call!(
        crate::magic::FAMILY,
        0x0082_2b90,
        crate::magic::magic_target::is_spell_target(
            e,
            crate::word_as(target),
            crate::word_as(inner),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::magic::FAMILY,
            0x0082_48e0,
            crate::magic::magic_target::dispel_source(
                e,
                crate::word_as(target),
                crate::word_as(form),
                crate::word_as(0u32)
            )
        );
    }
    let list = e.get(this, PlayerCharacter::QueuedWornEnchantments);
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), form.addr());
        typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(cell)
            )
        );
    });
    let list = e.get(this, PlayerCharacter::QueuedWornEnchantments);
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let list = e.get(this, PlayerCharacter::QueuedWornEnchantments);
        if !list.is_null() {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(
                    e,
                    crate::word_as(list),
                    crate::word_as(1u32)
                )
            );
        }
        e.set(this, PlayerCharacter::QueuedWornEnchantments, Ptr::NULL);
    }
}

// Typed from 0095ec40
/// `PlayerCharacter::CastQueuedEnchantments` (Xbox PDB): for every queued
/// enchantment that casts to the type at `011839b4` and yields a pointer,
/// calls the virtual at +0x14 of the base at +0x88 like [`fn_0095ea30`];
/// then frees the list's items (`00470470`), deletes the list and clears the
/// field.
pub fn player_character_cast_queued_enchantments(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    if e.get(this, PlayerCharacter::QueuedWornEnchantments)
        .is_null()
    {
        return;
    }
    let mut node = e.get(this, PlayerCharacter::QueuedWornEnchantments).addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let form = e.mem.u32(slot);
            let cast = dynamic_cast_form(e, form, TYPE_MAGIC_ITEM);
            let field = if cast != 0 {
                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast))
            } else {
                0
            };
            if field != 0 {
                let inner = field + 0x18;
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let form = e.mem.u32(slot);
                e.vcall(
                    this.addr() + MAGIC_CASTER_OFFSET,
                    0x14,
                    &args![inner, form, 0u32],
                );
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = e.get(this, PlayerCharacter::QueuedWornEnchantments);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let list = e.get(this, PlayerCharacter::QueuedWornEnchantments);
    if !list.is_null() {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32))
        );
    }
    e.set(this, PlayerCharacter::QueuedWornEnchantments, Ptr::NULL);
}

// Typed from 0095ed80
/// Zeroes every `TemporaryActorValueModifiers` entry (0x4d floats from
/// +0x244) that is not 0.0 and whose index the base at +0x94 does not report
/// as active (`00822f70`).
pub fn fn_0095ed80(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let zero: f64 = e.global(ZERO_DOUBLE);
    for index in 0..ACTOR_VALUE_MODIFIER_COUNT {
        let address = this.addr() + 0x244 + index * 4;
        let value = e.mem.f32(address);
        if value as f64 != zero
            && !typed_call!(
                crate::magic::FAMILY,
                0x0082_2f70,
                crate::magic::magic_target::has_value_effect(
                    e,
                    crate::word_as(this.byte_add(MAGIC_TARGET_OFFSET)),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .bool()
        {
            e.mem.set_f32(address, 0.0);
        }
    }
}

/// The locals of a function whose stack frame a translation emulates in one
/// heap block: [`Frame::at`] is the address of the game's `[EBP + offset]`,
/// offsets written as the code has them (negative ones as 32-bit values).
#[derive(Clone, Copy)]
struct Frame {
    ebp: u32,
}

/// `-value` as the 32-bit offset the disassembly shows for `[EBP - value]`.
fn neg(value: u32) -> u32 {
    0u32.wrapping_sub(value)
}

/// Size of the emulated frame of [`player_character_create_mouse_spring`]
/// (its locals reach down to `[EBP - 0x280]`), and where `EBP` is in it.
const CREATE_MOUSE_SPRING_FRAME: u32 = 0x300;
const CREATE_MOUSE_SPRING_EBP: u32 = 0x2b0;

// Typed from 0095f930
/// `PlayerCharacter::CreateMouseSpring` (Xbox PDB): starts holding `object`
/// with a mouse spring of kind `grab_type` at `distance`.
///
/// Unless the setting at `011e0b1c` is on it only grabs actors that answer
/// the virtual at +0x22c, and it refuses an object whose virtuals at +0x224,
/// +0x304 (3) and +0x318 say so and that `00444d00(.., 0x200)` rejects. With
/// the object's collision body found (`004b52f0` on its 3D) it records the
/// grab (grabbed object, grab type, distance, flag 0x80000 on its extra
/// data), finds where to hold it (a ray cast from the eye position for grab
/// type 1, or the body's own position), collects the spring settings in the
/// parameter block at `[EBP - 0x70]` (stiffness and damping settings scaled
/// by the object's kind and mass), and builds the `bhkMouseSpringAction`
/// (`004b5040`) into the spring slot. Without a collision body only grab
/// type 2 is recorded. The exception-unwinding frame is not translated; the
/// 0x2b0-byte frame is emulated so that the locals the callees receive by
/// address keep the layout the game gives them.
pub fn player_character_create_mouse_spring(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    object: Ptr,
    grab_type: u32,
    distance: f32,
) {
    // `EBP` is on a 16-byte boundary in the exe (`AND ESP,0xfffffff0` before `MOV EBP,ESP`).
    e.with_stack(CREATE_MOUSE_SPRING_FRAME + 0x10, |e, raw| {
        let frame = Frame {
            ebp: (raw.addr() + CREATE_MOUSE_SPRING_EBP + 0xf) & !0xf,
        };
        create_mouse_spring_in_frame(e, frame, this, object, grab_type, distance)
    });
}

fn create_mouse_spring_in_frame(
    e: &mut Engine,
    f: Frame,
    this: Ptr<PlayerCharacter>,
    object: Ptr,
    grab_type: u32,
    distance: f32,
) {
    let obj = object.addr();
    let option = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_011E0B1C))
    )
    .into_ret()
    .u32();
    // 0095f981..0095f9b3: with the setting off, only an object whose virtual 0x100 answers true
    // and whose 0x22c(0) answers false is refused; 0x100 false goes on (`JZ 0x0095f9b8`), so
    // clutter such as a paperweight is grabbed.
    if e.mem.u8(option) == 0
        && e.vcall(obj, 0x100, &args![]).bool()
        && !e.vcall(obj, 0x22c, &args![0u32]).bool()
    {
        return;
    }
    if obj != 0
        && e.vcall(obj, 0x224, &args![]).bool()
        && e.vcall(obj, 0x304, &args![]).u32() == 3
        && e.vcall(obj, 0x318, &args![]).bool()
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4d00,
            crate::cell_refs::methods::modelloader_get_offset_2(
                e,
                crate::word_as(obj),
                crate::word_as(0x200u32)
            )
        )
        .into_ret()
        .bool()
    {
        return;
    }
    if obj == 0 {
        return;
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(obj))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let node = e.vcall(obj, 0x1d0, &args![]).u32();
    let body = typed_call!(
        crate::forms::FAMILY,
        0x004b_52f0,
        crate::forms::impact_records::greatest_value_index(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if body == 0 {
        if grab_type == 2 {
            e.set(this, PlayerCharacter::pGrabbedObject, object);
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(object)
                )
            )
            .into_ret()
            .u32();
            e.call(SCRIPT_SET_ACTION_FLAG, &args![0u32, extra, 0x8_0000u32]);
            e.set(this, PlayerCharacter::eGrabType, 2);
            e.set(this, PlayerCharacter::fGrabDistance, distance);
        }
        return;
    }
    let big = typed_call!(
        crate::nimain::FAMILY,
        0x0062_4b70,
        crate::nimain::flags::find(e, crate::word_as(node), crate::word_as(8u32))
    )
    .into_ret()
    .u32()
        != 0
        || e.vcall(obj, 0x100, &args![]).bool();
    e.set(this, PlayerCharacter::pGrabbedObject, object);
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    e.call(SCRIPT_SET_ACTION_FLAG, &args![0u32, extra, 0x8_0000u32]);
    e.set(this, PlayerCharacter::eGrabType, grab_type);
    e.set(this, PlayerCharacter::fGrabDistance, distance);

    // [EBP - 0x70]: the spring parameter block (its members at +0x10 and
    // +0x20 are the vectors [EBP - 0x60] and [EBP - 0x50]).
    let params = f.at(neg(0x70));
    let vector_60 = f.at(neg(0x60));
    let vector_50 = f.at(neg(0x50));
    typed_call!(
        crate::scene::FAMILY,
        0x004b_4f40,
        crate::scene::unplaced_a_004::construct_physics_bounds(e, crate::word_as(params))
    );
    e.mem.set_f32(f.at(neg(0x74)), 0.0);
    let hold_point = f.at(0xffff_ff70);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hold_point));
    if big && e.vcall(obj, 0x100, &args![]).bool() {
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_e940,
            crate::havok::ragdoll_motion::tree_mass_centre(
                e,
                crate::word_as(node),
                crate::word_as(hold_point),
                crate::word_as(f.at(neg(0x74)))
            )
        );
    } else {
        e.vcall(body, 0xf0, &args![hold_point]);
    }
    let eye_position = f.at(0xffff_ff58);
    let eye_direction = f.at(0xffff_ff64);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye_direction));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye_position));
    typed_call!(
        crate::ai::FAMILY,
        0x008a_ff80,
        crate::ai::actor_melee::eye_vector(
            e,
            crate::word_as(this),
            crate::word_as(eye_position),
            crate::word_as(eye_direction),
            crate::word_as(1u32)
        )
    );
    let mut hit_found = false;
    let loaded = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    let held = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(loaded))
    )
    .into_ret()
    .u32();
    let mut hit_object = 0u32;
    let flags_object = |e: &Engine| e.global::<u32>(POINTER_011DDF38);

    if e.get(this, PlayerCharacter::eGrabType) == 1 && held != 0 {
        let flags = flags_object(e);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(flags))
        )
        .into_ret()
        .bool()
        {
            // Skips the whole search.
        } else if e.call(FUNCTION_00703430, &args![]).bool()
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_0510,
                crate::ai::fields::playercharacter_read_global_u32_2(e)
            ) != 0
        {
            let vector = f.at(0xffff_fe50);
            e.call(FUNCTION_007033D0, &args![vector]);
            let flags = flags_object(e);
            if !typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(flags))
            )
            .into_ret()
            .bool()
            {
                let difference = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(vector),
                        crate::word_as(f.at(0xffff_fe44)),
                        crate::word_as(eye_position)
                    )
                )
                .addr();
                let length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(difference))
                )
                .into_ret()
                .f32();
                e.set(this, PlayerCharacter::fGrabDistance, length);
            }
            typed_call!(
                crate::scene::FAMILY,
                0x004b_4e50,
                crate::scene::unplaced_a_004::scale_vec3_zero_w(
                    e,
                    crate::word_as(vector_50),
                    crate::word_as(vector)
                )
            );
            let owner = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_0510,
                crate::ai::fields::playercharacter_read_global_u32_2(e)
            );
            hit_object = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_e750,
                crate::dispatch::scene::character_proxy(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            hit_found = true;
        } else {
            let ray = f.at(0xffff_fea0);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3c20,
                crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(
                    e,
                    crate::word_as(f.at(0xffff_fe9c)),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_39f0,
                crate::cell_refs::methods::bgsdecalmanager_set_mask(
                    e,
                    crate::word_as(f.at(0xffff_fe9c)),
                    crate::word_as(0x24u32)
                )
            );
            let owner = typed_call!(
                crate::ai::FAMILY,
                0x0093_1ed0,
                crate::ai::movement::controller_word(
                    e,
                    crate::word_as(this),
                    crate::word_as(f.at(0xffff_fe98))
                )
            )
            .into_ret()
            .u32();
            let filter = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scripts::FAMILY,
                0x0059_ce80,
                crate::scripts::conditions::fn_0059ce80(
                    e,
                    crate::word_as(f.at(0xffff_fe9c)),
                    crate::word_as(filter)
                )
            );
            let filter_word = e.mem.u32(f.at(0xffff_fe9c));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3f70,
                crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                    e,
                    crate::word_as(ray),
                    crate::word_as(filter_word)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3da0,
                crate::cell_refs::decal_picks::fn_004a3da0(
                    e,
                    crate::word_as(ray),
                    crate::word_as(eye_position)
                )
            );
            let reach = e.get(this, PlayerCharacter::fGrabDistance);
            let end = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(eye_direction),
                    crate::word_as(f.at(0xffff_fe8c)),
                    crate::word_as(reach)
                )
            )
            .addr();
            typed_call!(
                crate::interface::FAMILY,
                0x007f_68a0,
                crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
                    e,
                    crate::word_as(ray),
                    crate::word_as(end)
                )
            );
            let hit = e.vcall(held, 0xc8, &args![ray]).bool();
            if hit {
                let picked = typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_6fd0,
                    crate::havok::world_queries::bhk_pick_data_get_hk_rigid_body(
                        e,
                        crate::word_as(ray)
                    )
                )
                .addr();
                let picked_node = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5a20,
                    crate::forms::operations::cast_collision_property(e, crate::word_as(picked))
                )
                .into_ret()
                .u32();
                let picked_form = if picked_node != 0 {
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, picked_node))
                } else {
                    0
                };
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(picked_form))
                )
                .into_ret()
                .u32();
                if picked != 0 && reference == obj {
                    if !big {
                        let body_object = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5a80,
                            crate::forms::operations::globalfunc_query_3(e, crate::word_as(picked))
                        )
                        .into_ret()
                        .u32();
                        e.vcall(body_object, 0xf0, &args![hold_point]);
                    }
                    hit_found = true;
                    hit_object = picked;
                    let fraction = e.mem.f32(f.at(0xffff_fee0));
                    let reach = e.get(this, PlayerCharacter::fGrabDistance);
                    e.set(
                        this,
                        PlayerCharacter::fGrabDistance,
                        (reach as f64 * fraction as f64) as f32,
                    );
                    let reach = e.get(this, PlayerCharacter::fGrabDistance);
                    let end = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_bb20,
                        crate::dispatch::math::times(
                            e,
                            crate::word_as(eye_direction),
                            crate::word_as(f.at(0xffff_fe68)),
                            crate::word_as(reach)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9e90,
                        crate::pathing::point::add(
                            e,
                            crate::word_as(eye_position),
                            crate::word_as(f.at(0xffff_fe5c)),
                            crate::word_as(end)
                        )
                    );
                    typed_call!(
                        crate::scene::FAMILY,
                        0x004b_4e50,
                        crate::scene::unplaced_a_004::scale_vec3_zero_w(
                            e,
                            crate::word_as(vector_50),
                            crate::word_as(f.at(0xffff_fe5c))
                        )
                    );
                }
            }
        }
    }

    if !hit_found {
        typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(vector_50),
                crate::word_as(hold_point)
            )
        );
        let offset = f.at(0xffff_fe30);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, offset));
        if big {
            typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, f.at(0xffff_fe20))
            );
            typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, f.at(0xffff_fe10))
            );
            let transform = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let result = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4500,
                crate::dispatch::math::rotate(
                    e,
                    crate::word_as(transform),
                    crate::word_as(f.at(0xffff_fe04)),
                    crate::word_as(UP_VECTOR_011A9484)
                )
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_3fc0,
                crate::cell_refs::reference_lifecycle::tesobjectcell_initialize(
                    e,
                    crate::word_as(f.at(0xffff_fe10)),
                    crate::word_as(result)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x004b_4d10,
                crate::scene::unplaced_a_004::copy_four_floats_quiet(
                    e,
                    crate::word_as(vector_50),
                    crate::word_as(offset)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_3f70,
                crate::cell_refs::cell_state::add_vectors(
                    e,
                    crate::word_as(offset),
                    crate::word_as(f.at(0xffff_fe10))
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x004b_4db0,
                crate::scene::unplaced_a_004::load_four_lane_floats(
                    e,
                    crate::word_as(vector_50),
                    crate::word_as(offset)
                )
            );
        }
        let flags = flags_object(e);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(flags))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, f.at(0xffff_fdf8))
            );
            let returned = typed_call!(
                crate::scene::FAMILY,
                0x004b_4d10,
                crate::scene::unplaced_a_004::copy_four_floats_quiet(
                    e,
                    crate::word_as(vector_50),
                    crate::word_as(offset)
                )
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(
                    e,
                    crate::word_as(f.at(0xffff_fdf8)),
                    crate::word_as(returned)
                )
            );
            let difference = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(f.at(0xffff_fdf8)),
                    crate::word_as(f.at(0xffff_fdec)),
                    crate::word_as(eye_position)
                )
            )
            .addr();
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(difference))
            )
            .into_ret()
            .f32();
            e.set(this, PlayerCharacter::fGrabDistance, length);
        }
        hit_object = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(body))
        )
        .into_ret()
        .u32();
    }

    if e.get(this, PlayerCharacter::eGrabType) == 1 {
        let value: f32 = e.global(F32_CONSTANT_01017868);
        e.call(FUNCTION_00963EB0, &args![this, 5u32, value, object]);
    }

    // The found body is the spring's `+4` word ([EBP-0x6c] beside the block at [EBP-0x70]): the
    // exe stores it there where it finds it (0095fd78, 0095fe45, 0095ff5e) and reads it back here
    // (0095ff85); bhkMouseSpringAction::Init (00c87260) hands it to the Havok action as its
    // entity. Without it the action was built on a null entity and the grab stopped the game.
    e.mem.set_u32(f.at(neg(0x6c)), hit_object);
    let hit = hit_object;
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, hit)) == 0
        || typed_call!(
            crate::forms::FAMILY,
            0x0051_7670,
            crate::forms::operations::query_plus_e0(e, crate::word_as(hit))
        )
        .into_ret()
        .u32()
            == 5
        || typed_call!(
            crate::forms::FAMILY,
            0x0051_7670,
            crate::forms::operations::query_plus_e0(e, crate::word_as(hit))
        )
        .into_ret()
        .u32()
            == 4
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_1280,
            crate::ai::methods::playercharacter_release(e, crate::word_as(this))
        );
        return;
    }
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if controller != 0 {
        let radius = typed_call!(
            crate::havok::FAMILY,
            0x00c6_e280,
            crate::havok::world::controller_radius(e, crate::word_as(controller))
        )
        .into_ret()
        .f32();
        let scaled = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_87d0,
            crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(radius))
        )
        .into_ret()
        .f32();
        let margin: f64 = e.global(DOUBLE_5);
        let limit = (scaled as f64 + margin) as f32;
        let reach = e.get(this, PlayerCharacter::fGrabDistance);
        if limit > reach {
            e.set(this, PlayerCharacter::fGrabDistance, limit);
        }
    }

    // The spring parameters: [EBP - 0x40], -0x3c, -0x38, -0x34 of the block.
    let set_param = |e: &mut Engine, offset: u32, value: f32| e.mem.set_f32(f.at(offset), value);
    if e.get(this, PlayerCharacter::eGrabType) == 3 {
        if big {
            let value = setting_float(e, SETTING_011D18A8);
            set_param(e, neg(0x40), value);
            let value = setting_float(e, SETTING_011D183C);
            set_param(e, neg(0x3c), value);
            let value = setting_float(e, SETTING_011D1728);
            set_param(e, neg(0x34), value);
            let value = setting_float(e, SETTING_011D1604);
            set_param(e, neg(0x38), value);
        } else {
            let value = setting_float(e, SETTING_011D1A08);
            set_param(e, neg(0x40), value);
            let value = setting_float(e, SETTING_011D1C7C);
            set_param(e, neg(0x3c), value);
            let value = setting_float(e, SETTING_011D1B44);
            set_param(e, neg(0x34), value);
            let value = setting_float(e, SETTING_011D177C);
            set_param(e, neg(0x38), value);
        }
    } else {
        let mut damping_scale = 1.0f32;
        let mut stiffness_scale = 1.0f32;
        let grabbed = e.get(this, PlayerCharacter::pGrabbedObject).addr();
        if e.vcall(grabbed, 0x100, &args![]).bool() {
            let a = setting_float(e, SETTING_011D1260);
            let b = setting_float(e, SETTING_011D0048);
            let c = setting_float(e, SETTING_011D0220);
            let d = setting_float(e, SETTING_011D0E4C);
            let weight = engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_c300,
                crate::env::impact::tree_mass(e, crate::word_as(node))
            );
            let clamped = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, crate::word_as(a), crate::word_as(weight))
            )
            .into_ret()
            .f32();
            let value = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(b), crate::word_as(clamped))
            )
            .into_ret()
            .f32();
            let mapped = typed_call!(
                crate::scene::FAMILY,
                0x004b_3ab0,
                crate::scene::maths::lerp(
                    e,
                    crate::word_as(d),
                    crate::word_as(c),
                    crate::word_as(b),
                    crate::word_as(a),
                    crate::word_as(value)
                )
            )
            .into_ret()
            .f32();
            stiffness_scale = (mapped as f64 * stiffness_scale as f64) as f32;
            let mut still_matches = true;
            let mut index: i32 = 0;
            loop {
                let table = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_04f0,
                    crate::ai::fields::playercharacter_member_address_at_ac(
                        e,
                        crate::word_as(Ptr::<()>::new(hit))
                    )
                )
                .addr();
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a350,
                    crate::ai::playercharacter_p4::fn_0096a350(e, crate::word_as(table))
                )
                .into_ret()
                .i32();
                if !(index < count) || !still_matches {
                    break;
                }
                let table = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_04f0,
                    crate::ai::fields::playercharacter_member_address_at_ac(
                        e,
                        crate::word_as(Ptr::<()>::new(hit))
                    )
                )
                .addr();
                let element = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a370,
                    crate::ai::playercharacter_p4::fn_0096a370(
                        e,
                        crate::word_as(table),
                        crate::word_as(index as u32)
                    )
                )
                .into_ret()
                .u32();
                let entry = e.mem.u32(element);
                let form = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, entry));
                still_matches = e.vcall(form, 0x20, &args![]).u32() == 0xb;
                index += 1;
            }
            if still_matches {
                let k: f64 = e.global(F64_CONSTANT_0101FFA0);
                damping_scale = (damping_scale as f64 * k) as f32;
                let k: f64 = e.global(F64_CONSTANT_01018A90);
                stiffness_scale = (stiffness_scale as f64 * k) as f32;
            }
        } else {
            let scratch = f.at(0xffff_fdb4);
            let kind_object = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(e, crate::word_as(body), crate::word_as(scratch))
            )
            .addr();
            if typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(kind_object))
            )
            .into_ret()
            .i32()
                == 0xe
            {
                let k: f64 = e.global(F64_CONSTANT_0101FFA0);
                damping_scale = (damping_scale as f64 * k) as f32;
                let k: f64 = e.global(DOUBLE_HALF);
                stiffness_scale = (stiffness_scale as f64 * k) as f32;
            }
        }
        let value = setting_float(e, SETTING_011D0358);
        set_param(e, neg(0x40), value);
        let value = setting_float(e, SETTING_011CFEEC);
        set_param(e, neg(0x3c), (value as f64 * damping_scale as f64) as f32);
        let value = setting_float(e, SETTING_011D08C8);
        set_param(e, neg(0x34), value);
        let value = setting_float(e, SETTING_011D0FFC);
        set_param(e, neg(0x38), (value as f64 * stiffness_scale as f64) as f32);
    }

    // Anchors of the spring.
    let anchor_a = f.at(0xffff_fda0);
    let anchor_b = f.at(0xffff_fd90);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, anchor_a));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, anchor_b));
    typed_call!(
        crate::scene::FAMILY,
        0x004b_4d10,
        crate::scene::unplaced_a_004::copy_four_floats_quiet(
            e,
            crate::word_as(vector_50),
            crate::word_as(anchor_a)
        )
    );
    let origin = typed_call!(
        crate::scene::FAMILY,
        0x004b_4ec0,
        crate::scene::unplaced_a_004::motion_position_from_part(e, crate::word_as(hit))
    )
    .addr();
    e.inline_helper()
        .call(0x0096_1190, &args![anchor_a, origin]);
    let transform = typed_call!(
        crate::scene::FAMILY,
        0x004b_4f00,
        crate::scene::unplaced_a_004::motion_member_at_10(e, crate::word_as(hit))
    )
    .addr();
    let transform = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, transform));
    let produced = typed_call!(
        crate::scene::FAMILY,
        0x004b_4d10,
        crate::scene::unplaced_a_004::copy_four_floats_quiet(
            e,
            crate::word_as(vector_60),
            crate::word_as(anchor_b)
        )
    )
    .addr();
    typed_call!(
        crate::havok::FAMILY,
        0x004b_4ab0,
        crate::havok::maths::rows_times_vector(
            e,
            crate::word_as(produced),
            crate::word_as(transform),
            crate::word_as(anchor_a)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(vector_60),
            crate::word_as(anchor_b)
        )
    );

    let grabbed = e.get(this, PlayerCharacter::pGrabbedObject);
    let loaded = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(grabbed))
    )
    .into_ret()
    .u32();
    let cell = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(loaded))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_33c0,
        crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(e, crate::word_as(cell))
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
    )
    .into_ret()
    .u32();
    let action = if block != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_5040,
            crate::forms::operations::bhk_mouse_spring_action_bhk_mouse_spring_action(
                e,
                crate::word_as(block),
                crate::word_as(params)
            )
        )
        .addr()
    } else {
        0
    };
    let spring_slot = this.byte_add(0x634);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(spring_slot),
            crate::word_as(action)
        )
    );
    let spring = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, spring_slot));
    let grabbed = e.get(this, PlayerCharacter::pGrabbedObject);
    let loaded = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(grabbed))
    )
    .into_ret()
    .u32();
    let cell = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(loaded))
    )
    .into_ret()
    .u32();
    e.vcall(spring, 0x9c, &args![cell]);
    let grabbed = e.get(this, PlayerCharacter::pGrabbedObject);
    let loaded = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(grabbed))
    )
    .into_ret()
    .u32();
    let cell = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(loaded))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_33c0,
        crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(e, crate::word_as(cell))
    );
    let node = e.vcall(obj, 0x1d0, &args![]).u32();
    let weight = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_c300,
        crate::env::impact::tree_mass(e, crate::word_as(node))
    );
    e.set(this, PlayerCharacter::fGrabObjectWeight, weight);
}
/// `(extra list)`: the extra data object whose `+0xc` list the walkers read.
const FUNCTION_00422700: u32 = 0x0042_2700;
/// `(actor)`: its current package (`MobileObject::GetCurrentPackage`).
const FUNCTION_009344A0: u32 = 0x0093_44a0;
/// `(package)`: package type.
const FUNCTION_0041CA90: u32 = 0x0041_ca90;
/// `(float, 3D)` cdecl: image space modifier for a hit distance.
const FUNCTION_005D2860: u32 = 0x005d_2860;
/// `(modifier)` cdecl: triggers an image space modifier.
const FUNCTION_005299A0: u32 = 0x0052_99a0;
/// `(float)` cdecl: the distance returned by `00648a80`.
const FLOAT_FUNCTION_00648A80: u32 = 0x0064_8a80;

// Typed from 00962290
/// `PlayerCharacter::PlayImpactBasedHitShader` (Xbox PDB): for a `reference`
/// with a 3D (virtual `+0x1d0`), takes the distance to it (`00439ef0`
/// subtraction, `00457990` length, `00648a80`) and, when positive and the
/// object `011f2250` has no value at `+8`, triggers the image space modifier
/// `005d2860(distance, 3D)` returns (`005299a0`).
pub fn player_character_play_impact_based_hit_shader(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    reference: Ptr,
) {
    if reference.addr() == 0 || e.vcall(reference.addr(), 0x1d0, &args![]).u32() == 0 {
        return;
    }
    let own_position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
    let other_position = e.vcall(reference.addr(), 0x1f4, &args![]).u32();
    let distance = e.with_stack(12, |e, offset| {
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(other_position),
                crate::word_as(offset),
                crate::word_as(own_position)
            )
        );
        let length = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(offset))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::forms::FAMILY,
            0x0064_8a80,
            crate::forms::entry_conditions::gameplayformulas_query_record_2(
                e,
                crate::word_as(length)
            )
        )
        .into_ret()
        .f32()
    });
    let zero: f64 = e.global(ZERO_DOUBLE);
    if f64::from(distance).partial_cmp(&zero) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    if typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, OBJECT_011F2250)
    ) != 0
    {
        return;
    }
    let node = e.vcall(reference.addr(), 0x1d0, &args![]).u32();
    // 00962331 / 00962337: the cdecl `005d2860` reads the two pushed words without popping
    // them; they are the last two words of the cdecl `005299a0` (`(form, strength,
    // target)`, one ADD ESP,0xc after both).
    let modifier = e.call(FUNCTION_005D2860, &args![distance, node]).u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_99a0,
        crate::cell_refs::scene_effects::form_trigger(
            e,
            crate::word_as(modifier),
            crate::word_as(distance),
            crate::word_as(node)
        )
    );
}

// Typed from 00962620
/// Counts the entries of the player's extra data list at `+0xc` of
/// `00422700` that still qualify: each must have a process (`008d8520`), a
/// package (`009344a0`) of type 1 (`0041ca90`) and virtual `+0x2c8` equal to
/// the player. An entry that does not qualify is removed (`00905330`) and
/// the count restarts from the head of the list. The walk ends at a node
/// without an item.
pub fn fn_00962620(e: &mut Engine, _this: Ptr<PlayerCharacter>) -> u32 {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let mut count = 0;
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    let extra = typed_call!(
        crate::dispatch::FAMILY,
        0x0042_2700,
        crate::dispatch::extra::followers(e, crate::word_as(list))
    )
    .addr();
    if extra == 0 || e.mem.u32(extra + 0xc) == 0 {
        return count;
    }
    let mut node = e.mem.u32(extra + 0xc);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item == 0 {
            break;
        }
        let mut qualifies = false;
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, item)) != 0
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(item))
            )
            .into_ret()
            .u32()
                != 0
        {
            let package = typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(item))
            )
            .into_ret()
            .u32();
            qualifies = typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                == 1
                && e.vcall(item, 0x2c8, &args![]).u32() == player;
        }
        if qualifies {
            count += 1;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        } else {
            let head = e.mem.u32(extra + 0xc);
            e.with_stack(4, |e, cell| {
                e.mem.set_u32(cell.addr(), item);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(head),
                        crate::word_as(cell)
                    )
                );
            });
            node = e.mem.u32(extra + 0xc);
            count = 0;
        }
    }
    count
}

// Typed from 00962720
/// True when `item` is in the list at `+0xc` of the player's extra data
/// (`005d43c0` +0x44, `00422700`); the walk ends at a node without an item.
pub fn fn_00962720(e: &mut Engine, _this: Ptr<PlayerCharacter>, item: u32) -> bool {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    let extra = typed_call!(
        crate::dispatch::FAMILY,
        0x0042_2700,
        crate::dispatch::extra::followers(e, crate::word_as(list))
    )
    .addr();
    if extra == 0 || e.mem.u32(extra + 0xc) == 0 {
        return false;
    }
    let mut node = e.mem.u32(extra + 0xc);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        if e.mem.u32(slot) == item {
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

/// `(value as f32) * scale` rounded to `f32` the way the stores of the x87
/// code do.
fn scaled(value: f32, scale: f32) -> f32 {
    (f64::from(value) * f64::from(scale)) as f32
}

/// Size of the emulated frame of [`fn_009614b0`] (its locals reach down to
/// `[EBP - 0x6c0]`), and where `EBP` is in it.
const DROP_POSITION_FRAME: u32 = 0x700;
const DROP_POSITION_EBP: u32 = 0x6e0;

/// Copies the three floats at `source` to `destination`.
fn copy_vector3(e: &mut Engine, source: u32, destination: u32) {
    for word in 0..3 {
        let value = e.mem.u32(source + word * 4);
        e.mem.set_u32(destination + word * 4, value);
    }
}

// Typed from 009614b0
/// Finds where `object` can be dropped in front of the player, writing the
/// position to the vector at `out`: the object's bound size and the player's
/// character controller radius give the object_size. With `rotate` set the
/// drop angle (`fDropAngleMod`, +0x870) is advanced first and remembered in
/// `fLastDropAngleMod` (+0x874). Then up to `steps` candidate directions
/// (`steps` is 0xa with `search`, else 0), each rotated a further share of a
/// turn, are tried: a ray from the eye position, then a sphere shape
/// swept against the world; the first free spot is stored in `out` and the
/// function answers true. When none is free and `search` is set, the
/// player's position raised by a clamped amount is used and the answer is
/// true; otherwise it answers whether a spot was found. The exception
/// frame is not translated; the 0x6c0-byte frame is emulated so that the
/// locals the callees receive by address keep the layout the game gives
/// them.
pub fn fn_009614b0(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    object: Ptr,
    out: Ptr,
    search: u8,
    rotate: u8,
) -> bool {
    // `EBP` is on a 16-byte boundary in the exe (`AND ESP,0xfffffff0` before `MOV EBP,ESP`).
    e.with_stack(DROP_POSITION_FRAME + 0x10, |e, raw| {
        let frame = Frame {
            ebp: (raw.addr() + DROP_POSITION_EBP + 0xf) & !0xf,
        };
        drop_position_in_frame(e, frame, this, object, out, search, rotate)
    })
}

fn drop_position_in_frame(
    e: &mut Engine,
    f: Frame,
    this: Ptr<PlayerCharacter>,
    object: Ptr,
    out: Ptr,
    search: u8,
    rotate: u8,
) -> bool {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let two: f64 = e.global(DOUBLE_TWO);
    let half: f64 = e.global(DOUBLE_HALF);
    let full_turn: f64 = e.global(DOUBLE_TWO_PI);
    let zero: f64 = e.global(ZERO_DOUBLE);

    let bound = typed_call!(
        crate::forms::FAMILY,
        0x0050_ebf0,
        crate::forms::object::bound_size(e, crate::word_as(object))
    )
    .into_ret()
    .f32();
    let object_size = (x87_step(bound as f64) * two).single();
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    let radius = typed_call!(
        crate::havok::FAMILY,
        0x00c6_e280,
        crate::havok::world::controller_radius(e, crate::word_as(controller))
    )
    .into_ret()
    .f32();
    let radius_scaled = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_87d0,
        crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(radius))
    )
    .into_ret()
    .f32();
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let factor = setting_float(e, SETTING_011D0628);
    let reach = (factor as f64 * scale as f64) as f32;

    let eye_position = f.at(neg(0x38));
    let eye_direction = f.at(neg(0x44));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye_position));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye_direction));
    typed_call!(
        crate::ai::FAMILY,
        0x008a_ff80,
        crate::ai::actor_melee::eye_vector(
            e,
            crate::word_as(this),
            crate::word_as(eye_position),
            crate::word_as(eye_direction),
            crate::word_as(1u32)
        )
    );
    let rotation = f.at(neg(0x68));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));

    if rotate != 0 {
        let angle = e.get(this, PlayerCharacter::fDropAngleMod);
        if angle as f64 != zero {
            let step = ((x87_step(object_size as f64) * half) / reach as f64).single();
            let limited = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(1.0f32), crate::word_as(step))
            )
            .into_ret()
            .f32();
            let change = typed_call!(
                crate::scene::FAMILY,
                0x004b_5510,
                crate::scene::unplaced_a_004::asinf_outer(e, crate::word_as(limited))
            )
            .into_ret()
            .f32();
            let angle = e.get(this, PlayerCharacter::fDropAngleMod);
            e.set(
                this,
                PlayerCharacter::fDropAngleMod,
                (change as f64 + angle as f64) as f32,
            );
        }
        let angle = e.get(this, PlayerCharacter::fDropAngleMod);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(rotation),
                crate::word_as(angle)
            )
        );
        e.set(this, PlayerCharacter::fLastDropAngleMod, angle);
        let step = ((x87_step(object_size as f64) * half) / reach as f64).single();
        let limited = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(1.0f32), crate::word_as(step))
        )
        .into_ret()
        .f32();
        let change = typed_call!(
            crate::scene::FAMILY,
            0x004b_5510,
            crate::scene::unplaced_a_004::asinf_outer(e, crate::word_as(limited))
        )
        .into_ret()
        .f32();
        let angle = e.get(this, PlayerCharacter::fDropAngleMod);
        e.set(
            this,
            PlayerCharacter::fDropAngleMod,
            (change as f64 + angle as f64) as f32,
        );
        let angle = e.get(this, PlayerCharacter::fDropAngleMod);
        if angle as f64 > full_turn {
            e.set(
                this,
                PlayerCharacter::fDropAngleMod,
                (x87_step(angle as f64) - full_turn).single(),
            );
        }
    } else {
        let last = e.get(this, PlayerCharacter::fLastDropAngleMod);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(rotation),
                crate::word_as(last)
            )
        );
    }

    let mut found = false;
    let steps: i32 = if search != 0 { 0xa } else { 0 };
    let direction = f.at(0xffff_ff78);
    let mut attempt: i32 = 0;
    while !found && attempt <= steps {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(rotation),
                crate::word_as(direction),
                crate::word_as(eye_direction)
            )
        );
        if attempt != 0 {
            e.mem.set_f32(f.at(neg(0x80)), 0.0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(direction))
            );
            let share =
                (x87_step((attempt - 1) as f64) * (x87_step(full_turn) / steps as f64)).single();
            let partial = f.at(0xffff_ff4c);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, partial));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0c90,
                crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                    e,
                    crate::word_as(partial),
                    crate::word_as(share)
                )
            );
            let turned = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4500,
                crate::dispatch::math::rotate(
                    e,
                    crate::word_as(partial),
                    crate::word_as(f.at(0xffff_ff40)),
                    crate::word_as(direction)
                )
            )
            .addr();
            copy_vector3(e, turned, direction);
        }
        let mut spot_found = false;
        let ray = f.at(0xffff_fe80);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3c20,
            crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(
                e,
                crate::word_as(f.at(0xffff_fe7c)),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(
                e,
                crate::word_as(f.at(0xffff_fe7c)),
                crate::word_as(0x2au32)
            )
        );
        let owner = typed_call!(
            crate::ai::FAMILY,
            0x0093_1ed0,
            crate::ai::movement::controller_word(
                e,
                crate::word_as(player),
                crate::word_as(f.at(0xffff_fe78))
            )
        )
        .into_ret()
        .u32();
        let filter = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(
                e,
                crate::word_as(f.at(0xffff_fe7c)),
                crate::word_as(filter)
            )
        );
        let filter_word = e.mem.u32(f.at(0xffff_fe7c));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(ray),
                crate::word_as(filter_word)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(ray),
                crate::word_as(eye_position)
            )
        );
        let total = (reach as f64 + object_size as f64) as f32;
        let end = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(direction),
                crate::word_as(f.at(0xffff_fe68)),
                crate::word_as(total)
            )
        )
        .addr();
        typed_call!(
            crate::interface::FAMILY,
            0x007f_68a0,
            crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
                e,
                crate::word_as(ray),
                crate::word_as(end)
            )
        );
        let collector = f.at(0xffff_fb40);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a70,
            crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(collector))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3fb0,
            crate::cell_refs::lifecycle::clear_p_all_collector(
                e,
                crate::word_as(ray),
                crate::word_as(collector)
            )
        );
        let player_loaded = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let held = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(player_loaded))
        )
        .into_ret()
        .u32();
        if e.vcall(held, 0xc8, &args![ray]).bool() {
            let sum = (x87_step(reach as f64) + object_size as f64).value();
            let list = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(collector))
            )
            .addr();
            let first_hit = typed_call!(
                crate::forms::FAMILY,
                0x004a_46b0,
                crate::forms::methods::get_stride(e, crate::word_as(list), crate::word_as(0u32))
            )
            .into_ret()
            .u32();
            let fraction = e.mem.f32(first_hit + 0x10);
            let hit_distance = (fraction as f64 * sum) as f32;
            let pulled_back =
                (x87_step(hit_distance as f64) - x87_step(object_size as f64) / two).single();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(
                    e,
                    crate::word_as(direction),
                    crate::word_as(pulled_back)
                )
            );
            let position = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(eye_position),
                    crate::word_as(f.at(0xffff_fb1c)),
                    crate::word_as(direction)
                )
            )
            .addr();
            copy_vector3(e, position, out.addr());
            let x = e.mem.f32(direction);
            let y = e.mem.f32(direction + 4);
            let horizontal = f.at(0xffff_fb10);
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, horizontal, x, y, 0.0f32)
            );
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(horizontal))
            )
            .into_ret()
            .f32();
            let margin = (x87_step(length as f64) - x87_step(object_size as f64) / two).value();
            let margin = (margin) as f32;
            if (x87_step(margin as f64) - radius_scaled as f64).value() > zero {
                spot_found = true;
            }
        } else {
            let beyond = (x87_step(object_size as f64) / two + reach as f64).single();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(
                    e,
                    crate::word_as(direction),
                    crate::word_as(beyond)
                )
            );
            let position = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(eye_position),
                    crate::word_as(f.at(0xffff_fafc)),
                    crate::word_as(direction)
                )
            )
            .addr();
            copy_vector3(e, position, out.addr());
            spot_found = true;
        }
        if spot_found {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))
            )
            .into_ret()
            .u32();
            let shape = if block != 0 {
                let sphere_radius = (x87_step(object_size as f64) / two).single();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_e950,
                    crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(
                        e,
                        crate::word_as(block),
                        crate::word_as(sphere_radius),
                        crate::word_as(1u32)
                    )
                )
                .addr()
            } else {
                0
            };
            let shape_slot = f.at(0xffff_fae8);
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(shape_slot),
                    crate::word_as(shape)
                )
            );
            let owner = typed_call!(
                crate::ai::FAMILY,
                0x0093_1ed0,
                crate::ai::movement::controller_word(
                    e,
                    crate::word_as(player),
                    crate::word_as(f.at(0xffff_fae4))
                )
            )
            .into_ret()
            .u32();
            let filter = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            let phantom_slot = f.at(0xffff_fae0);
            typed_call!(
                crate::havok::FAMILY,
                0x0062_2290,
                crate::havok::cell_mopp::pack3(
                    e,
                    crate::word_as(phantom_slot),
                    crate::word_as(0x2au32),
                    crate::word_as(filter),
                    crate::word_as(0u32)
                )
            );
            let construction = f.at(0xffff_fa80);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_e090,
                crate::cell_refs::lifecycle::tesobjectrefr_query_2(e, crate::word_as(construction))
            );
            let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, phantom_slot));
            e.mem.set_u32(construction, phantom);
            let shape_value =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, shape_slot));
            let shape_body = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_e750,
                crate::dispatch::scene::character_proxy(e, crate::word_as(shape_value))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(construction + 4, shape_body);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_e120,
                crate::cell_refs::operations::tesobjectrefr_invoke_offset_2(
                    e,
                    crate::word_as(f.at(0xffff_faa0))
                )
            );
            let position_copy = f.at(0xffff_fa70);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position_copy));
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(
                    e,
                    crate::word_as(position_copy),
                    crate::word_as(out)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x004b_4db0,
                crate::scene::unplaced_a_004::load_four_lane_floats(
                    e,
                    crate::word_as(f.at(0xffff_fad0)),
                    crate::word_as(position_copy)
                )
            );
            let phantom_object = f.at(0xffff_fa58);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_e2d0,
                crate::cell_refs::components::bhk_simple_shape_phantom_bhk_simple_shape_phantom(
                    e,
                    crate::word_as(phantom_object),
                    crate::word_as(construction)
                )
            );
            let loaded = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let cell = typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(loaded))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::havok::FAMILY,
                0x00c8_5810,
                crate::havok::world_object::add(
                    e,
                    crate::word_as(phantom_object),
                    crate::word_as(cell)
                )
            );
            let pair_collector = f.at(0xffff_f940);
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_d350,
                crate::env::trap::construct_all_pairs(e, crate::word_as(pair_collector))
            );
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_d310,
                crate::env::trap::reset_all_pairs(e, crate::word_as(pair_collector))
            );
            typed_call!(
                crate::havok::FAMILY,
                0x0062_3150,
                crate::havok::decal_caster::target_pointer_slot(
                    e,
                    crate::word_as(phantom_object),
                    crate::word_as(pair_collector)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_f420,
                crate::havok::methods::bhk_phantom_remove(e, crate::word_as(phantom_object))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(shape_slot),
                    crate::word_as(0u32)
                )
            );
            let bodies = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(pair_collector))
            )
            .into_ret()
            .u32();
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, bodies)) == 0 {
                found = true;
            }
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_d4b0,
                crate::env::trap::destroy_all_pairs(e, crate::word_as(pair_collector))
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_eec0,
                crate::havok::lifecycle::bhk_simple_shape_phantom_destructor(
                    e,
                    crate::word_as(phantom_object)
                )
            );
            typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_ea90,
                crate::refr_3d::collision::fn_0056ea90(e, crate::word_as(construction))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(shape_slot))
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3bc0,
            crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
        );
        attempt += 1;
    }

    if !found && search != 0 {
        let share = (x87_step(object_size as f64) / two).single();
        let ground: f32 = e.global(F32_CONSTANT_0101E6EC);
        let raise = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(ground), crate::word_as(share))
        )
        .into_ret()
        .f32();
        let position = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(this))
        )
        .addr();
        copy_vector3(e, position, out.addr());
        let height = e.mem.f32(out.addr() + 8);
        e.mem
            .set_f32(out.addr() + 8, (height as f64 + raise as f64) as f32);
        return true;
    }
    found
}
/// `Actor::GetAnimAction` (Xbox PDB).
const ACTOR_GET_ANIM_ACTION: u32 = 0x008a_7570;
/// `Actor::GetEyeVector` (Xbox PDB) `(actor, position out, direction out, flag)`.
const ACTOR_GET_EYE_VECTOR: u32 = 0x008a_ff80;
/// `Actor::GetIronSights` (Xbox PDB).
const ACTOR_GET_IRON_SIGHTS: u32 = 0x008b_bc10;
/// `Actor::SetIronSights` (Xbox PDB) `(actor, flag, flag, flag)`.
const ACTOR_SET_IRON_SIGHTS: u32 = 0x008b_b650;
/// Returns `this + 0x44` (the embedded extra data list of a reference).
const ADD_44_TO_ADDRESS: u32 = 0x005d_43c0;
/// Returns `this + 0x8c`.
const ADD_8C_TO_ADDRESS: u32 = 0x0045_bb80;
/// Copies the 16 bytes at the argument into `this + 0x100`.
const COPY_16_BYTES_TO_OFFSET_100: u32 = 0x0071_2e60;
/// `30.0` (`double`).
const DOUBLE_30: u32 = 0x0101_db88;
/// `5.0` (`double`).
const DOUBLE_5: u32 = 0x0102_0998;
/// `0.5` (`double`).
const DOUBLE_HALF: u32 = 0x0101_1588;
/// `1.0` (`double`).
const DOUBLE_ONE: u32 = 0x0101_2070;
/// `2.0` (`double`).
const DOUBLE_TWO: u32 = 0x0101_1590;
/// `2 * pi` (`double`).
const DOUBLE_TWO_PI: u32 = 0x0101_ff48;
/// `TESObjectREFR::FindReferenceFor3D` (Xbox PDB), cdecl `(3D)`.
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
/// Function-local static: the first of the two state objects of [`fn_0095de30`].
const FIRST_STATE_OBJECT_SLOT: u32 = 0x011e_0d54;
/// Function-local static: the second of the two state objects of [`fn_0095de30`].
const SECOND_STATE_OBJECT_SLOT: u32 = 0x011e_0d50;
/// Reads the byte at +4 (the form type of a `TESForm`).
const FORM_GET_TYPE: u32 = 0x0040_1170;
/// Byte flag written by the field-of-view update ([`fn_0095de30`]).
const FOV_MOVING_FLAG: u32 = 0x011a_3b31;
/// Reads the signed byte at +0xf4.
const GET_BYTE_AT_F4: u32 = 0x0044_6390;
/// `MobileObject::GetCharController` (Xbox PDB).
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// `Interface::IsInMenuMode` (Xbox PDB).
const INTERFACE_IS_IN_MENU_MODE: u32 = 0x0070_2360;
/// `ItemChange::GetPoison` (Xbox PDB).
const ITEM_CHANGE_GET_POISON: u32 = 0x004b_dcc0;
/// `ItemChange::HasModEffectActive` (Xbox PDB) `(change, mod, float out)`.
const ITEM_CHANGE_HAS_MOD_EFFECT: u32 = 0x004b_d8d0;
/// Removes an item from a `BSSimpleList` `(list, &item)`.
const LIST_REMOVE: u32 = 0x0090_5330;
/// `MagicTarget::IsSpellTarget` (Xbox PDB) `(target, item, flag)`.
const MAGIC_TARGET_IS_SPELL_TARGET: u32 = 0x0082_2b90;
/// `bhkMouseSpringAction::bhkMouseSpringAction` (Xbox PDB) `(block, parameters)`.
const MOUSE_SPRING_ACTION_NEW: u32 = 0x004b_5040;
/// `TESObjectREFR::GetScale` (Xbox PDB).
const OBJECT_GET_SCALE: u32 = 0x0056_7400;
/// `bhkPhantom::Remove` (Xbox PDB).
const PHANTOM_REMOVE: u32 = 0x00c9_f420;
/// `PlayerCharacter::IsDemigodMode` (Xbox PDB).
const PLAYER_IS_DEMIGOD_MODE: u32 = 0x0095_26f0;
/// `PlayerCharacter::IsGodMode` (Xbox PDB).
const PLAYER_IS_GOD_MODE: u32 = 0x0095_26b0;
/// `PlayerCharacter::IsPipboyActive` (Xbox PDB).
const PLAYER_IS_PIPBOY_ACTIVE: u32 = 0x0096_7ae0;
/// Reads the dword at +0x15c.
const READ_DWORD_AT_15C: u32 = 0x008d_85e0;
/// Reads the dword at +0x40.
const READ_DWORD_AT_40: u32 = 0x008d_6f30;
/// Reads the dword at +0xac.
const READ_DWORD_AT_AC: u32 = 0x0066_29f0;
/// Reads the float at +0x110, returned in ST0.
const READ_FLOAT_AT_110: u32 = 0x0050_8070;
/// Reads the float at +0xbc, returned in ST0.
const READ_FLOAT_AT_BC: u32 = 0x0099_e040;
/// Reads the float at +0xc, returned in ST0.
const READ_FLOAT_AT_C: u32 = 0x0084_d030;
/// `Script::SetActionFlag` (Xbox PDB), cdecl `(0, extra data list, flag)`.
const SCRIPT_SET_ACTION_FLAG: u32 = 0x005a_c750;
/// Pointer to the value of a boolean setting object.
const SETTING_BOOL_POINTER: u32 = 0x0040_8d60;
/// The float value of a setting object, in ST0.
const SETTING_FLOAT_VALUE: u32 = 0x0045_0410;
/// Stores its byte argument at +4.
const SET_BYTE_AT_4: u32 = 0x004f_15a0;
/// `NiPointer` assignment `(slot, new)`: releases the old, takes the new.
const SMART_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `bhkSphereShape::bhkSphereShape` (Xbox PDB) `(block, radius, flag)`.
const SPHERE_SHAPE_NEW: u32 = 0x0056_e950;
/// `sprintf` (cdecl).
const SPRINTF: u32 = 0x00ec_623a;
/// Function of the state object `(object, float)`.
const STATE_OBJECT_ADVANCE: u32 = 0x0094_6140;
/// Function of the state object, answers a flag.
const STATE_OBJECT_CHECK: u32 = 0x0094_6280;
/// Function of the state object, answers a float in ST0.
const STATE_OBJECT_GET: u32 = 0x0094_6190;
/// Function-local statics' init guard of [`fn_0095de30`] (bit 0 and bit 1).
const STATE_OBJECT_GUARD: u32 = 0x011e_0d58;
/// Constructor of the 0x1a0-byte state object.
const STATE_OBJECT_NEW: u32 = 0x0093_9880;
/// Function of the state object `(object, float, float, float)`.
const STATE_OBJECT_SET: u32 = 0x0094_6020;
/// Tests bit 1 of the dword at +0x244.
const TEST_BIT_2_AT_244: u32 = 0x0042_ce10;
/// Tests bit 1 of the byte at +0x100.
const TEST_BIT_2_BYTE_AT_100: u32 = 0x0052_4b40;
/// Tests whether the dword at +8 is not zero.
const TEST_DWORD_AT_8: u32 = 0x0052_5430;
/// Length of the `NiPoint3` at `this`, in ST0.
const VECTOR_LENGTH: u32 = 0x0045_7990;
/// `NiPoint3` subtraction `(this, out, other)`.
const VECTOR_SUBTRACT: u32 = 0x0043_9ef0;
/// `bhkWorldObject::Add` (Xbox PDB).
const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The function at `008a89a0` (called as its callers do).
const ACTOR_FUNCTION_008A89A0: u32 = 0x008a_89a0;
/// The function at `00aa13e0` (called as its callers do).
const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;
/// The function at `004ae750` (called as its callers do).
const BODY_LOOKUP_004AE750: u32 = 0x004a_e750;
/// The `float` constant at `01016264`.
const DEFAULT_VALUE_01016264: u32 = 0x0101_6264;
/// The `double` constant at `01018a90`.
const F64_CONSTANT_01018A90: u32 = 0x0101_8a90;
/// The `double` constant at `0101ffa0`.
const F64_CONSTANT_0101FFA0: u32 = 0x0101_ffa0;
/// The byte flag at `011e07b8`.
const FLAG_011E07B8: u32 = 0x011e_07b8;
/// The `float` constant at `01017868`.
const F32_CONSTANT_01017868: u32 = 0x0101_7868;
/// The `float` constant at `0101e6ec`.
const F32_CONSTANT_0101E6EC: u32 = 0x0101_e6ec;
/// The `float` constant at `00408840`.
const FLOAT_FUNCTION_00408840: u32 = 0x0040_8840;
/// The `float` constant at `005dc330`.
const FLOAT_FUNCTION_005DC330: u32 = 0x005d_c330;
/// The string at `0108b3b4`.
const FORMAT_0108B3B4: u32 = 0x0108_b3b4;
/// The function at `00404010` (called as its callers do).
const FUNCTION_00404010: u32 = 0x0040_4010;
/// The function at `0040ebd0` (called as its callers do).
const FUNCTION_0040EBD0: u32 = 0x0040_ebd0;
/// The function at `00413f40` (called as its callers do).
const FUNCTION_00413F40: u32 = 0x0041_3f40;
/// The function at `00436aa0` (called as its callers do).
const FUNCTION_00436AA0: u32 = 0x0043_6aa0;
/// The function at `00439180` (called as its callers do).
const FUNCTION_00439180: u32 = 0x0043_9180;
/// The function at `00439e90` (called as its callers do).
const FUNCTION_00439E90: u32 = 0x0043_9e90;
/// The function at `00439ef0` (called as its callers do).
const FUNCTION_00439EF0: u32 = 0x0043_9ef0;
/// The function at `0043b4d0` (called as its callers do).
const FUNCTION_0043B4D0: u32 = 0x0043_b4d0;
/// The function at `0043b4f0` (called as its callers do).
const FUNCTION_0043B4F0: u32 = 0x0043_b4f0;
/// The function at `00444d00` (called as its callers do).
const FUNCTION_00444D00: u32 = 0x0044_4d00;
/// The function at `00457990` (called as its callers do).
const FUNCTION_00457990: u32 = 0x0045_7990;
/// The function at `00458620` (called as its callers do).
const FUNCTION_00458620: u32 = 0x0045_8620;
/// The function at `004587d0` (called as its callers do).
const FUNCTION_004587D0: u32 = 0x0045_87d0;
/// The function at `0045bb20` (called as its callers do).
const FUNCTION_0045BB20: u32 = 0x0045_bb20;
/// The function at `0045cec0` (called as its callers do).
const FUNCTION_0045CEC0: u32 = 0x0045_cec0;
/// The function at `00461130` (called as its callers do).
const FUNCTION_00461130: u32 = 0x0046_1130;
/// The function at `004a0c10` (called as its callers do).
const FUNCTION_004A0C10: u32 = 0x004a_0c10;
/// The function at `004a0c90` (called as its callers do).
const FUNCTION_004A0C90: u32 = 0x004a_0c90;
/// The function at `004a39f0` (called as its callers do).
const FUNCTION_004A39F0: u32 = 0x004a_39f0;
/// The function at `004a3a20` (called as its callers do).
const FUNCTION_004A3A20: u32 = 0x004a_3a20;
/// The function at `004a3c20` (called as its callers do).
const FUNCTION_004A3C20: u32 = 0x004a_3c20;
/// The function at `004a3da0` (called as its callers do).
const FUNCTION_004A3DA0: u32 = 0x004a_3da0;
/// The function at `004a3e00` (called as its callers do).
const FUNCTION_004A3E00: u32 = 0x004a_3e00;
/// The function at `004a3f70` (called as its callers do).
const FUNCTION_004A3F70: u32 = 0x004a_3f70;
/// The function at `004a3fb0` (called as its callers do).
const FUNCTION_004A3FB0: u32 = 0x004a_3fb0;
/// The function at `004b3ab0` (called as its callers do).
const FUNCTION_004B3AB0: u32 = 0x004b_3ab0;
/// The function at `004b4500` (called as its callers do).
const FUNCTION_004B4500: u32 = 0x004b_4500;
/// The function at `004b4ab0` (called as its callers do).
const FUNCTION_004B4AB0: u32 = 0x004b_4ab0;
/// The function at `004b4d10` (called as its callers do).
const FUNCTION_004B4D10: u32 = 0x004b_4d10;
/// The function at `004b4db0` (called as its callers do).
const FUNCTION_004B4DB0: u32 = 0x004b_4db0;
/// The function at `004b4e50` (called as its callers do).
const FUNCTION_004B4E50: u32 = 0x004b_4e50;
/// The function at `004b4ec0` (called as its callers do).
const FUNCTION_004B4EC0: u32 = 0x004b_4ec0;
/// The function at `004b4f00` (called as its callers do).
const FUNCTION_004B4F00: u32 = 0x004b_4f00;
/// The function at `004b52f0` (called as its callers do).
const FUNCTION_004B52F0: u32 = 0x004b_52f0;
/// The function at `004b5510` (called as its callers do).
const FUNCTION_004B5510: u32 = 0x004b_5510;
/// The function at `004b5a20` (called as its callers do).
const FUNCTION_004B5A20: u32 = 0x004b_5a20;
/// The function at `004b5a80` (called as its callers do).
const FUNCTION_004B5A80: u32 = 0x004b_5a80;
/// The function at `00517670` (called as its callers do).
const FUNCTION_00517670: u32 = 0x0051_7670;
/// The function at `00553f70` (called as its callers do).
const FUNCTION_00553F70: u32 = 0x0055_3f70;
/// The function at `00553fc0` (called as its callers do).
const FUNCTION_00553FC0: u32 = 0x0055_3fc0;
/// The function at `0056e090` (called as its callers do).
const FUNCTION_0056E090: u32 = 0x0056_e090;
/// The function at `0056e120` (called as its callers do).
const FUNCTION_0056E120: u32 = 0x0056_e120;
/// The function at `0056e2d0` (called as its callers do).
const FUNCTION_0056E2D0: u32 = 0x0056_e2d0;
/// The function at `0056ea90` (called as its callers do).
const FUNCTION_0056EA90: u32 = 0x0056_ea90;
/// The function at `0059ce80` (called as its callers do).
const FUNCTION_0059CE80: u32 = 0x0059_ce80;
/// The function at `00622290` (called as its callers do).
const FUNCTION_00622290: u32 = 0x0062_2290;
/// The function at `00623150` (called as its callers do).
const FUNCTION_00623150: u32 = 0x0062_3150;
/// The function at `00624b70` (called as its callers do).
const FUNCTION_00624B70: u32 = 0x0062_4b70;
/// The function at `0062c300` (called as its callers do).
const FUNCTION_0062C300: u32 = 0x0062_c300;
/// The function at `0062d310` (called as its callers do).
const FUNCTION_0062D310: u32 = 0x0062_d310;
/// The function at `0062d350` (called as its callers do).
const FUNCTION_0062D350: u32 = 0x0062_d350;
/// The function at `0062d4b0` (called as its callers do).
const FUNCTION_0062D4B0: u32 = 0x0062_d4b0;
/// The function at `007033d0` (called as its callers do).
const FUNCTION_007033D0: u32 = 0x0070_33d0;
/// The function at `00703430` (called as its callers do).
const FUNCTION_00703430: u32 = 0x0070_3430;
/// The function at `00703e80` (called as its callers do).
const FUNCTION_00703E80: u32 = 0x0070_3e80;
/// The function at `007f3bd0` (called as its callers do).
const FUNCTION_007F3BD0: u32 = 0x007f_3bd0;
/// The function at `007f68a0` (called as its callers do).
const FUNCTION_007F68A0: u32 = 0x007f_68a0;
/// The function at `00822f70` (called as its callers do).
const FUNCTION_00822F70: u32 = 0x0082_2f70;
/// The function at `008248e0` (called as its callers do).
const FUNCTION_008248E0: u32 = 0x0082_48e0;
/// The function at `008c71b0` (called as its callers do).
const FUNCTION_008C71B0: u32 = 0x008c_71b0;
/// The function at `00931ed0` (called as its callers do).
const FUNCTION_00931ED0: u32 = 0x0093_1ed0;
/// The function at `00950610` (called as its callers do).
const FUNCTION_00950610: u32 = 0x0095_0610;
/// The function at `00963eb0` (called as its callers do).
const FUNCTION_00963EB0: u32 = 0x0096_3eb0;
/// The function at `0096a350` (called as its callers do).
const FUNCTION_0096A350: u32 = 0x0096_a350;
/// The function at `0096a370` (called as its callers do).
const FUNCTION_0096A370: u32 = 0x0096_a370;
/// The function at `00c66fd0` (called as its callers do).
const FUNCTION_00C66FD0: u32 = 0x00c6_6fd0;
/// The function at `00c6e280` (called as its callers do).
const FUNCTION_00C6E280: u32 = 0x00c6_e280;
/// The function at `00c8e940` (called as its callers do).
const FUNCTION_00C8E940: u32 = 0x00c8_e940;
/// The function at `0050ebf0` (called as its callers do).
const GET_BOUND_SIZE_0050EBF0: u32 = 0x0050_ebf0;
/// The function at `004a3bc0` (called as its callers do).
const HIT_COLLECTOR_DELETE_004A3BC0: u32 = 0x004a_3bc0;
/// The function at `004a46b0` (called as its callers do).
const HIT_COLLECTOR_GET_004A46B0: u32 = 0x004a_46b0;
/// The function at `004a3a70` (called as its callers do).
const HIT_COLLECTOR_NEW_004A3A70: u32 = 0x004a_3a70;
/// The function at `00460140` (called as its callers do).
const IDENTITY_00460140: u32 = 0x0046_0140;
/// The data at `011e0d4c`.
const LAST_OBJECT_011E0D4C: u32 = 0x011e_0d4c;
/// The data at `011f2250`.
const OBJECT_011F2250: u32 = 0x011f_2250;
/// The data at `011f6394`.
const OBJECT_011F6394: u32 = 0x011f_6394;
/// The data at `004543c0`.
const OBJECT_FUNCTION_004543C0: u32 = 0x0045_43c0;
/// The data at `005533c0`.
const OBJECT_FUNCTION_005533C0: u32 = 0x0055_33c0;
/// The function at `004b4f40` (called as its callers do).
const PARAMS_NEW_004B4F40: u32 = 0x004b_4f40;
/// The function at `00c9eec0` (called as its callers do).
const PHANTOM_DELETE_00C9EEC0: u32 = 0x00c9_eec0;
/// The global at `011ddf38`, holding a pointer.
const POINTER_011DDF38: u32 = 0x011d_df38;
/// The global at `011e07d0`, holding a pointer.
const POINTER_011E07D0: u32 = 0x011e_07d0;
/// The global at `011f21cc`, holding a pointer.
const POINTER_011F21CC: u32 = 0x011f_21cc;
/// The setting object at `011ce344`.
const SETTING_011CE344: u32 = 0x011c_e344;
/// The setting object at `011ce5a0`.
const SETTING_011CE5A0: u32 = 0x011c_e5a0;
/// The setting object at `011ce870`.
const SETTING_011CE870: u32 = 0x011c_e870;
/// The setting object at `011cea44`.
const SETTING_011CEA44: u32 = 0x011c_ea44;
/// The setting object at `011cfe2c`.
const SETTING_011CFE2C: u32 = 0x011c_fe2c;
/// The setting object at `011cfeec`.
const SETTING_011CFEEC: u32 = 0x011c_feec;
/// The setting object at `011d0048`.
const SETTING_011D0048: u32 = 0x011d_0048;
/// The setting object at `011d0220`.
const SETTING_011D0220: u32 = 0x011d_0220;
/// The setting object at `011d0358`.
const SETTING_011D0358: u32 = 0x011d_0358;
/// The setting object at `011d0628`.
const SETTING_011D0628: u32 = 0x011d_0628;
/// The setting object at `011d08c8`.
const SETTING_011D08C8: u32 = 0x011d_08c8;
/// The setting object at `011d0e4c`.
const SETTING_011D0E4C: u32 = 0x011d_0e4c;
/// The setting object at `011d0ffc`.
const SETTING_011D0FFC: u32 = 0x011d_0ffc;
/// The setting object at `011d1260`.
const SETTING_011D1260: u32 = 0x011d_1260;
/// The setting object at `011d1604`.
const SETTING_011D1604: u32 = 0x011d_1604;
/// The setting object at `011d1728`.
const SETTING_011D1728: u32 = 0x011d_1728;
/// The setting object at `011d177c`.
const SETTING_011D177C: u32 = 0x011d_177c;
/// The setting object at `011d183c`.
const SETTING_011D183C: u32 = 0x011d_183c;
/// The setting object at `011d18a8`.
const SETTING_011D18A8: u32 = 0x011d_18a8;
/// The setting object at `011d1a08`.
const SETTING_011D1A08: u32 = 0x011d_1a08;
/// The setting object at `011d1b44`.
const SETTING_011D1B44: u32 = 0x011d_1b44;
/// The setting object at `011d1c7c`.
const SETTING_011D1C7C: u32 = 0x011d_1c7c;
/// The setting object at `011d2748`.
const SETTING_011D2748: u32 = 0x011d_2748;
/// The setting object at `011d2814`.
const SETTING_011D2814: u32 = 0x011d_2814;
/// The setting object at `011d34f8`.
const SETTING_011D34F8: u32 = 0x011d_34f8;
/// The setting object at `011d3684`.
const SETTING_011D3684: u32 = 0x011d_3684;
/// The setting object at `011d38b8`.
const SETTING_011D38B8: u32 = 0x011d_38b8;
/// The setting object at `011d48dc`.
const SETTING_011D48DC: u32 = 0x011d_48dc;
/// The setting object at `011d4a2c`.
const SETTING_011D4A2C: u32 = 0x011d_4a2c;
/// The setting object at `011d4e94`.
const SETTING_011D4E94: u32 = 0x011d_4e94;
/// The setting object at `011e0970`.
const SETTING_011E0970: u32 = 0x011e_0970;
/// The setting object at `011e097c`.
const SETTING_011E097C: u32 = 0x011e_097c;
/// The setting object at `011e0b1c`.
const SETTING_011E0B1C: u32 = 0x011e_0b1c;
/// The setting object at `011e0b84`.
const SETTING_011E0B84: u32 = 0x011e_0b84;
/// The setting object at `01203150`.
const SETTING_01203150: u32 = 0x0120_3150;
/// The setting object at `0120315c`.
const SETTING_0120315C: u32 = 0x0120_315c;
/// The setting object at `01203168`.
const SETTING_01203168: u32 = 0x0120_3168;
/// The setting object at `01203174`.
const SETTING_01203174: u32 = 0x0120_3174;
/// The function at `00633c90` (called as its callers do).
const SMART_POINTER_ASSIGN_00633C90: u32 = 0x0063_3c90;
/// The data at `011ad840`.
const SOURCE_011AD840: u32 = 0x011a_d840;
/// The function at `00408da0` (called as its callers do).
const STRING_OR_EMPTY_00408DA0: u32 = 0x0040_8da0;
/// The data at `011a9484`.
const UP_VECTOR_011A9484: u32 = 0x011a_9484;
/// The holder of the player's camera (`ECX` of [`READ_DWORD_AT_AC`]).
const GET_CAMERA_HOLDER: u32 = 0x0045_c670;

impl Frame {
    fn at(self, offset: u32) -> u32 {
        self.ebp.wrapping_add(offset)
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0095_d0b0,
            player_character_add_eat_drink_item(Ptr<PlayerCharacter>, Ptr) -> bool
        ),
        entry!(0x0095_d160, fn_0095d160(Ptr<PlayerCharacter>) -> i32),
        entry!(
            0x0095_d450,
            fn_0095d450(Ptr<PlayerCharacter>, Ptr, u32, u8, u8) -> bool
        ),
        entry!(
            0x0095_d850,
            fn_0095d850(Ptr<PlayerCharacter>, Ptr, u32, u8) -> bool
        ),
        entry!(0x0095_ddc0, fn_0095ddc0(Ptr<PlayerCharacter>, u32) -> i32),
        entry!(0x0095_de30, fn_0095de30(Ptr<PlayerCharacter>, f32)),
        entry!(0x0095_e6f0, fn_0095e6f0(Ptr<PlayerCharacter>, u32)),
        entry!(
            0x0095_eb10,
            player_character_remove_queued_enchantment(Ptr<PlayerCharacter>, Ptr)
        ),
        entry!(
            0x0095_ec40,
            player_character_cast_queued_enchantments(Ptr<PlayerCharacter>)
        ),
        entry!(0x0095_ed80, fn_0095ed80(Ptr<PlayerCharacter>)),
        entry!(
            0x0095_f930,
            player_character_create_mouse_spring(Ptr<PlayerCharacter>, Ptr, u32, f32)
        ),
        entry!(
            0x0096_14b0,
            fn_009614b0(Ptr<PlayerCharacter>, Ptr, Ptr, u8, u8) -> bool
        ),
        entry!(
            0x0096_2290,
            player_character_play_impact_based_hit_shader(Ptr<PlayerCharacter>, Ptr)
        ),
        entry!(0x0096_2620, fn_00962620(Ptr<PlayerCharacter>) -> u32),
        entry!(0x0096_2720, fn_00962720(Ptr<PlayerCharacter>, u32) -> bool),
    ]
}
