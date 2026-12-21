use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `VATS` (Xbox PDB), 0x48 bytes. The `commandList` (a `BSSimpleList<VATS_COMMAND *>`) is the
    /// first two words, so the object doubles as the list's head node in the list calls.
    pub struct Vats: 0x48 {
        /// `eMode` (Xbox PDB): 0 none, 1 target select, 2 menu, 3 scan, 4 playback.
        0x08 eMode: i32,
        /// `pCameraList` (Xbox PDB): `BSSimpleList<BGSCameraShot *>*`.
        0x0C pCameraList: Ptr,
        /// `pCamera` (Xbox PDB): `BGSCameraShot*`.
        0x10 pCamera: Ptr,
        /// `fCameraTimer` (Xbox PDB).
        0x14 fCameraTimer: f32,
        /// `fCameraMinTimer` (Xbox PDB).
        0x18 fCameraMinTimer: f32,
        /// `pFirstProjectile` (Xbox PDB).
        0x1C pFirstProjectile: Ptr,
        /// `pLastProjectile` (Xbox PDB).
        0x20 pLastProjectile: Ptr,
        /// `pMeleeAttack` (Xbox PDB): `TESIdleForm*`.
        0x24 pMeleeAttack: Ptr,
        /// `pImagespaceMod` (Xbox PDB).
        0x28 pImagespaceMod: Ptr,
        /// `pTransitionImagespaceMod` (Xbox PDB).
        0x2C pTransitionImagespaceMod: Ptr,
        /// `bAiming` (Xbox PDB).
        0x30 bAiming: bool,
        /// `spVATSLight` (Xbox PDB): `NiPointer<ShadowSceneLight>`.
        0x34 spVATSLight: Ptr,
        /// `bFirstVatsAttack` (Xbox PDB).
        0x38 bFirstVatsAttack: bool,
        /// `iKillCount` (Xbox PDB).
        0x3C iKillCount: i32,
        /// `pUnEquipWeapon` (Xbox PDB): `TESBoundObject*`.
        0x40 pUnEquipWeapon: Ptr,
        /// `pUnEquipExtra` (Xbox PDB): `ExtraDataList*`.
        0x44 pUnEquipExtra: Ptr,
    }
}

layout! {
    /// `VATS_COMMAND` (Xbox PDB), 0x28 bytes.
    pub struct VatsCommand: 0x28 {
        /// `eAction` (Xbox PDB): `ActionPoints::Action`.
        0x00 eAction: u32,
        /// `bSuccess` (Xbox PDB).
        0x04 bSuccess: bool,
        /// `bIronSights` (Xbox PDB).
        0x05 bIronSights: bool,
        /// `bStranger` (Xbox PDB).
        0x06 bStranger: bool,
        /// `bParalyzingPalm` (Xbox PDB).
        0x07 bParalyzingPalm: bool,
        /// `cFireShots` (Xbox PDB).
        0x08 cFireShots: u8,
        /// `cFakeFireShots` (Xbox PDB).
        0x09 cFakeFireShots: u8,
        /// `pTarget` (Xbox PDB): `TESObjectREFR*`.
        0x0C pTarget: Ptr,
        /// `eLimb` (Xbox PDB): `ActorValue::Index`.
        0x10 eLimb: i32,
        /// `pHitData` (Xbox PDB): `HitData*`.
        0x14 pHitData: Ptr,
        /// `fTotalDamage` (Xbox PDB).
        0x18 fTotalDamage: f32,
        /// `fCumulativeDamage` (Xbox PDB).
        0x1C fCumulativeDamage: f32,
        /// `fActionPoints` (Xbox PDB).
        0x20 fActionPoints: f32,
        /// `bMissFortune` (Xbox PDB).
        0x24 bMissFortune: bool,
    }
}

/// Removes the first node of a list: the head node stays and takes the second node's item and link
/// (or its item becomes 0 when it is the only node).
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
/// `list.remove(&item)`: unlinks the node whose item equals `[argument]`.
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
/// Allocation (cdecl, one size word).
const ALLOCATE: u32 = 0x0040_1000;
/// Constructor of a `VATS_COMMAND` in a 0x28-byte block (returns `this`).
const COMMAND_CONSTRUCTOR: u32 = 0x009c_a4a0;
/// Setting object to the address of its float value (`this + 4`, or a static zero when null).
const SETTING_FLOAT_POINTER: u32 = 0x0040_3e20;
/// The same for an integer setting.
const SETTING_INT_POINTER: u32 = 0x0043_d4d0;
/// Float value of a setting (through `SETTING_FLOAT_POINTER`), returned in `ST0`.
const SETTING_FLOAT_VALUE: u32 = 0x0045_0410;
/// `BGSCameraShot::FreeCamera` (Xbox PDB).
const FREE_CAMERA: u32 = 0x0058_ce50;
/// `BGSCameraShot::IsInitialized` (Xbox PDB), byte result.
const CAMERA_IS_INITIALIZED: u32 = 0x0058_d630;
/// `BGSCameraShot::InitCamera` (Xbox PDB): `(actor, kind)`.
const INIT_CAMERA: u32 = 0x0058_c5d0;
/// Camera shot: sets the first view target (one word; the name is by use).
const CAMERA_SET_VIEW_TARGET: u32 = 0x0058_cbc0;
/// Camera shot: sets the second view target (one word; the name is by use).
const CAMERA_SET_SECOND_TARGET: u32 = 0x0058_ccf0;
/// Camera shot: advances it to a playback time (one float).
const CAMERA_ADVANCE: u32 = 0x0058_cf60;
/// Camera shot: writes its position to an output block (one pointer), returns that pointer.
const CAMERA_POSITION: u32 = 0x0058_d510;
const WORD_AT_0X2C: u32 = 0x0055_b980;
const WORD_AT_0X38: u32 = 0x009e_32d0;
const WORD_AT_0X3C: u32 = 0x0063_9b40;
const WORD_AT_0X40: u32 = 0x008d_6f30;
const FLOAT_AT_0X50: u32 = 0x009d_1b30;
const FLOAT_AT_0X54: u32 = 0x009d_1b50;
const FLOAT_AT_0X58: u32 = 0x0050_81b0;
/// Camera shot: byte result (body not read); when true the update asks the actor's process for a
/// preferred target.
const CAMERA_TEST_0058D4F0: u32 = 0x0058_d4f0;
/// Shot object: the three kind tests the update tries in order (byte results; the first tests
/// bits 0 and 1 of the byte at `+0x28`).
const SHOT_FLAG_FIRST: u32 = 0x0058_b4a0;
const SHOT_FLAG_SECOND: u32 = 0x0058_b4d0;
const SHOT_FLAG_THIRD: u32 = 0x0058_b4f0;
/// Picks a shot for `(actor, target)`; `this` is the object at `0x011ca700`.
const SELECT_SHOT: u32 = 0x0058_bb50;
/// Returns `this + 0x20` (the camera list embedded in a shot).
const SHOT_CAMERA_LIST: u32 = 0x0089_1170;
/// `ImageSpaceModifierInstance::Stop` (Xbox PDB), cdecl, one word.
const IMAGESPACE_STOP: u32 = 0x0052_93f0;
/// `ImageSpaceModifierInstanceForm::Trigger` (Xbox PDB), cdecl, three words.
const IMAGESPACE_FORM_TRIGGER: u32 = 0x0052_99a0;
/// `ImageSpaceModifierInstanceRB::Trigger` (Xbox PDB), cdecl, seven words.
const IMAGESPACE_RB_TRIGGER: u32 = 0x0052_a440;
/// Updates a running image-space modifier: four words after `this`.
const IMAGESPACE_UPDATE: u32 = 0x0052_9df0;
/// Image-space modifier: one float (called with the strength).
const IMAGESPACE_SET_STRENGTH: u32 = 0x0063_f790;
/// Image-space modifier: one flag word, called on a freshly triggered modifier.
const IMAGESPACE_ACTIVATE: u32 = 0x005b_bd60;
/// `BSTimer::SetGlobalTimeMultiplier` (Xbox PDB): `(multiplier, flag)`.
const SET_GLOBAL_TIME_MULTIPLIER: u32 = 0x00aa_4db0;
/// Frame time on the timer object, returned in `ST0` (callers store it as a double).
const TIMER_DELTA: u32 = 0x0084_d030;
/// The frame time's divisor, returned in `ST0`.
const TIMER_DIVISOR: u32 = 0x0071_6440;
/// The player-side time factor, returned in `ST0`.
const PLAYER_TIME_FACTOR: u32 = 0x0094_43f0;
/// `HUDMainMenu::SetMenuMode` (Xbox PDB), cdecl, one word.
const HUD_SET_MENU_MODE: u32 = 0x0077_1700;
/// `MiscStatManager::Increment` (Xbox PDB), cdecl, one stat number.
const STAT_INCREMENT: u32 = 0x004d_5c60;
/// `Actor::GetAnimation` (Xbox PDB), no stack words.
const ACTOR_GET_ANIMATION: u32 = 0x008b_70d0;
/// `Actor::GetAnimAction` (Xbox PDB).
const ACTOR_GET_ANIM_ACTION: u32 = 0x008a_7570;
/// `Animation::SpecialIdleFree` (Xbox PDB): two words after `this`.
const SPECIAL_IDLE_FREE: u32 = 0x0049_8910;
/// `Animation::SpecialIdleQueue` (Xbox PDB): `(idle, section)`.
const SPECIAL_IDLE_QUEUE: u32 = 0x0049_7ca0;
/// `Actor::GetCurrentWeapon` (Xbox PDB).
const ACTOR_GET_CURRENT_WEAPON: u32 = 0x008a_1710;
/// `Actor::GetAlphaMult` (Xbox PDB), returns `ST0`.
const ACTOR_GET_ALPHA_MULT: u32 = 0x008c_4850;
/// `Actor::SetAlphaMult` (Xbox PDB), one float.
const ACTOR_SET_ALPHA_MULT: u32 = 0x008c_4890;
/// `Actor::UpdateAlpha` (Xbox PDB).
const ACTOR_UPDATE_ALPHA: u32 = 0x008c_4640;
/// `FalloutAudio::MysteriousStrangerAppears` (Xbox PDB), no words.
const STRANGER_APPEARS_SOUND: u32 = 0x0082_ed80;
/// `Actor::SetIronSights` (Xbox PDB): three words.
const ACTOR_SET_IRON_SIGHTS: u32 = 0x008b_b650;
/// `Actor::SetBlock` (Xbox PDB): one word.
const ACTOR_SET_BLOCK: u32 = 0x0089_4cc0;
/// `Actor::UnEquipObject` (Xbox PDB): six words.
const ACTOR_UNEQUIP_OBJECT: u32 = 0x0088_d7d0;
/// `Actor::RestoreActorValue` (Xbox PDB): `(actor value, amount)`.
const ACTOR_RESTORE_ACTOR_VALUE: u32 = 0x0088_b740;
/// `ActionPoints::IsAttackAction` (Xbox PDB), cdecl, one action number.
const IS_ATTACK_ACTION: u32 = 0x0066_dde0;
/// Cdecl test on an action number: true for 7 and 8 (body read).
const IS_ACTION_SEVEN_OR_EIGHT: u32 = 0x0066_de80;
/// `BGSEntryPoint::HandleEntryPoint` (Xbox PDB), cdecl, five words.
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// `PlayerCharacter::SetFirstPerson` (Xbox PDB): one flag.
const PLAYER_SET_FIRST_PERSON: u32 = 0x0095_0110;
/// `TESIdleManager::GetIdleToPlay` (Xbox PDB): `(actor, target)` after `this`.
const GET_IDLE_TO_PLAY: u32 = 0x0060_0950;
/// `TESIdleForm::GetIdleAnimGroupSection` (Xbox PDB).
const IDLE_GET_ANIM_GROUP_SECTION: u32 = 0x005f_f160;
/// Formatted message output (cdecl, variable words).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// `Pathing::FindSafeStraightLinePathPoint` (Xbox PDB), cdecl, `(actor, target, reach, out)`.
const FIND_SAFE_PATH_POINT: u32 = 0x006d_3780;
/// `TESObjectREFR::SetLocationOnReference` (Xbox PDB): one position pointer.
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// `Animation::UpdateSceneGraphNoController` (Xbox PDB).
const UPDATE_SCENE_GRAPH: u32 = 0x0049_3bd0;
/// `CombatUtilities::GetWeaponReach` (Xbox PDB), cdecl `(actor, weapon)`, returns `ST0`.
const GET_WEAPON_REACH: u32 = 0x009a_69c0;
/// Byte result on a weapon (body not read); when true the reach is scaled by a second setting.
const WEAPON_TEST_006450C0: u32 = 0x0064_50c0;
/// `bhkCollisionFilter::SetMultiLayerCollision` (Xbox PDB), cdecl, three words.
const SET_MULTI_LAYER_COLLISION: u32 = 0x00c8_2870;
/// `GetAVObjectForCollidable` (Xbox PDB), cdecl, one word.
const GET_AV_OBJECT_FOR_COLLIDABLE: u32 = 0x004b_5820;
/// `TESObjectREFR::FindReferenceFor3D` (Xbox PDB), cdecl, one word.
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
/// `MobileObject::GetCharController` (Xbox PDB).
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// Collision group of a character controller (body not read).
const CONTROLLER_COLLISION_GROUP: u32 = 0x0081_9250;
/// Collision group used without a controller (no words; body not read).
const WORLD_COLLISION_GROUP: u32 = 0x005d_be10;
/// Ray-cast filter-info word: constructor (one word), set layer (one word), set group (one word).
const FILTER_INFO_CONSTRUCTOR: u32 = 0x008c_71b0;
const FILTER_INFO_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_INFO_SET_GROUP: u32 = 0x0059_ce80;
/// Ray query (0xb0 bytes): constructor and the setters the line-of-sight code calls (one word
/// each: the filter-info value, the from and to positions, the collector).
const RAY_QUERY_CONSTRUCTOR: u32 = 0x004a_3c20;
const RAY_QUERY_SET_FILTER: u32 = 0x004a_3f70;
const RAY_QUERY_SET_FROM: u32 = 0x004a_3da0;
const RAY_QUERY_SET_TO: u32 = 0x004a_3eb0;
const RAY_QUERY_SET_COLLECTOR: u32 = 0x004a_3fb0;
/// `hkpAllRayHitCollector::hkpAllRayHitCollector` and `~hkpAllRayHitCollector` (Xbox PDB).
const RAY_COLLECTOR_CONSTRUCTOR: u32 = 0x004a_3a70;
const RAY_COLLECTOR_DESTRUCTOR: u32 = 0x004a_3bc0;
/// The hit list of the query is `RAY_HITS_SECOND(RAY_HITS_FIRST(query))`; its count is
/// `LIST_NEXT` of it (`[list + 4]`) and `RAY_HIT_AT(list, index)` is one hit.
const RAY_HITS_FIRST: u32 = 0x008c_dd90;
const RAY_HITS_SECOND: u32 = 0x0046_0140;
const RAY_HIT_AT: u32 = 0x004a_46b0;
/// Builds a hit record in an output block from a hit (one word); the record holds the collidable
/// at `+0x50`.
const HIT_RECORD_CONSTRUCTOR: u32 = 0x0069_6c30;
/// Process to the object the ray cast runs on (body not read).
const ACTOR_CONTROLLER_BASE: u32 = 0x0045_43c0;
/// `NiPoint2::NiPoint2(x, y)` (returns `this`).
const POINT2_CONSTRUCTOR: u32 = 0x0045_2dc0;
/// Vector arithmetic (bodies read): `out = this + rhs`, `out = this - rhs`, `out = this * s`,
/// `out = this * (1 / s)` (all `(out, operand)` after `this`, returning `out`), `this *= s` and
/// `this += rhs` (one operand after `this`, returning `this`), and `this == rhs` (byte result).
const POINT3_ADD: u32 = 0x0043_9e90;
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
const POINT3_TIMES: u32 = 0x0045_bb20;
const POINT3_TIMES_RECIPROCAL: u32 = 0x0053_d280;
const POINT3_SCALE: u32 = 0x0043_9180;
const POINT3_ADD_ASSIGN: u32 = 0x0063_c8a0;
const POINT3_EQUALS: u32 = 0x0043_90c0;
/// Vector length (`ST0`).
const POINT3_LENGTH: u32 = 0x0045_7990;
/// `NiPoint3::UnitizeGetLength` (Xbox PDB): normalizes in place, returns the length in `ST0`.
const POINT3_UNITIZE: u32 = 0x0045_7910;
/// Builds a matrix from an angle (one float after `this`; body not read).
const MATRIX_FROM_ANGLE: u32 = 0x004a_0c90;
/// Normalizes the vector `this` in place (calls the vector length; body not read further).
const VECTOR_NORMALIZE: u32 = 0x004a_0c10;
/// Cdecl `(out, vector, matrix)` returning `out` (body not read; the shape is from the call).
const MATRIX_TIMES_VECTOR: u32 = 0x004b_3ae0;
/// Actor to its model object (no stack words; body not read).
const ACTOR_MODEL_OBJECT: u32 = 0x0043_fcd0;
/// Object to the part the position math uses (no stack words; body not read).
const BOUND_NEXT_PART: u32 = 0x0045_bb80;
/// `Actor::GetHeight` (Xbox PDB), returns `ST0`.
const ACTOR_GET_HEIGHT: u32 = 0x0088_53a0;
/// `FLD [this + 0x698]` on the player (body read).
const PLAYER_FLOAT: u32 = 0x0070_c3b0;
/// Cdecl, five floats `(a, b, c, d, v)`: `((v - c) / (d - c)) * (b - a) + a` (body read).
const REMAP_FLOAT: u32 = 0x004b_3ab0;
/// Cdecl, two floats: `b < a ? a : b` (body read).
const FLOAT_MAX: u32 = 0x0040_4010;
/// Cdecl, two floats: `b <= a ? b : a` (body read).
const FLOAT_MIN: u32 = 0x0040_ebd0;
/// Cdecl, one index: `[0x011f91c8 + index * 4]` (body read); index 0 is the scene node used here.
const SCENE_NODE_BY_INDEX: u32 = 0x0045_0b80;
/// `ShadowSceneNode::RemoveLight` (Xbox PDB): one word.
const REMOVE_LIGHT: u32 = 0x00b5_eed0;
/// Light placement trace: ten words after `this`, returns `ST0` (body not read).
const LIGHT_TRACE: u32 = 0x00b5_b610;
/// Calls the smart pointer getter on a field of its object (body not read); the light setters
/// take its result.
const LIGHT_HANDLE: u32 = 0x004e_6540;
/// Light object setters (one pointer, or one float, each; bodies not read).
const LIGHT_SET_POSITION: u32 = 0x004f_00e0;
const LIGHT_SET_DIRECTION: u32 = 0x0050_dd50;
const LIGHT_SET_COLOUR: u32 = 0x004b_c2e0;
const LIGHT_SET_DIMMER: u32 = 0x0045_0f90;
/// `GetVATSLight` of the `VATS` object: `SMART_POINTER_GET(this + 0x34)` (body read).
const GET_VATS_LIGHT: u32 = 0x005d_8710;
/// Allocator for engine objects (cdecl, one size word).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
/// Constructor of the 0xfc-byte light object (returns `this`).
const LIGHT_CONSTRUCTOR: u32 = 0x00a7_d670;
/// No stack words: returns the object the mode-2 change marks (body not read).
const INTERFACE_OBJECT_GETTER: u32 = 0x0070_5910;
/// Sets the byte at `this + 0x2b5` when the byte at `+0x2b4` is set (body read).
const INTERFACE_MARK_DIRTY: u32 = 0x0080_09d0;
/// Getter on the object at `0x011dea0c` (tail-calls `007fdf30`).
const HOLDER_GET_OBJECT: u32 = 0x0087_7720;
/// Two calls on that getter's result with the number 6 (one word each; bodies not read).
const HOLDER_OBJECT_SELECT: u32 = 0x00a2_5410;
const HOLDER_OBJECT_APPLY: u32 = 0x00a2_4280;
/// Actor to its base object (no stack words; body not read).
const REFERENCE_BASE: u32 = 0x0041_81e0;
/// Body-part data getter (no stack words; body not read).
const BODY_PART_DATA: u32 = 0x006a_9540;
/// `BGSBodyPartData::GetBodyPart_ov2` and `GetBodyPart` (Xbox PDB): one word after `this`.
const GET_BODY_PART_BY_LIMB: u32 = 0x005e_5130;
const GET_BODY_PART: u32 = 0x005e_50f0;
/// `TESObjectREFR::GetDismembered` (Xbox PDB): one limb word.
const GET_DISMEMBERED: u32 = 0x0057_3090;
/// Body part to its node name (no stack words; body not read).
const BODY_PART_NODE_NAME: u32 = 0x0043_b230;
/// Cdecl `(root object, node name)`: finds the node (body not read).
const FIND_NODE_BY_NAME: u32 = 0x004a_ae30;
/// Bounds-checked element getter at `this + 0x9c` (one index word).
const ARRAY_ELEMENT_BY_INDEX: u32 = 0x0045_bc00;
/// Animation to an action object (one word, 4); the action object to its record; two tests on the
/// record (bodies read: each forwards a 16-bit field to a cdecl test).
const ANIMATION_ACTION_OBJECT: u32 = 0x0049_1040;
const ACTION_RECORD: u32 = 0x0048_f7f0;
const ACTION_RECORD_TEST_FIRST: u32 = 0x0049_37c0;
const ACTION_RECORD_TEST_SECOND: u32 = 0x0049_37e0;
/// Animation: count for a kind (one word, 4; body read: an indexed table lookup).
const ANIMATION_KIND_COUNT: u32 = 0x0070_f490;
/// Animation: a 16-bit value for a kind (one word, 4); and the cdecl test on it.
const ANIMATION_SLOT_VALUE: u32 = 0x0043_01b0;
const SLOT_VALUE_TEST: u32 = 0x005f_25d0;
/// Queued idle: finished test (reads `this + 0x18` through the smart pointer getter).
const QUEUED_IDLE_FINISHED: u32 = 0x0049_0e40;
/// Actor state tests (no stack words; bodies not read).
const ACTOR_STATE_TEST_FIRST: u32 = 0x0043_7bf0;
const ACTOR_STATE_TEST_SECOND: u32 = 0x0043_7bd0;
/// Starts the action for the player: `(0x400, flag)`; for another actor: `(flag)`.
const PLAYER_START_ACTION: u32 = 0x0096_6ea0;
const ACTOR_START_ACTION: u32 = 0x005c_e9d0;
/// Actor state get and set (one word for the setter; bodies not read).
const ACTOR_GET_FLAG_STATE: u32 = 0x008a_6970;
const ACTOR_SET_FLAG_STATE: u32 = 0x008a_6840;
/// `ItemChange::HasModEffectActive_ov2` (Xbox PDB): one word after `this`.
const ITEM_HAS_MOD_EFFECT: u32 = 0x004b_da70;
/// Reference flag test (one word) and change (two words) after `this`.
const REFERENCE_FLAG_TEST: u32 = 0x0044_4d00;
const REFERENCE_FLAG_CHANGE: u32 = 0x005d_e0a0;
/// Hit data: sets a counter (two words after `this`; body not read).
const HIT_DATA_SET_COUNTER: u32 = 0x0040_7e00;
/// Value read off a target (returns `ST0`; body not read).
const TARGET_LAST_VALUE: u32 = 0x0056_8ad0;

