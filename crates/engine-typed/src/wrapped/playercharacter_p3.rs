use engine_core::prelude::*;
use engine_core::x87::{x87_quiet, x87_step};

use engine_core::types::{BSSimpleArray, BSSimpleList, NiPoint3};
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `PlayerCharacter` (Xbox PDB), 0xE50 bytes on PC. Only the fields the
    /// translations use are listed; each is at the PDB offset minus 0x10.
    /// Members that are objects embedded by value are `Inline<..>`: their
    /// address is what the code uses.
    pub struct PlayerCharacter: 0xE50 {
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

/// `PlayerCharacter::pSingleton`: the global holding the player's pointer.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;

// Typed from 0095d3f0
/// Equips an item from the player's inventory, by the way its kind asks for.
pub fn fn_0095d3f0(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    item: Ptr,
    mode: u32,
    flag: u8,
    stack_all: u8,
) -> u8 {
    if item.addr() != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0049_38c0,
            crate::forms::fields::run_read_u8_at_384(e, crate::word_as(item))
        )
        .into_ret()
        .bool()
    {
        return typed_call!(
            crate::ai::FAMILY,
            0x0095_d450,
            crate::ai::player_character_p3::fn_0095d450(
                e,
                crate::word_as(this),
                crate::word_as(item),
                crate::word_as(mode),
                crate::word_as(flag),
                crate::word_as(stack_all)
            )
        )
        .into_ret()
        .u8();
    }
    e.vcall(this.addr(), 0x3e8, &args![item, mode, flag]).u8()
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

// Typed from 0095f6c0
/// Picks up, holds or lets go of the object the player grabs, by the state of the grab key.
pub fn fn_0095f6c0(e: &mut Engine, this: Ptr<PlayerCharacter>, delta: f32) {
    let owner = e.global::<u32>(MAIN_SINGLETON);
    let controls = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(owner))
    )
    .into_ret()
    .u32();
    let control_down = typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4660,
        crate::game_update::controls::control_state(
            e,
            crate::word_as(controls),
            crate::word_as(0x1bu32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32()
        != 0;
    if control_down {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_5ad0,
            crate::interface::interface_cpp_p2::fn_00705ad0(e, crate::word_as(0u32))
        );
    }
    let mode = typed_call!(
        crate::interface::FAMILY,
        0x0070_5a90,
        crate::interface::interface_cpp_p2::fn_00705a90(e)
    )
    .into_ret()
    .i32();
    let mode_is_1 = mode == 1;
    let mode_is_2 = mode == 2;
    if mode == 1 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_5ad0,
            crate::interface::interface_cpp_p2::fn_00705ad0(e, crate::word_as(2u32))
        );
    }
    let spring_slot = this.byte_add(0x634);
    if !control_down
        && e.mem.u8(GRAB_HELD) == 0
        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, spring_slot)) == 0
        && !mode_is_1
        && !mode_is_2
    {
        return;
    }

    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, spring_slot)) != 0 {
        if e.get(this, PlayerCharacter::eGrabType) == 1 {
            if (e.mem.u8(GRAB_HELD) != 0 && !control_down) || mode_is_2 {
                e.call(0x0096_0520, &args![this, x87_quiet(delta)]);
            } else {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_1280,
                    crate::ai::methods::playercharacter_release(e, crate::word_as(this))
                );
                e.mem.set_u8(GRAB_HELD, 0);
            }
        }
        return;
    }

    if !(control_down || mode_is_1) {
        return;
    }
    if e.get(this, PlayerCharacter::eGrabType) != 0 {
        return;
    }
    let target = typed_call!(
        crate::interface::FAMILY,
        0x0070_3350,
        crate::interface::interface_cpp::fn_00703350(e)
    )
    .into_ret()
    .u32();
    if target == 0 {
        return;
    }
    // JIP LN NVSE's G06 at `0x0095F7FE` (group GH2's row and handler; JIP's own): the seam
    // with the target answers whether its base is an ash pile (JIP's form flag), in place of
    // the exe's two compares with the ash and goo pile activators: a low byte of 1 (an ash pile)
    // stops here, 0 goes on (GH2's format).
    // One load while JIP is not installed.
    let jip_ash_pile = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0095_f7fe, &[target])
    } else {
        None
    };
    match jip_ash_pile {
        Some(answer) if answer & 0xff != 0 => return,
        Some(_) => {}
        None => {
            let target_kind = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target));
            if target_kind == e.global::<u32>(ASH_PILE_ACTIVATOR) {
                return;
            }
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target))
                == e.global::<u32>(GOO_PILE_ACTIVATOR)
            {
                return;
            }
        }
    }
    let node = e.vcall(target, 0x1d0, &args![]).u32();
    let collision = if node != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_5260,
            crate::forms::impact_records::find_first_collision_object(e, crate::word_as(node))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    let body = if collision != 0 {
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if body == 0 {
        return;
    }
    if e.vcall(body, 0x94, &args![]).u32() == 0 {
        return;
    }
    let weight = typed_call!(
        crate::forms::FAMILY,
        0x004b_5400,
        crate::forms::methods::globalfunc_query_body_of_object(e, crate::word_as(body))
    )
    .into_ret()
    .f32();
    let limit = setting_float(e, GRAB_WEIGHT_WALKING);
    if !matches!(
        weight.partial_cmp(&limit),
        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
    ) {
        return;
    }
    let distance = x87_quiet(e.global(PICK_RAY_LENGTH));
    typed_call!(
        crate::ai::FAMILY,
        0x0095_f930,
        crate::ai::player_character_p3::player_character_create_mouse_spring(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(target)),
            crate::word_as(1u32),
            crate::word_as(distance)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, spring_slot)) != 0 {
        e.vcall(target, 0x48, &args![4u32]);
    }
    e.mem.set_u8(GRAB_HELD, 1);
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_13c0,
        crate::extra_data::rooms::guard_two_words(
            e,
            crate::word_as(extra),
            crate::word_as(target),
            crate::word_as(this)
        )
    );
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0041_0140,
        crate::cell_refs::extra_list::remove_extra_of_type(
            e,
            crate::word_as(extra),
            crate::word_as(0x7cu32)
        )
    );
}

