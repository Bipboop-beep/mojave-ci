use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, BSSimpleList, NiPoint3};
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `Actor` (Xbox PDB), `0x1b4` bytes on PC (the PDB's `0x1c4` minus the `0x10`
    /// bytes of `TESForm` the PC build lacks). Offsets are the PC ones; only
    /// the fields the translations use are listed.
    pub struct Actor: 0x1b4 {
        /// `pCurrentProcess` (Xbox PDB): `BaseProcess *`.
        0x68 pCurrentProcess: Ptr,
        /// `fUpdateTargetTimer` (Xbox PDB), randomised by the initializer.
        0x74 fUpdateTargetTimer: f32,
        /// `bIgnoreChangeAnimationCall` (Xbox PDB), cleared by the initializer.
        0x7E bIgnoreChangeAnimationCall: u8,
        /// `pRagdollController` (Xbox PDB): `bhkRagdollController *`.
        0xAC pRagdollController: Ptr,
        /// `pPenetrationDetection` (Xbox PDB): `bhkRagdollPenetrationUtil *`.
        0xB0 pPenetrationDetection: Ptr,
        /// `ePersuasionEmotion` (Xbox PDB).
        0xB4 ePersuasionEmotion: u32,
        /// `fEmotionValue` (Xbox PDB).
        0xB8 fEmotionValue: f32,
        /// `bProcessMe` (Xbox PDB).
        0xBC bProcessMe: bool,
        /// `pMyKiller` (Xbox PDB).
        0xC0 pMyKiller: Ptr,
        /// `bMurderAlarm` (Xbox PDB).
        0xC4 bMurderAlarm: bool,
        /// `fCheckMyDeadBodyTimer` (Xbox PDB).
        0xC8 fCheckMyDeadBodyTimer: f32,
        /// `fDeadBodyAlarm` (Xbox PDB).
        0xCC fDeadBodyAlarm: f32,
        /// `bBlockPostAnim` (Xbox PDB).
        0xF0 bBlockPostAnim: bool,
        /// `bReloadTargetQueued` (Xbox PDB).
        0xF1 bReloadTargetQueued: bool,
        /// `DispModifierList` (Xbox PDB `+0x10c`): `BSSimpleList<DispositionModifier *>`,
        /// the list head embedded in the actor.
        0xFC DispModifierList: Inline<BSSimpleList>,
        /// `bInCombat` (Xbox PDB).
        0x104 bInCombat: bool,
        /// `eLifeState` (Xbox PDB).
        0x108 eLifeState: u32,
        /// `eCriticalStage` (Xbox PDB).
        0x10C eCriticalStage: u32,
        /// `eQueuedattack` (Xbox PDB).
        0x110 eQueuedattack: u32,
        /// `fLastUpdate` (Xbox PDB).
        0x114 fLastUpdate: f32,
        /// `bDeadFlag` (Xbox PDB).
        0x118 bDeadFlag: bool,
        /// `iVisFlags` (Xbox PDB).
        0x11C iVisFlags: u32,
        /// `iLastSeenTime` (Xbox PDB).
        0x120 iLastSeenTime: u32,
        /// `bForceRun` (Xbox PDB).
        0x124 bForceRun: bool,
        /// `bForceSneak` (Xbox PDB).
        0x125 bForceSneak: bool,
        /// `bForceUpdateQuestTarget` (Xbox PDB).
        0x126 bForceUpdateQuestTarget: bool,
        /// `bSearchingInCombat` (Xbox PDB).
        0x127 bSearchingInCombat: bool,
        /// `pCurrentCombatTarget` (Xbox PDB).
        0x128 pCurrentCombatTarget: Ptr,
        /// `pCurrentCombatTargetArray` (Xbox PDB).
        0x12C pCurrentCombatTargetArray: Ptr,
        /// `pCurrentCombatMemberArray` (Xbox PDB).
        0x130 pCurrentCombatMemberArray: Ptr,
        /// `bAttackOnNextTheft` (Xbox PDB).
        0x134 bAttackOnNextTheft: bool,
        /// `iThiefCrimeStamp` (Xbox PDB).
        0x138 iThiefCrimeStamp: u32,
        /// `iMinorCrimes` (Xbox PDB).
        0x13C iMinorCrimes: u32,
        /// `iMajorCrimes` (Xbox PDB).
        0x140 iMajorCrimes: u32,
        /// `bIgnoreCrime` (Xbox PDB).
        0x144 bIgnoreCrime: bool,
        /// `bEVPBuffered` (Xbox PDB).
        0x145 bEVPBuffered: bool,
        /// `bResetAI` (Xbox PDB).
        0x146 bResetAI: bool,
        /// `pTemplateActorBase` (Xbox PDB).
        0x148 pTemplateActorBase: Ptr,
        /// `bInWater` (Xbox PDB).
        0x14C bInWater: bool,
        /// `bSwimming` (Xbox PDB).
        0x14D bSwimming: bool,
        /// `bUpdateLighting` (Xbox PDB).
        0x14E bUpdateLighting: bool,
        /// `iActionValue` (Xbox PDB).
        0x150 iActionValue: u32,
        /// `fTimeronAction` (Xbox PDB).
        0x154 fTimeronAction: f32,
        /// `fHeadTrackTimer` (Xbox PDB).
        0x158 fHeadTrackTimer: f32,
        /// `bWasInFrustum` (Xbox PDB).
        0x15C bWasInFrustum: bool,
        /// `bShouldRotateToTrack` (Xbox PDB).
        0x15D bShouldRotateToTrack: bool,
        /// `fEditorLocZRot` (Xbox PDB).
        0x16C fEditorLocZRot: f32,
        /// `pEditorLocForm` (Xbox PDB).
        0x170 pEditorLocForm: Ptr,
        /// `bSetOnDeath` (Xbox PDB).
        0x174 bSetOnDeath: bool,
        /// `bContainerReset` (Xbox PDB).
        0x175 bContainerReset: bool,
        /// `bFootIKInRange` (Xbox PDB).
        0x18C bFootIKInRange: bool,
        /// `bPlayerTeammate` (Xbox PDB).
        0x18D bPlayerTeammate: bool,
        /// `bLightingUpdatedNonMoving` (Xbox PDB).
        0x18E bLightingUpdatedNonMoving: bool,
        /// `pActorMover` (Xbox PDB).
        0x190 pActorMover: Ptr,
        /// `pLastHitData` (Xbox PDB).
        0x194 pLastHitData: Ptr,
        /// `pInitialPackage` (Xbox PDB).
        0x198 pInitialPackage: Ptr,
        /// `pContinuousBeamPersistant` (Xbox PDB).
        0x1A0 pContinuousBeamPersistant: Ptr,
        /// `iEmotion` (Xbox PDB).
        0x1A4 iEmotion: u32,
        /// `iEmotionValue` (Xbox PDB).
        0x1A8 iEmotionValue: u32,
        /// `cCurrentSitSleepState` (Xbox PDB).
        0x1AC cCurrentSitSleepState: u32,
        /// `bTurretBehavior` (Xbox PDB).
        0x1B0 bTurretBehavior: u8,
        /// `bForceHitReaction` (Xbox PDB).
        0x1B1 bForceHitReaction: bool,
    }
}

layout! {
    /// `PlayerCharacter` (Xbox PDB), 0xE50 bytes on PC. Only the fields the
    /// translations use are listed; each is at the PDB offset minus 0x10.
    /// Members that are objects embedded by value are `Inline<..>`: their
    /// address is what the code uses.
    pub struct PlayerCharacter: 0xE50 {
        /// `pActorMover` (Xbox PDB, `Actor`).
        0x190 pActorMover: Ptr,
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

layout! {
    /// `PlayerCharacter` seen through its `MagicCaster` base subobject
    /// (`PlayerCharacter + 0x88`): the offsets are relative to that
    /// subobject.
    pub struct MagicCasterBase: 0x194 {
        /// `PlayerCharacter::pCurrentSpell` (Xbox PDB), at base-relative +0x18C.
        0x18C pCurrentSpell: u32,
        /// `PlayerCharacter::pDesiredTarget` (Xbox PDB), at base-relative +0x190.
        0x190 pDesiredTarget: u32,
    }
}

layout! {
    /// A 0x1A0-byte object the player's update code drives (the constructor
    /// allocates two; `009445b0` and `0095de30` use them): a table of 100
    /// floats, an end value, the two endpoints of a remapping, the time left
    /// and the duration. Its class name is not known; the field names
    /// describe how the code uses them.
    pub struct TimedCurve: 0x1A0 {
        /// The table of 100 eased fractions that `00946020` remaps from
        /// `[0, 1]` to `from..to` (400 bytes).
        0x000 samples: Inline<()>,
        /// The value `00946190` returns once the curve is over (what stores
        /// it is not confirmed).
        0x18C end_value: f32,
        /// First endpoint given to `00946020`.
        0x190 from: f32,
        /// Second endpoint given to `00946020`.
        0x194 to: f32,
        /// Time left (`00939880` clears it).
        0x198 remaining: f32,
        /// Total duration given to `00946020`.
        0x19C duration: f32,
    }
}

layout! {
    /// A queued `PositionPlayer` request (the object `pQueuedTargetLoc`
    /// points to; the Xbox PDB has no type for it), 0x34 bytes: the fields
    /// are named after how `HandlePositionPlayerRequest` uses them.
    pub struct PositionPlayerRequest: 0x34 {
        /// The world space of an exterior target (0 when the target is a cell).
        0x00 worldspace: Ptr,
        /// The target cell (used when `worldspace` is 0).
        0x04 cell: Ptr,
        /// The target position (three floats).
        0x08 position: Inline<NiPoint3>,
        /// The target rotation (three floats).
        0x14 rotation: Inline<NiPoint3>,
        /// The last argument of `PositionPlayer` (resets the weather).
        0x20 reset_weather: u8,
        /// A callback (an exe address) called with `callback_argument` after
        /// the player is placed; 0 for none.
        0x24 callback: u32,
        /// The argument of the callback.
        0x28 callback_argument: u32,
        /// A furniture reference the player is put into afterwards.
        0x2C furniture: Ptr,
        /// A reference to fast travel to (when set, nothing else is used).
        0x30 fast_travel_target: Ptr,
    }
}

/// `operator new` (cdecl, size).
pub(crate) const OPERATOR_NEW: u32 = 0x0040_1000;
/// `operator delete` (cdecl, block).
pub(crate) const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `_ftol2_sse` (`00ec62c0`): truncates the float in ST0 to an integer in
/// EAX; the uniform form passes it as a leading `f64` argument.
pub(crate) const FTOL: u32 = 0x00ec_62c0;
/// `_eh_vector_constructor_iterator_` (stdcall: array, element size, count,
/// constructor, destructor).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
/// `_eh_vector_destructor_iterator_` (stdcall: array, element size, count,
/// destructor).
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
/// `memset` (cdecl: destination, byte, count).
const MEMSET: u32 = 0x0040_3d30;

/// `ProcessLists` instance (the `this` of `0096d470`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// A global pointer whose target is the `this` of `0042ce10`.
const GLOBAL_OBJECT_0042CE10: u32 = 0x011d_df38;
/// `0.0` as a `double` in the exe's constants.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// A `float` constant the constructor stores into the steal-warning timers
/// and other timers.
const TIMER_RESET: u32 = 0x0101_2054;
/// A `float` constant stored into `fBlockActivateTimer`.
const BLOCK_ACTIVATE_TIMER_RESET: u32 = 0x0101_712c;
/// A `float` constant stored into `fEyeHeight`.
const EYE_HEIGHT_DEFAULT: u32 = 0x0108_a8dc;
/// The three words (`NiPoint3`, zero in the exe's data) copied into every
/// vector member the constructor initializes.
const ZERO_VECTOR: u32 = 0x011f_426c;
/// Table the achievement entries read a flag byte from (stride 0x28).
const ACHIEVEMENT_TABLE: u32 = 0x011a_3ad4;

/// The getter (`00403e20`, returns a pointer to its `float` value) of the
/// game settings the constructor reads.
const SETTING_FLOAT_GETTER: u32 = 0x0040_3e20;
/// The setting getter that returns a pointer to a byte value.
const SETTING_BYTE_GETTER: u32 = 0x0040_8d60;
/// The setting getter that returns a pointer to a word value.
const SETTING_INT_GETTER: u32 = 0x0043_d4d0;

/// `BSSoundHandle` constructor (returns the handle), assignment from another
/// handle, destructor, validity test and stop.
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
/// `BSSimpleList<T>` constructor, destructor, "clear", and the deleting
/// destructor of a heap list (`this`, flags).
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DELETING_DESTRUCT: u32 = 0x0047_02f0;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// `NiPointer<T>` constructor (with the pointer), destructor, and assignment.
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// Offset in the `Actor` base of `pCurrentProcess` (`BaseProcess *`).
const ACTOR_CURRENT_PROCESS: u32 = 0x68;
/// Offset in the `Actor` base of `pContinuousBeamPersistant`.
const ACTOR_CONTINUOUS_BEAM_PERSISTANT: u32 = 0x1A0;
/// Offset of the `MagicCaster` base within `PlayerCharacter`.
const MAGIC_CASTER_BASE: u32 = 0x88;
/// Offset of the `ActorValueOwner` base within `PlayerCharacter`.
const ACTOR_VALUE_OWNER_BASE: u32 = 0xA4;

/// The address of a member of the player.
fn member<T>(this: Ptr<PlayerCharacter>, field: Field<PlayerCharacter, T>) -> u32 {
    this.addr().wrapping_add(field.off)
}

/// Copies the three words of the zero vector into the vector at `dst`.
fn set_zero_vector(e: &mut Engine, dst: u32) {
    for i in 0..3 {
        let word = e.mem.u32(ZERO_VECTOR + 4 * i);
        e.mem.set_u32(dst + 4 * i, word);
    }
}

// Typed from 009397b0
/// `PlayerCharacter` virtual `+0x4E8`: the address of the companion perk list
/// (`CompanionPerks`) when `companion` is non-zero, else of the player's own
/// (`Perks`).
pub fn fn_009397b0(e: &mut Engine, this: Ptr<PlayerCharacter>, companion: u8) -> Ptr {
    let _ = e;
    if companion == 0 {
        Ptr::new(member(this, PlayerCharacter::Perks))
    } else {
        Ptr::new(member(this, PlayerCharacter::CompanionPerks))
    }
}

/// The common tail of the actor-value setters: tells the interface the value
/// changed (`Interface::UpdateActorValue`, `00704e10`, cdecl) and calls
/// `008808f0` on the player.
fn notify_actor_value_changed(e: &mut Engine, this: Ptr<PlayerCharacter>, actor_value: u32) {
    e.call(0x0070_4e10, &args![actor_value]);
    typed_call!(
        crate::ai::FAMILY,
        0x0088_08f0,
        crate::ai::actor_core_values::is_skill(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            crate::word_as(1u32)
        )
    );
}

/// Asks the player's virtual at `+0x48C` whether `actor_value` has an
/// override (the byte it writes through its second argument).
fn actor_value_has_override(e: &mut Engine, this: Ptr<PlayerCharacter>, actor_value: u32) -> bool {
    e.with_stack(4, |e, flag| {
        e.vcall(this.addr(), 0x48c, &args![actor_value, flag]);
        e.mem.u8(flag.addr()) != 0
    })
}

// Typed from 0093a7c0
/// `PlayerCharacter::SetActorBaseValue` (Xbox PDB): sets the base value of
/// `actor_value` to the integer `value`. When the virtual at `+0x48C` reports
/// an override, the override (virtual `+0x490`, as a float) is set; otherwise
/// the object `004181e0` returns gets its virtual `+0x194` called. The
/// interface is then notified.
pub fn player_character_set_actor_base_value(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor_value: u32,
    value: i32,
) {
    if !actor_value_has_override(e, this, actor_value) {
        let target: Ptr = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .ptr();
        e.vcall(target.addr(), 0x194, &args![actor_value, value]);
    } else {
        e.vcall(
            this.addr(),
            0x490,
            &args![actor_value, (value as f64) as f32],
        );
    }
    notify_actor_value_changed(e, this, actor_value);
}

// Typed from 0093a850
/// Like [`player_character_set_actor_base_value`] with a float value: the
/// object `004181e0` returns gets its virtual `+0x190` called when there is no
/// override.
pub fn fn_0093a850(e: &mut Engine, this: Ptr<PlayerCharacter>, actor_value: u32, value: f32) {
    if !actor_value_has_override(e, this, actor_value) {
        let target: Ptr = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .ptr();
        e.vcall(target.addr(), 0x190, &args![actor_value, value]);
    } else {
        e.vcall(this.addr(), 0x490, &args![actor_value, value]);
    }
    notify_actor_value_changed(e, this, actor_value);
}

/// The value of `actor_value` the `ActorValueOwner` base reports (its virtual
/// `+0xC`), or 0 when `0066ee10` says the value does not apply.
fn owner_actor_value_or_zero(e: &mut Engine, this: Ptr<PlayerCharacter>, actor_value: u32) -> f32 {
    if typed_call!(
        crate::forms::FAMILY,
        0x0066_ee10,
        crate::forms::actorvalue::fn_0066ee10(e, crate::word_as(actor_value))
    )
    .into_ret()
    .bool()
    {
        e.vcall(
            this.addr() + ACTOR_VALUE_OWNER_BASE,
            0xc,
            &args![actor_value],
        )
        .f32()
    } else {
        0.0
    }
}

/// Reports a change of `actor_value` from `old` by `delta` (`0066ee50`,
/// cdecl) to the `ActorValueOwner` base.
fn report_actor_value_change(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor_value: u32,
    old: f32,
    delta: f32,
) {
    let owner = if this.is_null() {
        0
    } else {
        this.addr() + ACTOR_VALUE_OWNER_BASE
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0066_ee50,
        crate::forms::actorvalue::fn_0066ee50(
            e,
            crate::word_as(owner),
            crate::word_as(actor_value),
            crate::word_as(old),
            crate::word_as(delta),
            crate::word_as(0u32)
        )
    );
}

// Typed from 0093a8f0
/// Adds the integer `delta` to the base value of `actor_value`: the sum with
/// the current value goes to the override (virtual `+0x490`) when the virtual
/// `+0x48C` reports one, otherwise `delta` goes to virtual `+0x19C` of the
/// object `004181e0` returns. The interface and the `ActorValueOwner` are told.
pub fn fn_0093a8f0(e: &mut Engine, this: Ptr<PlayerCharacter>, actor_value: u32, delta: i32) {
    let old = owner_actor_value_or_zero(e, this, actor_value);
    if !actor_value_has_override(e, this, actor_value) {
        let target: Ptr = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .ptr();
        e.vcall(target.addr(), 0x19c, &args![actor_value, delta]);
    } else {
        let sum = (delta as f64 + old as f64) as f32;
        e.vcall(this.addr(), 0x490, &args![actor_value, sum]);
    }
    notify_actor_value_changed(e, this, actor_value);
    report_actor_value_change(e, this, actor_value, old, (delta as f64) as f32);
}

// Typed from 0093aa10
/// [`fn_0093a8f0`] with a float delta (virtual `+0x198` of the object
/// `004181e0` returns when there is no override).
pub fn fn_0093aa10(e: &mut Engine, this: Ptr<PlayerCharacter>, actor_value: u32, delta: f32) {
    let old = owner_actor_value_or_zero(e, this, actor_value);
    if !actor_value_has_override(e, this, actor_value) {
        let target: Ptr = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .ptr();
        e.vcall(target.addr(), 0x198, &args![actor_value, delta]);
    } else {
        let sum = (old as f64 + delta as f64) as f32;
        e.vcall(this.addr(), 0x490, &args![actor_value, sum]);
    }
    notify_actor_value_changed(e, this, actor_value);
    report_actor_value_change(e, this, actor_value, old, delta);
}

/// `PlayerCharacter` global singleton pointer (`011dea3c`).
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
/// `TES` global singleton pointer (`011dea10`): the `this` of the cell-grid
/// functions.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// The limit (a `double`) above which the water-cell search radius is
/// clamped, and the radius it is clamped to (a `float`).
const WATER_RADIUS_LIMIT: u32 = 0x0101_6968;
const WATER_RADIUS_CLAMPED: u32 = 0x0101_8bfc;
/// The cell tests: `00425fd0` is bit 0 of the cell flag byte at +0x24 (what
/// `TESObjectREFR::GetInterior` returns for the parent cell, so the
/// interior-cell test), `004518e0` bit 1 (value 2) of the same byte.
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_FLAG_2_TEST: u32 = 0x0045_18e0;
/// The width of a grid cell as a `double` (4096.0).
const CELL_SIZE: u32 = 0x0101_7a10;
/// The setting objects (read through `00403e20`) the heartbeat sound of the
/// health meter compares the health fraction with.
const HEARTBEAT_SETTING_LOW: u32 = 0x011d_00b4;
const HEARTBEAT_SETTING_HIGH: u32 = 0x011d_04a8;
/// `BSAudio::QInstance` (`00453a70`) returns the audio singleton; its
/// `GetSoundHandleByName` (`00ad7550`) fills a handle from a sound name.
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_FADE_OUT_AND_RELEASE: u32 = 0x00ad_8da0;
/// The sound names the health heartbeat switches between.
const HEARTBEAT_SOUND_ALP: u32 = 0x0108_af40;
const HEARTBEAT_SOUND_BLP: u32 = 0x0108_af28;

/// Reports a change of `actor_value` from `old` by `delta` to the
/// `ActorValueOwner` bases of the player and of `source` (`0066ee50`).
fn report_change_from(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor_value: u32,
    old: f32,
    delta: f32,
    source: Ptr,
) {
    let source_owner = if source.is_null() {
        0
    } else {
        source.addr().wrapping_add(ACTOR_VALUE_OWNER_BASE)
    };
    let owner = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(ACTOR_VALUE_OWNER_BASE)
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0066_ee50,
        crate::forms::actorvalue::fn_0066ee50(
            e,
            crate::word_as(owner),
            crate::word_as(actor_value),
            crate::word_as(old),
            crate::word_as(delta),
            crate::word_as(source_owner)
        )
    );
}

/// The health of the player as a fraction of its maximum: the
/// `ActorValueOwner` base's virtual `+0xC` over its virtual `+0x20`, both for
/// actor value `0x10`, divided in double precision.
fn health_ratio(e: &mut Engine, this: Ptr<PlayerCharacter>) -> f64 {
    let owner = this.addr().wrapping_add(ACTOR_VALUE_OWNER_BASE);
    let current = e.vcall(owner, 0xc, &args![0x10u32]).f32() as f64;
    let maximum = e.vcall(owner, 0x20, &args![0x10u32]).f32() as f64;
    current / maximum
}

/// The float the settings getter returns for the setting object `setting`.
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

/// Whether the x87 comparison of `a` with `b` is unordered (a NaN).
fn unordered(a: f32, b: f32) -> bool {
    a.is_nan() || b.is_nan()
}

/// `!(a < b)`: false only when `a` is below `b` (true for NaNs).
fn not_below(a: f32, b: f32) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Less)
}

/// Stops the status sound and starts the sound called `name` in its place.
fn play_status_sound(e: &mut Engine, this: Ptr<PlayerCharacter>, name: u32) {
    let handle = member(this, PlayerCharacter::StatusSoundHandle);
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_88f0,
        crate::bs_audio::handle::stop(e, crate::word_as(handle))
    );
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8d10,
        crate::bs_audio::handle::release(e, crate::word_as(handle))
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
                &args![audio, found, name, 0x31u32],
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
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(1u32))
    );
}

/// The heartbeat sound of the health meter: given the health fraction before
/// (`before`) and after (`after`) a change, fades the status sound out, or
/// switches it to the "ALP" or "BLP" heartbeat according to the two health
/// thresholds of the settings at `011d00b4` and `011d04a8`. The branches
/// follow the x87 comparisons of the code, NaN included (one test pair can
/// never fall through for ordered values; it is still written out).
fn update_health_heartbeat(e: &mut Engine, this: Ptr<PlayerCharacter>, before: f32, after: f32) {
    let zero: f64 = e.global(ZERO_DOUBLE);
    let handle = member(this, PlayerCharacter::StatusSoundHandle);
    if (after as f64) <= zero || setting_float(e, HEARTBEAT_SETTING_LOW) < after {
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8da0,
            crate::bs_audio::handle::fade_out_and_release(
                e,
                crate::word_as(handle),
                crate::word_as(1000u32)
            )
        );
        return;
    }
    let low = setting_float(e, HEARTBEAT_SETTING_LOW);
    let mut check_blp = low < after || unordered(low, after);
    if !check_blp {
        let high = setting_float(e, HEARTBEAT_SETTING_HIGH);
        if not_below(high, after) {
            check_blp = true;
        } else {
            let high = setting_float(e, HEARTBEAT_SETTING_HIGH);
            let alp = if not_below(high, before) && !unordered(high, before) {
                true
            } else {
                let low = setting_float(e, HEARTBEAT_SETTING_LOW);
                if low < before {
                    true
                } else {
                    check_blp = true;
                    false
                }
            };
            if alp {
                play_status_sound(e, this, HEARTBEAT_SOUND_ALP);
                return;
            }
        }
    }
    if check_blp {
        let high = setting_float(e, HEARTBEAT_SETTING_HIGH);
        if high < before {
            let high = setting_float(e, HEARTBEAT_SETTING_HIGH);
            if !(high < after || unordered(high, after)) {
                play_status_sound(e, this, HEARTBEAT_SOUND_BLP);
            }
        }
    }
}

/// The part shared by `0093b3a0` and `0093b7a0`: `before` is the health
/// fraction before the change (1.0 for other actor values); `old`, when
/// given, is the value before the change already read (`0093b7a0` with JIP's G105).
#[allow(clippy::too_many_arguments)]
fn apply_health_change(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor_value: u32,
    before: f32,
    old: Option<f32>,
    delta: f32,
    lost: bool,
    source: Ptr,
) {
    let old = match old {
        Some(old) => old,
        None => owner_actor_value_or_zero(e, this, actor_value),
    };
    let flagged = typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(actor_value),
            crate::word_as(0x200u32)
        )
    )
    .into_ret()
    .bool() as u32;
    typed_call!(
        crate::ai::FAMILY,
        0x0094_c4f0,
        crate::ai::process_actions::playercharacter_update_clamp_add(
            e,
            crate::word_as(this),
            crate::word_as(2u32),
            crate::word_as(actor_value),
            crate::word_as(delta),
            crate::word_as(flagged)
        )
    );
    e.call(0x0070_4e10, &args![actor_value]);
    if actor_value == 0x10 {
        let after = health_ratio(e, this) as f32;
        if lost {
            e.vcall(this.addr(), 0x4b8, &args![source, delta]);
        }
        update_health_heartbeat(e, this, before, after);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0088_08f0,
        crate::ai::actor_core_values::is_skill(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            crate::word_as(0u32)
        )
    );
    report_change_from(e, this, actor_value, old, delta, source);
}

// Typed from 0093b3a0
/// Like [`fn_0093b0f0`] with kind 2: when the actor value is health (`0x10`)
/// the heartbeat sound follows the change ([`update_health_heartbeat`]), and
/// the change is recorded with the flag `00406d70` reports for `0x200`. The
/// SEH frame (for the sound-handle temporaries) is not translated.
pub fn fn_0093b3a0(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor_value: u32,
    amount: i32,
    source: Ptr,
) {
    if !typed_call!(
        crate::ai::FAMILY,
        0x0095_2730,
        crate::ai::process_actions::magic_target_get_magic_target(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            crate::word_as(amount as f32)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(actor_value),
            crate::word_as(0x100u32)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let before = if actor_value == 0x10 {
        health_ratio(e, this) as f32
    } else {
        1.0
    };
    let delta = typed_call!(
        crate::ai::FAMILY,
        0x0088_0850,
        crate::ai::actor_core_values::adjusted_change(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            crate::word_as(amount),
            crate::word_as(source)
        )
    )
    .into_ret()
    .i32();
    apply_health_change(
        e,
        this,
        actor_value,
        before,
        None,
        delta as f32,
        delta < 0,
        source,
    );
}

// Typed from 0093b7a0
/// Float version of [`fn_0093b3a0`] (`00880890` gives the delta).
pub fn fn_0093b7a0(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor_value: u32,
    amount: f32,
    source: Ptr,
) {
    if !typed_call!(
        crate::ai::FAMILY,
        0x0095_2730,
        crate::ai::process_actions::magic_target_get_magic_target(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            crate::word_as(amount)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(actor_value),
            crate::word_as(0x100u32)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let mut amount = amount;
    let before = if actor_value == 0x10 {
        let owner = this.addr().wrapping_add(ACTOR_VALUE_OWNER_BASE);
        let current = e.vcall(owner, 0xc, &args![0x10u32]).f32();
        let maximum = e.vcall(owner, 0x20, &args![0x10u32]).f32();
        // The seam at `0x0093B80A` (JIP LN NVSE's PlayerMinHealth): words the health and the
        // change (`f32` bits); an answer is the change to make instead. JIP patches at that
        // address, before the exe's two health reads; the seam sits after them because JIP's
        // hook makes the same two reads (the current health, then the maximum: it calls the
        // player's own `0x93ACB0` and `0x93AD60`, what these two virtual calls reach for the
        // player: slots `+0xC` and `+0x20` of its actor value vtable `0x0108A974`), so the calls and their order are the same either way.
        if e.hook_users(engine_core::extend::Hook::PlayerMinHealth) != 0 {
            if let Some(bits) = e.site(0x0093_b80a, &[current.to_bits(), amount.to_bits()]) {
                amount = f32::from_bits(bits);
            }
        }
        (current as f64 / maximum as f64) as f32
    } else {
        1.0
    };
    let mut delta = typed_call!(
        crate::ai::FAMILY,
        0x0088_0890,
        crate::ai::actor_core_values::pass_value(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            crate::word_as(amount),
            crate::word_as(source)
        )
    )
    .into_ret()
    .f32();
    // JIP LN NVSE's G105 at `0x0093B87F` (`DamagePCFatigueMinFixHook`, a fix row): the value
    // read before the change, then the seam with the actor value, that value and the change
    // (`f32` bits); an answer is the change to make instead (fatigue stopped at
    // `fMinFatigue`). JIP's hook makes the exe's read itself, so the seam sits after it. One
    // load while the row is off: the read stays in `apply_health_change`.
    let old = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        Some(read_then_fatigue_floor(e, this, actor_value, &mut delta))
    } else {
        None
    };
    let zero: f64 = e.global(ZERO_DOUBLE);
    apply_health_change(
        e,
        this,
        actor_value,
        before,
        old,
        delta,
        (delta as f64) < zero,
        source,
    );
}

/// [`owner_actor_value_or_zero`] with JIP's G105 seam (`0x0093B87F`) after the read, inside the
/// branch that reads (JIP's jump is there): an answer replaces `delta`.
fn read_then_fatigue_floor(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor_value: u32,
    delta: &mut f32,
) -> f32 {
    if !typed_call!(
        crate::forms::FAMILY,
        0x0066_ee10,
        crate::forms::actorvalue::fn_0066ee10(e, crate::word_as(actor_value))
    )
    .into_ret()
    .bool()
    {
        return 0.0;
    }
    let old = e
        .vcall(
            this.addr() + ACTOR_VALUE_OWNER_BASE,
            0xc,
            &args![actor_value],
        )
        .f32();
    if let Some(bits) = e.site(0x0093_b87f, &[actor_value, old.to_bits(), delta.to_bits()]) {
        *delta = f32::from_bits(bits);
    }
    old
}

/// `TESDataHandler` singleton pointer (`011c3f2c`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// `ExteriorCellLoader` singleton pointer (`011c9618`).
const EXTERIOR_CELL_LOADER: u32 = 0x011c_9618;
/// The `Main` singleton pointer (`011dea0c`).
const MAIN_SINGLETON: u32 = 0x011d_ea0c;
/// The `MagicTarget` base of the player: its offset in `PlayerCharacter`.
const MAGIC_TARGET_BASE: u32 = 0x94;
/// The 3x3 identity matrix (nine words) the player's matrix starts from.
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// The constant vector (three words) passed as the second vector to the
/// listener orientation.
const LISTENER_UP_VECTOR: u32 = 0x011a_9484;
/// pi, 2 pi and -pi as `double`s.
const PI_DOUBLE: u32 = 0x0101_ff40;
const TWO_PI_DOUBLE: u32 = 0x0101_ff48;
const NEGATIVE_PI_DOUBLE: u32 = 0x0101_ff58;
/// 32.0 as a `double`: the height above the land the player is lifted to.
const LAND_CLEARANCE: u32 = 0x0102_f070;
/// 0.1 as a `double`: the vertical movement below which the settling loop stops.
const SETTLE_LIMIT: u32 = 0x0101_ffa0;
/// A `float` (0.16): the time step of the settling moves.
const SETTLE_TIME_STEP: u32 = 0x0108_aff0;
/// A `float` global of the process lists' fader (`01202d98` is the IO
/// manager, `011d8804` the fader manager).
const IO_MANAGER: u32 = 0x0120_2d98;
const FADER_MANAGER: u32 = 0x011d_8804;
/// The `MoviePlayer` singleton pointer.
const MOVIE_PLAYER: u32 = 0x0126_fac4;
/// The `HUDMainMenu` loading-screen flag byte.
const LOADING_SCREEN_FLAG: u32 = 0x011d_8907;
/// The `BSTimer` global (`011f6394`); `0084d030` also reads a float from it.
const GAME_TIMER: u32 = 0x011f_6394;
/// Object whose `00403df0` result is the movie to play.
const MOVIE_OBJECT: u32 = 0x011d_e71c;
/// The `Calendar` global (`011de7b8`): `00867e30` gives its state, `00867950` its time scale.
const CALENDAR_OBJECT: u32 = 0x011d_e7b8;

/// Water-search tile step in cells: `-1`, `0` or `1`, from the position of
/// the player relative to the edges of the cell's `[low, high]` range
/// widened by `radius` (the x87 comparisons: a NaN selects `0`).
fn tile_step(low: f32, high: f32, position: f32, radius: f32) -> i32 {
    if (low as f64) >= position as f64 - radius as f64 {
        -1
    } else if (high as f64) <= position as f64 + radius as f64 {
        1
    } else {
        0
    }
}

// Typed from 0093bba0
/// `PlayerCharacter::GetWaterCell` (Xbox PDB): finds the cell to look for water
/// in within `radius` of the player (clamped to a limit). The search ends with
/// the player's parent cell (`008d6f30`) when it is an interior cell
/// ([`CELL_IS_INTERIOR`]), passes [`CELL_FLAG_2_TEST`], or no world space is
/// current (`TES::GetWorldSpace`); otherwise the grid cells next to the
/// player's grid cell are tried, toward the edges the radius reaches (x, then
/// y, then the diagonal one; a clamped search finally falls back to
/// `TES::FindFirstGridCellWithWater`), stopping at the first that passes
/// [`CELL_FLAG_2_TEST`]. Returns the cell if it passes that test, else 0.
pub fn player_character_get_water_cell(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    radius: f32,
) -> u32 {
    let mut radius = radius;
    let mut clamped = false;
    let limit: f64 = e.global(WATER_RADIUS_LIMIT);
    if (radius as f64) > limit {
        radius = e.global(WATER_RADIUS_CLAMPED);
        clamped = true;
    }
    let mut cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    'done: {
        if cell != 0 {
            if typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                break 'done;
            }
            if typed_call!(
                crate::scene::FAMILY,
                0x0045_18e0,
                crate::scene::frame::cell_has_water(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                break 'done;
            }
            let tes = e.global::<u32>(TES_SINGLETON);
            if typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(tes))
            )
            .into_ret()
            .u32()
                == 0
            {
                break 'done;
            }
        }
        let position = typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
        .wrapping_add(0x10);
        let x = e.mem.f32(position);
        let y = e.mem.f32(position.wrapping_add(4));
        let cell_x = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x))
        )
        .into_ret()
        .i32()
            >> 12;
        let cell_y = typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(y))
        )
        .into_ret()
        .i32()
            >> 12;
        let (low_x, low_y, high_x, high_y) = e.with_stack(16, |e, bounds| {
            let low = bounds.addr();
            let high = low + 8;
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(low),
                    crate::word_as(cell_x.wrapping_shl(12) as f32),
                    crate::word_as(cell_y.wrapping_shl(12) as f32)
                )
            );
            let size: f64 = e.global(CELL_SIZE);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(high),
                    crate::word_as((x87_step(cell_x.wrapping_shl(12) as f64) + size).single()),
                    crate::word_as((x87_step(cell_y.wrapping_shl(12) as f64) + size).single())
                )
            );
            (
                e.mem.f32(low),
                e.mem.f32(low + 4),
                e.mem.f32(high),
                e.mem.f32(high + 4),
            )
        });
        let tes = e.global::<u32>(TES_SINGLETON);
        let step_x = tile_step(low_x, high_x, x, radius);
        if step_x != 0 {
            cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_1900,
                crate::cell_refs::components::tes_query_grid_cell_array_get(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell_x.wrapping_add(step_x)),
                    crate::word_as(cell_y)
                )
            )
            .into_ret()
            .u32();
        }
        if cell != 0
            && typed_call!(
                crate::scene::FAMILY,
                0x0045_18e0,
                crate::scene::frame::cell_has_water(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
        {
            break 'done;
        }
        let step_y = tile_step(low_y, high_y, y, radius);
        if step_y != 0 {
            cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_1900,
                crate::cell_refs::components::tes_query_grid_cell_array_get(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell_x),
                    crate::word_as(cell_y.wrapping_add(step_y))
                )
            )
            .into_ret()
            .u32();
        }
        if cell != 0
            && typed_call!(
                crate::scene::FAMILY,
                0x0045_18e0,
                crate::scene::frame::cell_has_water(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
        {
            break 'done;
        }
        if step_x != 0 && step_y != 0 {
            cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_1900,
                crate::cell_refs::components::tes_query_grid_cell_array_get(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell_x.wrapping_add(step_x)),
                    crate::word_as(cell_y.wrapping_add(step_y))
                )
            )
            .into_ret()
            .u32();
            if cell != 0
                && typed_call!(
                    crate::scene::FAMILY,
                    0x0045_18e0,
                    crate::scene::frame::cell_has_water(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
            {
                break 'done;
            }
            if clamped {
                let found = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_16d0,
                    crate::cell_refs::tes_rest::tes_find_first_grid_cell_with_water(
                        e,
                        crate::word_as(tes)
                    )
                )
                .addr();
                if found != 0 {
                    cell = e.mem.u32(found);
                }
            }
        }
    }
    if cell != 0
        && !typed_call!(
            crate::scene::FAMILY,
            0x0045_18e0,
            crate::scene::frame::cell_has_water(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
    {
        cell = 0;
    }
    cell
}

/// The queued request, read afresh (the callees may replace it).
fn queued_request(e: &Engine, this: Ptr<PlayerCharacter>) -> Ptr<PositionPlayerRequest> {
    e.get(this, PlayerCharacter::pQueuedTargetLoc).cast()
}

// Typed from 0093bea0
/// `PlayerCharacter::HandlePositionPlayerRequest` (Xbox PDB): carries out the
/// queued request, if any, and returns whether the player was moved.
/// A request with a fast-travel target travels there ([`player_character_fast_travel`],
/// the `00569b80` result taking precedence over the target); one with a world
/// space calls [`player_character_position_player_exterior`], one with only a
/// cell [`player_character_position_player`], and neither is reported as
/// invalid; after a move the character controller gets the target's height
/// (`00573f20`), the callback runs, and a furniture reference puts the player
/// in a chair or bed (`Actor::PutActorInChairBedQuick`). The request is freed
/// afterwards, the garbage collector cleared, and, unless `0042ce10` or the
/// fast-travel flag (`0093c1e0`) forbids it, `005d14d0` is called on the
/// player.
pub fn player_character_handle_position_player_request(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
) -> bool {
    let mut moved = false;
    if !e.get(this, PlayerCharacter::pQueuedTargetLoc).is_null() {
        let tes = e.global::<u32>(TES_SINGLETON);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_2eb0,
            crate::game_update::tes_cells::cancel_exterior_loads(e, crate::word_as(tes))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member(this, PlayerCharacter::spTargeted3D)),
                crate::word_as(0u32)
            )
        );
        let request = queued_request(e, this);
        let travel = e.get(request, PositionPlayerRequest::fast_travel_target);
        if !travel.is_null() {
            let mut target = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9b80,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                    e,
                    crate::word_as(travel)
                )
            )
            .into_ret()
            .u32();
            if target == 0 {
                let request = queued_request(e, this);
                target = e
                    .get(request, PositionPlayerRequest::fast_travel_target)
                    .addr();
            }
            // The seam at `0x0093BF22` (JIP LN NVSE's PCFastTravel), before the move: words the
            // target; the answer is not used.
            if e.hook_users(engine_core::extend::Hook::PCFastTravel) != 0 {
                e.site(0x0093_bf22, &[target]);
            }
            let player = e.global::<u32>(PLAYER_SINGLETON);
            typed_call!(
                crate::ai::FAMILY,
                0x0093_cdf0,
                crate::ai::player_character::player_character_fast_travel(
                    e,
                    crate::word_as(Ptr::<()>::new(player)),
                    crate::word_as(Ptr::<()>::new(target))
                )
            );
            moved = true;
        } else {
            let worldspace = e.get(request, PositionPlayerRequest::worldspace);
            let cell = e.get(request, PositionPlayerRequest::cell);
            if worldspace.is_null() && cell.is_null() {
                e.call(0x005b_5e40, &args![0x0108_afa0u32]);
            } else {
                let position = read_floats(e, request.addr() + 0x08);
                let rotation = read_floats(e, request.addr() + 0x14);
                let flag = e.get(request, PositionPlayerRequest::reset_weather) != 0;
                if !worldspace.is_null() {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0093_cce0,
                        crate::ai::components::player_character_position_player_exterior(
                            e,
                            crate::word_as(this),
                            crate::word_as(position[0]),
                            crate::word_as(position[1]),
                            crate::word_as(position[2]),
                            crate::word_as(rotation[0]),
                            crate::word_as(rotation[1]),
                            crate::word_as(rotation[2]),
                            crate::word_as(worldspace),
                            crate::word_as(flag)
                        )
                    );
                } else {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0093_c200,
                        crate::ai::player_character::player_character_position_player(
                            e,
                            crate::word_as(this),
                            crate::word_as(position[0]),
                            crate::word_as(position[1]),
                            crate::word_as(position[2]),
                            crate::word_as(rotation[0]),
                            crate::word_as(rotation[1]),
                            crate::word_as(rotation[2]),
                            crate::word_as(cell),
                            crate::word_as(flag)
                        )
                    );
                }
                let controller = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_06d0,
                    crate::ai::mobile_object::char_controller(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                let request = queued_request(e, this);
                let height = e.mem.f32(request.addr() + 0x10);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3f20,
                    crate::cell_refs::fields::tesobjectrefr_write_f32_at_544(
                        e,
                        crate::word_as(controller),
                        crate::word_as(height)
                    )
                );
                let request = queued_request(e, this);
                let callback = e.get(request, PositionPlayerRequest::callback);
                if callback != 0 {
                    let request = queued_request(e, this);
                    let argument = e.get(request, PositionPlayerRequest::callback_argument);
                    e.call(callback, &args![argument]);
                }
                moved = true;
            }
            let request = queued_request(e, this);
            let furniture = e.get(request, PositionPlayerRequest::furniture);
            if !furniture.is_null()
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8680,
                    crate::cell_refs::methods::tes_object_refr_is_furniture(
                        e,
                        crate::word_as(furniture)
                    )
                )
                .into_ret()
                .bool()
            {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                let marker_owner = e.vcall(process, 0x4d4, &args![]).u32();
                let request = queued_request(e, this);
                let furniture = e.get(request, PositionPlayerRequest::furniture);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
                let can_sleep = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_9420,
                    crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(form))
                )
                .into_ret()
                .bool();
                let request = queued_request(e, this);
                let furniture = e.get(request, PositionPlayerRequest::furniture);
                let index = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_82c0,
                    crate::cell_refs::object_refr_p2::tes_object_refr_get_first_free_marker_index(
                        e,
                        crate::word_as(furniture),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .i32();
                if index != -1 {
                    let request = queued_request(e, this);
                    let furniture = e.get(request, PositionPlayerRequest::furniture);
                    if typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_8500,
                        crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_at_index(
                            e,
                            crate::word_as(furniture),
                            crate::word_as(index),
                            crate::word_as(marker_owner)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let request = queued_request(e, this);
                        let furniture = e.get(request, PositionPlayerRequest::furniture);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0088_d2f0,
                            crate::ai::actor_p2_equip::put_in_chair_bed_quick(
                                e,
                                crate::word_as(this),
                                crate::word_as(furniture),
                                crate::word_as(marker_owner),
                                crate::word_as(index),
                                crate::word_as(can_sleep)
                            )
                        );
                    }
                }
            }
        }
        e.call(0x0086_8d70, &args![1u32]);
        let request = e.get(this, PlayerCharacter::pQueuedTargetLoc);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(request))
        );
        e.set(this, PlayerCharacter::pQueuedTargetLoc, Ptr::NULL);
    }
    if moved {
        let object = e.global::<u32>(GLOBAL_OBJECT_0042CE10);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
        {
            let player = e.global::<u32>(PLAYER_SINGLETON);
            if !typed_call!(
                crate::ai::FAMILY,
                0x0093_c1e0,
                crate::ai::fields::playercharacter_test_bit_1_at_66d(
                    e,
                    crate::word_as(Ptr::<()>::new(player))
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_14d0,
                    crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d(
                        e,
                        crate::word_as(player),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
    moved
}

/// The three floats at `addr`.
fn read_floats(e: &Engine, addr: u32) -> [f32; 3] {
    [
        e.mem.f32(addr),
        e.mem.f32(addr.wrapping_add(4)),
        e.mem.f32(addr.wrapping_add(8)),
    ]
}

/// The three words at `addr`.
fn read_words(e: &Engine, addr: u32) -> [u32; 3] {
    [
        e.mem.u32(addr),
        e.mem.u32(addr.wrapping_add(4)),
        e.mem.u32(addr.wrapping_add(8)),
    ]
}

/// Copies nine words (a 3x3 matrix) from `source` to `destination`.
fn copy_matrix(e: &mut Engine, destination: u32, source: u32) {
    for i in 0..9 {
        let word = e.mem.u32(source.wrapping_add(4 * i));
        e.mem.set_u32(destination.wrapping_add(4 * i), word);
    }
}

/// The spell target the player's `MagicTarget` base is asked about: the
/// object `0093ccd0` returns, at +0x18 (0 when there is none).
fn magic_source(e: &mut Engine) -> u32 {
    let object = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_ccd0,
        crate::ai::fields::playercharacter_read_global_u32_1(e)
    );
    if object == 0 {
        0
    } else {
        object.wrapping_add(0x18)
    }
}

// Typed from 0093c200
/// `PlayerCharacter::PositionPlayer` (Xbox PDB): moves the player to the
/// position and rotation (three floats each; the third rotation float is the
/// heading, the first two pitch and roll) in `cell`. In order: the menu
/// background is rendered when the cell grid cannot take requests
/// (`00451530`), the process lists are prepared (`009785d0`) and a loading
/// menu's tile menu deleted; the encounter zones of the old and new cell are
/// switched (`00526070`/`005260a0`); the player leaves its parent cell, takes
/// the position (virtual `+0x2A8`) and rotation (`SetAngleOnReference`) and
/// enters `cell`; an interior cell ([`CELL_IS_INTERIOR`]) is entered through
/// `00453dc0` and clears the canopy shadows, any other keeps them (when the
/// world space has them) or clears the mask and sets the world space; a player
/// in move mode (`005f36f0`) has a spell target dispelled and the pipboy
/// light shown; sounds of kind `0x1000` stop and the weather resets when
/// `reset_weather`; the fader starts for a player without 3D; the player's
/// matrix is rebuilt from heading, pitch and roll and given to the 3D root and
/// the player's node; the audio listener is placed and oriented; for a player
/// with first-person 3D the position is lifted above the land and settled by
/// moving it down (at most 100 `Move`s) and the animations are refreshed;
/// the camera rigid body, terrain and world-space text are updated. The SEH
/// frame (stack-cookie check) is not translated.
#[allow(clippy::too_many_arguments)]
pub fn player_character_position_player(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    position_x: f32,
    position_y: f32,
    position_z: f32,
    rotation_x: f32,
    rotation_y: f32,
    rotation_z: f32,
    cell: Ptr,
    reset_weather: bool,
) {
    engine_core::draw_thread::finish_at(e, 0x0093_c200);
    // The arguments live on the game's stack: position at +0x0, rotation at
    // +0xC, with the locals behind them.
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        e.mem.set_f32(f, position_x);
        e.mem.set_f32(f + 4, position_y);
        e.mem.set_f32(f + 8, position_z);
        e.mem.set_f32(f + 0xc, rotation_x);
        e.mem.set_f32(f + 0x10, rotation_y);
        e.mem.set_f32(f + 0x14, rotation_z);
        position_player_in_frame(e, this, f, cell, reset_weather);
    });
}

/// Frame offsets used by [`position_player_in_frame`].
const FRAME_POSITION: u32 = 0x00;
const FRAME_ROTATION: u32 = 0x0c;
const FRAME_PLAYER_MATRIX: u32 = 0x18;
const FRAME_TURN_MATRIX: u32 = 0x3c;
const FRAME_PRODUCT_A: u32 = 0x60;
const FRAME_PRODUCT_B: u32 = 0x84;
const FRAME_UPDATE_DATA: u32 = 0xa8;
const FRAME_FORWARD: u32 = 0xb8;
const FRAME_START_POSITION: u32 = 0xc4;
const FRAME_LAND_HEIGHT: u32 = 0xd0;
const FRAME_MOVE_VECTOR: u32 = 0xd4;
const FRAME_CAMERA_POSITION: u32 = 0xe0;
const FRAME_CAMERA_MATRIX: u32 = 0xf0;

fn position_player_in_frame(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    f: u32,
    cell: Ptr,
    reset_weather: bool,
) {
    let position = f + FRAME_POSITION;
    let rotation = f + FRAME_ROTATION;
    let tes = e.global::<u32>(TES_SINGLETON);
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0045_1530,
        crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(tes))
    )
    .into_ret()
    .bool()
    {
        let main = e.global::<u32>(MAIN_SINGLETON);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_1dc0,
            crate::main_unit::main_p2::main_render_menu_background(e, crate::word_as(main))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0097_85d0,
        crate::ai::process_lists::fn_009785d0(e, crate::word_as(PROCESS_LISTS))
    );
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0070_edf0,
        crate::dispatch::xui::xui_up(e)
    )
    .into_ret()
    .bool()
    {
        e.call(0x0070_5e30, &args![]);
        let tile = typed_call!(
            crate::interface::FAMILY,
            0x0070_ede0,
            crate::interface::unplaced_a_012::constant_menu_id_3f5(e)
        )
        .into_ret()
        .u32();
        let menu_class = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(tile))
        )
        .into_ret()
        .u32();
        let menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(menu_class))
        )
        .addr();
        if menu != 0 {
            e.vcall(menu, 0, &args![1u32]);
        }
    }
    let uses_move_mode = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    )
    .into_ret()
    .u32()
        != 0;
    let world = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_ddd0,
        crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
    );
    let new_zone = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6c20,
        crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list(
            e,
            crate::word_as(cell)
        )
    )
    .into_ret()
    .u32();
    let mut old_zone = 0;
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let parent = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        old_zone = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6c20,
            crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list(
                e,
                crate::word_as(parent)
            )
        )
        .into_ret()
        .u32();
    } else if world != 0 {
        old_zone = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8400,
            crate::cell_refs::tes_p2::fn_00458400(e, crate::word_as(world))
        )
        .into_ret()
        .u32();
    }
    if old_zone != new_zone {
        let state = typed_call!(
            crate::dispatch::FAMILY,
            0x0086_7e30,
            crate::dispatch::misc_018::fn_00867e30(e, crate::word_as(CALENDAR_OBJECT))
        )
        .into_ret()
        .u32();
        if old_zone != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0052_6070,
                crate::forms::bgs_encounter_zone::set_detach_time(
                    e,
                    crate::word_as(old_zone),
                    crate::word_as(state)
                )
            );
        }
        if new_zone != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0052_60a0,
                crate::forms::bgs_encounter_zone::set_attach_time(
                    e,
                    crate::word_as(new_zone),
                    crate::word_as(state)
                )
            );
        }
    }
    let movie = e.global::<u32>(MOVIE_PLAYER);
    let playing_sequence = typed_call!(
        crate::draw::FAMILY,
        0x00ec_17c0,
        crate::draw::movie::sequence_active(e, crate::word_as(movie))
    )
    .into_ret()
    .bool();
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let parent = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ca90,
            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                crate::word_as(parent),
                crate::word_as(this)
            )
        );
    }
    e.vcall(this.addr(), 0x2a8, &args![position]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0086_d490,
        crate::cell_refs::lifecycle::tes_object_refr_set_angle_on_reference(
            e,
            crate::word_as(this),
            crate::word_as(rotation)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5bb0,
        crate::cell_refs::reference_streams::tes_object_refr_set_parent_cell(
            e,
            crate::word_as(this),
            crate::word_as(cell)
        )
    );
    'audio: {
        if !cell.is_null()
            && typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
        {
            let music = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_74b0,
                crate::cell_refs::reference_lifecycle::tesobjectcell_update_cell_extra_data_list(
                    e,
                    crate::word_as(cell),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            e.set(this, PlayerCharacter::pLastKnownMusicType, Ptr::new(music));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3dc0,
                crate::cell_refs::tes::fn_00453dc0(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell),
                    crate::word_as(position)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_5860,
                crate::scene::tree_manager::clear_canopy_shadow(e)
            );
            break 'audio;
        }
        if !cell.is_null() {
            let music = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_74b0,
                crate::cell_refs::reference_lifecycle::tesobjectcell_update_cell_extra_data_list(
                    e,
                    crate::word_as(cell),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            e.set(this, PlayerCharacter::pLastKnownMusicType, Ptr::new(music));
            let mut clear_canopy = true;
            if typed_call!(
                crate::game_update::FAMILY,
                0x0045_2480,
                crate::game_update::tes_cells::tree_update_flag(e)
            )
            .into_ret()
            .bool()
            {
                let world = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
                )
                .into_ret()
                .u32();
                let flag = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0054_8210,
                    crate::dispatch::forward::tesobjectcell_forward_to_member_string_get_text(
                        e,
                        crate::word_as(world)
                    )
                )
                .addr();
                if e.mem.i8(flag) != 0 {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0066_5610,
                        crate::scene::tree_manager::canopy_shadow(e)
                    );
                    clear_canopy = false;
                }
            }
            if clear_canopy {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_5860,
                    crate::scene::tree_manager::clear_canopy_shadow(e)
                );
                let grid = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, tes));
                typed_call!(crate::game_update::FAMILY, 0x004b_aec0, crate::game_update::grid_cell_array::grid_cell_array_clear_canopy_shadow_mask_texture(e, crate::word_as(grid)));
            }
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8200,
                crate::cell_refs::tes_p2::tes_set_world_space(
                    e,
                    crate::word_as(tes),
                    crate::word_as(world)
                )
            );
        }
        if uses_move_mode {
            let source = magic_source(e);
            if typed_call!(
                crate::magic::FAMILY,
                0x0082_2b90,
                crate::magic::magic_target::is_spell_target(
                    e,
                    crate::word_as(this.addr() + MAGIC_TARGET_BASE),
                    crate::word_as(source),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool()
            {
                let pipboy = e.call(0x0070_5990, &args![]).u32();
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007f_a310,
                    crate::interface::pipboy::show_light(
                        e,
                        crate::word_as(pipboy),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
                let pipboy = e.call(0x0070_5990, &args![]).u32();
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007f_a310,
                    crate::interface::pipboy::show_light(
                        e,
                        crate::word_as(pipboy),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
                let source = magic_source(e);
                typed_call!(
                    crate::magic::FAMILY,
                    0x0082_4400,
                    crate::magic::magic_target::dispel(
                        e,
                        crate::word_as(this.addr() + MAGIC_TARGET_BASE),
                        crate::word_as(source),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_4450,
            crate::cell_refs::tes::fn_00454450(e, crate::word_as(tes), crate::word_as(position))
        );
    }
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(audio))
    );
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    e.call(0x00ad_8780, &args![audio, 0x1000u32]);
    if reset_weather {
        let sky = typed_call!(
            crate::game_update::FAMILY,
            0x0046_dd00,
            crate::game_update::cell_frame::sky_instance(e)
        )
        .into_ret()
        .u32();
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_d060,
            crate::sky::state::reset_weather(e, crate::word_as(sky))
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5bb0,
        crate::cell_refs::reference_streams::tes_object_refr_set_parent_cell(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_8230,
        crate::cell_refs::scene_effects::tes_object_cell_add_reference(
            e,
            crate::word_as(cell),
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() == 0 {
        let object = e.global::<u32>(GLOBAL_OBJECT_0042CE10);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
        {
            let io = e.global::<u32>(IO_MANAGER);
            typed_call!(
                crate::io_tasks::FAMILY,
                0x0045_6520,
                crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(io))
            );
            let fader = e.global::<u32>(FADER_MANAGER);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_0960,
                crate::interface::faders::create(
                    e,
                    crate::word_as(fader),
                    crate::word_as(1u32),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32)
                )
            );
        }
    }

    // The player's 3D: heading, pitch and roll rotations.
    let player_matrix = f + FRAME_PLAYER_MATRIX;
    let turn_matrix = f + FRAME_TURN_MATRIX;
    copy_matrix(e, player_matrix, IDENTITY_MATRIX);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, turn_matrix));
    let pi: f64 = e.global(PI_DOUBLE);
    let two_pi: f64 = e.global(TWO_PI_DOUBLE);
    let negative_pi: f64 = e.global(NEGATIVE_PI_DOUBLE);
    let mut heading = e.mem.f32(rotation + 8);
    while heading as f64 > pi {
        heading = (heading as f64 - two_pi) as f32;
        e.mem.set_f32(rotation + 8, heading);
    }
    while (heading as f64) < negative_pi {
        heading = (heading as f64 + two_pi) as f32;
        e.mem.set_f32(rotation + 8, heading);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(turn_matrix),
            crate::word_as(heading)
        )
    );
    let product = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(player_matrix),
            crate::word_as(f + FRAME_PRODUCT_A),
            crate::word_as(turn_matrix)
        )
    )
    .addr();
    copy_matrix(e, player_matrix, product);
    let rotation_x = e.mem.f32(rotation);
    let rotation_y = e.mem.f32(rotation + 4);
    let tilt = if heading >= 0.0 {
        (rotation_x as f64 - rotation_y as f64) as f32
    } else {
        (rotation_x as f64 + rotation_y as f64) as f32
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0052_4ac0,
        crate::forms::impact_records::nimatrix3_make_x_rotation(
            e,
            crate::word_as(turn_matrix),
            crate::word_as(tilt)
        )
    );
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0 {
        let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(turn_matrix)
            )
        );
    }
    let product = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(turn_matrix),
            crate::word_as(f + FRAME_PRODUCT_B),
            crate::word_as(player_matrix)
        )
    )
    .addr();
    copy_matrix(e, player_matrix, product);
    let root = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let node = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(root))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(node),
            crate::word_as(player_matrix)
        )
    );
    let root = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let node = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(root))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    let update_data = f + FRAME_UPDATE_DATA;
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
    let root = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let node = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(root))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data))
    );
    let scene = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, tes));
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(scene))
    );

    // The audio listener.
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    let [px, py, pz] = read_words(e, position);
    e.call(0x00ad_78b0, &args![audio, px, py, pz]);
    let up = read_words(e, LISTENER_UP_VECTOR);
    let angle = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
    let y = typed_call!(
        crate::dispatch::FAMILY,
        0x005b_9e80,
        crate::dispatch::forward::tesscriptfunctions_forward(e, crate::word_as(angle))
    )
    .into_ret()
    .f32();
    let angle = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
    let x = typed_call!(
        crate::dispatch::FAMILY,
        0x005c_53d0,
        crate::dispatch::forward::tesscriptfunctions_forward_ring_y(e, crate::word_as(angle))
    )
    .into_ret()
    .f32();
    let forward = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, f + FRAME_FORWARD, x, y, 0.0f32)
    );
    let [fx, fy, fz] = read_words(e, forward);
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    e.call(0x00ad_7940, &args![audio, fx, fy, fz, up[0], up[1], up[2]]);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_2c30,
        crate::ai::player_character_p2::player_character_check_for_quest_target_update(
            e,
            crate::word_as(this),
            crate::word_as(this)
        )
    );
    let accumulator = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    )
    .into_ret()
    .u32();
    if accumulator != 0 {
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_55b0,
            crate::shader::accumulator_passes::clear_volumes(e, crate::word_as(accumulator))
        );
    }

    // The first-person 3D: settle the position and refresh the animations.
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, member(this, PlayerCharacter::sp1stPerson3D))
    ) != 0
    {
        let pipboy = e.call(0x0070_5990, &args![]).u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x007f_a200,
            crate::dispatch::forward::fopipboymanager_forward(e, crate::word_as(pipboy))
        );
        let tes_object = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::lights::FAMILY,
            0x00b5_fd60,
            crate::lights::queue::drain(e, crate::word_as(tes_object))
        );
        let object = e.global::<u32>(GLOBAL_OBJECT_0042CE10);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
        {
            settle_player_position(e, this, f, cell);
        }
        let toggled = !e.get(this, PlayerCharacter::b3rdPerson);
        e.set(this, PlayerCharacter::b3rdPerson, toggled);
        refresh_animation(e, this);
        let toggled = !e.get(this, PlayerCharacter::b3rdPerson);
        e.set(this, PlayerCharacter::b3rdPerson, toggled);
        refresh_animation(e, this);
        typed_call!(
            crate::ai::FAMILY,
            0x0094_ae40,
            crate::ai::player_character::player_character_update_camera(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, member(this, PlayerCharacter::spCameraRigidBody))
    ) != 0
    {
        let camera_matrix = f + FRAME_CAMERA_MATRIX;
        let camera_position = f + FRAME_CAMERA_POSITION;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, camera_matrix));
        let current = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        let words = read_words(e, current);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(camera_position + 4 * i as u32, *word);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                crate::word_as(camera_matrix),
                crate::word_as(camera_position)
            )
        );
        let body = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, member(this, PlayerCharacter::spCameraRigidBody))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_10f0,
            crate::cell_refs::object_refr::fn_005610f0(
                e,
                crate::word_as(body),
                crate::word_as(camera_position)
            )
        );
    }
    let weapon = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0066_52e0,
        crate::scene::tree_wind::update(e, crate::word_as(weapon), crate::word_as(0u32))
    );
    let fade = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(GAME_TIMER))
    )
    .into_ret()
    .f32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_3550,
        crate::cell_refs::tes::fn_00453550(e, crate::word_as(tes), crate::word_as(fade))
    );
    let object = e.global::<u32>(GLOBAL_OBJECT_0042CE10);
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_cfc0,
            crate::interface::operations::loading_menu_suspend_background_thread(e)
        );
    }
    if playing_sequence {
        let movie = e.global::<u32>(MOVIE_PLAYER);
        typed_call!(
            crate::bs_core::FAMILY,
            0x00ec_1800,
            crate::bs_core::xcontrols::wait_for_handle(e, crate::word_as(movie))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0096_1f90,
        crate::ai::process_tasks::player_character_reset_magic_cast_sound(e, crate::word_as(this))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a750,
        crate::cell_refs::tes_p2::tes_setup_temporary_particle_cache(e, crate::word_as(tes))
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        let current = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        let world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_ca90,
            crate::distant_terrain::terrain_manager::update(
                e,
                crate::word_as(manager),
                crate::word_as(current),
                crate::word_as(0x0fu32)
            )
        );
        let current = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        let world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_cdb0,
            crate::distant_terrain::terrain_manager::update_morph_parameters(
                e,
                crate::word_as(manager),
                crate::word_as(current)
            )
        );
    }
    let main = e.global::<u32>(MAIN_SINGLETON);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(main))
    );
    if e.global::<u8>(LOADING_SCREEN_FLAG) != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7d70,
            crate::cell_refs::tes_p2::fn_00457d70(
                e,
                crate::word_as(tes),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(
                e,
                crate::word_as(0x18u32)
            )
        );
        typed_call!(
            crate::audio::FAMILY,
            0x0083_04a0,
            crate::audio::media::fallout_audio_media_media_close(e)
        );
        let movie_name = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MOVIE_OBJECT))
        )
        .into_ret()
        .u32();
        let movie = e.global::<u32>(MOVIE_PLAYER);
        typed_call!(
            crate::draw::FAMILY,
            0x00ec_2320,
            crate::draw::movie::play(
                e,
                crate::word_as(movie),
                crate::word_as(movie_name),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(
                e,
                crate::word_as(0x0cu32)
            )
        );
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    let name = if typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(player)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        let world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(world.wrapping_add(0x18))
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    e.call(0x0077_2c30, &args![name]);
    typed_call!(
        crate::ai::FAMILY,
        0x0097_3de0,
        crate::ai::process_lists::end_interrupt_far_actors(e, crate::word_as(PROCESS_LISTS))
    );
}

/// The player is lifted onto the land when it is below it (for a cell that
/// is not an interior), then moved down in 100 steps at most until it no longer falls;
/// when the loop does not settle, it is put back at its start position.
fn settle_player_position(e: &mut Engine, this: Ptr<PlayerCharacter>, f: u32, cell: Ptr) {
    let start = f + FRAME_START_POSITION;
    let current = e.vcall(this.addr(), 0x1f4, &args![]).u32();
    let words = read_words(e, current);
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(start + 4 * i as u32, *word);
    }
    if !cell.is_null()
        && !typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
    {
        let height = f + FRAME_LAND_HEIGHT;
        e.mem.set_f32(height, 0.0);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_47c0,
            crate::cell_refs::methods::tes_object_cell_get_land_height(
                e,
                crate::word_as(cell),
                crate::word_as(start),
                crate::word_as(height)
            )
        )
        .into_ret()
        .bool()
        {
            let clearance: f64 = e.global(LAND_CLEARANCE);
            let land = e.mem.f32(height);
            let z = e.mem.f32(start + 8);
            if (z as f64) < (x87_step(land as f64) + clearance).value() {
                e.mem
                    .set_f32(start + 8, (x87_step(land as f64) + clearance).single());
                e.vcall(this.addr(), 0x2a8, &args![start]);
            }
        }
    }
    let limit: f64 = e.global(SETTLE_LIMIT);
    let mut step = 0;
    while step < 100 {
        let before = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        let before_z = e.mem.f32(before + 8);
        let vector = f + FRAME_MOVE_VECTOR;
        let zero_vector = read_words(e, ZERO_VECTOR);
        for (i, word) in zero_vector.iter().enumerate() {
            e.mem.set_u32(vector + 4 * i as u32, *word);
        }
        let time_step = e.global::<f32>(SETTLE_TIME_STEP);
        typed_call!(
            crate::ai::FAMILY,
            0x0092_f260,
            crate::ai::mobile_object::move_by(
                e,
                crate::word_as(this),
                crate::word_as(time_step),
                crate::word_as(vector),
                crate::word_as(0u32)
            )
        );
        let after = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        let after_z = e.mem.f32(after + 8);
        let moved = (after_z as f64 - before_z as f64) as f32;
        let magnitude = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(moved))
        )
        .into_ret()
        .f64();
        if magnitude < limit {
            break;
        }
        step += 1;
    }
    if step == 100 {
        e.vcall(this.addr(), 0x2a8, &args![start]);
    }
}

/// Refreshes the animation after the third-person flag changed: `008d3550`
/// with 0.0, then `Actor::UpdateAnimationMovement` with the animation
/// `GetAnimation` gives for the opposite of the flag.
fn refresh_animation(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    typed_call!(
        crate::ai::FAMILY,
        0x008d_3550,
        crate::ai::character::update(e, crate::word_as(this), crate::word_as(0.0f32))
    );
    let first_person = !e.get(this, PlayerCharacter::b3rdPerson);
    let animation = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(
            e,
            crate::word_as(this),
            crate::word_as(first_person)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x0088_85e0,
        crate::game_update::player_steps::update_animation_movement(
            e,
            crate::word_as(this),
            crate::word_as(animation),
            crate::word_as(0.0f32)
        )
    );
}

/// The two statics of `FastTravel`: the guard bits (bit 0 for the timestamp
/// below) and the game time of the last `00850a40` call.
const FAST_TRAVEL_STATIC_FLAGS: u32 = 0x011e_0ba4;
const FAST_TRAVEL_LAST_TIME: u32 = 0x011e_0ba0;
/// A `byte` setting object (`00408d60`'s `this`): whether to ask `00850a40`
/// to react to a long pause between fast travels.
const FAST_TRAVEL_SETTING: u32 = 0x011d_8980;
/// A pointer global whose object `FastTravel` passes to `00850a40`.
const FAST_TRAVEL_REACTOR: u32 = 0x011d_e134;
/// The fast-travel flag byte (`011d8906`) other code reads.
const FAST_TRAVELLING: u32 = 0x011d_8906;
/// 3600.0 as a `double` and as a `float` (seconds per hour).
const SECONDS_PER_HOUR_DOUBLE: u32 = 0x0101_2640;
const SECONDS_PER_HOUR_FLOAT: u32 = 0x0108_4838;
/// The `float` maximum (a `double`) `Pathing::ComputeTeleportDoorPathLength`
/// returns when there is no path.
const NO_PATH_LENGTH: u32 = 0x0102_31b0;
/// 2.0 as a `float`: the duration of the messages and health restored per
/// fast-travel hour.
const TWO_FLOAT: u32 = 0x0101_62c0;
/// The VATS object (`011f2250`).
const VATS_OBJECT: u32 = 0x011f_2250;
/// The object whose `0040fbf0`/`0040fba0` bracket each simulated hour.
const HOUR_BRACKET_OBJECT: u32 = 0x011f_11a0;

// Typed from 0093cdf0
/// `PlayerCharacter::FastTravel` (Xbox PDB): travels to `destination`, a
/// reference. Does nothing when the entry point `0x33` (`005e58f0`) leaves the
/// delay at 0 and the player's virtual `+0x358` agrees. Otherwise the cell grid
/// is flushed, the player leaves any furniture, the path length to the
/// destination is computed (`Pathing::ComputeTeleportDoorPathLength`; with no
/// path a message naming the destination's cell is printed and the length is
/// 0), the travel time is that length over the run speed (in hours, scaled by
/// the multi-bound radius `00526ac0` gives for the setting `0x3a`), the player's
/// sleep time (`iSleepTime`) is set to its whole hours, and time is advanced:
/// hour by hour with the actors updated and the player healed when there are
/// whole hours, otherwise by the fraction at once. Then the player is placed at
/// the destination (`PositionPlayerExterior` with the destination's world
/// space, position and rotation) and the beds, chairs and actors are set up
/// for the new place. The SEH frame is not translated.
pub fn player_character_fast_travel(e: &mut Engine, this: Ptr<PlayerCharacter>, destination: Ptr) {
    engine_core::draw_thread::finish_at(e, 0x0093_cdf0);
    let zero: f64 = e.global(ZERO_DOUBLE);
    let delay = e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), 0.0);
        e.call(0x005e_58f0, &args![0x33u32, this, slot]);
        e.mem.f32(slot.addr())
    });
    if e.vcall(this.addr(), 0x358, &args![]).bool() && delay as f64 == zero {
        return;
    }
    let flags: u32 = e.global(FAST_TRAVEL_STATIC_FLAGS);
    if flags & 1 == 0 {
        e.set_global(FAST_TRAVEL_STATIC_FLAGS, flags | 1);
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(GAME_TIMER))
        )
        .into_ret()
        .u32();
        e.set_global(FAST_TRAVEL_LAST_TIME, now);
    }
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(GAME_TIMER))
    )
    .into_ret()
    .u32();
    let elapsed = now.wrapping_sub(e.global::<u32>(FAST_TRAVEL_LAST_TIME));
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(FAST_TRAVEL_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(setting) != 0 && (elapsed == 0 || elapsed > 20000) {
        let reactor = e.global::<u32>(FAST_TRAVEL_REACTOR);
        typed_call!(
            crate::save::FAMILY,
            0x0085_0a40,
            crate::save::manager_ops::fn_00850a40(e, crate::word_as(reactor))
        );
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(GAME_TIMER))
        )
        .into_ret()
        .u32();
        e.set_global(FAST_TRAVEL_LAST_TIME, now);
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    e.mem.set_u8(player + 0x20c, 1);
    let tes = e.global::<u32>(TES_SINGLETON);
    e.with_stack(16, |e, state| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_8160,
            crate::main_unit::misc_018::fn_00878160(
                e,
                crate::word_as(state),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_39a0,
            crate::game_update::tes_helpers::reset(
                e,
                crate::word_as(tes),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let byte = e.mem.u8(state.addr() + 5);
        typed_call!(
            crate::save::FAMILY,
            0x0087_8250,
            crate::save::memory::memory_level_manager_free_released_objects(
                e,
                crate::word_as(byte as u32)
            )
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_8200,
            crate::main_unit::misc_018::fn_00878200(e, crate::word_as(state))
        );
    });
    let mover = e.get(this, PlayerCharacter::pActorMover).addr();
    typed_call!(
        crate::ai::FAMILY,
        0x009e_a3b0,
        crate::ai::methods::playermover_clear_move_mode_2(
            e,
            crate::word_as(mover),
            crate::word_as(0x800u32)
        )
    );
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0088_b0a0,
        crate::dispatch::lifecycle::set_value_offset(
            e,
            crate::word_as(controller),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0088_d640,
        crate::ai::actor_p2_equip::get_out_of_furniture_quick(e, crate::word_as(this))
    );

    // Frame: the path length (+0), the lock data (+0x10), two pathing
    // locations (+0x20, +0x50), a string (+0x80) and the message (+0x90).
    e.with_stack(0x490, |e, frame| {
        let f = frame.addr();
        let length_slot = f;
        let lock_data = f + 0x10;
        let destination_location = f + 0x20;
        let player_location = f + 0x50;
        let name = f + 0x80;
        let message = f + 0x90;
        e.mem.set_f32(length_slot, 0.0);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f + 0x88));
        let mut position = [0u32; 3];
        for (i, word) in position.iter_mut().enumerate() {
            let current = e.vcall(player, 0x1f4, &args![]).u32();
            *word = e.mem.u32(current + 4 * i as u32);
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008d_0500,
            crate::ai::base_process::nothing_5(
                e,
                crate::word_as(this),
                crate::word_as(destination),
                crate::word_as(length_slot),
                crate::word_as(position[0]),
                crate::word_as(position[1]),
                crate::word_as(position[2])
            )
        );
        typed_call!(
            crate::door_lock::FAMILY,
            0x0050_2670,
            crate::door_lock::actor_lock_data_actor_lock_data(
                e,
                crate::word_as(lock_data),
                crate::word_as(player)
            )
        );
        let destination_loc = e
            .call(0x006d_cd70, &args![destination_location, destination])
            .u32();
        let player_loc = e.call(0x006d_cd70, &args![player_location, player]).u32();
        let length = typed_call!(
            crate::pathing::FAMILY,
            0x006d_4eb0,
            crate::pathing::pathfind_solvers_b::compute_teleport_door_path_length(
                e,
                crate::word_as(player_loc),
                crate::word_as(destination_loc),
                crate::word_as(0.0f32),
                crate::word_as(lock_data),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f32();
        e.mem.set_f32(length_slot, length);
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(player_location))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(destination_location))
        );
        let mut length = length;
        let no_path: f64 = e.global(NO_PATH_LENGTH);
        if length as f64 == no_path {
            e.call(0x0040_6d00, &args![message, 0x400u32, 0x0108_aff4u32]);
            if typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(destination))
            )
            .into_ret()
            .u32()
                != 0
            {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37b0,
                    crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(name))
                );
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(destination))
                )
                .into_ret()
                .u32();
                e.vcall(cell, 0x90, &args![name]);
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(message),
                        crate::word_as(0x400u32),
                        crate::word_as(text)
                    )
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(name))
                );
            }
            length = 0.0;
            e.call(0x005b_5e40, &args![message]);
        }
        let setting = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(0x3au32))
        )
        .into_ret()
        .u32();
        let speed = typed_call!(
            crate::ai::FAMILY,
            0x0088_4eb0,
            crate::ai::actor_p2_speed::run_speed(e, crate::word_as(player))
        )
        .into_ret()
        .f32();
        let per_second = (length as f64 / speed as f64) as f32;
        let per_hour: f64 = e.global(SECONDS_PER_HOUR_DOUBLE);
        let mut hours = (per_second as f64 / per_hour) as f32;
        let radius = typed_call!(
            crate::multibound::FAMILY,
            0x0052_6ac0,
            crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(setting))
        )
        .into_ret()
        .f32();
        hours = (radius as f64 * hours as f64) as f32;
        let whole_hours = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, hours as f64)
        )
        .into_ret()
        .u32();
        e.set(this, PlayerCharacter::iSleepTime, whole_hours);
        e.set(this, PlayerCharacter::bIsSleeping, false);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7d70,
            crate::cell_refs::tes_p2::fn_00457d70(
                e,
                crate::word_as(tes),
                crate::word_as(1u32),
                crate::word_as(destination),
                crate::word_as(0u32)
            )
        );
        if e.get(this, PlayerCharacter::iSleepTime) != 0 {
            loop {
                let remaining = e.get(this, PlayerCharacter::iSleepTime) as i32;
                if remaining <= 0 {
                    break;
                }
                let scale = typed_call!(
                    crate::save::FAMILY,
                    0x0086_7950,
                    crate::save::calendar::calendar_get_time_scale(
                        e,
                        crate::word_as(CALENDAR_OBJECT)
                    )
                )
                .into_ret()
                .f32();
                let step = (per_hour / scale as f64) as f32;
                let clock = typed_call!(
                    crate::process::FAMILY,
                    0x0096_d490,
                    crate::process::update::system_time_clock(e, crate::word_as(PROCESS_LISTS))
                )
                .into_ret()
                .f32();
                let advanced = (clock as f64 + step as f64) as f32;
                typed_call!(
                    crate::process::FAMILY,
                    0x0096_d4b0,
                    crate::process::update::set_system_time_clock(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(advanced)
                    )
                );
                e.call(0x0086_7a40, &args![CALENDAR_OBJECT, step]);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_fbf0,
                    crate::dispatch::refs::lock(
                        e,
                        crate::word_as(HOUR_BRACKET_OBJECT),
                        crate::word_as(0u32)
                    )
                );
                let hour: f32 = e.global(SECONDS_PER_HOUR_FLOAT);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_bcd0,
                    crate::ai::process_lists::update_high(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(hour),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_db30,
                    crate::ai::process_lists::movement_pass(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(hour),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::process::FAMILY,
                    0x0096_b810,
                    crate::process::levels::update_middle_high(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(hour),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::process::FAMILY,
                    0x0096_b470,
                    crate::process::levels::update_middle_low(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(hour),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::process::FAMILY,
                    0x0096_b050,
                    crate::process::levels::update_low(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(hour),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_eb40,
                    crate::ai::process_lists::change_process_level_temp_list(
                        e,
                        crate::word_as(PROCESS_LISTS)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_fba0,
                    crate::dispatch::refs::unlock(e, crate::word_as(HOUR_BRACKET_OBJECT))
                );
                let remaining = e.get(this, PlayerCharacter::iSleepTime);
                e.set(this, PlayerCharacter::iSleepTime, remaining.wrapping_sub(1));
                let restore: f32 = e.global(TWO_FLOAT);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_b510,
                    crate::ai::actor_update::restore_health(
                        e,
                        crate::word_as(player),
                        crate::word_as(restore)
                    )
                );
            }
        } else {
            let scale_hours = hours as f64 * per_hour;
            let scale = typed_call!(
                crate::save::FAMILY,
                0x0086_7950,
                crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR_OBJECT))
            )
            .into_ret()
            .f32();
            let step = (scale_hours / scale as f64) as f32;
            let clock = typed_call!(
                crate::process::FAMILY,
                0x0096_d490,
                crate::process::update::system_time_clock(e, crate::word_as(PROCESS_LISTS))
            )
            .into_ret()
            .f32();
            let advanced = (clock as f64 + step as f64) as f32;
            typed_call!(
                crate::process::FAMILY,
                0x0096_d4b0,
                crate::process::update::set_system_time_clock(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(advanced)
                )
            );
            e.call(0x0086_7a40, &args![CALENDAR_OBJECT, step]);
        }
    });
    typed_call!(
        crate::ai::FAMILY,
        0x0097_3ee0,
        crate::ai::process_lists::end_interrupt_for_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(destination)
        )
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0093_d4f0,
        crate::dispatch::forward::playercharacter_forward(e)
    ) != 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_aee0,
            crate::cell_refs::tes_p2::fn_0045aee0(e, crate::word_as(tes), crate::word_as(0u32))
        );
    }
    if typed_call!(
        crate::facegen::FAMILY,
        0x0065_2110,
        crate::facegen::manager::get_model_cache(e)
    )
    .into_ret()
    .u32()
        != 0
    {
        let cache = typed_call!(
            crate::facegen::FAMILY,
            0x0065_2110,
            crate::facegen::manager::get_model_cache(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_0a30,
            crate::facegen::unplaced_a_009::model_map_cleanup(
                e,
                crate::word_as(cache),
                crate::word_as(0u32)
            )
        );
    }
    e.call(0x00aa_7030, &args![]);
    let sky = typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    )
    .into_ret()
    .u32();
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_e8f0,
        crate::sky::weather_fields::set_fast_travel(e, crate::word_as(sky), crate::word_as(1u32))
    );
    e.set_global::<u8>(FAST_TRAVELLING, 1);
    let world_space = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(destination)
        )
    )
    .into_ret()
    .u32();
    let rotation = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(destination))
    )
    .into_ret()
    .u32();
    let rotation = read_floats(e, rotation);
    let current = e.vcall(destination.addr(), 0x1f4, &args![]).u32();
    let position = read_floats(e, current);
    typed_call!(
        crate::ai::FAMILY,
        0x0093_cce0,
        crate::ai::components::player_character_position_player_exterior(
            e,
            crate::word_as(Ptr::<()>::new(player)),
            crate::word_as(position[0]),
            crate::word_as(position[1]),
            crate::word_as(position[2]),
            crate::word_as(rotation[0]),
            crate::word_as(rotation[1]),
            crate::word_as(rotation[2]),
            crate::word_as(Ptr::<()>::new(world_space)),
            crate::word_as(true)
        )
    );
    e.set_global::<u8>(FAST_TRAVELLING, 0);
    e.set(this, PlayerCharacter::iSleepTime, 0);
    let sky = typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    )
    .into_ret()
    .u32();
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_e8f0,
        crate::sky::weather_fields::set_fast_travel(e, crate::word_as(sky), crate::word_as(0u32))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0093_d4f0,
        crate::dispatch::forward::playercharacter_forward(e)
    ) != 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_aee0,
            crate::cell_refs::tes_p2::fn_0045aee0(e, crate::word_as(tes), crate::word_as(1u32))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(PROCESS_LISTS))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_9870,
        crate::cell_refs::tes_p2::tes_create_furniture_list(e, crate::word_as(tes))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0097_2d30,
        crate::ai::process_lists::place_actors_in_beds_or_chairs(e, crate::word_as(PROCESS_LISTS))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_df40,
        crate::ai::process_lists::process_high_actors_for_fast_travel(
            e,
            crate::word_as(PROCESS_LISTS)
        )
    );
    let player = e.global::<u32>(PLAYER_SINGLETON);
    e.mem.set_u8(player + 0x20c, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0097_5d10,
        crate::ai::process_lists::processlists_update_3d_after_resting(
            e,
            crate::word_as(PROCESS_LISTS)
        )
    );
    e.vcall(this.addr(), 0x3f4, &args![]);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_1f90,
        crate::ai::process_tasks::player_character_reset_magic_cast_sound(e, crate::word_as(this))
    );
    let player = e.global::<u32>(PLAYER_SINGLETON);
    e.mem.set_u8(player + 0x204, 0);
}

// Typed from 0093d500
/// `PlayerCharacter::ClearCellsIfTargetNotLoaded` (Xbox PDB): unless `cell` is
/// already loaded (`TES::IsCellLoaded`), flushes the cell grid for the new
/// target (`cell`, or `world_space` when there is none): the player leaves its
/// parent cell, the object `00950bb0` finds is told (virtual `+0xE8` of the
/// object `009611e0` finds), the process lists are updated and the freed
/// objects released, and the face-gen model cache and `00aa7030` are cleaned
/// up.
pub fn player_character_clear_cells_if_target_not_loaded(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    cell: Ptr,
    world_space: Ptr,
) {
    engine_core::draw_thread::finish_at(e, 0x0093_d500);
    let tes = e.global::<u32>(TES_SINGLETON);
    if !cell.is_null()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(tes),
                crate::word_as(cell),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let target = if cell.is_null() { world_space } else { cell };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_7d70,
        crate::cell_refs::tes_p2::fn_00457d70(
            e,
            crate::word_as(tes),
            crate::word_as(1u32),
            crate::word_as(target),
            crate::word_as(0u32)
        )
    );
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32()
        != 0
    {
        let player = e.global::<u32>(PLAYER_SINGLETON);
        let parent = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ca90,
            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                crate::word_as(parent),
                crate::word_as(player)
            )
        );
    }
    let found = typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    let inner = if found != 0 {
        e.vcall(found, 0xc, &args![]).u32()
    } else {
        0
    };
    if inner != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(inner))
        )
        .into_ret()
        .u32()
            != 0
    {
        let handler = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(inner))
        )
        .into_ret()
        .u32();
        e.vcall(handler, 0xe8, &args![found]);
    }
    e.with_stack(16, |e, state| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_8160,
            crate::main_unit::misc_018::fn_00878160(
                e,
                crate::word_as(state),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_39a0,
            crate::game_update::tes_helpers::reset(
                e,
                crate::word_as(tes),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        e.set_global::<u8>(PROCESS_LISTS_BUSY, 1);
        typed_call!(
            crate::process::FAMILY,
            0x0096_d810,
            crate::process::update::update_process_lists(e, crate::word_as(PROCESS_LISTS))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0096_eb40,
            crate::ai::process_lists::change_process_level_temp_list(
                e,
                crate::word_as(PROCESS_LISTS)
            )
        );
        e.set_global::<u8>(PROCESS_LISTS_BUSY, 0);
        let byte = e.mem.u8(state.addr() + 5);
        typed_call!(
            crate::save::FAMILY,
            0x0087_8250,
            crate::save::memory::memory_level_manager_free_released_objects(
                e,
                crate::word_as(byte as u32)
            )
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_8200,
            crate::main_unit::misc_018::fn_00878200(e, crate::word_as(state))
        );
    });
    if typed_call!(
        crate::facegen::FAMILY,
        0x0065_2110,
        crate::facegen::manager::get_model_cache(e)
    )
    .into_ret()
    .u32()
        != 0
    {
        let cache = typed_call!(
            crate::facegen::FAMILY,
            0x0065_2110,
            crate::facegen::manager::get_model_cache(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_0a30,
            crate::facegen::unplaced_a_009::model_map_cleanup(
                e,
                crate::word_as(cache),
                crate::word_as(0u32)
            )
        );
    }
    e.call(0x00aa_7030, &args![]);
}

// Typed from 0093d660
/// Whether the player may fast travel now, printing a message with the sad
/// vault-boy icon and returning false at the first condition that fails: the
/// player is somewhere fast travel is not allowed (`009764a0` with the
/// interior flag `00575d10` gives), a certain list (`00971c30` kind `0x15`)
/// is not empty (it is also cleared), an active effect of the `MagicTarget`
/// base of the player has the property virtual `+0x3C` reports, the travel
/// flag (`0093db40`) is off, the entry point `0x33` leaves a delay below 1.0
/// (message without icon), health or the other actor value `0x16` are below 1,
/// `008849c0` says so, or the parent cell/world space refuses
/// (`00544520`/`00586210`).
pub fn fn_0093d660(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    let player = e.global::<u32>(PLAYER_SINGLETON);
    let interior = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d10,
        crate::cell_refs::reference_streams::tes_object_refr_get_interior(
            e,
            crate::word_as(player)
        )
    )
    .into_ret()
    .u8();
    if typed_call!(
        crate::ai::FAMILY,
        0x0097_64a0,
        crate::ai::process_lists::fn_009764a0(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(interior as u32)
        )
    )
    .into_ret()
    .bool()
    {
        show_message(e, 0x011d_3dd8, FAST_TRAVEL_ICON);
        return false;
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    let list = typed_call!(
        crate::ai::FAMILY,
        0x0097_1c30,
        crate::ai::process_lists::list_actors_working_on(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(player),
            crate::word_as(0x15u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        show_message(e, 0x011d_4114, FAST_TRAVEL_ICON);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        if list != 0 {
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
        return false;
    }
    let mut effect = e.vcall(this.addr() + MAGIC_TARGET_BASE, 8, &args![]).u32();
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        while effect != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, effect))
        {
            let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, effect));
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, effect));
            let item = e.mem.u32(item);
            if item != 0 && e.vcall(item, 0x3c, &args![]).bool() {
                show_message(e, 0x011d_255c, FAST_TRAVEL_ICON);
                return false;
            }
            effect = next;
        }
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if !typed_call!(
        crate::ai::FAMILY,
        0x0093_db40,
        crate::ai::fields::playercharacter_test_bit_0_at_66d(
            e,
            crate::word_as(Ptr::<()>::new(player))
        )
    )
    .into_ret()
    .bool()
    {
        show_message(e, 0x011d_3630, FAST_TRAVEL_ICON);
        return false;
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if e.vcall(player, 0x358, &args![]).bool() {
        let delay = e.with_stack(4, |e, slot| {
            e.mem.set_f32(slot.addr(), 0.0);
            e.call(0x005e_58f0, &args![0x33u32, this, slot]);
            e.mem.f32(slot.addr())
        });
        let one: f64 = e.global(0x0101_2070);
        if (delay as f64) < one {
            show_message(e, 0x011d_50c8, 0);
            return false;
        }
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    let owner = player + ACTOR_VALUE_OWNER_BASE;
    if e.vcall(owner, 8, &args![0x16u32]).i32() < 1 {
        show_message(e, 0x011d_255c, FAST_TRAVEL_ICON);
        return false;
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if e.vcall(player + ACTOR_VALUE_OWNER_BASE, 8, &args![0x10u32])
        .i32()
        < 1
    {
        show_message(e, 0x011d_255c, FAST_TRAVEL_ICON);
        return false;
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if typed_call!(
        crate::ai::FAMILY,
        0x0088_49c0,
        crate::ai::actor_p2_speed::anim_kind_or_controller_state_2(e, crate::word_as(player))
    )
    .into_ret()
    .bool()
    {
        show_message(e, 0x011d_4120, FAST_TRAVEL_ICON);
        return false;
    }
    let mut allowed = false;
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let parent = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        allowed = !typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_4520,
            crate::cell_refs::components::tesobjectcell_query_world_space_flag_4_c_2(
                e,
                crate::word_as(parent)
            )
        )
        .into_ret()
        .bool();
    } else {
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        if world_space != 0 {
            allowed = !typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6210,
                crate::cell_refs::records::tes_world_space_c_flags_bit_1_set(
                    e,
                    crate::word_as(world_space)
                )
            )
            .into_ret()
            .bool();
        }
    }
    if !allowed {
        show_message(e, 0x011d_4738, FAST_TRAVEL_ICON);
    }
    allowed
}

/// The sad vault-boy icon path (a string in the exe).
const FAST_TRAVEL_ICON: u32 = 0x0102_08a0;
/// Byte global set while the process lists are being updated.
const PROCESS_LISTS_BUSY: u32 = 0x011e_0e34;

/// Prints the text of the setting object `setting` as a message with `icon`
/// (`007052f0`: text, sound 0, icon, 0, duration 2.0, 0).
fn show_message(e: &mut Engine, setting: u32, icon: u32) {
    e.with_stack(0x1f4, |e, text| {
        let format = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        e.call(0x0040_6d00, &args![text, 0x1f4u32, format]);
        let duration: f32 = e.global(TWO_FLOAT);
        e.call(0x0070_52f0, &args![text, 0u32, icon, 0u32, duration, 0u32]);
    });
}

// Typed from 0093db60
/// `PlayerCharacter::CenterOnCell` (Xbox PDB): places the player at the
/// centre of a cell: `cell`, or the one named `editor_id` (looked up in the
/// loaded cells, or else among the exterior cells in the data files, which are
/// loaded after clearing the grid). The position is the cell's
/// `COC` placement (`0054cfd0`); [`player_character_position_player`] puts the
/// player there and, in an exterior, the height is then set to the land height
/// at the position (0 if negative).
pub fn player_character_center_on_cell(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    editor_id: u32,
    cell: Ptr,
) {
    // The seam at this (empty) call (`0x0093DB69`, ADR-0016): the script extender's new game
    // when a `coc` from the main menu starts one (xNVSE's detour of the call).
    e.site(0x0093_db69, &[]);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words this);
    let handler = e.global::<u32>(DATA_HANDLER);
    let mut cell = cell.addr();
    e.with_stack(0x30, |e, frame| {
        let position = frame.addr();
        let rotation = position + 0x0c;
        let coordinates = position + 0x18;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        if cell == 0 {
            cell = typed_call!(
                crate::forms::FAMILY,
                0x0046_1ae0,
                crate::forms::record_values::tes_data_handler_get_cell_by_editor_id(
                    e,
                    crate::word_as(handler),
                    crate::word_as(editor_id)
                )
            )
            .addr();
        }
        let loader = e.global::<u32>(EXTERIOR_CELL_LOADER);
        if loader != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_8540,
                crate::cell_refs::operations::exterior_cell_loader_cancel_all_cell_loads(
                    e,
                    crate::word_as(loader)
                )
            );
        }
        if cell == 0 {
            e.mem.set_u32(coordinates, 0);
            e.mem.set_u32(coordinates + 4, 0);
            let world_space = typed_call!(
                crate::forms::FAMILY,
                0x0046_1cf0,
                crate::forms::plugin_loading::get_ext_cell_data_from_file_by_editor_id(
                    e,
                    crate::word_as(handler),
                    crate::word_as(editor_id),
                    crate::word_as(coordinates),
                    crate::word_as(coordinates + 4)
                )
            )
            .addr();
            if world_space != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0093_d500,
                    crate::ai::player_character::player_character_clear_cells_if_target_not_loaded(
                        e,
                        crate::word_as(this),
                        crate::word_as(Ptr::<()>::NULL),
                        crate::word_as(Ptr::<()>::new(world_space))
                    )
                );
                let x = e.mem.u32(coordinates);
                let y = e.mem.u32(coordinates + 4);
                cell = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_5b30,
                    crate::cell_refs::reference_queries::tes_world_space_load_cell(
                        e,
                        crate::word_as(world_space),
                        crate::word_as(x),
                        crate::word_as(y)
                    )
                )
                .addr();
            }
        } else if !typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        {
            let world_space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
            )
            .into_ret()
            .u32();
            if world_space != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0093_d500,
                    crate::ai::player_character::player_character_clear_cells_if_target_not_loaded(
                        e,
                        crate::word_as(this),
                        crate::word_as(Ptr::<()>::new(cell)),
                        crate::word_as(Ptr::<()>::new(world_space))
                    )
                );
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
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_5b30,
                    crate::cell_refs::reference_queries::tes_world_space_load_cell(
                        e,
                        crate::word_as(world_space),
                        crate::word_as(x),
                        crate::word_as(y)
                    )
                );
            }
        }
        if cell != 0 {
            let up = read_words(e, ZERO_VECTOR);
            for (i, word) in up.iter().enumerate() {
                e.mem.set_u32(rotation + 4 * i as u32, *word);
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_cfd0,
                crate::cell_refs::scene_effects::tes_object_cell_get_coc_placement_info(
                    e,
                    crate::word_as(cell),
                    crate::word_as(position),
                    crate::word_as(rotation)
                )
            );
            let p = read_floats(e, position);
            let r = read_floats(e, rotation);
            typed_call!(
                crate::ai::FAMILY,
                0x0093_c200,
                crate::ai::player_character::player_character_position_player(
                    e,
                    crate::word_as(this),
                    crate::word_as(p[0]),
                    crate::word_as(p[1]),
                    crate::word_as(p[2]),
                    crate::word_as(r[0]),
                    crate::word_as(r[1]),
                    crate::word_as(r[2]),
                    crate::word_as(Ptr::<()>::new(cell)),
                    crate::word_as(true)
                )
            );
            if !typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                let height = e.with_stack(4, |e, slot| {
                    let tes = e.global::<u32>(TES_SINGLETON);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_72e0,
                        crate::cell_refs::tes::fn_004572e0(
                            e,
                            crate::word_as(tes),
                            crate::word_as(position),
                            crate::word_as(slot)
                        )
                    );
                    e.mem.f32(slot.addr())
                });
                let z = if height >= 0.0 { height } else { 0.0 };
                e.mem.set_f32(position + 8, z);
                e.vcall(this.addr(), 0x2a8, &args![position]);
            }
        }
    });
}

// Typed from 0093dd80
/// For every perceived actor (`pListofPercievedActors`, entries of an actor and
/// a byte) whose byte is set, makes a temp effect object (`0081f580`, 0x6C
/// bytes, from the actor, the object `007b8f10` finds in the data handler and
/// -1.0) and adds it to the process lists when its virtual `+0xC4` accepts
/// it, deleting it otherwise. Nothing happens without the handler's object.
/// The SEH frame is not translated.
pub fn fn_0093dd80(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let mut node = e.get(this, PlayerCharacter::pListofPercievedActors).addr();
    let handler = e.global::<u32>(DATA_HANDLER);
    let target = typed_call!(
        crate::interface::FAMILY,
        0x007b_8f10,
        crate::interface::fields::read_u32_at_630(e, crate::word_as(handler))
    )
    .into_ret()
    .u32();
    if target == 0 {
        return;
    }
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(item);
        if e.mem.u8(entry + 4) != 0 {
            add_temp_effect(e, e.mem.u32(entry), target);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// Creates a temp effect (`0081f580`) for `actor` against `target` with the
/// -1.0 strength, adds it to the process lists when its virtual `+0xC4`
/// accepts it and deletes it otherwise.
fn add_temp_effect(e: &mut Engine, actor: u32, target: u32) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x6cu32))
    )
    .into_ret()
    .u32();
    let effect = if block != 0 {
        let strength: f32 = e.global(TIMER_RESET);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_f580,
            crate::magic::shader_hit_effect::fn_0081f580(
                e,
                crate::word_as(block),
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(strength)
            )
        )
        .addr()
    } else {
        0
    };
    if e.vcall(effect, 0xc4, &args![]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_3fd0,
            crate::ai::process_lists::add_temp_effect(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(effect)
            )
        );
    } else if effect != 0 {
        e.vcall(effect, 0, &args![1u32]);
    }
}

// Typed from 0093df50
/// Spawns temp effects (see [`add_temp_effect`]) for the actors four
/// iterators yield (`005271f0` with the kinds `0x28`, `0x29`, `0x2F` and `0x2E`
/// for `this`, walked with `005273c0`), against the object
/// `0093e4f0` finds in the data handler, with the strength of the setting
/// `011d0658`. Nothing is spawned without that object. The SEH frame is not
/// translated.
pub fn fn_0093df50(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    e.with_stack(0x120, |e, frame| {
        let kinds = [0x28u32, 0x29, 0x2f, 0x2e];
        let iterators: Vec<u32> = (0..4).map(|i| frame.addr() + 0x40 * i).collect();
        for (iterator, kind) in iterators.iter().zip(kinds) {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0052_71f0,
                crate::dispatch::loaded_refs::iterator_new(
                    e,
                    crate::word_as(*iterator),
                    crate::word_as(kind),
                    crate::word_as(this)
                )
            );
        }
        let strength = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0658u32))
        )
        .into_ret()
        .u32();
        let strength = e.mem.f32(strength);
        let handler = e.global::<u32>(DATA_HANDLER);
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0093_e4f0,
            crate::ai::fields::playercharacter_read_u32_at_634(
                e,
                crate::word_as(Ptr::<()>::new(handler))
            )
        )
        .into_ret()
        .u32();
        let cursor = frame.addr() + 0x100;
        let state = frame.addr() + 0x108;
        e.mem.set_u32(cursor, 0);
        e.mem.set_u32(state, 0);
        if target == 0 {
            for iterator in iterators.iter().rev() {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0093_e510,
                    crate::ai::lifecycle::playercharacter_invoke_field_1c(
                        e,
                        crate::word_as(Ptr::<()>::new(*iterator))
                    )
                );
            }
            return;
        }
        let list = e.global::<u32>(0x011c_95c8);
        for iterator in &iterators {
            while typed_call!(
                crate::dispatch::FAMILY,
                0x0052_73c0,
                crate::dispatch::loaded_refs::iterator_next(
                    e,
                    crate::word_as(list),
                    crate::word_as(*iterator),
                    crate::word_as(cursor),
                    crate::word_as(state),
                    crate::word_as(3u32)
                )
            )
            .into_ret()
            .bool()
            {
                let actor = e.mem.u32(cursor);
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(0x6cu32))
                )
                .into_ret()
                .u32();
                let effect = if block != 0 {
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0081_f580,
                        crate::magic::shader_hit_effect::fn_0081f580(
                            e,
                            crate::word_as(block),
                            crate::word_as(actor),
                            crate::word_as(target),
                            crate::word_as(strength)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                if e.vcall(effect, 0xc4, &args![]).bool() {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_3fd0,
                        crate::ai::process_lists::add_temp_effect(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(effect)
                        )
                    );
                } else if effect != 0 {
                    e.vcall(effect, 0, &args![1u32]);
                }
            }
        }
        for iterator in iterators.iter().rev() {
            typed_call!(
                crate::ai::FAMILY,
                0x0093_e510,
                crate::ai::lifecycle::playercharacter_invoke_field_1c(
                    e,
                    crate::word_as(Ptr::<()>::new(*iterator))
                )
            );
        }
    });
}
const UPDATE_FRAME_LOCALS: u32 = 0x560;

/// The address of the local at the (negative) frame offset `offset`.
fn local(frame: u32, offset: i32) -> u32 {
    frame
        .wrapping_add(UPDATE_FRAME_LOCALS)
        .wrapping_add(offset as u32)
}
const UPDATE_GUARD_FILE: u32 = 0x0108_a8e0;

/// Sets bits in the 16-bit word at `slot`.
fn or_word(e: &mut Engine, slot: u32, bits: u16) {
    let value = e.mem.u16(slot);
    e.mem.set_u16(slot, value | bits);
}

/// Allocates 8 bytes and builds a `BSSimpleList` in them with `0096a2d0`,
/// the way the constructor creates each heap list (null when the allocation
/// fails). Returns what the list constructor returns.
fn new_list(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
    )
    .into_ret()
    .u32();
    if block != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    }
}

/// The store of `bMenuModeButtonClicked` at `0x939258` (`MOV byte ptr [ECX+0xD54], 0`). JIP LN
/// NVSE's G49 (JIP's own; `SafeWrite32(0x939258, 0xD54A183)`, making it `AND dword ptr
/// [ECX+0xD54], 0`) clears the three bytes after it too, among them the state byte of its sneak
/// shape (O14, `+0xD57`): the seam is asked with the player after the exe's store. With the
/// word's `INSTALLED` bit clear: one load, nothing asked.
#[inline]
fn menu_mode_byte_seam(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0093_9258, &[this.addr()]);
    }
}

// Typed from 00938180
/// `PlayerCharacter::PlayerCharacter` (Xbox PDB): constructs the player in
/// the 0xE50 bytes at `this` and returns it. Runs the `Actor` base
/// constructor (`008d1d30`), installs the six vtables, constructs every
/// embedded member (lists, smart pointers, sound handles, the per-perk lists)
/// and gives every field its initial value; it also creates the player's
/// process (a 0x46C-byte object), the `CameraCaster`, the active-effect and
/// other heap lists, and the two 0x1A0-byte objects the globals
/// `011e0774` and `011e0760` point to.
pub fn player_character_construct(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
) -> Ptr<PlayerCharacter> {
    let t = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_1d30,
        crate::ai::character::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(t, 0x0108_aa3c);
    e.mem.set_u32(t + 0x18, 0x0108_aa30);
    e.mem.set_u32(t + 0x88, 0x0108_a9dc);
    e.mem.set_u32(t + 0x94, 0x0108_a9a4);
    e.mem.set_u32(t + 0xa4, 0x0108_a974);
    e.mem.set_u32(t + 0xa8, 0x0108_a92c);

    // Embedded members, in declaration order.
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(member(this, PlayerCharacter::listNotes))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(member(this, PlayerCharacter::pListOfTeammates))
        )
    );
    for field in [
        PlayerCharacter::spGrabSpring,
        PlayerCharacter::sp1stPerson3D,
        PlayerCharacter::spInventoryPC,
    ] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(member(this, field)),
                crate::word_as(0u32)
            )
        );
    }
    for field in [
        PlayerCharacter::listTopics,
        PlayerCharacter::listQuestLog,
        PlayerCharacter::listObjectives,
        PlayerCharacter::listQuestTargets,
    ] {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(member(this, field)))
        );
    }
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_48b0,
        crate::pathing::teleport::teleport_path_new(
            e,
            crate::word_as(member(this, PlayerCharacter::PlayerMarkerPath))
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004f_6320,
        crate::forms::region::construct_region_list(
            e,
            crate::word_as(member(this, PlayerCharacter::m_AllOccupiedRegions)),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(member(this, PlayerCharacter::CurrentRegionSoundList))
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(
            e,
            crate::word_as(member(this, PlayerCharacter::StatusSoundHandle))
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, member(this, PlayerCharacter::LastKnownGoodPosition))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(member(this, PlayerCharacter::MapMarkerList))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(member(this, PlayerCharacter::AudioMarkerList))
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, member(this, PlayerCharacter::UFOCameraPos))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(
            e,
            crate::word_as(member(this, PlayerCharacter::SelectedSpellCastSound))
        )
    );
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            member(this, PlayerCharacter::MagicFailureSounds),
            0xcu32,
            6u32,
            SOUND_HANDLE_CONSTRUCT,
            SOUND_HANDLE_DESTRUCT
        ],
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(member(this, PlayerCharacter::DroppedRefList))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a280,
        crate::ai::playercharacter_p4::fn_0096a280(
            e,
            crate::word_as(member(this, PlayerCharacter::RandomDoorSpaceMap)),
            crate::word_as(0x25u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(member(this, PlayerCharacter::sp1stPersonLight)),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(member(this, PlayerCharacter::sp3rdPersonLight)),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_4360,
        crate::ai::run_008d40e0::construct(
            e,
            crate::word_as(member(this, PlayerCharacter::CharacterProgressionInfo))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(member(this, PlayerCharacter::Perks))
        )
    );
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            member(this, PlayerCharacter::PerkEntryLists),
            8u32,
            0x4au32,
            LIST_CONSTRUCT,
            LIST_DESTRUCT
        ],
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(member(this, PlayerCharacter::CompanionPerks))
        )
    );
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            member(this, PlayerCharacter::CompanionPerkEntryLists),
            8u32,
            0x4au32,
            LIST_CONSTRUCT,
            LIST_DESTRUCT
        ],
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, member(this, PlayerCharacter::BulletAutoAim))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(member(this, PlayerCharacter::spTargeted3D)),
            crate::word_as(0u32)
        )
    );
    for field in [
        PlayerCharacter::kCamera3rdPersonShoulderOffset,
        PlayerCharacter::Cached1stPersonCameraPos,
        PlayerCharacter::CachedWorldCameraPos,
    ] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, member(this, field))
        );
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(member(this, PlayerCharacter::spCameraRigidBody)),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a570,
        crate::ai::playercharacter_p4::fn_0096a570(
            e,
            crate::word_as(member(this, PlayerCharacter::RockItLauncherAmmoList))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a5c0,
        crate::ai::playercharacter_p4::fn_0096a5c0(
            e,
            crate::word_as(member(this, PlayerCharacter::HotKeyLastAmmo))
        )
    );

    // A scope guard the game keeps on its stack for the rest of the body
    // (constructed with `00404eb0`, destroyed with `00404ee0`).
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0x34u32),
                crate::word_as(1u32),
                crate::word_as(0x0108_a8e0u32),
                crate::word_as(0x2c7u32)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ab0,
            crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
        );
        set_zero_vector(e, member(this, PlayerCharacter::Cached1stPersonCameraPos));
        set_zero_vector(e, member(this, PlayerCharacter::CachedWorldCameraPos));
        typed_call!(
            crate::ai::FAMILY,
            0x008d_66b0,
            crate::ai::gunwobble::fn_008d66b0(e)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008d_1820,
            crate::ai::process_tasks::init_camera_shake(e)
        );
        let setting: u32 = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011c_cf2cu32))
        )
        .into_ret()
        .u32();
        let value = e.mem.f32(setting);
        e.set_global(0x011e_0b5c, value);
        e.set(this, PlayerCharacter::bAiControlledActivate, false);

        for i in 0..0x4d {
            e.mem.set_f32(
                member(this, PlayerCharacter::TemporaryActorValueModifiers) + 4 * i,
                0.0,
            );
            e.mem.set_f32(
                member(this, PlayerCharacter::ScriptActorValueModifiers) + 4 * i,
                0.0,
            );
            e.mem.set_f32(
                member(this, PlayerCharacter::DamageActorValueModifiers) + 4 * i,
                0.0,
            );
        }
        e.set(this, PlayerCharacter::fTimeSinceLastAmmoRegenTick, 0.0);
        e.set(this, PlayerCharacter::cShotsSinceLastAmmoRegen, 0);
        e.set(this, PlayerCharacter::fHealthModifier, 0.0);
        e.set(this, PlayerCharacter::iSleepTime, 0);
        e.set(this, PlayerCharacter::fsecondRunning, 0.0);
        e.set(this, PlayerCharacter::fsecondSwimming, 0.0);
        e.set(this, PlayerCharacter::fsecondSneaking, 0.0);
        e.set(this, PlayerCharacter::iAmountStolenSold, 0);
        e.set(this, PlayerCharacter::iNumAdvance, 0);
        e.set(this, PlayerCharacter::btransporting, false);
        e.set(this, PlayerCharacter::bCanFastTravel, false);
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_14d0,
            crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
        e.set(this, PlayerCharacter::bCanWait, true);
        e.set(this, PlayerCharacter::bChargen, false);
        e.set(this, PlayerCharacter::bAllowEGMCacheClear, true);
        e.set(this, PlayerCharacter::eskilladvance, 0x4d);
        e.set(this, PlayerCharacter::pDefaultClass, Ptr::NULL);
        e.set(this, PlayerCharacter::pListofActions, Ptr::NULL);
        e.set(this, PlayerCharacter::pAutoAimActor, Ptr::NULL);
        set_zero_vector(e, member(this, PlayerCharacter::BulletAutoAim));
        e.set(this, PlayerCharacter::pPlayersTargetActor, Ptr::NULL);
        e.set(this, PlayerCharacter::bAiControlledPackage, false);
        e.set(this, PlayerCharacter::pClassBasedOn, Ptr::NULL);
        e.set(this, PlayerCharacter::bTravelUseDoor, false);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member(this, PlayerCharacter::sp1stPersonLight)),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member(this, PlayerCharacter::sp3rdPersonLight)),
                crate::word_as(0u32)
            )
        );
        e.set(this, PlayerCharacter::bOnElevator, true);

        // The player's process: a 0x46C-byte object built here, told about the
        // process it replaces (virtual +4), registered with the process lists
        // before and after the swap, while the old one is destroyed.
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x46cu32))
        )
        .into_ret()
        .u32();
        let process = if block != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_7510,
                crate::ai::high_process::high_process_high_process(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        let old_process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        e.vcall(process, 4, &args![old_process]);
        let key = typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0096_d470,
            crate::ai::process_lists::remove_reference(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(this),
                crate::word_as(key)
            )
        );
        let old_process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        if old_process != 0 {
            e.vcall(old_process, 0, &args![1u32]);
        }
        e.mem.set_u32(at(this, ACTOR_CURRENT_PROCESS), process);
        let key = typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0096_d470,
            crate::ai::process_lists::remove_reference(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(this),
                crate::word_as(key)
            )
        );

        let caster_base: Ptr<MagicCasterBase> = Ptr::new(t + MAGIC_CASTER_BASE);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_9800,
            crate::ai::records::set_magic_caster_base_p_current_spell(
                e,
                crate::word_as(caster_base),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0093_9840,
            crate::ai::records::set_magic_caster_base_p_desired_target(
                e,
                crate::word_as(caster_base),
                crate::word_as(0u32)
            )
        );

        let effects = new_list(e);
        e.set(this, PlayerCharacter::pActiveEffectList, Ptr::new(effects));

        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_0c70,
            crate::ai::mobile_object_updates::mobile_object_init_havok(e, crate::word_as(this))
        );
        let camera_owner: Ptr = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        )
        .into_ret()
        .ptr();
        if !camera_owner.is_null() {
            typed_call!(
                crate::ai::FAMILY,
                0x0093_9860,
                crate::ai::fields::playercharacter_write_u32_at_604(
                    e,
                    crate::word_as(camera_owner),
                    crate::word_as(0x3e8u32)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(1u32))
            );
            let index = 9u32;
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_d770,
                crate::havok::character_controller::fn_00c6d770(
                    e,
                    crate::word_as(camera_owner),
                    crate::word_as(index)
                )
            );
            e.with_stack(4, |e, out| {
                e.call(0x0070_c440, &args![camera_owner, out]);
            });
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
            )
            .into_ret()
            .u32();
            let caster = if block != 0 {
                let setting = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, crate::word_as(0x011e_0934u32))
                )
                .into_ret()
                .u32();
                let value = e.mem.f32(setting);
                typed_call!(
                    crate::havok::FAMILY,
                    0x0062_0850,
                    crate::havok::camera_caster::camera_caster_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(value),
                        crate::word_as(index)
                    )
                )
                .addr()
            } else {
                0
            };
            e.set(this, PlayerCharacter::pCameraCaster, Ptr::new(caster));
        } else {
            e.set(this, PlayerCharacter::pCameraCaster, Ptr::NULL);
        }
        e.set(this, PlayerCharacter::b3rdPersonSaved, false);
        e.set(this, PlayerCharacter::bsave3rdPerson, false);
        e.set(this, PlayerCharacter::b3rdPerson, false);
        e.set(this, PlayerCharacter::bActually3rdPerson, false);
        e.set(this, PlayerCharacter::bWant3rdPerson, false);
        e.set(this, PlayerCharacter::bTemp3rdPerson, false);
        e.set(this, PlayerCharacter::bTemp3rdPersonSwitchBack, false);
        e.set(this, PlayerCharacter::bTemp1stPerson, false);
        e.set(this, PlayerCharacter::bTemp1stPersonSwitchBack, false);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(0x011e_0b4cu32))
        )
        .into_ret()
        .u32();
        let always_run = e.mem.u8(setting);
        e.set(this, PlayerCharacter::bAlwaysRun, always_run != 0);
        e.set(this, PlayerCharacter::bAutoMove, false);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x0120_3150u32))
        )
        .into_ret()
        .u32();
        let value = e.mem.f32(setting);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0610,
            crate::ai::lifecycle::playercharacter_update_f_fov(
                e,
                crate::word_as(this),
                crate::word_as(value)
            )
        );
        e.set(this, PlayerCharacter::p1stPersonBipedAnim, Ptr::NULL);
        e.set(this, PlayerCharacter::p1stPersonAnimation, Ptr::NULL);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member(this, PlayerCharacter::sp1stPerson3D)),
                crate::word_as(0u32)
            )
        );
        let eye_height = e.global::<f32>(EYE_HEIGHT_DEFAULT);
        e.set(this, PlayerCharacter::fEyeHeight, eye_height);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member(this, PlayerCharacter::spInventoryPC)),
                crate::word_as(0u32)
            )
        );
        e.set(this, PlayerCharacter::pInventoryAnimation, Ptr::NULL);
        e.set(this, PlayerCharacter::pInventoryAnimation, Ptr::NULL);
        set_zero_vector_global(e);
        e.set_global(0x011e_0768, 0.0f32);
        e.set_global(0x011e_07c3, 0u8);
        e.set(this, PlayerCharacter::bGreetingPlayer, false);
        e.set(this, PlayerCharacter::ucControlsDisabled, 0);
        e.set(this, PlayerCharacter::pClosestConversation, Ptr::NULL);
        e.set(this, PlayerCharacter::bBlockActivate, false);
        let timer = e.global::<f32>(BLOCK_ACTIVATE_TIMER_RESET);
        e.set(this, PlayerCharacter::fBlockActivateTimer, timer);
        e.set(this, PlayerCharacter::ihourstosleep, 0);
        e.set(this, PlayerCharacter::fSitHeadingDelta, 0.0);
        e.set(this, PlayerCharacter::cMurder, 0);
        e.set(this, PlayerCharacter::bBeenAttacked, false);
        e.set(this, PlayerCharacter::pSelectedSpell, Ptr::NULL);
        e.set(this, PlayerCharacter::pSelectedScroll, Ptr::NULL);
        e.set(this, PlayerCharacter::pPlayerMapMarker, Ptr::NULL);
        e.set(this, PlayerCharacter::pActiveQuest, Ptr::NULL);

        let eat_drink = new_list(e);
        e.set(this, PlayerCharacter::EatDrinkItems, Ptr::new(eat_drink));
        e.set(this, PlayerCharacter::QueuedWornEnchantments, Ptr::NULL);
        e.set(this, PlayerCharacter::iNumberTraining, 0);
        typed_call!(
            crate::forms::FAMILY,
            0x0051_9020,
            crate::forms::fields::write_u32_at_688(e, crate::word_as(this), crate::word_as(0u32))
        );
        e.set(this, PlayerCharacter::bIsSleeping, false);
        e.set(this, PlayerCharacter::pPendingPoison, Ptr::NULL);
        e.set(this, PlayerCharacter::bTelekinesisSelected, false);
        e.set(this, PlayerCharacter::pOccupiedRegion, Ptr::NULL);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member(this, PlayerCharacter::spGrabSpring)),
                crate::word_as(0u32)
            )
        );
        e.set(this, PlayerCharacter::pGrabbedObject, Ptr::NULL);
        e.set(this, PlayerCharacter::eGrabType, 0);
        e.set(this, PlayerCharacter::fGrabObjectWeight, 0.0);
        e.set(this, PlayerCharacter::fGrabDistance, 0.0);
        e.set(this, PlayerCharacter::pInitialStateBuffer, Ptr::NULL);
        e.set(this, PlayerCharacter::iTotalPlayingTime, 0);
        typed_call!(
            crate::save::FAMILY,
            0x0085_1d10,
            crate::save::manager::fn_00851d10(e, crate::word_as(this))
        );
        for i in 0..5 {
            e.mem
                .set_u32(member(this, PlayerCharacter::pCrimeCounts) + 4 * i, 0);
        }
        let seed = typed_call!(
            crate::forms::FAMILY,
            0x0061_b9d0,
            crate::forms::unplaced_a_006::time64_wrapper(e, crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        e.set(this, PlayerCharacter::iCharacterSeed, seed);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_a5f0,
            crate::ai::operations::playercharacter_update_b_ai_controlled_to_pos(
                e,
                crate::word_as(this),
                crate::word_as(0u8)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0093_a6f0,
            crate::ai::operations::playercharacter_update_b_ai_controlled_from_pos(
                e,
                crate::word_as(this),
                crate::word_as(0u8)
            )
        );
        e.set(this, PlayerCharacter::bInBorderContainedCell, false);
        e.set(this, PlayerCharacter::bReturnToLastKnownGoodPosition, false);
        set_zero_vector(e, member(this, PlayerCharacter::LastKnownGoodPosition));
        e.set(this, PlayerCharacter::pLastKnownGoodLocation, Ptr::NULL);
        e.set(this, PlayerCharacter::pLastKnownMusicType, Ptr::NULL);
        e.set(this, PlayerCharacter::pBorderRegions, Ptr::NULL);

        let casino = new_list(e);
        e.set(this, PlayerCharacter::pListofCasinoData, Ptr::new(casino));
        let inactive = new_list(e);
        e.set(
            this,
            PlayerCharacter::pInactiveListofCaravanCards,
            Ptr::new(inactive),
        );
        let active = new_list(e);
        e.set(
            this,
            PlayerCharacter::pActiveListofCaravanCards,
            Ptr::new(active),
        );
        e.set(this, PlayerCharacter::iCaravanCapWinnings, 0);
        e.set(this, PlayerCharacter::iCaravanCapLosses, 0);
        e.set(this, PlayerCharacter::iCaravanWinnings, 0);
        e.set(this, PlayerCharacter::iCaravanLosses, 0);
        e.set(this, PlayerCharacter::iCaravanLargestWinning, 0);
        e.set(this, PlayerCharacter::iCasinoCheatLevel, 0);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_9e90,
            crate::ai::playercharacter_p4::player_character_set_hardcore(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        e.set(this, PlayerCharacter::bAlwaysHardcore, true);
        let setting = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(0x011e_0940u32))
        )
        .into_ret()
        .u32();
        let difficulty = e.mem.u32(setting);
        e.set(this, PlayerCharacter::eDifficultyLevel, difficulty);
        let setting = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(0x011e_087cu32))
        )
        .into_ret()
        .u32();
        let kill_camera = e.mem.u32(setting);
        e.set(this, PlayerCharacter::eKillCameraSetting, kill_camera);
        e.set(this, PlayerCharacter::pInventoryWeaponEffect, Ptr::NULL);
        e.set(this, PlayerCharacter::bBeingChased, false);
        e.set(this, PlayerCharacter::bIsYoung, false);
        e.set(this, PlayerCharacter::bIsToddler, false);
        e.set(this, PlayerCharacter::bCanUsePowerArmor, false);
        e.set(this, PlayerCharacter::iCombatPersue, 0);
        e.set(this, PlayerCharacter::pMapWorld, Ptr::NULL);
        e.set(this, PlayerCharacter::fUFOCameraHeading, 0.0);
        e.set(this, PlayerCharacter::fUFOCameraPitch, 0.0);
        set_zero_vector(e, member(this, PlayerCharacter::UFOCameraPos));
        e.set(this, PlayerCharacter::bShowQuestItemsInInventory, true);
        e.set(this, PlayerCharacter::iSelectedSpellCastSoundID, 0);

        // The selected-spell sound and the six failure sounds are replaced by
        // freshly constructed (empty) handles.
        e.with_stack(0xc, |e, handle| {
            let fresh = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_a250,
                crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(member(this, PlayerCharacter::SelectedSpellCastSound)),
                    crate::word_as(fresh)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        });
        for i in 0..6u32 {
            e.with_stack(0xc, |e, handle| {
                let fresh = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a250,
                    crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(member(this, PlayerCharacter::MagicFailureSounds) + i * 0xc),
                        crate::word_as(fresh)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
        }
        e.set(this, PlayerCharacter::pLastExtDoorActivated, Ptr::NULL);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(
                e,
                crate::word_as(member(this, PlayerCharacter::DroppedRefList))
            )
        );
        e.call(0x0096_27f0, &args![this]);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d780,
            crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                e,
                crate::word_as(0x011c_d8f0u32),
                crate::word_as(0.0f32)
            )
        );
        e.set(this, PlayerCharacter::fDropAngleMod, 0.0);
        e.set(this, PlayerCharacter::fLastDropAngleMod, 0.0);
        let flags = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) | 0x400;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_3550,
            crate::cell_refs::extra_list::set_next(e, crate::word_as(this), crate::word_as(flags))
        );
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x0120_315cu32))
        )
        .into_ret()
        .u32();
        let value = e.mem.f32(setting);
        e.set(this, PlayerCharacter::fWorldFOV, value);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011c_da58u32))
        )
        .into_ret()
        .u32();
        let value = e.mem.f32(setting);
        e.set(this, PlayerCharacter::f3rdPersonFOV, value);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x0120_3168u32))
        )
        .into_ret()
        .u32();
        let value = e.mem.f32(setting);
        e.set(this, PlayerCharacter::f1stPersonFOV, value);
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        e.vcall(process, 0x6e0, &args![0u32]);
        e.call(0x0096_4190, &args![this]);
        e.set(this, PlayerCharacter::fProjectileReleaseTimer, 0.0);
        e.set(this, PlayerCharacter::iNumberofStealWarnings, 0);
        let timer = e.global::<f32>(TIMER_RESET);
        e.set(this, PlayerCharacter::fStealWarningTimer, timer);
        e.set(this, PlayerCharacter::iNumberofPickpocketWarnings, 0);
        e.set(this, PlayerCharacter::fPickPocketWarningTimer, timer);
        e.set(this, PlayerCharacter::pListofPercievedActors, Ptr::NULL);
        e.set(this, PlayerCharacter::bMenuModeButtonClicked, false);
        menu_mode_byte_seam(e, this);
        e.set(this, PlayerCharacter::fMenuModeButtonTimer, 0.0);
        e.set(this, PlayerCharacter::fAmmoSwapButtonTimer, 0.0);
        e.set(this, PlayerCharacter::pIronsightsDOFInstance, Ptr::NULL);
        e.set(this, PlayerCharacter::pVatsDOFInstance, Ptr::NULL);
        e.set(this, PlayerCharacter::pVatsDRBInstance, Ptr::NULL);
        set_zero_vector(
            e,
            member(this, PlayerCharacter::kCamera3rdPersonShoulderOffset),
        );
        e.set(this, PlayerCharacter::bSpeaking, false);
        e.set(this, PlayerCharacter::pQueuedTargetLoc, Ptr::NULL);
        e.set(this, PlayerCharacter::pQueuedWeaponAttach, Ptr::NULL);
        e.set(this, PlayerCharacter::pCombatGroup, Ptr::NULL);
        e.set(this, PlayerCharacter::iTeammateCount, 0);
        e.set(this, PlayerCharacter::bPlayerInCombat, false);
        e.set(this, PlayerCharacter::bAllCombatTargetsSearching, false);
        e.set(this, PlayerCharacter::fCombatTimer, 0.0);
        e.set(this, PlayerCharacter::fYieldTimer, 0.0);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member(this, PlayerCharacter::spCameraRigidBody)),
                crate::word_as(0u32)
            )
        );
        let value = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a90,
            crate::cell_refs::fields::tesobjectcell_read_owner_excluded_form(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7dd0,
            crate::cell_refs::refr_ownership::set_encounter_zone(
                e,
                crate::word_as(this),
                crate::word_as(value)
            )
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_add0,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_df2(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );

        // Two 0x1A0-byte objects, held by globals.
        for global in [0x011e_0774u32, 0x011e_0760] {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x1a0u32))
            )
            .into_ret()
            .u32();
            let object = if block != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0093_9880,
                    crate::ai::lifecycle::playercharacter_construct(
                        e,
                        crate::word_as(Ptr::<()>::new(block))
                    )
                )
                .addr()
            } else {
                0
            };
            e.set_global(global, object);
        }

        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(member(this, PlayerCharacter::pWobbleNodes)),
                crate::word_as(0u32),
                crate::word_as(0x60u32)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0096_9110,
            crate::ai::playercharacter_p4::player_character_reset_rock_it_ammo_weight(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        e.set(this, PlayerCharacter::pAIConversationRunning, Ptr::NULL);
        e.set(this, PlayerCharacter::bHostileDetection, false);
        e.set(this, PlayerCharacter::iSandmanDetection, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member(this, PlayerCharacter::spTargeted3D)),
                crate::word_as(0u32)
            )
        );
        e.set(this, PlayerCharacter::bTarget3DDistant, false);
        e.set(this, PlayerCharacter::bNightVisionOn, false);
        e.set(this, PlayerCharacter::bTurboISM, false);
        e.set(this, PlayerCharacter::pReputationUpdate, Ptr::NULL);
        e.set(this, PlayerCharacter::fTimeInSlowMoCam, 0.0);
        e.set(this, PlayerCharacter::fKillCamCooldown, 0.0);
        e.set(this, PlayerCharacter::bIgnoresGTM, false);
        e.mem.set_u32(at(this, ACTOR_CONTINUOUS_BEAM_PERSISTANT), 0);
        e.set(this, PlayerCharacter::bIsAcousticSpaceTransition, false);
        let hello = e.global::<f32>(TIMER_RESET);
        e.set(this, PlayerCharacter::fLastHelloTime, hello);
        for i in 0..3u32 {
            let entry = member(this, PlayerCharacter::PlayerAchievements) + i * 0xc;
            e.mem.set_u8(entry, 0);
            e.mem.set_u32(entry + 4, 0);
            let flags = e.mem.i8(ACHIEVEMENT_TABLE + i * 0x28) as i32;
            e.mem.set_u8(entry + 8, (!(flags & 2) != 0) as u8);
        }
        e.set(this, PlayerCharacter::pClosestAudioMarkerInfo, Ptr::NULL);
        e.set(this, PlayerCharacter::fCounterAttackTimer, 0.0);
        e.set(this, PlayerCharacter::bCounterAttackCamera, false);
        e.set(this, PlayerCharacter::bHasCateyeActive, false);
        e.set(this, PlayerCharacter::bHasSpotterActive, false);
        e.set(this, PlayerCharacter::fCheckForItems, 0.0);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_bbf0,
            crate::ai::actor_p6::set_sighting_node(e, crate::word_as(this), crate::word_as(0u32))
        );
        for _ in 0..8 {
            e.with_stack(4, |e, null| {
                typed_call!(
                    crate::ai::FAMILY,
                    0x007c_b2e0,
                    crate::ai::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(member(this, PlayerCharacter::HotKeyLastAmmo)),
                        crate::word_as(null)
                    )
                );
            });
        }
        e.set(this, PlayerCharacter::pcOnlyWord, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
    this
}

/// How the destructor releases each item of one of the player's heap lists.
#[derive(Clone, Copy)]
enum ItemRelease {
    /// `operator delete` on the item (the loop stops at a null item).
    Delete,
    /// The item's scalar deleting destructor (virtual `+0`, argument 1),
    /// skipped for a null item.
    VirtualDestructor,
    /// The item's virtual `+0x10` with argument 1; the loop stops at a null
    /// item.
    VirtualSlot10,
}

/// Releases the items of one of the player's heap lists (see
/// [`ItemRelease`]): takes the head node's item, releases it and removes the
/// head node (`0063f7b0`) until the list is gone or finished, then deletes the
/// list object (`004702f0`). `check_empty_first` skips the whole step when
/// `008256d0` says the list is empty; `check_empty_each_pass` ends the loop
/// when it says so.
fn destroy_heap_list(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    slot: Field<PlayerCharacter, Ptr>,
    release: ItemRelease,
    check_empty_each_pass: bool,
    check_empty_first: bool,
) {
    if e.get(this, slot).is_null() {
        return;
    }
    if check_empty_first {
        let list = e.get(this, slot);
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            return;
        }
    }
    loop {
        let list = e.get(this, slot);
        if list.is_null() {
            break;
        }
        if check_empty_each_pass
            && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
        {
            break;
        }
        let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let item = e.mem.u32(node);
        match release {
            ItemRelease::Delete => {
                if item == 0 {
                    break;
                }
                let list = e.get(this, slot);
                let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                let item = e.mem.u32(node);
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(item))
                );
            }
            ItemRelease::VirtualDestructor => {
                if item != 0 {
                    e.vcall(item, 0, &args![1u32]);
                }
            }
            ItemRelease::VirtualSlot10 => {
                if item == 0 {
                    break;
                }
                let list = e.get(this, slot);
                let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                let item = e.mem.u32(node);
                if item != 0 {
                    e.vcall(item, 0x10, &args![1u32]);
                }
            }
        }
        let list = e.get(this, slot);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    let list = e.get(this, slot);
    if !list.is_null() {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32))
        );
    }
}

/// Frees the item of every node of the embedded list at `list` with
/// `operator delete`, walking with `00726070`.
fn free_embedded_list_items(e: &mut Engine, list: u32) {
    let mut node = list;
    while node != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_address);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 009398d0
/// The body of `PlayerCharacter::~PlayerCharacter` (Xbox PDB name of the
/// function the engine map does not name): resets the six vtables to this
/// class's, releases the player's process, the camera caster, every heap list
/// and its items, the sounds, the per-perk lists and the two 0x1A0-byte
/// objects the constructor created, destroys the embedded members in reverse
/// order and runs the `Actor` base destructor (`008d2060`). The compiler's
/// exception-unwinding state writes are not translated.
pub fn fn_009398d0(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let t = this.addr();
    e.mem.set_u32(t, 0x0108_aa3c);
    e.mem.set_u32(t + 0x18, 0x0108_aa30);
    e.mem.set_u32(t + 0x88, 0x0108_a9dc);
    e.mem.set_u32(t + 0x94, 0x0108_a9a4);
    e.mem.set_u32(t + 0xa4, 0x0108_a974);
    e.mem.set_u32(t + 0xa8, 0x0108_a92c);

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
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(t + 0x768))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_68d0,
        crate::ai::gunwobble::fn_008d68d0(e)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_1920,
        crate::ai::methods::camerashake_initialize_globals(e)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0c20,
        crate::ai::player_character_p2::player_character_clone_inventory_3d(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );

    // The process.
    let process = e.mem.u32(t + ACTOR_CURRENT_PROCESS);
    if process != 0 {
        e.vcall(process, 0, &args![1u32]);
    }
    e.mem.set_u32(t + ACTOR_CURRENT_PROCESS, 0);

    // Lists of the eat/drink items and queued worn enchantments.
    for slot in [
        PlayerCharacter::EatDrinkItems,
        PlayerCharacter::QueuedWornEnchantments,
    ] {
        let list = e.get(this, slot);
        if !list.is_null() {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
            let list = e.get(this, slot);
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
        }
    }

    // The camera caster.
    let caster = e.get(this, PlayerCharacter::pCameraCaster);
    if !caster.is_null() {
        typed_call!(
            crate::ai::FAMILY,
            0x0093_a5a0,
            crate::ai::methods::camera_caster_vector_deleting_destructor(
                e,
                crate::word_as(caster),
                crate::word_as(1u32)
            )
        );
    }

    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(member(this, PlayerCharacter::spGrabSpring)),
            crate::word_as(0u32)
        )
    );
    let selected_spell = e.get(this, PlayerCharacter::pSelectedSpell);
    if !selected_spell.is_null() {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_b800,
            crate::magic::effect_updates::magic_item_unload(
                e,
                crate::word_as(selected_spell),
                crate::word_as(1u32)
            )
        );
    }

    destroy_heap_list(
        e,
        this,
        PlayerCharacter::pActiveEffectList,
        ItemRelease::VirtualDestructor,
        true,
        false,
    );
    destroy_heap_list(
        e,
        this,
        PlayerCharacter::pListofActions,
        ItemRelease::Delete,
        false,
        false,
    );
    destroy_heap_list(
        e,
        this,
        PlayerCharacter::pListofCasinoData,
        ItemRelease::Delete,
        false,
        true,
    );
    destroy_heap_list(
        e,
        this,
        PlayerCharacter::pInactiveListofCaravanCards,
        ItemRelease::VirtualSlot10,
        false,
        true,
    );
    destroy_heap_list(
        e,
        this,
        PlayerCharacter::pActiveListofCaravanCards,
        ItemRelease::VirtualSlot10,
        false,
        true,
    );

    typed_call!(
        crate::ai::FAMILY,
        0x008b_3180,
        crate::ai::actor_pathing::destroy_mover(e, crate::word_as(this))
    );
    for field in [
        PlayerCharacter::listTopics,
        PlayerCharacter::listQuestLog,
        PlayerCharacter::listQuestTargets,
        PlayerCharacter::listObjectives,
    ] {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(member(this, field)))
        );
    }
    e.call(0x0096_7290, &args![this]);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_90a0,
        crate::ai::playercharacter_p4::player_character_clear_rock_it_ammo(e, crate::word_as(this))
    );

    let weapon_effect = e.get(this, PlayerCharacter::pInventoryWeaponEffect);
    if !weapon_effect.is_null() {
        e.vcall(weapon_effect.addr(), 0, &args![1u32]);
    }

    typed_call!(
        crate::ai::FAMILY,
        0x0094_eb40,
        crate::ai::components::playercharacter_set3_d(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let initial_state = e.get(this, PlayerCharacter::pInitialStateBuffer);
    if !initial_state.is_null() {
        let object = e.global::<u32>(0x011d_e45c);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_8700,
            crate::forms::components::tessaveloadgame_clear(
                e,
                crate::word_as(object),
                crate::word_as(initial_state)
            )
        );
    }
    let border_regions = e.get(this, PlayerCharacter::pBorderRegions);
    if !border_regions.is_null() {
        e.call(0x005e_03d0, &args![border_regions]);
        let border_regions = e.get(this, PlayerCharacter::pBorderRegions);
        if !border_regions.is_null() {
            e.vcall(border_regions.addr(), 0, &args![1u32]);
        }
        e.set(this, PlayerCharacter::pBorderRegions, Ptr::NULL);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0096_1f90,
        crate::ai::process_tasks::player_character_reset_magic_cast_sound(e, crate::word_as(this))
    );

    // Stop and clear the six failure sounds.
    for i in 0..6u32 {
        let handle = member(this, PlayerCharacter::MagicFailureSounds) + i * 0xc;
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
                0x00ad_88f0,
                crate::bs_audio::handle::stop(e, crate::word_as(handle))
            );
            e.with_stack(0xc, |e, empty| {
                let fresh = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a250,
                    crate::extra_data::access::sound_handle_init(e, crate::word_as(empty))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(handle),
                        crate::word_as(fresh)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(empty))
                );
            });
        }
    }

    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(member(this, PlayerCharacter::DroppedRefList))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_2490,
        crate::ai::process_tasks::playercharacter_invoke_smart_pointer_assign(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_2490,
        crate::ai::process_tasks::playercharacter_invoke_smart_pointer_assign(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_5fc0,
        crate::interface::interface_ranges::fn_00705fc0(
            e,
            crate::word_as(0x011e_0aa8u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00e9_8e20,
        crate::collision::pick_results::pick_objects(
            e,
            crate::word_as(0x011e_0aa8u32),
            crate::word_as(ZERO_VECTOR),
            crate::word_as(ZERO_VECTOR),
            crate::word_as(0u32)
        )
    );

    // The perk lists.
    free_embedded_list_items(e, member(this, PlayerCharacter::Perks));
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(member(this, PlayerCharacter::Perks))
        )
    );
    for i in 0..0x4au32 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(
                e,
                crate::word_as(member(this, PlayerCharacter::PerkEntryLists) + i * 8)
            )
        );
    }
    free_embedded_list_items(e, member(this, PlayerCharacter::CompanionPerks));
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(member(this, PlayerCharacter::CompanionPerks))
        )
    );
    for i in 0..0x4au32 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(
                e,
                crate::word_as(member(this, PlayerCharacter::CompanionPerkEntryLists) + i * 8)
            )
        );
    }

    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(member(this, PlayerCharacter::listNotes))
        )
    );
    e.call(0x0096_55a0, &args![this]);
    e.call(0x0096_55e0, &args![this]);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_2f90,
        crate::ai::methods::player_character_remove_player_map_marker(e, crate::word_as(this))
    );
    let object = e.global::<u32>(0x011e_0774);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(object))
    );
    let object = e.global::<u32>(0x011e_0760);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(object))
    );

    // Members, in reverse order of construction.
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a5f0,
        crate::ai::playercharacter_p4::fn_0096a5f0(
            e,
            crate::word_as(member(this, PlayerCharacter::HotKeyLastAmmo))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a5a0,
        crate::ai::playercharacter_p4::fn_0096a5a0(
            e,
            crate::word_as(member(this, PlayerCharacter::RockItLauncherAmmoList))
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(
            e,
            crate::word_as(member(this, PlayerCharacter::spCameraRigidBody))
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(
            e,
            crate::word_as(member(this, PlayerCharacter::spTargeted3D))
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(member(this, PlayerCharacter::CompanionPerkEntryLists)),
            crate::word_as(8u32),
            crate::word_as(0x4au32),
            crate::word_as(LIST_DESTRUCT)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(member(this, PlayerCharacter::CompanionPerks))
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(member(this, PlayerCharacter::PerkEntryLists)),
            crate::word_as(8u32),
            crate::word_as(0x4au32),
            crate::word_as(LIST_DESTRUCT)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(member(this, PlayerCharacter::Perks))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_4380,
        crate::ai::run_008d40e0::forward(
            e,
            crate::word_as(member(this, PlayerCharacter::CharacterProgressionInfo))
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(
            e,
            crate::word_as(member(this, PlayerCharacter::sp3rdPersonLight))
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(
            e,
            crate::word_as(member(this, PlayerCharacter::sp1stPersonLight))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a4b0,
        crate::ai::playercharacter_p4::fn_0096a4b0(
            e,
            crate::word_as(member(this, PlayerCharacter::RandomDoorSpaceMap))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(member(this, PlayerCharacter::DroppedRefList))
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(member(this, PlayerCharacter::MagicFailureSounds)),
            crate::word_as(0xcu32),
            crate::word_as(6u32),
            crate::word_as(SOUND_HANDLE_DESTRUCT)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(
            e,
            crate::word_as(member(this, PlayerCharacter::SelectedSpellCastSound))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(member(this, PlayerCharacter::AudioMarkerList))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(member(this, PlayerCharacter::MapMarkerList))
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(
            e,
            crate::word_as(member(this, PlayerCharacter::StatusSoundHandle))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(member(this, PlayerCharacter::CurrentRegionSoundList))
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004f_64b0,
        crate::forms::region::destruct_region_list(
            e,
            crate::word_as(member(this, PlayerCharacter::m_AllOccupiedRegions))
        )
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_4930,
        crate::pathing::teleport::teleport_path_dtor(
            e,
            crate::word_as(member(this, PlayerCharacter::PlayerMarkerPath))
        )
    );
    for field in [
        PlayerCharacter::listQuestTargets,
        PlayerCharacter::listObjectives,
        PlayerCharacter::listQuestLog,
        PlayerCharacter::listTopics,
    ] {
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(member(this, field)))
        );
    }
    for field in [
        PlayerCharacter::spInventoryPC,
        PlayerCharacter::sp1stPerson3D,
        PlayerCharacter::spGrabSpring,
    ] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(member(this, field)))
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(member(this, PlayerCharacter::pListOfTeammates))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(member(this, PlayerCharacter::listNotes))
        )
    );

    typed_call!(
        crate::ai::FAMILY,
        0x008d_2060,
        crate::ai::character::destructor(e, crate::word_as(this))
    );
}

/// The address `offset` bytes into the player.
fn at(this: Ptr<PlayerCharacter>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// Copies the zero vector into the three words at `011e0808`.
fn set_zero_vector_global(e: &mut Engine) {
    set_zero_vector(e, 0x011e_0808);
}

/// The address of sample `index` of a [`TimedCurve`].
fn curve_sample(this: Ptr<TimedCurve>, index: u32) -> u32 {
    this.addr().wrapping_add(index.wrapping_mul(4))
}

// Typed from 00946020
/// Starts a [`TimedCurve`]: fills the 100-entry table with an eased ramp
/// (two mirrored halves of 50: `ramp / 99` and `(99 - ramp) / 99`, the ramp
/// advancing by a step that itself grows each time, constants `0102d934` and
/// `01018144`), remaps every entry through `004b3ab0` from `[0, 1]` to
/// `from..to`, and stores the endpoints and the duration (the time left
/// starts at the duration). Always returns true: a test the compiler folded
/// makes the failure path unreachable.
pub fn timed_curve_start(
    e: &mut Engine,
    this: Ptr<TimedCurve>,
    from: f32,
    to: f32,
    duration: f32,
) -> bool {
    let mut ramp = 0.0f32;
    let mut step = e.global::<f32>(0x0102_d934);
    let growth = e.global::<f32>(0x0101_8144);
    let scale = e.global::<f64>(0x0107_5d30);
    for i in 0..0x32u32 {
        e.mem.set_f32(
            curve_sample(this, i),
            (x87_step(ramp as f64) / scale).single(),
        );
        e.mem.set_f32(
            curve_sample(this, 99 - i),
            ((x87_step(scale) - ramp as f64) / scale).single(),
        );
        ramp = (ramp as f64 + step as f64) as f32;
        step = (step as f64 + growth as f64) as f32;
    }
    for i in 0..100u32 {
        let sample = e.mem.f32(curve_sample(this, i));
        let mapped = typed_call!(
            crate::scene::FAMILY,
            0x004b_3ab0,
            crate::scene::maths::lerp(
                e,
                crate::word_as(from),
                crate::word_as(to),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32),
                crate::word_as(sample)
            )
        )
        .into_ret()
        .f32();
        e.mem.set_f32(curve_sample(this, i), mapped);
    }
    e.set(this, TimedCurve::from, from);
    e.set(this, TimedCurve::to, to);
    e.set(this, TimedCurve::duration, duration);
    e.set(this, TimedCurve::remaining, duration);
    true
}

// Typed from 009462c0
/// `PlayerCharacter::AmmoSwapHelper` (Xbox PDB): cycles the equipped weapon's
/// ammunition to the next type the player carries. `pCurrentProcess`
/// (`+0x68`) slot `0x148` gives the equipped item change, `0044ddc0` turns
/// it into the weapon; the weapon's ammo list (`+0xA4`) is walked from
/// `00500940(00474a40(..))`, wrapping to the start, past the current ammo
/// (`00525980`) until an entry the player has a stack of is found (the
/// player's `00576260` and the stack count `00726070` > 0). With
/// `keep_current` set and the current ammo still in stock nothing changes.
/// The found ammo replaces the equipped item (slot `0x168`; its hotkey,
/// `004bd7a0`, is carried over with `004bfb70`), and the player's slot
/// `0x3EC` is called with the weapon, the draw state (2 when `draw` is set and
/// the weapon is drawn, `008a16d0`) and whether `004bda70` (the mod effect
/// check) holds.
///
/// The compiler's exception-unwinding state writes are not translated.
pub fn player_character_ammo_swap_helper(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    draw: bool,
    keep_current: bool,
) {
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    if process == 0 {
        return;
    }
    let first_entry = e.vcall(process, 0x148, &args![]).u32();
    if first_entry == 0 {
        return;
    }
    // Seam (JIP LN NVSE's InitRockItLauncher, `RILAmmoFixHook` jumped to from `0x946310` in place
    // of the second slot `0x148` call): words: the entry the first call gave; an answer is the
    // entry used (0 for JIP's Rock-It Launcher: no ammo swap). Asked only while JIP is installed.
    let jip_entry = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0094_6310, &[first_entry])
    } else {
        None
    };
    let equipped = match jip_entry {
        Some(entry) => entry,
        None => e.vcall(process, 0x148, &args![]).u32(),
    };
    let weapon = if equipped != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, equipped))
    } else {
        0
    };
    if weapon == 0 {
        return;
    }
    let ammo_list = weapon.wrapping_add(0xa4);
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_4a40,
        crate::forms::component_queries::query_argument_2(e, crate::word_as(ammo_list))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let first = typed_call!(
        crate::forms::FAMILY,
        0x0047_4a40,
        crate::forms::component_queries::query_argument_2(e, crate::word_as(ammo_list))
    )
    .into_ret()
    .u32();
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(first))
    )
    .into_ret()
    .u32();
    let player_actor = e.global::<u32>(0x011d_ea3c);
    let mut current = e.call(0x0052_5980, &args![weapon, player_actor]).u32();
    let mut candidate = 0u32;
    let mut found = false;
    let mut seen_current = false;
    if current != 0 && node != 0 {
        let in_list = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), current);
            typed_call!(
                crate::forms::FAMILY,
                0x005f_65d0,
                crate::forms::record_values::get_offset(
                    e,
                    crate::word_as(node),
                    crate::word_as(slot)
                )
            )
            .into_ret()
            .bool()
        });
        if !in_list {
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            if process != 0 {
                e.vcall(process, 0x168, &args![0u32]);
            }
            current = 0;
        }
    }
    let mut item = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_6260,
        crate::cell_refs::components::tes_object_refr_get_inventory_item(
            e,
            crate::word_as(this),
            crate::word_as(current),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if keep_current
        && current != 0
        && item != 0
        && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
            .into_ret()
            .i32()
            > 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                crate::word_as(1u32)
            )
        );
        return;
    }
    if item != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                crate::word_as(1u32)
            )
        );
    }
    item = 0;
    loop {
        if node == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        candidate = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if current == candidate {
            if seen_current {
                break;
            }
            seen_current = true;
        } else if seen_current || current == 0 {
            item = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_6260,
                crate::cell_refs::components::tes_object_refr_get_inventory_item(
                    e,
                    crate::word_as(this),
                    crate::word_as(candidate),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if item != 0
                && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
                    .into_ret()
                    .i32()
                    > 0
            {
                found = true;
                break;
            }
        }
        let at_end = if node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            e.mem.u32(slot) == 0
        } else {
            true
        };
        if at_end {
            let first = typed_call!(
                crate::forms::FAMILY,
                0x0047_4a40,
                crate::forms::component_queries::query_argument_2(e, crate::word_as(ammo_list))
            )
            .into_ret()
            .u32();
            node = typed_call!(
                crate::scripts::FAMILY,
                0x0050_0940,
                crate::scripts::run::plus_18(e, crate::word_as(first))
            )
            .into_ret()
            .u32();
        }
    }
    if found {
        let hotkey = typed_call!(
            crate::forms::FAMILY,
            0x004b_d7a0,
            crate::forms::component_queries::item_change_get_hot_key(e, crate::word_as(equipped))
        )
        .into_ret()
        .i32();
        if hotkey >= 0 {
            let hotkey = typed_call!(
                crate::forms::FAMILY,
                0x004b_d7a0,
                crate::forms::component_queries::item_change_get_hot_key(
                    e,
                    crate::word_as(equipped)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x004b_fb70,
                crate::forms::file_records::inventorychanges_update_hot_key_table_set(
                    e,
                    crate::word_as(this),
                    crate::word_as(hotkey),
                    crate::word_as(candidate)
                )
            );
        }
        let changes = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let count = typed_call!(
            crate::dispatch::FAMILY,
            0x004c_8f30,
            crate::dispatch::refs::item_count(
                e,
                crate::word_as(changes),
                crate::word_as(candidate)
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
        let new_item = if block != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004b_c550,
                crate::forms::component_queries::item_change_item_change(
                    e,
                    crate::word_as(block),
                    crate::word_as(candidate),
                    crate::word_as(count)
                )
            )
            .addr()
        } else {
            0
        };
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        e.vcall(process, 0x168, &args![new_item]);
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        let state = e.vcall(process, 0x14c, &args![]).u32();
        typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(state),
                crate::word_as(0u32)
            )
        );
        let draw_state = if draw
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_16d0,
                crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
        {
            2u32
        } else {
            0
        };
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        let equipped_now = e.vcall(process, 0x148, &args![]).u32();
        let mod_active = e.call(0x004b_da70, &args![equipped_now, 2u32]).u8();
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        let equipped_now = e.vcall(process, 0x148, &args![]).u32();
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, equipped_now));
        e.vcall(
            this.addr(),
            0x3ec,
            &args![object, draw_state, mod_active as u32, !draw as u32],
        );
    }
    if item != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                crate::word_as(1u32)
            )
        );
    }
}

/// Deletes every item of the `BSSimpleList` at `list` with `operator delete`,
/// then clears the list (`00470470`): the shared body of the two "clear a
/// list of heap structs" functions.
fn delete_list_items(e: &mut Engine, list: u32) {
    let mut node = list;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
}

/// Clears and, when it is not null, deletes the temporary list `list` the
/// way the compiler does for a local `BSSimpleList *`.
fn release_temporary_list(e: &mut Engine, list: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32))
        );
    }
}

// Typed from 00947d10
/// Frees every `AudioMarkerList` entry (`operator delete`), clears the list
/// and resets `pClosestAudioMarkerInfo`.
pub fn fn_00947d10(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    delete_list_items(e, member(this, PlayerCharacter::AudioMarkerList));
    e.set(this, PlayerCharacter::pClosestAudioMarkerInfo, Ptr::NULL);
}

// Typed from 00947d80
/// Rebuilds `AudioMarkerList`: clears it, takes the marker references of the
/// player's world space (`005883c0(worldSpace, 1)`) or, outside any, of the
/// parent cell (`008d6f30` fills a fresh list with `0054b8c0`), wraps every
/// non-null reference in an 8-byte entry (`00948000`) and appends the entry
/// with `005ae3d0` when its second word is set, else frees it.
///
/// The compiler's exception-unwinding state writes are not translated.
pub fn fn_00947d80(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let world_space = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0094_7d10,
        crate::ai::player_character::fn_00947d10(e, crate::word_as(this))
    );
    let list = if world_space != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_83c0,
            crate::cell_refs::world_terrain::build_secondary_markers(
                e,
                crate::word_as(world_space),
                crate::word_as(1u32)
            )
        )
        .addr()
    } else {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
        )
        .into_ret()
        .u32();
        let list = if block != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if cell != 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x0054_b8c0, crate::cell_refs::reference_queries::tesobjectcell_update_reference_get_marker_data_228(e, crate::word_as(cell), crate::word_as(list)));
        }
        list
    };
    // JIP LN NVSE's G72 at `0x00947DD2` (`BuildMusicMarkerListHook`, a fix row), in the world
    // space's branch only: the seam with the world space and its list; an answer means JIP's
    // cache filled the player's list and the loop is skipped (JIP goes on at `0x947E79`, the
    // list's release). One load while the row is off.
    let jip_filled = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && world_space != 0
        && e.site(0x0094_7dd2, &[world_space, list]).is_some();
    let mut node = if jip_filled { 0 } else { list };
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let reference = e.mem.u32(slot);
        if reference != 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
            )
            .into_ret()
            .u32();
            let entry = if block != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0094_8000,
                    crate::ai::methods::playercharacter_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(reference)
                    )
                )
                .addr()
            } else {
                0
            };
            if e.mem.u32(entry.wrapping_add(4)) != 0 {
                e.with_stack(4, |e, holder| {
                    e.mem.set_u32(holder.addr(), entry);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_e3d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                            e,
                            crate::word_as(member(this, PlayerCharacter::AudioMarkerList)),
                            crate::word_as(holder)
                        )
                    );
                });
            } else {
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(entry))
                );
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    release_temporary_list(e, list);
}

// Typed from 00948030
/// Returns the address of the player's `MapMarkerList` (`+0x7C8`).
pub fn fn_00948030(_e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    member(this, PlayerCharacter::MapMarkerList)
}

// Typed from 00948050
/// `PlayerCharacter::ClearMapMarkerStructList` (Xbox PDB): frees every
/// `MapMarkerList` entry, clears the list and resets `pMapWorld`.
pub fn player_character_clear_map_marker_struct_list(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    delete_list_items(e, member(this, PlayerCharacter::MapMarkerList));
    e.set(this, PlayerCharacter::pMapWorld, Ptr::NULL);
}

// Typed from 009480c0
/// `PlayerCharacter::ResetMapMarkerStructList` (Xbox PDB): when the player's
/// world space differs from `pMapWorld`, clears the list and (for a world
/// space) refills it from the world space's map marker references
/// (`005882a0(worldSpace, 1)`): each non-null reference gets an 8-byte entry
/// {`00569060(reference)`, reference}, appended (`005ae3d0`) when its first
/// word is set, else freed. `pMapWorld` becomes the world space.
pub fn player_character_reset_map_marker_struct_list(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let world_space = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if e.get(this, PlayerCharacter::pMapWorld).addr() == world_space {
        return;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0094_8050,
        crate::ai::player_character::player_character_clear_map_marker_struct_list(
            e,
            crate::word_as(this)
        )
    );
    if world_space != 0 {
        let list = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_82a0,
            crate::cell_refs::world_terrain::build_map_marker_list(
                e,
                crate::word_as(world_space),
                crate::word_as(1u32)
            )
        )
        .addr();
        let mut node = list;
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(slot);
            if reference != 0 {
                let entry = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
                )
                .into_ret()
                .u32();
                let data = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_9060,
                    crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .u32();
                e.mem.set_u32(entry, data);
                e.mem.set_u32(entry + 4, reference);
                if e.mem.u32(entry) != 0 {
                    e.with_stack(4, |e, holder| {
                        e.mem.set_u32(holder.addr(), entry);
                        typed_call!(
                            crate::forms::FAMILY,
                            0x005a_e3d0,
                            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                                e,
                                crate::word_as(member(this, PlayerCharacter::MapMarkerList)),
                                crate::word_as(holder)
                            )
                        );
                    });
                } else {
                    typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_1030,
                        crate::draw_f::memory::operator_delete(e, crate::word_as(entry))
                    );
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        release_temporary_list(e, list);
    }
    e.set(this, PlayerCharacter::pMapWorld, Ptr::new(world_space));
}

// Typed from 009481d0
/// Re-synchronises the two player animations (`00950a60` for index 0 and 1)
/// while the process says (slots `0x1A8` and `0x454` of `pCurrentProcess`)
/// and the anim action (`008a7570`) is 5: when `0070f490(first, 4)` is 1,
/// both animations skip an update (`008eeaa0(4)`), then each animation with
/// a `00491040(4)` object gets that object's time
/// (`005f3780(0048f7f0(object, 1))` minus `00639aa0(object)`) passed to
/// `00966a00`.
pub fn fn_009481d0(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let first = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let second = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    if first == 0 || second == 0 {
        return;
    }
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    if e.vcall(process, 0x1a8, &args![]).u8() == 0 {
        return;
    }
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    if e.vcall(process, 0x454, &args![]).u8() == 0 {
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_7570,
        crate::ai::actor_steps::anim_action(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 5
    {
        return;
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_f490,
        crate::interface::interface_manager::fn_0070f490(
            e,
            crate::word_as(first),
            crate::word_as(4u32)
        )
    )
    .into_ret()
    .u32()
        != 1
    {
        return;
    }
    typed_call!(
        crate::animation::FAMILY,
        0x008e_eaa0,
        crate::animation::bs_group::animation_skip_update(
            e,
            crate::word_as(first),
            crate::word_as(4u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x008e_eaa0,
        crate::animation::bs_group::animation_skip_update(
            e,
            crate::word_as(second),
            crate::word_as(4u32)
        )
    );
    for animation in [first, second] {
        let object = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(4u32)
            )
        )
        .addr();
        if object != 0 {
            // 00948296: the pushed 1 is the word of `005f3780` (RET 4).
            let holder = typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(object))
            )
            .addr();
            let time = typed_call!(
                crate::animation::FAMILY,
                0x005f_3780,
                crate::animation::anim_group::time_at(
                    e,
                    crate::word_as(holder),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .f64();
            let base = typed_call!(
                crate::sky::FAMILY,
                0x0063_9aa0,
                crate::sky::precipitation::float_at_48(e, crate::word_as(object))
            )
            .into_ret()
            .f64();
            let delta = (time - base) as f32;
            e.call(0x0096_6a00, &args![animation, delta]);
        }
    }
}

// Typed from 0094c3d0
/// Reads an actor value modifier of the player: `kind` 0 selects
/// `TemporaryActorValueModifiers`, 1 `ScriptActorValueModifiers`, 2 the
/// damage modifiers (`fHealthModifier` for actor value 0x10,
/// `DamageActorValueModifiers` otherwise); any other `kind` gives 0.
pub fn fn_0094c3d0(e: &mut Engine, this: Ptr<PlayerCharacter>, kind: u32, actor_value: u32) -> f32 {
    match kind {
        0 => e.mem.f32(at(this, 0x244 + actor_value.wrapping_mul(4))),
        1 => e.mem.f32(at(this, 0x378 + actor_value.wrapping_mul(4))),
        2 => {
            if actor_value == 0x10 {
                e.get(this, PlayerCharacter::fHealthModifier)
            } else {
                e.mem.f32(at(this, 0x4b0 + actor_value.wrapping_mul(4)))
            }
        }
        _ => 0.0,
    }
}

/// Global pointer to the actor the look code of modes 1 to 3 turns the player
/// towards, and (`011a59f0`) the body part index it is aimed at.
const LOOK_TARGET_ACTOR: u32 = 0x011f_21cc;
const LOOK_TARGET_PART: u32 = 0x011a_59f0;
/// The actor the look state (below) was last built for.
const LAST_LOOK_TARGET: u32 = 0x011e_0be0;
/// Bit 0: `LOOK_CENTER` initialised; bit 1: `LOOK_LAST_HEIGHT` initialised.
const LOOK_FLAGS: u32 = 0x011e_0bdc;
/// The three floats of the aim point of the target (centre of its body parts).
const LOOK_CENTER: u32 = 0x011e_0bd0;
/// The last height (z) the camera was aimed at.
const LOOK_LAST_HEIGHT: u32 = 0x011e_0bcc;
/// Float added to the height of the aim point.
const LOOK_HEIGHT_OFFSET: u32 = 0x011e_075c;
/// Globals holding pointers to the two [`TimedCurve`] objects (heading, then
/// pitch) that smooth the look.
const HEADING_CURVE: u32 = 0x011e_0774;
const PITCH_CURVE: u32 = 0x011e_0760;
/// Byte global: set while the smoothed look is used.
const SMOOTH_LOOK_ENABLED: u32 = 0x011a_3b31;
/// Byte globals tested by the look input code (`011e07b8`: the player is in a
/// mode with a free camera, `011e07c1`: the analog input is a second stick).
const FREE_CAMERA_FLAG: u32 = 0x011e_07b8;
const SECOND_STICK_FLAG: u32 = 0x011e_07c1;
/// Floats the look input code keeps: the zoom distance (`011e0b5c`) and the
/// two accumulated angles (`011e0b60`, `011e0b58`); and the heading and pitch
/// of the player when the input was last handled (`011e076c`, `011e0764`).
const ZOOM_DISTANCE: u32 = 0x011e_0b5c;
const ACCUMULATED_YAW: u32 = 0x011e_0b60;
const ACCUMULATED_PITCH: u32 = 0x011e_0b58;
const LAST_HEADING: u32 = 0x011e_076c;
const LAST_PITCH: u32 = 0x011e_0764;
/// Float global set to a turn speed estimate while the player turns.
const TURN_SPEED: u32 = 0x011a_3b40;
/// `NiCamera::WorldPtToScreenPt`'s tolerance (a float in the exe).
const SCREEN_TOLERANCE: u32 = 0x0107_18c0;

/// The three words copied from the `NiPoint3` the node getter `0045bb80`
/// returns for `node`.
fn node_position(e: &mut Engine, node: u32) -> [u32; 3] {
    let position = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    read_words(e, position)
}

/// `NiAVObject::GetObjectByName(root, name)` of the part `part` (a body part
/// data entry): the node named by `0043b230(part)` under the 3D root of
/// `actor` (slot `0x1D0`).
fn body_part_node(e: &mut Engine, actor: u32, part: u32) -> u32 {
    let name = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(part))
    )
    .addr();
    let root = e.vcall(actor, 0x1d0, &args![]).u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(root),
            crate::word_as(name)
        )
    )
    .addr()
}

/// Projects `position` (three words in the frame) to the screen with
/// `NiCamera::WorldPtToScreenPt` (`00a6fc50`) on the camera chain
/// `006629f0(0045c670())`; the two outputs are the screen x and y.
fn project_to_screen(e: &mut Engine, position: u32, screen: u32) {
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let space = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    let tolerance = e.global::<f32>(SCREEN_TOLERANCE);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_fc50,
        crate::nimain::camera::world_pt_to_screen_pt(
            e,
            crate::word_as(space),
            crate::word_as(position),
            crate::word_as(screen),
            crate::word_as(screen + 4),
            crate::word_as(tolerance)
        )
    );
}

/// `GetAngleToProjectedPoint` (`009a8af0`) from the camera position to
/// `target`: returns the angles (x: pitch, z: heading) in the order the
/// callee writes them.
fn angles_from_camera(e: &mut Engine, target: [u32; 3]) -> [f32; 3] {
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let space = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    let position = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(space))
    )
    .into_ret()
    .u32();
    let origin = read_words(e, position);
    e.with_stack(12, |e, out| {
        typed_call!(
            crate::ai::FAMILY,
            0x009a_8af0,
            crate::ai::combat_utilities::projection::get_angle_to_projected_point_ov2(
                e,
                out,
                crate::ai::combat_utilities::PointArg(origin),
                crate::ai::combat_utilities::PointArg(target)
            )
        );
        read_floats(e, out.addr())
    })
}

/// Brings `angle` into `[-pi, pi]` by adding or subtracting `2 pi` (the
/// double constants at `0101ff40`, `0101ff48` and `0101ff58`), rounding to a
/// float at each step.
fn wrap_angle(e: &mut Engine, angle: f32) -> f32 {
    let pi = e.global::<f64>(0x0101_ff40);
    let two_pi = e.global::<f64>(0x0101_ff48);
    let minus_pi = e.global::<f64>(0x0101_ff58);
    let mut angle = angle;
    while angle as f64 > pi {
        angle = (angle as f64 - two_pi) as f32;
    }
    while (angle as f64) < minus_pi {
        angle = (angle as f64 + two_pi) as f32;
    }
    angle
}

/// Truncates like `_ftol2_sse` (`00ec62c0`).
fn truncate(e: &mut Engine, value: f64) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

/// A game setting that holds an integer (`0043d4d0`).
fn setting_int(e: &mut Engine, setting: u32) -> i32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.i32(value)
}

// Typed from 009445b0
/// The player's look handling, called with the frame time, whether the aim
/// button is down and a pointer to the 16-bit input flag word to update. The
/// mode of the `VATS` object (`0044ddc0`) selects what happens, and the
/// result is whether look input was used:
///
/// - mode 0, the free look: reads the analog look input, turns the player
///   (`0x931d30`/`0x931e50`) and handles the zoom ([`apply_look_input`]);
/// - modes 1 to 3, the VATS camera: [`follow_look_target`];
/// - mode 4, the VATS camera on an action's target:
///   [`look_at_vats_action_target`];
/// - any other mode does nothing and returns 0.
pub fn fn_009445b0(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    time_step: f32,
    aim_pressed: bool,
    flags: Ptr,
    _unused_4: u32,
) -> u8 {
    match typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) {
        0 => apply_look_input(e, this, time_step, aim_pressed, flags),
        1..=3 => {
            follow_look_target(e, this, time_step);
            0
        }
        4 => look_at_vats_action_target(e, this, flags),
        _ => 0,
    }
}

/// Mode 4 of [`fn_009445b0`]: the current VATS action (`009c71c0`) names a
/// target actor (`+0xC`) and a body part (`+0x10`, -1 for none). The aim
/// point is the part's node when the actor is an actor (slot `0x100`) with
/// body part data, else the centre of its 3D world bound, else its position
/// (slot `0x1F4`); an actor with process slot `0x1A8` set is aimed higher by
/// `572380` times a setting. `009a88e0` turns that point into angles that are
/// stored with slot `0x2C4` (heading) and `SetLooking` (pitch). Finally the
/// VATS object is updated (`009c7240`) and the input flags get the player's
/// `008846e0` bits masked with `0xCC00`. The result is always 1.
///
/// The temporary `NiPoint3` constructor calls (`006815c0`, which return
/// their argument) are omitted.
fn look_at_vats_action_target(e: &mut Engine, this: Ptr<PlayerCharacter>, flags: Ptr) -> u8 {
    let mut target = 0u32;
    let mut body_part = 0xffff_ffffu32;
    if typed_call!(
        crate::ai::FAMILY,
        0x009c_71c0,
        crate::ai::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
    )
    .into_ret()
    .u32()
        != 0
    {
        let action = typed_call!(
            crate::ai::FAMILY,
            0x009c_71c0,
            crate::ai::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
        )
        .into_ret()
        .u32();
        target = e.mem.u32(action + 0xc);
        let action = typed_call!(
            crate::ai::FAMILY,
            0x009c_71c0,
            crate::ai::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
        )
        .into_ret()
        .u32();
        body_part = e.mem.u32(action + 0x10);
    }
    if target != 0 {
        let root = e.vcall(target, 0x1d0, &args![]).u32();
        let mut aim = [0u32; 3];
        let mut found = false;
        if body_part != 0xffff_ffff && e.vcall(target, 0x100, &args![]).u8() != 0 {
            let owner = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(target))
            )
            .into_ret()
            .u32();
            let data = e.vcall(owner, 0x180, &args![]).u32();
            if data != 0 {
                let part = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_5130,
                    crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part_ov2(
                        e,
                        crate::word_as(data),
                        crate::word_as(body_part)
                    )
                )
                .into_ret()
                .u32();
                if part != 0 {
                    let node = body_part_node(e, target, part);
                    if node != 0 {
                        aim = node_position(e, node);
                        found = true;
                    }
                }
            }
        }
        if !found {
            if root != 0 {
                let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
                let centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
                aim = read_words(e, centre);
            } else {
                let position = e.vcall(target, 0x1f4, &args![]).u32();
                aim = read_words(e, position);
            }
        }
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        if e.vcall(process, 0x1a8, &args![]).u8() != 0 {
            let height = e.with_stack(12, |e, point| {
                for (i, word) in aim.iter().enumerate() {
                    e.mem.set_u32(point.addr() + 4 * i as u32, *word);
                }
                typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_2380,
                    crate::refr_3d::queries::fn_00572380(
                        e,
                        crate::word_as(this),
                        crate::word_as(point)
                    )
                )
                .into_ret()
                .f64()
            });
            let scale = setting_float(e, 0x011c_e768);
            let raised = scale as f64 * height + f32::from_bits(aim[2]) as f64;
            aim[2] = (raised as f32).to_bits();
        }
        let angles = e.with_stack(12, |e, out| {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_88e0,
                crate::ai::combat_utilities::projection::get_angle_to_projected_point(
                    e,
                    crate::word_as(out),
                    crate::word_as(this),
                    crate::ai::combat_utilities::PointArg(aim)
                )
            );
            read_floats(e, out.addr())
        });
        e.vcall(this.addr(), 0x2c4, &args![angles[2]]);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_1d90,
            crate::ai::movement::set_looking(e, crate::word_as(this), crate::word_as(angles[0]))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009c_7240,
        crate::ai::vats::fn_009c7240(e, crate::word_as(VATS_OBJECT))
    );
    let bits = typed_call!(
        crate::ai::FAMILY,
        0x0088_46e0,
        crate::ai::actor_frame::mover_flags(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    e.mem.set_u16(flags.addr(), (bits & 0xcc00) as u16);
    1
}

/// Modes 1 to 3 of [`fn_009445b0`]: smoothly turns the player to look at the
/// VATS target actor (`011f21cc`) with two [`TimedCurve`] objects (heading
/// `011e0774`, pitch `011e0760`).
///
/// First `0095de30(time_step)` runs. Without a target nothing else happens.
/// The aim point is the target's world position (3D root slot `0x1D0` through
/// `0045bb80`, or slot `0x1F4` without a 3D root). For an actor (slot
/// `0x100`) it is replaced by the average position of the target's body part
/// nodes ([`LOOK_CENTER`], rebuilt when the target changed: just the torso,
/// part 1, when it is closer than the global `011a3b60`, otherwise all 15
/// parts), and moved up by [`LOOK_HEIGHT_OFFSET`], which is set from the
/// screen positions of the parts in mode 2 with the VATS menu open, or from
/// the aimed body part or the acquire object. The angles from the camera to
/// the final point (`GetAngleToProjectedPoint_ov2`) are wrapped to within pi
/// of the player's heading and pitch; when the point changed the two curves
/// are restarted from the current heading and pitch with a duration from a
/// setting (`0x11d48dc` for mode 1; mode 2 `0x11d4588`, or `0x11d4a2c` once
/// the target was already looked at; the float `01016264` otherwise); the
/// curves are advanced by `0084d030(0x11f6394)`, and the player's heading
/// (slot `0x2C4`) and pitch (`SetLooking`) are set from them. Finally
/// `007f3bd0` is told whether both curves are over with the smooth look
/// enabled.
///
/// The temporary `NiPoint3` constructor calls (`006815c0`, which return
/// their argument) are omitted.
fn follow_look_target(e: &mut Engine, this: Ptr<PlayerCharacter>, time_step: f32) {
    let actor = e.global::<u32>(LOOK_TARGET_ACTOR);
    let part_index = e.global::<u32>(LOOK_TARGET_PART);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_de30,
        crate::ai::player_character_p3::fn_0095de30(
            e,
            crate::word_as(this),
            crate::word_as(time_step)
        )
    );
    if actor == 0 {
        return;
    }
    let heading_curve = Ptr::<TimedCurve>::new(e.global::<u32>(HEADING_CURVE));
    let pitch_curve = Ptr::<TimedCurve>::new(e.global::<u32>(PITCH_CURVE));
    let root = e.vcall(actor, 0x1d0, &args![]).u32();
    let mut changed = false;
    let mut saved_offset = 0.0f32;
    let mut same_target = true;
    if e.global::<u32>(LOOK_TARGET_ACTOR) != e.global::<u32>(LAST_LOOK_TARGET) {
        let current = e.global::<u32>(LOOK_TARGET_ACTOR);
        e.set_global(LAST_LOOK_TARGET, current);
        changed = true;
        same_target = false;
        if e.vcall(actor, 0x100, &args![]).u8() != 0 {
            e.set_global(LOOK_HEIGHT_OFFSET, 0.0f32);
            saved_offset = e.global::<f32>(LOOK_HEIGHT_OFFSET);
        } else {
            e.set_global(LOOK_HEIGHT_OFFSET, 0.0f32);
        }
    }
    let mut aim;
    if root != 0 {
        let node = e.vcall(actor, 0x1d0, &args![]).u32();
        aim = node_position(e, node);
        if e.vcall(actor, 0x100, &args![]).u8() != 0 {
            aim = aim_at_actor(e, this, actor, part_index, changed, saved_offset);
            let height = f32::from_bits(aim[2]);
            let offset = e.global::<f32>(LOOK_HEIGHT_OFFSET);
            aim[2] = ((height as f64 + offset as f64) as f32).to_bits();
        }
    } else {
        let position = e.vcall(actor, 0x1f4, &args![]).u32();
        aim = read_words(e, position);
    }
    let height = f32::from_bits(aim[2]);
    if e.global::<u32>(LOOK_FLAGS) & 2 == 0 {
        let flags = e.global::<u32>(LOOK_FLAGS);
        e.set_global(LOOK_FLAGS, flags | 2);
        e.set_global(LOOK_LAST_HEIGHT, height);
    }
    if e.global::<f32>(LOOK_LAST_HEIGHT) != height
        && e.inline_helper()
            .call(0x0094_6280, &args![heading_curve])
            .bool()
        && e.inline_helper()
            .call(0x0094_6280, &args![pitch_curve])
            .bool()
    {
        e.set_global(LOOK_LAST_HEIGHT, height);
        changed = true;
    }
    let mut angles = angles_from_camera(e, aim);
    let heading = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
    let mut heading_error = (angles[2] as f64 - heading as f64) as f32;
    let pitch = typed_call!(
        crate::ai::FAMILY,
        0x0093_1d70,
        crate::ai::movement::looking(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let mut pitch_error = (angles[0] as f64 - pitch as f64) as f32;
    heading_error = wrap_angle(e, heading_error);
    pitch_error = wrap_angle(e, pitch_error);
    let heading = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
    angles[2] = (heading as f64 + heading_error as f64) as f32;
    let pitch = typed_call!(
        crate::ai::FAMILY,
        0x0093_1d70,
        crate::ai::movement::looking(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    angles[0] = (pitch as f64 + pitch_error as f64) as f32;
    if changed {
        let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT));
        let duration = if mode == 1 {
            setting_float(e, 0x011d_48dc)
        } else if mode == 2 {
            if same_target {
                setting_float(e, 0x011d_4588)
            } else {
                setting_float(e, 0x011d_4a2c)
            }
        } else {
            e.global::<f32>(0x0101_6264)
        };
        let heading = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
        typed_call!(
            crate::ai::FAMILY,
            0x0094_6020,
            crate::ai::player_character::timed_curve_start(
                e,
                crate::word_as(heading_curve),
                crate::word_as(heading),
                crate::word_as(angles[2]),
                crate::word_as(duration)
            )
        )
        .into_ret()
        .bool();
        let pitch = typed_call!(
            crate::ai::FAMILY,
            0x0093_1d70,
            crate::ai::movement::looking(e, crate::word_as(this))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::ai::FAMILY,
            0x0094_6020,
            crate::ai::player_character::timed_curve_start(
                e,
                crate::word_as(pitch_curve),
                crate::word_as(pitch),
                crate::word_as(angles[0]),
                crate::word_as(duration)
            )
        )
        .into_ret()
        .bool();
    }
    let step = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(0x011f_6394u32))
    )
    .into_ret()
    .f32();
    e.inline_helper()
        .call(0x0094_6140, &args![heading_curve, step]);
    let step = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(0x011f_6394u32))
    )
    .into_ret()
    .f32();
    e.inline_helper()
        .call(0x0094_6140, &args![pitch_curve, step]);
    let new_heading = e
        .inline_helper()
        .call(0x0094_6190, &args![heading_curve])
        .f32();
    let new_pitch = e
        .inline_helper()
        .call(0x0094_6190, &args![pitch_curve])
        .f32();
    e.vcall(this.addr(), 0x2c4, &args![new_heading]);
    typed_call!(
        crate::ai::FAMILY,
        0x0093_1d90,
        crate::ai::movement::set_looking(e, crate::word_as(this), crate::word_as(new_pitch))
    );
    let running = e
        .inline_helper()
        .call(0x0094_6280, &args![heading_curve])
        .bool()
        && e.inline_helper()
            .call(0x0094_6280, &args![pitch_curve])
            .bool()
        && e.mem.u8(SMOOTH_LOOK_ENABLED) != 0;
    typed_call!(
        crate::interface::FAMILY,
        0x007f_3bd0,
        crate::interface::operations::vatsmenu_set_vats_menu(e, crate::word_as(running as u32))
    );
}

/// The part of [`follow_look_target`] for an actor target (slot `0x100`):
/// rebuilds the aim point [`LOOK_CENTER`] when `changed`, then returns the
/// aim point (the centre, moved by the screen-space adjustments of
/// [`LOOK_HEIGHT_OFFSET`]).
fn aim_at_actor(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    actor: u32,
    part_index: u32,
    changed: bool,
    saved_offset: f32,
) -> [u32; 3] {
    if e.global::<u32>(LOOK_FLAGS) & 1 == 0 {
        let flags = e.global::<u32>(LOOK_FLAGS);
        e.set_global(LOOK_FLAGS, flags | 1);
        for i in 0..3 {
            let word = e.mem.u32(ZERO_VECTOR + 4 * i);
            e.mem.set_u32(LOOK_CENTER + 4 * i, word);
        }
    }
    if changed {
        rebuild_look_center(e, actor);
    }
    let aim = read_words(e, LOOK_CENTER);
    let mut covered = false;
    let input = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let curves_idle = |e: &mut Engine| {
        let heading_curve = e.global::<u32>(HEADING_CURVE);
        e.inline_helper()
            .call(0x0094_6280, &args![heading_curve])
            .bool()
            && {
                let pitch_curve = e.global::<u32>(PITCH_CURVE);
                e.inline_helper()
                    .call(0x0094_6280, &args![pitch_curve])
                    .bool()
            }
    };
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 2
        && typed_call!(
            crate::interface::FAMILY,
            0x0075_5680,
            crate::interface::companion_wheel_menu::fn_00755680(e, crate::word_as(input))
        )
        .into_ret()
        .u8()
            != 0
        && curves_idle(e)
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0074_7d00,
            crate::interface::caravan_menu::fn_00747d00(e, crate::word_as(input))
        );
        let selected = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_b020,
            crate::interface::book::cursor_y(e, crate::word_as(input))
        ))
        .i32();
        if selected >= 0 {
            let menu_value = typed_call!(
                crate::interface::FAMILY,
                0x0071_5da0,
                crate::interface::interface_manager::fn_00715da0(e)
            )
            .into_ret()
            .f64();
            let selected_value = selected as f64;
            if menu_value >= selected_value {
                let threshold = setting_float(e, 0x011c_e8b8);
                let divisor = typed_call!(
                    crate::interface::FAMILY,
                    0x0071_5da0,
                    crate::interface::interface_manager::fn_00715da0(e)
                )
                .into_ret()
                .f64();
                let ratio = (x87_step(selected_value) / divisor).single();
                covered = true;
                let mut highest = 0.0f32;
                let mut lowest = 0.0f32;
                let owner = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(actor))
                )
                .into_ret()
                .u32();
                let data = e.vcall(owner, 0x180, &args![]).u32();
                let parts = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_9540,
                    crate::pathing::search::at_34(e, crate::word_as(data))
                )
                .into_ret()
                .u32();
                for index in 0..15u32 {
                    if e.mem.u32(parts + 4 * index) == 0 {
                        continue;
                    }
                    let part = typed_call!(
                        crate::forms::FAMILY,
                        0x005e_50f0,
                        crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
                            e,
                            crate::word_as(data),
                            crate::word_as(index)
                        )
                    )
                    .into_ret()
                    .u32();
                    let node = body_part_node(e, actor, part);
                    if node == 0 {
                        continue;
                    }
                    e.with_stack(12, |e, screen| {
                        let position = typed_call!(
                            crate::draw::FAMILY,
                            0x0045_bb80,
                            crate::draw::packet::world_translate(e, crate::word_as(node))
                        )
                        .into_ret()
                        .u32();
                        project_to_screen(e, position, screen.addr());
                    });
                    let position = typed_call!(
                        crate::draw::FAMILY,
                        0x0045_bb80,
                        crate::draw::packet::world_translate(e, crate::word_as(node))
                    )
                    .into_ret()
                    .u32();
                    let part_height = e.mem.f32(position + 8);
                    if highest == 0.0 || highest < part_height {
                        highest = part_height;
                    }
                    if lowest == 0.0 || part_height < lowest {
                        lowest = part_height;
                    }
                }
                let angles = angles_from_camera(e, aim);
                let height = f32::from_bits(aim[2]);
                if threshold > ratio {
                    e.set_global(LOOK_HEIGHT_OFFSET, (highest as f64 - height as f64) as f32);
                } else if ratio as f64 > (x87_step(1.0) - threshold as f64).value() {
                    e.set_global(LOOK_HEIGHT_OFFSET, (lowest as f64 - height as f64) as f32);
                } else {
                    let looking = typed_call!(
                        crate::ai::FAMILY,
                        0x0093_1d70,
                        crate::ai::movement::looking(e, crate::word_as(this))
                    )
                    .into_ret()
                    .f32();
                    let mut keep = angles[0] < looking
                        && (ratio as f64) < (x87_step(threshold as f64) * 2.0).value();
                    if !keep {
                        let looking = typed_call!(
                            crate::ai::FAMILY,
                            0x0093_1d70,
                            crate::ai::movement::looking(e, crate::word_as(this))
                        )
                        .into_ret()
                        .f32();
                        keep = angles[0] > looking
                            && (ratio as f64)
                                > (x87_step(1.0) - x87_step(threshold as f64) * 2.0).value();
                    }
                    if keep {
                        e.set_global(LOOK_HEIGHT_OFFSET, saved_offset);
                    } else {
                        covered = false;
                    }
                }
            }
        }
    }
    if !covered
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) != 3
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) != 1
        && e.mem.u8(SMOOTH_LOOK_ENABLED) != 0
        && curves_idle(e)
    {
        let owner = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let data = e.vcall(owner, 0x180, &args![]).u32();
        if data != 0 {
            let part = typed_call!(
                crate::forms::FAMILY,
                0x005e_5130,
                crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part_ov2(
                    e,
                    crate::word_as(data),
                    crate::word_as(part_index)
                )
            )
            .into_ret()
            .u32();
            let mut acquired = 0u32;
            let current = e.global::<u32>(LOOK_TARGET_ACTOR);
            if e.vcall(current, 0x100, &args![]).u8() != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, current));
                let current = e.global::<u32>(LOOK_TARGET_ACTOR);
                let object = e.vcall(current, 0x1e8, &args![]).u32();
                acquired = e.vcall(process, 0x190, &args![object]).u32();
            }
            let node = if part != 0 {
                body_part_node(e, actor, part)
            } else {
                acquired
            };
            if node != 0 {
                let target = node_position(e, node);
                let outputs = e.with_stack(20, |e, frame| {
                    for (i, word) in target.iter().enumerate() {
                        e.mem.set_u32(frame.addr() + 8 + 4 * i as u32, *word);
                    }
                    project_to_screen(e, frame.addr() + 8, frame.addr());
                    e.mem.f32(frame.addr() + 4)
                });
                let threshold = setting_float(e, 0x011c_ef2c);
                let doubled = (x87_step(threshold as f64) + threshold as f64).value();
                if (outputs as f64) < doubled || (outputs as f64) > 1.0 - doubled {
                    let offset = (x87_step(f32::from_bits(target[2]) as f64)
                        - f32::from_bits(aim[2]) as f64)
                        .value();
                    e.set_global(LOOK_HEIGHT_OFFSET, offset as f32);
                }
            }
        }
    }
    aim
}

/// Rebuilds [`LOOK_CENTER`] for `actor`: the sum of the positions of its
/// body part nodes divided by their count. When the torso node (part 1) is
/// within the distance `011a3b60` of the player it alone counts, otherwise
/// every one of the 15 parts that has a node.
fn rebuild_look_center(e: &mut Engine, actor: u32) {
    let owner = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let data = e.vcall(owner, 0x180, &args![]).u32();
    let parts = typed_call!(
        crate::pathing::FAMILY,
        0x006a_9540,
        crate::pathing::search::at_34(e, crate::word_as(data))
    )
    .into_ret()
    .u32();
    e.with_stack(0x30, |e, frame| {
        let sum = frame.addr();
        let point = sum + 12;
        let quotient = sum + 24;
        let difference = sum + 36;
        for i in 0..3 {
            let word = e.mem.u32(ZERO_VECTOR + 4 * i);
            e.mem.set_u32(sum + 4 * i, word);
        }
        let mut count = 0u32;
        let mut torso = 0u32;
        if e.mem.u32(parts + 4) != 0 {
            let part = typed_call!(
                crate::forms::FAMILY,
                0x005e_50f0,
                crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
                    e,
                    crate::word_as(data),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            torso = body_part_node(e, actor, part);
        }
        let mut only_torso = false;
        if torso != 0 {
            let player = e.global::<u32>(PLAYER_SINGLETON);
            let root = e.vcall(player, 0x1d0, &args![]).u32();
            let player_position = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(root))
            )
            .into_ret()
            .u32();
            let torso_position = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(torso))
            )
            .into_ret()
            .u32();
            let offset = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(torso_position),
                    crate::word_as(difference),
                    crate::word_as(player_position)
                )
            )
            .addr();
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(offset))
            )
            .into_ret()
            .f64();
            let limit = e.mem.i32(0x011a_3b60) as f64;
            if distance < limit {
                only_torso = true;
                count += 1;
                let words = node_position(e, torso);
                for (i, word) in words.iter().enumerate() {
                    e.mem.set_u32(point + 4 * i as u32, *word);
                }
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(e, crate::word_as(sum), crate::word_as(point))
                );
            }
        }
        if !only_torso {
            for index in 0..15u32 {
                if e.mem.u32(parts + 4 * index) == 0 {
                    continue;
                }
                let part = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_50f0,
                    crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
                        e,
                        crate::word_as(data),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                let node = body_part_node(e, actor, part);
                if node != 0 {
                    count += 1;
                    let words = node_position(e, node);
                    for (i, word) in words.iter().enumerate() {
                        e.mem.set_u32(point + 4 * i as u32, *word);
                    }
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0063_c8a0,
                        crate::pathing::point::add_to(
                            e,
                            crate::word_as(sum),
                            crate::word_as(point)
                        )
                    );
                }
            }
        }
        if count != 0 {
            let average = typed_call!(
                crate::dispatch::FAMILY,
                0x0053_d280,
                crate::dispatch::math::divided(
                    e,
                    crate::word_as(sum),
                    crate::word_as(quotient),
                    crate::word_as(count as f32)
                )
            )
            .addr();
            let words = read_words(e, average);
            for (i, word) in words.iter().enumerate() {
                e.mem.set_u32(LOOK_CENTER + 4 * i as u32, *word);
            }
        }
    });
}

/// Mode 0 of [`fn_009445b0`]: reads the look input and applies it.
///
/// Returns 0 at once while the player is AI controlled (`0093a740`).
/// Otherwise it clears [`LAST_LOOK_TARGET`] and [`LOOK_HEIGHT_OFFSET`], and
/// scales the frame time by the player animation's `004e3d00` value (animation
/// `00950a60` of `004eaf60 == 0`). The input state (`00877720` of the global
/// at `011dea0c`) gives the yaw, pitch and zoom steps: with the analog
/// code (`004b71d0`) from the sticks (`00a23390` for the two axes, dead zone
/// 0x21F1, with a normalised response curve shaped by the settings
/// `011e0a90`, `011e08a0`, `011e0818`, `011e0928`, `011e08b8` when the
/// second stick flag is off), otherwise from `00a239e0` for 1, 2 and 3. The
/// pitch is inverted by the byte setting `011e0a5c`, and everything is
/// cleared while `005a03f0(this, 2)` holds.
///
/// A zoom step (when the Pipboy is not active) changes the zoom distance
/// [`ZOOM_DISTANCE`], switches to first or third person, and clamps it. Then
/// the player's heading and pitch are remembered, and the yaw and pitch steps
/// are applied: in the free camera modes by accumulating angles, otherwise
/// by turning the player (`00931d30`, `00931e50`, or the sitting heading
/// delta in mode 4 of slot `0x214`) and setting bits `0x10` / `0x20` of the
/// input flag word. The result is 1 when any step was non-zero (and in the
/// non-free-camera zoom case).
///
/// The compiler's temporary `NiPoint3` constructor calls (`006815c0`) are
/// omitted.
fn apply_look_input(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    time_step: f32,
    aim_pressed: bool,
    flags: Ptr,
) -> u8 {
    if e.inline_helper()
        .call(0x0093_a740, &engine_core::args![this])
        .bool()
    {
        return 0;
    }
    let mut result = 0u8;
    let holder = e.global::<u32>(0x011d_ea0c);
    let input = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    e.set_global(LAST_LOOK_TARGET, 0u32);
    e.set_global(LOOK_HEIGHT_OFFSET, 0.0f32);
    let mut yaw: i32;
    let mut pitch = 0i32;
    let mut zoom = 0i32;
    let unflipped = typed_call!(
        crate::game_update::FAMILY,
        0x004e_af60,
        crate::game_update::readers::third_person(e, crate::word_as(this))
    )
    .into_ret()
    .u8()
        == 0;
    let animation = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(
            e,
            crate::word_as(this),
            crate::word_as(unflipped as u32)
        )
    )
    .into_ret()
    .u32();
    let animation_scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3d00,
        crate::cell_refs::records::get_tes_water_form_f_underwater_fog_dist_near(
            e,
            crate::word_as(animation)
        )
    )
    .into_ret()
    .f64();
    let time_step = (x87_step(animation_scale) * time_step as f64).single();
    // The dead zone of the four stick tests below: the exe's `0x21f1` (immediates `0x9455F5`,
    // `0x945644`, `0x9456F0`, `0x945710`) unless JIP LN NVSE's `SetDeadZoneRS` rewrote them.
    let dead_zone = e.pad_dead_zone_right();
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8()
        != 0
    {
        if e.mem.u8(SECOND_STICK_FLAG) != 0 {
            let mut right_x = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_3390,
                crate::game_update::controls::axis_value(
                    e,
                    crate::word_as(input),
                    crate::word_as(0u32),
                    crate::word_as(0xau32)
                )
            )
            .into_ret()
            .i32();
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(right_x))
            )
            .into_ret()
            .i32()
                < dead_zone
            {
                right_x = 0;
            }
            let response = e.global::<f64>(0x0101_ffa0);
            zoom = truncate(
                e,
                (x87_step(right_x as f64) * response * time_step as f64).value(),
            );
            yaw = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_3390,
                crate::game_update::controls::axis_value(
                    e,
                    crate::word_as(input),
                    crate::word_as(0u32),
                    crate::word_as(9u32)
                )
            )
            .into_ret()
            .i32();
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(yaw))
            )
            .into_ret()
            .i32()
                < dead_zone
            {
                yaw = 0;
            }
            yaw /= 5;
            if yaw != 0 || zoom != 0 {
                let zoom_size = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ec_7d40,
                    crate::dispatch::methods::object_get_2(e, crate::word_as(right_x))
                )
                .into_ret()
                .i32();
                let yaw_size = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ec_7d40,
                    crate::dispatch::methods::object_get_2(e, crate::word_as(yaw))
                )
                .into_ret()
                .i32();
                if zoom_size > yaw_size {
                    yaw = 0;
                } else {
                    zoom = 0;
                }
            }
        } else {
            yaw = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_3390,
                crate::game_update::controls::axis_value(
                    e,
                    crate::word_as(input),
                    crate::word_as(0u32),
                    crate::word_as(9u32)
                )
            )
            .into_ret()
            .i32();
            pitch = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_3390,
                crate::game_update::controls::axis_value(
                    e,
                    crate::word_as(input),
                    crate::word_as(0u32),
                    crate::word_as(0xau32)
                )
            )
            .into_ret()
            .i32();
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(yaw))
            )
            .into_ret()
            .i32()
                < dead_zone
            {
                yaw = 0;
            }
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(pitch))
            )
            .into_ret()
            .i32()
                < dead_zone
            {
                pitch = 0;
            }
        }
        if yaw != 0 || pitch != 0 {
            let mut yaw_negative = false;
            if yaw < 0 {
                yaw = yaw.wrapping_neg();
                yaw_negative = true;
            }
            let mut pitch_up = true;
            if pitch < 0 {
                pitch = pitch.wrapping_neg();
                pitch_up = false;
            }
            let range = e.global::<f64>(0x0102_9790);
            let (stick_x, stick_y, mut length) = e.with_stack(12, |e, vector| {
                let x = (x87_step(yaw as f64) / range).single();
                let y = (x87_step(pitch as f64) / range).single();
                e.mem.set_f32(vector.addr(), x);
                e.mem.set_f32(vector.addr() + 4, y);
                e.mem.set_f32(vector.addr() + 8, 0.0);
                (
                    x,
                    y,
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0045_7990,
                        crate::pathing::point::length(e, crate::word_as(vector))
                    )
                    .into_ret()
                    .f32(),
                )
            });
            if length as f64 > e.global::<f64>(0x0101_2070) {
                length = 1.0;
            }
            let unit_x = (stick_x as f64 / length as f64) as f32;
            let unit_y = (stick_y as f64 / length as f64) as f32;
            let mut yaw_curve = 1.0f32;
            let mut pitch_curve = 1.0f32;
            let mut step = 0;
            while step < setting_int(e, 0x011e_0a90) {
                yaw_curve = (yaw_curve as f64 * length as f64) as f32;
                step += 1;
            }
            let mut step = 0;
            while step < setting_int(e, 0x011e_08a0) {
                pitch_curve = (pitch_curve as f64 * length as f64) as f32;
                step += 1;
            }
            let floor = setting_float(e, 0x011e_0818);
            let yaw_speed = setting_float(e, 0x011e_0928);
            let pitch_speed = setting_float(e, 0x011e_08b8);
            if yaw_curve < floor {
                yaw_curve = floor;
            }
            if pitch_curve < floor {
                pitch_curve = floor;
            }
            yaw = truncate(
                e,
                (x87_step(yaw_curve as f64) * unit_x as f64 * yaw_speed as f64 * time_step as f64)
                    .value(),
            );
            pitch = truncate(
                e,
                (x87_step(pitch_curve as f64)
                    * unit_y as f64
                    * pitch_speed as f64
                    * time_step as f64)
                    .value(),
            );
            if yaw_negative {
                yaw = yaw.wrapping_neg();
            }
            if pitch_up {
                pitch = pitch.wrapping_neg();
            }
        }
    } else {
        yaw = e.call(0x00a2_39e0, &args![input, 1u32]).i32();
        pitch = e.call(0x00a2_39e0, &args![input, 2u32]).i32();
        zoom = e.call(0x00a2_39e0, &args![input, 3u32]).i32();
    }
    let invert = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(0x011e_0a5cu32))
    )
    .into_ret()
    .u32();
    if e.mem.u8(invert) != 0 {
        pitch = pitch.wrapping_neg();
    }
    // Seam (JIP's H02, `GetVanityDisabledHook` at `0x9459ED`): words: the player; an answer is the
    // vanity camera test's (JIP's HUD cursor: the HUD's mouse handling run, then true).
    let vanity_disabled = match e.site(0x0094_59ed, &[this.addr()]) {
        Some(answer) => answer & 0xff != 0,
        None => {
            typed_call!(
                crate::game_update::FAMILY,
                0x005a_03f0,
                crate::game_update::readers::controls_disabled(
                    e,
                    crate::word_as(this),
                    crate::word_as(2u32)
                )
            )
            .into_ret()
            .u8()
                != 0
        }
    };
    if vanity_disabled {
        yaw = 0;
        pitch = 0;
        zoom = 0;
    }
    // Seam (JIP's ToggleVanityWheel, `SafeWrite8(0x945A29, ..)`: the zoom test's `JNP` at
    // `0x945A28` made a `JNS`, always taken, while the wheel is off): no words; an answer of 1
    // skips the zoom block as if no zoom were read. Asked only while JIP is installed.
    let wheel_off = zoom != 0
        && e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(0x0094_5a28, &[])
            .is_some_and(|answer| answer & 0xff != 0);
    if zoom != 0
        && !wheel_off
        && typed_call!(
            crate::ai::FAMILY,
            0x0096_7ae0,
            crate::ai::playercharacter_p4::player_character_is_pipboy_active(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u8()
            == 0
    {
        if e.mem.u8(FREE_CAMERA_FLAG) == 0 {
            result = 1;
        }
        if e.mem.u8(FREE_CAMERA_FLAG) != 0 || e.get(this, PlayerCharacter::b3rdPerson) {
            let distance = e.global::<f32>(ZOOM_DISTANCE) as f64;
            let scaled = (x87_step(zoom as f64) / e.global::<f64>(0x0107_18b8) * distance).value();
            let setting = if zoom > 0 { 0x011c_dc98 } else { 0x011c_d2ac };
            let speed = setting_float(e, setting);
            e.set_global(
                ZOOM_DISTANCE,
                (x87_step(distance) - x87_step(speed as f64) * scaled).single(),
            );
            let in_first_person = e.vcall(this.addr(), 0x22c, &args![0u32]).u8() != 0;
            if in_first_person {
                let limit = setting_float(e, 0x011c_d614);
                if e.global::<f32>(ZOOM_DISTANCE) < limit {
                    let limit = setting_float(e, 0x011c_d614);
                    e.set_global(ZOOM_DISTANCE, limit);
                }
            } else {
                let limit = setting_float(e, 0x011c_da94);
                if e.global::<f32>(ZOOM_DISTANCE) < limit {
                    if !e
                        .inline_helper()
                        .call(0x0093_a740, &engine_core::args![this])
                        .bool()
                        && e.mem.u8(FREE_CAMERA_FLAG) == 0
                        && !e.get(this, PlayerCharacter::bTemp3rdPerson)
                        && typed_call!(
                            crate::game_update::FAMILY,
                            0x005a_03f0,
                            crate::game_update::readers::controls_disabled(
                                e,
                                crate::word_as(this),
                                crate::word_as(0x10u32)
                            )
                        )
                        .into_ret()
                        .u8()
                            == 0
                    {
                        typed_call!(
                            crate::game_update::FAMILY,
                            0x0095_0110,
                            crate::game_update::player_steps::set_first_person(
                                e,
                                crate::word_as(this),
                                crate::word_as(1u32)
                            )
                        );
                    }
                    let limit = setting_float(e, 0x011c_da94);
                    e.set_global(ZOOM_DISTANCE, limit);
                }
            }
            let mut ceiling = setting_float(e, 0x011c_d568);
            if e.mem.u8(FREE_CAMERA_FLAG) != 0 {
                ceiling = setting_float(e, 0x011c_de14);
            }
            if ceiling < e.global::<f32>(ZOOM_DISTANCE) {
                e.set_global(ZOOM_DISTANCE, ceiling);
            }
        }
        if !e
            .inline_helper()
            .call(0x0093_a740, &engine_core::args![this])
            .bool()
            && !e.get(this, PlayerCharacter::bTemp1stPerson)
            && !e.get(this, PlayerCharacter::b3rdPerson)
            && zoom < 0
            && typed_call!(
                crate::game_update::FAMILY,
                0x005a_03f0,
                crate::game_update::readers::controls_disabled(
                    e,
                    crate::word_as(this),
                    crate::word_as(0x10u32)
                )
            )
            .into_ret()
            .u8()
                == 0
        {
            typed_call!(
                crate::game_update::FAMILY,
                0x0095_0110,
                crate::game_update::player_steps::set_first_person(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
        }
    }
    let view_limit = setting_float(e, 0x0120_315c);
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let view_distance = typed_call!(
        crate::ai::FAMILY,
        0x0099_e040,
        crate::ai::fields::combatstate_read_f32_at_bc(e, crate::word_as(camera))
    )
    .into_ret()
    .f32();
    let mut view_scale = 1.0f32;
    if view_limit > view_distance {
        view_scale = (view_distance as f64 / view_limit as f64) as f32;
    }
    let heading = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
    e.set_global(LAST_HEADING, heading);
    let pitch_now = typed_call!(
        crate::ai::FAMILY,
        0x0093_1d70,
        crate::ai::movement::looking(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    e.set_global(LAST_PITCH, pitch_now);
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    if (e.mem.u8(FREE_CAMERA_FLAG) != 0 || e.mem.u8(SECOND_STICK_FLAG) != 0)
        && e.vcall(process, 0x610, &args![]).u32() == 0
    {
        let step = (x87_step(yaw as f64) * e.global::<f64>(0x0102_3128)).value();
        let speed = setting_float(e, 0x011c_dd90);
        let turned = (x87_step(speed as f64) * step * time_step as f64
            + e.global::<f32>(ACCUMULATED_YAW) as f64)
            .value();
        e.set_global(ACCUMULATED_YAW, turned as f32);
        if !vanity_turn_gamepad_test(e) {
            let step = (x87_step(pitch as f64) * e.global::<f64>(0x0102_3128)).value();
            let speed = setting_float(e, 0x011c_d444);
            let turned =
                speed as f64 * step * time_step as f64 + e.global::<f32>(ACCUMULATED_PITCH) as f64;
            e.set_global(ACCUMULATED_PITCH, turned as f32);
        }
    } else {
        if yaw != 0 || aim_pressed {
            let sensitivity = setting_float(e, 0x011e_0a6c);
            let turn = (sensitivity as f64 * yaw as f64) as f32;
            if flags != Ptr::NULL {
                if yaw != 0 && turn < 0.0 {
                    or_word(e, flags.addr(), 0x10);
                } else if yaw != 0 {
                    or_word(e, flags.addr(), 0x20);
                }
            }
            if typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8960,
                crate::dispatch::refs::word_108(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                == 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7570,
                    crate::ai::actor_steps::anim_action(e, crate::word_as(this))
                )
                .into_ret()
                .u32()
                    != 0xa
                && !e
                    .inline_helper()
                    .call(0x0093_a740, &engine_core::args![this])
                    .bool()
            {
                let turn_mode = e.vcall(this.addr(), 0x214, &args![]).u32();
                if turn_mode == 4 {
                    let delta = e.get(this, PlayerCharacter::fSitHeadingDelta);
                    let delta = (delta as f64 + turn as f64) as f32;
                    e.set(this, PlayerCharacter::fSitHeadingDelta, delta);
                    if (delta as f64) < e.global::<f64>(0x0108_b098) {
                        let low = e.global::<f32>(0x0101_6b78);
                        e.set(this, PlayerCharacter::fSitHeadingDelta, low);
                    } else {
                        let delta = e.get(this, PlayerCharacter::fSitHeadingDelta);
                        if delta as f64 > e.global::<f64>(0x0103_0f38) {
                            let high = e.global::<f32>(0x0101_ff38);
                            e.set(this, PlayerCharacter::fSitHeadingDelta, high);
                        }
                    }
                    if aim_pressed {
                        let speed = e.global::<f32>(0x0101_6088);
                        e.set_global(TURN_SPEED, speed);
                    }
                } else if turn_mode == 0 {
                    let magnitude = typed_call!(
                        crate::magic::FAMILY,
                        0x0040_8860,
                        crate::magic::effect_setting::float_abs(e, crate::word_as(turn))
                    )
                    .into_ret()
                    .f64();
                    let sensitivity = setting_float(e, 0x011e_0a6c);
                    let divisor =
                        (x87_step(sensitivity as f64) * e.global::<f64>(0x0103_56d8)).value();
                    e.set_global(TURN_SPEED, (magnitude / divisor) as f32);
                    if e.global::<f32>(TURN_SPEED) as f64 > e.global::<f64>(0x0101_6ff0) {
                        let speed = e.global::<f32>(0x0101_6088);
                        e.set_global(TURN_SPEED, speed);
                    }
                    let scaled = (turn as f64 * view_scale as f64) as f32;
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0093_1d30,
                        crate::ai::mobile_object::turn_by(
                            e,
                            crate::word_as(this),
                            crate::word_as(scaled)
                        )
                    );
                }
            }
        }
        if pitch != 0 {
            let sensitivity = setting_float(e, 0x011e_0a6c);
            let turn = (x87_step(sensitivity as f64) * pitch as f64 * view_scale as f64).single();
            typed_call!(
                crate::ai::FAMILY,
                0x0093_1e50,
                crate::ai::mobile_object::look_by(e, crate::word_as(this), crate::word_as(turn))
            );
        }
    }
    if yaw != 0 || pitch != 0 || zoom != 0 {
        result = 1;
    }
    result
}

/// Size of the frame of [`fn_009466d0`]: the game keeps these locals on its
/// stack and passes their addresses.
const INPUT_FRAME_SIZE: u32 = 0x100;
/// Offsets in that frame: the profiling scope object; the 16-bit input flag
/// word; the 3x3 matrix copied from the camera; the two direction vectors; the
/// scratch point; the sound handle; the query point.
const INPUT_GUARD: u32 = 0x00;
const INPUT_FLAGS: u32 = 0x20;
const INPUT_MATRIX: u32 = 0x28;
const INPUT_AXIS_FORWARD: u32 = 0x50;
const INPUT_AXIS_SIDE: u32 = 0x5c;
const INPUT_SCRATCH_POINT: u32 = 0x68;
const INPUT_SOUND_HANDLE: u32 = 0x74;
const INPUT_QUERY_POINT: u32 = 0x80;

/// A global flag byte (`011e0bec`) set once the weapon-draw input was
/// handled, and the float (`011e07e0`) that times the draw button hold.
const DRAW_INPUT_HANDLED: u32 = 0x011e_0bec;
const DRAW_BUTTON_TIMER: u32 = 0x011e_07e0;
/// The float global (`011a3b3c`) the movement stick sets (up to 1).
const MOVE_SPEED_FACTOR: u32 = 0x011a_3b3c;
/// The object (`011de134`) the save and load hotkeys call.
const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;

/// Whether the input state `input` reports the button `button` in `state`
/// (`00a24660`).
fn button_state(e: &mut Engine, input: u32, button: u32, state: u32) -> bool {
    typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4660,
        crate::game_update::controls::control_state(
            e,
            crate::word_as(input),
            crate::word_as(button),
            crate::word_as(state)
        )
    )
    .into_ret()
    .u32()
        != 0
}

/// Plays the sound called `name` once: `QInstance` (`00453a70`),
/// `GetSoundHandleByName` into the handle at `handle`, `BSSoundHandle::Play`,
/// then destroys the handle.
fn play_sound_once(e: &mut Engine, handle: u32, name: u32) {
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    let found = e
        .call(
            AUDIO_GET_SOUND_HANDLE_BY_NAME,
            &args![audio, handle, name, 0x0004_0102u32],
        )
        .u32();
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(found), crate::word_as(0u32))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
}

/// The weapon draw button is held and nothing else is happening to the actor
/// (the part of the input code after its timer was advanced): once per press
/// it either sheathes the weapon (`008a6840(this, 0)`) when the button was
/// held longer than the setting `011cdfcc`, or there is no weapon or the
/// weapon has no ammunition and `008a6970` says it is out, or draws it
/// (`008a6840(this, 1)`) unless the actor's `008846e0` bits have `0x800`.
fn draw_button_held(e: &mut Engine, this: Ptr<PlayerCharacter>, weapon_kind: u32) {
    if e.mem.u8(DRAW_INPUT_HANDLED) != 0 {
        return;
    }
    let threshold = setting_float(e, 0x011c_dfcc);
    let timer = e.global::<f32>(DRAW_BUTTON_TIMER);
    let mut sheathe = (threshold as f64) < timer as f64;
    if !sheathe {
        if weapon_kind == 0 {
            sheathe = true;
        } else {
            let player = e.global::<u32>(PLAYER_SINGLETON);
            sheathe = e.call(0x0052_5980, &args![weapon_kind, player]).u32() == 0;
        }
    }
    if sheathe
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_6970,
            crate::ai::actor_packages::is_weapon_out(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            != 0
    {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_6840,
            crate::ai::actor_packages::set_weapon_out(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        e.mem.set_u8(DRAW_INPUT_HANDLED, 1);
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_6970,
        crate::ai::actor_packages::is_weapon_out(e, crate::word_as(this))
    )
    .into_ret()
    .u8()
        != 0
    {
        return;
    }
    let bits = typed_call!(
        crate::ai::FAMILY,
        0x0088_46e0,
        crate::ai::actor_frame::mover_flags(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if bits & 0x800 == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_6840,
            crate::ai::actor_packages::set_weapon_out(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u8(DRAW_INPUT_HANDLED, 1);
}

/// The sneak button was pressed (state 1 of button 8): when nothing blocks
/// it (slots `0x234`, `0x22c(0)`, `0x230`, `00437bf0`, `00437bd0` all false
/// and `0x214` zero) toggles bit `0x400` of the flag word at `flags`, plays
/// "NPCHumanCrouchUp" (bit was set) or "NPCHumanCrouchDown" and calls slot
/// `0x340` with 0xB or 0xA.
fn sneak_toggle(e: &mut Engine, this: Ptr<PlayerCharacter>, flags: u32, handle: u32) {
    if e.vcall(this.addr(), 0x234, &args![]).u8() == 0
        && e.vcall(this.addr(), 0x22c, &args![0u32]).u8() == 0
        && e.vcall(this.addr(), 0x230, &args![]).u8() == 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bf0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind_2(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u8()
            == 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u8()
            == 0
        && e.vcall(this.addr(), 0x214, &args![]).u32() == 0
    {
        let mut state = 0xbu32;
        let word = e.mem.u16(flags);
        if word & 0x400 != 0 {
            e.mem.set_u16(flags, word & 0xfbff);
            play_sound_once(e, handle, 0x0108_b064);
        } else {
            e.mem.set_u16(flags, word | 0x400);
            state = 0xa;
            play_sound_once(e, handle, 0x0108_b050);
        }
        e.vcall(this.addr(), 0x340, &args![state]);
    }
}

/// The aim (button 6) and block handling of [`fn_009466d0`], with the actor
/// not blocked and not grabbing: slot `0x3F8` of the process decides whether
/// `00948310` runs, else `011e07ac`/`011e07b0` are cleared. With the aim
/// button down (states 1 or 0) and no iron sights, not in the process's
/// `0x3E4` state 7, and the weapon drawn: while the Pipboy is not active and
/// slot `0x3F8` holds it raises the iron sights (`Actor::SetIronSights`)
/// when the weapon is drawn, the equipped kind is set and `006450c0` of it is
/// false, otherwise blocks (`Actor::SetBlock(1)`). With the button released
/// (state 2, or not down, or the Pipboy active) it lowers them.
fn aim_and_block_input(e: &mut Engine, this: Ptr<PlayerCharacter>, input: u32, weapon_kind: u32) {
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    if e.vcall(process, 0x3f8, &args![]).u8() != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0094_8310,
            crate::ai::player_character::fn_00948310(e, crate::word_as(this))
        )
        .into_ret()
        .bool();
    } else {
        e.set_global(0x011e_07ac, 0u32);
        e.set_global(0x011e_07b0, 0.0f32);
    }
    let mut aiming = false;
    if button_state(e, input, 6, 1) || button_state(e, input, 6, 0) {
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        let state = e.vcall(process, 0x3e4, &args![]).u32();
        if state != 7
            && typed_call!(
                crate::ai::FAMILY,
                0x008b_bc10,
                crate::ai::actor_p6::iron_sights(e, crate::word_as(this))
            )
            .into_ret()
            .u8()
                == 0
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_16d0,
                crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(this))
            )
            .into_ret()
            .u8()
                != 0
        {
            aiming = true;
        }
    }
    if aiming {
        if typed_call!(
            crate::ai::FAMILY,
            0x0096_7ae0,
            crate::ai::playercharacter_p4::player_character_is_pipboy_active(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            if e.vcall(process, 0x3f8, &args![]).u8() != 0 {
                if typed_call!(
                    crate::ai::FAMILY,
                    0x008a_16d0,
                    crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(this))
                )
                .into_ret()
                .u8()
                    != 0
                    && weapon_kind != 0
                    && typed_call!(
                        crate::game_update::FAMILY,
                        0x0064_50c0,
                        crate::game_update::readers::is_melee(e, crate::word_as(weapon_kind))
                    )
                    .into_ret()
                    .u8()
                        == 0
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008b_b650,
                        crate::ai::actor_p6::set_iron_sights(
                            e,
                            crate::word_as(this),
                            crate::word_as(1u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                } else {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0089_4cc0,
                        crate::ai::actor_steps::set_block(
                            e,
                            crate::word_as(this),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
        }
    } else if button_state(e, input, 6, 2)
        || !button_state(e, input, 6, 0)
        || typed_call!(
            crate::ai::FAMILY,
            0x0096_7ae0,
            crate::ai::playercharacter_p4::player_character_is_pipboy_active(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u8()
            != 0
    {
        let mut lower = typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            != 0;
        if !lower {
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            lower = e.vcall(process, 0x3e4, &args![]).u32() == 7;
        }
        if lower {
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
            typed_call!(
                crate::ai::FAMILY,
                0x0089_4cc0,
                crate::ai::actor_steps::set_block(e, crate::word_as(this), crate::word_as(0u32))
            );
        }
    }
}

/// The attack button (12, state 1) handling of [`fn_009466d0`]: unless the
/// actor is in the animation action 0xB or the attack group
/// (`vcall 0x1E4(4)` -> `004301b0` -> `TESAnimGroup::IsPowerAttackAction`) is
/// a power attack, works out whether the attack can start (`008849c0` and
/// `005a2030` false) and whether the character controller (`009306d0`) is
/// moving (through `00944400` and slot `0x254`, or `00894f90` of the flag
/// byte while the aim button is down and nothing is selected in the menu),
/// runs `0095f6a0` and, when both hold, `00944400` again.
fn attack_input(e: &mut Engine, this: Ptr<PlayerCharacter>, input: u32, flags: u32) {
    // 00947321: slot 0x1e4 takes no stack word; the pushed 4 is the word of
    // `004301b0` (RET 4).
    let group = e.vcall(this.addr(), 0x1e4, &args![]).u32();
    let action = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_01b0,
        crate::extra_data::objects::sequence_word(e, crate::word_as(group), crate::word_as(4u32))
    )
    .into_ret()
    .u16();
    if typed_call!(
        crate::animation::FAMILY,
        0x005f_2670,
        crate::animation::anim_group::category_6(e, crate::word_as(action as u32))
    )
    .into_ret()
    .u8()
        != 0
    {
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_7570,
        crate::ai::actor_steps::anim_action(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 0xb
    {
        return;
    }
    let can_start = !(typed_call!(
        crate::ai::FAMILY,
        0x0088_49c0,
        crate::ai::actor_p2_speed::anim_kind_or_controller_state_2(e, crate::word_as(this))
    )
    .into_ret()
    .u8()
        != 0
        || typed_call!(
            crate::dispatch::FAMILY,
            0x005a_2030,
            crate::dispatch::refs::byte_14d(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            != 0);
    let mut moving = false;
    let aim_down = button_state(e, input, 6, 0);
    let blocked = typed_call!(
        crate::ai::FAMILY,
        0x0089_4d60,
        crate::ai::actor_steps::is_blocking(e, crate::word_as(this))
    )
    .into_ret()
    .u8()
        != 0;
    if aim_down {
        let menu_ref = e.call(0x0070_3350, &args![]).u32();
        let mask = e.mem.u16(flags) | 0xf;
        if menu_ref == 0 && mask != 0 {
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if typed_call!(crate::dispatch::FAMILY, 0x005c_0880, crate::dispatch::forward::tesscriptfunctions_forward_to_member_controller_part_value(e, crate::word_as(controller))).into_ret().u32() == 0 {
                let flag_byte = e.mem.u8(flags) as u32;
                let value = typed_call!(crate::ai::FAMILY, 0x0089_4f90, crate::ai::actor_p3::fn_00894f90(e, crate::word_as(this), crate::word_as(flag_byte))).into_ret().u32();
                moving = value != 0xff;
            }
        } else if !blocked {
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::ai::FAMILY,
                0x0094_4400,
                crate::ai::operations::playercharacter_test_argument(
                    e,
                    crate::word_as(Ptr::<()>::new(controller))
                )
            )
            .into_ret()
            .bool()
            {
                moving = e.vcall(this.addr(), 0x254, &args![]).u32() != 0;
            }
        }
    } else {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::ai::FAMILY,
            0x0094_4400,
            crate::ai::operations::playercharacter_test_argument(
                e,
                crate::word_as(Ptr::<()>::new(controller))
            )
        )
        .into_ret()
        .bool()
        {
            moving = e.vcall(this.addr(), 0x254, &args![]).u32() != 0;
        }
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0095_f6a0,
        crate::ai::operations::playercharacter_query_2(e, crate::word_as(this))
    );
    if can_start && moving {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0094_4400,
            crate::ai::operations::playercharacter_test_argument(
                e,
                crate::word_as(Ptr::<()>::new(controller))
            )
        );
    }
}

/// The activate button (5, state 1) handling of [`fn_009466d0`], when no
/// menu is open, the actor is not blocked by `0x234` and the drop spring
/// (`0095 13c0`) is not holding something: finds the reference under the
/// cursor (`00703350`) and, unless it is furniture used with iron sights, a
/// dynamic-cast object (`00ec43fb`) that `008ce390` rejects, or an actor
/// whose acquire object (`008d8520`) is in state 5 or 6 (slot `0x610`), clears
/// the info (`Interface::SetInfoForRef`) and activates it
/// (`TESObjectREFR::Activate`), falling back to the process's slot `0x4C8`
/// object when that did not activate anything.
fn activate_input(e: &mut Engine, this: Ptr<PlayerCharacter>, input: u32, drop_held: bool) {
    if !(button_state(e, input, 5, 1)
        && e.call(0x0070_2360, &args![]).u8() == 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x005a_03f0,
            crate::game_update::readers::controls_disabled(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u8()
            == 0
        && e.vcall(this.addr(), 0x234, &args![]).u8() == 0
        && !drop_held)
    {
        return;
    }
    let reference = e.call(0x0070_3350, &args![]).u32();
    let mut activate_fallback = true;
    let mut skip = false;
    if reference != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(reference))
        )
        .into_ret()
        .u8()
            != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            != 0
    {
        skip = true;
    }
    if reference != 0 && e.vcall(reference, 0x224, &args![]).u8() != 0 {
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(reference),
                crate::word_as(0u32),
                crate::word_as(0x0118_41ccu32),
                crate::word_as(0x011a_28e0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if cast != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x008c_e390,
                crate::ai::run_008ce180::word_at_8c(e, crate::word_as(cast))
            )
            .into_ret()
            .u32()
                == 0
        {
            skip = true;
        }
    }
    if reference != 0 && e.vcall(reference, 0x100, &args![]).u8() != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
        if e.vcall(acquire, 0x610, &args![]).u32() == 5
            || e.vcall(acquire, 0x610, &args![]).u32() == 6
        {
            skip = true;
        }
    }
    if skip {
        return;
    }
    e.call(0x0070_62e0, &args![0u32, 0u32, 0u32]);
    if reference != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3170,
            crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                e,
                crate::word_as(reference),
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u8()
            != 0
    {
        activate_fallback = false;
    }
    if activate_fallback {
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        if e.vcall(process, 0x4c8, &args![]).u32() != 0 {
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            let target = e.vcall(process, 0x4c8, &args![]).u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(target),
                    crate::word_as(this),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        }
    }
}

// Typed from 009466d0
/// The player's per-frame input handling, called with the frame time and
/// whether to skip the player controls (which leaves only the save and load
/// hotkeys). In a profiling scope (`00404eb0`, file `PlayerCharacter.cpp`
/// line 0x17A3) it:
///
/// - clears the drop angle modifiers and `bOnElevator`, runs
///   [`player_character_update_ufo_camera`] and reads the two analog axes
///   (`00a23390` with 7 and 8) when `004b71d0` holds;
/// - with the controls active: tells the acquire object of the process about
///   the player (slot `0xD4`) when `b3rdPerson`, builds the movement flag word
///   from the actor's `008846e0` bits masked with `0xCC00`, runs the look
///   handling ([`fn_009445b0`]) unless the VATS mode is 0, remembers the
///   heading and pitch, handles the weapon draw button
///   ([`draw_button_held`]), the auto-move toggle, the sneak toggle
///   ([`sneak_toggle`]), builds the movement axes from the camera matrix,
///   applies the analog axes to `011a3b3c`/`011a3b40`, passes the flag word
///   to the mover (`pMover` at `+0x190`, slots `0xC` and `0x14`), handles the
///   aim, block ([`aim_and_block_input`]) and attack ([`attack_input`])
///   buttons, picks the animations, activates ([`activate_input`]), updates
///   the animation movement and the muzzle flash;
/// - in all cases handles the save (`0x19`) and load (`0x1A`) hotkeys with the
///   guard bytes `011e0be5` and `011e0be4`.
///
/// The byte local the original sets in several places (at `EBP-0xD`) is never
/// read and is not kept; the compiler's exception-unwinding state writes and
/// the NiPoint3 temporary constructor calls (`006815c0`, which return their
/// argument) are not translated.
pub fn fn_009466d0(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    time_step: f32,
    skip_controls: bool,
) {
    e.with_stack(INPUT_FRAME_SIZE, |e, frame| {
        input_in_frame(e, this, time_step, skip_controls, frame.addr());
    });
}

#[allow(clippy::cognitive_complexity)]
fn input_in_frame(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    time_step: f32,
    skip_controls: bool,
    frame: u32,
) {
    let guard = frame + INPUT_GUARD;
    let flags = frame + INPUT_FLAGS;
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(guard),
            crate::word_as(0x34u32),
            crate::word_as(1u32),
            crate::word_as(UPDATE_GUARD_FILE),
            crate::word_as(0x17a3u32)
        )
    );
    let main = e.global::<u32>(MAIN_SINGLETON);
    let input = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(main))
    )
    .into_ret()
    .u32();
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    let weapon_kind = if e.vcall(process, 0x148, &args![]).u32() != 0 {
        let item = e.vcall(process, 0x148, &args![]).u32();
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    e.mem.set_u16(flags, 0);
    e.set(this, PlayerCharacter::fDropAngleMod, 0.0);
    e.set(this, PlayerCharacter::fLastDropAngleMod, 0.0);
    e.set(this, PlayerCharacter::bOnElevator, false);
    typed_call!(
        crate::ai::FAMILY,
        0x0094_a8c0,
        crate::ai::player_character::player_character_update_ufo_camera(e, crate::word_as(this))
    );
    let mut stick_x = 0i32;
    let mut stick_y = 0i32;
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8()
        != 0
    {
        stick_x = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(input),
                crate::word_as(0u32),
                crate::word_as(7u32)
            )
        )
        .into_ret()
        .i32();
        stick_y = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(input),
                crate::word_as(0u32),
                crate::word_as(8u32)
            )
        )
        .into_ret()
        .i32();
    }
    if !skip_controls {
        if e.get(this, PlayerCharacter::b3rdPerson) {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            e.vcall(acquire, 0xd4, &args![this]);
        }
        let bits = typed_call!(
            crate::ai::FAMILY,
            0x0088_46e0,
            crate::ai::actor_frame::mover_flags(e, crate::word_as(this))
        )
        .into_ret()
        .u32() as u16;
        e.mem.set_u16(flags, bits & 0xcc00);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0094_45b0,
                crate::ai::player_character::fn_009445b0(
                    e,
                    crate::word_as(this),
                    crate::word_as(time_step),
                    crate::word_as(false),
                    crate::word_as(Ptr::<()>::new(flags)),
                    crate::word_as(0)
                )
            )
            .into_ret()
            .u8();
        }
        let heading = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
        e.set_global(LAST_HEADING, heading);
        let pitch = typed_call!(
            crate::ai::FAMILY,
            0x0093_1d70,
            crate::ai::movement::looking(e, crate::word_as(this))
        )
        .into_ret()
        .f32();
        e.set_global(LAST_PITCH, pitch);
        let player = e.global::<u32>(PLAYER_SINGLETON);
        let player_process = e.mem.u32(player + ACTOR_CURRENT_PROCESS);
        if e.vcall(player_process, 0x22c, &args![]).u32() != 0 {
            let player_process = e.mem.u32(player + ACTOR_CURRENT_PROCESS);
            e.vcall(player_process, 0x234, &args![]);
        }
        let player_process = e.mem.u32(player + ACTOR_CURRENT_PROCESS);
        if e.vcall(player_process, 0x20c, &args![]).u32() != 0 {
            let player_process = e.mem.u32(player + ACTOR_CURRENT_PROCESS);
            e.vcall(player_process, 0x214, &args![]);
        }
        // The weapon draw button.
        if button_state(e, input, 7, 1) || button_state(e, input, 7, 0) {
            if typed_call!(
                crate::game_update::FAMILY,
                0x005a_03f0,
                crate::game_update::readers::controls_disabled(
                    e,
                    crate::word_as(this),
                    crate::word_as(8u32)
                )
            )
            .into_ret()
            .u8()
                == 0
            {
                let timer = e.global::<f32>(DRAW_BUTTON_TIMER);
                e.set_global(DRAW_BUTTON_TIMER, (timer as f64 + time_step as f64) as f32);
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0088_43a0,
                    crate::ai::actor_core_packages::can_move(e, crate::word_as(this))
                )
                .into_ret()
                .u8()
                    != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x008a_7570,
                        crate::ai::actor_steps::anim_action(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32()
                        == 0xffff_ffff
                {
                    draw_button_held(e, this, weapon_kind);
                }
            }
        } else if !button_state(e, input, 7, 2) {
            e.set_global(DRAW_BUTTON_TIMER, 0.0f32);
            e.mem.set_u8(DRAW_INPUT_HANDLED, 0);
        }
        // The auto-move toggle.
        if button_state(e, input, 0xb, 1) {
            let toggled = !e.get(this, PlayerCharacter::bAutoMove);
            e.set(this, PlayerCharacter::bAutoMove, toggled);
        }
        if e.get(this, PlayerCharacter::bAutoMove) {
            if button_state(e, input, 0, 0)
                || button_state(e, input, 1, 0)
                || button_state(e, input, 3, 0)
                || button_state(e, input, 2, 0)
            {
                e.set(this, PlayerCharacter::bAutoMove, false);
            } else {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4280,
                    crate::game_update::controls::set_control_held(
                        e,
                        crate::word_as(input),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        // The sneak toggle.
        let mut sneak_pressed = false;
        if button_state(e, input, 8, 1) {
            sneak_toggle(e, this, flags, frame + INPUT_SOUND_HANDLE);
            sneak_pressed = true;
        }
        // The movement axes from the camera matrix.
        let cell = typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            crate::game_update::readers::first_child(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        let matrix = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(cell))
        )
        .into_ret()
        .u32();
        for i in 0..9 {
            let word = e.mem.u32(matrix + 4 * i);
            e.mem.set_u32(frame + INPUT_MATRIX + 4 * i, word);
        }
        let position = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(this))
        )
        .addr();
        let position = read_words(e, position);
        let forward = frame + INPUT_AXIS_FORWARD;
        let side = frame + INPUT_AXIS_SIDE;
        let unit_x = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, frame + INPUT_SCRATCH_POINT, 1.0f32, 0.0f32, 0.0f32)
        );
        let unit_x = read_words(e, unit_x);
        for (i, word) in unit_x.iter().enumerate() {
            e.mem.set_u32(side + 4 * i as u32, *word);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f50,
            crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                e,
                crate::word_as(frame + INPUT_MATRIX),
                crate::word_as(1u32),
                crate::word_as(forward)
            )
        );
        if typed_call!(
            crate::game_update::FAMILY,
            0x0050_d4a0,
            crate::game_update::readers::flag_10(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            == 0
        {
            e.mem.set_f32(forward + 8, 0.0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(forward))
            );
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9f50,
                crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                    e,
                    crate::word_as(frame + INPUT_MATRIX),
                    crate::word_as(0u32),
                    crate::word_as(side)
                )
            );
        }
        let mut drop_held = false;
        if e.get(this, PlayerCharacter::eGrabType) == 2 {
            drop_held = e.call(0x0096_13c0, &args![this, time_step]).u8() != 0;
        }
        // The analog axes 7 and 8 (the camera stick and the move stick).
        if stick_x != 0 {
            if stick_x > 0 {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4280,
                    crate::game_update::controls::set_control_held(
                        e,
                        crate::word_as(input),
                        crate::word_as(3u32)
                    )
                );
            } else if stick_x < 0 {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4280,
                    crate::game_update::controls::set_control_held(
                        e,
                        crate::word_as(input),
                        crate::word_as(2u32)
                    )
                );
            }
            let size = typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(stick_x))
            )
            .into_ret()
            .i32();
            let scale = setting_float(e, 0x011e_0964);
            e.set_global(TURN_SPEED, (scale as f64 * size as f64) as f32);
            if e.global::<f32>(TURN_SPEED) as f64 > e.global::<f64>(0x0101_6ff0) {
                let limit = e.global::<f32>(0x0101_6088);
                e.set_global(TURN_SPEED, limit);
            }
        }
        let size_y = typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(stick_y))
        )
        .into_ret()
        .i32();
        let size_x = typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(stick_x))
        )
        .into_ret()
        .i32();
        if size_y < size_x {
            let size_x = typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(stick_x))
            )
            .into_ret()
            .i32();
            let factor = (x87_step(size_x as f64) * e.global::<f64>(0x0108_b048)).value();
            e.set_global(MOVE_SPEED_FACTOR, factor as f32);
            if stick_x < 0 {
                or_word(e, flags, 4);
            } else {
                or_word(e, flags, 8);
            }
        } else if stick_y != 0 {
            if stick_y < 0 {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4280,
                    crate::game_update::controls::set_control_held(
                        e,
                        crate::word_as(input),
                        crate::word_as(0u32)
                    )
                );
            } else if stick_y > 0 {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4280,
                    crate::game_update::controls::set_control_held(
                        e,
                        crate::word_as(input),
                        crate::word_as(1u32)
                    )
                );
            }
            let size_y = typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(stick_y))
            )
            .into_ret()
            .i32();
            let factor = (x87_step(size_y as f64) * e.global::<f64>(0x0108_b048)).value();
            e.set_global(MOVE_SPEED_FACTOR, factor as f32);
        }
        if e.global::<f32>(MOVE_SPEED_FACTOR) as f64 > e.global::<f64>(0x0101_2070) {
            e.set_global(MOVE_SPEED_FACTOR, 1.0f32);
        }
        let speed = typed_call!(
            crate::ai::FAMILY,
            0x008a_0b10,
            crate::ai::actor_p3::actor_get_current_speed(e, crate::word_as(this))
        )
        .into_ret()
        .f32();
        let factor = e.global::<f32>(MOVE_SPEED_FACTOR);
        let scaled = (speed as f64 * factor as f64) as f32;
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(side), crate::word_as(scaled))
        );
        let factor = e.global::<f32>(MOVE_SPEED_FACTOR);
        let scaled = (speed as f64 * factor as f64) as f32;
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(forward), crate::word_as(scaled))
        );
        let mover = e.mem.u32(at(this, 0x190));
        let word = e.mem.u16(flags) as u32;
        e.vcall(mover, 0xc, &args![word]);
        if sneak_pressed {
            typed_call!(
                crate::ai::FAMILY,
                0x0088_4f80,
                crate::ai::actor_p2_speed::clear_cached_speeds(e, crate::word_as(this))
            );
        }
        e.set(this, PlayerCharacter::b3rdPerson, true);
        let blocked = e.vcall(this.addr(), 0x230, &args![]).u8() != 0
            || e.vcall(this.addr(), 0x234, &args![]).u8() != 0
            || typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8960,
                crate::dispatch::refs::word_108(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != 0
            || typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                == 0xa
            || e.vcall(this.addr(), 0x214, &args![]).u32() != 0;
        if blocked
            || typed_call!(
                crate::game_update::FAMILY,
                0x005a_03f0,
                crate::game_update::readers::controls_disabled(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u8()
                != 0
        {
            let mover = e.mem.u32(at(this, 0x190));
            typed_call!(
                crate::ai::FAMILY,
                0x009e_a360,
                crate::ai::methods::playermover_clear_move_mode(
                    e,
                    crate::word_as(mover),
                    crate::word_as(0x33fu32),
                    crate::word_as(0u32)
                )
            );
        }
        if !blocked
            && typed_call!(
                crate::game_update::FAMILY,
                0x005a_03f0,
                crate::game_update::readers::controls_disabled(
                    e,
                    crate::word_as(this),
                    crate::word_as(8u32)
                )
            )
            .into_ret()
            .u8()
                == 0
        {
            if e.get(this, PlayerCharacter::eGrabType) == 2
                || e.get(this, PlayerCharacter::eGrabType) == 3
            {
                e.set_global(0x011e_07ac, 0u32);
                e.set_global(0x011e_07b0, 0.0f32);
            } else {
                aim_and_block_input(e, this, input, weapon_kind);
            }
            if button_state(e, input, 0xc, 1) && e.vcall(this.addr(), 0x358, &args![]).u8() == 0 {
                attack_input(e, this, input, flags);
            }
        }
        e.set(this, PlayerCharacter::b3rdPerson, true);
        e.vcall(this.addr(), 0x1e0, &args![]);
        let turn_speed = e.global::<f32>(TURN_SPEED);
        let move_speed = e.global::<f32>(MOVE_SPEED_FACTOR);
        typed_call!(
            crate::ai::FAMILY,
            0x0089_5110,
            crate::ai::actor_p3::actor_pick_animations(
                e,
                crate::word_as(this),
                crate::word_as(move_speed),
                crate::word_as(turn_speed)
            )
        );
        let actually = e
            .mem
            .u8(this.addr() + PlayerCharacter::bActually3rdPerson.off);
        e.mem
            .set_u8(this.addr() + PlayerCharacter::b3rdPerson.off, actually);
        if typed_call!(
            crate::game_update::FAMILY,
            0x005a_1e50,
            crate::game_update::readers::byte_658(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            != 0
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0094_df80,
                crate::ai::combat_behavior::playercharacter_update_setting_float_pointer(
                    e,
                    crate::word_as(this)
                )
            );
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_3ef0,
            crate::pathing::navmesh_loadsave::info_flag_10(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        let mover = e.mem.u32(at(this, 0x190));
        typed_call!(
            crate::game_update::FAMILY,
            0x009e_a570,
            crate::game_update::player_steps::set_side(
                e,
                crate::word_as(mover),
                crate::word_as(side)
            )
        );
        let mover = e.mem.u32(at(this, 0x190));
        e.vcall(mover, 0x14, &args![time_step]);
        activate_input(e, this, input, drop_held);
        if e.global::<u32>(0x011e_07ec) != 0 {
            let count = e.global::<u32>(0x011e_0be8);
            e.set_global(0x011e_0be8, count.wrapping_add(1));
            if count < 0x14 {
                let query = frame + INPUT_QUERY_POINT;
                for (i, word) in position.iter().enumerate() {
                    e.mem.set_u32(query + 4 * i as u32, *word);
                }
                let up = e.global::<f64>(0x0102_e430);
                let across = e.global::<f64>(0x0102_40c0);
                let z = (x87_step(e.mem.f32(query + 8) as f64) + up).value();
                e.mem.set_f32(query + 8, z as f32);
                let y = (x87_step(e.mem.f32(query + 4) as f64) + across).value();
                e.mem.set_f32(query + 4, y as f32);
                let x = (x87_step(e.mem.f32(query) as f64) + across).value();
                e.mem.set_f32(query, x as f32);
                let object = e.global::<u32>(0x011e_07ec);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_10f0,
                    crate::cell_refs::object_refr::fn_005610f0(
                        e,
                        crate::word_as(object),
                        crate::word_as(query)
                    )
                );
                let object = e.global::<u32>(0x011e_07ec);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_15d0,
                    crate::cell_refs::object_refr::fn_005615d0(
                        e,
                        crate::word_as(object),
                        crate::word_as(0x011f_426cu32)
                    )
                );
            }
        }
        if e.vcall(this.addr(), 0x22c, &args![0u32]).u8() == 0
            && e.vcall(this.addr(), 0x2e8, &args![]).u8() == 0
        {
            typed_call!(
                crate::ai::FAMILY,
                0x008c_3c40,
                crate::ai::actor_update::update_magic(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        let third_person = typed_call!(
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
        let first_person = typed_call!(
            crate::game_update::FAMILY,
            0x0095_0a60,
            crate::game_update::player_steps::animation(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        let regen = typed_call!(
            crate::game_update::FAMILY,
            0x0094_42a0,
            crate::game_update::player_steps::float_10c(e, crate::word_as(third_person))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::ai::FAMILY,
            0x0089_50f0,
            crate::ai::actor_p3::fn_008950f0(
                e,
                crate::word_as(first_person),
                crate::word_as(regen)
            )
        );
        let weight = typed_call!(
            crate::forms::FAMILY,
            0x0050_8070,
            crate::forms::fields::read_f32_at_110(e, crate::word_as(third_person))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::forms::FAMILY,
            0x004c_0c90,
            crate::forms::inventory_updates::inventorychanges_set_animation_minimum_double(
                e,
                crate::word_as(first_person),
                crate::word_as(weight)
            )
        );
        for _ in 0..2 {
            let flipped = !e.get(this, PlayerCharacter::b3rdPerson);
            e.set(this, PlayerCharacter::b3rdPerson, flipped);
            typed_call!(
                crate::ai::FAMILY,
                0x008d_3550,
                crate::ai::character::update(e, crate::word_as(this), crate::word_as(time_step))
            );
            let using_first = !e.get(this, PlayerCharacter::b3rdPerson);
            let animation = typed_call!(
                crate::game_update::FAMILY,
                0x0095_0a60,
                crate::game_update::player_steps::animation(
                    e,
                    crate::word_as(this),
                    crate::word_as(using_first as u32)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::game_update::FAMILY,
                0x0088_85e0,
                crate::game_update::player_steps::update_animation_movement(
                    e,
                    crate::word_as(this),
                    crate::word_as(animation),
                    crate::word_as(time_step)
                )
            );
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008b_a600,
            crate::ai::actor_step::pending_actions(e, crate::word_as(this))
        );
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        if e.vcall(process, 0x6b8, &args![]).u32() != 0 {
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            let flash = e.vcall(process, 0x6b8, &args![]).u32();
            typed_call!(
                crate::ai::FAMILY,
                0x009b_b080,
                crate::ai::actor_step::flash_update(
                    e,
                    crate::word_as(flash),
                    crate::word_as(time_step),
                    crate::word_as(this)
                )
            );
        }
    }
    if button_state(e, input, 0x19, 1) && e.mem.u8(0x011e_0be5) == 0 {
        e.mem.set_u8(0x011e_0be5, 1);
        let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
        typed_call!(
            crate::save::FAMILY,
            0x0085_09a0,
            crate::save::manager_ops::fn_008509a0(e, crate::word_as(manager))
        );
        e.mem.set_u8(0x011e_0be5, 0);
    }
    if button_state(e, input, 0x1a, 1) && e.mem.u8(0x011e_0be4) == 0 {
        e.mem.set_u8(0x011e_0be4, 1);
        let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
        typed_call!(
            crate::save::FAMILY,
            0x0085_09f0,
            crate::save::manager_ops::fn_008509f0(e, crate::word_as(manager))
        );
        e.mem.set_u8(0x011e_0be4, 0);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(guard))
    );
}
/// Size and offsets of the frame of [`player_character_update_ufo_camera`]:
/// the two rotation matrices and their product (36 bytes each), the move
/// vector, and two scratch points.
const UFO_FRAME_SIZE: u32 = 0xc0;
const UFO_MATRIX_Z: u32 = 0x00;
const UFO_MATRIX_X: u32 = 0x24;
const UFO_MATRIX_PRODUCT: u32 = 0x48;
const UFO_MOVE: u32 = 0x6c;
const UFO_SCRATCH: u32 = 0x78;
const UFO_ORIGIN: u32 = 0x84;

/// The exe's dead zone double (7849.0).
const DEAD_ZONE_DOUBLE: u32 = 0x0107_18f0;

/// Zeroes `value` when `|value|` (`00408820`, taking the integer as a float)
/// is not above the dead zone 7849.0 (the double at `010718f0`).
///
/// JIP LN NVSE's D04 (group GB's rows and handlers): `site` is the patched `FCOMP`'s operand
/// (`0x94A93C`, `0x94A95F` the look axes, `0x94AB59`, `0x94AB88` the move axes); with
/// `INSTALLED` (all four, GB's rows) the seam (no arguments) may answer the guest address of
/// the double to compare with (JIP's dead zones), else the exe's. One load while JIP is not
/// installed.
fn ufo_dead_zone(e: &mut Engine, value: i32, site: u32) -> i32 {
    let size = typed_call!(
        crate::animation::FAMILY,
        0x0040_8820,
        crate::animation::bone::abs_of(e, crate::word_as(value as f32))
    )
    .into_ret()
    .f64();
    let at = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(site, &[]).unwrap_or(DEAD_ZONE_DOUBLE)
    } else {
        DEAD_ZONE_DOUBLE
    };
    if size <= e.global::<f64>(at) {
        0
    } else {
        value
    }
}

// Typed from 0094a8c0
/// `PlayerCharacter::UpdateUFOCamera` (Xbox PDB): the free ("UFO") camera.
/// Reads the input (`00877720`): the look axes 9 and 10 (dead zone 7849) turn
/// `fUFOCameraHeading` and `fUFOCameraPitch` (scaled by the setting at
/// `011e0a6c`, and divided by 1500 / -1500 with the analog code
/// `004b71d0`), the pitch inverted by the byte setting `011e0a5c`. A heading
/// and a pitch rotation matrix are multiplied (`NiMatrix3::operator*`); the
/// move vector comes from the axes 7 and 8 (dead zone, over 32767, times 15)
/// or the direction keys (+-10 on y for buttons 0 and 1, on x for 3 and 2;
/// button 9 replaces it with `0045bb20(vector, 2.0)`); it is scaled by the
/// elapsed time since the last call (`00457fe0` milliseconds, at most one
/// second, times 10), rotated by the matrix (`004b4500`), scaled by the
/// setting `011e090c` and added to `UFOCameraPos`. The camera object
/// (`0045c670`) then gets the position, rotation and an update, and the
/// world space's terrain manager (`00586170`) is updated with
/// `UFOCameraPos` and 0xF, and its morph parameters.
///
/// The NiPoint3 and NiMatrix3 temporary constructor calls (`006815c0`, which
/// return their argument) are not translated.
pub fn player_character_update_ufo_camera(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    e.with_stack(UFO_FRAME_SIZE, |e, frame| {
        ufo_camera_in_frame(e, this, frame.addr());
    });
}

fn ufo_camera_in_frame(e: &mut Engine, this: Ptr<PlayerCharacter>, frame: u32) {
    let main = e.global::<u32>(MAIN_SINGLETON);
    let input = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(main))
    )
    .into_ret()
    .u32();
    let mut look_x;
    let mut look_y;
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8()
        != 0
    {
        look_x = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(input),
                crate::word_as(0u32),
                crate::word_as(9u32)
            )
        )
        .into_ret()
        .i32();
        look_y = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(input),
                crate::word_as(0u32),
                crate::word_as(0xau32)
            )
        )
        .into_ret()
        .i32();
        look_x = ufo_dead_zone(e, look_x, 0x0094_a93c);
        look_y = ufo_dead_zone(e, look_y, 0x0094_a95f);
    } else {
        look_x = e.call(0x00a2_39e0, &args![input, 1u32]).i32();
        look_y = e.call(0x00a2_39e0, &args![input, 2u32]).i32();
    }
    let invert = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(0x011e_0a5cu32))
    )
    .into_ret()
    .u32();
    if e.mem.u8(invert) != 0 {
        look_y = look_y.wrapping_neg();
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8()
        != 0
    {
        let heading_step = (x87_step(setting_float(e, 0x011e_0a6c) as f64) * look_x as f64
            / e.global::<f64>(0x0107_37c8))
        .value();
        let heading = e.get(this, PlayerCharacter::fUFOCameraHeading);
        e.set(
            this,
            PlayerCharacter::fUFOCameraHeading,
            (x87_step(heading_step) + heading as f64).single(),
        );
        let pitch_step = (x87_step(setting_float(e, 0x011e_0a6c) as f64) * look_y as f64
            / e.global::<f64>(0x0108_b0a8))
        .value();
        let pitch = e.get(this, PlayerCharacter::fUFOCameraPitch);
        e.set(
            this,
            PlayerCharacter::fUFOCameraPitch,
            (x87_step(pitch_step) + pitch as f64).single(),
        );
    } else {
        let heading_step = (x87_step(setting_float(e, 0x011e_0a6c) as f64) * look_x as f64).value();
        let heading = e.get(this, PlayerCharacter::fUFOCameraHeading);
        e.set(
            this,
            PlayerCharacter::fUFOCameraHeading,
            (heading_step + heading as f64) as f32,
        );
        let pitch_step = (x87_step(setting_float(e, 0x011e_0a6c) as f64) * look_y as f64).value();
        let pitch = e.get(this, PlayerCharacter::fUFOCameraPitch);
        e.set(
            this,
            PlayerCharacter::fUFOCameraPitch,
            (pitch_step + pitch as f64) as f32,
        );
    }
    let matrix_z = frame + UFO_MATRIX_Z;
    let matrix_x = frame + UFO_MATRIX_X;
    let product = frame + UFO_MATRIX_PRODUCT;
    let heading = e.get(this, PlayerCharacter::fUFOCameraHeading);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(matrix_z),
            crate::word_as(heading)
        )
    );
    let pitch = e.get(this, PlayerCharacter::fUFOCameraPitch);
    typed_call!(
        crate::forms::FAMILY,
        0x0052_4ac0,
        crate::forms::impact_records::nimatrix3_make_x_rotation(
            e,
            crate::word_as(matrix_x),
            crate::word_as(pitch)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(matrix_z),
            crate::word_as(product),
            crate::word_as(matrix_x)
        )
    );
    let movement = frame + UFO_MOVE;
    for i in 0..3 {
        let word = e.mem.u32(ZERO_VECTOR + 4 * i);
        e.mem.set_u32(movement + 4 * i, word);
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8()
        != 0
    {
        let mut stick_x = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(input),
                crate::word_as(0u32),
                crate::word_as(7u32)
            )
        )
        .into_ret()
        .i32();
        let mut stick_y = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(input),
                crate::word_as(0u32),
                crate::word_as(8u32)
            )
        )
        .into_ret()
        .i32();
        stick_x = ufo_dead_zone(e, stick_x, 0x0094_ab59);
        let range = e.global::<f64>(0x0102_9790);
        let move_x = (x87_step(stick_x as f64) / range).single();
        stick_y = ufo_dead_zone(e, stick_y, 0x0094_ab88);
        let move_y = (x87_step(stick_y as f64) / range).single();
        let speed = e.global::<f64>(0x0101_5a38);
        let x = (x87_step(move_x as f64) * speed + e.mem.f32(movement) as f64).single();
        e.mem.set_f32(movement, x);
        let y = (x87_step(move_y as f64) * speed + e.mem.f32(movement + 4) as f64).single();
        e.mem.set_f32(movement + 4, y);
    } else {
        let step = e.global::<f64>(0x0102_0758);
        if button_state(e, input, 0, 0) {
            let y = (x87_step(e.mem.f32(movement + 4) as f64) + step).single();
            e.mem.set_f32(movement + 4, y);
        }
        if button_state(e, input, 1, 0) {
            let y = (x87_step(e.mem.f32(movement + 4) as f64) - step).single();
            e.mem.set_f32(movement + 4, y);
        }
        if button_state(e, input, 3, 0) {
            let x = (x87_step(e.mem.f32(movement) as f64) + step).single();
            e.mem.set_f32(movement, x);
        }
        if button_state(e, input, 2, 0) {
            let x = (x87_step(e.mem.f32(movement) as f64) - step).single();
            e.mem.set_f32(movement, x);
        }
        if button_state(e, input, 9, 0) {
            let factor = e.global::<f32>(0x0101_62c0);
            let scaled = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(movement),
                    crate::word_as(frame + UFO_ORIGIN),
                    crate::word_as(factor)
                )
            )
            .addr();
            let words = read_words(e, scaled);
            for (i, word) in words.iter().enumerate() {
                e.mem.set_u32(movement + 4 * i as u32, *word);
            }
        }
    }
    let now = typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    )
    .into_ret()
    .u32();
    let mut elapsed = 0.0f32;
    let last = e.global::<u32>(0x011e_0bf8);
    if last != 0 {
        elapsed = (x87_step(now.wrapping_sub(last) as f64) / e.global::<f64>(0x0101_7b70)).single();
        elapsed = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(elapsed), crate::word_as(1.0f32))
        )
        .into_ret()
        .f32();
    }
    e.set_global(0x011e_0bf8, now);
    let scale = (x87_step(elapsed as f64) * e.global::<f64>(0x0102_0758)).single();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(movement), crate::word_as(scale))
    );
    let rotated = typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4500,
        crate::dispatch::math::rotate(
            e,
            crate::word_as(product),
            crate::word_as(frame + UFO_ORIGIN),
            crate::word_as(movement)
        )
    )
    .addr();
    let words = read_words(e, rotated);
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(movement + 4 * i as u32, *word);
    }
    let speed = setting_float(e, 0x011e_090c);
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(movement), crate::word_as(speed))
    );
    let position = member(this, PlayerCharacter::UFOCameraPos);
    typed_call!(
        crate::pathing::FAMILY,
        0x0063_c8a0,
        crate::pathing::point::add_to(e, crate::word_as(position), crate::word_as(movement))
    );
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let node = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    let node = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(node),
            crate::word_as(product)
        )
    );
    let scratch = frame + UFO_SCRATCH;
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(scratch),
            crate::word_as(0.0f32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let node = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(scratch))
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        )
        .into_ret()
        .u32()
            != 0
        {
            let world_space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            let terrain = typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(
                    e,
                    crate::word_as(world_space)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_ca90,
                crate::distant_terrain::terrain_manager::update(
                    e,
                    crate::word_as(terrain),
                    crate::word_as(position),
                    crate::word_as(0xfu32)
                )
            );
            let world_space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            let terrain = typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(
                    e,
                    crate::word_as(world_space)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_cdb0,
                crate::distant_terrain::terrain_manager::update_morph_parameters(
                    e,
                    crate::word_as(terrain),
                    crate::word_as(position)
                )
            );
        }
    }
}

/// Globals of the attack input code: the queued attack (`011e07ac`: 0 none,
/// 1 normal, 2 power), the hold timer of a pending attack (`011e07b0`, float),
/// the latch bytes `011e07a9` (button consumed) and `011e07aa` (repeat), the
/// byte `011e0783`, the VATS attack delay counter (`011e0bf4`) and the word
/// `011e0bf0`; and the `CombatDialogueManager` (`011f1708`).
const ATTACK_QUEUED: u32 = 0x011e_07ac;
const ATTACK_HOLD_TIMER: u32 = 0x011e_07b0;
const ATTACK_BUTTON_LATCH: u32 = 0x011e_07a9;
const ATTACK_REPEAT_LATCH: u32 = 0x011e_07aa;
const ATTACK_RELEASE_BYTE: u32 = 0x011e_0783;
const VATS_ATTACK_DELAY: u32 = 0x011e_0bf4;
const ATTACK_COUNTER: u32 = 0x011e_0bf0;
const COMBAT_DIALOGUE_MANAGER: u32 = 0x011f_1708;

/// Whether the player's burst ends for want of ammunition (`00948310`, `0x94928F`: the magazine
/// entry's count, +4 through `00726070`, is 0).
fn burst_magazine_empty(e: &mut Engine, magazine: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, magazine)) == 0
}

/// The weapon's current ammunition for the player's attack (`00948310`, `0x9492B5`, `00525980`).
fn current_ammo_or_godmode(e: &mut Engine, weapon: u32, player: u32) -> u32 {
    e.call(0x0052_5980, &args![weapon, player]).u32()
}

/// The vanity camera's gamepad test after its turn is added (`009445b0`, `0x945D53`: `004b71d0`).
fn vanity_turn_gamepad_test(e: &mut Engine) -> bool {
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8()
        != 0
}

/// The vanity camera's pitch rotation in `PlayerCharacter::UpdateCamera` (`0x94B521`,
/// `NiMatrix3::MakeXRotation` `00524ac0`).
fn vanity_pitch_rotation(e: &mut Engine, matrix: u32, angle: f32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0052_4ac0,
        crate::forms::impact_records::nimatrix3_make_x_rotation(
            e,
            crate::word_as(matrix),
            crate::word_as(angle)
        )
    );
}

fn process_flag(e: &mut Engine, this: Ptr<PlayerCharacter>, slot: u32) -> bool {
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    e.vcall(process, slot, &args![]).u8() != 0
}

/// The animation group word of animation `animation` in slot `slot`
/// (`004301b0`).
fn animation_group(e: &mut Engine, animation: u32, slot: u32) -> u32 {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0043_01b0,
        crate::extra_data::objects::sequence_word(
            e,
            crate::word_as(animation),
            crate::word_as(slot)
        )
    )
    .into_ret()
    .u16() as u32
}

/// The attack animation group `0051f5f0` gives for the weapon, or `None`
/// without a weapon or when it gives 0xFF.
fn weapon_attack_group(e: &mut Engine, weapon: u32) -> Option<u32> {
    if weapon != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0051_f5f0,
            crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))
        )
        .into_ret()
        .u32()
            != 0xff
    {
        Some(
            typed_call!(
                crate::forms::FAMILY,
                0x0051_f5f0,
                crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32(),
        )
    } else {
        None
    }
}

/// The attack group for the animation type `00495e40` reports for
/// animation `animation`: the types 0x33 to 0x38 give 0x26, 0x2C, 0x32, 0x38,
/// 0x3E and 0x44, type 0x6C gives 0x1A, and any other the weapon's own group
/// or 0x20.
fn typed_attack_group(e: &mut Engine, animation: u32, weapon: u32) -> u32 {
    let kind = typed_call!(
        crate::animation::FAMILY,
        0x0049_5e40,
        crate::animation::anim_object::text_key_after_a(
            e,
            crate::word_as(animation),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u8() as i8 as i32;
    match kind {
        0x33 => 0x26,
        0x34 => 0x2c,
        0x35 => 0x32,
        0x36 => 0x38,
        0x37 => 0x3e,
        0x38 => 0x44,
        0x6c => 0x1a,
        _ => weapon_attack_group(e, weapon).unwrap_or(0x20),
    }
}

/// An entry point value of the player (`BGSEntryPoint::HandleEntryPoint`
/// with the entry point `entry` and the player, starting from 0.0).
fn entry_point_value(e: &mut Engine, entry: u32) -> f32 {
    let player = e.global::<u32>(PLAYER_SINGLETON);
    e.with_stack(4, |e, value| {
        e.mem.set_f32(value.addr(), 0.0);
        e.call(0x005e_58f0, &args![entry, player, value]);
        e.mem.f32(value.addr())
    })
}

/// The VATS part of [`fn_00948310`] (mode 4): clears the queued attack,
/// gets the current action (`009c71c0`) and, when no delay is counting down
/// (`011e0bf4`, which it decrements), the action is an attack
/// (`ActionPoints::IsAttackAction`, byte `+8` set, `+6` and `+0x24` clear) and
/// the animation and weapon conditions hold, sets the delay to 3, presses
/// button 4 (`00a24280`) and decrements the action's counter byte (`+8`) for
/// the action kinds 0, 1, 2, 0x10, 0x11, 0x14 and 0x15. Returns the action.
fn vats_attack_step(e: &mut Engine, anim0: u32, input: u32, weapon: u32) -> u32 {
    e.set_global(ATTACK_QUEUED, 0u32);
    let action = typed_call!(
        crate::ai::FAMILY,
        0x009c_71c0,
        crate::ai::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
    )
    .into_ret()
    .u32();
    let delay = e.global::<u32>(VATS_ATTACK_DELAY);
    if delay != 0 {
        e.set_global(VATS_ATTACK_DELAY, delay.wrapping_sub(1));
        return action;
    }
    if action == 0 {
        return action;
    }
    let kind = e.mem.u32(action);
    if typed_call!(
        crate::forms::FAMILY,
        0x0066_dde0,
        crate::forms::actionpoints::action_points_is_attack_action(e, crate::word_as(kind))
    )
    .into_ret()
    .u8()
        == 0
        || e.mem.u8(action + 8) == 0
        || e.mem.u8(action + 6) != 0
        || e.mem.u8(action + 0x24) != 0
    {
        return action;
    }
    let melee = weapon != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
        )
        .into_ret()
        .u8()
            != 0;
    if !melee {
        let group = animation_group(e, anim0, 4);
        if typed_call!(
            crate::animation::FAMILY,
            0x005f_2440,
            crate::animation::anim_group::type_of(e, crate::word_as(group))
        )
        .into_ret()
        .i32()
            != 0x11
        {
            let group = animation_group(e, anim0, 4);
            if typed_call!(
                crate::animation::FAMILY,
                0x005f_2440,
                crate::animation::anim_group::type_of(e, crate::word_as(group))
            )
            .into_ret()
            .i32()
                != 0x14
            {
                return action;
            }
        }
        let current = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(anim0),
                crate::word_as(4u32)
            )
        )
        .addr();
        if typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(current))
        )
        .into_ret()
        .u32()
            != 1
        {
            return action;
        }
        for slot in [5u32, 6u32] {
            if typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(anim0),
                    crate::word_as(slot)
                )
            )
            .addr()
                != 0
            {
                let other = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(anim0),
                        crate::word_as(slot)
                    )
                )
                .addr();
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0080_41a0,
                    crate::ai::actor_frame::generic_location(e, crate::word_as(other))
                )
                .into_ret()
                .u32()
                    != 1
                {
                    return action;
                }
            }
        }
    }
    let mut allowed = false;
    let mut check_idle = false;
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
            e,
            crate::word_as(VATS_OBJECT)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        check_idle = true;
    } else if (weapon != 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x0064_50c0,
            crate::game_update::readers::is_melee(e, crate::word_as(weapon))
        )
        .into_ret()
        .u8()
            == 0)
        || typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(VATS_OBJECT))
        )
        .into_ret()
        .u32()
            == 0
    {
        allowed = true;
    } else {
        let procedure = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(VATS_OBJECT))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0058_d630,
            crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(procedure))
        )
        .into_ret()
        .u8()
            == 0
        {
            allowed = true;
        } else {
            let distance = typed_call!(
                crate::ai::FAMILY,
                0x004a_7bd0,
                crate::ai::records::virtual_actor_path_handler_get_distance_traveled(
                    e,
                    crate::word_as(VATS_OBJECT)
                )
            )
            .into_ret()
            .f64();
            if distance <= 0.0 {
                check_idle = true;
            } else {
                allowed = true;
            }
        }
    }
    if check_idle
        && typed_call!(
            crate::animation::FAMILY,
            0x0049_81f0,
            crate::animation::special::special_idle_loaded(e, crate::word_as(anim0))
        )
        .into_ret()
        .u8()
            != 0
    {
        let part = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(VATS_OBJECT)
            )
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::animation::FAMILY,
            0x0049_8d30,
            crate::animation::special::special_idle_working(
                e,
                crate::word_as(anim0),
                crate::word_as(part)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            allowed = true;
        }
    }
    if !allowed {
        return action;
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4280,
        crate::game_update::controls::set_control_held(
            e,
            crate::word_as(input),
            crate::word_as(4u32)
        )
    );
    if weapon != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
        )
        .into_ret()
        .u8()
            != 0
    {
        return action;
    }
    e.set_global(VATS_ATTACK_DELAY, 3u32);
    match e.mem.u32(action) {
        0 | 1 | 2 | 0x10 | 0x11 | 0x14 | 0x15 => {
            let count = e.mem.u8(action + 8);
            e.mem.set_u8(action + 8, count.wrapping_sub(1));
        }
        _ => {}
    }
    action
}

/// The "queued attack" branch of [`fn_00948310`] (`011e07ac` nonzero): picks
/// the attack group for the queued attack from the current animation
/// (attack, power attack), the process flags (slots `0x1B0`, `0x1A8`,
/// `0x1B4`, `0x1AC`) and the weapon; returns the new group or `group`
/// unchanged.
fn queued_attack_group(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    anim0: u32,
    weapon: u32,
    group: u32,
) -> u32 {
    let mut group = group;
    let queued = e.global::<u32>(ATTACK_QUEUED);
    let current = animation_group(e, anim0, 4);
    if typed_call!(
        crate::animation::FAMILY,
        0x005f_2540,
        crate::animation::anim_group::is_attack(e, crate::word_as(current))
    )
    .into_ret()
    .u8()
        != 0
    {
        let current = animation_group(e, anim0, 4);
        if typed_call!(
            crate::animation::FAMILY,
            0x005f_2670,
            crate::animation::anim_group::category_6(e, crate::word_as(current))
        )
        .into_ret()
        .u8()
            != 0
        {
            return group;
        }
        if process_flag(e, this, 0x1b0) {
            let action = typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let held = action == 5
                || typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7570,
                    crate::ai::actor_steps::anim_action(e, crate::word_as(this))
                )
                .into_ret()
                .u32()
                    == 6;
            if held
                && typed_call!(
                    crate::interface::FAMILY,
                    0x0070_f490,
                    crate::interface::interface_manager::fn_0070f490(
                        e,
                        crate::word_as(anim0),
                        crate::word_as(4u32)
                    )
                )
                .into_ret()
                .i32()
                    <= 2
            {
                return group;
            }
            if let Some(found) = weapon_attack_group(e, weapon) {
                group = found;
            } else if process_flag(e, this, 0x1a8) || process_flag(e, this, 0x1b4) {
                group = 0x72;
            } else if process_flag(e, this, 0x1ac) {
                group = 0x66;
            }
            e.set(this, PlayerCharacter::fProjectileReleaseTimer, 0.0);
        } else if typed_call!(
            crate::interface::FAMILY,
            0x0070_f490,
            crate::interface::interface_manager::fn_0070f490(
                e,
                crate::word_as(anim0),
                crate::word_as(4u32)
            )
        )
        .into_ret()
        .i32()
            == 3
        {
            if queued == 1 {
                group = typed_attack_group(e, anim0, weapon);
            } else if queued == 2 {
                group = 0x5c;
            }
        }
    } else if process_flag(e, this, 0x1b0) {
        let action = typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if action != 4
            || typed_call!(
                crate::interface::FAMILY,
                0x0070_f490,
                crate::interface::interface_manager::fn_0070f490(
                    e,
                    crate::word_as(anim0),
                    crate::word_as(4u32)
                )
            )
            .into_ret()
            .i32()
                > 2
        {
            if let Some(found) = weapon_attack_group(e, weapon) {
                group = found;
            } else if process_flag(e, this, 0x1a8) || process_flag(e, this, 0x1b4) {
                group = 0x72;
            } else {
                group = 0x66;
            }
            e.set(this, PlayerCharacter::fProjectileReleaseTimer, 0.0);
        }
    } else if queued == 1 {
        group = weapon_attack_group(e, weapon).unwrap_or(0x20);
    } else if queued == 2 {
        group = 0x5c;
    }
    group
}

/// A new press of the attack button while the actor is reloading (animation
/// action 0x11): returns false (the whole function returns 0) when the
/// magazine item (process slot `0x14C`) is empty. Otherwise it works out the
/// stance and direction from the movement bits (`008846e0`), queues the
/// equip of the next round (`Actor::QueueEquipObject`) while the clip
/// (`GetFormClipRounds`) is not full and the player carries enough
/// (`InventoryChanges::GetObjectCount`), then picks the reload animation
/// (`TESAnimGroup::AnimGroup`, `Animation::PickBestAnimation`) and plays it
/// (`Animation::PlayGroup`), sets the anim action (`Actor::SetAnimAction`)
/// and calls slot `0x4B0` of the player.
fn reload_attack(e: &mut Engine, this: Ptr<PlayerCharacter>, anim0: u32, weapon: u32) -> bool {
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    let magazine = e.vcall(process, 0x14c, &args![]).u32();
    if magazine != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, magazine)) == 0 {
        return false;
    }
    let bits = typed_call!(
        crate::ai::FAMILY,
        0x0088_46e0,
        crate::ai::actor_frame::mover_flags(e, crate::word_as(this))
    )
    .into_ret()
    .u32() as u16;
    let mut stance = 0u32;
    if bits & 0x800 != 0 {
        stance = 2;
    } else if bits & 0x2000 != 0 {
        stance = 3;
    } else if bits & 0x400 != 0 {
        stance = 1;
    }
    let mut direction = 0xffu32;
    if bits & 0x200 != 0 {
        if bits & 1 != 0 {
            direction = 7;
        } else if bits & 2 != 0 {
            direction = 8;
        } else if bits & 4 != 0 {
            direction = 9;
        } else if bits & 8 != 0 {
            direction = 10;
        }
    } else if bits & 1 != 0 {
        direction = 3;
    } else if bits & 2 != 0 {
        direction = 4;
    } else if bits & 4 != 0 {
        direction = 5;
    } else if bits & 8 != 0 {
        direction = 6;
    }
    let mut next = 0i32;
    let mut capacity = 0i32;
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    let magazine = e.vcall(process, 0x14c, &args![]).u32();
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    let equipped = e.vcall(process, 0x148, &args![]).u32();
    let changes = typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if equipped != 0 {
        let modified = e.call(0x004b_da70, &args![equipped, 2u32]).u8();
        capacity = typed_call!(
            crate::forms::FAMILY,
            0x004f_e160,
            crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                e,
                crate::word_as(weapon),
                crate::word_as(modified as u32)
            )
        )
        .into_ret()
        .i32();
    }
    let mut carried = 0i32;
    if changes != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, magazine));
        carried = typed_call!(
            crate::dispatch::FAMILY,
            0x004c_8f30,
            crate::dispatch::refs::item_count(e, crate::word_as(changes), crate::word_as(item))
        )
        .into_ret()
        .i32();
    }
    if magazine != 0 {
        next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, magazine))
            .into_ret()
            .i32()
            .wrapping_add(1);
    }
    if magazine != 0 && next <= carried && next < capacity {
        let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, magazine));
        typed_call!(
            crate::ai::FAMILY,
            0x0088_c650,
            crate::ai::actor_p2_equip::queue_equip_object(
                e,
                crate::word_as(this),
                crate::word_as(item),
                crate::word_as(next),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    let rapid = typed_call!(
        crate::ai::FAMILY,
        0x008b_a3e0,
        crate::ai::actor_step::back_pack_test(e, crate::word_as(this))
    )
    .into_ret()
    .u8()
        != 0
        || typed_call!(
            crate::ai::FAMILY,
            0x008b_a410,
            crate::ai::actor_step::power_armor_test(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            != 0;
    let group = typed_call!(
        crate::animation::FAMILY,
        0x005f_2370,
        crate::animation::anim_group::pack(
            e,
            crate::word_as(stance),
            crate::word_as(0u32),
            crate::word_as(direction),
            crate::word_as(rapid as u32)
        )
    )
    .into_ret()
    .u16();
    let pick = typed_call!(
        crate::animation::FAMILY,
        0x0049_5740,
        crate::animation::anim_object::pick_best_animation(
            e,
            crate::word_as(anim0),
            crate::word_as(group as u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u16();
    if pick != 0xff {
        let player_animation = typed_call!(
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
                crate::word_as(player_animation),
                crate::word_as(pick as u32),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(4u32)
            )
        );
        let player_animation = typed_call!(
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
        let object = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(player_animation),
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
                crate::word_as(0xffff_ffffu32),
                crate::word_as(object)
            )
        );
        e.vcall(this.addr(), 0x4b0, &args![pick as u32, 1u32]);
    }
    true
}

/// A new press of the attack button for a non-melee weapon with an attack
/// animation underway that is not a power attack: queues the next attack
/// (`011e07ac` = 1) unless the weapon has no ammunition (`GetCurrentAmmo` 0
/// and `00474a80` of its ammo list false) or, with ammunition, unless the
/// animation (`00598040`, `0094a070`, `00495e40`) still has time to run.
fn queue_next_attack(e: &mut Engine, anim0: u32, weapon: u32) {
    if weapon == 0 {
        e.set_global(ATTACK_QUEUED, 1u32);
        return;
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    let ammo = e.call(0x0052_5980, &args![weapon, player]).u32();
    let has_ammo = if ammo != 0 {
        true
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_4a80,
            crate::forms::bgsammoform::bgs_ammo_form_is_rock_it_launcher(
                e,
                crate::word_as(weapon + 0xa4)
            )
        )
        .into_ret()
        .u8()
            != 0
    };
    if !has_ammo {
        e.set_global(ATTACK_QUEUED, 1u32);
        return;
    }
    let current = typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(anim0),
            crate::word_as(4u32)
        )
    )
    .addr();
    let start = typed_call!(
        crate::forms::FAMILY,
        0x0059_8040,
        crate::forms::media::level_float(e, crate::word_as(current))
    )
    .into_ret()
    .f32();
    let current = typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(anim0),
            crate::word_as(4u32)
        )
    )
    .addr();
    let end = e.inline_helper().call(0x0094_a070, &args![current]).f32();
    let now = e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), 0.0);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_5e40,
            crate::animation::anim_object::text_key_after_a(
                e,
                crate::word_as(anim0),
                crate::word_as(slot)
            )
        );
        e.mem.f32(slot.addr())
    });
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_4b40,
        crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
    )
    .into_ret()
    .u8()
        == 0
        && (now <= start || ((end as f64 - start as f64) < 0.5))
    {
        e.set_global(ATTACK_QUEUED, 1u32);
    }
}

/// The reaction of the attack button for a non-queued attack (the
/// `GetFormClipRounds`-free path): the process flag `0x1A8` gives group
/// 0x72 and state 2, `0x1AC` group 0x66 and state 4, `0x1B4` group 0x72 and
/// state 3, each replaced by the weapon's own group and each telling
/// `00963eb0(state, 3.0, 0)` and setting the release timer to 10 in VATS
/// (mode 4) or 0; none of them gives group 0x20 (or the weapon's).
fn ranged_attack_reaction(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    weapon: u32,
    vats: bool,
    group: &mut u32,
) {
    let states: [(u32, u32, u32); 3] = [(0x1a8, 2, 0x72), (0x1ac, 4, 0x66), (0x1b4, 3, 0x72)];
    for (slot, state, default) in states {
        if process_flag(e, this, slot) {
            *group = weapon_attack_group(e, weapon).unwrap_or(default);
            let speed = e.global::<f32>(0x0101_7718);
            e.call(0x0096_3eb0, &args![this, state, speed, 0u32]);
            let timer = if vats {
                e.global::<f32>(0x0101_7b78)
            } else {
                0.0
            };
            e.set(this, PlayerCharacter::fProjectileReleaseTimer, timer);
            return;
        }
    }
    *group = weapon_attack_group(e, weapon).unwrap_or(0x20);
}

/// The held attack's burst end (`00948310`, the test at `0x94928F`): with a VATS action (`action`), a weapon
/// and its ammunition (`00525980`), the action's counter (+8) is cleared when the magazine entry
/// (the process' slot `0x14c`) holds no rounds ([`burst_magazine_empty`]).
fn end_burst_without_rounds(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    weapon: u32,
    action: u32,
    player: u32,
) {
    if action != 0 && weapon != 0 && e.call(0x0052_5980, &args![weapon, player]).u32() != 0 {
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        let magazine = e.vcall(process, 0x14c, &args![]).u32();
        if burst_magazine_empty(e, magazine) {
            e.mem.set_u8(action + 8, 0);
        }
    }
}

/// Whether the held weapon fires on (`00948310`, the "main" weapon cases after `0x9492B5`): with
/// no ammunition (`00525980`) for an automatic weapon (`00524b40`); else, with ammunition, while the
/// magazine entry (the process' slot `0x14c`) is there.
fn held_weapon_fires_on(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    weapon: u32,
    player: u32,
) -> bool {
    if weapon == 0 {
        return false;
    }
    let ammo = current_ammo_or_godmode(e, weapon, player);
    if ammo == 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
        )
        .into_ret()
        .u8()
            != 0
    {
        return true;
    }
    if e.call(0x0052_5980, &args![weapon, player]).u32() != 0 {
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        return e.vcall(process, 0x14c, &args![]).u32() != 0;
    }
    false
}

/// The attack button held (state 0) with the weapon out (slot `0x454`,
/// `008a6970`) and the latch clear: advances the projectile release timer
/// while charging a thrown or mine attack (process slots `0x1A8` / `0x1B4`
/// with action 5 or 6 early in its animation), clears the VATS action's
/// counter when the weapon has no rounds left, and for the "main" weapon
/// cases tells `00963eb0` and sets the group; then, unless the player is
/// blocked (slot `0x358`) and the hold timer passed the setting `011cdda8`,
/// queues the next attack (`011e07ac` 1 or 2) or the unarmed power attack
/// (group 0x5C).
#[allow(clippy::too_many_arguments)]
fn held_attack(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    anim0: u32,
    weapon: u32,
    action: u32,
    vats: bool,
    time_step: f32,
    ready: &mut bool,
    group: &mut u32,
) {
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if process_flag(e, this, 0x1a8) || process_flag(e, this, 0x1b4) {
        let state = typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let throwing = state == 5
            || typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                == 6;
        if throwing
            && typed_call!(
                crate::interface::FAMILY,
                0x0070_f490,
                crate::interface::interface_manager::fn_0070f490(
                    e,
                    crate::word_as(anim0),
                    crate::word_as(4u32)
                )
            )
            .into_ret()
            .i32()
                <= 2
        {
            let timer = e.get(this, PlayerCharacter::fProjectileReleaseTimer);
            e.set(
                this,
                PlayerCharacter::fProjectileReleaseTimer,
                (timer as f64 + time_step as f64) as f32,
            );
        }
    }
    end_burst_without_rounds(e, this, weapon, action, player);
    let main = held_weapon_fires_on(e, this, weapon, player);
    if main {
        let two = e.global::<f32>(0x0101_62c0);
        e.call(0x0096_3eb0, &args![this, 3u32, two, 0u32]);
        if typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
        )
        .into_ret()
        .u8()
            != 0
        {
            let mut ready_for_group = true;
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            let hand = e.vcall(process, 0x438, &args![this]).u8();
            let current = animation_group(e, anim0, 4);
            if typed_call!(
                crate::animation::FAMILY,
                0x005f_25d0,
                crate::animation::anim_group::category_9(e, crate::word_as(current))
            )
            .into_ret()
            .u8()
                == 0
            {
                *ready = true;
            } else {
                let step = typed_call!(
                    crate::interface::FAMILY,
                    0x0070_f490,
                    crate::interface::interface_manager::fn_0070f490(
                        e,
                        crate::word_as(anim0),
                        crate::word_as(4u32)
                    )
                )
                .into_ret()
                .i32();
                if step == 1 {
                    *ready = true;
                } else {
                    ready_for_group = false;
                }
            }
            if hand != 0 && ready_for_group {
                let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
                e.vcall(process, 0x43c, &args![hand as u32]);
                *group = typed_attack_group(e, anim0, weapon);
            }
        }
    } else {
        let speed = e.global::<f32>(0x0101_7718);
        if process_flag(e, this, 0x1a8) {
            e.call(0x0096_3eb0, &args![this, 2u32, speed, 0u32]);
        } else if process_flag(e, this, 0x1ac) {
            e.call(0x0096_3eb0, &args![this, 4u32, speed, 0u32]);
        } else if process_flag(e, this, 0x1b4) {
            e.call(0x0096_3eb0, &args![this, 3u32, speed, 0u32]);
        } else {
            let one_and_a_half = e.global::<f32>(0x0101_6088);
            e.call(0x0096_3eb0, &args![this, 1u32, one_and_a_half, 0u32]);
        }
        let current = animation_group(e, anim0, 4);
        if typed_call!(
            crate::animation::FAMILY,
            0x005f_2670,
            crate::animation::anim_group::category_6(e, crate::word_as(current))
        )
        .into_ret()
        .u8()
            == 0
            && e.global::<u32>(ATTACK_QUEUED) != 2
            && !process_flag(e, this, 0x1b0)
        {
            let timer = e.global::<f32>(ATTACK_HOLD_TIMER);
            e.set_global(ATTACK_HOLD_TIMER, (timer as f64 + time_step as f64) as f32);
        }
    }
    let _ = vats;
    let blocked = e.vcall(this.addr(), 0x358, &args![]).u8() != 0;
    if !blocked {
        let limit = setting_float(e, 0x011c_dda8);
        let held = e.global::<f32>(ATTACK_HOLD_TIMER);
        if (limit as f64) < held as f64 {
            if typed_call!(
                crate::dispatch::FAMILY,
                0x005a_2030,
                crate::dispatch::refs::byte_14d(e, crate::word_as(this))
            )
            .into_ret()
            .u8()
                != 0
            {
                e.set_global(ATTACK_QUEUED, 1u32);
            } else {
                let current = animation_group(e, anim0, 4);
                let mut power = false;
                if typed_call!(
                    crate::animation::FAMILY,
                    0x005f_2540,
                    crate::animation::anim_group::is_attack(e, crate::word_as(current))
                )
                .into_ret()
                .u8()
                    != 0
                {
                    let object = typed_call!(
                        crate::animation::FAMILY,
                        0x0049_1040,
                        crate::animation::anim_object::current_sequence_of_group(
                            e,
                            crate::word_as(anim0),
                            crate::word_as(4u32)
                        )
                    )
                    .addr();
                    let looping = e.call(0x0049_3800, &args![anim0, object]).f64();
                    if looping > 0.0 {
                        e.set_global(ATTACK_QUEUED, 2u32);
                        power = true;
                    }
                }
                if !power {
                    *group = 0x5c;
                }
            }
            e.set_global(ATTACK_HOLD_TIMER, 0.0f32);
        }
    }
}

/// Nothing pressed or held for the attack button (the last branch of the
/// button handling). The draw button (button 7) released (state 2) while the
/// weapon is out, with the draw timer (`011e07e0`) running and below the
/// setting `011cdfcc` and an item equipped (slot `0x148`), while the action
/// is none or the animation step is 3: for the RockIt launcher queues a menu
/// (`Interface::QueueMenuCreate`), otherwise re-equips the weapon (slot
/// `0x3EC`) when its ammunition regeneration rate (`00709430`) is not
/// positive; slot `0x6E0` is told 0. Otherwise a released attack animation
/// ends the attack (slot `0x6E0`) and sets the byte `011e0783` from the
/// animation step.
fn released_attack(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    input: u32,
    anim0: u32,
    weapon: u32,
    ready: &mut bool,
) {
    let draw_timer = e.global::<f32>(DRAW_BUTTON_TIMER);
    if button_state(e, input, 7, 2)
        && process_flag(e, this, 0x454)
        && draw_timer != 0.0
        && {
            let limit = setting_float(e, 0x011c_dfcc);
            (limit as f64) > e.global::<f32>(DRAW_BUTTON_TIMER) as f64
        }
        && {
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            e.vcall(process, 0x148, &args![]).u32() != 0
        }
    {
        let action = typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if action == 0xffff_ffff
            || typed_call!(
                crate::interface::FAMILY,
                0x0070_f490,
                crate::interface::interface_manager::fn_0070f490(
                    e,
                    crate::word_as(anim0),
                    crate::word_as(4u32)
                )
            )
            .into_ret()
            .i32()
                == 3
        {
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_4a80,
                crate::forms::bgsammoform::bgs_ammo_form_is_rock_it_launcher(
                    e,
                    crate::word_as(weapon.wrapping_add(0xa4))
                )
            )
            .into_ret()
            .u8()
                != 0
            {
                e.call(0x0070_9470, &args![1u32, 0u32, 0u32, 0u32, 4u32, 0u32]);
            } else {
                let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
                let item = e.vcall(process, 0x148, &args![]).u32();
                let modified = e.call(0x004b_da70, &args![item, 6u32]).u8();
                let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
                let item = e.vcall(process, 0x148, &args![]).u32();
                let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let rate = typed_call!(
                    crate::interface::FAMILY,
                    0x0070_9430,
                    crate::interface::control::tes_object_weap_get_ammo_regen_rate(
                        e,
                        crate::word_as(object),
                        crate::word_as(modified as u32)
                    )
                )
                .into_ret()
                .f64();
                if rate <= 0.0 {
                    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
                    let item = e.vcall(process, 0x148, &args![]).u32();
                    let modified = e.call(0x004b_da70, &args![item, 2u32]).u8();
                    e.vcall(
                        this.addr(),
                        0x3ec,
                        &args![weapon, 2u32, modified as u32, 0u32],
                    );
                }
            }
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            e.vcall(process, 0x6e0, &args![0u32]);
            *ready = false;
        }
        return;
    }
    let group = animation_group(e, anim0, 4);
    if typed_call!(
        crate::animation::FAMILY,
        0x005f_2540,
        crate::animation::anim_group::is_attack(e, crate::word_as(group))
    )
    .into_ret()
    .u8()
        != 0
        && (button_state(e, input, 4, 2) || {
            let held = button_state(e, input, 4, 0);
            !held
        })
    {
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        e.vcall(process, 0x6e0, &args![0u32]);
        *ready = false;
        let group = animation_group(e, anim0, 4);
        if typed_call!(
            crate::animation::FAMILY,
            0x005f_25d0,
            crate::animation::anim_group::category_9(e, crate::word_as(group))
        )
        .into_ret()
        .u8()
            != 0
        {
            let step = typed_call!(
                crate::interface::FAMILY,
                0x0070_f490,
                crate::interface::interface_manager::fn_0070f490(
                    e,
                    crate::word_as(anim0),
                    crate::word_as(4u32)
                )
            )
            .into_ret()
            .i32();
            e.mem.set_u8(ATTACK_RELEASE_BYTE, (step < 1) as u8);
        }
    }
}

/// The power attack group of [`fn_00948310`] (the group was 0x5C): with
/// `004997b0` false and one of the actor values 0x1D and 0x1E positive it
/// becomes the directional group 0x5D to 0x60 from the movement bits
/// (`008846e0`; 0x5D is replaced by the weapon's `0094a0a0` unless that is
/// 0xFF), and with `bound` (no weapon, or the bound weapon `0x2D`) the perk
/// groups 0x61, 0x62, 0x64 and 0x65 when the entry points 0x3D, 0x3E, 0x41
/// and 0x42 are positive. Otherwise, with `bound`, entry point 0x3F positive
/// gives 0x63. Returns the group.
fn power_attack_group(e: &mut Engine, this: Ptr<PlayerCharacter>, weapon: u32, bound: bool) -> u32 {
    let mut group = 0x5cu32;
    let mut directional = false;
    if typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(this))
    )
    .into_ret()
    .u8()
        == 0
    {
        let owner = this.addr().wrapping_add(ACTOR_VALUE_OWNER_BASE);
        if e.vcall(owner, 0xc, &args![0x1du32]).f64() > 0.0
            || e.vcall(owner, 0xc, &args![0x1eu32]).f64() > 0.0
        {
            directional = true;
        }
    }
    if directional {
        let bits = typed_call!(
            crate::ai::FAMILY,
            0x0088_46e0,
            crate::ai::actor_frame::mover_flags(e, crate::word_as(this))
        )
        .into_ret()
        .u32() as u16;
        if bits & 1 != 0 {
            group = 0x5d;
        } else if bits & 2 != 0 {
            group = 0x5e;
        } else if bits & 4 != 0 {
            group = 0x5f;
        } else if bits & 8 != 0 {
            group = 0x60;
        }
        if group == 0x5d
            && weapon != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0094_a0a0,
                crate::ai::operations::playercharacter_get_u8(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32()
                != 0xff
        {
            group = typed_call!(
                crate::ai::FAMILY,
                0x0094_a0a0,
                crate::ai::operations::playercharacter_get_u8(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32();
        }
        if bound {
            let forward = entry_point_value(e, 0x3d);
            let backward = entry_point_value(e, 0x3e);
            let left = entry_point_value(e, 0x41);
            let right = entry_point_value(e, 0x42);
            if group == 0x5d && forward > 0.0 {
                group = 0x61;
            } else if group == 0x5e && backward > 0.0 {
                group = 0x62;
            } else if group == 0x5f && left > 0.0 {
                group = 0x64;
            } else if group == 0x60 && right > 0.0 {
                group = 0x65;
            }
        }
    } else if bound {
        let value = entry_point_value(e, 0x3f);
        if value > 0.0 {
            group = 0x63;
        }
    }
    group
}

/// The end of [`fn_00948310`] while the attack button is down and the weapon
/// is out: unless the weapon is a ranged one without ammunition or the
/// animation is not an attack (or is a power attack), an attack is queued or
/// the VATS mode is on, it looks at the animation's loop value
/// (`TESAnimGroup::IsJumpingLoopAnim`): with process slot `0x1A8` it
/// re-synchronises ([`fn_009481d0`]) when the repeat latch is set;
/// otherwise, when the loop value is not positive or
/// `LowProcess::GetGenericLocation` is not 1, and the player is not blocked
/// (slot `0x358`), both animations skip an update (`Animation::SkipUpdate`).
fn sync_attack_animation(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    anim0: u32,
    anim1: u32,
    weapon: u32,
    vats: bool,
) {
    if weapon != 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x0064_50c0,
            crate::game_update::readers::is_melee(e, crate::word_as(weapon))
        )
        .into_ret()
        .u8()
            == 0
        && !process_flag(e, this, 0x1a8)
    {
        return;
    }
    if weapon != 0 {
        let player = e.global::<u32>(PLAYER_SINGLETON);
        if e.call(0x0052_5980, &args![weapon, player]).u32() == 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0052_4b40,
                crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
            )
            .into_ret()
            .u8()
                != 0
        {
            return;
        }
    }
    let group = animation_group(e, anim0, 4);
    if typed_call!(
        crate::animation::FAMILY,
        0x005f_2540,
        crate::animation::anim_group::is_attack(e, crate::word_as(group))
    )
    .into_ret()
    .u8()
        == 0
    {
        return;
    }
    let group = animation_group(e, anim0, 4);
    if typed_call!(
        crate::animation::FAMILY,
        0x005f_2670,
        crate::animation::anim_group::category_6(e, crate::word_as(group))
    )
    .into_ret()
    .u8()
        != 0
    {
        return;
    }
    if e.global::<u32>(ATTACK_QUEUED) != 0 || vats {
        return;
    }
    let object = typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(anim0),
            crate::word_as(4u32)
        )
    )
    .addr();
    let looping = e.call(0x0049_3800, &args![anim0, object]).f32();
    if process_flag(e, this, 0x1a8) {
        if e.mem.u8(ATTACK_REPEAT_LATCH) != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0094_81d0,
                crate::ai::player_character::fn_009481d0(e, crate::word_as(this))
            );
        }
        return;
    }
    let skip = if looping <= 0.0 {
        true
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(object))
        )
        .into_ret()
        .u32()
            != 1
    };
    if skip && e.vcall(this.addr(), 0x358, &args![]).u8() == 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x008e_eaa0,
            crate::animation::bs_group::animation_skip_update(
                e,
                crate::word_as(anim0),
                crate::word_as(4u32)
            )
        );
        typed_call!(
            crate::animation::FAMILY,
            0x008e_eaa0,
            crate::animation::bs_group::animation_skip_update(
                e,
                crate::word_as(anim1),
                crate::word_as(4u32)
            )
        );
    }
}

// Typed from 00948310
/// The player's attack button handling (called from [`fn_009466d0`]): works
/// out which attack animation group to start (`0xFF` for none) from the
/// attack button (button 4: state 1 pressed, 0 held, 2 released) and the
/// weapon, then starts it with `Actor::StartAttack` (`00893a40`). Returns
/// whether an attack input was handled.
///
/// - In VATS (mode 4 of the `VATS` object) [`vats_attack_step`] runs, and
///   the group is overridden by the action kind (0x10: 0x5D or the weapon's
///   `0094a0a0` group if it is a power attack, else 0x5C; 0x11: 0x38; 0x14:
///   0x3E; 0x15: 0xA9).
/// - A queued attack (`011e07ac`) selects its group in
///   [`queued_attack_group`].
/// - A new press ([`reload_attack`] while reloading, else the next queued
///   attack or the weapon reaction), a held button ([`held_attack`]) or a
///   release ([`released_attack`]) set the group and the flags.
/// - A group of 0x5C is replaced by [`power_attack_group`]; with the bound
///   weapon (none, or `008d85e0` = 0x2D) a positive `fCounterAttackTimer`
///   (`009443a0`) and entry point 0x40 give 0xA8.
/// - Finally [`sync_attack_animation`] keeps the animation in step while the
///   button is down.
///
/// The byte local the original keeps at `EBP-5` is never read and is not
/// kept.
pub fn fn_00948310(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    let mut group = 0xffu32;
    let anim0 = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let anim1 = typed_call!(
        crate::game_update::FAMILY,
        0x0095_0a60,
        crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    let main = e.global::<u32>(MAIN_SINGLETON);
    let input = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(main))
    )
    .into_ret()
    .u32();
    let mut handled = false;
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    let weapon = if e.vcall(process, 0x148, &args![]).u32() != 0 {
        let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
        let item = e.vcall(process, 0x148, &args![]).u32();
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    let vats = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4;
    let mut action = 0u32;
    let step = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(0x011f_6394u32))
    )
    .into_ret()
    .f64();
    let multiplier = typed_call!(
        crate::ai::FAMILY,
        0x009c_8cc0,
        crate::ai::actor_state::vats_get_player_update_mult(e, crate::word_as(VATS_OBJECT))
    )
    .into_ret()
    .f64();
    let time_step = (multiplier * step) as f32;
    if vats {
        action = vats_attack_step(e, anim0, input, weapon);
    } else {
        e.set_global(VATS_ATTACK_DELAY, 0u32);
    }
    if process_flag(e, this, 0x3f0) {
        e.set_global(ATTACK_QUEUED, 0u32);
        typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4280,
            crate::game_update::controls::set_control_held(
                e,
                crate::word_as(input),
                crate::word_as(4u32)
            )
        );
    }
    let mut ready = false;
    'select: {
        if e.global::<u32>(ATTACK_QUEUED) != 0 {
            group = queued_attack_group(e, this, anim0, weapon, group);
            break 'select;
        }
        // xNVSE's `PreventRememberingAttackInputs` (a jump at 009489fb, the press check): with the
        // mods' attacking disabled and the weapon out, straight to 00949676, the release handling,
        // so no press or hold is remembered.
        let alt = e.controls_alt();
        if alt != 0
            && alt & engine_core::extend::controls_alt::ATTACKING != 0
            && process_flag(e, this, 0x454)
        {
            released_attack(e, this, input, anim0, weapon, &mut ready);
            break 'select;
        }
        if button_state(e, input, 4, 1) && e.mem.u8(ATTACK_BUTTON_LATCH) == 0 {
            if !process_flag(e, this, 0x454) {
                let bits = typed_call!(
                    crate::ai::FAMILY,
                    0x0088_46e0,
                    crate::ai::actor_frame::mover_flags(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                if bits & 0x800 == 0 {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008a_6840,
                        crate::ai::actor_packages::set_weapon_out(
                            e,
                            crate::word_as(this),
                            crate::word_as(1u32)
                        )
                    );
                }
            } else if typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                == 0x11
            {
                if !reload_attack(e, this, anim0, weapon) {
                    return false;
                }
            } else {
                let current = animation_group(e, anim0, 4);
                let attacking = typed_call!(
                    crate::animation::FAMILY,
                    0x005f_2540,
                    crate::animation::anim_group::is_attack(e, crate::word_as(current))
                )
                .into_ret()
                .u8()
                    != 0;
                if attacking
                    && (weapon == 0
                        || typed_call!(
                            crate::forms::FAMILY,
                            0x0052_4b40,
                            crate::forms::operations::tesobjectweap_address_of_data(
                                e,
                                crate::word_as(weapon)
                            )
                        )
                        .into_ret()
                        .u8()
                            == 0)
                {
                    if !process_flag(e, this, 0x1b0) {
                        let mut skip = false;
                        if typed_call!(
                            crate::game_update::FAMILY,
                            0x0049_97b0,
                            crate::game_update::readers::is_walking(e, crate::word_as(this))
                        )
                        .into_ret()
                        .u8()
                            != 0
                        {
                            let current = animation_group(e, anim0, 4);
                            skip = typed_call!(
                                crate::animation::FAMILY,
                                0x005f_2670,
                                crate::animation::anim_group::category_6(
                                    e,
                                    crate::word_as(current)
                                )
                            )
                            .into_ret()
                            .u8()
                                != 0;
                        }
                        if !skip {
                            queue_next_attack(e, anim0, weapon);
                        }
                    }
                } else {
                    e.mem.set_u8(ATTACK_RELEASE_BYTE, 0);
                    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
                    e.vcall(process, 0x434, &args![1u32]);
                    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
                    e.vcall(process, 0x43c, &args![1u32]);
                    if weapon != 0 {
                        ready = true;
                    }
                    if weapon != 0
                        && typed_call!(
                            crate::forms::FAMILY,
                            0x0052_4b40,
                            crate::forms::operations::tesobjectweap_address_of_data(
                                e,
                                crate::word_as(weapon)
                            )
                        )
                        .into_ret()
                        .u8()
                            != 0
                    {
                        let kind = typed_call!(
                            crate::forms::FAMILY,
                            0x0051_f5f0,
                            crate::forms::unplaced_a_005::weapons::byte_at_11d(
                                e,
                                crate::word_as(weapon)
                            )
                        )
                        .into_ret()
                        .u32();
                        if typed_call!(
                            crate::animation::FAMILY,
                            0x005f_25d0,
                            crate::animation::anim_group::category_9(e, crate::word_as(kind))
                        )
                        .into_ret()
                        .u8()
                            == 0
                        {
                            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
                            e.vcall(process, 0x3f4, &args![1u32]);
                        }
                    }
                    let mut thrown_kind = false;
                    if weapon != 0 {
                        let kind = typed_call!(
                            crate::forms::FAMILY,
                            0x0051_f5f0,
                            crate::forms::unplaced_a_005::weapons::byte_at_11d(
                                e,
                                crate::word_as(weapon)
                            )
                        )
                        .into_ret()
                        .u32();
                        thrown_kind = typed_call!(
                            crate::animation::FAMILY,
                            0x005f_25d0,
                            crate::animation::anim_group::category_9(e, crate::word_as(kind))
                        )
                        .into_ret()
                        .u8()
                            != 0;
                    }
                    if !thrown_kind {
                        ranged_attack_reaction(e, this, weapon, vats, &mut group);
                    }
                }
            }
            e.set_global(ATTACK_HOLD_TIMER, 0.0f32);
            handled = true;
            break 'select;
        }
        if button_state(e, input, 4, 0)
            && process_flag(e, this, 0x454)
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_6970,
                crate::ai::actor_packages::is_weapon_out(e, crate::word_as(this))
            )
            .into_ret()
            .u8()
                != 0
            && e.mem.u8(ATTACK_BUTTON_LATCH) == 0
        {
            held_attack(
                e, this, anim0, weapon, action, vats, time_step, &mut ready, &mut group,
            );
            handled = true;
            break 'select;
        }
        released_attack(e, this, input, anim0, weapon, &mut ready);
    }
    // ---- 009498cf: start the chosen attack ----
    if group != 0xff {
        if (weapon == 0
            || typed_call!(
                crate::game_update::FAMILY,
                0x0064_50c0,
                crate::game_update::readers::is_melee(e, crate::word_as(weapon))
            )
            .into_ret()
            .u8()
                != 0)
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                == 7
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0089_4cc0,
                crate::ai::actor_steps::set_block(e, crate::word_as(this), crate::word_as(0u32))
            );
        }
        if typed_call!(
            crate::game_update::FAMILY,
            0x0049_97b0,
            crate::game_update::readers::is_walking(e, crate::word_as(this))
        )
        .into_ret()
        .u8()
            != 0
            && (weapon == 0
                || (typed_call!(
                    crate::game_update::FAMILY,
                    0x0064_50c0,
                    crate::game_update::readers::is_melee(e, crate::word_as(weapon))
                )
                .into_ret()
                .u8()
                    != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0052_4b40,
                        crate::forms::operations::tesobjectweap_address_of_data(
                            e,
                            crate::word_as(weapon)
                        )
                    )
                    .into_ret()
                    .u8()
                        == 0))
            && typed_call!(
                crate::dispatch::FAMILY,
                0x005a_2030,
                crate::dispatch::refs::byte_14d(e, crate::word_as(this))
            )
            .into_ret()
            .u8()
                == 0
        {
            group = 0x5c;
        }
        let mut dialogue = false;
        let bound = weapon == 0
            || typed_call!(
                crate::ai::FAMILY,
                0x008d_85e0,
                crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32()
                == 0x2d;
        if bound {
            let timer = typed_call!(
                crate::game_update::FAMILY,
                0x0094_43a0,
                crate::game_update::player_steps::counter_attack_timer(e, crate::word_as(this))
            )
            .into_ret()
            .f32();
            if timer as f64 > 0.0 && entry_point_value(e, 0x40) > 0.0 {
                group = 0xa8;
            }
        }
        if group == 0x5c {
            group = power_attack_group(e, this, weapon, bound);
            let setting = setting_float(e, 0x011c_e3d8);
            if typed_call!(
                crate::scene::FAMILY,
                0x004d_ff00,
                crate::scene::unplaced_a_004::random_chance(e, crate::word_as(setting))
            )
            .into_ret()
            .u8()
                != 0
            {
                dialogue = true;
            }
        }
        if vats && action != 0 {
            let kind = e.mem.u32(action);
            if kind == 0x10 {
                group = 0x5d;
                if weapon != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0094_a0a0,
                        crate::ai::operations::playercharacter_get_u8(e, crate::word_as(weapon))
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    group = typed_call!(
                        crate::ai::FAMILY,
                        0x0094_a0a0,
                        crate::ai::operations::playercharacter_get_u8(e, crate::word_as(weapon))
                    )
                    .into_ret()
                    .u32();
                }
                if typed_call!(
                    crate::animation::FAMILY,
                    0x005f_2670,
                    crate::animation::anim_group::category_6(e, crate::word_as(group & 0xffff))
                )
                .into_ret()
                .u8()
                    == 0
                {
                    group = 0x5c;
                }
            } else if kind == 0x11
                && typed_call!(
                    crate::game_update::FAMILY,
                    0x0049_97b0,
                    crate::game_update::readers::is_walking(e, crate::word_as(this))
                )
                .into_ret()
                .u8()
                    == 0
            {
                group = 0x38;
            } else if kind == 0x14 {
                group = 0x3e;
            } else if kind == 0x15 {
                group = 0xa9;
            }
        }
        // xNVSE's `PreventFiring` (the call at 00949cf1): with the mods' attacking disabled the
        // attack does not start.
        let alt = e.controls_alt();
        let started = if alt != 0 && alt & engine_core::extend::controls_alt::ATTACKING != 0 {
            false
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0089_3a40,
                crate::ai::actor_p3::actor_start_attack(
                    e,
                    crate::word_as(this),
                    crate::word_as(group)
                )
            )
            .into_ret()
            .u8()
                != 0
        };
        if started
            && weapon != 0
            && (typed_call!(
                crate::forms::FAMILY,
                0x0052_4b40,
                crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
            )
            .into_ret()
            .u8()
                != 0
                || e.mem.u32(at(this, 0x1a0)) != 0)
            && ready
        {
            let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
            e.vcall(process, 0x6e0, &args![1u32]);
        }
        if started && dialogue {
            let manager = e.global::<u32>(COMBAT_DIALOGUE_MANAGER);
            let player = e.global::<u32>(PLAYER_SINGLETON);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_39b0,
                crate::ai::dialogue::start_line(
                    e,
                    crate::word_as(manager),
                    crate::word_as(player),
                    crate::word_as(0u32),
                    crate::word_as(2u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        e.set_global(ATTACK_QUEUED, 0u32);
        e.mem.set_u8(ATTACK_REPEAT_LATCH, 1);
        e.set_global(ATTACK_COUNTER, 0u32);
    }
    // ---- 00949d93: keep the attack animation in step with the button ----
    if (button_state(e, input, 4, 0) || button_state(e, input, 4, 1))
        && process_flag(e, this, 0x454)
        && e.mem.u8(ATTACK_BUTTON_LATCH) == 0
    {
        sync_attack_animation(e, this, anim0, anim1, weapon, vats);
    } else {
        e.mem.set_u8(ATTACK_REPEAT_LATCH, 0);
        if typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            == 0xffff_ffff
        {
            e.mem.set_u8(ATTACK_BUTTON_LATCH, 0);
        }
    }
    handled
}
/// Size and offsets of the frame of [`fn_0094a0c0`]: the working copy of the
/// camera position, three scratch points for the smoothing, the unit
/// vector from the anchor to the camera, the two copies for the camera
/// caster, its result structure, and the vectors of the distance update.
const CAMERA_FRAME_SIZE: u32 = 0x120;
const CAMERA_CURRENT: u32 = 0x00;
const CAMERA_SMOOTH_A: u32 = 0x0c;
const CAMERA_SMOOTH_B: u32 = 0x18;
const CAMERA_SMOOTH_C: u32 = 0x24;
const CAMERA_UNIT: u32 = 0x30;
const CAMERA_PICK_DIRECTION: u32 = 0x3c;
const CAMERA_PICK_ORIGIN: u32 = 0x48;
const CAMERA_PICK_RESULT: u32 = 0x54;
const CAMERA_SCALED_A: u32 = 0xd4;
const CAMERA_TARGET: u32 = 0xe0;
const CAMERA_SCALED_B: u32 = 0xec;
const CAMERA_FINAL: u32 = 0xf8;
const CAMERA_TRAVEL: u32 = 0x104;
const CAMERA_TRAVEL_ANCHOR: u32 = 0x110;

/// The smoothed camera position (three floats, `011e0808`).
const CAMERA_SMOOTHED: u32 = 0x011e_0808;
/// The camera distance (float, `011e0768`) that
/// [`fn_0094a0c0`] moves towards its target value.
const CAMERA_DISTANCE: u32 = 0x011e_0768;
/// A byte global (`011e07c3`): the distance snaps to the target next time.
const CAMERA_SNAP: u32 = 0x011e_07c3;
/// A byte global (`011e07c2`) set when the camera caster hit something far
/// closer than the wanted distance.
const CAMERA_BLOCKED: u32 = 0x011e_07c2;
/// The float (`011a3b38`) that fades the player in and out when the camera
/// is close, and a byte (`011a3b32`) that stops the fade-out.
const PLAYER_FADE: u32 = 0x011a_3b38;
const PLAYER_FADE_LATCH: u32 = 0x011a_3b32;

/// Copies the three words at `source` to `destination`.
fn copy_point(e: &mut Engine, destination: u32, source: u32) {
    for i in 0..3 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

// Typed from 0094a0c0
/// Moves the third-person camera along the line from `anchor` (the point
/// the camera looks at) to `position` (in and out: the camera position):
/// the distance [`CAMERA_DISTANCE`] is brought towards the distance of the
/// current position, limited by the zoom settings, the camera caster's hit
/// (`CameraCaster::Pick`, which also sets [`CAMERA_BLOCKED`]), the player's
/// view toggling (`bWant3rdPerson` against `b3rdPerson`) and the VATS mode,
/// and the player is faded out when the camera is too close to him
/// (`Actor::UpdateAlpha`). `snap` (or [`CAMERA_SNAP`]) puts the distance
/// there at once. `position` receives the new camera position
/// (`anchor + unit * distance`).
///
/// The compiler's stack cookie check is not translated.
pub fn fn_0094a0c0(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    position: Ptr,
    anchor: Ptr,
    snap: bool,
) {
    e.with_stack(CAMERA_FRAME_SIZE, |e, frame| {
        camera_distance_in_frame(e, this, position.addr(), anchor.addr(), snap, frame.addr());
    });
}

#[allow(clippy::cognitive_complexity)]
fn camera_distance_in_frame(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    position: u32,
    anchor: u32,
    snap: bool,
    frame: u32,
) {
    let current = frame + CAMERA_CURRENT;
    // The mode: wanted minus current third-person flag, as a signed byte.
    let mut mode = (e.mem.u8(at(this, 0x64c)) as i32 - e.mem.u8(at(this, 0x64a)) as i32) as i8;
    let mut blend = 1.0f32;
    if mode != 0 {
        if snap || e.mem.u8(CAMERA_SNAP) != 0 {
            mode = 0;
        } else {
            let base = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(0x011c_cfd8u32))
            )
            .into_ret()
            .u32();
            let near = setting_float(e, 0x011c_da94);
            let from_near = (x87_step(e.global::<f32>(ZOOM_DISTANCE) as f64) - near as f64).value();
            let far = setting_float(e, 0x011c_de14);
            let near = setting_float(e, 0x011c_da94);
            let ratio = from_near / (far as f64 - near as f64);
            let scale = setting_float(e, 0x011c_dd60);
            blend = (x87_step(scale as f64) * ratio + e.mem.f32(base) as f64).single();
        }
    }
    copy_point(e, current, position);
    if snap || e.mem.u8(CAMERA_SNAP) != 0 {
        copy_point(e, CAMERA_SMOOTHED, current);
    } else if e.mem.u8(0x011e_07b9) != 0 {
        let step = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(0x011f_6394u32))
        )
        .into_ret()
        .f32();
        let rate = setting_float(e, 0x011c_d3d8);
        let moved = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(current),
                crate::word_as(frame + CAMERA_SMOOTH_A),
                crate::word_as(CAMERA_SMOOTHED)
            )
        )
        .addr();
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(moved),
                crate::word_as(frame + CAMERA_SMOOTH_B),
                crate::word_as(rate)
            )
        )
        .addr();
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(scaled),
                crate::word_as(frame + CAMERA_SMOOTH_C),
                crate::word_as(step)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(
                e,
                crate::word_as(CAMERA_SMOOTHED),
                crate::word_as(scaled)
            )
        );
        copy_point(e, current, CAMERA_SMOOTHED);
    } else {
        copy_point(e, CAMERA_SMOOTHED, current);
    }
    let unit = frame + CAMERA_UNIT;
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(current),
            crate::word_as(unit),
            crate::word_as(anchor)
        )
    );
    let mut length = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_7910,
        crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(unit))
    )
    .into_ret()
    .f32();
    e.mem.set_u8(CAMERA_BLOCKED, 0);
    let caster = e.mem.u32(at(this, 0x21c));
    if caster != 0 {
        let pick_direction = frame + CAMERA_PICK_DIRECTION;
        let pick_origin = frame + CAMERA_PICK_ORIGIN;
        let result = frame + CAMERA_PICK_RESULT;
        copy_point(e, pick_direction, anchor);
        copy_point(e, pick_origin, current);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1c40,
            crate::havok::camera_caster::construct_contact(e, crate::word_as(result))
        );
        if engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_1440,
            crate::env::cast::caster_world(e, crate::word_as(caster))
        ) == 0
        {
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let shape = if controller != 0 {
                let controller = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_06d0,
                    crate::ai::mobile_object::char_controller(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_1ad0,
                    crate::havok::camera_caster::controller_world(e, crate::word_as(controller))
                )
            } else {
                0
            };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_1370,
                crate::havok::cell_mopp::set_caster_world(
                    e,
                    crate::word_as(caster),
                    crate::word_as(shape)
                )
            );
        }
        let hit_something = typed_call!(
            crate::havok::FAMILY,
            0x0062_0bc0,
            crate::havok::camera_caster::camera_caster_pick(
                e,
                crate::word_as(caster),
                crate::word_as(pick_direction),
                crate::word_as(pick_origin),
                crate::word_as(result)
            )
        )
        .into_ret()
        .u8()
            != 0;
        // Seam (JIP's ToggleCameraCollision, `SafeWrite8(0x94A34E, ..)`: the `JZ` after the pick
        // made a `JMP` while collision is off): no words, asked after the pick; an answer of 1
        // leaves the camera's distance as if nothing were hit. Asked only while JIP is installed.
        let collision_off = hit_something
            && e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
            && e.site(0x0094_a34e, &[])
                .is_some_and(|answer| answer & 0xff != 0);
        if hit_something && !collision_off {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_78c0,
                crate::cell_refs::tes::fn_004578c0(
                    e,
                    crate::word_as(pick_origin),
                    crate::word_as(pick_direction)
                )
            );
            let hit = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(pick_origin))
            )
            .into_ret()
            .f64();
            if (x87_step(length as f64) - hit).value() > e.global::<f64>(0x0101_1590) {
                e.mem.set_u8(CAMERA_BLOCKED, 1);
            }
            let hit = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(pick_origin))
            )
            .into_ret()
            .f64();
            let margin = setting_float(e, 0x011e_0934);
            length =
                (x87_step(hit) - x87_step(margin as f64) * e.global::<f64>(0x0101_1588)).single();
        }
    }
    let rate = setting_float(e, 0x011c_d288);
    let elapsed = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(0x011f_6394u32))
    )
    .into_ret()
    .f64();
    let step = ((x87_step(elapsed) * rate as f64) * blend as f64).single();
    let mut ceiling = setting_float(e, 0x011c_d568);
    if e.mem.u8(FREE_CAMERA_FLAG) != 0 {
        ceiling = setting_float(e, 0x011c_de14);
    }
    if mode != 0 {
        let direction = mode as i32 as f64;
        let mut stepped = false;
        if mode == 1 {
            let wanted = (x87_step(direction) * step as f64
                + e.global::<f32>(CAMERA_DISTANCE) as f64)
                .value();
            if (length as f64) < wanted {
                e.set_global(CAMERA_DISTANCE, length);
                e.set_global(0x011e_07dc, 0.0f32);
                mode = 0;
                stepped = true;
            }
        }
        if !stepped {
            let moved = (x87_step(mode as i32 as f64) * step as f64
                + e.global::<f32>(CAMERA_DISTANCE) as f64)
                .value();
            e.set_global(CAMERA_DISTANCE, moved as f32);
        }
        let distance = e.global::<f32>(CAMERA_DISTANCE);
        if ceiling < distance {
            e.set_global(CAMERA_DISTANCE, ceiling);
            e.set_global(0x011e_07dc, 0.0f32);
            mode = 0;
        } else if e.global::<f32>(CAMERA_DISTANCE) < 0.0 {
            e.set_global(CAMERA_DISTANCE, 0.0f32);
            e.set_global(0x011e_07dc, 0.0f32);
            mode = 0;
        }
    } else if snap || e.mem.u8(CAMERA_SNAP) != 0 {
        e.set_global(CAMERA_DISTANCE, length);
        e.mem.set_u8(CAMERA_SNAP, 0);
    } else {
        let distance = e.global::<f32>(CAMERA_DISTANCE);
        if distance >= length || (length as f64) < (x87_step(distance as f64) + step as f64).value()
        {
            e.set_global(CAMERA_DISTANCE, length);
        } else {
            e.set_global(CAMERA_DISTANCE, (distance as f64 + step as f64) as f32);
        }
        if e.mem.u8(CAMERA_BLOCKED) == 0 {
            let near = setting_float(e, 0x011c_da94);
            if (near as f64) > e.global::<f32>(CAMERA_DISTANCE) as f64 {
                let near = setting_float(e, 0x011c_da94);
                e.set_global(CAMERA_DISTANCE, near);
            }
        }
        if ceiling < e.global::<f32>(CAMERA_DISTANCE) {
            e.set_global(CAMERA_DISTANCE, ceiling);
        }
    }
    let distance = e.global::<f32>(CAMERA_DISTANCE);
    let scaled = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(unit),
            crate::word_as(frame + CAMERA_SCALED_A),
            crate::word_as(distance)
        )
    )
    .addr();
    let target = frame + CAMERA_TARGET;
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(anchor),
            crate::word_as(target),
            crate::word_as(scaled)
        )
    );
    let mut obstructed = false;
    if mode != 0 || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4 {
        if mode < 0 {
            let limit = setting_float(e, 0x011e_0a84);
            if (limit as f64) > e.global::<f32>(CAMERA_DISTANCE) as f64 {
                e.set_global(CAMERA_DISTANCE, 0.0f32);
                e.set_global(0x011e_07dc, 0.0f32);
                mode = 0;
            }
        } else {
            let limit = setting_float(e, 0x011e_0a84);
            if (limit as f64) > e.global::<f32>(CAMERA_DISTANCE) as f64 {
                let limit = setting_float(e, 0x011e_0a84);
                e.set_global(CAMERA_DISTANCE, limit);
            }
        }
    } else if e.call(0x0070_2680, &args![0x40cu32, 0u32]).u8() == 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) != 4
    {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let height = typed_call!(
            crate::ai::FAMILY,
            0x0088_53a0,
            crate::ai::actor_update::height(e, crate::word_as(this))
        )
        .into_ret()
        .f64();
        let above = (x87_step(height) - e.global::<f64>(0x0108_b0a0)).single();
        let margin = setting_float(e, 0x011e_09c8);
        if typed_call!(
            crate::havok::FAMILY,
            0x0062_14d0,
            crate::havok::unplaced_a_006::character_proxy_point_query(
                e,
                crate::word_as(caster),
                crate::word_as(controller),
                crate::word_as(target),
                crate::word_as(margin),
                crate::word_as(above)
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            obstructed = true;
        }
    }
    if obstructed && !e.get(this, PlayerCharacter::bTemp3rdPerson) {
        let fade = e.global::<f32>(PLAYER_FADE);
        if fade as f64 > 0.0 && e.mem.u8(PLAYER_FADE_LATCH) == 0 {
            let elapsed = typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(0x011f_6394u32))
            )
            .into_ret()
            .f64();
            let faded =
                (x87_step(fade as f64) - x87_step(elapsed) * e.global::<f64>(0x0101_db80)).value();
            e.set_global(PLAYER_FADE, faded as f32);
            if e.global::<f32>(PLAYER_FADE) < 0.0 {
                e.set_global(PLAYER_FADE, 0.0f32);
            }
            typed_call!(
                crate::ai::FAMILY,
                0x008c_4640,
                crate::ai::actor_magic::update_alpha(e, crate::word_as(this))
            );
        }
    } else {
        let fade = e.global::<f32>(PLAYER_FADE);
        if (fade as f64) < 1.0 {
            let elapsed = typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(0x011f_6394u32))
            )
            .into_ret()
            .f64();
            let faded = (x87_step(elapsed) * e.global::<f64>(0x0101_db80)
                + e.global::<f32>(PLAYER_FADE) as f64)
                .value();
            e.set_global(PLAYER_FADE, faded as f32);
            if e.global::<f32>(PLAYER_FADE) as f64 > 1.0
                || mode != 0
                || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4
            {
                e.set_global(PLAYER_FADE, 1.0f32);
            }
            typed_call!(
                crate::ai::FAMILY,
                0x008c_4640,
                crate::ai::actor_magic::update_alpha(e, crate::word_as(this))
            );
        }
        e.mem.set_u8(PLAYER_FADE_LATCH, 0);
    }
    let distance = e.global::<f32>(CAMERA_DISTANCE);
    let scaled = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(unit),
            crate::word_as(frame + CAMERA_SCALED_B),
            crate::word_as(distance)
        )
    )
    .addr();
    let placed = frame + CAMERA_FINAL;
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(anchor),
            crate::word_as(placed),
            crate::word_as(scaled)
        )
    );
    if mode != 0 {
        let travel = frame + CAMERA_TRAVEL;
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(position),
                crate::word_as(travel),
                crate::word_as(placed)
            )
        );
        let moved = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(travel))
        )
        .into_ret()
        .f64();
        let elapsed = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(0x011f_6394u32))
        )
        .into_ret()
        .f64();
        e.set_global(0x011e_07dc, (x87_step(moved) / elapsed).single());
        if mode == -1 {
            let world = e.global::<u32>(0x011e_07d0);
            let point = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(world))
            )
            .into_ret()
            .u32();
            let anchor_travel = frame + CAMERA_TRAVEL_ANCHOR;
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(position),
                    crate::word_as(anchor_travel),
                    crate::word_as(point)
                )
            );
            let travelled = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(travel))
            )
            .into_ret()
            .f64();
            let to_anchor = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(anchor_travel))
            )
            .into_ret()
            .f64();
            if to_anchor <= travelled {
                e.set_global(0x011e_07dc, 0.0f32);
                e.set_global(CAMERA_DISTANCE, 0.0f32);
            }
        }
    }
    copy_point(e, position, placed);
}
/// The camera node object (`011e0c20`, built by `00a712f0` on first use) the
/// player's camera update positions and orients.
const CAMERA_NODE: u32 = 0x011e_0c20;
/// The "up" vector of `NiCamera::LookAtWorldPoint`.
const CAMERA_UP_VECTOR: u32 = 0x011a_9484;
/// Static-initialisation flags of [`player_character_update_camera`]: bit 0:
/// the camera node was built; bits 1, 2 and 3: the three cached points below
/// were set to zero.
const CAMERA_STATIC_FLAGS: u32 = 0x011e_0d34;
/// The point the terrain / listener code last saw (`011e0c14`), its
/// direction (`011e0c08`) and the point of the last terrain update
/// (`011e0bfc`).
const LISTENER_POINT: u32 = 0x011e_0c14;
const LISTENER_DIRECTION: u32 = 0x011e_0c08;
const TERRAIN_POINT: u32 = 0x011e_0bfc;

/// Layout of the frame of [`player_character_update_camera`]: persistent
/// matrices and points first, then a bump area for the temporaries the
/// compiled code keeps on its stack.
const CAMERA_UPDATE_FRAME_SIZE: u32 = 0xa00;
const CU_ROTATION: u32 = 0x000;
const CU_PITCH_ROTATION: u32 = 0x024;
const CU_HEADING_ROTATION: u32 = 0x048;
const CU_POSITION: u32 = 0x06c;
const CU_EYE: u32 = 0x078;
const CU_CAMERA_POINT: u32 = 0x084;
const CU_ANCHOR: u32 = 0x090;
const CU_VECTOR_A: u32 = 0x09c;
const CU_VECTOR_B: u32 = 0x0a8;
const CU_LOOK_AT: u32 = 0x0b4;
const CU_EULER: u32 = 0x0c0;
const CU_QUATERNION: u32 = 0x0cc;
const CU_SCRATCH_START: u32 = 0x100;

/// The frame of [`player_character_update_camera`] with its bump allocator
/// for the temporaries.
struct CameraFrame {
    base: u32,
    next: u32,
}

/// `NiPoint3` subtraction (`00439ef0`): `out = a - b`; returns `out`.
fn point_sub(e: &mut Engine, a: u32, out: u32, b: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(a),
            crate::word_as(out),
            crate::word_as(b)
        )
    )
    .addr()
}

/// `NiPoint3` addition (`00439e90`): `out = a + b`; returns `out`.
fn point_add(e: &mut Engine, a: u32, out: u32, b: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(e, crate::word_as(a), crate::word_as(out), crate::word_as(b))
    )
    .addr()
}

/// `NiPoint3` scaling (`0045bb20`): `out = a * factor`; returns `out`.
fn point_scale(e: &mut Engine, a: u32, out: u32, factor: f32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(a),
            crate::word_as(out),
            crate::word_as(factor)
        )
    )
    .addr()
}

/// `NiMatrix3 * NiPoint3` (`004b4500`): `out = matrix * point`.
fn matrix_point(e: &mut Engine, matrix: u32, out: u32, point: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4500,
        crate::dispatch::math::rotate(
            e,
            crate::word_as(matrix),
            crate::word_as(out),
            crate::word_as(point)
        )
    )
    .addr()
}

/// `NiPoint3::NiPoint3(x, y, z)` (`00416870`) into `at`; returns `at`.
fn point_new(e: &mut Engine, at: u32, x: f32, y: f32, z: f32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0041_6870, leaf::point3_new(e, at, x, y, z))
}

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// `matrix = matrix * other` through `NiMatrix3::operator*` (`0043f8d0`)
/// into a temporary, copied back.
fn matrix_multiply_into(e: &mut Engine, frame: &mut CameraFrame, matrix: u32, other: u32) {
    let out = frame.matrix();
    let result = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(matrix),
            crate::word_as(out),
            crate::word_as(other)
        )
    )
    .addr();
    copy_words(e, matrix, result, 9);
}

/// Rebuilds the rotation from the camera node's matrix: copies the node's
/// matrix (`006a9540` of [`CAMERA_NODE`]) into the pitch matrix and, for each
/// of its three vectors (`00476930`), stores them with the components
/// rotated (`007133b0(index, z, x, y)`) into the rotation matrix.
fn rotation_from_camera_node(e: &mut Engine, frame: &mut CameraFrame) {
    let matrix = typed_call!(
        crate::pathing::FAMILY,
        0x006a_9540,
        crate::pathing::search::at_34(e, crate::word_as(CAMERA_NODE))
    )
    .into_ret()
    .u32();
    copy_words(e, frame.at(CU_PITCH_ROTATION), matrix, 9);
    extract_axes(e, frame);
}

/// The vector-by-vector copy of `rotation_from_camera_node`.
fn extract_axes(e: &mut Engine, frame: &mut CameraFrame) {
    let euler = frame.at(CU_EULER);
    for index in 0..3u32 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_6930,
            crate::dispatch::math::row(
                e,
                crate::word_as(frame.at(CU_PITCH_ROTATION)),
                crate::word_as(index),
                crate::word_as(euler)
            )
        );
        let x = e.mem.u32(euler);
        let y = e.mem.u32(euler + 4);
        let z = e.mem.u32(euler + 8);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_33b0,
            crate::interface::components::interfacemanager_initialize_stride(
                e,
                crate::word_as(frame.at(CU_ROTATION)),
                crate::word_as(index),
                crate::word_as(z),
                crate::word_as(x),
                crate::word_as(y)
            )
        );
    }
}

/// Moves the camera node to `position` with the rotation `rotation`, then
/// updates it: `440460` (translate), `43fa80` (rotate), `00a59c60` with a zero
/// point (`0043d410`). `node` is the object `558310` returns for the camera,
/// or [`CAMERA_NODE`].
fn place_camera_node(
    e: &mut Engine,
    frame: &mut CameraFrame,
    node: u32,
    position: u32,
    rotation: Option<u32>,
) {
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    if let Some(rotation) = rotation {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(rotation)
            )
        );
    }
    let zero = frame.point();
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
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(zero))
    );
}

// Typed from 0094ae40
/// `PlayerCharacter::UpdateCamera` (Xbox PDB): places the camera for the
/// frame. `snap` makes the third-person distance jump to its target
/// ([`fn_0094a0c0`]) and forces the listener and terrain updates;
/// `skip_terrain` skips the terrain manager update.
///
/// It records the player's heading and pitch (`011e076c`, `011e0764`), sets
/// the camera field of view from `fWorldFOV`, and then builds the camera
/// rotation (`rotation`) and position (`position`) in one of three ways:
///
/// - VATS mode 4 with `bWant3rdPerson` set: the camera node is placed at the
///   smoothed position (`011e0808`), looks at the VATS target point
///   (`009c8ac0`), and the rotation is taken from the node;
/// - first person (`b3rdPerson` clear, no free camera, no change of view
///   wanted): the heading and pitch rotations are multiplied; in dialogue the
///   dialogue rotation of the global at `011e07d0` is applied, the camera
///   follows the head node (`011e07d4`) by the weight of the animation
///   (`496550`), the first person node (`011e07d8`) is placed, and the camera
///   caster is told (`0094c380`);
/// - otherwise the third-person camera: the eye point from the biped, offset
///   by the zoom and shoulder vectors rotated by the camera rotation and
///   passed through [`fn_0094a0c0`] for the distance and collision, the
///   shoulder offset stored in `kCamera3rdPersonShoulderOffset` and the
///   camera node looking at the eye (`NiCamera::LookAtWorldPoint`).
///
/// Then (unless the VATS camera shot is not initialised) the camera node
/// gets the position and rotation, scaled by the animation's shake
/// (`008d1b30`, applied through Euler angles); the audio listener is moved
/// and oriented, its underwater flag set from the submerge level; the
/// listener and terrain reference points are refreshed when the camera
/// moved more than 64 / 512 units or turned (the terrain manager is updated
/// and its morph parameters); `Cached1stPersonCameraPos`,
/// `CachedWorldCameraPos` and the camera rigid body (`ApplyHardKeyframe`)
/// are updated, and finally `UpdateFirstPersonZoom` (`00950290`) runs.
///
/// The compiler's exception-unwinding state writes, the static
/// initialisation of the camera node (its constructor `00a712f0` and
/// `atexit` registration `00fd9b90` are called the first time) and the NiPoint3
/// / NiMatrix3 temporary constructor calls (`006815c0`, which return their
/// argument) are not translated.
pub fn player_character_update_camera(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    snap: bool,
    skip_terrain: bool,
) {
    e.with_stack(CAMERA_UPDATE_FRAME_SIZE, |e, base| {
        let mut frame = CameraFrame {
            base: base.addr(),
            next: CU_SCRATCH_START,
        };
        update_camera_in_frame(e, this, snap, skip_terrain, &mut frame);
    });
}

fn update_camera_in_frame(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    snap: bool,
    skip_terrain: bool,
    frame: &mut CameraFrame,
) {
    let heading = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
    e.set_global(LAST_HEADING, heading);
    let pitch = typed_call!(
        crate::ai::FAMILY,
        0x0093_1d70,
        crate::ai::movement::looking(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    e.set_global(LAST_PITCH, pitch);
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    e.set_global(0x011a_3b64, 1.0f32);
    let flags = e.global::<u32>(CAMERA_STATIC_FLAGS);
    if flags & 1 == 0 {
        e.set_global(CAMERA_STATIC_FLAGS, flags | 1);
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(CAMERA_NODE))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(0x00fd_9b90u32))
        );
    }
    let fov = e.get(this, PlayerCharacter::fWorldFOV);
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
    let fov = e.get(this, PlayerCharacter::fWorldFOV);
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_4000,
        crate::shader::tasks::fov_ratio(e, crate::word_as(fov))
    );
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4
        && e.get(this, PlayerCharacter::bWant3rdPerson)
    {
        vats_camera(e, frame);
    } else if !e.get(this, PlayerCharacter::b3rdPerson)
        && e.mem.u8(FREE_CAMERA_FLAG) == 0
        && e.mem.u8(this.addr() + PlayerCharacter::bWant3rdPerson.off)
            == e.mem.u8(this.addr() + PlayerCharacter::b3rdPerson.off)
    {
        first_person_camera(e, this, frame);
    } else {
        third_person_camera(e, this, snap, frame);
    }
    camera_tail(e, this, camera, snap, skip_terrain, frame);
}

/// The VATS camera (mode 4 with the third person wanted) of
/// [`player_character_update_camera`].
fn vats_camera(e: &mut Engine, frame: &mut CameraFrame) {
    let position = frame.at(CU_POSITION);
    copy_words(e, position, 0x011e_0808, 3);
    place_camera_node(e, frame, CAMERA_NODE, position, None);
    let out = frame.point();
    let target = typed_call!(
        crate::ai::FAMILY,
        0x009c_8ac0,
        crate::ai::vats::fn_009c8ac0(e, crate::word_as(VATS_OBJECT), crate::word_as(out))
    )
    .addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_01b0,
        crate::nimain::camera::look_at_world_point(
            e,
            crate::word_as(CAMERA_NODE),
            crate::word_as(target),
            crate::word_as(CAMERA_UP_VECTOR)
        )
    );
    rotation_from_camera_node(e, frame);
    let offset = frame.matrix();
    let x = e.global::<f32>(0x011c_a738);
    let y = e.global::<f32>(0x011c_a73c);
    let z = e.global::<f32>(0x011c_a740);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9540,
        crate::nimain::matrix3::from_euler_angles_xyz(
            e,
            crate::word_as(offset),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
    let rotation = frame.at(CU_ROTATION);
    matrix_multiply_into(e, frame, rotation, offset);
}

/// The first-person camera of [`player_character_update_camera`].
fn first_person_camera(e: &mut Engine, this: Ptr<PlayerCharacter>, frame: &mut CameraFrame) {
    let rotation = frame.at(CU_ROTATION);
    let pitch_rotation = frame.at(CU_PITCH_ROTATION);
    let heading = e.global::<f32>(LAST_HEADING);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(rotation),
            crate::word_as(heading)
        )
    );
    let pitch = e.global::<f32>(LAST_PITCH);
    typed_call!(
        crate::forms::FAMILY,
        0x0052_4ac0,
        crate::forms::impact_records::nimatrix3_make_x_rotation(
            e,
            crate::word_as(pitch_rotation),
            crate::word_as(pitch)
        )
    );
    matrix_multiply_into(e, frame, rotation, pitch_rotation);
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_3840,
        crate::ai::mobile_object::in_dialogue_with_player(e, crate::word_as(this))
    )
    .into_ret()
    .u8()
        == 0
    {
        let tilt = frame.matrix();
        let angle = -e.global::<f32>(0x011e_0770);
        typed_call!(
            crate::forms::FAMILY,
            0x0052_4ac0,
            crate::forms::impact_records::nimatrix3_make_x_rotation(
                e,
                crate::word_as(tilt),
                crate::word_as(angle)
            )
        );
        let dialogue = e.global::<u32>(0x011e_07d0);
        let matrix = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(dialogue))
        )
        .into_ret()
        .u32();
        copy_words(e, pitch_rotation, matrix, 9);
        let out = frame.matrix();
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(pitch_rotation),
                crate::word_as(out),
                crate::word_as(tilt)
            )
        )
        .addr();
        copy_words(e, rotation, product, 9);
    }
    let position = frame.at(CU_POSITION);
    let target = e.global::<u32>(0x011e_07d0);
    if target != 0 {
        let point = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        copy_words(e, position, point, 3);
    }
    let process = e.mem.u32(at(this, ACTOR_CURRENT_PROCESS));
    let biped = typed_call!(
        crate::ai::FAMILY,
        0x0095_0b00,
        crate::ai::methods::player_character_get_biped(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let animation = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_b230,
        crate::cell_refs::reference_lifecycle::bipedanim_address_of_bones_offset(
            e,
            crate::word_as(biped),
            crate::word_as(0u32)
        )
    )
    .addr();
    let item = e.vcall(process, 0x1b8, &args![]).u32();
    let weight = typed_call!(
        crate::animation::FAMILY,
        0x0049_6550,
        crate::animation::helpers::lowest_parent_value(
            e,
            crate::word_as(item),
            crate::word_as(animation)
        )
    )
    .into_ret()
    .f32();
    if weight < 1.0 {
        let head = e.global::<u32>(0x011e_07d4);
        let head_point = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(head))
        )
        .into_ret()
        .u32();
        let offset = frame.point();
        point_sub(e, head_point, offset, position);
        let setting = setting_float(e, 0x011c_da28);
        let scale = (setting as f64 * weight as f64) as f32;
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(offset), crate::word_as(scale))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(position), crate::word_as(offset))
        );
        let first_person = e.global::<u32>(0x011e_07d8);
        if first_person != 0 {
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, at(this, 0x694))
            );
            let matrix = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let rotated = frame.point();
            let local = typed_call!(
                crate::scene::FAMILY,
                0x004b_3ae0,
                crate::scene::maths::row_times(
                    e,
                    crate::word_as(rotated),
                    crate::word_as(offset),
                    crate::word_as(matrix)
                )
            )
            .addr();
            let base = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c490,
                crate::cell_refs::fields::modelloader_member_address_at_58(
                    e,
                    crate::word_as(first_person)
                )
            )
            .addr();
            let placed = frame.point();
            let moved = point_add(e, base, placed, local);
            let _ = moved;
            place_camera_node(e, frame, first_person, moved, None);
        }
    }
    let caster = e.mem.u32(at(this, 0x21c));
    if caster != 0
        && engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_1440,
            crate::env::cast::caster_world(e, crate::word_as(caster))
        ) != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) != 4
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0094_c380,
            crate::dispatch::forward::playercharacter_forward_2(
                e,
                crate::word_as(Ptr::<()>::new(caster))
            )
        );
    }
}

/// The third-person camera of [`player_character_update_camera`].
fn third_person_camera(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    snap: bool,
    frame: &mut CameraFrame,
) {
    let rotation = frame.at(CU_ROTATION);
    let pitch_rotation = frame.at(CU_PITCH_ROTATION);
    let heading_rotation = frame.at(CU_HEADING_ROTATION);
    let eye = frame.at(CU_EYE);
    let camera_point = frame.at(CU_CAMERA_POINT);
    let anchor = frame.at(CU_ANCHOR);
    let vector_a = frame.at(CU_VECTOR_A);
    let vector_b = frame.at(CU_VECTOR_B);
    let look_at = frame.at(CU_LOOK_AT);
    let position = frame.at(CU_POSITION);
    let biped = typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(this), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let head = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(biped))
    )
    .into_ret()
    .u32();
    copy_words(e, eye, head, 3);
    let far = e.global::<f32>(0x0101_3974);
    if e.mem.u8(0x011e_07b9) != 0 {
        let angle = e.global::<f32>(0x011e_08fc);
        let two_pi = e.global::<f64>(0x0101_ff48);
        if angle < 0.0 {
            e.set_global(0x011e_08fc, (x87_step(angle as f64) + two_pi).single());
        } else if angle as f64 > two_pi {
            e.set_global(0x011e_08fc, (x87_step(angle as f64) - two_pi).single());
        }
        let heading = e.vcall(this.addr(), 0x2bc, &args![0u32]).f32();
        let turned = (heading as f64 + e.global::<f32>(0x011e_08fc) as f64) as f32;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(rotation),
                crate::word_as(turned)
            )
        );
        let pitch = e.global::<f32>(0x011e_08f4);
        typed_call!(
            crate::forms::FAMILY,
            0x0052_4ac0,
            crate::forms::impact_records::nimatrix3_make_x_rotation(
                e,
                crate::word_as(pitch_rotation),
                crate::word_as(pitch)
            )
        );
        let scale = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
        )
        .into_ret()
        .f64();
        let height =
            (x87_step(scale) * e.global::<f64>(0x0101_7a40) + e.mem.f32(eye + 8) as f64).value();
        e.mem.set_f32(eye + 8, height as f32);
    } else {
        let fov = e.get(this, PlayerCharacter::f3rdPersonFOV);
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
        let fov = e.get(this, PlayerCharacter::f3rdPersonFOV);
        typed_call!(
            crate::shader::FAMILY,
            0x00b5_4000,
            crate::shader::tasks::fov_ratio(e, crate::word_as(fov))
        );
        let turned =
            (e.global::<f32>(LAST_HEADING) as f64 + e.global::<f32>(ACCUMULATED_YAW) as f64) as f32;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(rotation),
                crate::word_as(turned)
            )
        );
        let tilted =
            (e.global::<f32>(LAST_PITCH) as f64 + e.global::<f32>(ACCUMULATED_PITCH) as f64) as f32;
        vanity_pitch_rotation(e, pitch_rotation, tilted);
        let eye_height = e.get(this, PlayerCharacter::fEyeHeight);
        let faded = (x87_step(eye_height as f64) * e.global::<f32>(0x011a_3b64) as f64).value();
        let scale = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
        )
        .into_ret()
        .f64();
        let raised = scale * faded + e.mem.f32(eye + 8) as f64;
        e.mem.set_f32(eye + 8, raised as f32);
        let player_point = e.global::<u32>(0x011e_07d0);
        let first = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(player_point))
        )
        .into_ret()
        .u32();
        let head_point = e.global::<u32>(0x011e_07d4);
        let second = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(head_point))
        )
        .into_ret()
        .u32();
        let offset = (e.mem.f32(first + 8) as f64 - e.mem.f32(second + 8) as f64) as f32;
        let raised = (x87_step(e.mem.f32(eye + 8) as f64) + offset as f64).value();
        e.mem.set_f32(eye + 8, raised as f32);
    }
    // The zoom-in blend factor.
    let mut blend = 1.0f32;
    if setting_float(e, 0x011c_d844) as f64 > 0.0 {
        let limit = setting_float(e, 0x011c_d844);
        let zoom = e.global::<f32>(ZOOM_DISTANCE);
        blend = (x87_step(1.0) - x87_step(zoom as f64) / limit as f64).single();
        if blend < 0.0 {
            blend = 0.0;
        }
    }
    // Vector A: the shoulder offset scaled by the blend; vector B: the
    // look-at offset.
    let across = setting_float(e, 0x011c_dc44);
    let side = setting_float(e, 0x011c_dc5c);
    let temporary = frame.point();
    let built = point_new(e, temporary, side, 0.0, across);
    point_scale(e, built, vector_a, blend);
    let across = setting_float(e, 0x011c_dc44);
    let zoom = e.global::<f32>(ZOOM_DISTANCE);
    let depth = (-(zoom as f64) + far as f64) as f32;
    let side = setting_float(e, 0x011c_dc5c);
    point_new(e, vector_b, side, depth, across);
    let direction = (e.mem.u8(at(this, 0x64c)) as i32 - e.mem.u8(at(this, 0x64a)) as i32) as i8;
    matrix_multiply_into(e, frame, rotation, pitch_rotation);
    let zoom = e.global::<f32>(ZOOM_DISTANCE);
    let back = frame.point();
    let behind = point_new(e, back, 0.0, -zoom, 0.0);
    let out = frame.point();
    let behind = point_add(e, behind, out, vector_a);
    let out = frame.point();
    let rotated = matrix_point(e, rotation, out, behind);
    let out = frame.point();
    let wanted = point_add(e, eye, out, rotated);
    copy_words(e, camera_point, wanted, 3);
    let out = frame.point();
    let rotated = matrix_point(e, rotation, out, vector_b);
    point_add(e, eye, look_at, rotated);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_edf0,
        crate::ai::methods::player_character_setup_3rd_person_camera_caster(
            e,
            crate::word_as(this)
        )
    );
    let out = frame.point();
    let rotated = matrix_point(e, rotation, out, vector_a);
    typed_call!(
        crate::pathing::FAMILY,
        0x0063_c8a0,
        crate::pathing::point::add_to(e, crate::word_as(eye), crate::word_as(rotated))
    );
    let height = e.mem.f32(eye + 8);
    let player_x = e.mem.f32(at(this, 0x30));
    let player_y = e.mem.f32(at(this, 0x34));
    point_new(e, anchor, player_x, player_y, height);
    typed_call!(
        crate::ai::FAMILY,
        0x0094_a0c0,
        crate::ai::player_character::fn_0094a0c0(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(camera_point)),
            crate::word_as(Ptr::<()>::new(anchor)),
            crate::word_as(snap)
        )
    );
    let out = frame.point();
    let rotated = matrix_point(e, rotation, out, vector_a);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_78c0,
        crate::cell_refs::tes::fn_004578c0(e, crate::word_as(eye), crate::word_as(rotated))
    );
    copy_words(e, position, camera_point, 3);
    let out = frame.point();
    let target = point_add(e, eye, out, vector_b);
    copy_words(e, vector_b, target, 3);
    let out = frame.point();
    let offset = matrix_point(e, rotation, out, vector_a);
    let shoulder = member(this, PlayerCharacter::kCamera3rdPersonShoulderOffset);
    copy_words(e, shoulder, offset, 3);
    if blend as f64 > 0.0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(heading_rotation),
                crate::word_as(e.global::<f32>(LAST_HEADING))
            )
        );
        let queued = e.global::<f32>(0x011e_07c8);
        if queued as f64 > 0.0 {
            let limit = setting_float(e, 0x011c_de8c);
            let mut ratio = (queued as f64 / limit as f64) as f32;
            if ratio as f64 > 1.0 {
                ratio = 1.0;
            }
            let z = setting_float(e, 0x011c_d31c);
            let y = setting_float(e, 0x011c_dfb4);
            let x = setting_float(e, 0x011c_da34);
            let temporary = frame.point();
            let built = point_new(e, temporary, x, y, z);
            let out = frame.point();
            let scaled = point_scale(e, built, out, ratio);
            copy_words(e, vector_a, scaled, 3);
            let rest = (1.0 - ratio as f64) as f32;
            let z = setting_float(e, 0x011c_d174);
            let y = setting_float(e, 0x011c_df50);
            let x = setting_float(e, 0x011c_d780);
            let temporary = frame.point();
            let built = point_new(e, temporary, x, y, z);
            let out = frame.point();
            let scaled = point_scale(e, built, out, rest);
            typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(e, crate::word_as(vector_a), crate::word_as(scaled))
            );
        } else if direction != 0
            || (e.mem.u8(CAMERA_BLOCKED) != 0 && e.mem.u8(FREE_CAMERA_FLAG) == 0)
        {
            let z = setting_float(e, 0x011c_d174);
            let y = setting_float(e, 0x011c_df50);
            let x = setting_float(e, 0x011c_d780);
            let temporary = frame.point();
            let built = point_new(e, temporary, x, y, z);
            copy_words(e, vector_a, built, 3);
        } else {
            let z = setting_float(e, 0x011c_d31c);
            let y = setting_float(e, 0x011c_dfb4);
            let x = setting_float(e, 0x011c_da34);
            let temporary = frame.point();
            let built = point_new(e, temporary, x, y, z);
            copy_words(e, vector_a, built, 3);
        }
        let pitch = e.global::<f32>(LAST_PITCH);
        typed_call!(
            crate::forms::FAMILY,
            0x0052_4ac0,
            crate::forms::impact_records::nimatrix3_make_x_rotation(
                e,
                crate::word_as(pitch_rotation),
                crate::word_as(pitch)
            )
        );
        let out = frame.point();
        let moved = matrix_point(e, pitch_rotation, out, vector_a);
        copy_words(e, vector_a, moved, 3);
        let out = frame.point();
        let moved = matrix_point(e, heading_rotation, out, vector_a);
        copy_words(e, vector_a, moved, 3);
        let reduction = setting_float(e, 0x011c_ddfc);
        let rest = (1.0 - reduction as f64) as f32;
        let out = frame.point();
        let scaled = point_scale(e, vector_a, out, rest);
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(eye), crate::word_as(scaled))
        );
    }
    place_camera_node(e, frame, CAMERA_NODE, position, None);
    if e.mem.u8(0x011e_07b9) != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_01b0,
            crate::nimain::camera::look_at_world_point(
                e,
                crate::word_as(CAMERA_NODE),
                crate::word_as(eye),
                crate::word_as(CAMERA_UP_VECTOR)
            )
        );
    } else {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_01b0,
            crate::nimain::camera::look_at_world_point(
                e,
                crate::word_as(CAMERA_NODE),
                crate::word_as(look_at),
                crate::word_as(CAMERA_UP_VECTOR)
            )
        );
    }
    rotation_from_camera_node(e, frame);
}

/// The common end of [`player_character_update_camera`]: places the camera
/// node, updates the audio listener, the listener / terrain reference
/// points and the terrain, the cached camera positions and the camera rigid
/// body.
fn camera_tail(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    camera: u32,
    snap: bool,
    skip_terrain: bool,
    frame: &mut CameraFrame,
) {
    let position = frame.at(CU_POSITION);
    let rotation = frame.at(CU_ROTATION);
    let mut place = true;
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4 {
        let procedure = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(VATS_OBJECT))
        )
        .into_ret()
        .u32();
        if procedure == 0 {
            place = false;
        } else {
            let procedure = typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(VATS_OBJECT))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::forms::FAMILY,
                0x0058_d630,
                crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(procedure))
            )
            .into_ret()
            .u8()
                == 0
            {
                place = false;
            }
        }
    }
    if place {
        let matrix = frame.matrix();
        let owner = typed_call!(
            crate::ai::FAMILY,
            0x008b_70d0,
            crate::ai::actor_frame::actor_animation(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let animation_scale = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_3700,
            crate::cell_refs::tes::fn_00453700(e, crate::word_as(owner))
        )
        .into_ret()
        .f32();
        let shake = typed_call!(
            crate::ai::FAMILY,
            0x008d_1b30,
            crate::ai::run_008d1b30::timed_rotation(
                e,
                crate::word_as(animation_scale),
                crate::word_as(matrix)
            )
        )
        .into_ret()
        .f32();
        if shake as f64 > 0.0 {
            let angles = frame.point();
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_92c0,
                crate::nimain::matrix3::to_euler_angles_xyz(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(angles),
                    crate::word_as(angles + 4),
                    crate::word_as(angles + 8)
                )
            );
            let x = (e.mem.f32(angles) as f64 * shake as f64) as f32;
            let y = (e.mem.f32(angles + 4) as f64 * shake as f64) as f32;
            let z = (e.mem.f32(angles + 8) as f64 * shake as f64) as f32;
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_9540,
                crate::nimain::matrix3::from_euler_angles_xyz(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z)
                )
            );
            matrix_multiply_into(e, frame, rotation, matrix);
            e.inline_helper().call(0x0094_c3a0, &args![shake]);
        }
        let node = typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            crate::game_update::readers::first_child(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node),
                crate::word_as(position)
            )
        );
        let node = typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            crate::game_update::readers::first_child(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(rotation)
            )
        );
        let zero = frame.point();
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
        let node = typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            crate::game_update::readers::first_child(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(zero))
        );
    }
    // ---- the audio listener ----
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    let [px, py, pz] = read_words(e, position);
    e.call(0x00ad_78b0, &args![audio, px, py, pz]);
    let space = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    let scratch = frame.point();
    let forward = typed_call!(
        crate::draw::FAMILY,
        0x004e_9c10,
        crate::draw::packet::rotation_column_1(e, crate::word_as(space), crate::word_as(scratch))
    )
    .into_ret()
    .u32();
    let forward = read_words(e, forward);
    let space = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    let scratch = frame.point();
    let up = typed_call!(
        crate::draw::FAMILY,
        0x0045_bba0,
        crate::draw::packet::rotation_column_0(e, crate::word_as(space), crate::word_as(scratch))
    )
    .into_ret()
    .u32();
    let up = read_words(e, up);
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    e.call(
        0x00ad_7940,
        &args![audio, up[0], up[1], up[2], forward[0], forward[1], forward[2]],
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if cell != 0 {
        let level = typed_call!(
            crate::ai::FAMILY,
            0x0088_5560,
            crate::ai::actor_steps::water_depth(
                e,
                crate::word_as(this),
                crate::word_as(pz),
                crate::word_as(cell)
            )
        )
        .into_ret()
        .f64();
        let underwater = level >= e.global::<f64>(0x0108_b0b0);
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        e.call(0x00ad_7990, &args![audio, underwater as u32]);
    }
    for (bit, destination) in [
        (2u32, LISTENER_POINT),
        (4, LISTENER_DIRECTION),
        (8, TERRAIN_POINT),
    ] {
        let flags = e.global::<u32>(CAMERA_STATIC_FLAGS);
        if flags & bit == 0 {
            e.set_global(CAMERA_STATIC_FLAGS, flags | bit);
            copy_words(e, destination, ZERO_VECTOR, 3);
        }
    }
    // ---- how far the camera moved since the listener / terrain points ----
    let (x, y) = (f32::from_bits(px), f32::from_bits(py));
    let flat = frame.point();
    let built = point_new(e, flat, x, y, 0.0);
    let out = frame.point();
    let difference = point_sub(e, built, out, LISTENER_POINT);
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(difference))
    )
    .into_ret()
    .f32();
    let moved = typed_call!(
        crate::magic::FAMILY,
        0x0040_8860,
        crate::magic::effect_setting::float_abs(e, crate::word_as(length))
    )
    .into_ret()
    .f32();
    let flat = frame.point();
    let built = point_new(e, flat, x, y, 0.0);
    let out = frame.point();
    let difference = point_sub(e, built, out, TERRAIN_POINT);
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(difference))
    )
    .into_ret()
    .f32();
    let terrain_moved = typed_call!(
        crate::magic::FAMILY,
        0x0040_8860,
        crate::magic::effect_setting::float_abs(e, crate::word_as(length))
    )
    .into_ret()
    .f32();
    let facing = frame.point();
    copy_words(e, facing, ZERO_VECTOR, 3);
    let space = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    let bounds = typed_call!(
        crate::draw::FAMILY,
        0x0045_bbe0,
        crate::draw::packet::camera_port(e, crate::word_as(space))
    )
    .into_ret()
    .u32();
    let log_input = e.mem.f32(bounds + 4);
    let logarithm = typed_call!(
        crate::forms::FAMILY,
        0x004b_1460,
        crate::forms::inventory_updates::globalfunc_query_crt_arc_tangent(
            e,
            crate::word_as(log_input)
        )
    )
    .into_ret()
    .f64();
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0050_8070,
        crate::forms::fields::read_f32_at_110(e, crate::word_as(space))
    )
    .into_ret()
    .f64();
    let ratio = (x87_step(logarithm) / size).single();
    let threshold =
        (x87_step(1.0) - x87_step(ratio as f64) / e.global::<f64>(0x0102_40b0)).single();
    let scratch = frame.point();
    let direction = typed_call!(
        crate::draw::FAMILY,
        0x0045_bba0,
        crate::draw::packet::rotation_column_0(e, crate::word_as(space), crate::word_as(scratch))
    )
    .into_ret()
    .u32();
    copy_words(e, facing, direction, 3);
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(facing))
    );
    let alignment = typed_call!(
        leaf::FAMILY,
        0x004b_6190,
        leaf::point3_dot(e, LISTENER_DIRECTION, facing)
    );
    if moved as f64 > e.global::<f64>(0x0102_40c0) || (threshold as f64) > alignment as f64 || snap
    {
        let adjusted = typed_call!(
            crate::dispatch::FAMILY,
            0x005d_c270,
            crate::dispatch::forward::tesscriptfunctions_forward_3(e, crate::word_as(threshold))
        )
        .into_ret()
        .f32();
        let [dx, dy, dz] = read_words(e, facing);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0057_d0a0,
            crate::forms::grass_points::fn_0057d0a0(
                e,
                crate::word_as(px),
                crate::word_as(py),
                crate::word_as(pz),
                crate::word_as(dx),
                crate::word_as(dy),
                crate::word_as(dz),
                crate::word_as(adjusted)
            )
        );
        let flat = frame.point();
        let built = point_new(e, flat, x, y, 0.0);
        copy_words(e, LISTENER_POINT, built, 3);
        copy_words(e, LISTENER_DIRECTION, facing, 3);
    }
    // ---- the terrain manager ----
    if !skip_terrain
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32()
            != 0
    {
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let terrain = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::ai::FAMILY,
            0x0097_4d90,
            crate::ai::movement::byte_at_28(e, crate::word_as(terrain))
        )
        .into_ret()
        .u8()
            != 0
        {
            let place = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            let world_space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            let terrain = typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(
                    e,
                    crate::word_as(world_space)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_ca90,
                crate::distant_terrain::terrain_manager::update(
                    e,
                    crate::word_as(terrain),
                    crate::word_as(place),
                    crate::word_as(0xfu32)
                )
            );
        } else if terrain_moved as f64 > e.global::<f64>(0x0102_8338) || snap {
            let place = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            let world_space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            let terrain = typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(
                    e,
                    crate::word_as(world_space)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_ca90,
                crate::distant_terrain::terrain_manager::update(
                    e,
                    crate::word_as(terrain),
                    crate::word_as(place),
                    crate::word_as(0xfu32)
                )
            );
            let flat = frame.point();
            let built = point_new(e, flat, x, y, 0.0);
            copy_words(e, TERRAIN_POINT, built, 3);
        }
        let place = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let terrain = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_cdb0,
            crate::distant_terrain::terrain_manager::update_morph_parameters(
                e,
                crate::word_as(terrain),
                crate::word_as(place)
            )
        );
    }
    // ---- cached positions and the camera rigid body ----
    let player_point = e.global::<u32>(0x011e_07d0);
    if player_point != 0 {
        let point = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(player_point))
        )
        .into_ret()
        .u32();
        let cached = member(this, PlayerCharacter::Cached1stPersonCameraPos);
        copy_words(e, cached, point, 3);
    }
    let quaternion = frame.at(CU_QUATERNION);
    copy_words(e, quaternion, 0x011a_9ea4, 4);
    let space = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    let point = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(space))
    )
    .into_ret()
    .u32();
    let cached = member(this, PlayerCharacter::CachedWorldCameraPos);
    copy_words(e, cached, point, 3);
    let rigid_body = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, member(this, PlayerCharacter::spCameraRigidBody))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_e160,
        crate::havok::keyframe::apply_hard_keyframe(
            e,
            crate::word_as(rigid_body),
            crate::word_as(cached),
            crate::word_as(quaternion),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0290,
        crate::ai::process_actions::player_character_update_first_person_zoom(
            e,
            crate::word_as(this)
        )
    );
}

impl CameraFrame {
    fn at(&self, offset: u32) -> u32 {
        self.base + offset
    }

    /// A fresh 12-byte point.
    fn point(&mut self) -> u32 {
        let address = self.base + self.next;
        self.next += 12;
        address
    }

    /// A fresh 36-byte matrix.
    fn matrix(&mut self) -> u32 {
        let address = self.base + self.next;
        self.next += 36;
        address
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0093_8180,
            player_character_construct(Ptr<PlayerCharacter>) -> Ptr<PlayerCharacter>
        ),
        entry!(0x0093_97b0, fn_009397b0(Ptr<PlayerCharacter>, u8) -> Ptr),
        entry!(0x0093_98d0, fn_009398d0(Ptr<PlayerCharacter>)),
        entry!(
            0x0093_a7c0,
            player_character_set_actor_base_value(Ptr<PlayerCharacter>, u32, i32)
        ),
        entry!(0x0093_a850, fn_0093a850(Ptr<PlayerCharacter>, u32, f32)),
        entry!(0x0093_a8f0, fn_0093a8f0(Ptr<PlayerCharacter>, u32, i32)),
        entry!(0x0093_aa10, fn_0093aa10(Ptr<PlayerCharacter>, u32, f32)),
        entry!(
            0x0093_b3a0,
            fn_0093b3a0(Ptr<PlayerCharacter>, u32, i32, Ptr)
        ),
        entry!(
            0x0093_b7a0,
            fn_0093b7a0(Ptr<PlayerCharacter>, u32, f32, Ptr)
        ),
        entry!(
            0x0093_bba0,
            player_character_get_water_cell(Ptr<PlayerCharacter>, f32) -> u32
        ),
        entry!(
            0x0093_bea0,
            player_character_handle_position_player_request(Ptr<PlayerCharacter>) -> bool
        ),
        entry!(
            0x0093_c200,
            player_character_position_player(
                Ptr<PlayerCharacter>,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                Ptr,
                bool,
            )
        ),
        entry!(
            0x0093_cdf0,
            player_character_fast_travel(Ptr<PlayerCharacter>, Ptr)
        ),
        entry!(
            0x0093_d500,
            player_character_clear_cells_if_target_not_loaded(Ptr<PlayerCharacter>, Ptr, Ptr)
        ),
        entry!(0x0093_d660, fn_0093d660(Ptr<PlayerCharacter>) -> bool),
        entry!(
            0x0093_db60,
            player_character_center_on_cell(Ptr<PlayerCharacter>, u32, Ptr)
        ),
        entry!(0x0093_dd80, fn_0093dd80(Ptr<PlayerCharacter>)),
        entry!(0x0093_df50, fn_0093df50(Ptr<PlayerCharacter>)),
        entry!(
            0x0094_45b0,
            fn_009445b0(Ptr<PlayerCharacter>, f32, bool, Ptr, u32) -> u8
        ),
        entry!(
            0x0094_6020,
            timed_curve_start(Ptr<TimedCurve>, f32, f32, f32) -> bool
        ),
        entry!(
            0x0094_62c0,
            player_character_ammo_swap_helper(Ptr<PlayerCharacter>, bool, bool)
        ),
        entry!(0x0094_66d0, fn_009466d0(Ptr<PlayerCharacter>, f32, bool)),
        entry!(0x0094_7d10, fn_00947d10(Ptr<PlayerCharacter>)),
        entry!(0x0094_7d80, fn_00947d80(Ptr<PlayerCharacter>)),
        entry!(0x0094_8030, fn_00948030(Ptr<PlayerCharacter>) -> u32),
        entry!(
            0x0094_8050,
            player_character_clear_map_marker_struct_list(Ptr<PlayerCharacter>)
        ),
        entry!(
            0x0094_80c0,
            player_character_reset_map_marker_struct_list(Ptr<PlayerCharacter>)
        ),
        entry!(0x0094_81d0, fn_009481d0(Ptr<PlayerCharacter>)),
        entry!(0x0094_8310, fn_00948310(Ptr<PlayerCharacter>) -> bool),
        entry!(
            0x0094_a0c0,
            fn_0094a0c0(Ptr<PlayerCharacter>, Ptr, Ptr, bool)
        ),
        entry!(
            0x0094_a8c0,
            player_character_update_ufo_camera(Ptr<PlayerCharacter>)
        ),
        entry!(
            0x0094_ae40,
            player_character_update_camera(Ptr<PlayerCharacter>, bool, bool)
        ),
        entry!(
            0x0094_c3d0,
            fn_0094c3d0(Ptr<PlayerCharacter>, u32, u32) -> f32
        ),
    ]
}