// ---- the VATS object and its statics ----------------------------------------------------------

/// The `VATS` singleton.
pub(crate) const VATS_SINGLETON: u32 = 0x011f_2250;

/// `PlayerCharacter` pointer (`PlayerCharacter::pSingleton`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// Object whose getter `00877720` the update and the mode change call.
const INTERFACE_HOLDER: u32 = 0x011d_ea0c;
/// Object at `0x011ca700`, `this` of the shot selection.
const SHOT_SELECTOR: u32 = 0x011c_a700;
/// Object at `0x011cb6a0`, `this` of `TESIdleManager::GetIdleToPlay`.
const IDLE_MANAGER_POINTER: u32 = 0x011c_b6a0;
/// The timer object, `this` of `00aa4db0` and `0084d030`.
const TIMER_OBJECT: u32 = 0x011f_6394;
/// Weapon used when the player has none.
const DEFAULT_WEAPON: u32 = 0x011c_a278;

// The statics of vats.cpp, by role (read from their use; the names are not from the PDB).
/// Camera stage of the running command (0, 1 or 2), compared with the camera shot's count.
const CAMERA_STAGE: u32 = 0x011f_21b8;
/// Shot forced for the next command; and a second forced shot that is cleared when used.
const FORCED_SHOT_FIRST: u32 = 0x011f_21c0;
const FORCED_SHOT_SECOND: u32 = 0x011f_21c4;
/// The camera kind chosen from the shot's kind tests (0, 1 or 2), passed to `InitCamera`.
const CAMERA_KIND: u32 = 0x011f_21c8;
/// Target reference of the command being played.
const TARGET_REFERENCE: u32 = 0x011f_21cc;
/// Byte set when the mode returns to 0.
const MENU_MODE_CHANGED: u32 = 0x011f_21d0;
/// Byte: the head action has started.
const ACTION_STARTED: u32 = 0x011f_21d2;
/// Byte: the first-person view must be switched off again.
const FIRST_PERSON_PENDING: u32 = 0x011f_21d3;
/// Float: playback time.
const PLAYBACK_TIME: u32 = 0x011f_21d4;
/// Float: time since the current camera shot began.
const PLAYBACK_SHOT_TIME: u32 = 0x011f_21d8;
/// The shot picked for the command (0 or a shot object).
const SELECTED_SHOT: u32 = 0x011f_21dc;
/// Float: countdown that ends the playback.
const END_COUNTDOWN: u32 = 0x011f_21e0;
/// Byte: the player was put into the action state of `HOLDER_OBJECT_APPLY` during an attack.
const SLOW_MOTION_ACTION: u32 = 0x011f_21e4;
/// Actor the commands with `VATS_COMMAND::bStranger` (Xbox PDB) set run on (the global's own name
/// is unconfirmed).
const STRANGER_ACTOR: u32 = 0x011f_21e8;
/// Actor the commands with `VATS_COMMAND::bMissFortune` (Xbox PDB) set run on (unconfirmed).
const MISS_FORTUNE_ACTOR: u32 = 0x011f_21ec;
/// Actor of the command being played (the player, or one of the two above).
const CURRENT_ACTOR: u32 = 0x011f_21f0;
/// Counter the update resets once it is above 1.
const LAST_COMMAND_COUNTER: u32 = 0x011f_231c;
/// The command the camera was last set up for.
const LAST_COMMAND: u32 = 0x011f_2320;
/// Three floats: the default look-at position and the vector the shot position is compared with.
const DEFAULT_POSITION: u32 = 0x011f_426c;
/// Slow-motion state: a byte, the saved time and the blend factor.
const SLOW_MOTION_ACTIVE: u32 = 0x011c_a728;
const SLOW_MOTION_SAVED_TIME: u32 = 0x011c_a72c;
const SLOW_MOTION_BLEND: u32 = 0x011c_a730;

// Settings: the address of the setting object, passed as `this` to the value getters.
const QUIT_DELAY_SETTING: u32 = 0x011c_e338;
const MIN_SHOT_TIME_SETTING: u32 = 0x011c_e368;
const SHOT_IDLE_LIMIT_SETTING: u32 = 0x011c_e8c4;
const STRANGER_REACH_SETTING: u32 = 0x011c_e888;
const REACH_FACTOR_NO_WEAPON_SETTING: u32 = 0x011c_f138;
const REACH_FACTOR_WEAPON_TEST_SETTING: u32 = 0x011c_f748;
const MODIFIER_STRENGTH_SETTING: u32 = 0x011c_f700;
const MODIFIER_LIMIT_SETTING: u32 = 0x011c_fb04;
/// Integer setting: the distance added to a target's bound in the camera stage decision.
const CAMERA_DISTANCE_SETTING: u32 = 0x011c_f81c;
/// Integer setting `FreeHeadAction` compares a target's value with.
const HEAD_ACTION_LIMIT_SETTING: u32 = 0x011c_e7e4;
/// The four float settings of the mode-4 transition modifier.
const TRANSITION_SETTING_A: u32 = 0x011c_e6d8;
const TRANSITION_SETTING_B: u32 = 0x011c_f1f8;
const TRANSITION_SETTING_C: u32 = 0x011c_e424;
const TRANSITION_SETTING_D: u32 = 0x011c_e564;
/// The eight settings the light placement reads (they sit in the class's static `SettingT` block,
/// Xbox PDB `VATS::fVATSLight*` / `fVatsLightColor*`; which is which is not confirmed).
const LIGHT_SETTING_011F2304: u32 = 0x011f_2304;
const LIGHT_SETTING_011F222C: u32 = 0x011f_222c;
const LIGHT_SETTING_011F220C: u32 = 0x011f_220c;
const LIGHT_SETTING_011F22CC: u32 = 0x011f_22cc;
const LIGHT_SETTING_011F22A8: u32 = 0x011f_22a8;
const LIGHT_SETTING_011F21F4: u32 = 0x011f_21f4;
const LIGHT_SETTING_011F2200: u32 = 0x011f_2200;
const LIGHT_SETTING_011F2298: u32 = 0x011f_2298;

// Constants of the data section.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const SIXTY_DOUBLE: u32 = 0x0101_2638;
const HALF_DOUBLE: u32 = 0x0101_1588;
const SHOT_TIME_THRESHOLD: u32 = 0x0101_6978;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const SLOW_FLOAT_A: u32 = 0x0101_41cc;
const SLOW_FLOAT_B: u32 = 0x0101_7870;
const HALF_FLOAT: u32 = 0x0101_6248;
const OFFSET_FLOAT: u32 = 0x0101_6410;
/// `"COMBAT: Bad VATS Melee Attack '%s' in the idle manager. ..."`.
const BAD_MELEE_ATTACK_FORMAT: u32 = 0x0109_06b0;

// ---- helpers ----------------------------------------------------------------------------------

/// The high byte of the x87 status word (`FNSTSW AX`, then `AH`) after `FCOM st0, operand`: C0
/// (`0x01`) when `st0 < operand`, C3 (`0x40`) when equal, nothing when `st0 > operand`, and
/// C0 | C2 | C3 (`0x45`) when either is a NaN.
fn x87_compare(st0: f64, operand: f64) -> u8 {
    if st0.is_nan() || operand.is_nan() {
        0x45
    } else if st0 > operand {
        0x00
    } else if st0 < operand {
        0x01
    } else {
        0x40
    }
}

/// The parity flag `TEST AH, mask` leaves (set when the masked byte has an even number of 1 bits),
/// which `JP` / `JNP` test.
fn parity_even(value: u8) -> bool {
    value.count_ones() % 2 == 0
}

fn list_is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

/// The item of a list node (`[ListItemSlot(node)]`).
fn list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

fn read_vec3(e: &Engine, address: u32) -> [u32; 3] {
    [
        e.mem.u32(address),
        e.mem.u32(address.wrapping_add(4)),
        e.mem.u32(address.wrapping_add(8)),
    ]
}

fn write_vec3(e: &mut Engine, address: u32, value: [u32; 3]) {
    e.mem.set_u32(address, value[0]);
    e.mem.set_u32(address.wrapping_add(4), value[1]);
    e.mem.set_u32(address.wrapping_add(8), value[2]);
}

/// Copies a float with `FLD` / `FSTP` (a signalling NaN is quieted).
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// A float setting the way the game pushes it (`FLD [value]`, `FSTP [ESP]`).
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    f32::from_bits(x87_quiet_bits(e.mem.u32(value)))
}

/// `frame time / divisor` as the update code computes it (`FSTP double`, `FDIVR double`).
fn frame_time(e: &mut Engine) -> f64 {
    let delta = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TIMER_OBJECT))
    )
    .into_ret()
    .f64();
    let divisor = typed_call!(
        crate::interface::FAMILY,
        0x0071_6440,
        crate::interface::fields::interfacemanager_read_timer_rate(e)
    )
    .into_ret()
    .f64();
    delta / divisor
}

fn set_time_multiplier(e: &mut Engine, multiplier: f32, flag: u32) {
    typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4db0,
        crate::bs_core::bstimer::bs_timer_set_global_time_multiplier(
            e,
            crate::word_as(TIMER_OBJECT),
            crate::word_as(multiplier),
            crate::word_as(flag)
        )
    );
}

fn stop_modifier(e: &mut Engine, this: Ptr<Vats>, field: Field<Vats, Ptr>) {
    let modifier = e.get(this, field);
    if !modifier.is_null() {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_93f0,
            crate::cell_refs::scene_effects::image_space_modifier_instance_stop(
                e,
                crate::word_as(modifier)
            )
        );
        e.set(this, field, Ptr::NULL);
    }
}

/// The light held by the `VATS` object, as `00559450(this + 0x34)` reads it.
fn held_light(e: &mut Engine, this: Ptr<Vats>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0x34))
    )
}

fn held_light_handle(e: &mut Engine, this: Ptr<Vats>) -> u32 {
    let light = held_light(e, this);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_6540,
        crate::cell_refs::methods::teswater_get_offset(e, crate::word_as(light))
    )
    .into_ret()
    .u32()
}

// Typed from 005ae380
// ---- the translated functions -----------------------------------------------------------------

/// `VATS::GetCount` (Xbox PDB; the body is a plain list count, so the linker may have folded it
/// with other list code): the number of nodes of the list whose item is not null.
pub fn vats_get_count(e: &mut Engine, this: Ptr<Vats>) -> i32 {
    let mut count = 0;
    let mut node = this.addr();
    while node != 0 {
        if list_item(e, node) != 0 {
            count += 1;
        }
        node = list_next(e, node);
    }
    count
}

// Typed from 009c6ba0
/// `VATS::ClearData` (Xbox PDB): clears the command list, frees the camera shot and resets the
/// camera fields, and stops the two image-space modifiers.
pub fn vats_clear_data(e: &mut Engine, this: Ptr<Vats>) {
    typed_call!(
        crate::ai::FAMILY,
        0x009c_a410,
        crate::ai::vats::vats_clear_command_list(e, crate::word_as(this))
    );
    let camera = e.get(this, Vats::pCamera);
    if !camera.is_null() {
        typed_call!(
            crate::forms::FAMILY,
            0x0058_ce50,
            crate::forms::bgs_camera_shot::free_camera(e, crate::word_as(camera))
        );
    }
    e.set(this, Vats::pCameraList, Ptr::NULL);
    e.set(this, Vats::pCamera, Ptr::NULL);
    e.set(this, Vats::fCameraTimer, 0.0f32);
    e.set(this, Vats::fCameraMinTimer, 0.0f32);
    stop_modifier(e, this, Vats::pImagespaceMod);
    stop_modifier(e, this, Vats::pTransitionImagespaceMod);
}