/// The locals of a function whose stack frame a translation emulates in one
/// heap block: [`Frame::at`] is the address `offset` from the game's frame pointer,
/// offsets written as the code has them (negative ones as 32-bit values).
#[derive(Clone, Copy)]
struct Frame {
    ebp: u32,
}

/// `-value` as the 32-bit offset that lies `value` below the frame pointer.
fn neg(value: u32) -> u32 {
    0u32.wrapping_sub(value)
}

// Typed from 009613c0
/// `PlayerCharacter::UpdateDropSpring`: holds an object dropped from the inventory until the key is let go. True while
/// it is held.
pub fn player_character_update_drop_spring(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    delta: f32,
) -> bool {
    if e.get(this, PlayerCharacter::eGrabType) == 2 {
        let owner = e.global::<u32>(MAIN_SINGLETON);
        let controls = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        let spring_slot = this.byte_add(0x634);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, spring_slot)) == 0 {
            let scale = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7400,
                crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
            )
            .into_ret()
            .f64();
            let factor = setting_float(e, DROP_DISTANCE);
            let distance = (x87_step(f64::from(factor)) * scale).single();
            let grabbed = e.get(this, PlayerCharacter::pGrabbedObject);
            typed_call!(
                crate::ai::FAMILY,
                0x0095_f930,
                crate::ai::player_character_p3::player_character_create_mouse_spring(
                    e,
                    crate::word_as(this),
                    crate::word_as(grabbed.cast::<()>()),
                    crate::word_as(2u32),
                    crate::word_as(distance)
                )
            );
        }
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, spring_slot)) != 0 {
            let query = |e: &mut Engine, state: u32| {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4660,
                    crate::game_update::controls::control_state(
                        e,
                        crate::word_as(controls),
                        crate::word_as(4u32),
                        crate::word_as(state)
                    )
                )
                .into_ret()
                .u32()
                    != 0
            };
            if query(e, 2) || (!query(e, 1) && !query(e, 0)) {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_1280,
                    crate::ai::methods::playercharacter_release(e, crate::word_as(this))
                );
            } else {
                e.call(0x0096_0520, &args![this, x87_quiet(delta)]);
            }
        }
    }
    e.get(this, PlayerCharacter::eGrabType) == 2
}