// Typed from 009c6c30
/// `VATS::SetMode` (Xbox PDB): changes the mode (`force` runs the change even when the mode is the
/// same). The player becomes the current actor, then per mode: 0 (none) destroys the two special
/// actors, resets the timers, the camera and the image-space modifiers and un-equips the stored
/// weapon; 2 (menu) and 3 (scan) clear the stored weapon and create the VATS light when there is
/// none; 4 (playback) clears the counters, stops the modifiers and starts the transition modifier.
/// After the switch the mode is stored (a menu flag is set when it is 2) and, for mode 0, the HUD
/// menu mode is restored. Modes 2 and 3 reposition the light for the target reference; mode 0
/// removes the light from the scene.
pub fn vats_set_mode(e: &mut Engine, this: Ptr<Vats>, mode: i32, force: u8) {
    let current_mode = e.get(this, Vats::eMode);
    if mode != current_mode || force != 0 {
        let player = e.global::<u32>(PLAYER_POINTER);
        e.set_global(CURRENT_ACTOR, player);
        match mode as u32 {
            0 => {
                for special in [STRANGER_ACTOR, MISS_FORTUNE_ACTOR] {
                    let actor = e.global::<u32>(special);
                    if actor != 0 {
                        e.vcall(actor, 0x10, &args![1u32]);
                        e.set_global(special, 0u32);
                    }
                }
                set_time_multiplier(e, 1.0, 1);
                e.set_global(FORCED_SHOT_FIRST, 0u32);
                e.set_global(FORCED_SHOT_SECOND, 0u32);
                e.set_global(CAMERA_KIND, 0u32);
                let camera = e.get(this, Vats::pCamera);
                if !camera.is_null() {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0058_ce50,
                        crate::forms::bgs_camera_shot::free_camera(e, crate::word_as(camera))
                    );
                }
                e.set_global(CAMERA_STAGE, 0u32);
                e.set(this, Vats::pCameraList, Ptr::NULL);
                e.set(this, Vats::pCamera, Ptr::NULL);
                e.set(this, Vats::fCameraTimer, 0.0f32);
                e.set(this, Vats::fCameraMinTimer, 0.0f32);
                e.set(this, Vats::pFirstProjectile, Ptr::NULL);
                e.set(this, Vats::pLastProjectile, Ptr::NULL);
                e.set_global(SELECTED_SHOT, 0u32);
                e.set_global(FIRST_PERSON_PENDING, 0u8);
                stop_modifier(e, this, Vats::pImagespaceMod);
                stop_modifier(e, this, Vats::pTransitionImagespaceMod);
                e.set(this, Vats::bFirstVatsAttack, true);
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_b650,
                    crate::ai::actor_p6::set_iron_sights(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0089_4cc0,
                    crate::ai::actor_steps::set_block(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32)
                    )
                );
                let holder = e.global::<u32>(INTERFACE_HOLDER);
                let holder_object = typed_call!(
                    crate::game_update::FAMILY,
                    0x0087_7720,
                    crate::game_update::readers::controls(e, crate::word_as(holder))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::bs_core::FAMILY,
                    0x00a2_5410,
                    crate::bs_core::xcontrols::controls_clear_user_action(
                        e,
                        crate::word_as(holder_object),
                        crate::word_as(6u32)
                    )
                );
                let weapon = e.get(this, Vats::pUnEquipWeapon);
                if !weapon.is_null() {
                    let extra = e.get(this, Vats::pUnEquipExtra);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0088_d7d0,
                        crate::ai::actor_p2_equip::un_equip_object(
                            e,
                            crate::word_as(player),
                            crate::word_as(weapon),
                            crate::word_as(1u32),
                            crate::word_as(extra),
                            crate::word_as(0u32),
                            crate::word_as(1u32),
                            crate::word_as(1u32)
                        )
                    );
                    e.set(this, Vats::pUnEquipWeapon, Ptr::NULL);
                    e.set(this, Vats::pUnEquipExtra, Ptr::NULL);
                }
            }
            2 => {
                e.set(this, Vats::pUnEquipWeapon, Ptr::NULL);
                e.set(this, Vats::pUnEquipExtra, Ptr::NULL);
                let interface = e.call(INTERFACE_OBJECT_GETTER, &args![]).u32();
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0080_09d0,
                    crate::dispatch::methods::set_offset(e, crate::word_as(interface))
                );
                create_light_when_missing(e, 0x009c_6d3d);
            }
            3 => {
                e.set(this, Vats::pUnEquipWeapon, Ptr::NULL);
                e.set(this, Vats::pUnEquipExtra, Ptr::NULL);
                create_light_when_missing(e, 0x009c_6cb6);
            }
            4 => {
                e.set(this, Vats::pUnEquipWeapon, Ptr::NULL);
                e.set(this, Vats::pUnEquipExtra, Ptr::NULL);
                e.set(this, Vats::iKillCount, 0);
                e.set_global(PLAYBACK_TIME, 0.0f32);
                e.set_global(PLAYBACK_SHOT_TIME, 0.0f32);
                e.set_global(ACTION_STARTED, 0u8);
                e.set_global(SLOW_MOTION_ACTION, 0u8);
                stop_modifier(e, this, Vats::pImagespaceMod);
                stop_modifier(e, this, Vats::pTransitionImagespaceMod);
                // The point (0.5, 0.5) is a local of the exe; its constructor takes two floats and
                // the third word pushed with them (0.0) stays on the stack for the trigger call.
                let point = e.mem.alloc(8);
                let half = f32::from_bits(x87_quiet_bits(e.mem.u32(HALF_FLOAT)));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(
                        e,
                        crate::word_as(point),
                        crate::word_as(half),
                        crate::word_as(half)
                    )
                );
                let setting_a = setting_float(e, TRANSITION_SETTING_A);
                let setting_b = setting_float(e, TRANSITION_SETTING_B);
                let setting_c = setting_float(e, TRANSITION_SETTING_C);
                let setting_d = setting_float(e, TRANSITION_SETTING_D);
                // Seven cdecl words, the last pushed first: 0.0, the four settings in reverse, the
                // point, and the 0.0 pushed before the constructor call.
                let transition = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0052_a440,
                    crate::cell_refs::reference_queries::rb_trigger(
                        e,
                        crate::word_as(0.0f32),
                        crate::word_as(setting_d),
                        crate::word_as(setting_c),
                        crate::word_as(setting_b),
                        crate::word_as(setting_a),
                        crate::word_as(point),
                        crate::word_as(0.0f32)
                    )
                )
                .addr();
                e.mem.free(point);
                e.set(this, Vats::pTransitionImagespaceMod, Ptr::new(transition));
                if transition != 0 {
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x005b_bd60,
                        crate::scripts::methods::tesscriptfunctions_clear_offset(
                            e,
                            crate::word_as(transition),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
            _ => {}
        }
        typed_call!(
            crate::ai::FAMILY,
            0x009c_7190,
            crate::ai::fields::vats_write_mode_two_flag(e, crate::word_as((mode == 2) as u8))
        );
        e.set(this, Vats::eMode, mode);
        if mode == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0077_1700,
                crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(
                    e,
                    crate::word_as(1u32)
                )
            );
            e.set_global(MENU_MODE_CHANGED, 1u8);
        }
    }
    if mode == 0 {
        if typed_call!(
            crate::scripts::FAMILY,
            0x005d_8710,
            crate::scripts::methods::tesscriptfunctions_get_offset_3(
                e,
                crate::word_as(VATS_SINGLETON)
            )
        )
        .into_ret()
        .u32()
            != 0
        {
            let light = typed_call!(
                crate::scripts::FAMILY,
                0x005d_8710,
                crate::scripts::methods::tesscriptfunctions_get_offset_3(
                    e,
                    crate::word_as(VATS_SINGLETON)
                )
            )
            .into_ret()
            .u32();
            let handle = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6540,
                crate::cell_refs::methods::teswater_get_offset(e, crate::word_as(light))
            )
            .into_ret()
            .u32();
            let node = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_eed0,
                crate::scene_node::lists::remove_light(
                    e,
                    crate::word_as(node),
                    crate::word_as(handle)
                )
            );
            let node = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
            )
            .into_ret()
            .u32();
            let light = typed_call!(
                crate::scripts::FAMILY,
                0x005d_8710,
                crate::scripts::methods::tesscriptfunctions_get_offset_3(
                    e,
                    crate::word_as(VATS_SINGLETON)
                )
            )
            .into_ret()
            .u32();
            let handle = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6540,
                crate::cell_refs::methods::teswater_get_offset(e, crate::word_as(light))
            )
            .into_ret()
            .u32();
            e.vcall(node, 0xe8, &args![handle]);
            typed_call!(
                crate::ai::FAMILY,
                0x009c_9a50,
                crate::ai::methods::vats_set_vats_light(
                    e,
                    crate::word_as(Ptr::<()>::new(VATS_SINGLETON)),
                    crate::word_as(0u32),
                    crate::word_as(1u8)
                )
            );
        }
    } else if (2..4).contains(&mode) {
        let target = e.global::<u32>(TARGET_REFERENCE);
        if target != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x009c_9ae0,
                crate::ai::vats::fn_009c9ae0(
                    e,
                    crate::word_as(Ptr::<()>::new(VATS_SINGLETON)),
                    crate::word_as(target)
                )
            );
        }
    }
}

/// The light creation `VATS::SetMode` does for the modes 2 and 3: when the `VATS` object holds no
/// light, a 0xfc-byte light is allocated and constructed and handed to `SetVATSLight`. `site`
/// is the size's place (`0x9C6D3D` in mode 2, `0x9C6CB6` in mode 3): JIP's H03 (its own;
/// group GL's row and handler) allocates every point light at 0x110 bytes there; the seam
/// answers the size (no words). One load while JIP is not installed.
fn create_light_when_missing(e: &mut Engine, site: u32) {
    if typed_call!(
        crate::scripts::FAMILY,
        0x005d_8710,
        crate::scripts::methods::tesscriptfunctions_get_offset_3(e, crate::word_as(VATS_SINGLETON))
    )
    .into_ret()
    .u32()
        == 0
    {
        let size = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            e.site(site, &[]).unwrap_or(0xfc)
        } else {
            0xfc
        };
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(size))
        )
        .into_ret()
        .u32();
        let light = if block != 0 {
            typed_call!(
                crate::geometry::FAMILY,
                0x00a7_d670,
                crate::geometry::nimain_objects::point_light_construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        typed_call!(
            crate::ai::FAMILY,
            0x009c_9a50,
            crate::ai::methods::vats_set_vats_light(
                e,
                crate::word_as(Ptr::<()>::new(VATS_SINGLETON)),
                crate::word_as(light),
                crate::word_as(1u8)
            )
        );
    }
}

// Typed from 009c86b0
/// `VATS::FreeHeadAction` (Xbox PDB): deletes the first command and removes it from the list,
/// frees the melee-attack idle, then keeps deleting the following commands while they have a
/// target that reports `true` to the virtual call at `+0x22c` (argument 0), or are stranger
/// commands whose target's value is above the integer setting at `0x011ce7e4`. When the command
/// left at the head is a stranger (or miss-fortune) command, the current actor becomes that actor
/// and its stat (`0x19` / `0x1c`) is incremented.
pub fn vats_free_head_action(e: &mut Engine, this: Ptr<Vats>) {
    let list = this.addr();
    if list_is_empty(e, list) {
        return;
    }
    let first = list_item(e, list);
    if first == 0 {
        return;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009c_8870,
        crate::ai::methods::vats_destruct(
            e,
            crate::word_as(Ptr::<()>::new(first)),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::sky::FAMILY,
        0x0063_f7b0,
        crate::sky::runs::pop_first_node(e, crate::word_as(list))
    );
    clear_melee_attack(e, this);
    let mut current;
    loop {
        if list_is_empty(e, list) {
            current = 0;
            break;
        }
        current = list_item(e, list);
        let mut remove = false;
        if current != 0 && e.mem.u32(current.wrapping_add(0xc)) != 0 {
            let target = e.mem.u32(current.wrapping_add(0xc));
            if e.vcall(target, 0x22c, &args![0u32]).bool() {
                remove = true;
            } else if e.mem.u8(current.wrapping_add(6)) != 0 {
                let value = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8ad0,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_actor_field_108(
                        e,
                        crate::word_as(target)
                    )
                )
                .into_ret()
                .f64();
                let limit_pointer = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(
                        e,
                        crate::word_as(HEAD_ACTION_LIMIT_SETTING)
                    )
                )
                .into_ret()
                .u32();
                let limit = e.mem.i32(limit_pointer) as f64;
                if !parity_even(x87_compare(limit, value) & 0x05) {
                    remove = true;
                }
            }
        }
        if !remove {
            break;
        }
        typed_call!(
            crate::ai::FAMILY,
            0x009c_8870,
            crate::ai::methods::vats_destruct(
                e,
                crate::word_as(Ptr::<()>::new(current)),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    if current != 0 && e.mem.u8(current.wrapping_add(6)) != 0 {
        let stranger = e.global::<u32>(STRANGER_ACTOR);
        e.set_global(CURRENT_ACTOR, stranger);
        typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x19u32))
        );
    }
    if current != 0 && e.mem.u8(current.wrapping_add(0x24)) != 0 {
        let miss_fortune = e.global::<u32>(MISS_FORTUNE_ACTOR);
        e.set_global(CURRENT_ACTOR, miss_fortune);
        typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x1cu32))
        );
    }
}

/// Frees the melee-attack idle when there is one: the current actor's animation releases its
/// special idle (`1`, `0`) and the field is cleared. `FreeHeadAction` and `ClearCommandList`
/// carry this same inline code.
fn clear_melee_attack(e: &mut Engine, this: Ptr<Vats>) {
    if !e.get(this, Vats::pMeleeAttack).is_null() {
        let actor = e.global::<u32>(CURRENT_ACTOR);
        let animation = typed_call!(
            crate::ai::FAMILY,
            0x008b_70d0,
            crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0049_8910,
            crate::animation::special::special_idle_free(
                e,
                crate::word_as(animation),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        e.set(this, Vats::pMeleeAttack, Ptr::NULL);
    }
}

// Typed from 009c88a0
/// Pops the last command of the list: stores its action number at `out_action` and its iron-sights
/// flag at `out_iron_sights`, deletes it and removes it from the list.
pub fn fn_009c88a0(e: &mut Engine, this: Ptr<Vats>, out_action: Ptr, out_iron_sights: Ptr) {
    let mut node = this.addr();
    while node != 0 {
        if list_is_empty(e, node) {
            return;
        }
        if list_next(e, node) == 0 {
            let command = list_item(e, node);
            let action = e.mem.u32(command);
            let iron_sights = e.mem.u8(command.wrapping_add(5));
            e.mem.set_u32(out_action.addr(), action);
            e.mem.set_u8(out_iron_sights.addr(), iron_sights);
            if command != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009c_8870,
                    crate::ai::methods::vats_destruct(
                        e,
                        crate::word_as(Ptr::<()>::new(command)),
                        crate::word_as(1u32)
                    )
                );
            }
            remove_list_item(e, this.addr(), command);
            return;
        }
        node = list_next(e, node);
    }
}

/// `list.remove(&item)`: the list method takes the address of a slot that holds the item.
fn remove_list_item(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 009c8950
/// `VATS::QuitVATSPlayback` (Xbox PDB): does nothing in mode 0, nor while the end countdown is
/// running with an empty list, nor (unless `force` is set) when the current command is action 15.
/// With `keep_current` set it only normalizes the current command (more than one fire shot is cut
/// to one and the fake shots are cleared) and deletes every command after the first; otherwise it
/// clears the command list, starts the end countdown from the setting at `0x011ce338` and resets
/// the global time multiplier.
pub fn vats_quit_vats_playback(e: &mut Engine, this: Ptr<Vats>, force: u8, keep_current: u8) {
    let list = this.addr();
    if e.get(this, Vats::eMode) == 0 {
        return;
    }
    let countdown: f32 = e.global(END_COUNTDOWN);
    let ah = x87_compare(countdown as f64, e.global::<f64>(ZERO_DOUBLE));
    if parity_even(ah & 0x44) && list_is_empty(e, list) {
        return;
    }
    if force == 0 && !list_is_empty(e, list) {
        let first = list_item(e, list);
        if e.mem.u32(first) == 0xf {
            return;
        }
    }
    if keep_current != 0 {
        let current = typed_call!(
            crate::ai::FAMILY,
            0x009c_71c0,
            crate::ai::components::vats_get_current_action(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if current != 0 && e.mem.u8(current.wrapping_add(8)) > 1 {
            e.mem.set_u8(current.wrapping_add(8), 1);
            e.mem.set_u8(current.wrapping_add(9), 0);
        }
        if !list_is_empty(e, list) {
            let mut node = list_next(e, list);
            while node != 0 {
                let command = list_item(e, node);
                if command != 0 {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009c_8870,
                        crate::ai::methods::vats_destruct(
                            e,
                            crate::word_as(Ptr::<()>::new(command)),
                            crate::word_as(1u32)
                        )
                    );
                }
                remove_list_item(e, list, command);
                node = list_next(e, list);
            }
        }
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x009c_a410,
            crate::ai::vats::vats_clear_command_list(e, crate::word_as(this))
        );
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(QUIT_DELAY_SETTING))
        )
        .into_ret()
        .u32();
        copy_float(e, setting, END_COUNTDOWN);
        set_time_multiplier(e, 1.0, 0);
    }
}

// Typed from 009c8ac0
/// Writes a look-at position into `out` and returns `out`. It starts as the vector at
/// `0x011f426c`; with a camera shot, the shot's own position replaces it. When that vector equals
/// the global one (`004390c0` is the vector `==`), the player's float at `+0x698` builds a vertical
/// offset that is added to a position taken from the current actor's model object, and the sum is
/// the result.
pub fn fn_009c8ac0(e: &mut Engine, this: Ptr<Vats>, out: Ptr) -> Ptr {
    let mut position = read_vec3(e, DEFAULT_POSITION);
    let camera = e.get(this, Vats::pCamera);
    if !camera.is_null() {
        let block = e.mem.alloc(12);
        let shot_position = typed_call!(
            crate::forms::FAMILY,
            0x0058_d510,
            crate::forms::bgs_camera_shot::shot_point(
                e,
                crate::word_as(camera),
                crate::word_as(block)
            )
        )
        .into_ret()
        .u32();
        position = read_vec3(e, shot_position);
        e.mem.free(block);
    }
    let local = e.mem.alloc(12);
    write_vec3(e, local, position);
    let equal = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(local),
            crate::word_as(DEFAULT_POSITION)
        )
    )
    .into_ret()
    .bool();
    e.mem.free(local);
    if equal {
        let player = e.global::<u32>(PLAYER_POINTER);
        let height = typed_call!(
            crate::main_unit::FAMILY,
            0x0070_c3b0,
            crate::main_unit::records::get_player_character_f_eye_height(e, crate::word_as(player))
        )
        .into_ret()
        .f32();
        let offset_block = e.mem.alloc(12);
        let offset = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, offset_block, 0.0f32, 0.0f32, height)
        );
        let sum = e.mem.alloc(12);
        let actor = e.global::<u32>(CURRENT_ACTOR);
        let model = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
        let part = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(model))
        )
        .into_ret()
        .u32();
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(part),
                crate::word_as(sum),
                crate::word_as(offset)
            )
        )
        .addr();
        position = read_vec3(e, result);
        e.mem.free(sum);
        e.mem.free(offset_block);
    }
    write_vec3(e, out.addr(), position);
    out
}

// Typed from 009c8c40
/// Stores the reference at `+0x20`. With a camera shot it updates the camera stage for the current
/// command and, while the minimum timer is exactly 0.0, advances the camera shots until the stage
/// is not above the shot's count or no further shot starts.
pub fn fn_009c8c40(e: &mut Engine, this: Ptr<Vats>, reference: u32) {
    e.set(this, Vats::pLastProjectile, Ptr::new(reference));
    if e.get(this, Vats::pCamera).is_null() {
        return;
    }
    let current = typed_call!(
        crate::ai::FAMILY,
        0x009c_71c0,
        crate::ai::components::vats_get_current_action(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::ai::FAMILY,
        0x009c_95e0,
        crate::ai::vats::fn_009c95e0(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(current))
        )
    );
    let timer = e.get(this, Vats::fCameraMinTimer);
    if !parity_even(x87_compare(timer as f64, e.global::<f64>(ZERO_DOUBLE)) & 0x44) {
        let mut more = true;
        while !e.get(this, Vats::pCamera).is_null() && more {
            let camera = e.get(this, Vats::pCamera);
            let count = typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(camera)
                )
            )
            .into_ret()
            .i32();
            if e.global::<i32>(CAMERA_STAGE) <= count {
                return;
            }
            more = typed_call!(
                crate::ai::FAMILY,
                0x009c_9920,
                crate::ai::vats::vats_use_next_camera(e, crate::word_as(this))
            )
            .into_ret()
            .bool();
        }
    }
}

/// The blocks the line-of-sight ray cast keeps on the exe's stack: the ray query (0xb0 bytes), the
/// filter-info word, the all-hits collector (0x330 bytes), the hit record (0x70 bytes) and the two
/// positions.
struct RayBlocks {
    query: u32,
    filter: u32,
    collector: u32,
    record: u32,
    from: u32,
    to: u32,
}

// Typed from 009c8f20
/// `VATS::GetLineOfSight` (Xbox PDB): true when no other reference is in the way between the
/// current actor and the command's target. The target must be an actor (virtual call `+0x100`)
/// with an object at `+0x40` of its process; both positions are raised by 60.0 and a ray is cast
/// on the target's object with the layer pair `0x27` / `0x26206`; the first hit whose 3D object
/// resolves to a reference other than the target and the current actor blocks the sight.
pub fn vats_get_line_of_sight(
    e: &mut Engine,
    _unused_0: Ptr<Vats>,
    command: Ptr<VatsCommand>,
) -> bool {
    let target = e.get(command, VatsCommand::pTarget).addr();
    let actor = if e.vcall(target, 0x100, &args![]).bool() {
        target
    } else {
        0
    };
    if actor == 0 {
        return false;
    }
    let mut base = 0;
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        != 0
    {
        let process = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        base = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(process))
        )
        .into_ret()
        .u32();
    }
    if base == 0 {
        return false;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_2870,
        crate::havok::collision_filter::bhk_collision_filter_set_multi_layer_collision(
            e,
            crate::word_as(0x27u32),
            crate::word_as(0x26206u32),
            crate::word_as(0u32)
        )
    );
    let current = e.global::<u32>(CURRENT_ACTOR);
    let from_position = e.vcall(current, 0x1f4, &args![]).u32();
    let mut from = read_vec3(e, from_position);
    let to_position = e.vcall(actor, 0x1f4, &args![]).u32();
    let mut to = read_vec3(e, to_position);
    let raise: f64 = e.global(SIXTY_DOUBLE);
    from[2] = ((f32::from_bits(from[2]) as f64 + raise) as f32).to_bits();
    to[2] = ((f32::from_bits(to[2]) as f64 + raise) as f32).to_bits();
    let blocks = RayBlocks {
        query: e.mem.alloc(0xb0),
        filter: e.mem.alloc(4),
        collector: e.mem.alloc(0x330),
        record: e.mem.alloc(0x70),
        from: e.mem.alloc(12),
        to: e.mem.alloc(12),
    };
    write_vec3(e, blocks.from, from);
    write_vec3(e, blocks.to, to);
    let clear = cast_line_of_sight_ray(e, &blocks, actor, base);
    for block in [
        blocks.query,
        blocks.filter,
        blocks.collector,
        blocks.record,
        blocks.from,
        blocks.to,
    ] {
        e.mem.free(block);
    }
    clear
}

/// The ray cast of `GetLineOfSight`: true when no hit belongs to another reference. The exe also
/// keeps a byte next to the collector that would end the loop early; nothing in the function sets
/// it, so it is always clear.
fn cast_line_of_sight_ray(e: &mut Engine, blocks: &RayBlocks, actor: u32, base: u32) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(blocks.query))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x008c_71b0,
        crate::dispatch::refs::store_word(e, crate::word_as(blocks.filter), crate::word_as(0u32))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_39f0,
        crate::cell_refs::methods::bgsdecalmanager_set_mask(
            e,
            crate::word_as(blocks.filter),
            crate::word_as(0x27u32)
        )
    );
    let actor_or_null = if e.vcall(actor, 0x100, &args![]).bool() {
        actor
    } else {
        0
    };
    let has_controller = actor_or_null != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor_or_null))
        )
        .into_ret()
        .u32()
            != 0;
    let group = if has_controller {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor_or_null))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0081_9250,
            crate::magic::projectiles::member_high_half(e, crate::word_as(controller))
        )
        .into_ret()
        .u32()
    } else {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_be10,
            crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
        )
        .into_ret()
        .u32()
    };
    typed_call!(
        crate::scripts::FAMILY,
        0x0059_ce80,
        crate::scripts::conditions::fn_0059ce80(
            e,
            crate::word_as(blocks.filter),
            crate::word_as(group)
        )
    );
    let filter_word = e.mem.u32(blocks.filter);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f70,
        crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
            e,
            crate::word_as(blocks.query),
            crate::word_as(filter_word)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3da0,
        crate::cell_refs::decal_picks::fn_004a3da0(
            e,
            crate::word_as(blocks.query),
            crate::word_as(blocks.from)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3eb0,
        crate::cell_refs::decal_picks::fn_004a3eb0(
            e,
            crate::word_as(blocks.query),
            crate::word_as(blocks.to)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a70,
        crate::cell_refs::operations::bgsdecalmanager_construct(
            e,
            crate::word_as(blocks.collector)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3fb0,
        crate::cell_refs::lifecycle::clear_p_all_collector(
            e,
            crate::word_as(blocks.query),
            crate::word_as(blocks.collector)
        )
    );
    e.vcall(base, 0xc8, &args![blocks.query]);
    let current = e.global::<u32>(CURRENT_ACTOR);
    let mut index = 0u32;
    let clear = loop {
        let hits = typed_call!(
            crate::ai::FAMILY,
            0x008c_dd90,
            crate::ai::run_008caa70::word_at_a8(e, crate::word_as(blocks.query))
        )
        .into_ret()
        .u32();
        let hit_list = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(hits))
        )
        .addr();
        let count = list_next(e, hit_list) as i32;
        if index as i32 >= count {
            break true;
        }
        let hits = typed_call!(
            crate::ai::FAMILY,
            0x008c_dd90,
            crate::ai::run_008caa70::word_at_a8(e, crate::word_as(blocks.query))
        )
        .into_ret()
        .u32();
        let hit_list = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(hits))
        )
        .addr();
        let hit = typed_call!(
            crate::forms::FAMILY,
            0x004a_46b0,
            crate::forms::methods::get_stride(e, crate::word_as(hit_list), crate::word_as(index))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_6c30,
            crate::pathing::navmesh_misc::copy_assign_54(
                e,
                crate::word_as(blocks.record),
                crate::word_as(hit)
            )
        );
        let collidable = e.mem.u32(blocks.record.wrapping_add(0x50));
        let object = typed_call!(
            crate::forms::FAMILY,
            0x004b_5820,
            crate::forms::file_records::get_av_object_for_collidable(e, crate::word_as(collidable))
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
        if object != 0 && reference != actor && reference != current {
            break false;
        }
        index += 1;
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3bc0,
        crate::cell_refs::operations::bgsdecalmanager_destruct_2(
            e,
            crate::word_as(blocks.collector)
        )
    );
    clear
}

// Typed from 009c9280
/// `VATS::UpdateMeleeAttack` (Xbox PDB): for a command with fire shots left, when the current
/// actor is one of the two special actors or the command is a melee command and it has a target:
/// the reach is the stranger setting (stranger and miss-fortune commands, which also restore the
/// actor's alpha to 1.0 and play the stranger sound when it was not 1.0) or the weapon's reach
/// (scaled by one of two settings for an unarmed or a ranged-kind weapon); the actor is moved to
/// the safe path point at that reach from the target (the player's location first for the special
/// actors) and faces the target, falling back to the target's own position (also for the player
/// when `GetLineOfSight` fails). Then the idle for the pair is chosen from the idle manager; one
/// that is not in animation group section 4 is reported and dropped.
pub fn vats_update_melee_attack(e: &mut Engine, this: Ptr<Vats>, command: Ptr<VatsCommand>) {
    if e.get(command, VatsCommand::cFireShots) == 0 {
        return;
    }
    let actor = e.global::<u32>(CURRENT_ACTOR);
    let stranger = e.global::<u32>(STRANGER_ACTOR);
    let miss_fortune = e.global::<u32>(MISS_FORTUNE_ACTOR);
    let target = e.get(command, VatsCommand::pTarget).addr();
    let applies = actor == stranger
        || actor == miss_fortune
        || typed_call!(
            crate::ai::FAMILY,
            0x009c_9f60,
            crate::ai::vats::vats_is_melee_command(
                e,
                crate::word_as(this),
                crate::word_as(command)
            )
        )
        .into_ret()
        .bool();
    if applies && target != 0 {
        let reach;
        if e.get(command, VatsCommand::bStranger) {
            reach = setting_float(e, STRANGER_REACH_SETTING);
            restore_alpha(e, stranger);
        } else if e.get(command, VatsCommand::bMissFortune) {
            reach = setting_float(e, STRANGER_REACH_SETTING);
            restore_alpha(e, miss_fortune);
        } else {
            let weapon = typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            let mut value = typed_call!(
                crate::ai::FAMILY,
                0x009a_69c0,
                crate::ai::combat_utilities::facing::get_weapon_reach(
                    e,
                    crate::word_as(actor),
                    crate::word_as(weapon)
                )
            )
            .into_ret()
            .f32();
            if typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(actor))
            )
            .into_ret()
            .u32()
                == 0
            {
                let factor = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(REACH_FACTOR_NO_WEAPON_SETTING)
                    )
                )
                .into_ret()
                .u32();
                value = (value as f64 * e.mem.f32(factor) as f64) as f32;
            } else {
                let weapon = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_1710,
                    crate::ai::actor_update::current_weapon(e, crate::word_as(actor))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x0064_50c0,
                    crate::game_update::readers::is_melee(e, crate::word_as(weapon))
                )
                .into_ret()
                .bool()
                {
                    let factor = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(REACH_FACTOR_WEAPON_TEST_SETTING)
                        )
                    )
                    .into_ret()
                    .u32();
                    value = (value as f64 * e.mem.f32(factor) as f64) as f32;
                }
            }
            reach = value;
        }
        let point = e.mem.alloc(12);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let player = e.global::<u32>(PLAYER_POINTER);
        if actor == stranger || actor == miss_fortune {
            let player_position = e.vcall(player, 0x1f4, &args![]).u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5830,
                crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                    e,
                    crate::word_as(actor),
                    crate::word_as(player_position)
                )
            );
        }
        let found = typed_call!(
            crate::pathing::FAMILY,
            0x006d_3780,
            crate::pathing::pathfind_points::pathing_find_safe_straight_line_path_point(
                e,
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(reach),
                crate::word_as(point)
            )
        )
        .into_ret()
        .bool();
        if found {
            e.vcall(actor, 0x2a8, &args![point]);
            e.vcall(actor, 0x2c0, &args![target]);
            if player == actor
                && !typed_call!(
                    crate::ai::FAMILY,
                    0x009c_8f20,
                    crate::ai::vats::vats_get_line_of_sight(
                        e,
                        crate::word_as(this),
                        crate::word_as(command)
                    )
                )
                .into_ret()
                .bool()
            {
                face_target_position(e, actor, target);
            }
        } else {
            face_target_position(e, actor, target);
        }
        let scene_node = e.vcall(actor, 0x1e4, &args![]).u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0049_3bd0,
            crate::animation::queued::update_scene_graph_no_controller(
                e,
                crate::word_as(scene_node)
            )
        );
        e.mem.free(point);
    }
    let manager = e.global::<u32>(IDLE_MANAGER_POINTER);
    let target = e.get(command, VatsCommand::pTarget).addr();
    let idle = e
        .call(GET_IDLE_TO_PLAY, &args![manager, actor, target])
        .u32();
    e.set(this, Vats::pMeleeAttack, Ptr::new(idle));
    if idle != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x005f_f160,
            crate::forms::methods::tes_idle_form_get_idle_anim_group_section(
                e,
                crate::word_as(idle)
            )
        )
        .into_ret()
        .i32()
            != 4
    {
        let name = e.vcall(idle, 0x130, &args![]).u32();
        e.call(PRINT_MESSAGE, &args![BAD_MELEE_ATTACK_FORMAT, name]);
        e.set(this, Vats::pMeleeAttack, Ptr::NULL);
    }
}

/// Sets the actor's position to the target's position and makes it face the target (virtual calls
/// `+0x2a8` and `+0x2c0`).
fn face_target_position(e: &mut Engine, actor: u32, target: u32) {
    let position = e.vcall(target, 0x1f4, &args![]).u32();
    e.vcall(actor, 0x2a8, &args![position]);
    e.vcall(actor, 0x2c0, &args![target]);
}

/// The special actors' alpha is put back to 1.0 when it was something else, with the stranger
/// sound.
fn restore_alpha(e: &mut Engine, special_actor: u32) {
    let alpha = typed_call!(
        crate::ai::FAMILY,
        0x008c_4850,
        crate::ai::actor_magic::alpha_mult(e, crate::word_as(special_actor))
    )
    .into_ret()
    .f64();
    let one: f64 = e.global(ONE_DOUBLE);
    if parity_even(x87_compare(alpha, one) & 0x44) {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4890,
            crate::ai::actor_magic::set_alpha_mult(
                e,
                crate::word_as(special_actor),
                crate::word_as(1.0f32)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(special_actor))
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_ed80,
            crate::main_unit::resource_management::fallout_audio_mysterious_stranger_appears(e)
        );
    }
}