/// Size of the emulated frame of [`fn_00960520`] (its locals reach down to
/// 0x6cc below the frame pointer), and where the frame pointer is in it.
const UPDATE_SPRING_FRAME: u32 = 0x700;
const UPDATE_SPRING_EBP: u32 = 0x6e0;

/// Releases the grab and destroys the ray-hit collector the update built.
fn release_and_destroy_collector(e: &mut Engine, this: Ptr<PlayerCharacter>, collector: u32) {
    typed_call!(
        crate::ai::FAMILY,
        0x0096_1280,
        crate::ai::methods::playercharacter_release(e, crate::word_as(this))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3bc0,
        crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
    );
}

// Typed from 00960520
/// Pulls the grabbed object to the point in front of the player, or lets go when it is stuck, too far or too heavy.
pub fn fn_00960520(e: &mut Engine, this: Ptr<PlayerCharacter>, _unused_1: f32) {
    e.with_stack(UPDATE_SPRING_FRAME + 0x10, |e, raw| {
        let frame = Frame {
            ebp: (raw.addr() + UPDATE_SPRING_EBP + 0xf) & !0xf,
        };
        update_spring_in_frame(e, frame, this)
    });
}

fn update_spring_in_frame(e: &mut Engine, f: Frame, this: Ptr<PlayerCharacter>) {
    let spring_slot = this.byte_add(0x634);
    let spring_of =
        |e: &mut Engine| typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, spring_slot));
    if e.get(this, PlayerCharacter::pGrabbedObject).is_null() {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_1280,
            crate::ai::methods::playercharacter_release(e, crate::word_as(this))
        );
        return;
    }
    let spring = spring_of(e);
    if spring == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_1280,
            crate::ai::methods::playercharacter_release(e, crate::word_as(this))
        );
        return;
    }
    let spring = spring_of(e);
    if typed_call!(
        crate::magic::FAMILY,
        0x0082_aeb0,
        crate::magic::telekinesis_effect::tk_object_word_18_passed(e, crate::word_as(spring))
    )
    .into_ret()
    .u32()
        == 0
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
        let body = typed_call!(
            crate::havok::FAMILY,
            0x00c6_fd20,
            crate::havok::character_controller::fn_00c6fd20(e, crate::word_as(controller))
        )
        .into_ret()
        .u32();
        let spring = spring_of(e);
        let spring_body = typed_call!(
            crate::magic::FAMILY,
            0x0082_aeb0,
            crate::magic::telekinesis_effect::tk_object_word_18_passed(e, crate::word_as(spring))
        )
        .into_ret()
        .u32();
        if body == spring_body
            && typed_call!(
                crate::ai::FAMILY,
                0x0096_1260,
                crate::ai::fields::playercharacter_read_u32_at_608(
                    e,
                    crate::word_as(Ptr::<()>::new(controller))
                )
            )
            .into_ret()
            .u32()
                == 1
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_1280,
                crate::ai::methods::playercharacter_release(e, crate::word_as(this))
            );
            return;
        }
    }

    let player = |e: &Engine| e.global::<u32>(PLAYER_CHARACTER);
    let grabbed = |e: &Engine| e.get(this, PlayerCharacter::pGrabbedObject).addr();
    let start_offset = 0.0f32;
    let reach = e.get(this, PlayerCharacter::fGrabDistance);
    let mut length = (x87_step(f64::from(reach)) + f64::from(start_offset)).single();
    let eye_position = f.at(neg(0x30));
    let eye_direction = f.at(neg(0x3c));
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
    let ray = f.at(0xffff_ff10);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray))
    );
    let spring = spring_of(e);
    let entity = typed_call!(
        crate::magic::FAMILY,
        0x0082_aee0,
        crate::magic::telekinesis_effect::tk_object_word_18(e, crate::word_as(spring))
    )
    .into_ret()
    .u32();
    let entity_body = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a80,
        crate::forms::operations::globalfunc_query_3(e, crate::word_as(entity))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4f0,
        crate::dispatch::scene::loaded_3d(
            e,
            crate::word_as(entity_body),
            crate::word_as(f.at(0xffff_ff04))
        )
    );
    let owner = typed_call!(
        crate::ai::FAMILY,
        0x0093_1ed0,
        crate::ai::movement::controller_word(
            e,
            crate::word_as(player(e)),
            crate::word_as(f.at(0xffff_ff00))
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
            crate::word_as(f.at(0xffff_ff04)),
            crate::word_as(filter)
        )
    );
    let filter_word = e.mem.u32(f.at(0xffff_ff04));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f70,
        crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
            e,
            crate::word_as(ray),
            crate::word_as(filter_word)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3da0,
        crate::cell_refs::decal_picks::fn_004a3da0(
            e,
            crate::word_as(ray),
            crate::word_as(eye_position)
        )
    );
    let end = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(eye_direction),
            crate::word_as(f.at(0xffff_fef4)),
            crate::word_as(length)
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
    let collector = f.at(0xffff_fbd0);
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
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player(e)))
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
        let one: f64 = e.global(DOUBLE_ONE);
        let mut fraction = 1.0f32;
        let mut index: i32 = 0;
        while f64::from(fraction) == one {
            let list = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(collector))
            )
            .addr();
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list))
                .into_ret()
                .i32();
            if index >= count {
                break;
            }
            let list = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(collector))
            )
            .addr();
            let hit = typed_call!(
                crate::forms::FAMILY,
                0x004a_46b0,
                crate::forms::methods::get_stride(
                    e,
                    crate::word_as(list),
                    crate::word_as(index as u32)
                )
            )
            .into_ret()
            .u32();
            let copy = f.at(0xffff_fb60);
            typed_call!(
                crate::pathing::FAMILY,
                0x0069_6c30,
                crate::pathing::navmesh_misc::copy_assign_54(
                    e,
                    crate::word_as(copy),
                    crate::word_as(hit)
                )
            );
            let collidable = e.mem.u32(f.at(0xffff_fbb0));
            let av_object = typed_call!(
                crate::forms::FAMILY,
                0x004b_5820,
                crate::forms::file_records::get_av_object_for_collidable(
                    e,
                    crate::word_as(collidable)
                )
            )
            .into_ret()
            .u32();
            if av_object != 0 {
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(av_object))
                )
                .into_ret()
                .u32();
                if reference != 0 && reference != grabbed(e) && reference != player(e) {
                    fraction = x87_quiet(e.mem.f32(f.at(0xffff_fb70)));
                }
            }
            index += 1;
        }
        let blocked =
            (x87_step(f64::from(fraction)) * f64::from(length) - f64::from(start_offset)).single();
        length = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32), crate::word_as(blocked))
        )
        .into_ret()
        .f32();
        if e.get(this, PlayerCharacter::eGrabType) == 3 {
            e.set(this, PlayerCharacter::fGrabDistance, length);
        }
    }

    if e.get(this, PlayerCharacter::eGrabType) == 3 {
        let second_ray = f.at(0xffff_faa0);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3c20,
            crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(second_ray))
        );
        let word = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(
                e,
                crate::word_as(entity_body),
                crate::word_as(f.at(0xffff_fa9c))
            )
        )
        .addr();
        let word = e.mem.u32(word);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(second_ray),
                crate::word_as(word)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(second_ray),
                crate::word_as(eye_position)
            )
        );
        let object = grabbed(e);
        let node = e.vcall(object, 0x1d0, &args![]).u32();
        let position_owner = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
        let position = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, position_owner)
        );
        for word in 0..3 {
            let value = e.mem.u32(position + word * 4);
            e.mem.set_u32(f.at(0xffff_fa90) + word * 4, value);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3eb0,
            crate::cell_refs::decal_picks::fn_004a3eb0(
                e,
                crate::word_as(second_ray),
                crate::word_as(f.at(0xffff_fa90))
            )
        );
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player(e)))
        )
        .into_ret()
        .u32()
            != 0
        {
            let player_loaded = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player(e)))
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
            if e.vcall(held, 0xc8, &args![second_ray]).bool() {
                let picked = typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_6fb0,
                    crate::havok::methods::bhk_pick_data_get_ni_av_object(
                        e,
                        crate::word_as(second_ray)
                    )
                )
                .addr();
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(picked))
                )
                .into_ret()
                .u32();
                if reference != 0
                    && grabbed(e) != reference
                    && !e.vcall(reference, 0x100, &args![]).bool()
                {
                    release_and_destroy_collector(e, this, collector);
                    return;
                }
            }
        }
    }

    let transform_a = f.at(0xffff_fa70);
    let anchor_a = f.at(0xffff_fa60);
    let anchor_b = f.at(0xffff_fa50);
    let transform = f.at(0xffff_fa10);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, transform_a));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, anchor_a));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, anchor_b));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ded0,
        crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(transform))
    );
    let spring = spring_of(e);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_1200,
        crate::ai::methods::playercharacter_invoke_body_lookup(
            e,
            crate::word_as(Ptr::<()>::new(spring)),
            crate::word_as(Ptr::<()>::new(anchor_b))
        )
    );
    let spring = spring_of(e);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_1230,
        crate::ai::methods::playercharacter_invoke_body_lookup_2(
            e,
            crate::word_as(Ptr::<()>::new(spring)),
            crate::word_as(Ptr::<()>::new(anchor_a))
        )
    );
    e.vcall(entity_body, 0xf4, &args![transform]);
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            crate::word_as(transform_a),
            crate::word_as(transform),
            crate::word_as(anchor_a)
        )
    );
    typed_call!(crate::ai::FAMILY, 0x0096_1190, crate::ai::process_actions::playercharacter_initialize_count(e, crate::word_as(transform_a), crate::word_as(anchor_b)); inline);
    let difference = typed_call!(
        crate::env::FAMILY,
        0x0063_0b40,
        crate::env::water::vector_length(
            e,
            crate::word_as(transform_a),
            crate::word_as(f.at(0xffff_fa00))
        )
    )
    .into_ret()
    .u32();
    let squared = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_86d0,
        crate::cell_refs::tes_p2::fn_004586d0(e, crate::word_as(difference))
    )
    .into_ret()
    .f32();
    let separation = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_87d0,
        crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(squared))
    )
    .into_ret()
    .f32();
    if e.get(this, PlayerCharacter::eGrabType) != 3 {
        let limit: f64 = e.global(DOUBLE_96);
        if f64::from(separation) > limit {
            release_and_destroy_collector(e, this, collector);
            return;
        }
    }

    let entity_count = typed_call!(
        crate::havok::FAMILY,
        0x00c9_c380,
        crate::havok::methods::hkpentity_get_offset(e, crate::word_as(entity))
    )
    .into_ret()
    .i32();
    let mut heaviest = 0.0f32;
    let mut index: i32 = 0;
    while index < entity_count {
        let member = typed_call!(
            crate::havok::FAMILY,
            0x00c9_c390,
            crate::havok::simulation_operations::hkpentity_get(
                e,
                crate::word_as(entity),
                crate::word_as(index as u32)
            )
        )
        .into_ret()
        .u32();
        if member != 0 {
            let form = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, member));
            if e.vcall(form, 0x20, &args![]).u32() == 0xb {
                let owner = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(member))
                )
                .into_ret()
                .u32();
                let selected = if owner == entity {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(member))
                    )
                    .into_ret()
                    .u32()
                } else {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(member))
                    )
                    .into_ret()
                    .u32()
                };
                if selected != 0 {
                    let mass = typed_call!(
                        crate::scene::FAMILY,
                        0x004b_4ea0,
                        crate::scene::unplaced_a_004::motion_get_mass(e, crate::word_as(selected))
                    )
                    .into_ret()
                    .f32();
                    if heaviest < mass {
                        heaviest = typed_call!(
                            crate::scene::FAMILY,
                            0x004b_4ea0,
                            crate::scene::unplaced_a_004::motion_get_mass(
                                e,
                                crate::word_as(selected)
                            )
                        )
                        .into_ret()
                        .f32();
                    }
                }
            }
        }
        index += 1;
    }
    let entity_mass = typed_call!(
        crate::scene::FAMILY,
        0x004b_4ea0,
        crate::scene::unplaced_a_004::motion_get_mass(e, crate::word_as(entity))
    )
    .into_ret()
    .f64();
    let ratio = (x87_step(f64::from(heaviest)) / entity_mass).single();
    let distance_limit = setting_float(e, MAX_CONTACT_DISTANCE);
    if distance_limit < separation {
        let ratio_limit = setting_float(e, MAX_CONTACT_MASS_RATIO);
        if ratio_limit < ratio {
            release_and_destroy_collector(e, this, collector);
            return;
        }
    }

    let object = grabbed(e);
    let mut node = e.vcall(object, 0x1d0, &args![]).u32();
    let has_flag_8 = typed_call!(
        crate::nimain::FAMILY,
        0x0062_4b70,
        crate::nimain::flags::find(e, crate::word_as(node), crate::word_as(8u32))
    )
    .into_ret()
    .u32()
        != 0;
    let has_flag_80 = typed_call!(
        crate::nimain::FAMILY,
        0x0062_4b70,
        crate::nimain::flags::find(e, crate::word_as(node), crate::word_as(0x80u32))
    )
    .into_ret()
    .u32()
        != 0;
    let mut member_of_group = has_flag_8;
    let object = grabbed(e);
    if e.vcall(object, 0x100, &args![]).bool() {
        let kind_object = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(
                e,
                crate::word_as(entity_body),
                crate::word_as(f.at(0xffff_f9d0))
            )
        )
        .addr();
        if typed_call!(
            crate::havok::FAMILY,
            0x0062_4070,
            crate::havok::filter::biped_layer(e, crate::word_as(kind_object))
        )
        .into_ret()
        .bool()
        {
            member_of_group = false;
            let group = e.vcall(node, 0xc, &args![]).u32();
            if group != 0
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(group), crate::word_as(0u32))
                )
                .addr()
                    != 0
            {
                node = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(group), crate::word_as(0u32))
                )
                .addr();
            }
            let owner_node = typed_call!(
                crate::forms::FAMILY,
                0x004b_5a20,
                crate::forms::operations::cast_collision_property(e, crate::word_as(entity))
            )
            .into_ret()
            .u32();
            let mut current = if owner_node != 0 {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, owner_node))
            } else {
                0
            };
            while current != 0 && current != group {
                if current == node {
                    member_of_group = true;
                }
                current = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(current))
                )
                .into_ret()
                .u32();
            }
        }
    }
    if node != 0 && member_of_group {
        let near = setting_float(e, HELPER_MIN_DISTANCE);
        if near < separation {
            let scale_a = setting_float(e, HELPER_SCALE);
            let near_again = setting_float(e, HELPER_MIN_DISTANCE);
            let excess = ((x87_step(f64::from(separation)) - f64::from(near_again))
                * f64::from(scale_a)
                / f64::from(separation))
            .single();
            let low = x87_quiet(setting_float(e, HELPER_WEIGHT_MIN));
            let high = x87_quiet(setting_float(e, HELPER_WEIGHT_MAX));
            let weight = typed_call!(
                crate::env::FAMILY,
                0x0062_c300,
                crate::env::impact::tree_mass(e, crate::word_as(node))
            )
            .into_ret()
            .f32();
            let clamped = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, crate::word_as(low), crate::word_as(weight))
            )
            .into_ret()
            .f32();
            let value = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(high), crate::word_as(clamped))
            )
            .into_ret()
            .f32();
            let mapped = typed_call!(
                crate::scene::FAMILY,
                0x004b_3ab0,
                crate::scene::maths::lerp(
                    e,
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(high),
                    crate::word_as(low),
                    crate::word_as(value)
                )
            )
            .into_ret()
            .f32();
            let factor: f64 = e.global(DOUBLE_MINUS_ONE);
            let strength = (x87_step(f64::from(excess)) * factor * f64::from(mapped)).single();
            let velocity = f.at(0xffff_f990);
            typed_call!(
                crate::scripts::FAMILY,
                0x005d_bf20,
                crate::scripts::command_queries::axis_vector(
                    e,
                    crate::word_as(velocity),
                    crate::word_as(strength)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x0062_7920,
                crate::havok::area_bound::scale_by(
                    e,
                    crate::word_as(transform_a),
                    crate::word_as(velocity)
                )
            );
            let object = grabbed(e);
            if has_flag_80 || e.vcall(object, 0x100, &args![]).bool() {
                let impulse = f.at(0xffff_f984);
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, impulse));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8620,
                    crate::cell_refs::tes_p2::fn_00458620(
                        e,
                        crate::word_as(impulse),
                        crate::word_as(transform_a)
                    )
                );
                typed_call!(
                    crate::env::FAMILY,
                    0x0062_b8d0,
                    crate::env::velocity::change_linear(
                        e,
                        crate::word_as(node),
                        crate::word_as(impulse),
                        crate::word_as(0u32)
                    )
                );
            } else {
                let spring = spring_of(e);
                let spring_entity = typed_call!(
                    crate::magic::FAMILY,
                    0x0082_aee0,
                    crate::magic::telekinesis_effect::tk_object_word_18(e, crate::word_as(spring))
                )
                .into_ret()
                .u32();
                if spring_entity != 0 {
                    let body_object = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_5a80,
                        crate::forms::operations::globalfunc_query_3(
                            e,
                            crate::word_as(spring_entity)
                        )
                    )
                    .into_ret()
                    .u32();
                    let vector = f.at(0xffff_f960);
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
                    let z = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0056_0d30,
                        crate::dispatch::math::lane(
                            e,
                            crate::word_as(transform_a),
                            crate::word_as(2u32)
                        )
                    )
                    .addr();
                    let z = x87_quiet(e.mem.f32(z));
                    let y = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0056_0d30,
                        crate::dispatch::math::lane(
                            e,
                            crate::word_as(transform_a),
                            crate::word_as(1u32)
                        )
                    )
                    .addr();
                    let y = x87_quiet(e.mem.f32(y));
                    let x = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0056_0d30,
                        crate::dispatch::math::lane(
                            e,
                            crate::word_as(transform_a),
                            crate::word_as(0u32)
                        )
                    )
                    .addr();
                    let x = x87_quiet(e.mem.f32(x));
                    typed_call!(
                        crate::scene::FAMILY,
                        0x004b_4d50,
                        crate::scene::unplaced_a_004::store_four_floats_raw(
                            e,
                            crate::word_as(vector),
                            crate::word_as(x),
                            crate::word_as(y),
                            crate::word_as(z),
                            crate::word_as(0.0f32)
                        )
                    );
                    let position = typed_call!(
                        crate::collision::FAMILY,
                        0x0056_0d80,
                        crate::collision::body::linear_velocity(e, crate::word_as(body_object))
                    )
                    .addr();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_3f70,
                        crate::cell_refs::cell_state::add_vectors(
                            e,
                            crate::word_as(vector),
                            crate::word_as(position)
                        )
                    );
                    typed_call!(
                        crate::havok::FAMILY,
                        0x0056_1690,
                        crate::havok::keyframe::object_set_linear_velocity(
                            e,
                            crate::word_as(body_object),
                            crate::word_as(vector)
                        )
                    );
                }
            }
        }
    }

    let target = f.at(0xffff_f948);
    let end = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(eye_direction),
            crate::word_as(f.at(0xffff_f954)),
            crate::word_as(length)
        )
    )
    .addr();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(eye_position),
            crate::word_as(target),
            crate::word_as(end)
        )
    );
    if controller != 0 {
        let pulled = f.at(0xffff_f93c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(eye_direction),
                crate::word_as(pulled),
                crate::word_as(length)
            )
        );
        let drop_check = e.mem.f32(f.at(neg(0x34)));
        let zero: f64 = e.global(ZERO_DOUBLE);
        if f64::from(drop_check) < zero {
            e.mem.set_f32(f.at(0xffff_f944), 0.0);
            let pulled_length = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7910,
                crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(pulled))
            )
            .into_ret()
            .f32();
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
            .f64();
            let margin: f64 = e.global(DOUBLE_5);
            let limit = (x87_step(scaled) + margin).single();
            if limit > pulled_length {
                let remaining = (x87_step(f64::from(limit)) - f64::from(pulled_length)).single();
                let moved = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(pulled),
                        crate::word_as(f.at(0xffff_f924)),
                        crate::word_as(remaining)
                    )
                )
                .addr();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(e, crate::word_as(target), crate::word_as(moved))
                );
            }
        }
    }
    let spring = spring_of(e);
    typed_call!(
        crate::ai::FAMILY,
        0x008c_5d90,
        crate::ai::run_008c51f0::build_and_forward(
            e,
            crate::word_as(spring),
            crate::word_as(target)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3bc0,
        crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
    );
}
/// `5.0` (`double`).
const DOUBLE_5: u32 = 0x0102_0998;
/// `96.0` (`double`).
const DOUBLE_96: u32 = 0x0107_2f98;
/// `-1.0` (`double`).
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
/// `1.0` (`double`).
const DOUBLE_ONE: u32 = 0x0101_2070;
/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// Set when a grab starts: the drag goes on once the key is up.
const GRAB_HELD: u32 = 0x011e_0d5c;
/// `1000.0` (`float`), the length the pick starts with.
const PICK_RAY_LENGTH: u32 = 0x0101_3974;
/// The ash pile activator (a form pointer).
const ASH_PILE_ACTIVATOR: u32 = 0x011c_a27c;
/// The goo pile activator (a form pointer).
const GOO_PILE_ACTIVATOR: u32 = 0x011c_a280;
/// The `Main` singleton (a pointer).
const MAIN_SINGLETON: u32 = 0x011d_ea0c;
/// `fZKeyMaxContactMassRatio`.
const MAX_CONTACT_MASS_RATIO: u32 = 0x011c_ffc4;
/// `fZKeyComplexHelperWeightMax`.
const HELPER_WEIGHT_MAX: u32 = 0x011d_037c;
/// `fZKeyComplexHelperWeightMin`.
const HELPER_WEIGHT_MIN: u32 = 0x011d_04d8;
/// `fPlayerDropDistance`.
const DROP_DISTANCE: u32 = 0x011d_0628;
/// `fZKeyMaxContactDistance`.
const MAX_CONTACT_DISTANCE: u32 = 0x011d_0664;
/// `fZKeyComplexHelperScale`.
const HELPER_SCALE: u32 = 0x011d_0808;
/// `fGrabMaxWeightWalking`.
const GRAB_WEIGHT_WALKING: u32 = 0x011d_1230;
/// `fZKeyComplexHelperMinDistance`.
const HELPER_MIN_DISTANCE: u32 = 0x011d_1308;

impl Frame {
    fn at(self, offset: u32) -> u32 {
        self.ebp.wrapping_add(offset)
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0095_d3f0,
            fn_0095d3f0(Ptr<PlayerCharacter>, Ptr, u32, u8, u8) -> u8
        ),
        entry!(0x0095_f6c0, fn_0095f6c0(Ptr<PlayerCharacter>, f32)),
        entry!(0x0096_0520, fn_00960520(Ptr<PlayerCharacter>, f32)),
        entry!(
            0x0096_13c0,
            player_character_update_drop_spring(Ptr<PlayerCharacter>, f32) -> bool
        ),
    ]
}