// Typed from 009c95e0
/// Decides the camera stage (`0x011f21b8`, 0 = undecided) for a command (unnamed in the engine
/// map). A melee command only acts while the stage is 0: it goes to stage 2 when the animation's
/// action object is missing, or its record tests say so, or the target answers `true` to the
/// virtual call `+0x22c` (argument 0); at stage 2 with the minimum timer exactly 0.0 the camera
/// shots then advance. Action 18 goes to stage 2 and sets the flag byte `+0x76` of the camera
/// shot. For other commands the stage becomes 1 when the first reference (`+0x1c`) exists and the
/// stage is 0; without both references it moves from 1 to 2; without the first reference alone it
/// is 2; with both it is 2 when there is no camera or the shot's word `+0x38` is 2; the stage is
/// also 2 when the distance from the first (and then the second) reference to the target exceeds
/// the target's bound value plus the distance setting.
pub fn fn_009c95e0(e: &mut Engine, this: Ptr<Vats>, command: Ptr<VatsCommand>) {
    if typed_call!(
        crate::ai::FAMILY,
        0x009c_9f60,
        crate::ai::vats::vats_is_melee_command(e, crate::word_as(this), crate::word_as(command))
    )
    .into_ret()
    .bool()
    {
        let actor = e.global::<u32>(CURRENT_ACTOR);
        let animation = typed_call!(
            crate::ai::FAMILY,
            0x008b_70d0,
            crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        if e.global::<i32>(CAMERA_STAGE) != 0 {
            return;
        }
        let action_object = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(4u32)
            )
        )
        .addr();
        if action_object != 0 {
            let record = typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(action_object))
            )
            .addr();
            let first = typed_call!(
                crate::forms::FAMILY,
                0x0049_37c0,
                crate::forms::methods::tes_anim_group_is_aim_action(e, crate::word_as(record))
            )
            .into_ret()
            .bool();
            let mut to_stage_two = false;
            if first && e.get(command, VatsCommand::cFireShots) == 0 {
                to_stage_two = true;
            } else {
                let record = typed_call!(
                    crate::animation::FAMILY,
                    0x0048_f7f0,
                    crate::animation::anim_object::sequence_group(e, crate::word_as(action_object))
                )
                .addr();
                let second = typed_call!(
                    crate::forms::FAMILY,
                    0x0049_37e0,
                    crate::forms::methods::tes_anim_group_is_attack_action(
                        e,
                        crate::word_as(record)
                    )
                )
                .into_ret()
                .bool();
                if second
                    && typed_call!(
                        crate::interface::FAMILY,
                        0x0070_f490,
                        crate::interface::interface_manager::fn_0070f490(
                            e,
                            crate::word_as(animation),
                            crate::word_as(4u32)
                        )
                    )
                    .into_ret()
                    .i32()
                        >= 1
                {
                    to_stage_two = true;
                }
            }
            if to_stage_two {
                e.set_global(CAMERA_STAGE, 2i32);
            } else {
                let target = e.get(command, VatsCommand::pTarget).addr();
                if target != 0 && e.vcall(target, 0x22c, &args![0u32]).bool() {
                    e.set_global(CAMERA_STAGE, 2i32);
                }
            }
        } else {
            e.set_global(CAMERA_STAGE, 2i32);
        }
        advance_cameras_at_stage_two(e, this);
        return;
    }
    if !command.is_null() && e.get(command, VatsCommand::eAction) == 0x12 {
        e.set_global(CAMERA_STAGE, 2i32);
        let camera = e.get(this, Vats::pCamera).addr();
        typed_call!(
            crate::ai::FAMILY,
            0x009c_9900,
            crate::ai::fields::vats_write_u8_at_76(
                e,
                crate::word_as(Ptr::<()>::new(camera)),
                crate::word_as(1u8)
            )
        );
        return;
    }
    let first_reference = e.get(this, Vats::pFirstProjectile).addr();
    let second_reference = e.get(this, Vats::pLastProjectile).addr();
    if first_reference != 0 && e.global::<i32>(CAMERA_STAGE) == 0 {
        e.set_global(CAMERA_STAGE, 1i32);
    }
    if first_reference == 0 && second_reference == 0 {
        if e.global::<i32>(CAMERA_STAGE) == 1 {
            e.set_global(CAMERA_STAGE, 2i32);
        }
        return;
    }
    if first_reference == 0 {
        e.set_global(CAMERA_STAGE, 2i32);
        return;
    }
    if second_reference != 0 {
        let camera = e.get(this, Vats::pCamera).addr();
        if camera == 0
            || typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(camera)
                )
            )
            .into_ret()
            .i32()
                == 2
        {
            e.set_global(CAMERA_STAGE, 2i32);
            return;
        }
    }
    let target = e.get(command, VatsCommand::pTarget).addr();
    let first_position = e.vcall(first_reference, 0x1f4, &args![]).u32();
    let out = e.mem.alloc(12);
    let target_position = e.vcall(target, 0x1f4, &args![]).u32();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(target_position),
            crate::word_as(out),
            crate::word_as(first_position)
        )
    );
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(out))
    )
    .into_ret()
    .f64();
    let distance = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(CAMERA_DISTANCE_SETTING))
    )
    .into_ret()
    .u32();
    let distance = e.mem.i32(distance) as f64;
    let bounds = e.mem.alloc(12);
    let bound_object = e.vcall(target, 0x1dc, &args![bounds]).u32();
    let radius = e.mem.f32(bound_object.wrapping_add(4)) as f64;
    // FCOMP: (radius + distance) against the length.
    if x87_compare(radius + distance, length) & 0x41 == 0 {
        e.set_global(CAMERA_STAGE, 2i32);
        e.mem.free(out);
        e.mem.free(bounds);
        return;
    }
    e.mem.free(bounds);
    if second_reference != 0 {
        let second_position = e.vcall(second_reference, 0x1f4, &args![]).u32();
        let target_position = e.vcall(target, 0x1f4, &args![]).u32();
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(target_position),
                crate::word_as(out),
                crate::word_as(second_position)
            )
        )
        .addr();
        let value = read_vec3(e, result);
        write_vec3(e, out, value);
        let length = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(out))
        )
        .into_ret()
        .f64();
        let distance = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(CAMERA_DISTANCE_SETTING))
        )
        .into_ret()
        .u32();
        let distance = e.mem.i32(distance) as f64;
        let bounds = e.mem.alloc(12);
        let bound_object = e.vcall(target, 0x1dc, &args![bounds]).u32();
        let radius = e.mem.f32(bound_object.wrapping_add(4)) as f64;
        if x87_compare(radius + distance, length) & 0x41 == 0 {
            e.set_global(CAMERA_STAGE, 2i32);
        }
        e.mem.free(bounds);
    }
    e.mem.free(out);
}

/// The melee branch of the stage decision ends here: at stage 2 with the minimum timer exactly 0.0
/// the camera shots are advanced until the stage is not above the shot count or no shot starts.
fn advance_cameras_at_stage_two(e: &mut Engine, this: Ptr<Vats>) {
    if e.global::<i32>(CAMERA_STAGE) == 2 {
        let timer = e.get(this, Vats::fCameraMinTimer);
        if !parity_even(x87_compare(timer as f64, e.global::<f64>(ZERO_DOUBLE)) & 0x44) {
            let mut more = true;
            while more {
                let camera = e.get(this, Vats::pCamera).addr();
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x009e_32d0,
                    crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                        e,
                        crate::word_as(camera)
                    )
                )
                .into_ret()
                .i32();
                if e.global::<i32>(CAMERA_STAGE) <= count {
                    break;
                }
                more = typed_call!(
                    crate::ai::FAMILY,
                    0x009c_9920,
                    crate::ai::vats::vats_use_next_camera(e, crate::word_as(this))
                )
                .into_ret()
                .bool();
            }
        }
    }
}

// Typed from 009c9920
/// `VATS::UseNextCamera` (Xbox PDB): moves to the camera shot after the current one in the camera
/// list. The old shot is freed, the new one's minimum time raises the minimum timer when larger,
/// and the first-person view is switched on when the shot has flag `0x08` (else the "switch first
/// person off again" flag is set); the result is true. At the end of the list an uninitialized
/// shot is freed and the result is false.
pub fn vats_use_next_camera(e: &mut Engine, this: Ptr<Vats>) -> bool {
    let mut node = e.get(this, Vats::pCameraList).addr();
    let mut started = false;
    while node != 0 && list_item(e, node) != e.get(this, Vats::pCamera).addr() {
        node = list_next(e, node);
    }
    if node != 0 {
        node = list_next(e, node);
    }
    if node != 0 {
        let old = e.get(this, Vats::pCamera);
        if !old.is_null() {
            typed_call!(
                crate::forms::FAMILY,
                0x0058_ce50,
                crate::forms::bgs_camera_shot::free_camera(e, crate::word_as(old))
            );
            e.set(this, Vats::pCamera, Ptr::NULL);
        }
        let next = list_item(e, node);
        e.set(this, Vats::pCamera, Ptr::new(next));
        if next != 0 {
            let minimum = typed_call!(
                crate::forms::FAMILY,
                0x0050_81b0,
                crate::forms::fields::read_f32_at_58(e, crate::word_as(next))
            )
            .into_ret()
            .f64();
            let timer = e.get(this, Vats::fCameraMinTimer);
            if !parity_even(x87_compare(timer as f64, minimum) & 0x05) {
                let minimum = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_81b0,
                    crate::forms::fields::read_f32_at_58(e, crate::word_as(next))
                )
                .into_ret()
                .f32();
                e.set(this, Vats::fCameraMinTimer, minimum);
            }
        }
        if next != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x009c_8600,
                crate::ai::fields::vats_test_bit_3_at_44(e, crate::word_as(Ptr::<()>::new(next)))
            )
            .into_ret()
            .bool()
        {
            let player = e.global::<u32>(PLAYER_POINTER);
            typed_call!(
                crate::game_update::FAMILY,
                0x0095_0110,
                crate::game_update::player_steps::set_first_person(
                    e,
                    crate::word_as(player),
                    crate::word_as(1u32)
                )
            );
        } else {
            e.set_global(FIRST_PERSON_PENDING, 1u8);
        }
        started = true;
    } else {
        let camera = e.get(this, Vats::pCamera);
        if !camera.is_null()
            && !typed_call!(
                crate::forms::FAMILY,
                0x0058_d630,
                crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0058_ce50,
                crate::forms::bgs_camera_shot::free_camera(e, crate::word_as(camera))
            );
            e.set(this, Vats::pCamera, Ptr::NULL);
        }
    }
    started
}

// Typed from 009c9ae0
/// Places the VATS light for an actor reference: for an actor with a 3D object and a process, the
/// light's position is the actor's bound centre offset along the direction from the reference to
/// the current actor (the direction is rotated by an angle setting and scaled by a setting), plus
/// a height setting; its range, direction and colour are set from a trace result and the
/// settings. Nothing happens when the VATS object holds no light.
pub fn fn_009c9ae0(e: &mut Engine, this: Ptr<Vats>, actor: u32) {
    if !e.vcall(actor, 0x100, &args![]).bool() {
        return;
    }
    if e.vcall(actor, 0x1d0, &args![]).u32() == 0 {
        return;
    }
    if held_light(e, this) == 0 {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return;
    }
    // Locals of the exe's frame, each 12 bytes unless noted.
    let scratch = e.mem.alloc(0x100);
    let bound_centre = scratch;
    let direction = scratch + 0x10;
    let matrix = scratch + 0x20; // 36 bytes
    let rotated = scratch + 0x50;
    let sum = scratch + 0x60;
    let light_direction = scratch + 0x70;
    let ground = scratch + 0x90;
    let trace_a = scratch + 0xa0; // a dword
    let trace_b = scratch + 0xa4; // a float
    let trace_c = scratch + 0xa8; // a float
    let radius_vector = scratch + 0xb0;
    let extent_vector = scratch + 0xc0;

    let object = e.vcall(actor, 0x1d0, &args![]).u32();
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, object));
    let bound_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
    let centre = read_vec3(e, bound_slot);
    write_vec3(e, bound_centre, centre);

    let actor_position = e.vcall(actor, 0x1f4, &args![]).u32();
    let current = e.global::<u32>(CURRENT_ACTOR);
    let current_position = e.vcall(current, 0x1f4, &args![]).u32();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(current_position),
            crate::word_as(direction),
            crate::word_as(actor_position)
        )
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
    let angle = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(LIGHT_SETTING_011F2304)
        )
    )
    .into_ret()
    .f32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(matrix),
            crate::word_as(angle)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(direction))
    );
    let rotated_result = typed_call!(
        crate::scene::FAMILY,
        0x004b_3ae0,
        crate::scene::maths::row_times(
            e,
            crate::word_as(rotated),
            crate::word_as(direction),
            crate::word_as(matrix)
        )
    )
    .addr();
    let rotated_value = read_vec3(e, rotated_result);
    write_vec3(e, direction, rotated_value);
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(LIGHT_SETTING_011F222C)
        )
    )
    .into_ret()
    .f32();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(direction), crate::word_as(scale))
    );
    let moved = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(bound_centre),
            crate::word_as(sum),
            crate::word_as(direction)
        )
    )
    .addr();
    let moved_value = read_vec3(e, moved);
    write_vec3(e, bound_centre, moved_value);
    let lift = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(LIGHT_SETTING_011F220C)
        )
    )
    .into_ret()
    .f32();
    let z = e.mem.f32(bound_centre + 8);
    e.mem
        .set_f32(bound_centre + 8, (lift as f64 + z as f64) as f32);

    let setting_z = setting_float(e, LIGHT_SETTING_011F22CC);
    let setting_y = setting_float(e, LIGHT_SETTING_011F22A8);
    let setting_x = setting_float(e, LIGHT_SETTING_011F21F4);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, light_direction, setting_x, setting_y, setting_z)
    );
    e.mem.set_u32(trace_a, 0);
    e.mem.set_f32(trace_b, 0.0);
    e.mem.set_f32(trace_c, 0.0);
    let height = typed_call!(
        crate::ai::FAMILY,
        0x0088_53a0,
        crate::ai::actor_update::height(e, crate::word_as(actor))
    )
    .into_ret()
    .f32();
    let height_vector = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, scratch + 0xd0, 0.0f32, 0.0f32, height)
    );
    let actor_position = e.vcall(actor, 0x1f4, &args![]).u32();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(actor_position),
            crate::word_as(ground),
            crate::word_as(height_vector)
        )
    );
    let handle = held_light_handle(e, this);
    let current = e.global::<u32>(CURRENT_ACTOR);
    let current_position = e.vcall(current, 0x1f4, &args![]).u32();
    let current_vector = read_vec3(e, current_position);
    let ground_vector = read_vec3(e, ground);
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let traced = typed_call!(
        crate::shader::FAMILY,
        0x00b5_b610,
        crate::shader::shadow_rooms::clip_edge(
            e,
            crate::word_as(node),
            crate::word_as(ground_vector[0]),
            crate::word_as(ground_vector[1]),
            crate::word_as(ground_vector[2]),
            crate::word_as(trace_a),
            crate::word_as(trace_b),
            crate::word_as(trace_c),
            crate::word_as(current_vector[0]),
            crate::word_as(current_vector[1]),
            crate::word_as(current_vector[2]),
            crate::word_as(handle)
        )
    )
    .into_ret()
    .f64();
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let traced = (x87_step(traced) * hundred).single();
    let setting_b = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(LIGHT_SETTING_011F2200)
        )
    )
    .into_ret()
    .f32();
    let setting_c = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(LIGHT_SETTING_011F2298)
        )
    )
    .into_ret()
    .f32();
    let remapped = typed_call!(
        crate::scene::FAMILY,
        0x004b_3ab0,
        crate::scene::maths::lerp(
            e,
            crate::word_as(1.0f32),
            crate::word_as(0.0f32),
            crate::word_as(setting_c),
            crate::word_as(setting_b),
            crate::word_as(traced)
        )
    )
    .into_ret()
    .f32();
    let at_least = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32), crate::word_as(remapped))
    )
    .into_ret()
    .f32();
    let dimmer = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(1.0f32), crate::word_as(at_least))
    )
    .into_ret()
    .f32();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(light_direction), crate::word_as(dimmer))
    );

    let object = e.vcall(actor, 0x1d0, &args![]).u32();
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, object));
    let bound_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
    let extent = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(bound_centre),
            crate::word_as(extent_vector),
            crate::word_as(bound_slot)
        )
    )
    .addr();
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(extent))
    )
    .into_ret()
    .f64();
    let doubled = (x87_step(length) + length).single();
    let handle = held_light_handle(e, this);
    typed_call!(
        crate::animation::FAMILY,
        0x004f_00e0,
        crate::animation::bip::copy_bip_point(
            e,
            crate::word_as(handle),
            crate::word_as(bound_centre)
        )
    );
    let radius = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, radius_vector, doubled, 0.0f32, 0.0f32)
    );
    let handle = held_light_handle(e, this);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_dd50,
        crate::forms::file_records::update_after_change(
            e,
            crate::word_as(handle),
            crate::word_as(radius)
        )
    );
    let handle = held_light_handle(e, this);
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_c2e0,
        crate::game_update::cell_frame::light_set_color(
            e,
            crate::word_as(handle),
            crate::word_as(light_direction)
        )
    );
    let handle = held_light_handle(e, this);
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(handle), crate::word_as(0u32))
    );
    e.mem.free(scratch);
}

// Typed from 009c9e90
/// Removes every command whose target is `reference` from the command list (the head node is
/// popped in place, a later node is unlinked); the target reference global is cleared when it was
/// this reference.
pub fn fn_009c9e90(e: &mut Engine, this: Ptr<Vats>, reference: u32) {
    if reference == e.global::<u32>(TARGET_REFERENCE) {
        e.set_global(TARGET_REFERENCE, 0u32);
    }
    let mut previous = 0u32;
    let mut node = this.addr();
    while node != 0 && !list_is_empty(e, node) {
        let command = list_item(e, node);
        if e.mem.u32(command.wrapping_add(0xc)) == reference {
            if command != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009c_8870,
                    crate::ai::methods::vats_destruct(
                        e,
                        crate::word_as(Ptr::<()>::new(command)),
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
                remove_list_item(e, previous, command);
                node = list_next(e, previous);
            }
        } else {
            previous = node;
            node = list_next(e, node);
        }
    }
}

// Typed from 009c9f60
/// `VATS::IsMeleeCommand` (Xbox PDB): true when the command's action is one of 0, 1, 2, 0x10,
/// 0x11, 0x14, 0x15. With a null `command` the first item of the list is used instead.
pub fn vats_is_melee_command(e: &mut Engine, this: Ptr<Vats>, command: Ptr<VatsCommand>) -> bool {
    let mut command = command.addr();
    if command == 0 {
        command = list_item(e, this.addr());
    }
    if command == 0 {
        return false;
    }
    matches!(e.mem.u32(command), 0 | 1 | 2 | 0x10 | 0x11 | 0x14 | 0x15)
}

// Typed from 009c9fe0
/// Writes a position into `out` and returns `out`. It starts as the centre of the current actor's
/// model bound. When the first command has a target, or the target reference global is set, that
/// reference's 3D bound centre (or its position without a 3D object) is the aim point; the vector
/// from the start to the aim point is normalized and rebuilt (times its own length), multiplied by
/// `distance`, divided by the float at `0x01016410` and added to the start.
pub fn fn_009c9fe0(e: &mut Engine, this: Ptr<Vats>, out: Ptr, distance: f32) -> Ptr {
    let actor = e.global::<u32>(CURRENT_ACTOR);
    let model = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, model));
    let bound_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
    let mut start = read_vec3(e, bound_slot);
    let first = list_item(e, this.addr());
    let command_target = if first != 0 {
        e.mem.u32(first.wrapping_add(0xc))
    } else {
        0
    };
    let reference = e.global::<u32>(TARGET_REFERENCE);
    if command_target != 0 || reference != 0 {
        // The exe starts the aim point as the vector at 0x011f426c; both branches overwrite it.
        let aimed = if command_target != 0 {
            command_target
        } else {
            reference
        };
        let object = e.vcall(aimed, 0x1d0, &args![]).u32();
        let aim = if object != 0 {
            let object = e.vcall(aimed, 0x1d0, &args![]).u32();
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, object));
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
            read_vec3(e, slot)
        } else {
            let position = e.vcall(aimed, 0x1f4, &args![]).u32();
            read_vec3(e, position)
        };
        let start_block = e.mem.alloc(12);
        write_vec3(e, start_block, start);
        let aim_block = e.mem.alloc(12);
        write_vec3(e, aim_block, aim);
        let direction = e.mem.alloc(12);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(aim_block),
                crate::word_as(direction),
                crate::word_as(start_block)
            )
        );
        let length = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(direction))
        )
        .into_ret()
        .f32();
        let offset: f32 = e.global(OFFSET_FLOAT);
        let scaled_a = e.mem.alloc(12);
        let scaled_b = e.mem.alloc(12);
        let scaled_c = e.mem.alloc(12);
        let first_scale = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(direction),
                crate::word_as(scaled_a),
                crate::word_as(length)
            )
        )
        .addr();
        let second_scale = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(first_scale),
                crate::word_as(scaled_b),
                crate::word_as(distance)
            )
        )
        .addr();
        let moved = typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(
                e,
                crate::word_as(second_scale),
                crate::word_as(scaled_c),
                crate::word_as(offset)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(start_block), crate::word_as(moved))
        );
        start = read_vec3(e, start_block);
        for block in [
            start_block,
            aim_block,
            direction,
            scaled_a,
            scaled_b,
            scaled_c,
        ] {
            e.mem.free(block);
        }
    }
    write_vec3(e, out.addr(), start);
    out
}

// Typed from 009ca1f0
/// Starts a VATS playback with action 15: quits any playback, appends a new command (action 15,
/// success set, the player as target), switches to mode 4 and sets the HUD menu mode to 4.
pub fn fn_009ca1f0(e: &mut Engine, this: Ptr<Vats>) {
    typed_call!(
        crate::ai::FAMILY,
        0x009c_8950,
        crate::ai::vats::vats_quit_vats_playback(
            e,
            crate::word_as(this),
            crate::word_as(0),
            crate::word_as(0)
        )
    );
    let command = new_command(e);
    e.set(command, VatsCommand::eAction, 0xfu32);
    e.set(command, VatsCommand::bSuccess, true);
    let player = e.global::<u32>(PLAYER_POINTER);
    e.set(command, VatsCommand::pTarget, Ptr::new(player));
    e.inline_helper().call(0x009c_71a0, &args![this, command]);
    typed_call!(
        crate::ai::FAMILY,
        0x009c_6c30,
        crate::ai::vats::vats_set_mode(
            e,
            crate::word_as(this),
            crate::word_as(4),
            crate::word_as(0)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0077_1700,
        crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(4u32))
    );
}

/// Allocates and constructs a `VATS_COMMAND` (0x28 bytes). When the allocation fails the exe goes
/// on with a null command, so this does too.
fn new_command(e: &mut Engine) -> Ptr<VatsCommand> {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x28u32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        Ptr::NULL
    } else {
        Ptr::new(
            typed_call!(
                crate::ai::FAMILY,
                0x009c_a4a0,
                crate::ai::run_009ca4a0::construct(e, crate::word_as(block))
            )
            .addr(),
        )
    }
}

// Typed from 009ca2c0
/// Starts a VATS playback with action 18 against `target`: quits any playback, appends a new
/// command (action 18, success set) whose hit data gets the limb (`-1` becomes 0) at `+0x10` and,
/// when the player's process has a value at its virtual call `+0x148`, that value's number at
/// `+0x30`; the hit data's counter (`0x10`, 1) is set, the player becomes the current actor and
/// the mode becomes 4.
pub fn fn_009ca2c0(e: &mut Engine, this: Ptr<Vats>, target: u32, limb: i32) {
    typed_call!(
        crate::ai::FAMILY,
        0x009c_8950,
        crate::ai::vats::vats_quit_vats_playback(
            e,
            crate::word_as(this),
            crate::word_as(0),
            crate::word_as(0)
        )
    );
    let command = new_command(e);
    e.set(command, VatsCommand::eAction, 0x12u32);
    e.set(command, VatsCommand::bSuccess, true);
    e.set(command, VatsCommand::pTarget, Ptr::new(target));
    let limb = if limb == -1 { 0 } else { limb };
    let hit_data = e.get(command, VatsCommand::pHitData).addr();
    e.mem.set_i32(hit_data.wrapping_add(0x10), limb);
    let player = e.global::<u32>(PLAYER_POINTER);
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        if e.vcall(process, 0x148, &args![]).u32() != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            let value = e.vcall(process, 0x148, &args![]).u32();
            let number = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, value));
            let hit_data = e.get(command, VatsCommand::pHitData).addr();
            e.mem.set_u32(hit_data.wrapping_add(0x30), number);
        }
    }
    let hit_data = e.get(command, VatsCommand::pHitData).addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0040_7e00,
        crate::magic::effect_setting::set_flags(
            e,
            crate::word_as(hit_data),
            crate::word_as(0x10u32),
            crate::word_as(1u32)
        )
    );
    e.set_global(CURRENT_ACTOR, player);
    e.inline_helper().call(0x009c_71a0, &args![this, command]);
    typed_call!(
        crate::ai::FAMILY,
        0x009c_6c30,
        crate::ai::vats::vats_set_mode(
            e,
            crate::word_as(this),
            crate::word_as(4),
            crate::word_as(0)
        )
    );
}

// Typed from 009ca410
/// `VATS::ClearCommandList` (Xbox PDB): frees the melee-attack idle and deletes every command,
/// popping the list until it is empty.
pub fn vats_clear_command_list(e: &mut Engine, this: Ptr<Vats>) {
    clear_melee_attack(e, this);
    let list = this.addr();
    while !list_is_empty(e, list) {
        let head = list_item(e, list);
        if head != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x009c_8870,
                crate::ai::methods::vats_destruct(
                    e,
                    crate::word_as(Ptr::<()>::new(head)),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

fn current_actor(e: &Engine) -> u32 {
    e.global(CURRENT_ACTOR)
}

// Typed from 009c7240
/// The per-frame update of the VATS playback (unnamed in the engine map). It stores `mode == 4` in
/// the flag at `0x012677cc` and does nothing else outside mode 4. With commands in the list it
/// advances the camera timers and picks the camera shots for the head command, evaluates the
/// command, plays its camera, starts and frees its action (`FreeHeadAction`) and passes the
/// time that action leaves over to the player's virtual call `+0x33c`; with an empty list the end
/// countdown runs down, and when it ends the VATS mode is left (the kill count turns into an
/// entry-point bonus on an actor value). Finally the target reference's light is repositioned.
pub fn fn_009c7240(e: &mut Engine, this: Ptr<Vats>) {
    let list = this.addr();
    let playing = e.get(this, Vats::eMode) == 4;
    typed_call!(
        crate::ai::FAMILY,
        0x009c_86a0,
        crate::ai::fields::vats_write_playing_back_flag(e, crate::word_as(playing as u8))
    );
    if !playing {
        return;
    }
    if !list_is_empty(e, list) {
        update_head_command(e, this);
    }
    update_end_countdown(e, this);
    let target = e.global::<u32>(TARGET_REFERENCE);
    if target != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x009c_9ae0,
            crate::ai::vats::fn_009c9ae0(
                e,
                crate::word_as(Ptr::<()>::new(VATS_SINGLETON)),
                crate::word_as(target)
            )
        );
    }
}

/// The part of `fn_009c7240` that runs while the list has commands (`009c7283` to `009c8307`).
fn update_head_command(e: &mut Engine, this: Ptr<Vats>) {
    let list = this.addr();
    let zero: f64 = e.global(ZERO_DOUBLE);
    let head = list_item(e, list);
    let holder = e.global::<u32>(INTERFACE_HOLDER);
    let sound_object = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    let actor = current_actor(e);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let mut stage_changed = false;
    let target = e.mem.u32(head.wrapping_add(0xc));
    e.set_global(TARGET_REFERENCE, target);

    // The minimum timer runs down; at 0 the camera shots advance.
    let camera = e.get(this, Vats::pCamera);
    let min_timer = e.get(this, Vats::fCameraMinTimer) as f64;
    if !camera.is_null()
        && typed_call!(
            crate::forms::FAMILY,
            0x0058_d630,
            crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
        )
        .into_ret()
        .bool()
        && x87_compare(min_timer, zero) & 0x41 == 0
    {
        let elapsed = frame_time(e);
        let timer = (min_timer - elapsed) as f32;
        e.set(this, Vats::fCameraMinTimer, timer);
        if !parity_even(x87_compare(timer as f64, zero) & 0x05) {
            e.set(this, Vats::fCameraMinTimer, 0.0f32);
            let mut more = true;
            while more {
                let camera = e.get(this, Vats::pCamera).addr();
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x009e_32d0,
                    crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                        e,
                        crate::word_as(camera)
                    )
                )
                .into_ret()
                .i32();
                if e.global::<i32>(CAMERA_STAGE) <= count {
                    break;
                }
                more = typed_call!(
                    crate::ai::FAMILY,
                    0x009c_9920,
                    crate::ai::vats::vats_use_next_camera(e, crate::word_as(this))
                )
                .into_ret()
                .bool();
            }
        }
    } else if !camera.is_null() && head != e.global::<u32>(LAST_COMMAND) {
        typed_call!(
            crate::forms::FAMILY,
            0x0058_ce50,
            crate::forms::bgs_camera_shot::free_camera(e, crate::word_as(camera))
        );
        e.set_global(CAMERA_STAGE, 0i32);
        e.set(this, Vats::pCamera, Ptr::NULL);
        e.set(this, Vats::pCameraList, Ptr::NULL);
        e.set(this, Vats::fCameraTimer, 0.0f32);
        e.set(this, Vats::fCameraMinTimer, 0.0f32);
    }

    // The shot timer runs down; at 0 the next camera is wanted.
    let camera = e.get(this, Vats::pCamera);
    let shot_timer = e.get(this, Vats::fCameraTimer) as f64;
    if !camera.is_null() && x87_compare(shot_timer, zero) & 0x41 == 0 {
        let elapsed = frame_time(e);
        let timer = (shot_timer - elapsed) as f32;
        e.set(this, Vats::fCameraTimer, timer);
        if !parity_even(x87_compare(timer as f64, zero) & 0x41) {
            stage_changed = true;
            e.set(this, Vats::fCameraTimer, 0.0f32);
            e.set(this, Vats::fCameraMinTimer, 0.0f32);
        }
    }

    // Pick the shot and the camera list for the command.
    let mut first_time = false;
    if e.get(this, Vats::pCameraList).is_null() || stage_changed {
        if e.get(this, Vats::pCameraList).is_null() {
            first_time = true;
            e.inline_helper().call(0x009c_8e00, &args![this, head]);
            pick_shot(e, this, head);
        }
        if !e.get(this, Vats::pCameraList).is_null() {
            if stage_changed {
                if !typed_call!(
                    crate::ai::FAMILY,
                    0x009c_9920,
                    crate::ai::vats::vats_use_next_camera(e, crate::word_as(this))
                )
                .into_ret()
                .bool()
                {
                    let actor = current_actor(e);
                    let stranger_command = e.mem.u8(head.wrapping_add(6)) != 0;
                    let miss_fortune_command = e.mem.u8(head.wrapping_add(0x24)) != 0;
                    if (actor == e.global::<u32>(STRANGER_ACTOR) && stranger_command)
                        || (actor == e.global::<u32>(MISS_FORTUNE_ACTOR) && miss_fortune_command)
                    {
                        e.mem.set_u8(head.wrapping_add(8), 0);
                    } else {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x009c_8c40,
                            crate::ai::vats::fn_009c8c40(
                                e,
                                crate::word_as(this),
                                crate::word_as(0)
                            )
                        );
                    }
                }
            } else {
                let camera_list = e.get(this, Vats::pCameraList).addr();
                let first_camera = list_item(e, camera_list);
                e.set(this, Vats::pCamera, Ptr::new(first_camera));
                if first_camera != 0 {
                    let minimum = typed_call!(
                        crate::forms::FAMILY,
                        0x0050_81b0,
                        crate::forms::fields::read_f32_at_58(e, crate::word_as(first_camera))
                    )
                    .into_ret()
                    .f64();
                    let timer = e.get(this, Vats::fCameraMinTimer) as f64;
                    if !parity_even(x87_compare(timer, minimum) & 0x05) {
                        let minimum = typed_call!(
                            crate::forms::FAMILY,
                            0x0050_81b0,
                            crate::forms::fields::read_f32_at_58(e, crate::word_as(first_camera))
                        )
                        .into_ret()
                        .f32();
                        e.set(this, Vats::fCameraMinTimer, minimum);
                    }
                }
                let camera = e.get(this, Vats::pCamera);
                if !camera.is_null()
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x009c_8600,
                        crate::ai::fields::vats_test_bit_3_at_44(e, crate::word_as(camera))
                    )
                    .into_ret()
                    .bool()
                {
                    let player = e.global::<u32>(PLAYER_POINTER);
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0095_0110,
                        crate::game_update::player_steps::set_first_person(
                            e,
                            crate::word_as(player),
                            crate::word_as(1u32)
                        )
                    );
                } else {
                    e.set_global(FIRST_PERSON_PENDING, 1u8);
                }
            }
        }
        if first_time {
            typed_call!(
                crate::ai::FAMILY,
                0x009c_9280,
                crate::ai::vats::vats_update_melee_attack(
                    e,
                    crate::word_as(this),
                    crate::word_as(Ptr::<()>::new(head))
                )
            );
        }
        e.set_global(LAST_COMMAND, head);
        if e.global::<i32>(LAST_COMMAND_COUNTER) > 1 {
            e.set_global(LAST_COMMAND_COUNTER, 0i32);
        }
    }

    // Keep the melee idle queued on the actor's animation.
    let actor = current_actor(e);
    let animation = typed_call!(
        crate::ai::FAMILY,
        0x008b_70d0,
        crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let queued = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, animation.wrapping_add(0x124))
    );
    let melee_idle = e.get(this, Vats::pMeleeAttack).addr();
    if melee_idle != 0 {
        let requeue = queued == 0
            || typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(queued))
            )
            .into_ret()
            .u32()
                != melee_idle
            || (typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, queued))
                .into_ret()
                .i32()
                >= 2
                && typed_call!(
                    crate::animation::FAMILY,
                    0x0049_0e40,
                    crate::animation::anim_object::idle_sequence(e, crate::word_as(queued))
                )
                .addr()
                    == 0);
        if requeue {
            let section = typed_call!(
                crate::forms::FAMILY,
                0x005f_f160,
                crate::forms::methods::tes_idle_form_get_idle_anim_group_section(
                    e,
                    crate::word_as(melee_idle)
                )
            )
            .into_ret()
            .u32();
            let actor = current_actor(e);
            let animation = typed_call!(
                crate::ai::FAMILY,
                0x008b_70d0,
                crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::animation::FAMILY,
                0x0049_7ca0,
                crate::animation::special::special_idle_queue(
                    e,
                    crate::word_as(animation),
                    crate::word_as(melee_idle),
                    crate::word_as(section)
                )
            );
        }
    }

    // Camera setup and timing.
    let camera = e.get(this, Vats::pCamera);
    if !camera.is_null() {
        if !typed_call!(
            crate::forms::FAMILY,
            0x0058_d630,
            crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x009c_95e0,
                crate::ai::vats::fn_009c95e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(Ptr::<()>::new(head))
                )
            );
            let camera = e.get(this, Vats::pCamera);
            if !camera.is_null() {
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x009e_32d0,
                    crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                        e,
                        crate::word_as(camera)
                    )
                )
                .into_ret()
                .i32();
                let stage = e.global::<i32>(CAMERA_STAGE);
                if stage >= count
                    || typed_call!(
                        crate::ai::FAMILY,
                        0x009e_32d0,
                        crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                            e,
                            crate::word_as(camera)
                        )
                    )
                    .into_ret()
                    .i32()
                        == 3
                {
                    start_camera_shot(e, this, head);
                }
            }
        }
        update_camera_timing(e, this);
    }

    // The head command itself.
    let mut pending = 0.0f32;
    let action = e.mem.u32(head);
    if typed_call!(
        crate::forms::FAMILY,
        0x0066_dde0,
        crate::forms::actionpoints::action_points_is_attack_action(e, crate::word_as(action))
    )
    .into_ret()
    .bool()
    {
        let player = e.global::<u32>(PLAYER_POINTER);
        if !typed_call!(
            crate::ai::FAMILY,
            0x009c_9f60,
            crate::ai::vats::vats_is_melee_command(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(head))
            )
        )
        .into_ret()
        .bool()
            && !typed_call!(
                crate::forms::FAMILY,
                0x0066_de80,
                crate::forms::component_queries::get_first(e, crate::word_as(action))
            )
            .into_ret()
            .bool()
            && action != 6
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(player))
            )
            .into_ret()
            .i32()
                != 9
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(player))
            )
            .into_ret()
            .i32()
                != 0x11
        {
            typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4280,
                crate::game_update::controls::set_control_held(
                    e,
                    crate::word_as(sound_object),
                    crate::word_as(6u32)
                )
            );
            e.set_global(SLOW_MOTION_ACTION, 1u8);
        } else {
            e.set_global(SLOW_MOTION_ACTION, 0u8);
        }
        if e.mem.u8(head.wrapping_add(8)) == 0 {
            let mut finished = false;
            let camera = e.get(this, Vats::pCamera);
            let shot_timer = e.get(this, Vats::fCameraMinTimer) as f64;
            if camera.is_null() || !parity_even(x87_compare(shot_timer, zero) & 0x44) {
                if typed_call!(
                    crate::ai::FAMILY,
                    0x009c_9f60,
                    crate::ai::vats::vats_is_melee_command(
                        e,
                        crate::word_as(this),
                        crate::word_as(Ptr::<()>::new(head))
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009c_95e0,
                        crate::ai::vats::fn_009c95e0(
                            e,
                            crate::word_as(this),
                            crate::word_as(Ptr::<()>::new(head))
                        )
                    );
                    let actor = current_actor(e);
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x008a_7570,
                        crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .i32()
                        == -1
                    {
                        finished = true;
                    } else {
                        let animation = typed_call!(
                            crate::ai::FAMILY,
                            0x008b_70d0,
                            crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
                        )
                        .into_ret()
                        .u32();
                        let slot = typed_call!(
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
                        if typed_call!(
                            crate::animation::FAMILY,
                            0x005f_25d0,
                            crate::animation::anim_group::category_9(
                                e,
                                crate::word_as(slot as u32)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            finished = true;
                        }
                    }
                } else if e.get(this, Vats::pLastProjectile).is_null() {
                    finished = true;
                }
            }
            if finished {
                pending = f32::from_bits(x87_quiet_bits(e.mem.u32(head.wrapping_add(0x20))));
                typed_call!(
                    crate::ai::FAMILY,
                    0x009c_86b0,
                    crate::ai::vats::vats_free_head_action(e, crate::word_as(this))
                );
            }
        }
        if e.vcall(process, 0x148, &args![]).u32() != 0 {
            let value = e.vcall(process, 0x148, &args![]).u32();
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, value));
        }
    } else if e.global::<u8>(ACTION_STARTED) != 0 {
        let actor = current_actor(e);
        if typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
        )
        .into_ret()
        .i32()
            == -1
        {
            pending = f32::from_bits(x87_quiet_bits(e.mem.u32(head.wrapping_add(0x20))));
            typed_call!(
                crate::ai::FAMILY,
                0x009c_86b0,
                crate::ai::vats::vats_free_head_action(e, crate::word_as(this))
            );
        }
    } else {
        let action = e.mem.u32(head);
        match action.wrapping_sub(9) {
            0 => {
                let actor = current_actor(e);
                if typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7570,
                    crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
                )
                .into_ret()
                .i32()
                    == -1
                {
                    if e.vcall(process, 0x148, &args![]).u32() != 0 {
                        let item = e.vcall(process, 0x148, &args![]).u32();
                        let has_effect = e.call(ITEM_HAS_MOD_EFFECT, &args![item, 2u32]).u8();
                        let item = e.vcall(process, 0x148, &args![]).u32();
                        let number =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                        let actor = current_actor(e);
                        e.vcall(actor, 0x3ec, &args![number, 2u32, has_effect as u32, 0u32]);
                        e.vcall(process, 0x6e0, &args![0u32]);
                    }
                    e.set_global(ACTION_STARTED, 1u8);
                }
            }
            1 | 2 => {
                let actor = current_actor(e);
                if typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7570,
                    crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
                )
                .into_ret()
                .i32()
                    == -1
                {
                    if !e.vcall(actor, 0x234, &args![]).bool()
                        && !e.vcall(actor, 0x22c, &args![0u32]).bool()
                        && !e.vcall(actor, 0x230, &args![]).bool()
                        && !typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_7bf0,
                            crate::cell_refs::methods::extradataobjects_test_reference_kind_2(
                                e,
                                crate::word_as(actor)
                            )
                        )
                        .into_ret()
                        .bool()
                        && !typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_7bd0,
                            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                                e,
                                crate::word_as(actor)
                            )
                        )
                        .into_ret()
                        .bool()
                    {
                        let ten = (e.mem.u32(head) == 10) as u32;
                        if actor == e.global::<u32>(PLAYER_POINTER) {
                            let player = e.global::<u32>(PLAYER_POINTER);
                            e.call(PLAYER_START_ACTION, &args![player, 0x400u32, ten]);
                        } else {
                            typed_call!(
                                crate::scripts::FAMILY,
                                0x005c_e9d0,
                                crate::scripts::fields::tesscriptfunctions_write_u8_at_125_2(
                                    e,
                                    crate::word_as(actor),
                                    crate::word_as(ten)
                                )
                            );
                        }
                    }
                    pending = f32::from_bits(x87_quiet_bits(e.mem.u32(head.wrapping_add(0x20))));
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009c_86b0,
                        crate::ai::vats::vats_free_head_action(e, crate::word_as(this))
                    );
                }
            }
            4 => {
                let actor = current_actor(e);
                if typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7570,
                    crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
                )
                .into_ret()
                .i32()
                    == -1
                {
                    let state = typed_call!(
                        crate::ai::FAMILY,
                        0x008a_6970,
                        crate::ai::actor_packages::is_weapon_out(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .bool();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008a_6840,
                        crate::ai::actor_packages::set_weapon_out(
                            e,
                            crate::word_as(actor),
                            crate::word_as((!state) as u32)
                        )
                    );
                    e.set_global(ACTION_STARTED, 1u8);
                }
            }
            _ => {}
        }
    }
    if x87_compare(pending as f64, zero) & 0x41 == 0 {
        let player = e.global::<u32>(PLAYER_POINTER);
        e.vcall(player, 0x33c, &args![pending]);
    }
}

/// Picks the shot for the head command (`009c7433` to `009c751c`): a forced shot, else the second
/// forced shot (cleared when used), else the selector's pick for the current actor and the
/// command's target; then the camera kind (0, 1 or 2) from the shot's tests, and the shot's camera
/// list becomes `pCameraList`.
fn pick_shot(e: &mut Engine, this: Ptr<Vats>, head: u32) {
    let first_forced = e.global::<u32>(FORCED_SHOT_FIRST);
    if first_forced != 0 {
        e.set_global(SELECTED_SHOT, first_forced);
    } else {
        let second_forced = e.global::<u32>(FORCED_SHOT_SECOND);
        if second_forced != 0 {
            e.set_global(SELECTED_SHOT, second_forced);
            e.set_global(FORCED_SHOT_SECOND, 0u32);
        } else {
            let selector = e.global::<u32>(SHOT_SELECTOR);
            let actor = current_actor(e);
            let target = e.mem.u32(head.wrapping_add(0xc));
            let shot = typed_call!(
                crate::forms::FAMILY,
                0x0058_bb50,
                crate::forms::actor_forms::ni_form_array_query_offset(
                    e,
                    crate::word_as(selector),
                    crate::word_as(actor),
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32();
            e.set_global(SELECTED_SHOT, shot);
        }
    }
    let shot = e.global::<u32>(SELECTED_SHOT);
    if shot != 0 {
        if typed_call!(
            crate::forms::FAMILY,
            0x0058_b4a0,
            crate::forms::methods::get_path_flags(e, crate::word_as(shot))
        )
        .into_ret()
        .bool()
        {
            e.set_global(CAMERA_KIND, 0u32);
        } else if typed_call!(
            crate::forms::FAMILY,
            0x0058_b4d0,
            crate::forms::fields::test_bit_0_at_28(e, crate::word_as(shot))
        )
        .into_ret()
        .bool()
        {
            e.set_global(CAMERA_KIND, 1u32);
        } else if typed_call!(
            crate::forms::FAMILY,
            0x0058_b4f0,
            crate::forms::fields::test_bit_1_at_28(e, crate::word_as(shot))
        )
        .into_ret()
        .bool()
        {
            e.set_global(CAMERA_KIND, 2u32);
        }
    } else {
        e.set_global(CAMERA_KIND, 0u32);
    }
    let shot = e.global::<u32>(SELECTED_SHOT);
    let list = if shot != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(shot))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    e.set(this, Vats::pCameraList, Ptr::new(list));
}

/// Starts the head command's camera shot (`009c7717` to `009c7d48`): the shot's time becomes the
/// camera timer (at most the threshold constant, else the setting), the minimum timer is raised to
/// the setting when below it, the camera is initialized for the target (or the current actor), the
/// first and second view targets are chosen by the shot's two mode words (0: the preferred or
/// default target, 1: a tracked reference, 2: the hit body part's node, then the target's
/// object, then the preferred target), and the image-space modifier is created or updated.
fn start_camera_shot(e: &mut Engine, this: Ptr<Vats>, head: u32) {
    let camera = e.get(this, Vats::pCamera).addr();
    let shot_time = typed_call!(
        crate::ai::FAMILY,
        0x009d_1b50,
        crate::ai::methods::combatprocedureattackranged_get_step_3(e, crate::word_as(camera))
    )
    .into_ret()
    .f32();
    e.set(this, Vats::fCameraTimer, shot_time);
    let threshold: f64 = e.global(SHOT_TIME_THRESHOLD);
    if !parity_even(x87_compare(shot_time as f64, threshold) & 0x41) {
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SHOT_IDLE_LIMIT_SETTING))
        )
        .into_ret()
        .u32();
        copy_float(e, setting, this.addr().wrapping_add(0x14));
        e.set_global(PLAYBACK_SHOT_TIME, 0.0f32);
    }
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(MIN_SHOT_TIME_SETTING))
    )
    .into_ret()
    .u32();
    let minimum = e.mem.f32(setting) as f64;
    let timer = e.get(this, Vats::fCameraMinTimer) as f64;
    if !parity_even(x87_compare(timer, minimum) & 0x05) {
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(MIN_SHOT_TIME_SETTING))
        )
        .into_ret()
        .u32();
        copy_float(e, setting, this.addr().wrapping_add(0x18));
    }
    let target = e.mem.u32(head.wrapping_add(0xc));
    let kind = e.global::<u32>(CAMERA_KIND);
    let camera_actor = if target == 0
        || (typed_call!(
            crate::sky::FAMILY,
            0x0063_9b40,
            crate::sky::precipitation::word_at_3c(e, crate::word_as(camera))
        )
        .into_ret()
        .u32()
            == 0
            && e.mem.u32(head) != 0x12)
    {
        current_actor(e)
    } else {
        target
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0058_c5d0,
        crate::forms::bgs_camera_shot::init_camera(
            e,
            crate::word_as(camera),
            crate::word_as(camera_actor),
            crate::word_as(kind)
        )
    );

    let actor = current_actor(e);
    let animation = typed_call!(
        crate::ai::FAMILY,
        0x008b_70d0,
        crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let animation_part = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, animation));
    let default_node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(
            e,
            crate::word_as(animation_part),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();

    let mut preferred = 0u32;
    let mut target_object = 0u32;
    let mut body_node = 0u32;
    if typed_call!(
        crate::forms::FAMILY,
        0x0058_d4f0,
        crate::forms::bgs_camera_shot::flag_4_clear(e, crate::word_as(camera))
    )
    .into_ret()
    .bool()
    {
        let actor = current_actor(e);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let argument = typed_call!(leaf::FAMILY, 0x00ac_bb70, leaf::zero_of_this(e, actor));
        preferred = e.vcall(process, 0x190, &args![argument]).u32();
    }
    if target != 0 {
        target_object = e.vcall(target, 0x1d0, &args![]).u32();
        if e.vcall(target, 0x100, &args![]).bool() {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(target))
            )
            .into_ret()
            .u32();
            let body_data = e.vcall(base, 0x180, &args![]).u32();
            if body_data != 0 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_9540,
                    crate::pathing::search::at_34(e, crate::word_as(body_data))
                );
                let hit_data = e.mem.u32(head.wrapping_add(0x14));
                let hit_limb = e.mem.u32(hit_data.wrapping_add(0x10));
                if hit_limb != u32::MAX {
                    let limb = e.mem.u32(head.wrapping_add(0x10));
                    let part = typed_call!(
                        crate::forms::FAMILY,
                        0x005e_5130,
                        crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part_ov2(
                            e,
                            crate::word_as(body_data),
                            crate::word_as(limb)
                        )
                    )
                    .into_ret()
                    .u32();
                    if part != 0 {
                        let hit_data = e.mem.u32(head.wrapping_add(0x14));
                        let hit_limb = e.mem.u32(hit_data.wrapping_add(0x10));
                        if typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0057_3090,
                            crate::cell_refs::components::tes_object_refr_get_dismembered(
                                e,
                                crate::word_as(target),
                                crate::word_as(hit_limb)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            let target_process =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
                            let hit_data = e.mem.u32(head.wrapping_add(0x14));
                            let hit_limb = e.mem.u32(hit_data.wrapping_add(0x10));
                            let severed = e.vcall(target_process, 0x6d0, &args![hit_limb]).u32();
                            if severed != 0 {
                                let name = typed_call!(
                                    crate::dispatch::FAMILY,
                                    0x0043_b230,
                                    crate::dispatch::scene::first_controller(
                                        e,
                                        crate::word_as(part)
                                    )
                                )
                                .addr();
                                body_node = typed_call!(
                                    crate::dispatch::FAMILY,
                                    0x004a_ae30,
                                    crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                                        e,
                                        crate::word_as(severed),
                                        crate::word_as(name)
                                    )
                                )
                                .addr();
                            }
                        } else {
                            let name = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0043_b230,
                                crate::dispatch::scene::first_controller(e, crate::word_as(part))
                            )
                            .addr();
                            body_node = typed_call!(
                                crate::dispatch::FAMILY,
                                0x004a_ae30,
                                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                                    e,
                                    crate::word_as(target_object),
                                    crate::word_as(name)
                                )
                            )
                            .addr();
                        }
                    }
                }
                if body_node == 0 {
                    let part = typed_call!(
                        crate::forms::FAMILY,
                        0x005e_50f0,
                        crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
                            e,
                            crate::word_as(body_data),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    if part != 0 {
                        let name = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b230,
                            crate::dispatch::scene::first_controller(e, crate::word_as(part))
                        )
                        .addr();
                        body_node = typed_call!(
                            crate::dispatch::FAMILY,
                            0x004a_ae30,
                            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                                e,
                                crate::word_as(target_object),
                                crate::word_as(name)
                            )
                        )
                        .addr();
                    }
                }
            }
        }
    }

    match typed_call!(
        crate::sky::FAMILY,
        0x0063_9b40,
        crate::sky::precipitation::word_at_3c(e, crate::word_as(camera))
    )
    .into_ret()
    .i32()
    {
        0 => {
            let view = if preferred != 0 {
                preferred
            } else {
                default_node
            };
            typed_call!(
                crate::forms::FAMILY,
                0x0058_cbc0,
                crate::forms::component_queries::update_pointer_set(
                    e,
                    crate::word_as(camera),
                    crate::word_as(view)
                )
            );
        }
        2 => {
            let view = [body_node, target_object, preferred, default_node]
                .into_iter()
                .find(|node| *node != 0)
                .unwrap_or(default_node);
            typed_call!(
                crate::forms::FAMILY,
                0x0058_cbc0,
                crate::forms::component_queries::update_pointer_set(
                    e,
                    crate::word_as(camera),
                    crate::word_as(view)
                )
            );
        }
        1 => {
            if typed_call!(
                crate::ai::FAMILY,
                0x009c_8640,
                crate::ai::methods::vats_get_step(e, crate::word_as(Ptr::<()>::new(camera)))
            )
            .into_ret()
            .u32()
                == 0
            {
                let first = e.get(this, Vats::pFirstProjectile).addr();
                let second = e.get(this, Vats::pLastProjectile).addr();
                if first != 0 {
                    let object = e.vcall(first, 0x1d0, &args![]).u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0058_cbc0,
                        crate::forms::component_queries::update_pointer_set(
                            e,
                            crate::word_as(camera),
                            crate::word_as(object)
                        )
                    );
                } else if second != 0 {
                    let object = e.vcall(second, 0x1d0, &args![]).u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0058_cbc0,
                        crate::forms::component_queries::update_pointer_set(
                            e,
                            crate::word_as(camera),
                            crate::word_as(object)
                        )
                    );
                } else if preferred != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0058_ccf0,
                        crate::forms::component_queries::update_pointer_set_2(
                            e,
                            crate::word_as(camera),
                            crate::word_as(preferred)
                        )
                    );
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0058_ccf0,
                        crate::forms::component_queries::update_pointer_set_2(
                            e,
                            crate::word_as(camera),
                            crate::word_as(default_node)
                        )
                    );
                }
            }
        }
        _ => {}
    }
    match typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(camera))
    )
    .into_ret()
    .i32()
    {
        0 => {
            let view = if preferred != 0 {
                preferred
            } else {
                default_node
            };
            typed_call!(
                crate::forms::FAMILY,
                0x0058_ccf0,
                crate::forms::component_queries::update_pointer_set_2(
                    e,
                    crate::word_as(camera),
                    crate::word_as(view)
                )
            );
        }
        2 => {
            let view = [body_node, target_object, preferred, default_node]
                .into_iter()
                .find(|node| *node != 0)
                .unwrap_or(default_node);
            typed_call!(
                crate::forms::FAMILY,
                0x0058_ccf0,
                crate::forms::component_queries::update_pointer_set_2(
                    e,
                    crate::word_as(camera),
                    crate::word_as(view)
                )
            );
        }
        1 => {
            if typed_call!(
                crate::ai::FAMILY,
                0x009c_8660,
                crate::ai::methods::vats_get_step_2(e, crate::word_as(Ptr::<()>::new(camera)))
            )
            .into_ret()
            .u32()
                == 0
            {
                let first = e.get(this, Vats::pFirstProjectile).addr();
                let second = e.get(this, Vats::pLastProjectile).addr();
                if first != 0 {
                    start_reference_action(e, camera, first, first);
                } else if second != 0 {
                    start_reference_action(e, camera, first, second);
                } else if preferred != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0058_ccf0,
                        crate::forms::component_queries::update_pointer_set_2(
                            e,
                            crate::word_as(camera),
                            crate::word_as(preferred)
                        )
                    );
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0058_ccf0,
                        crate::forms::component_queries::update_pointer_set_2(
                            e,
                            crate::word_as(camera),
                            crate::word_as(default_node)
                        )
                    );
                }
            }
        }
        _ => {}
    }

    let modifier_value = typed_call!(
        crate::ai::FAMILY,
        0x009c_8680,
        crate::ai::methods::vats_get_step_3(e, crate::word_as(Ptr::<()>::new(camera)))
    )
    .into_ret()
    .u32();
    let modifier = e.get(this, Vats::pImagespaceMod);
    let next = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, camera.wrapping_add(0x30))
    );
    if !modifier.is_null() {
        let strength = setting_float(e, MODIFIER_STRENGTH_SETTING);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_9df0,
            crate::cell_refs::scene_effects::switch_modifier_form(
                e,
                crate::word_as(modifier),
                crate::word_as(next),
                crate::word_as(strength),
                crate::word_as(1.0f32),
                crate::word_as(modifier_value)
            )
        );
    } else {
        let created = typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_99a0,
            crate::cell_refs::scene_effects::form_trigger(
                e,
                crate::word_as(next),
                crate::word_as(1.0f32),
                crate::word_as(modifier_value)
            )
        )
        .addr();
        e.set(this, Vats::pImagespaceMod, Ptr::new(created));
        if created != 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_bd60,
                crate::scripts::methods::tesscriptfunctions_clear_offset(
                    e,
                    crate::word_as(created),
                    crate::word_as(1u32)
                )
            );
        }
    }
    let camera = e.get(this, Vats::pCamera);
    if !camera.is_null()
        && !typed_call!(
            crate::forms::FAMILY,
            0x0058_d630,
            crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x009c_9920,
            crate::ai::vats::vats_use_next_camera(e, crate::word_as(this))
        )
        .into_ret()
        .bool();
    }
}

/// The second-target branch of the camera setup for mode word 1: when the camera shot has flag
/// `0x10` and `tested` has the reference flag `0x10`, that flag is cleared on `reference` and its
/// virtual call `+0x30c` runs; the reference's 3D object becomes the second target. The exe tests
/// the first projectile reference (`+0x1c`) in both uses, even when `reference` is the second one
/// (which it only is when the first is null).
fn start_reference_action(e: &mut Engine, camera: u32, tested: u32, reference: u32) {
    if typed_call!(
        crate::ai::FAMILY,
        0x009c_8620,
        crate::ai::fields::vats_test_bit_4_at_44(e, crate::word_as(Ptr::<()>::new(camera)))
    )
    .into_ret()
    .bool()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4d00,
            crate::cell_refs::methods::modelloader_get_offset_2(
                e,
                crate::word_as(tested),
                crate::word_as(0x10u32)
            )
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_e0a0,
            crate::scripts::methods::tesscriptfunctions_clear_offset_2(
                e,
                crate::word_as(reference),
                crate::word_as(0x10u32),
                crate::word_as(0u32)
            )
        );
        e.vcall(reference, 0x30c, &args![]);
    }
    let object = e.vcall(reference, 0x1d0, &args![]).u32();
    typed_call!(
        crate::forms::FAMILY,
        0x0058_ccf0,
        crate::forms::component_queries::update_pointer_set_2(
            e,
            crate::word_as(camera),
            crate::word_as(object)
        )
    );
}

/// The timing block of the update (`009c7d6b` to `009c7f2c`), run while there is a camera shot.
fn update_camera_timing(e: &mut Engine, this: Ptr<Vats>) {
    let zero: f64 = e.global(ZERO_DOUBLE);
    if e.global::<u8>(SLOW_MOTION_ACTIVE) != 0 {
        let blend = e.global::<f32>(SLOW_MOTION_BLEND) as f64;
        if !parity_even(x87_compare(blend, zero) & 0x44) {
            copy_float(e, PLAYBACK_TIME, SLOW_MOTION_SAVED_TIME);
        }
    }
    let elapsed = frame_time(e);
    let time: f32 = e.global(PLAYBACK_TIME);
    e.set_global(PLAYBACK_TIME, (elapsed + time as f64) as f32);
    let elapsed = frame_time(e);
    let shot_time: f32 = e.global(PLAYBACK_SHOT_TIME);
    e.set_global(PLAYBACK_SHOT_TIME, (elapsed + shot_time as f64) as f32);
    let limit_pointer = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SHOT_IDLE_LIMIT_SETTING))
    )
    .into_ret()
    .u32();
    let limit = e.mem.f32(limit_pointer) as f64;
    let shot_time = e.global::<f32>(PLAYBACK_SHOT_TIME) as f64;
    if !parity_even(x87_compare(limit, shot_time) & 0x05) {
        typed_call!(
            crate::ai::FAMILY,
            0x009c_8950,
            crate::ai::vats::vats_quit_vats_playback(
                e,
                crate::word_as(this),
                crate::word_as(0),
                crate::word_as(0)
            )
        );
    }
    let camera = e.get(this, Vats::pCamera);
    if !camera.is_null()
        && typed_call!(
            crate::forms::FAMILY,
            0x0058_d630,
            crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
        )
        .into_ret()
        .bool()
    {
        if e.global::<u8>(FIRST_PERSON_PENDING) != 0 {
            let player = e.global::<u32>(PLAYER_POINTER);
            typed_call!(
                crate::game_update::FAMILY,
                0x0095_0110,
                crate::game_update::player_steps::set_first_person(
                    e,
                    crate::word_as(player),
                    crate::word_as(0u32)
                )
            );
            e.set_global(FIRST_PERSON_PENDING, 0u8);
        }
        let time: f32 = e.global(PLAYBACK_TIME);
        typed_call!(
            crate::forms::FAMILY,
            0x0058_cf60,
            crate::forms::bgs_camera_shot::update(e, crate::word_as(camera), crate::word_as(time))
        );
        if e.global::<u8>(SLOW_MOTION_ACTIVE) != 0 {
            let multiplier = f32::from_bits(x87_quiet_bits(e.mem.u32(SLOW_FLOAT_A)));
            set_time_multiplier(e, multiplier, 0);
        } else {
            let last = e.global::<u32>(LAST_COMMAND);
            if last != 0 && e.mem.u32(last) == 0x12 {
                let multiplier = f32::from_bits(x87_quiet_bits(e.mem.u32(SLOW_FLOAT_B)));
                set_time_multiplier(e, multiplier, 0);
            } else {
                let multiplier = typed_call!(
                    crate::ai::FAMILY,
                    0x009d_1b30,
                    crate::ai::methods::combatprocedureattackranged_get_step_2(
                        e,
                        crate::word_as(camera)
                    )
                )
                .into_ret()
                .f32();
                set_time_multiplier(e, multiplier, 0);
            }
        }
        let mut blend = f32::from_bits(x87_quiet_bits(e.mem.u32(SLOW_MOTION_BLEND)));
        if x87_compare(blend as f64, e.global::<f64>(HALF_DOUBLE)) & 0x41 == 0 {
            blend = (1.0 - blend as f64) as f32;
        }
        let factor_pointer = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(MODIFIER_LIMIT_SETTING))
        )
        .into_ret()
        .u32();
        let factor = e.mem.f32(factor_pointer) as f64;
        let strength = (blend as f64 * factor) as f32;
        let transition = e.get(this, Vats::pTransitionImagespaceMod);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f790,
            crate::sky::runs::store_float_at_0c(
                e,
                crate::word_as(transition),
                crate::word_as(strength)
            )
        );
    } else {
        set_time_multiplier(e, 1.0, 0);
    }
}

/// The part of `fn_009c7240` that runs while the list is empty (`009c8307` to `009c85bd`).
fn update_end_countdown(e: &mut Engine, this: Ptr<Vats>) {
    if !list_is_empty(e, this.addr()) {
        return;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    let countdown = e.global::<f32>(END_COUNTDOWN);
    if !parity_even(x87_compare(countdown as f64, zero) & 0x44) {
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(QUIT_DELAY_SETTING))
        )
        .into_ret()
        .u32();
        copy_float(e, setting, END_COUNTDOWN);
        return;
    }
    let delta = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TIMER_OBJECT))
    )
    .into_ret()
    .f64();
    let factor = typed_call!(
        crate::ai::FAMILY,
        0x0094_43f0,
        crate::ai::fields::playercharacter_read_global_f32(e)
    )
    .into_ret()
    .f64();
    let product = (x87_step(factor) * delta).value();
    let divisor = typed_call!(
        crate::interface::FAMILY,
        0x0071_6440,
        crate::interface::fields::interfacemanager_read_timer_rate(e)
    )
    .into_ret()
    .f64();
    let countdown = (x87_step(countdown as f64) - x87_step(product) / divisor).single();
    e.set_global(END_COUNTDOWN, countdown);
    let player = e.global::<u32>(PLAYER_POINTER);
    if !parity_even(x87_compare(countdown as f64, zero) & 0x41) {
        set_time_multiplier(e, 1.0, 0);
        let actor = current_actor(e);
        let mut finish = actor == e.global::<u32>(STRANGER_ACTOR)
            || actor == e.global::<u32>(MISS_FORTUNE_ACTOR);
        for expected in [-1i32, 7, 9, 0xf, 0x11] {
            if finish {
                break;
            }
            let actor = current_actor(e);
            if typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
            )
            .into_ret()
            .i32()
                == expected
            {
                finish = true;
            }
        }
        if finish {
            typed_call!(
                crate::ai::FAMILY,
                0x009c_6c30,
                crate::ai::vats::vats_set_mode(
                    e,
                    crate::word_as(this),
                    crate::word_as(0),
                    crate::word_as(0)
                )
            );
            if e.get(this, Vats::iKillCount) > 0 {
                let weapon = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_1710,
                    crate::ai::actor_update::current_weapon(e, crate::word_as(player))
                )
                .into_ret()
                .u32();
                let weapon = if weapon != 0 {
                    weapon
                } else {
                    e.global::<u32>(DEFAULT_WEAPON)
                };
                let result = e.mem.alloc(4);
                e.mem.set_f32(result, 0.0);
                e.call(
                    HANDLE_ENTRY_POINT,
                    &args![0x23u32, player, weapon, player, result],
                );
                let restore = e.mem.f32(result);
                e.mem.free(result);
                if x87_compare(restore as f64, zero) & 0x41 == 0 {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0088_b740,
                        crate::ai::actor_p2_sight::restore_actor_value(
                            e,
                            crate::word_as(player),
                            crate::word_as(0xcu32),
                            crate::word_as(restore)
                        )
                    );
                }
                e.set(this, Vats::iKillCount, 0);
            }
            e.set_global(END_COUNTDOWN, 0.0f32);
        }
    } else {
        let elapsed = frame_time(e);
        let time: f32 = e.global(PLAYBACK_TIME);
        e.set_global(PLAYBACK_TIME, (elapsed + time as f64) as f32);
        let camera = e.get(this, Vats::pCamera);
        if !camera.is_null()
            && typed_call!(
                crate::forms::FAMILY,
                0x0058_d630,
                crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
            )
            .into_ret()
            .bool()
        {
            let time: f32 = e.global(PLAYBACK_TIME);
            typed_call!(
                crate::forms::FAMILY,
                0x0058_cf60,
                crate::forms::bgs_camera_shot::update(
                    e,
                    crate::word_as(camera),
                    crate::word_as(time)
                )
            );
        }
        if e.global::<u8>(SLOW_MOTION_ACTIVE) != 0 {
            let multiplier = f32::from_bits(x87_quiet_bits(e.mem.u32(SLOW_FLOAT_A)));
            set_time_multiplier(e, multiplier, 0);
        } else if !camera.is_null()
            && typed_call!(
                crate::forms::FAMILY,
                0x0058_d630,
                crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
            )
            .into_ret()
            .bool()
        {
            let multiplier = typed_call!(
                crate::ai::FAMILY,
                0x009d_1b30,
                crate::ai::methods::combatprocedureattackranged_get_step_2(
                    e,
                    crate::word_as(camera)
                )
            )
            .into_ret()
            .f32();
            set_time_multiplier(e, multiplier, 0);
        } else {
            set_time_multiplier(e, 1.0, 0);
        }
        if e.global::<u8>(SLOW_MOTION_ACTION) != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(player))
            )
            .into_ret()
            .i32()
                != 9
            && typed_call!(
                crate::ai::FAMILY,
                0x008a_7570,
                crate::ai::actor_steps::anim_action(e, crate::word_as(player))
            )
            .into_ret()
            .i32()
                != 0x11
        {
            let holder = e.global::<u32>(INTERFACE_HOLDER);
            let object = typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(holder))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4280,
                crate::game_update::controls::set_control_held(
                    e,
                    crate::word_as(object),
                    crate::word_as(6u32)
                )
            );
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005a_e380, vats_get_count(Ptr<Vats>) -> i32),
        entry!(0x009c_6ba0, vats_clear_data(Ptr<Vats>)),
        entry!(0x009c_6c30, vats_set_mode(Ptr<Vats>, i32, u8)),
        entry!(0x009c_7240, fn_009c7240(Ptr<Vats>)),
        entry!(0x009c_86b0, vats_free_head_action(Ptr<Vats>)),
        entry!(0x009c_88a0, fn_009c88a0(Ptr<Vats>, Ptr, Ptr)),
        entry!(0x009c_8950, vats_quit_vats_playback(Ptr<Vats>, u8, u8)),
        entry!(0x009c_8ac0, fn_009c8ac0(Ptr<Vats>, Ptr) -> Ptr),
        entry!(0x009c_8c40, fn_009c8c40(Ptr<Vats>, u32)),
        entry!(
            0x009c_8f20,
            vats_get_line_of_sight(Ptr<Vats>, Ptr<VatsCommand>) -> bool
        ),
        entry!(
            0x009c_9280,
            vats_update_melee_attack(Ptr<Vats>, Ptr<VatsCommand>)
        ),
        entry!(0x009c_95e0, fn_009c95e0(Ptr<Vats>, Ptr<VatsCommand>)),
        entry!(0x009c_9920, vats_use_next_camera(Ptr<Vats>) -> bool),
        entry!(0x009c_9ae0, fn_009c9ae0(Ptr<Vats>, u32)),
        entry!(0x009c_9e90, fn_009c9e90(Ptr<Vats>, u32)),
        entry!(
            0x009c_9f60,
            vats_is_melee_command(Ptr<Vats>, Ptr<VatsCommand>) -> bool
        ),
        entry!(0x009c_9fe0, fn_009c9fe0(Ptr<Vats>, Ptr, f32) -> Ptr),
        entry!(0x009c_a1f0, fn_009ca1f0(Ptr<Vats>)),
        entry!(0x009c_a2c0, fn_009ca2c0(Ptr<Vats>, u32, i32)),
        entry!(0x009c_a410, vats_clear_command_list(Ptr<Vats>)),
    ]
}
