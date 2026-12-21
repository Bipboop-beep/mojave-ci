use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MiddleHighProcess` (Xbox PDB), 0x25C bytes (base classes
    /// `MiddleLowProcess`, `LowProcess`, `BaseProcess`): the fields this
    /// unit uses, at the offsets the PC code reads.
    pub struct MiddleHighProcess: 0x25c {
        /// `LowProcess::pTarget` (Xbox PDB): `TESObjectREFR*`.
        0x040 pTarget: Ptr,
        /// `fRadiationDelta` (Xbox PDB).
        0x234 fRadiationDelta: f32,
    }
}

layout! {
    /// `QueuedItem` (Xbox PDB), 0x18 bytes: one entry of the equipment
    /// queue.
    pub struct QueuedItem: 0x18 {
        /// `pObject` (Xbox PDB): `TESBoundObject*`.
        0x00 pObject: Ptr,
        /// `pExtra` (Xbox PDB): `ExtraDataList*`.
        0x04 pExtra: Ptr,
        /// `iNumber` (Xbox PDB).
        0x08 iNumber: i32,
        /// `bEquip` (Xbox PDB).
        0x0c bEquip: u8,
        /// `bNow` (Xbox PDB).
        0x0d bNow: u8,
        /// `bForceEquip` (Xbox PDB).
        0x0e bForceEquip: u8,
        /// `bPlayPickUpSounds` (Xbox PDB).
        0x0f bPlayPickUpSounds: u8,
        /// `bForceUnequip` (Xbox PDB).
        0x10 bForceUnequip: u8,
        /// `bEquipCalling` (Xbox PDB).
        0x11 bEquipCalling: u8,
        /// `spQueuedFiles` (Xbox PDB): `NiPointer<QueuedFile>`.
        0x14 spQueuedFiles: Ptr,
    }
}

/// `operator new` (cdecl, the size).
pub(crate) const ALLOCATE: u32 = 0x0040_1000;
/// `operator delete` (cdecl, the block).
pub(crate) const FREE: u32 = 0x0040_1030;
/// A form's type byte (`TESForm` +0x04), `(form)`.
pub(crate) const FORM_TYPE: u32 = 0x0040_1170;
/// `NiPointer<QueuedFile>` constructor `(pointer, value)` (stores the
/// value and takes a reference).
pub(crate) const QUEUED_FILE_POINTER_INIT: u32 = 0x0052_8cb0;
/// `NiPointer<QueuedFile>::operator=` (Xbox PDB), `(pointer, value)`.
pub(crate) const QUEUED_FILE_POINTER_ASSIGN: u32 = 0x006f_74f0;
/// `QueuedFile::QueuedFile` (Xbox PDB), `(file, 1)`.
pub(crate) const QUEUED_FILE_CONSTRUCT: u32 = 0x00c3_c590;
/// The `ModelLoader` singleton pointer (`this` of
/// `ModelLoader::BuildKFFileList`).
pub(crate) const MODEL_LOADER: u32 = 0x011c_3b3c;
/// `(loader, object, 1, queued file, actor)` (modelloader.cpp).
pub(crate) const QUEUE_OBJECT_FILES: u32 = 0x0044_4d40;
/// `(object)`: an index into the animation-group table at `0118a838`
/// (modelloader.cpp).
pub(crate) const OBJECT_GROUP_INDEX: u32 = 0x0044_6390;
/// The table of animation-group words `OBJECT_GROUP_INDEX` indexes.
pub(crate) const OBJECT_GROUP_TABLE: u32 = 0x0118_a838;
/// `(loader, kf list, 1, queued file, 0)` (modelloader.cpp).
pub(crate) const QUEUE_KF_FILES: u32 = 0x0044_6500;
/// `ModelLoader::BuildKFFileList` (Xbox PDB), `(loader, model, 1, 0, group)`.
pub(crate) const BUILD_KF_FILE_LIST: u32 = 0x0044_7330;
/// A `BSSimpleList`'s scalar deleting destructor `(list, 1)` (also used
/// on the KF file list).
pub(crate) const LIST_DELETE: u32 = 0x0047_02f0;
/// `Animation::GroupLoaded` (Xbox PDB), `(animation, group)`.
pub(crate) const ANIMATION_GROUP_LOADED: u32 = 0x0049_4710;
/// `(animation)`: the first word of the animation's +0xD8.
pub(crate) const ANIMATION_HAS_DATA: u32 = 0x0049_6940;
/// `TESObjectREFR::GetModel` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_GET_MODEL: u32 = 0x0057_15d0;
/// `TESAnimGroup::AnimGroup` (Xbox PDB), cdecl `(0, group, 0x18, 0)`:
/// an animation-group word.
pub(crate) const ANIM_GROUP: u32 = 0x005f_2370;
/// `BGSLoadGameBuffer::LoadFormID` (Xbox PDB), `(buffer)`.
pub(crate) const LOAD_FORM_ID: u32 = 0x0086_48a0;
/// Reads bytes from the load buffer `(buffer, data, size)`.
pub(crate) const LOAD_DATA: u32 = 0x0086_4980;
/// Looks a form up by its id (cdecl, `(id)`; tesform.cpp).
pub(crate) const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (cdecl, `(object, 0, source type, target type, 0)`).
pub(crate) const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptor of `TESForm`.
pub(crate) const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The RTTI type descriptor of `TESBoundObject`.
pub(crate) const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
/// `(reference)`: its extra data list (tesscriptfunctions.cpp).
pub(crate) const REFERENCE_EXTRA_LIST: u32 = 0x005d_43c0;
/// `ExtraDataList::GetContainerChanges` (Xbox PDB), `(list)`.
pub(crate) const GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
/// `(changes, object, index)`: the extra list with a save index
/// (inventorychanges.cpp).
pub(crate) const EXTRA_LIST_FROM_INDEX: u32 = 0x004d_4480;
/// Releases an `NiPointer` member `(pointer)`.
pub(crate) const POINTER_RELEASE: u32 = 0x0045_cec0;
/// The `TESDataHandler` singleton pointer.
pub(crate) const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The `BGSSaveLoadGame` singleton pointer (`BGSSaveLoadGame::Create`).
pub(crate) const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// `(save/load game)`: bit 1 of its word at +0x244.
pub(crate) const SAVE_LOAD_FLAG_2: u32 = 0x0042_ce10;
/// `TESObjectREFR::SetMarkerReserved` (Xbox PDB), `(reference, slot,
/// reserved)`.
pub(crate) const SET_MARKER_RESERVED: u32 = 0x0056_8150;

pub(crate) fn word(e: &Engine, object: u32, offset: u32) -> u32 {
    e.mem.u32(object.wrapping_add(offset))
}

pub(crate) fn byte(e: &Engine, object: u32, offset: u32) -> u8 {
    e.mem.u8(object.wrapping_add(offset))
}
/// `MiddleHighProcess`'s vtable (RTTI `.?AVMiddleHighProcess@@`).
pub(crate) const MIDDLE_HIGH_PROCESS_VTABLE: u32 = 0x0108_904c;
/// `MiddleLowProcess`'s constructor `(process)` (`0092c950`).
pub(crate) const MIDDLE_LOW_CONSTRUCT: u32 = 0x0092_c950;
/// `MiddleLowProcess`'s destructor `(process)` (middlelowprocess.cpp).
pub(crate) const MIDDLE_LOW_DESTRUCT: u32 = 0x0092_ca00;
/// A `BSSimpleList`'s constructor `(list)` (playercharacter.cpp).
pub(crate) const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
/// A `BSSimpleList`'s destructor `(list)`.
pub(crate) const LIST_DESTRUCT: u32 = 0x0046_ffb0;
/// Empties a `BSSimpleList` `(list)`.
pub(crate) const LIST_CLEAR: u32 = 0x0047_0470;
/// Removes a `BSSimpleList`'s head `(list)`.
pub(crate) const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// `ActorPackage`'s constructor `(package)`.
pub(crate) const ACTOR_PACKAGE_CONSTRUCT: u32 = 0x008c_5e20;
/// `ActorPackage`'s destructor `(package)`.
pub(crate) const ACTOR_PACKAGE_DESTRUCT: u32 = 0x008c_5e70;
/// `ActorPackage::Clear` (Xbox PDB), `(package)`.
pub(crate) const ACTOR_PACKAGE_CLEAR: u32 = 0x008c_5ef0;
/// An `NiPointer` constructor `(pointer, value)`.
pub(crate) const POINTER_INIT: u32 = 0x0063_3c90;
/// An `NiPointer` assignment `(pointer, value)` (`0066b0d0`).
pub(crate) const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `FurnitureMark`'s constructor `(mark, 0xff)` (tesfurniture.cpp).
pub(crate) const FURNITURE_MARK_CONSTRUCT: u32 = 0x0050_9890;
/// `FurnitureMark::SetHeading` (Xbox PDB), `(mark, heading)`.
pub(crate) const FURNITURE_MARK_SET_HEADING: u32 = 0x00c5_4550;
/// Stores a byte at +0x0E `(object, value)` (tesobjectrefr.cpp).
pub(crate) const SET_BYTE_E: u32 = 0x0056_8ab0;
/// Copies three words `(destination, source)` (combatgroup.cpp).
pub(crate) const COPY_POINT: u32 = 0x0098_ddd0;
/// The point `COPY_POINT` copies into the furniture marker.
pub(crate) const FURNITURE_MARK_ORIGIN: u32 = 0x011f_426c;
/// `CachedValues`' constructor `(values)` (0x48 bytes).
pub(crate) const CACHED_VALUES_CONSTRUCT: u32 = 0x0086_7510;
/// `MiddleHighProcess::SetCurrentSpell` (Xbox PDB), `(process, spell)`.
pub(crate) const SET_CURRENT_SPELL: u32 = 0x008d_8140;
/// `MiddleHighProcess::SetDesiredTarget` (Xbox PDB), `(process, target)`.
pub(crate) const SET_DESIRED_TARGET: u32 = 0x008d_8180;
/// `memset` (cdecl, `(destination, value, size)`).
pub(crate) const MEMSET: u32 = 0x0040_3d30;
/// The `BSCloneReserver` pointer assignment `(pointer, value)`
/// (`0092c8b0`, this unit).
pub(crate) const CLONE_RESERVER_ASSIGN: u32 = 0x0092_c8b0;
/// The `BSCloneReserver` pointer destructor `(pointer)` (`0092c890`, this
/// unit).
pub(crate) const CLONE_RESERVER_RELEASE: u32 = 0x0092_c890;
/// `NiPointer<QueuedFile>`'s destructor `(pointer)`.
pub(crate) const QUEUED_FILE_POINTER_RELEASE: u32 = 0x0044_cbf0;
/// Stores a word at +0x28 `(object, value)` (testopicinfo.cpp).
pub(crate) const SET_WORD_28: u32 = 0x0061_cc40;
/// -1.0, the initial `fPackageIdleTimer`.
pub(crate) const MINUS_ONE: u32 = 0x0101_2054;
/// `ItemChange`'s scalar deleting destructor `(item, 1)` (modelloader.cpp).
pub(crate) const ITEM_CHANGE_DELETE: u32 = 0x0044_59e0;
/// `(process)`: the run-once package's package (the first word of +0xE4).
pub(crate) const RUN_ONCE_PACKAGE: u32 = 0x008d_83e0;
/// The `TESSaveLoadGame` singleton pointer.
pub(crate) const TES_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// `(save/load game)`: always false (tesactorbasedata.cpp).
pub(crate) const ALWAYS_FALSE: u32 = 0x0047_c850;
/// `TESSaveLoadGame::DeleteForm` (Xbox PDB), `(save/load game, form)`.
pub(crate) const DELETE_FORM: u32 = 0x0085_a2e0;
/// `MiddleHighProcess::ClearRunOncePackage` (Xbox PDB, this unit), `(process)`.
pub(crate) const CLEAR_RUN_ONCE_PACKAGE: u32 = 0x0091_ee70;
/// `MiddleHighProcess::SetAnimation` (Xbox PDB, this unit), `(process,
/// animation)`.
pub(crate) const SET_ANIMATION: u32 = 0x0091_fe80;
/// `(arrow)`: run on each attached arrow when the process goes.
pub(crate) const ARROW_RELEASE: u32 = 0x008d_0240;
/// `LipSynchAnim`'s scalar deleting destructor `(anim, 1)` (the map's
/// `LipSynchAnim::~LipSynchAnim`).
pub(crate) const LIP_SYNCH_ANIM_DELETE: u32 = 0x004d_5850;
/// `ActorPackage::MoveTo` (Xbox PDB), `(package, destination)`.
pub(crate) const ACTOR_PACKAGE_MOVE_TO: u32 = 0x008c_6130;
/// `Animation::ClearGroup` (Xbox PDB), `(animation, group, blend)`.
pub(crate) const ANIMATION_CLEAR_GROUP: u32 = 0x0049_6080;
/// Adds the value at `item` to a `BSSimpleList` `(list, item)`.
pub(crate) const LIST_ADD: u32 = 0x005a_e3d0;
/// `NiPointer<QueuedFile>` assignment from another pointer `(pointer,
/// other)`.
pub(crate) const QUEUED_FILE_POINTER_COPY: u32 = 0x0092_c820;
/// The `BSCloneReserver` pointer assignment from another pointer
/// `(pointer, other)` (`0092c900`, this unit).
pub(crate) const CLONE_RESERVER_COPY: u32 = 0x0092_c900;
/// `NiPointer<PathingDebugGeometryData>::operator=` (Xbox PDB; here on
/// the character controller pointer), `(pointer, other)`.
pub(crate) const CONTROLLER_POINTER_COPY: u32 = 0x006e_5cc0;
/// `TESObjectREFR::SetTargeted` (Xbox PDB), `(reference, targeted)`.
pub(crate) const SET_TARGETED: u32 = 0x0056_4db0;
/// `memcpy` wrapper (cdecl, `(destination, source, size)`).
pub(crate) const MEMCPY: u32 = 0x0040_1460;
/// An empty function `(form)` (tesform.cpp).
pub(crate) const EMPTY_FUNCTION: u32 = 0x0048_3710;
/// `(process, flag)`: sets or clears flag 0x40 of the process
/// (`008d7e00`; lowprocess.cpp).
pub(crate) const SET_PROCESS_FLAG_40: u32 = 0x0090_ac20;
/// Whether a queued file has finished `(file)` (modelloader.cpp).
pub(crate) const QUEUED_FILE_DONE: u32 = 0x0043_caa0;
/// Stores a form's type byte (+0x04), `(form, type)`.
pub(crate) const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// `Actor::EquipObject` (Xbox PDB), `(actor, object, count, extra list,
/// now, force, sounds)`.
pub(crate) const ACTOR_EQUIP_OBJECT: u32 = 0x0088_c830;
/// `Actor::UnEquipObject` (Xbox PDB), `(actor, object, count, extra list,
/// force, calling, sounds)`.
pub(crate) const ACTOR_UNEQUIP_OBJECT: u32 = 0x0088_d7d0;
/// `Actor::SetBlock` (Xbox PDB), `(actor, block)`.
pub(crate) const ACTOR_SET_BLOCK: u32 = 0x0089_4cc0;
/// `Actor::GetCurrentWeapon` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_GET_CURRENT_WEAPON: u32 = 0x008a_1710;
/// `Actor::GetAnimAction` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_GET_ANIM_ACTION: u32 = 0x008a_7570;
/// `Animation::AddAnimationsFromList` (Xbox PDB), `(animation, list)`.
pub(crate) const ANIMATION_ADD_FROM_LIST: u32 = 0x0049_0400;
/// The task manager singleton pointer (`this` of
/// `BSTaskManager::TryCancelTask`).
pub(crate) const TASK_MANAGER: u32 = 0x0120_2d98;
/// `BSTaskManager<__int64>::TryCancelTask` (Xbox PDB), `(manager, task,
/// 0)`.
pub(crate) const TRY_CANCEL_TASK: u32 = 0x0052_8870;
/// Removes the value at `item` from a `BSSimpleList` `(list, item)`
/// (highprocess.cpp).
pub(crate) const LIST_REMOVE: u32 = 0x0090_5330;
/// Appends the value at `item` to a `BSSimpleList` `(list, item)`
/// (highprocess.cpp).
pub(crate) const LIST_APPEND: u32 = 0x0090_5820;
/// A debug scope guard's constructor `(guard, 0x32, 1, file, line)` and
/// destructor `(guard)`.
pub(crate) const SCOPE_ENTER: u32 = 0x0040_4eb0;
pub(crate) const SCOPE_LEAVE: u32 = 0x0040_4ee0;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout\ai\MiddleHighProcess.cpp"`.
pub(crate) const SOURCE_FILE: u32 = 0x0108_98c0;
/// The RTTI type descriptor of `TESNPC`.
pub(crate) const TYPE_TES_NPC: u32 = 0x0118_3a1c;
/// The RTTI type descriptor of `TESCreature`.
pub(crate) const TYPE_TES_CREATURE: u32 = 0x0118_3a00;
/// A package's type (the signed byte at +0x20), `(package)`.
pub(crate) const PACKAGE_TYPE: u32 = 0x0041_ca90;
/// Whether bit 0x200000 of a package's flags (+0x1C) is set `(package)`.
pub(crate) const PACKAGE_FLAG_200000: u32 = 0x0044_1b00;
/// `(npc, actor, a, b, c, 1)`: an NPC's default outfit on `actor`
/// (tesnpc.cpp).
pub(crate) const NPC_INIT_DEFAULT_WORN: u32 = 0x0060_47c0;
/// `TESCreature::InitDefaultWorn` (Xbox PDB), `(creature, actor, a, b, 1)`.
pub(crate) const CREATURE_INIT_DEFAULT_WORN: u32 = 0x005f_9e00;
/// The player character singleton pointer.
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
/// `ItemChange::HasModEffectActive_ov2` (Xbox PDB), `(item, effect)`.
pub(crate) const ITEM_CHANGE_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
/// `(actor)`: with a process (+0x68), `00884940` with 0x2000 and 0x1000
/// (actor.cpp).
pub(crate) const ACTOR_UPDATE_DRAWN_FLAGS: u32 = 0x0088_4f80;
/// `TESPackage::GetLocationReference` (Xbox PDB), `(package, actor)`.
pub(crate) const PACKAGE_GET_LOCATION_REFERENCE: u32 = 0x0067_6140;
/// `TESObjectREFR::IsFurniture` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_IS_FURNITURE: u32 = 0x0056_8680;
/// Two form pointers `ProcessActivate` compares the target's base form
/// with.
pub(crate) const ACTIVATE_FORM_A: u32 = 0x011c_a248;
pub(crate) const ACTIVATE_FORM_B: u32 = 0x011c_a244;
/// `(reference)`: `00418460` on its extra data list (the door teleport
/// data the door paths read; tesobjectrefr.cpp).
pub(crate) const REFERENCE_DOOR_TELEPORT: u32 = 0x0056_8e50;
/// `TESObjectREFR::GetLinkedDoorTeleportPosition` (Xbox PDB),
/// `(reference)`: a pointer to three floats.
pub(crate) const REFERENCE_DOOR_POSITION: u32 = 0x0056_8fa0;
/// `(point, out, other)`: `out = point - other` (three floats).
pub(crate) const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// `(point)`: its length (`ST0`; tes.cpp).
pub(crate) const POINT_LENGTH: u32 = 0x0045_7990;
/// `(setting)`: the address of a game setting's value.
pub(crate) const SETTING_VALUE: u32 = 0x0043_d4d0;
/// The integer game setting `ProcessActivate` compares the door distance
/// with.
pub(crate) const DOOR_DISTANCE_SETTING: u32 = 0x011c_de98;
/// `TESObjectREFR::GetMarkerUsed` (Xbox PDB), `(reference, index, 1)`.
pub(crate) const REFERENCE_GET_MARKER_USED: u32 = 0x0056_7f80;
/// `Actor::IsPathingComplete` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_IS_PATHING_COMPLETE: u32 = 0x008b_3bb0;
/// `TESObjectREFR::GetWorldSpace` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
/// The word at +0x40 of a reference (its cell), `(reference)`.
pub(crate) const REFERENCE_CELL: u32 = 0x008d_6f30;
/// `TESObjectREFR::GetClosestFreeMarker` (Xbox PDB), `(reference, point,
/// 1, 1, mark, index out, 1)`.
pub(crate) const REFERENCE_GET_CLOSEST_FREE_MARKER: u32 = 0x0056_86b0;
/// `Calendar::GetHour` (Xbox PDB), `(calendar)`.
pub(crate) const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
/// The `Calendar` object (its address).
pub(crate) const CALENDAR: u32 = 0x011d_e7b8;
/// The float at +0x20 of an object (`ST0`), `(object)`.
pub(crate) const FLOAT_20: u32 = 0x007d_f1f0;
/// A global's value (`ST0`; the engine map's folded name
/// `BSMultiBoundCapsule::QMultiBoundRadius`), `(global)`.
pub(crate) const GLOBAL_VALUE: u32 = 0x0052_6ac0;
/// `MobileObject::GetCurrentProcessType` (Xbox PDB), `(actor)`.
pub(crate) const GET_CURRENT_PROCESS_TYPE: u32 = 0x0093_1850;
/// `MobileObject::GetDesiredProcessLevel` (Xbox PDB), `(actor)`.
pub(crate) const GET_DESIRED_PROCESS_LEVEL: u32 = 0x0093_34b0;
/// Whether bit 2 of a package's flags (+0x1C) is set, `(package)`.
pub(crate) const PACKAGE_FLAG_4: u32 = 0x0067_efd0;
/// `MiddleHighProcess::AlignToFurnitureAndAddPostAnimSitSleep` (Xbox PDB,
/// this unit), `(process, actor)`.
pub(crate) const ALIGN_TO_FURNITURE: u32 = 0x0092_1350;
/// `TESObjectREFR::Activate` (Xbox PDB), `(reference, actor, a, object,
/// 1)`.
pub(crate) const REFERENCE_ACTIVATE: u32 = 0x0057_3170;
/// `TESObjectREFR::RunScript` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_RUN_SCRIPT: u32 = 0x0056_5870;
/// The acquire object's scalar deleting destructor `(object, 1)`.
pub(crate) const ACQUIRE_OBJECT_DELETE: u32 = 0x007b_3fa0;
/// `CombatController::IsActoraCombatTarget` (Xbox PDB), `(controller,
/// actor)`.
pub(crate) const IS_COMBAT_TARGET: u32 = 0x0097_fa10;
/// `(player, actor)`: a signed count `EnterCombat` requires positive
/// before adding the actor to the player's combat list.
pub(crate) const PLAYER_COMBAT_STANDING: u32 = 0x008a_8230;
/// `PlayerCharacter::AddActorToPlayerCombatList` (Xbox PDB), `(player,
/// actor)`.
pub(crate) const ADD_TO_PLAYER_COMBAT_LIST: u32 = 0x0093_a690;
/// `LowProcess::EnterCombat` (Xbox PDB), 13 words after the process.
pub(crate) const LOW_PROCESS_ENTER_COMBAT: u32 = 0x0090_dc10;
/// `(actor)`: whether `004f8960` gives 5 (extradataobjects.cpp).
pub(crate) const ACTOR_STATE_IS_5: u32 = 0x0043_7bf0;
/// `(actor)`: whether `004f8960` gives 3 (extradataobjects.cpp).
pub(crate) const ACTOR_STATE_IS_3: u32 = 0x0043_7bd0;
/// The object `008d0300` is called on.
pub(crate) const COMBAT_CHECK_OBJECT: u32 = 0x011f_1958;
/// `(object, actor, target)`: always false (baseprocess.cpp).
pub(crate) const ALWAYS_FALSE_2: u32 = 0x008d_0300;
/// `PlayerCharacter::GetNumberActorsInCombat` (Xbox PDB), `(player)`.
pub(crate) const GET_NUMBER_ACTORS_IN_COMBAT: u32 = 0x0095_3c20;
/// The integer game setting the player's combat count is compared with.
pub(crate) const COMBAT_LIMIT_SETTING: u32 = 0x011c_cffc;
/// A reference's byte at +0x14D, `(reference)`.
pub(crate) const REFERENCE_BYTE_14D: u32 = 0x005a_2030;
/// `(actor)`: `005f0ba0` on the actor's `004181e0` (actor.cpp).
pub(crate) const ACTOR_0087F3B0: u32 = 0x0087_f3b0;
/// `Actor::SwimsOnly` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_SWIMS_ONLY: u32 = 0x0087_f570;
/// `TESPackage::IsInterruptPackage` (Xbox PDB), `(package)`.
pub(crate) const PACKAGE_IS_INTERRUPT: u32 = 0x0067_8610;
/// `ExtraDataList::GetPackageExtra` (Xbox PDB), `(list)`.
pub(crate) const GET_PACKAGE_EXTRA: u32 = 0x0041_cb10;
/// Whether bit 0x400000 of a package's flags (+0x1C) is set, `(package)`.
pub(crate) const PACKAGE_FLAG_400000: u32 = 0x0067_a3f0;
/// `(package, actor)`: the package's radius as an unsigned integer
/// (package.cpp).
pub(crate) const PACKAGE_RADIUS: u32 = 0x0067_6280;
/// 1.0 (a double).
pub(crate) const ONE_DOUBLE: u32 = 0x0101_2070;
/// 600.0, the radius used below 1.0.
pub(crate) const DEFAULT_RADIUS: u32 = 0x0101_786c;
/// `(reference, point)`: its distance to the point (`ST0`;
/// tesobjectrefr.cpp).
pub(crate) const REFERENCE_DISTANCE_TO: u32 = 0x0057_2380;
/// A reference's byte at +0x104, `(reference)` (animation.cpp).
pub(crate) const REFERENCE_BYTE_104: u32 = 0x0049_3bb0;
/// `(actor)`: an item change built for the actor (actor.cpp; `ProcessEscort`
/// reads its first extra list and form, then deletes it).
pub(crate) const ACTOR_ITEM_CHANGE: u32 = 0x008a_2d40;
/// The word at +0x0C of an object, `(object)`.
pub(crate) const WORD_C: u32 = 0x0084_e3a0;
/// `(reference, form)`: with a container, `004cfe20` on its inventory changes.
pub(crate) const REFERENCE_INVENTORY_TEST: u32 = 0x0057_5450;
/// The RTTI type descriptor of `TESObjectREFR`.
pub(crate) const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// The RTTI type descriptor of `Actor`.
pub(crate) const TYPE_ACTOR: u32 = 0x0118_46d4;
/// `TESPackage::GetIsCreated` (Xbox PDB), `(package)`.
pub(crate) const PACKAGE_GET_IS_CREATED: u32 = 0x0067_4d40;
/// Bit 0 of a cell's byte at +0x24, `(cell)`.
pub(crate) const CELL_FLAG: u32 = 0x0042_5fd0;
/// `(setting)`: the address of a float game setting's value.
pub(crate) const FLOAT_SETTING_VALUE: u32 = 0x0040_3e20;
/// The float game settings `ProcessEscort` reads: the distance when the
/// actor's cell has `CELL_FLAG`, and the factor on the package's
/// distance.
pub(crate) const ESCORT_CELL_DISTANCE_SETTING: u32 = 0x011c_dbac;
pub(crate) const ESCORT_DISTANCE_FACTOR_SETTING: u32 = 0x011c_d82c;
/// 0.0 (a double).
pub(crate) const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The word at +0x2C of a package (its location data), `(package)`.
pub(crate) const PACKAGE_LOCATION: u32 = 0x0055_b980;
/// `ExtraDataList::GetReferencePointer` (Xbox PDB), `(list)`.
pub(crate) const GET_REFERENCE_POINTER: u32 = 0x0041_c8d0;
/// `PackageLocation::GetLocReference` (Xbox PDB), `(location)`.
pub(crate) const LOCATION_GET_REFERENCE: u32 = 0x0067_f390;
/// `TESObjectREFR::HasContainer` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_HAS_CONTAINER: u32 = 0x0055_d310;
/// `TESPackage::GetInitialTargetCount` (Xbox PDB), `(package)`.
pub(crate) const PACKAGE_GET_INITIAL_TARGET_COUNT: u32 = 0x0067_2930;
/// `(actor, form, extra list, container, count, owner)`, actor.cpp.
pub(crate) const ACTOR_ITEM_TO_CONTAINER: u32 = 0x0089_2e90;
/// `MobileObject::GetCurrentPackage` (Xbox PDB), `(actor)`.
pub(crate) const MOBILE_GET_CURRENT_PACKAGE: u32 = 0x0093_44a0;
/// `TESPackage::GetLocationCoord` (Xbox PDB), `(package, out, actor)`.
pub(crate) const PACKAGE_GET_LOCATION_COORD: u32 = 0x0067_5de0;
/// `TESPackage::GetLocationWorld` (Xbox PDB), `(package, actor)`.
pub(crate) const PACKAGE_GET_LOCATION_WORLD: u32 = 0x0067_5a50;
/// `TESPackage::GetLocationCell` (Xbox PDB), `(package, actor)`.
pub(crate) const PACKAGE_GET_LOCATION_CELL: u32 = 0x0067_5c20;
/// `Actor::EndMovement` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_END_MOVEMENT: u32 = 0x0087_faa0;
/// 3600.0, the seconds `ProcessAccompanyOneHour` passes.
pub(crate) const ACCOMPANY_SECONDS: u32 = 0x0108_4838;
/// `MiddleHighProcess::FindBedChairs` (Xbox PDB, this unit), `(process,
/// actor, 0, 0)`.
pub(crate) const FIND_BED_CHAIRS: u32 = 0x0092_2670;
/// A `BSSimpleList`'s item count `(list)` (the engine map's folded name
/// `VATS::GetCount`).
pub(crate) const LIST_COUNT: u32 = 0x005a_e380;
/// `TryEnterCriticalSection` wrapper, `(section)`.
pub(crate) const TRY_ENTER_LOCK: u32 = 0x0044_b130;
/// `LeaveCriticalSection` wrapper, `(section)`.
pub(crate) const LEAVE_LOCK: u32 = 0x0082_f1f0;
/// The critical section `ProcessSleep` and `ProcessEat` take furniture
/// under.
pub(crate) const FURNITURE_LOCK: u32 = 0x011e_043c;
/// `MiddleHighProcess::ClearFurnitureMarker` (Xbox PDB, this unit),
/// `(process)`.
pub(crate) const CLEAR_FURNITURE_MARKER: u32 = 0x0092_c680;
/// `TESObjectREFR::GetOwner` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
/// A random number (no arguments; `00476c00`, `00476be0`).
pub(crate) const RANDOM: u32 = 0x0048_7f50;
/// `Actor::GetBestFoodItem` (Xbox PDB), `(actor)`: an item change.
pub(crate) const ACTOR_GET_BEST_FOOD_ITEM: u32 = 0x0089_1d30;
/// `Actor::Eat` (Xbox PDB), `(actor, form, extra list, 1)`.
pub(crate) const ACTOR_EAT: u32 = 0x008c_1de0;
/// `(actor)`: slot 0x20 of the actor's object at +0x190 (0 without one).
pub(crate) const ACTOR_MOVEMENT_FLAGS: u32 = 0x0088_46e0;
/// `Actor::ClearMoveMode` (Xbox PDB), `(actor, flags)`.
pub(crate) const ACTOR_CLEAR_MOVE_MODE: u32 = 0x008b_3a80;
/// `MobileObject::IsinDialogue` (Xbox PDB), `(actor)`.
pub(crate) const MOBILE_IS_IN_DIALOGUE: u32 = 0x0093_36c0;
/// `Actor::IsAlarmed` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_IS_ALARMED: u32 = 0x008a_61b0;
/// `Actor::IsRunningRunOnce` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_IS_RUNNING_RUN_ONCE: u32 = 0x0088_1570;
/// `_ftol2`: the `ST0` value (a leading `f64`) truncated to an integer.
pub(crate) const FTOL: u32 = 0x00ec_62c0;
/// `LowProcess::CheckforNewPackage` (Xbox PDB), `(process, actor, force)`.
pub(crate) const LOW_PROCESS_CHECKFOR_NEW_PACKAGE: u32 = 0x0090_a1a0;
/// Whether `bits` of the player's byte at +0x680 are set, `(player, bits)`.
pub(crate) const PLAYER_FLAGS_680: u32 = 0x005a_03f0;
/// The RTTI type descriptor of `TESPackage`.
pub(crate) const TYPE_TES_PACKAGE: u32 = 0x0118_46a0;
/// The RTTI type descriptor of `TrespassPackage`.
pub(crate) const TYPE_TRESPASS_PACKAGE: u32 = 0x011a_3328;
/// The RTTI type descriptor of `BaseProcess`.
pub(crate) const TYPE_BASE_PROCESS: u32 = 0x0118_a6b8;
/// The RTTI type descriptor of `HighProcess`.
pub(crate) const TYPE_HIGH_PROCESS: u32 = 0x0118_a6d4;
/// The RTTI type descriptor of `Character`.
pub(crate) const TYPE_CHARACTER: u32 = 0x011a_0f14;
/// `TESObjectREFR::GetDistanceFromReference` (Xbox PDB), `(reference,
/// other, 0, 0)` (`ST0`).
pub(crate) const REFERENCE_GET_DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
/// 200.0 (a double): beyond it `ProcessPursue` follows instead.
pub(crate) const PURSUE_FOLLOW_DISTANCE: u32 = 0x0101_79e0;
/// `(actor, x, y, z, 0)` (actor.cpp).
pub(crate) const ACTOR_CALL_008BB520: u32 = 0x008b_b520;
/// The word at +0x84 of a package, `(package)`.
pub(crate) const PACKAGE_WORD_84: u32 = 0x004f_d3c0;
/// The float at +0x80 of a package (`ST0`), `(package)`.
pub(crate) const PACKAGE_FLOAT_80: u32 = 0x0064_4790;
/// Adds to the float at +0x80 of a package, `(package, value)`.
pub(crate) const PACKAGE_ADD_FLOAT_80: u32 = 0x008d_b4c0;
/// `(reference, actor, 0, -1)` (actor.cpp).
pub(crate) const ACTOR_CALL_008C0EC0: u32 = 0x008c_0ec0;
/// The float at +0x0C of an object (`ST0`), `(object)`.
pub(crate) const FLOAT_C: u32 = 0x0084_d030;
/// The global time data whose +0x0C is the seconds passed this frame.
pub(crate) const GLOBAL_TIME_DATA: u32 = 0x011f_6394;
/// -1.0 (a double).
pub(crate) const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
/// The float game setting `ProcessPursue` compares the package's +0x80
/// with.
pub(crate) const PURSUE_TIME_SETTING: u32 = 0x011c_d2c4;
/// `PlayerCharacter::IsSleepingorResting` (Xbox PDB), `(player)`.
pub(crate) const PLAYER_IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
/// Stores the player's +0x654 and byte +0x658, `(player, word, byte)`.
pub(crate) const PLAYER_SET_654: u32 = 0x005c_1a00;
/// An actor's byte at +0x7C4, `(actor)`.
pub(crate) const ACTOR_BYTE_7C4: u32 = 0x008a_08c0;
/// The RTTI type descriptor of `FleePackage`.
pub(crate) const TYPE_FLEE_PACKAGE: u32 = 0x0118_c6f4;
/// `FleePackage::AddAvoidedRef` (Xbox PDB), `(package, actor)`.
pub(crate) const FLEE_ADD_AVOIDED_REF: u32 = 0x009f_1310;
/// `MagicItem::IsLoaded` (Xbox PDB), `(item)`.
pub(crate) const MAGIC_ITEM_IS_LOADED: u32 = 0x0040_b470;
/// `MagicItem::IsLoading` (Xbox PDB), `(item)`.
pub(crate) const MAGIC_ITEM_IS_LOADING: u32 = 0x0040_b6b0;
/// `MagicItem::Preload` (Xbox PDB), `(item, 0)`.
pub(crate) const MAGIC_ITEM_PRELOAD: u32 = 0x0040_a420;
/// `MagicItem::Unload` (Xbox PDB), `(item, 0)`.
pub(crate) const MAGIC_ITEM_UNLOAD: u32 = 0x0040_b800;
/// `MagicCaster::CastSpell` (Xbox PDB), `(caster, spell, target, 0)`.
pub(crate) const MAGIC_CASTER_CAST_SPELL: u32 = 0x0081_5480;
/// `(package, process)` (fleepackage.cpp).
pub(crate) const FLEE_UPDATE: u32 = 0x009f_1830;
/// `PackageTarget::GetTargReference` (Xbox PDB), `(target)`.
pub(crate) const PACKAGE_TARGET_GET_REFERENCE: u32 = 0x0068_0020;
/// The float at +0x90 of a package (`ST0`), `(package)`.
pub(crate) const FLEE_FLOAT_90: u32 = 0x006c_a4e0;
/// Adds to the float at +0x90 of a package, `(package, value)`.
pub(crate) const FLEE_ADD_FLOAT_90: u32 = 0x0089_8250;
/// Stores the byte at +0x94 of a package, `(package, value)`.
pub(crate) const FLEE_SET_BYTE_94: u32 = 0x0081_0530;
/// `FleePackage::GetClosestAvoidedRef` (Xbox PDB), `(package, actor)`.
pub(crate) const FLEE_GET_CLOSEST_AVOIDED_REF: u32 = 0x009f_1210;
/// The float game setting `ProcessFlee` compares the package's +0x90
/// with.
pub(crate) const FLEE_TIME_SETTING: u32 = 0x011c_d348;
/// The float game settings for the flee distance (cells with `CELL_FLAG`,
/// and the others).
pub(crate) const FLEE_NEAR_CELL_SETTING: u32 = 0x011c_e570;
pub(crate) const FLEE_NEAR_SETTING: u32 = 0x011c_f998;
/// The word at +0xA4 of a package (`ProcessFlee` paths to it when set), `(package)`.
pub(crate) const FLEE_DOOR: u32 = 0x005e_3fc0;
/// `FleePackage::FindTeleportDoor` (Xbox PDB), `(package, actor, avoided)`.
pub(crate) const FLEE_FIND_TELEPORT_DOOR: u32 = 0x009f_1140;
/// `PathingRequestFlee::PathingRequestFlee` (Xbox PDB), `(request)`.
pub(crate) const PATHING_REQUEST_FLEE_CONSTRUCT: u32 = 0x006e_5390;
/// Calls on the pathing request, each `(request, value)`: `006e29f0` with
/// the actor; stores at +0x90 (and 1 at +0xA0), the byte +0x98, +0x74,
/// +0xB0; `006d61e0` (through `006dadb0`); the goal location assignment
/// (`PathingLocation::operator=`).
pub(crate) const PATHING_REQUEST_FROM_ACTOR: u32 = 0x006e_29f0;
pub(crate) const PATHING_REQUEST_SET_90: u32 = 0x006e_2bb0;
pub(crate) const PATHING_REQUEST_SET_98: u32 = 0x006e_2b50;
pub(crate) const PATHING_REQUEST_SET_74: u32 = 0x006d_3b00;
pub(crate) const PATHING_REQUEST_006D61E0: u32 = 0x006d_61e0;
pub(crate) const PATHING_REQUEST_SET_B0: u32 = 0x0050_7610;
pub(crate) const PATHING_REQUEST_SET_LOCATION: u32 = 0x006d_1bc0;
/// `(request)`: `006d2c00` on the request (highprocess.cpp).
pub(crate) const PATHING_REQUEST_008DF000: u32 = 0x008d_f000;
/// The pathing request's destructor `(request)`.
pub(crate) const PATHING_REQUEST_DESTRUCT: u32 = 0x006d_ad70;
/// `(actor)`: the object whose +0x30 `ProcessFlee` asks (slot 0x28) for
/// the request's flag (extradatalist.cpp).
pub(crate) const ACTOR_EXTRA_OBJECT: u32 = 0x0041_81e0;
/// `(package)`: the value `ProcessFlee` passes to `006d61e0`
/// (fleepackage.cpp).
pub(crate) const FLEE_PATH_MODE: u32 = 0x009f_1440;
/// 1000.0, the value `ProcessFlee` passes to `00507610`.
pub(crate) const FLEE_PATH_RANGE: u32 = 0x0101_3974;
/// `PathingLocation::PathingLocation_ov3` (Xbox PDB), `(location, reference)`.
pub(crate) const PATHING_LOCATION_CONSTRUCT: u32 = 0x006d_cd70;
/// The pathing location's destructor `(location)`.
pub(crate) const PATHING_LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// `Actor::SetPathfindingFlee` (Xbox PDB), `(actor, request)`.
pub(crate) const ACTOR_SET_PATHFINDING_FLEE: u32 = 0x008b_b630;
/// Whether bit 0x10000 of a package's flags (+0x1C) is set, `(package)`.
pub(crate) const PACKAGE_FLAG_10000: u32 = 0x008a_6290;
/// `(player, actor)`: a test on the player
/// (playercharacter.cpp).
pub(crate) const PLAYER_TEST_00962720: u32 = 0x0096_2720;
/// `(player)`: a count of the player's (playercharacter.cpp).
pub(crate) const PLAYER_COUNT_00962620: u32 = 0x0096_2620;
/// The integer game setting that count is compared with.
pub(crate) const FOLLOW_COUNT_LIMIT_SETTING: u32 = 0x011c_dad0;
/// `(package, 0)` (package.cpp).
pub(crate) const PACKAGE_CALL_00674F30: u32 = 0x0067_4f30;
/// `TESPackage::GetPackageRadiusActorToRefTarget` (Xbox PDB), `(package,
/// actor, 0)` (`ST0`).
pub(crate) const PACKAGE_GET_RADIUS_TO_TARGET: u32 = 0x0067_87e0;
/// `PackageLocation::GetLocType` (Xbox PDB), `(location)`.
pub(crate) const LOCATION_GET_TYPE: u32 = 0x0067_8ca0;
/// The float game setting `ProcessFollow` compares how far the target
/// moved with.
pub(crate) const FOLLOW_MOVED_SETTING: u32 = 0x011c_d950;
/// `Actor::SetMoveMode` (Xbox PDB), `(actor, mode)`.
pub(crate) const ACTOR_SET_MOVE_MODE: u32 = 0x008b_39f0;
/// 5000.0, the search radius `ProcessTravel` passes.
pub(crate) const TRAVEL_SEARCH_RADIUS: u32 = 0x0103_0020;
/// 20.0, the radius of travel packages of type 5.
pub(crate) const TRAVEL_SMALL_RADIUS: u32 = 0x0101_7868;
/// `TESDataHandler::EnumReferencesCloseToPoint` (Xbox PDB), `(handler,
/// cell, point, radius, point, radius, callback, actor)`.
pub(crate) const ENUM_REFERENCES_CLOSE_TO_POINT: u32 = 0x0046_f280;
/// The two callbacks `ProcessTravel` passes to it (lowprocess.cpp).
pub(crate) const TRAVEL_SEARCH_CALLBACK_A: u32 = 0x0090_d480;
pub(crate) const TRAVEL_SEARCH_CALLBACK_B: u32 = 0x0090_d570;
/// `TESPackage::GetPackageRadiusActorToLocation` (Xbox PDB), `(package,
/// actor, 0)` (`ST0`).
pub(crate) const PACKAGE_GET_RADIUS_TO_LOCATION: u32 = 0x0067_8670;
/// Whether bit 0x20 / 0x100 of a package's flags (+0x1C) is set,
/// `(package)`.
pub(crate) const PACKAGE_FLAG_20: u32 = 0x0067_0f40;
pub(crate) const PACKAGE_FLAG_100: u32 = 0x0067_0f60;
/// `Actor::QueueUnEquipObject` (Xbox PDB), `(actor, form, 1, 0, 0, 0, 1)`.
pub(crate) const ACTOR_QUEUE_UNEQUIP_OBJECT: u32 = 0x0088_c790;
/// The RTTI type descriptor of `TESFurniture`.
pub(crate) const TYPE_TES_FURNITURE: u32 = 0x0118_a220;
/// A furniture marker's heading (its `u16` at +0x0C over 1000, `ST0`),
/// `(mark)`.
pub(crate) const MARK_HEADING: u32 = 0x0056_8650;
/// A furniture marker's byte at +0x0E, `(mark)`.
pub(crate) const MARK_BYTE_E: u32 = 0x0050_94b0;
/// `TESObjectREFR::GetScale` (Xbox PDB), `(reference)` (`ST0`).
pub(crate) const REFERENCE_GET_SCALE: u32 = 0x0056_7400;
/// `TESFurniture::GetMarkerTargetOffset` (Xbox PDB), `(furniture, out,
/// marker, scale)`.
pub(crate) const FURNITURE_GET_MARKER_TARGET_OFFSET: u32 = 0x0050_9920;
/// A rotation matrix from a heading, `(matrix, heading)`
/// (bgsdecalmanager.cpp).
pub(crate) const ROTATION_FROM_HEADING: u32 = 0x004a_0c90;
/// `out = matrix * point`, `(matrix, out, point)` (globalfunc.cpp).
pub(crate) const ROTATE_POINT: u32 = 0x004b_4500;
/// `TESObjectREFR::SetMarkerUsed` (Xbox PDB), `(reference, index, 1)`.
pub(crate) const REFERENCE_SET_MARKER_USED: u32 = 0x0056_8020;
/// `out = point + other`, `(point, out, other)`.
pub(crate) const POINT_ADD: u32 = 0x0043_9e90;
/// `(furniture, marker)`: a marker's angle (`ST0`).
pub(crate) const FURNITURE_MARKER_ANGLE: u32 = 0x0050_99c0;
/// `(mobile object, angle)`: its slot 0x2C4 with slot 0x2BC plus `angle`
/// (mobileobject.cpp).
pub(crate) const MOBILE_TURN_BY: u32 = 0x0093_1d30;
/// `Actor::GetFaceAnimationData` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_GET_FACE_ANIMATION_DATA: u32 = 0x008a_dcb0;
/// The address of a reference's +0x24, `(reference)`.
pub(crate) const REFERENCE_PLUS_24: u32 = 0x0043_0830;
/// The word at +0x18 of a package, `(package)`.
pub(crate) const PACKAGE_WORD_18: u32 = 0x0096_11e0;
/// `Procedure::GetProcedureCount` (Xbox PDB), cdecl `(procedure)`.
pub(crate) const PROCEDURE_GET_COUNT: u32 = 0x0096_a820;
/// The object `Update` passes to the empty function `00483710` at its
/// start and end.
pub(crate) const UPDATE_SCOPE_OBJECT: u32 = 0x011e_0460;
/// Whether `00450fd0` gives 3 for a cell, `(cell)` (tes.cpp).
pub(crate) const CELL_STATE_IS_3: u32 = 0x0045_0fb0;
/// cdecl `(actor, value)`: the new value of the process's byte +0x18A.
pub(crate) const BYTE_18A_UPDATE: u32 = 0x0080_ced0;
/// `(actor)` (actor.cpp), run when a new package was chosen.
pub(crate) const ACTOR_CALL_008A8F60: u32 = 0x008a_8f60;
/// The table of procedure tables (`011a3ff0[kind]` points at the
/// procedure values of one package kind, by procedure index).
pub(crate) const PROCEDURE_TABLES: u32 = 0x011a_3ff0;
/// `Script::SetActionFlag` (Xbox PDB), cdecl `(package, extra list,
/// flag)`.
pub(crate) const SCRIPT_SET_ACTION_FLAG: u32 = 0x005a_c750;
/// The address of a package's +0x38, `(package)`.
pub(crate) const PACKAGE_PLUS_38: u32 = 0x0041_d8a0;
/// `TESPackage::GetPatrolPackageData` (Xbox PDB), `(package)`.
pub(crate) const PACKAGE_GET_PATROL_DATA: u32 = 0x0067_5920;
/// The byte at +0x04 of the patrol data, `(data)`.
pub(crate) const PATROL_BYTE_4: u32 = 0x004f_1540;
/// `TESPackage::GetOncePerDay` (Xbox PDB), `(package)`.
pub(crate) const PACKAGE_GET_ONCE_PER_DAY: u32 = 0x0067_0f90;
/// `Calendar::GetDay` (Xbox PDB), `(calendar)`.
pub(crate) const CALENDAR_GET_DAY: u32 = 0x0086_7d60;
/// `Interface::GetTargetREFR` (Xbox PDB), no arguments (its result is not
/// used here).
pub(crate) const INTERFACE_GET_TARGET_REFR: u32 = 0x0070_3180;
/// `Actor::IsWaitingOnPath` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_IS_WAITING_ON_PATH: u32 = 0x008b_3bf0;
/// 2.0 (a double).
pub(crate) const TWO_DOUBLE: u32 = 0x0101_1590;
/// `PackageTarget::GetTargType` (Xbox PDB), `(target)`.
pub(crate) const TARGET_GET_TYPE: u32 = 0x0051_9b00;
/// `PackageTarget::GetTargObject` (Xbox PDB), `(target)`.
pub(crate) const TARGET_GET_OBJECT: u32 = 0x0068_0050;
/// `PackageTarget::GetTargObjectType` (Xbox PDB), `(target)`.
pub(crate) const TARGET_GET_OBJECT_TYPE: u32 = 0x0068_0080;
/// `TESPackage::SetNeverRun` (Xbox PDB), `(package, reference, 1)`.
pub(crate) const PACKAGE_SET_NEVER_RUN: u32 = 0x0067_4e70;
/// `(reference)`: `0041e410` on its extra data list (tesobjectrefr.cpp).
pub(crate) const REFERENCE_SELF_TARGET: u32 = 0x0056_9b80;
/// The address of a form list's +0x18 (its entries), `(list)`.
pub(crate) const FORM_LIST_ENTRIES: u32 = 0x0050_0940;
/// The RTTI type descriptor of `MagicItem`.
pub(crate) const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
/// `LowProcess::BuildMulitTargetObjectList` (Xbox PDB), `(process, actor,
/// location, type)`.
pub(crate) const BUILD_MULTI_TARGET_LIST: u32 = 0x0091_0e20;
/// An empty function taking one argument `(object, value)` (tes.cpp).
pub(crate) const EMPTY_FUNCTION_1: u32 = 0x0045_34f0;
/// The callback `SetTargetData` searches references with (lowprocess.cpp).
pub(crate) const ACQUIRE_SEARCH_CALLBACK: u32 = 0x0090_dd80;
/// `TESPackage::GetPackageSearchLocation` (Xbox PDB), `(package)`.
pub(crate) const PACKAGE_GET_SEARCH_LOCATION: u32 = 0x0067_2f20;
/// `TESPackage::GetSearchLocationRadius` (Xbox PDB), `(package, actor)`.
pub(crate) const PACKAGE_GET_SEARCH_RADIUS: u32 = 0x0067_58a0;
/// `TESPackage::GetSearchLocationCell` (Xbox PDB), `(package, actor)`.
pub(crate) const PACKAGE_GET_SEARCH_CELL: u32 = 0x0067_57e0;
/// `TESPackage::GetSearchLocationCoord` (Xbox PDB), `(package, out,
/// actor)`.
pub(crate) const PACKAGE_GET_SEARCH_COORD: u32 = 0x0067_5830;
/// `FLT_MAX`, the search radius in cells with `CELL_FLAG`.
pub(crate) const FLOAT_MAX: u32 = 0x0101_6970;
/// The float game setting of the default acquire search radius.
pub(crate) const ACQUIRE_RADIUS_SETTING: u32 = 0x011c_debc;
/// `TESPackage::GetAcquireRadius` (Xbox PDB), `(package, actor, out)`.
pub(crate) const PACKAGE_GET_ACQUIRE_RADIUS: u32 = 0x0067_28a0;
/// `TESPackage::GetShouldReserveTarget` (Xbox PDB), `(package)`.
pub(crate) const PACKAGE_GET_SHOULD_RESERVE_TARGET: u32 = 0x0067_8d00;
/// `ProcessLists::GetActorRefInHigh` (Xbox PDB), `(lists, form, 0)`.
pub(crate) const GET_ACTOR_REF_IN_HIGH: u32 = 0x0097_0a20;
/// The `ProcessLists` object (its address).
pub(crate) const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `TESObjectREFR::GetFirstFreeMarkerIndex` (Xbox PDB), `(reference, 0)`.
pub(crate) const REFERENCE_GET_FIRST_FREE_MARKER: u32 = 0x0056_82c0;
/// Stores the value at `item` as a list node's item when it is not null,
/// `(node, item)`.
pub(crate) const NODE_SET_ITEM: u32 = 0x0072_6c60;
/// Whether bit 0x100 / 0x400 / 0x200 of a package's `u16` at +0x24 is
/// set, `(package)` (highprocess.cpp).
pub(crate) const PACKAGE_FLAG2_100: u32 = 0x008e_30e0;
pub(crate) const PACKAGE_FLAG2_400: u32 = 0x008e_3120;
pub(crate) const PACKAGE_FLAG2_200: u32 = 0x008e_3100;
/// A reference's byte at +0x18D, `(reference)` (the engine map's folded
/// name `MiddleHighProcess::GetForceNextUpdate`).
pub(crate) const BYTE_18D: u32 = 0x0056_6950;
/// `TESValueForm::GetFormValue` (Xbox PDB), cdecl `(form)`.
pub(crate) const FORM_VALUE: u32 = 0x0048_e8a0;
/// `Actor::GetGoldAmount` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_GET_GOLD_AMOUNT: u32 = 0x0089_1d70;
/// `TESAIForm::SellBuysItem` (Xbox PDB), `(ai form, item)`.
pub(crate) const AI_FORM_SELL_BUYS_ITEM: u32 = 0x0047_f600;
/// `Actor::HasObjects` (Xbox PDB), `(actor, form, 0, 1, 0, out)`.
pub(crate) const ACTOR_HAS_OBJECTS: u32 = 0x0089_1db0;
/// The form pointer `EvaluateOrderAcquireList` asks `Actor::HasObjects`
/// about.
pub(crate) const LOCK_KEY_FORM: u32 = 0x011c_a268;
/// `TESObjectREFR::GetLock` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_GET_LOCK: u32 = 0x0056_9160;
/// The RTTI type descriptor of `MobileObject`.
pub(crate) const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;
/// `TESObjectREFR::GetRefPersists` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_GET_REF_PERSISTS: u32 = 0x0056_53d0;
/// 128.0 (a double): the door distance `ProcessActivateOneHour` accepts.
pub(crate) const ACTIVATE_DOOR_DISTANCE: u32 = 0x0102_e430;
/// `TESObjectREFR::GetInventoryItem` (Xbox PDB), `(reference, object, 0)`.
pub(crate) const REFERENCE_GET_INVENTORY_ITEM: u32 = 0x0057_6260;

/// A new `QueuedFile` (0x28 bytes, constructed with 1; null when the
/// allocation fails) assigned to the item's `spQueuedFiles`.
fn queue_new_file(e: &mut Engine, item: u32) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x28u32))
    )
    .into_ret()
    .u32();
    let file = if block == 0 {
        0
    } else {
        typed_call!(
            crate::lockfree::FAMILY,
            0x00c3_c590,
            crate::lockfree::queued_files::construct(
                e,
                crate::word_as(block),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32()
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x006f_74f0,
        crate::cell_refs::queue::task_pointer_assign(
            e,
            crate::word_as(item + 0x14),
            crate::word_as(file)
        )
    );
}

/// Builds the KF file list of `actor`'s model for animation group `group`
/// and queues it on the item's queued file, then deletes the list.
fn queue_kf_files(e: &mut Engine, item: u32, actor: u32, group: u32) {
    let loader = e.global::<u32>(MODEL_LOADER);
    let model = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_15d0,
        crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let list = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7330,
        crate::cell_refs::model_requests::model_loader_build_kf_file_list(
            e,
            crate::word_as(loader),
            crate::word_as(model),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(group)
        )
    )
    .into_ret()
    .u32();
    let file = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x14));
    let loader = e.global::<u32>(MODEL_LOADER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6500,
        crate::cell_refs::model_requests::drain_file_list(
            e,
            crate::word_as(loader),
            crate::word_as(list),
            crate::word_as(1u32),
            crate::word_as(file),
            crate::word_as(0u32)
        )
    );
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32))
        );
    }
}

/// The animation of `actor`'s process (slot 0x1B8 of the word at +0x68)
/// when it is set and has data (`00496940`), else 0.
fn loaded_animation(e: &mut Engine, actor: u32) -> u32 {
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let animation = e.vcall(process, 0x1b8, &[]).u32();
    if animation != 0
        && typed_call!(
            crate::animation::FAMILY,
            0x0049_6940,
            crate::animation::helpers::manager_of(e, crate::word_as(animation))
        )
        .into_ret()
        .u32()
            != 0
    {
        animation
    } else {
        0
    }
}

// Typed from 00913a20
/// Preloads the files of a queued item for `actor` (unnamed in the map).
/// False without an actor or object. To equip (`bEquip`), an object of
/// form type 0x28 or 0x18 gets a new queued file with its model files
/// (`00444d40`); then, when `actor`'s slot 0x21C answers true and the
/// object's type is 0x28, unless its animation already has the group
/// (`0118a838[00446390(object)]`, kind 0x18) loaded, that group's KF files
/// of the actor's model are queued too; returns true (other types:
/// false). To unequip, when slot 0x21C answers true and the type is 0x28,
/// unless the animation has group 1 (kind 0x18) loaded, a new queued file
/// gets the KF files of group 1; returns false.
pub fn fn_00913a20(e: &mut Engine, this: Ptr<QueuedItem>, actor: u32) -> bool {
    let item = this.addr();
    if actor == 0 || word(e, item, 0) == 0 {
        return false;
    }
    if byte(e, item, 0xc) != 0 {
        let object = word(e, item, 0);
        let kind = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        if kind != 0x28 {
            let object = word(e, item, 0);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
            )
            .into_ret()
            .u32()
                != 0x18
            {
                return false;
            }
        }
        queue_new_file(e, item);
        let object = word(e, item, 0);
        let file = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x14));
        let loader = e.global::<u32>(MODEL_LOADER);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4d40,
            crate::cell_refs::reference_queries::modelloader_invoke_frame_bytes_3(
                e,
                crate::word_as(loader),
                crate::word_as(object),
                crate::word_as(1u32),
                crate::word_as(file),
                crate::word_as(actor)
            )
        );
        if !e.vcall(actor, 0x21c, &[]).bool() {
            return true;
        }
        let object = word(e, item, 0);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
        )
        .into_ret()
        .u32()
            != 0x28
        {
            return true;
        }
        let animation = loaded_animation(e, actor);
        if animation != 0 {
            let index = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(object)
                )
            )
            .into_ret()
            .u32();
            let kind = e
                .mem
                .u32(OBJECT_GROUP_TABLE.wrapping_add(index.wrapping_mul(4)));
            let group = typed_call!(
                crate::animation::FAMILY,
                0x005f_2370,
                crate::animation::anim_group::pack(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(kind),
                    crate::word_as(0x18u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u16();
            if typed_call!(
                crate::animation::FAMILY,
                0x0049_4710,
                crate::animation::anim_object::group_loaded(
                    e,
                    crate::word_as(animation),
                    crate::word_as(u32::from(group))
                )
            )
            .into_ret()
            .bool()
            {
                return true;
            }
        }
        let index = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        let kind = e
            .mem
            .u32(OBJECT_GROUP_TABLE.wrapping_add(index.wrapping_mul(4)));
        queue_kf_files(e, item, actor, kind);
        return true;
    }
    if !e.vcall(actor, 0x21c, &[]).bool() {
        return false;
    }
    let object = word(e, item, 0);
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
    )
    .into_ret()
    .u32()
        != 0x28
    {
        return false;
    }
    let animation = loaded_animation(e, actor);
    if animation != 0 {
        let group = typed_call!(
            crate::animation::FAMILY,
            0x005f_2370,
            crate::animation::anim_group::pack(
                e,
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0x18u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u16();
        if typed_call!(
            crate::animation::FAMILY,
            0x0049_4710,
            crate::animation::anim_object::group_loaded(
                e,
                crate::word_as(animation),
                crate::word_as(u32::from(group))
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
    }
    queue_new_file(e, item);
    queue_kf_files(e, item, actor, 1);
    false
}

// Typed from 00913e80
/// `QueuedItem::LoadGame` (Xbox PDB): reads the object (a form id, looked
/// up and cast to `TESBoundObject`), the extra list's save index (resolved
/// through the container changes of the buffer's reference, slot 0x0C,
/// when it is not -1), the count and the six flag bytes.
pub fn queued_item_load_game(e: &mut Engine, this: Ptr<QueuedItem>, buffer: u32) {
    let item = this.addr();
    let reference = e.vcall(buffer, 0xc, &[]).u32();
    let id = typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    )
    .into_ret()
    .u32();
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    e.mem.set_u32(item, object);
    e.with_stack(4, |e, index| {
        e.mem.set_u32(index.addr(), u32::MAX);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(index),
                crate::word_as(4u32)
            )
        );
        let saved = e.mem.u32(index.addr());
        if saved != u32::MAX {
            let changes = if reference == 0 {
                0
            } else {
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8520,
                    crate::extra_data::access::container_changes(e, crate::word_as(list))
                )
                .into_ret()
                .u32()
            };
            if changes != 0 {
                let object = word(e, item, 0);
                let extra = typed_call!(
                    crate::forms::FAMILY,
                    0x004d_4480,
                    crate::forms::record_streams::inventorychanges_get_offset_2(
                        e,
                        crate::word_as(changes),
                        crate::word_as(object),
                        crate::word_as(saved)
                    )
                )
                .into_ret()
                .u32();
                e.mem.set_u32(item + 4, extra);
            }
        }
    });
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(item + 0x8),
            crate::word_as(4u32)
        )
    );
    for offset in 0xcu32..=0x11 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(item + offset),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 00913fe0
/// `MiddleHighProcess`'s constructor (unnamed in the map; vtable
/// `0108904c`): the `MiddleLowProcess` part (`0092c950`), the member
/// constructors (lists +0xC8, +0xD0, +0x1B0, the run-once package +0xE4,
/// the pointers +0x11C, +0x120, +0x138, +0x220, the furniture mark +0x148
/// with 0xFF), a new `CachedValues` (0x48 bytes) at +0x2C, a new list (8
/// bytes) as `pActiveEffectList` (+0x1B8), and every field's start value
/// (`fAlphaMult` 1.0, `fPackageIdleTimer` -1.0 from `01012054`,
/// `iPackageIdleNumber`, `iReservationSlot` and `iWeaponConditionStage`
/// -1, `cCurrentFurnitureIndex` 0x7F, `cShotsToFire` 1,
/// `iAnimActionSuccess` 2, the rest zero). Returns `this`.
pub fn fn_00913fe0(e: &mut Engine, this: Ptr<MiddleHighProcess>) -> Ptr<MiddleHighProcess> {
    let p = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x0092_c950,
        crate::ai::lifecycle::construct_3(e, crate::word_as(p))
    );
    e.mem.set_u32(p, MIDDLE_HIGH_PROCESS_VTABLE);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(p + 0xc8))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(p + 0xd0))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008c_5e20,
        crate::ai::run_008c51f0::start_values(e, crate::word_as(p + 0xe4))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0xfc));
    typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(p + 0x11c),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(p + 0x120),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(p + 0x138), crate::word_as(0u32))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0050_9890,
        crate::forms::methods::tesfurniture_initialize_offset(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(0xffu32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(p + 0x1b0))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(p + 0x220), crate::word_as(0u32))
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x48u32))
    )
    .into_ret()
    .u32();
    let values = if block == 0 {
        0
    } else {
        typed_call!(
            crate::save::FAMILY,
            0x0086_7510,
            crate::save::run_00867510::fn_00867510(e, crate::word_as(block))
        )
        .addr()
    };
    e.mem.set_u32(p + 0x2c, values);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_8140,
        crate::ai::records::middle_high_process_set_current_spell(
            e,
            crate::word_as(p),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_8180,
        crate::ai::records::middle_high_process_set_desired_target(
            e,
            crate::word_as(p),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(p + 0x114, 0);
    e.mem.set_u32(p + 0x118, 0);
    e.mem.set_u32(p + 0x130, 0);
    e.mem.set_u32(p + 0x12c, 0);
    for offset in [0x127u32, 0x128, 0x129, 0x12a, 0x124, 0x125, 0x126] {
        e.mem.set_u8(p + offset, 0);
    }
    e.mem.set_u32(p + 0x158, 0);
    e.mem.set_u32(p + 0x15c, 0);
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
    e.mem.set_u32(p + 0x1b8, list);
    typed_call!(
        crate::ai::FAMILY,
        0x008c_5ef0,
        crate::ai::actor_package::clear(e, crate::word_as(p + 0xe4))
    );
    e.mem.set_u32(p + 0x1c0, 0);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(p + 0x1c4),
            crate::word_as(0u32),
            crate::word_as(0xcu32)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(p + 0x1dc),
            crate::word_as(0u32),
            crate::word_as(0x3cu32)
        )
    );
    e.mem.set_u32(p + 0x218, 0);
    e.mem.set_u32(p + 0x21c, 0);
    e.mem.set_f32(p + 0x1d0, 0.0);
    e.mem.set_f32(p + 0x1d4, 0.0);
    e.mem.set_u8(p + 0x1d8, 1);
    e.mem.set_u8(p + 0x134, 0);
    e.mem.set_u8(p + 0x135, 0);
    e.mem.set_u8(p + 0x13c, 0);
    e.mem.set_u32(p + 0x58, 0);
    e.mem.set_u8(p + 0x13d, 0);
    e.mem.set_u32(p + 0x140, 0);
    e.mem.set_u8(p + 0x144, 0x7f);
    typed_call!(
        crate::scene::FAMILY,
        0x00c5_4550,
        crate::scene::bsfurnituremarker::furniture_mark_set_heading(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(0.0f32.to_bits())
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8ab0,
        crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0098_ddd0,
        crate::ai::combat_behavior::combatgroup_initialize(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(FURNITURE_MARK_ORIGIN)
        )
    );
    e.mem.set_f32(p + 0xd8, 0.0);
    e.mem.set_u8(p + 0x1da, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(p + 0x220), crate::word_as(0u32))
    );
    e.mem.set_u32(p + 0x108, 0);
    e.mem.set_f32(p + 0xdc, 0.0);
    e.mem.set_u32(p + 0x164, 0);
    e.mem.set_u8(p + 0x168, 0);
    e.mem.set_u32(p + 0x16c, 0);
    e.mem.set_f32(p + 0x170, 1.0);
    e.mem.set_f32(p + 0x174, 0.0);
    e.mem.set_u32(p + 0x178, 0);
    e.mem.set_u32(p + 0x184, 0);
    e.mem.set_u8(p + 0x180, 0);
    e.mem.set_u8(p + 0xe0, 0);
    e.mem.set_f32(p + 0xa4, 0.0);
    for offset in [0x188u32, 0x189, 0x17c, 0x17d, 0x17e, 0x17f] {
        e.mem.set_u8(p + offset, 0);
    }
    e.mem.set_u32(p + 0x224, 0);
    for offset in [0x18au32, 0x18b, 0x18c, 0x18d] {
        e.mem.set_u8(p + offset, 0);
    }
    e.mem.set_u32(p + 0x190, u32::MAX);
    e.mem.set_u32(p + 0x194, 0);
    let idle_timer = x87_quiet(e.global::<f32>(MINUS_ONE));
    e.mem.set_f32(p + 0x198, idle_timer);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x006f_74f0,
        crate::cell_refs::queue::task_pointer_assign(
            e,
            crate::word_as(p + 0x11c),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0092_c8b0,
        crate::ai::methods::middlehighprocess_update_cell_release(
            e,
            crate::word_as(p + 0x120),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u8(p + 0x228, 0);
    e.mem.set_u32(p + 0x230, 0);
    e.mem.set_u32(p + 0x1ac, 0);
    e.mem.set_u16(p + 0x22a, 2);
    e.mem.set_u8(p + 0xe1, 0);
    e.mem.set_u8(p + 0x19c, 0);
    e.mem.set_u8(p + 0x19d, 0);
    e.mem.set_u32(p + 0x1a8, u32::MAX);
    e.mem.set_u32(p + 0x10c, 0);
    e.mem.set_u8(p + 0xe2, 0);
    e.mem.set_u8(p + 0xe3, 0);
    e.mem.set_u32(p + 0x1a0, 0);
    e.mem.set_u32(p + 0x22c, 0);
    e.mem.set_f32(p + 0x238, 0.0);
    e.mem.set_f32(p + 0x23c, 0.0);
    e.mem.set_f32(p + 0x234, 0.0);
    e.mem.set_u32(p + 0x1a4, 0);
    e.mem.set_u32(p + 0x240, 0);
    e.mem.set_u32(p + 0x254, 0);
    e.mem.set_u8(p + 0x110, 0);
    e.mem.set_u32(p + 0x248, 0);
    e.mem.set_u32(p + 0x24c, 0);
    e.mem.set_u32(p + 0x250, 0);
    e.mem.set_u32(p + 0x244, u32::MAX);
    typed_call!(
        crate::forms::FAMILY,
        0x0061_cc40,
        crate::forms::records::set_tes_response_p_next(e, crate::word_as(p), crate::word_as(1u32))
    );
    e.mem.set_u32(p + 0x258, 0);
    this
}

/// Runs `visit` on the item of each node from `node` on, until a node
/// whose item is null (`check_empty` false) or that is empty
/// (`LIST_IS_EMPTY`, `check_empty` true), following `WORD_4`.
fn for_each_item(
    e: &mut Engine,
    mut node: u32,
    check_empty: bool,
    mut visit: impl FnMut(&mut Engine, u32),
) {
    while node != 0 {
        if check_empty {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                break;
            }
        } else {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) == 0 {
                break;
            }
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0 {
            visit(e, item);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00914610
/// `MiddleHighProcess`'s destructor (unnamed in the map): frees the cached
/// values (+0x2C); deletes every active effect (slot 0x00 with 1) and the
/// list (+0x1B8); deletes the weapon and ammo item changes (+0x114,
/// +0x118); clears the character controller (+0x138); the run-once
/// package's package goes to `TESSaveLoadGame::DeleteForm` when `0047c850`
/// answers true, else `ClearRunOncePackage` runs; empties the lists +0xC8
/// (unless empty) and +0xD0; clears the animation (`SetAnimation` with
/// null) and +0x220; releases each attached arrow (`008d0240`) and
/// deletes their list (+0x1AC); clears +0x11C, +0x120 and the furniture
/// (+0x140); clears the reservations ([`middle_high_process_clear_reservation`]);
/// deletes every deferred hidden limb (+0x1B0); deletes the lip-synch
/// animation (+0x1A0) and frees +0x240; clears the face nodes (+0x248 to
/// +0x250); removes all queued items; then destroys the members and the
/// `MiddleLowProcess` part.
pub fn middle_high_process_destructor(e: &mut Engine, this: Ptr<MiddleHighProcess>) {
    let p = this.addr();
    e.mem.set_u32(p, MIDDLE_HIGH_PROCESS_VTABLE);
    if word(e, p, 0x2c) != 0 {
        let values = word(e, p, 0x2c);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(values))
        );
        e.mem.set_u32(p + 0x2c, 0);
    }
    if word(e, p, 0x1b8) != 0 {
        let node = word(e, p, 0x1b8);
        for_each_item(e, node, false, |e, item| {
            e.vcall(item, 0, &args![1u32]);
        });
        let list = word(e, p, 0x1b8);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        let list = word(e, p, 0x1b8);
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
    }
    let weapon = word(e, p, 0x114);
    if weapon != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(weapon),
                crate::word_as(1u32)
            )
        );
    }
    let ammo = word(e, p, 0x118);
    if ammo != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(ammo),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u32(p + 0x130, 0);
    e.mem.set_u32(p + 0x114, 0);
    e.mem.set_u32(p + 0x118, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(p + 0x138), crate::word_as(0u32))
    );
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_83e0,
        crate::ai::actor_frame::run_once_package(e, crate::word_as(p))
    )
    .into_ret()
    .u32()
        != 0
    {
        let save_load = e.global::<u32>(TES_SAVE_LOAD_GAME);
        if typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_load))
        )
        .into_ret()
        .bool()
        {
            let package = typed_call!(
                crate::ai::FAMILY,
                0x008d_83e0,
                crate::ai::actor_frame::run_once_package(e, crate::word_as(p))
            )
            .into_ret()
            .u32();
            let save_load = e.global::<u32>(TES_SAVE_LOAD_GAME);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_a2e0,
                crate::forms::components::tes_save_load_game_delete_form(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(package)
                )
            );
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0091_ee70,
                crate::ai::methods::middle_high_process_clear_run_once_package(
                    e,
                    crate::word_as(p)
                )
            );
        }
    }
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0xc8)
    ) {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(p + 0xc8))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0091_fe80,
        crate::ai::operations::middle_high_process_set_animation(
            e,
            crate::word_as(p),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(p + 0x220), crate::word_as(0u32))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(p + 0xd0))
    );
    if word(e, p, 0x1ac) != 0 {
        let node = word(e, p, 0x1ac);
        for_each_item(e, node, true, |e, arrow| {
            typed_call!(
                crate::ai::FAMILY,
                0x008d_0240,
                crate::ai::run_008cfbc0::clear_collidee(e, crate::word_as(arrow))
            );
        });
        let list = word(e, p, 0x1ac);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        let list = word(e, p, 0x1ac);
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
        e.mem.set_u32(p + 0x1ac, 0);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x006f_74f0,
        crate::cell_refs::queue::task_pointer_assign(
            e,
            crate::word_as(p + 0x11c),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0092_c8b0,
        crate::ai::methods::middlehighprocess_update_cell_release(
            e,
            crate::word_as(p + 0x120),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(p + 0x140, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0091_4b40,
        crate::ai::operations::middle_high_process_clear_reservation(e, crate::word_as(this))
    );
    while !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x1b0)
    ) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x1b0));
        let limb = e.mem.u32(slot);
        if limb != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0091_4ab0,
                crate::ai::destroy::middlehighprocess_scalar_deleting_destructor_1(
                    e,
                    crate::word_as(Ptr::<()>::new(limb)),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(p + 0x1b0))
        );
    }
    let lip_synch = word(e, p, 0x1a0);
    if lip_synch != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_5850,
            crate::cell_refs::destroy::lip_synch_anim_scalar_deleting_destructor(
                e,
                crate::word_as(lip_synch),
                crate::word_as(1u32)
            )
        );
    }
    if word(e, p, 0x240) != 0 {
        let hit_data = word(e, p, 0x240);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(hit_data))
        );
    }
    e.mem.set_u32(p + 0x248, 0);
    e.mem.set_u32(p + 0x24c, 0);
    e.mem.set_u32(p + 0x250, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0091_5ae0,
        crate::ai::middle_high_process::middle_high_process_remove_all_queued_items(
            e,
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(p + 0x220))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(p + 0x1b0))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(p + 0x138))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0092_c890,
        crate::ai::methods::middlehighprocess_invoke_cell_release(e, crate::word_as(p + 0x120))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(e, crate::word_as(p + 0x11c))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008c_5e70,
        crate::ai::actor_package::destroy_data(e, crate::word_as(p + 0xe4))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(p + 0xd0))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(p + 0xc8))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0092_ca00,
        crate::ai::middle_low_process::destructor(e, crate::word_as(p))
    );
}

/// An x87 `FLD`/`FSTP` copy of the float at `offset` from `source` to
/// `destination`.
fn copy_float(e: &mut Engine, destination: u32, source: u32, offset: u32) {
    let bits = x87_quiet_bits(word(e, source, offset));
    e.mem.set_u32(destination + offset, bits);
}

fn copy_word(e: &mut Engine, destination: u32, source: u32, offset: u32) {
    let value = word(e, source, offset);
    e.mem.set_u32(destination + offset, value);
}

fn copy_byte(e: &mut Engine, destination: u32, source: u32, offset: u32) {
    let value = byte(e, source, offset);
    e.mem.set_u8(destination + offset, value);
}

// Typed from 00914c60
/// `MiddleHighProcess::MiddleHighCopy` (Xbox PDB): takes over the
/// middle-high state of `source` (a process of another level): the
/// run-once package (`ActorPackage::MoveTo`), the last-seen position, the
/// animation (+0x1C0, moved; its group 1 cleared with 0.0), the weapon and
/// ammo item changes and the armor/weapon flag bytes (moved), the
/// want-drawn and drawn bytes from `source`'s slots 0x44C and 0x454, the
/// dead-detect list items (+0xC8, appended), copies of the queued items
/// (+0x230, a new list when this has none), slot 0x4F0's byte as +0x1DA,
/// the furniture (+0x140, marked targeted) and its marker, the damage
/// nodes, the character controller (slot 0x4F8), the active effects
/// (slot 0x3B8's list, each item's slot 0x04 appended after emptying
/// +0x1B8), the arrows (+0x1AC, moved), the preload and clone-reserver
/// pointers and the remaining scalar fields.
pub fn middle_high_process_middle_high_copy(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    source: u32,
) {
    let p = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008c_6130,
        crate::ai::actor_package::move_to(
            e,
            crate::word_as(source + 0xe4),
            crate::word_as(p + 0xe4)
        )
    );
    for offset in [0xfcu32, 0x100, 0x104] {
        copy_float(e, p, source, offset);
    }
    copy_word(e, p, source, 0x1c0);
    e.mem.set_u32(source + 0x1c0, 0);
    if word(e, p, 0x1c0) != 0 {
        let animation = word(e, p, 0x1c0);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_6080,
            crate::animation::anim_object::clear_group(
                e,
                crate::word_as(animation),
                crate::word_as(1u32),
                crate::word_as(0.0f32.to_bits())
            )
        );
    }
    copy_word(e, p, source, 0x114);
    copy_word(e, p, source, 0x118);
    for offset in 0x124u32..=0x12a {
        copy_byte(e, p, source, offset);
    }
    let want_drawn = e.vcall(source, 0x44c, &[]).u8();
    e.mem.set_u8(p + 0x134, want_drawn);
    let drawn = e.vcall(source, 0x454, &[]).u8();
    e.mem.set_u8(p + 0x135, drawn);
    copy_byte(e, p, source, 0x13c);
    copy_word(e, p, source, 0x164);
    copy_byte(e, p, source, 0xe2);
    copy_word(e, p, source, 0x130);
    copy_word(e, p, source, 0x12c);
    copy_byte(e, p, source, 0x188);
    copy_byte(e, p, source, 0x189);
    e.mem.set_u32(source + 0x130, 0);
    e.mem.set_u32(source + 0x114, 0);
    e.mem.set_u32(source + 0x118, 0);
    e.mem.set_u8(source + 0x124, 0);
    e.mem.set_u8(source + 0x126, 0);
    e.mem.set_u8(source + 0x125, 0);
    copy_word(e, p, source, 0x108);
    copy_float(e, p, source, 0xdc);
    copy_word(e, p, source, 0x10c);
    let mut node = source + 0xc8;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(p + 0xc8),
                crate::word_as(slot)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let mut node = word(e, source, 0x230);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        if word(e, p, 0x230) == 0 {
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
            e.mem.set_u32(p + 0x230, list);
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let from = e.mem.u32(slot);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x18u32))
        )
        .into_ret()
        .u32();
        let item = if block == 0 {
            0
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0091_39b0,
                crate::ai::lifecycle::middlehighprocess_construct(e, crate::word_as(block))
            )
            .addr()
        };
        copy_word(e, item, from, 0);
        copy_byte(e, item, from, 0xc);
        copy_word(e, item, from, 8);
        copy_word(e, item, from, 4);
        for offset in [0xdu32, 0xe, 0x10, 0x11, 0xf] {
            copy_byte(e, item, from, offset);
        }
        typed_call!(
            crate::lockfree::FAMILY,
            0x0092_c820,
            crate::lockfree::holder::assign(
                e,
                crate::word_as(item + 0x14),
                crate::word_as(from + 0x14)
            )
        );
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), item);
            let list = word(e, p, 0x230);
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(list),
                    crate::word_as(local)
                )
            );
        });
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let flag = e.vcall(source, 0x4f0, &[]).u8();
    e.mem.set_u8(p + 0x1da, flag);
    copy_byte(e, p, source, 0x13d);
    copy_word(e, p, source, 0x140);
    if word(e, p, 0x140) != 0 {
        let furniture = word(e, p, 0x140);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_4db0,
            crate::cell_refs::refr_lifecycle::set_targeted(
                e,
                crate::word_as(furniture),
                crate::word_as(1u32)
            )
        );
    }
    copy_byte(e, p, source, 0x144);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(source + 0x148),
            crate::word_as(0x10u32)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(p + 0x1dc),
            crate::word_as(source + 0x1dc),
            crate::word_as(0x3cu32)
        )
    );
    copy_word(e, p, source, 0x218);
    copy_word(e, p, source, 0x21c);
    let controller = e.vcall(source, 0x4f8, &[]).u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(p + 0x220),
            crate::word_as(controller)
        )
    );
    let effects = word(e, p, 0x1b8);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(effects))
    );
    let mut node = e.vcall(source, 0x3b8, &[]).u32();
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        let copy = e.vcall(effect, 0x4, &[]).u32();
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), copy);
            let list = word(e, p, 0x1b8);
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(list),
                    crate::word_as(local)
                )
            );
        });
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    copy_word(e, p, source, 0x158);
    copy_word(e, p, source, 0x15c);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(p + 0x138),
            crate::word_as(source + 0x138)
        )
    );
    copy_byte(e, p, source, 0x168);
    copy_word(e, p, source, 0x16c);
    copy_float(e, p, source, 0x170);
    copy_float(e, p, source, 0x174);
    copy_word(e, p, source, 0x224);
    copy_byte(e, p, source, 0x18a);
    copy_byte(e, p, source, 0x18c);
    copy_byte(e, p, source, 0x18d);
    copy_word(e, p, source, 0x190);
    copy_word(e, p, source, 0x194);
    copy_float(e, p, source, 0x198);
    copy_word(e, p, source, 0x1ac);
    e.mem.set_u32(source + 0x1ac, 0);
    typed_call!(
        crate::lockfree::FAMILY,
        0x0092_c820,
        crate::lockfree::holder::assign(
            e,
            crate::word_as(p + 0x11c),
            crate::word_as(source + 0x11c)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0092_c900,
        crate::ai::methods::middlehighprocess_update_cell_release_2(
            e,
            crate::word_as(p + 0x120),
            crate::word_as(source + 0x120)
        )
    );
    copy_byte(e, p, source, 0x228);
    let success = e.mem.u16(source + 0x22a);
    e.mem.set_u16(p + 0x22a, success);
    copy_float(e, p, source, 0x1d0);
    copy_word(e, p, source, 0x22c);
    copy_float(e, p, source, 0x238);
    copy_float(e, p, source, 0x23c);
    copy_float(e, p, source, 0x234);
    copy_word(e, p, source, 0x248);
    copy_word(e, p, source, 0x24c);
    copy_word(e, p, source, 0x250);
}

/// Whether the item's queued file (+0x14) blocks it: set and not done.
fn queued_file_pending(e: &mut Engine, item: u32) -> bool {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x14)) == 0 {
        return false;
    }
    let file = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x14));
    !typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_caa0,
        crate::cell_refs::methods::modelloader_test_finished_count_getter(e, crate::word_as(file))
    )
    .into_ret()
    .bool()
}

/// The item of a list node (`*IDENTITY(node)`).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

// Typed from 009154b0
/// `MiddleHighProcess::ResolveEquipmentQueue` (Xbox PDB): runs every
/// queued item (+0x230) whose queued file is absent or done, and removes
/// it. To equip: an actor in anim action 7 without a weapon stops
/// blocking, `Actor::EquipObject` runs, and a weapon (type 0x28) whose
/// group index (`00446390`) is 10 to 13 is equipped again as type 0x29
/// (without sounds) and set back to 0x28. To unequip:
/// `Actor::UnEquipObject`, then, when the animation (slot 0x1B8) lacks
/// group 1 (kind 0x18), the KF files of group 1 of the actor's model are
/// added to it. Items still loading stay. An emptied list is deleted.
pub fn middle_high_process_resolve_equipment_queue(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    if word(e, p, 0x230) == 0 {
        return;
    }
    let mut node = word(e, p, 0x230);
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        let mut done = false;
        if item != 0 && !queued_file_pending(e, item) {
            done = true;
            if byte(e, item, 0xc) != 0 {
                if typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7570,
                    crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
                )
                .into_ret()
                .u32()
                    == 7
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x008a_1710,
                        crate::ai::actor_update::current_weapon(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .u32()
                        == 0
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0089_4cc0,
                        crate::ai::actor_steps::set_block(
                            e,
                            crate::word_as(actor),
                            crate::word_as(0u32)
                        )
                    );
                }
                let (object, count, extra) = (word(e, item, 0), word(e, item, 8), word(e, item, 4));
                let (now, force, sounds) =
                    (byte(e, item, 0xd), byte(e, item, 0xe), byte(e, item, 0xf));
                // The seam around this call (`0x91559D`, ADR-0016): JIP LN NVSE's LockEquipment
                // hook lets the equipment queue equip a locked actor's weapon (its hook reads the
                // return address `0x9155A2`), so the call is marked (a guard). While the
                // hook has no user: one load.
                let mark = e.mark_caller(engine_core::extend::Hook::LockEquipment, 0x0091_559d);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_c830,
                    crate::ai::actor_p2_equip::equip_object(
                        e,
                        crate::word_as(actor),
                        crate::word_as(object),
                        crate::word_as(count),
                        crate::word_as(extra),
                        crate::word_as(u32::from(now)),
                        crate::word_as(u32::from(force)),
                        crate::word_as(u32::from(sounds))
                    )
                );
                drop(mark);
                let object = word(e, item, 0);
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
                )
                .into_ret()
                .u32()
                    == 0x28
                {
                    let weapon = word(e, item, 0);
                    let mut grouped = false;
                    for index in [10u32, 11, 12, 13] {
                        if typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_6390,
                            crate::cell_refs::methods::modelloader_get_current_weapon(
                                e,
                                crate::word_as(weapon)
                            )
                        )
                        .into_ret()
                        .u32()
                            == index
                        {
                            grouped = true;
                            break;
                        }
                    }
                    if grouped {
                        let object = word(e, item, 0);
                        e.call(SET_FORM_TYPE, &args![object, 0x29u32]);
                        let (object, count, extra) =
                            (word(e, item, 0), word(e, item, 8), word(e, item, 4));
                        let (now, force) = (byte(e, item, 0xd), byte(e, item, 0xe));
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0088_c830,
                            crate::ai::actor_p2_equip::equip_object(
                                e,
                                crate::word_as(actor),
                                crate::word_as(object),
                                crate::word_as(count),
                                crate::word_as(extra),
                                crate::word_as(u32::from(now)),
                                crate::word_as(u32::from(force)),
                                crate::word_as(0u32)
                            )
                        );
                        let object = word(e, item, 0);
                        e.call(SET_FORM_TYPE, &args![object, 0x28u32]);
                    }
                }
            } else {
                let (object, count, extra) = (word(e, item, 0), word(e, item, 8), word(e, item, 4));
                let (force, calling, sounds) =
                    (byte(e, item, 0x10), byte(e, item, 0x11), byte(e, item, 0xf));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_d7d0,
                    crate::ai::actor_p2_equip::un_equip_object(
                        e,
                        crate::word_as(actor),
                        crate::word_as(object),
                        crate::word_as(count),
                        crate::word_as(extra),
                        crate::word_as(u32::from(force)),
                        crate::word_as(u32::from(calling)),
                        crate::word_as(u32::from(sounds))
                    )
                );
                let animation = e.vcall(p, 0x1b8, &[]).u32();
                if animation != 0 {
                    let group = typed_call!(
                        crate::animation::FAMILY,
                        0x005f_2370,
                        crate::animation::anim_group::pack(
                            e,
                            crate::word_as(0u32),
                            crate::word_as(1u32),
                            crate::word_as(0x18u32),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u16();
                    if !typed_call!(
                        crate::animation::FAMILY,
                        0x0049_4710,
                        crate::animation::anim_object::group_loaded(
                            e,
                            crate::word_as(animation),
                            crate::word_as(u32::from(group))
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let model = typed_call!(
                            crate::refr_3d::FAMILY,
                            0x0057_15d0,
                            crate::refr_3d::set_3d::tes_object_refr_get_model(
                                e,
                                crate::word_as(actor)
                            )
                        )
                        .into_ret()
                        .u32();
                        let loader = e.global::<u32>(MODEL_LOADER);
                        let list = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_7330,
                            crate::cell_refs::model_requests::model_loader_build_kf_file_list(
                                e,
                                crate::word_as(loader),
                                crate::word_as(model),
                                crate::word_as(1u32),
                                crate::word_as(0u32),
                                crate::word_as(1u32)
                            )
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0049_0400,
                            crate::animation::anim_object::add_animations_from_list(
                                e,
                                crate::word_as(animation),
                                crate::word_as(list)
                            )
                        );
                    }
                }
            }
        }
        if done {
            if item != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0091_5790,
                    crate::ai::destroy::middlehighprocess_scalar_deleting_destructor_2(
                        e,
                        crate::word_as(Ptr::<()>::new(item)),
                        crate::word_as(1u32)
                    )
                );
            }
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(node))
            );
        } else {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    let list = word(e, p, 0x230);
    if node_item(e, list) == 0 {
        let list = word(e, p, 0x230);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        let list = word(e, p, 0x230);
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
        e.mem.set_u32(p + 0x230, 0);
    }
}

// Typed from 009157e0
/// `MiddleHighProcess::IsItemQueued` (Xbox PDB): whether a queued item
/// has this object, extra list and equip flag.
pub fn middle_high_process_is_item_queued(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    object: u32,
    extra: u32,
    equip: u8,
) -> bool {
    let mut found = false;
    let mut node = word(e, this.addr(), 0x230);
    while node != 0 && node_item(e, node) != 0 && !found {
        let item = node_item(e, node);
        if item != 0
            && byte(e, item, 0xc) == equip
            && word(e, item, 0) == object
            && extra == word(e, item, 4)
        {
            found = true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    found
}

/// Cancels the loading task of the item's queued file (+0x14), if any.
fn cancel_queued_file(e: &mut Engine, item: u32) {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x14)) != 0 {
        let file = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item + 0x14));
        let manager = e.global::<u32>(TASK_MANAGER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8870,
            crate::cell_refs::exterior_loader::fn_00528870(
                e,
                crate::word_as(manager),
                crate::word_as(file),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 00915870
/// `MiddleHighProcess::RemoveQueuedItem` (Xbox PDB): the first queued item
/// with this object and extra list has its loading task cancelled, is
/// deleted and is removed from the list.
pub fn middle_high_process_remove_queued_item(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    object: u32,
    extra: u32,
) {
    let p = this.addr();
    let mut node = word(e, p, 0x230);
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        if item != 0 && word(e, item, 0) == object && extra == word(e, item, 4) {
            cancel_queued_file(e, item);
            typed_call!(
                crate::ai::FAMILY,
                0x0091_5790,
                crate::ai::destroy::middlehighprocess_scalar_deleting_destructor_2(
                    e,
                    crate::word_as(Ptr::<()>::new(item)),
                    crate::word_as(1u32)
                )
            );
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), item);
                let list = word(e, p, 0x230);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(list),
                        crate::word_as(local)
                    )
                );
            });
            return;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00915950
/// `MiddleHighProcess::AddQueuedItem` (Xbox PDB): unless the item is
/// already queued (slot 0x174 with object, extra list and `equip`), a new
/// `QueuedItem` with these values starts preloading for `actor`
/// ([`fn_00913a20`]) and is appended to the queue (+0x230, made when
/// missing), under a debug scope guard (line 0x343). The eighth word is
/// not read.
#[allow(clippy::too_many_arguments)]
pub fn middle_high_process_add_queued_item(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    equip: u8,
    object: u32,
    count: i32,
    extra: u32,
    now: u8,
    force_equip: u8,
    _unused_8: u32,
    force_unequip: u8,
    equip_calling: u8,
    play_sounds: u8,
) {
    let p = this.addr();
    e.with_stack(8, |e, locals| {
        let guard = locals.addr();
        let local_item = locals.addr() + 4;
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0x32u32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(0x343u32)
            )
        );
        if !e
            .vcall(p, 0x174, &args![object, extra, u32::from(equip)])
            .bool()
        {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x18u32))
            )
            .into_ret()
            .u32();
            let item = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0091_39b0,
                    crate::ai::lifecycle::middlehighprocess_construct(e, crate::word_as(block))
                )
                .addr()
            };
            e.mem.set_u32(local_item, item);
            e.mem.set_u32(item, object);
            e.mem.set_u8(item + 0xc, equip);
            e.mem.set_u32(item + 8, count as u32);
            e.mem.set_u32(item + 4, extra);
            e.mem.set_u8(item + 0xd, now);
            e.mem.set_u8(item + 0xe, force_equip);
            e.mem.set_u8(item + 0x10, force_unequip);
            e.mem.set_u8(item + 0x11, equip_calling);
            e.mem.set_u8(item + 0xf, play_sounds);
            typed_call!(
                crate::ai::FAMILY,
                0x0091_3a20,
                crate::ai::middle_high_process::fn_00913a20(
                    e,
                    crate::word_as(Ptr::<()>::new(item)),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .bool();
            if word(e, p, 0x230) == 0 {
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
                e.mem.set_u32(p + 0x230, list);
            }
            let list = word(e, p, 0x230);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(list),
                    crate::word_as(local_item)
                )
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

// Typed from 00915ae0
/// `MiddleHighProcess::RemoveAllQueuedItems` (Xbox PDB): cancels the
/// loading task of each queued item, deletes it and removes the list's
/// head until the list is empty; then deletes the list (+0x230) and
/// clears the pointer.
pub fn middle_high_process_remove_all_queued_items(e: &mut Engine, this: Ptr<MiddleHighProcess>) {
    let p = this.addr();
    let node = word(e, p, 0x230);
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        if item != 0 {
            cancel_queued_file(e, item);
            typed_call!(
                crate::ai::FAMILY,
                0x0091_5790,
                crate::ai::destroy::middlehighprocess_scalar_deleting_destructor_2(
                    e,
                    crate::word_as(Ptr::<()>::new(item)),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(node))
        );
    }
    let list = word(e, p, 0x230);
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32))
        );
    }
    e.mem.set_u32(p + 0x230, 0);
}

// Typed from 00915bc0
/// `MiddleHighProcess::ProcessRemoveWorn` (Xbox PDB): puts the default
/// outfit back on `actor`: its base form as `TESNPC` (`006047c0`, with
/// `keep_flag`) or as `TESCreature` (`InitDefaultWorn`). Both flags are
/// set, except that a current package (slot 0x22C) of type 4 clears both
/// and sets `keep_flag`, and one with flag 0x200000 clears the second.
/// Then the actor's process gets slot 0x468 with 1, and with `notify`
/// this process gets slot 0x288 with `(actor, 1)`.
pub fn middle_high_process_process_remove_worn(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    notify: u8,
    keep_flag: u8,
) {
    let p = this.addr();
    let mut keep_flag = keep_flag;
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
    let npc = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_NPC),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
    let creature = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_CREATURE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let package = e.vcall(p, 0x22c, &[]).u32();
    let mut first = 1u32;
    let mut second = 1u32;
    if package != 0 {
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            == 4
        {
            keep_flag = 1;
            first = 0;
            second = 0;
        } else if typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_1b00,
            crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
        {
            second = 0;
        }
    }
    if npc != 0 {
        e.call(
            NPC_INIT_DEFAULT_WORN,
            &args![npc, actor, first, second, u32::from(keep_flag), 1u32],
        );
    } else if creature != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_9e00,
            crate::forms::creature::init_default_worn(
                e,
                crate::word_as(creature),
                crate::word_as(actor),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(1u32)
            )
        );
    }
    if actor != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x468, &args![1u32]);
    }
    if notify != 0 {
        e.vcall(p, 0x288, &args![actor, 1u32]);
    }
}

/// Slot 0x824 (`SetupPathFinding`) with `actor`, the three floats at
/// `point` and the target's cell and worldspace (computed first, in that
/// order, as the pushes run; `point_of` gives the point's address).
fn setup_path_to(
    e: &mut Engine,
    p: u32,
    actor: u32,
    point_of: impl FnOnce(&mut Engine) -> u32,
) -> bool {
    let target = word(e, p, 0x40);
    let world = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(target)
        )
    )
    .into_ret()
    .u32();
    let target = word(e, p, 0x40);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    let point = point_of(e);
    let (x, y, z) = (word(e, point, 0), word(e, point, 4), word(e, point, 8));
    e.vcall(p, 0x824, &args![actor, x, y, z, cell, world])
        .bool()
}

/// Clears the furniture (slot 0x84), ends the move (slot 0x294) and
/// clears the target (slot 0x12C with 0).
fn abandon_furniture(e: &mut Engine, p: u32, actor: u32) {
    e.vcall(p, 0x84, &args![actor]);
    e.vcall(p, 0x294, &args![actor]);
    e.vcall(p, 0x12c, &args![0u32]);
}

/// The furniture branch of the activation: an actor whose slot 0x214
/// answers 4 or 9 marks the target activated (slot 0x4EC with 1; first
/// slot 0x288 with `(actor, 1)` when `advance`) and finishes; with
/// `iAnimActionSuccess` (+0x22A) zero, slot 0x288 `(actor, 1)`, clears
/// +0x44, ends the move, sets +0x22A to 1 and finishes; else aligns to
/// the furniture. `Some(result)` when it finishes.
fn activate_furniture(e: &mut Engine, p: u32, actor: u32, advance: bool) -> Option<bool> {
    let state = e.vcall(actor, 0x214, &[]).u32();
    if state == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 {
        if advance {
            e.vcall(p, 0x288, &args![actor, 1u32]);
        }
        e.vcall(p, 0x4ec, &args![1u32]);
        return Some(true);
    }
    if e.mem.i16(p + 0x22a) == 0 {
        e.vcall(p, 0x288, &args![actor, 1u32]);
        e.mem.set_u32(p + 0x44, 0);
        e.vcall(p, 0x294, &args![actor]);
        e.mem.set_u16(p + 0x22a, 1);
        return Some(true);
    }
    typed_call!(crate::ai::FAMILY, 0x0092_1350, crate::ai::process_actions::middle_high_process_align_to_furniture_and_add_post_anim_sit_sleep(e, crate::word_as(p), crate::word_as(actor)));
    None
}

// Typed from 00915f10
/// `MiddleHighProcess::ProcessActivate` (Xbox PDB): one step of an
/// activate package for `actor` on the target (+0x40). Without a target
/// (or a target with form flag 0x20) the package target is set (slot
/// 0x8C); without one the procedure advances. A furniture location whose
/// target's base form is `011ca248`/`011ca244` goes to slot 0x628. The
/// actor is close when a door target's teleport point is within the
/// integer setting `011cde98`, when sitting on furniture (slot 0x214),
/// or as the running package (slot 0x144) says; furniture whose marker
/// is in use while pathing abandons. Not close: sitting states 4 and 9
/// run slot 0x418, else pathing (slot 0x824) heads to the target, a free
/// furniture marker or the door's linked teleport point; still pathing,
/// a high-level actor asks the package again. Close: activates
/// (`TESObjectREFR::Activate` with the acquire object +0x64, or the
/// furniture branch), runs the target's script, deletes the acquire
/// object and clears the target. `advance_procedure` selects the variant that
/// advances the procedure itself.
pub fn middle_high_process_process_activate(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    advance_procedure: u8,
) -> bool {
    let p = this.addr();
    let package = e.vcall(p, 0x27c, &[]).u32();
    let set_target = if word(e, p, 0x40) == 0 {
        true
    } else {
        let target = word(e, p, 0x40);
        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
    };
    if set_target {
        e.vcall(p, 0x8c, &args![actor]);
    }
    if word(e, p, 0x40) == 0 {
        e.vcall(p, 0x288, &args![actor, 1u32]);
        return false;
    }
    let location = typed_call!(
        crate::forms::FAMILY,
        0x0067_6140,
        crate::forms::package_place::location_reference(
            e,
            crate::word_as(package),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32();
    if location != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(location))
        )
        .into_ret()
        .bool()
    {
        let target = word(e, p, 0x40);
        let mut special = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target))
            == e.global::<u32>(ACTIVATE_FORM_A);
        if !special {
            let target = word(e, p, 0x40);
            special = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target))
                == e.global::<u32>(ACTIVATE_FORM_B);
        }
        if special {
            e.vcall(p, 0x628, &args![location]);
            return true;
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
        && !e.vcall(package, 0x148, &args![actor, 300u32]).bool()
    {
        e.vcall(p, 0x288, &args![actor, u32::MAX]);
    }
    let target = word(e, p, 0x40);
    let door = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(target)
        )
    )
    .into_ret()
    .u32();
    let mut close = false;
    if door != 0 {
        let at = e.vcall(actor, 0x1f4, &[]).u32();
        let length = e.with_stack(12, |e, offset| {
            let target = word(e, p, 0x40);
            let door_point = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8fa0,
                crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                    e,
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(door_point),
                    crate::word_as(offset),
                    crate::word_as(at)
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(offset))
            )
            .into_ret()
            .f64()
        });
        let value = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(DOOR_DISTANCE_SETTING))
        )
        .into_ret()
        .u32();
        let limit = f64::from(e.mem.i32(value));
        if limit >= length {
            close = true;
        }
    } else {
        let target = word(e, p, 0x40);
        let sitting = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(target))
        )
        .into_ret()
        .bool()
            && e.vcall(actor, 0x214, &[]).u32() != 0;
        if sitting {
            close = true;
        } else {
            let target = word(e, p, 0x40);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8680,
                crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(target))
            )
            .into_ret()
            .bool()
                && e.vcall(actor, 0x214, &[]).u32() == 0
            {
                let target = word(e, p, 0x40);
                let index = u32::from(byte(e, p, 0x144));
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7f80,
                    crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_used(
                        e,
                        crate::word_as(target),
                        crate::word_as(index),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                    && !typed_call!(
                        crate::ai::FAMILY,
                        0x008b_3bb0,
                        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .bool()
                {
                    abandon_furniture(e, p, actor);
                    return false;
                }
            }
            close = e.vcall(package, 0x144, &args![actor, 0u32]).bool();
        }
    }
    if !close
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            == 0
    {
        let state = e.vcall(actor, 0x214, &[]).u32();
        if state == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 {
            e.vcall(actor, 0x418, &[]);
            return true;
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            let target = word(e, p, 0x40);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                let started = setup_path_to(e, p, actor, |e| {
                    let target = word(e, p, 0x40);
                    e.vcall(target, 0x1f4, &[]).u32()
                });
                if !started {
                    return false;
                }
            } else {
                let target = word(e, p, 0x40);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8680,
                    crate::cell_refs::methods::tes_object_refr_is_furniture(
                        e,
                        crate::word_as(target)
                    )
                )
                .into_ret()
                .bool()
                {
                    let at = e.vcall(actor, 0x1f4, &[]).u32();
                    let marker = e.with_stack(16, |e, locals| {
                        let point = locals.addr();
                        let index = locals.addr() + 12;
                        for offset in [0u32, 4, 8] {
                            let value = word(e, at, offset);
                            e.mem.set_u32(point + offset, value);
                        }
                        e.mem.set_u32(index, 0);
                        let target = word(e, p, 0x40);
                        let found = typed_call!(crate::cell_refs::FAMILY, 0x0056_86b0, crate::cell_refs::object_refr_p2::tes_object_refr_get_closest_free_marker(e, crate::word_as(target), crate::word_as(point), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(p + 0x148), crate::word_as(index), crate::word_as(1u32))).into_ret().bool();
                        found.then(|| e.mem.u8(index))
                    });
                    let Some(index) = marker else {
                        abandon_furniture(e, p, actor);
                        return false;
                    };
                    if !setup_path_to(e, p, actor, |_| p + 0x148) {
                        return false;
                    }
                    e.mem.set_u8(p + 0x144, index);
                } else {
                    let started = setup_path_to(e, p, actor, |e| {
                        let target = word(e, p, 0x40);
                        typed_call!(crate::cell_refs::FAMILY, 0x0056_8fa0, crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(e, crate::word_as(target))).into_ret().u32()
                    });
                    if !started {
                        return false;
                    }
                }
            }
        }
        if !typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            // The hours since the process's +0x20 (wrapped by 24) scaled by
            // 3600 / global 0x3A are stored in a local nothing reads; only
            // the calls remain.
            let global = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(0x3au32))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::save::FAMILY,
                0x0086_7da0,
                crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
            );
            typed_call!(
                crate::process::FAMILY,
                0x007d_f1f0,
                crate::process::levels::hour_last_processed(e, crate::word_as(p))
            );
            typed_call!(
                crate::process::FAMILY,
                0x007d_f1f0,
                crate::process::levels::hour_last_processed(e, crate::word_as(p))
            );
            typed_call!(
                crate::multibound::FAMILY,
                0x0052_6ac0,
                crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(global))
            );
            if typed_call!(
                crate::ai::FAMILY,
                0x0093_1850,
                crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
            )
            .into_ret()
            .u32()
                != 1
                || e.call(GET_DESIRED_PROCESS_LEVEL, &args![actor]).u32() != 1
            {
                return false;
            }
            close = e.vcall(package, 0x144, &args![actor, 0u32]).bool();
        }
    }
    if !close
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            == 0
    {
        return false;
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bb0,
        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        e.vcall(p, 0x294, &args![actor]);
    }
    let current = e.vcall(p, 0x22c, &[]).u32();
    let is_dialogue = typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(current))
    )
    .into_ret()
    .u32()
        == 0x1c;
    if is_dialogue
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            != 0
    {
        e.vcall(actor, 0x288, &[]);
        return false;
    }
    let saved = word(e, p, 0x40);
    if advance_procedure != 0 {
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            == 0
            && !typed_call!(
                crate::forms::FAMILY,
                0x0067_efd0,
                crate::forms::package_list::is_missable(e, crate::word_as(package))
            )
            .into_ret()
            .bool()
        {
            e.vcall(p, 0x288, &args![actor, 1u32]);
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            let target = word(e, p, 0x40);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8680,
                crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(target))
            )
            .into_ret()
            .bool()
            {
                if let Some(result) = activate_furniture(e, p, actor, true) {
                    return result;
                }
            } else if word(e, p, 0x64) != 0 {
                let object = word(e, word(e, p, 0x64), 4);
                let target = word(e, p, 0x40);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3170,
                    crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                        e,
                        crate::word_as(target),
                        crate::word_as(actor),
                        crate::word_as(1u32),
                        crate::word_as(object),
                        crate::word_as(1u32)
                    )
                );
            } else {
                let target = word(e, p, 0x40);
                if !e.vcall(target, 0x100, &[]).bool() {
                    let target = word(e, p, 0x40);
                    if !typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_3170,
                        crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                            e,
                            crate::word_as(target),
                            crate::word_as(actor),
                            crate::word_as(1u32),
                            crate::word_as(0u32),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .bool()
                        && typed_call!(
                            crate::forms::FAMILY,
                            0x0067_efd0,
                            crate::forms::package_list::is_missable(e, crate::word_as(package))
                        )
                        .into_ret()
                        .bool()
                    {
                        e.vcall(p, 0x288, &args![actor, u32::MAX]);
                    }
                }
            }
        }
    } else if typed_call!(
        crate::dispatch::FAMILY,
        0x0091_5ef0,
        crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
            e,
            crate::word_as(this),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u8()
        == 0
    {
        let target = word(e, p, 0x40);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(target))
        )
        .into_ret()
        .bool()
        {
            if let Some(result) = activate_furniture(e, p, actor, false) {
                return result;
            }
        } else {
            let object = if word(e, p, 0x64) != 0 {
                word(e, word(e, p, 0x64), 4)
            } else {
                0
            };
            let target = word(e, p, 0x40);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(target),
                    crate::word_as(actor),
                    crate::word_as(0u32),
                    crate::word_as(object),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if saved != 0 {
        typed_call!(
            crate::game_update::FAMILY,
            0x0056_5870,
            crate::game_update::scripts::reference_run_script(e, crate::word_as(saved))
        );
    }
    let acquire = word(e, p, 0x64);
    if acquire != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(
                e,
                crate::word_as(acquire),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u32(p + 0x64, 0);
    e.vcall(p, 0x12c, &args![0u32]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0091_5ef0,
        crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
            e,
            crate::word_as(this),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u8()
        == 0
}

/// Whether `actor`'s combat controller (slot 0x428) has `other` as a
/// combat target (`CombatController::IsActoraCombatTarget`).
fn is_combat_target_of(e: &mut Engine, actor: u32, other: u32) -> bool {
    let controller = e.vcall(actor, 0x428, &[]).u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0097_fa10,
        crate::ai::methods::combat_controller_is_actora_combat_target(
            e,
            crate::word_as(controller),
            crate::word_as(other)
        )
    )
    .into_ret()
    .bool()
}

/// `PlayerCharacter::AddActorToPlayerCombatList` for `actor` when
/// `008a8230` on the player gives a positive count.
fn add_to_player_combat(e: &mut Engine, actor: u32) {
    let player = e.global::<u32>(PLAYER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_8230,
        crate::ai::run_008a81e0::fn_008a8230(e, crate::word_as(player), crate::word_as(actor))
    )
    .into_ret()
    .i32()
        > 0
    {
        let player = e.global::<u32>(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_a690,
            crate::ai::methods::player_character_add_actor_to_player_combat_list(
                e,
                crate::word_as(player),
                crate::word_as(actor)
            )
        );
    }
}

// Typed from 00916880
/// `MiddleHighProcess::EnterCombat` (Xbox PDB): `actor` starts combat
/// with `target`. Nothing when slot 0x324 answers true, or when (unless
/// `flag_1`) a package of type 9 refuses (slot 0x140). Without a target
/// and `flag_5`, the actor's slot 0x424 gets zeros and `word_13`. A target
/// at another process level makes `LowProcess::EnterCombat` run first
/// (unless the actor's slot 0x1D0 answers). Refused for actors in the
/// states `00437bf0`/`00437bd0`, when already fighting the target,
/// against the player above the integer setting `011ccffc` (unless
/// `flag_10`), or across the water-only rules. A target out of reach of
/// an interrupting package's radius (default 600 below 1.0) that is not
/// fighting the actor sets slot 0xD0 with 1 and refuses. Otherwise an
/// actor not yet in combat clears slot 0xD0, runs its slot 0x288 and
/// keeps the acquire object (+0x64 to +0x68), the aggressor flag (slot
/// 0x1C8) is `flag_8` unless slot 0x304 or the target's combat says
/// otherwise, and the actor's slot 0x424 starts combat; the player's
/// combat list gains the actor. Returns whether combat started.
#[allow(clippy::too_many_arguments)]
pub fn middle_high_process_enter_combat(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    target: u32,
    flag_1: u8,
    flag_2: u8,
    word_5: u32,
    flag_6: u8,
    flag_7: u8,
    flag_8: u8,
    flag_9: u8,
    flag_10: u8,
    flag_11: u8,
    flag_12: u8,
    word_13: u32,
) -> bool {
    let p = this.addr();
    if e.vcall(p, 0x324, &[]).bool() {
        return false;
    }
    let package = e.vcall(p, 0x22c, &[]).u32();
    if flag_1 == 0
        && package != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            == 9
    {
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
        if !e
            .vcall(package, 0x140, &args![target, actor, 0u32, minus_one, 0u32])
            .bool()
        {
            return false;
        }
    }
    if target == 0 && word_5 == 0 {
        e.vcall(
            actor,
            0x424,
            &args![0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, word_13],
        );
        return true;
    }
    if target != 0 {
        let target_level = typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let actor_level = typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        if target_level != actor_level && e.vcall(actor, 0x1d0, &[]).u32() == 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0090_dc10,
                crate::ai::low_process::enter_combat(
                    e,
                    crate::word_as(p),
                    crate::word_as(actor),
                    crate::word_as(target),
                    crate::word_as(u32::from(flag_1)),
                    crate::word_as(u32::from(flag_2)),
                    crate::word_as(word_5),
                    crate::word_as(u32::from(flag_6)),
                    crate::word_as(u32::from(flag_7)),
                    crate::word_as(u32::from(flag_8)),
                    crate::word_as(u32::from(flag_9)),
                    crate::word_as(u32::from(flag_11)),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
        || typed_call!(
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
        return false;
    }
    if target != 0 && e.vcall(actor, 0x428, &[]).u32() == 0 && flag_10 == 0 {
        let object = e.global::<u32>(COMBAT_CHECK_OBJECT);
        if typed_call!(
            crate::ai::FAMILY,
            0x008d_0300,
            crate::ai::base_process::false_2(
                e,
                crate::word_as(object),
                crate::word_as(actor),
                crate::word_as(target)
            )
        )
        .into_ret()
        .bool()
        {
            let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
            let minus_one_again = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
            e.vcall(
                actor,
                0x410,
                &args![
                    target,
                    1u32,
                    1u32,
                    1u32,
                    0u32,
                    0u32,
                    minus_one_again,
                    minus_one
                ],
            );
            if target == e.global::<u32>(PLAYER) {
                add_to_player_combat(e, actor);
            }
            return true;
        }
    }
    if e.vcall(actor, 0x428, &[]).u32() != 0
        && target != 0
        && word_5 == 0
        && is_combat_target_of(e, actor, target)
    {
        return false;
    }
    if target == e.global::<u32>(PLAYER) && flag_10 == 0 {
        let player = e.global::<u32>(PLAYER);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x0095_3c20,
            crate::ai::methods::player_character_get_number_actors_in_combat(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .i32();
        let limit = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(COMBAT_LIMIT_SETTING))
        )
        .into_ret()
        .u32();
        if count >= e.mem.i32(limit) {
            return false;
        }
    }
    if target != 0 {
        let target_in_water = typed_call!(
            crate::dispatch::FAMILY,
            0x005a_2030,
            crate::dispatch::refs::byte_14d(e, crate::word_as(target))
        )
        .into_ret()
        .u8();
        if !typed_call!(
            crate::ai::FAMILY,
            0x0087_f3b0,
            crate::ai::actor_core_values::base_flags_allow(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
            && target_in_water != 0
        {
            return false;
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x0087_f570,
            crate::ai::actor_steps::swims_only(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
            && target_in_water == 0
        {
            return false;
        }
    }
    e.vcall(p, 0x4a0, &[]);
    let mut running = e.vcall(p, 0x27c, &[]).u32();
    if running != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0067_8610,
            crate::forms::package::is_interrupt_package(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
    {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        running = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_cb10,
            crate::extra_data::packages::package(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
    }
    if target != 0
        && running != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0067_a3f0,
            crate::forms::package_flags::pack_flag_400000(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
        && flag_10 == 0
        && flag_11 == 0
    {
        let refused = e.with_stack(12, |e, location| {
            e.vcall(p, 0x98, &args![location, actor, 0u32]);
            let count = typed_call!(
                crate::forms::FAMILY,
                0x0067_6280,
                crate::forms::package_place::location_radius_for(
                    e,
                    crate::word_as(running),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            let mut radius = f64::from(count) as f32;
            if f64::from(radius) < e.global::<f64>(ONE_DOUBLE) {
                radius = x87_quiet(e.global::<f32>(DEFAULT_RADIUS));
            }
            let distance = typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_2380,
                crate::refr_3d::queries::fn_00572380(
                    e,
                    crate::word_as(target),
                    crate::word_as(location)
                )
            )
            .into_ret()
            .f64();
            if f64::from(radius) < distance
                && e.vcall(target, 0x428, &[]).u32() != 0
                && !is_combat_target_of(e, target, actor)
            {
                e.vcall(p, 0xd0, &args![1u32]);
                return true;
            }
            false
        });
        if refused {
            return false;
        }
    }
    if e.vcall(actor, 0x428, &[]).u32() == 0 {
        e.vcall(p, 0xd0, &args![0u32]);
        e.vcall(actor, 0x288, &[]);
        let acquire = word(e, p, 0x64);
        e.mem.set_u32(p + 0x68, acquire);
        e.mem.set_u32(p + 0x64, 0);
    }
    let mut aggressor = flag_8;
    if e.vcall(actor, 0x304, &[]).bool() {
        aggressor = 0;
    }
    if target != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(target))
        )
        .into_ret()
        .bool()
        && e.vcall(target, 0x428, &[]).u32() != 0
        && is_combat_target_of(e, target, actor)
    {
        aggressor = 0;
    }
    e.vcall(p, 0x1c8, &args![u32::from(aggressor)]);
    let delay = if flag_10 != 0 { 200u32 } else { 0 };
    e.vcall(
        actor,
        0x424,
        &args![
            target,
            word_5,
            u32::from(flag_10),
            u32::from(aggressor),
            u32::from(flag_6),
            delay,
            u32::from(flag_12),
            word_13
        ],
    );
    if target == e.global::<u32>(PLAYER)
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
    {
        add_to_player_combat(e, actor);
    }
    true
}

/// `out = point_of(a) - point_of(b)` through `POINT_SUBTRACT`, where the
/// minuend is `minuend` and the subtrahend `subtrahend` (addresses of
/// three floats); `scratch` receives the difference first.
fn subtract_into(e: &mut Engine, out: u32, scratch: u32, minuend: u32, subtrahend: u32) {
    let result = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(minuend),
            crate::word_as(scratch),
            crate::word_as(subtrahend)
        )
    )
    .addr();
    for offset in [0u32, 4, 8] {
        let value = word(e, result, offset);
        e.mem.set_u32(out + offset, value);
    }
}

/// The calls of the elapsed-hours value `ProcessActivate` and
/// `ProcessEscort` compute into a local nothing reads.
fn unused_hours_calls(e: &mut Engine, p: u32) {
    let global = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(0x3au32))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::save::FAMILY,
        0x0086_7da0,
        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
    );
    typed_call!(
        crate::process::FAMILY,
        0x007d_f1f0,
        crate::process::levels::hour_last_processed(e, crate::word_as(p))
    );
    typed_call!(
        crate::process::FAMILY,
        0x007d_f1f0,
        crate::process::levels::hour_last_processed(e, crate::word_as(p))
    );
    typed_call!(
        crate::multibound::FAMILY,
        0x0052_6ac0,
        crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(global))
    );
}

// Typed from 00916df0
/// `MiddleHighProcess::ProcessEscort` (Xbox PDB): one step of an escort
/// package for `actor`. Without a target the package target is set (slot
/// 0x8C). Without the actor's item change (`008a2d40`), a target that is
/// not an actor (slot 0x100) and fails `00575450` advances the procedure
/// (slot 0x288) and ends the move. An actor target other than the actor
/// is escorted: one other than the player whose package is not of type 1
/// nor created resets the procedure (slot 0x284). The escort distance is
/// the package's (`00671d10`, 200 when not positive) for the player, the
/// setting `011cdbac` in cells with `00425fd0`, else that distance times
/// the setting `011cd82c`. When the package location exists and slot
/// 0x13C answers true: without an escort the item change goes to the
/// location's container (`00892e90`) or through slot 0x3CC, is deleted
/// and the procedure advances; with an escort within the distance the
/// procedure advances and a created package of the escorted actor ends
/// (its slot 0x288, slot 0x10 with 1, slot 0x234, `EndMovement`) before
/// `CheckforNewPackage` (slot 0x24). Otherwise an escort that falls behind
/// waits (slot 0x120 with 1, slot 0x288 with -1) and the actor paths to
/// the package location (slot 0x824).
pub fn middle_high_process_process_escort(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let package = e.vcall(p, 0x27c, &[]).u32();
    if word(e, p, 0x40) == 0 {
        e.vcall(p, 0x8c, &args![actor]);
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_2d40,
        crate::ai::actor_p3::fn_008a2d40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        == 0
    {
        let fail = if word(e, p, 0x40) == 0 {
            true
        } else {
            let target = word(e, p, 0x40);
            if e.vcall(target, 0x100, &[]).bool() {
                false
            } else {
                let target = word(e, p, 0x40);
                let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
                !typed_call!(
                    crate::forms::FAMILY,
                    0x0057_5450,
                    crate::forms::unplaced_a_005::inventory::ref_has_item_by_form_id(
                        e,
                        crate::word_as(actor),
                        crate::word_as(owner)
                    )
                )
                .into_ret()
                .bool()
            }
        };
        if fail {
            e.vcall(p, 0x288, &args![actor, 1u32]);
            if !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            {
                e.vcall(p, 0x294, &args![actor]);
            }
            return;
        }
    }
    let mut escort = false;
    if word(e, p, 0x40) != 0 {
        let target = word(e, p, 0x40);
        if e.vcall(target, 0x100, &[]).bool() && word(e, p, 0x40) != actor {
            escort = true;
            let target = word(e, p, 0x40);
            let leader = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(target),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_OBJECT_REFR),
                    crate::word_as(TYPE_ACTOR),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
            let leader_package = e.vcall(process, 0x22c, &[]).u32();
            if word(e, p, 0x40) != e.global::<u32>(PLAYER)
                && (leader_package == 0
                    || (typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0041_ca90,
                        crate::ai_queries::queries::package_type(e, crate::word_as(leader_package))
                    )
                    .into_ret()
                    .u32()
                        != 1
                        && !typed_call!(
                            crate::forms::FAMILY,
                            0x0067_4d40,
                            crate::forms::package::is_created(e, crate::word_as(leader_package))
                        )
                        .into_ret()
                        .bool()))
            {
                e.vcall(p, 0x284, &args![0u32]);
                return;
            }
        }
    }
    // Locals: the offset to the target (+0x00), the actor's and the
    // escorted actor's offsets to the package location (+0x0C, +0x18) and
    // a scratch point (+0x24).
    e.with_stack(0x30, |e, locals| {
        let offset = locals.addr();
        let actor_offset = offset + 0xc;
        let leader_offset = offset + 0x18;
        let scratch = offset + 0x24;
        let at = e.vcall(actor, 0x1f4, &[]).u32();
        let again = e.vcall(actor, 0x1f4, &[]).u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(again),
                crate::word_as(offset),
                crate::word_as(at)
            )
        );
        let mut distance = 0.0f32;
        let mut leader = 0u32;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, actor_offset));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, leader_offset));
        if escort {
            let target = word(e, p, 0x40);
            let target_at = e.vcall(target, 0x1f4, &[]).u32();
            let actor_at = e.vcall(actor, 0x1f4, &[]).u32();
            subtract_into(e, offset, scratch, actor_at, target_at);
            leader = word(e, p, 0x40);
            distance = 0.0;
            let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
            let mut range = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data))
                .into_ret()
                .i32();
            if range <= 0 {
                range = 200;
            }
            let zero = e.global::<f64>(ZERO_DOUBLE);
            if word(e, p, 0x40) == e.global::<u32>(PLAYER) && f64::from(distance) == zero {
                distance = range as f32;
            } else {
                let mut done = false;
                if f64::from(distance) == zero {
                    let cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .u32();
                    if typed_call!(
                        crate::game_update::FAMILY,
                        0x0042_5fd0,
                        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .bool()
                    {
                        let value = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_3e20,
                            crate::game_update::readers::setting_float(
                                e,
                                crate::word_as(ESCORT_CELL_DISTANCE_SETTING)
                            )
                        )
                        .into_ret()
                        .u32();
                        distance = x87_quiet(e.mem.f32(value));
                        done = true;
                    }
                }
                if !done && f64::from(distance) == zero {
                    let value = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(ESCORT_DISTANCE_FACTOR_SETTING)
                        )
                    )
                    .into_ret()
                    .u32();
                    distance = (f64::from(e.mem.f32(value)) * f64::from(range)) as f32;
                }
            }
        }
        let location = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
        if location != 0
            && e.vcall(package, 0x13c, &args![actor, 0u32, minus_one, 0u32])
                .bool()
        {
            if !escort {
                let change = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_2d40,
                    crate::ai::actor_p3::fn_008a2d40(e, crate::word_as(actor))
                )
                .into_ret()
                .u32();
                if change != 0 {
                    let mut extra = 0u32;
                    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) != 0 {
                        let lists =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change));
                        let slot =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lists));
                        extra = e.mem.u32(slot);
                    }
                    let mut owner = 0u32;
                    if extra != 0
                        && typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_c8d0,
                            crate::extra_data::cell_data::reference_pointer(
                                e,
                                crate::word_as(extra)
                            )
                        )
                        .into_ret()
                        .u32()
                            != 0
                    {
                        let reference = typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_c8d0,
                            crate::extra_data::cell_data::reference_pointer(
                                e,
                                crate::word_as(extra)
                            )
                        )
                        .into_ret()
                        .u32();
                        owner =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
                    }
                    let location = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0055_b980,
                        crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
                    )
                    .into_ret()
                    .u32();
                    let mut container = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0067_f390,
                        crate::ai_queries::queries::location_reference(e, crate::word_as(location))
                    )
                    .into_ret()
                    .u32();
                    if container == 0 {
                        container = word(e, p, 0x44);
                    }
                    if container != 0
                        && typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0055_d310,
                            crate::cell_refs::script::has_container(e, crate::word_as(container))
                        )
                        .into_ret()
                        .u32()
                            != 0
                    {
                        let count = typed_call!(
                            crate::forms::FAMILY,
                            0x0067_2930,
                            crate::forms::package::initial_target_count(e, crate::word_as(package))
                        )
                        .into_ret()
                        .u32();
                        let form =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0089_2e90,
                            crate::ai::actor_p3::fn_00892e90(
                                e,
                                crate::word_as(actor),
                                crate::word_as(form),
                                crate::word_as(extra),
                                crate::word_as(container),
                                crate::word_as(count),
                                crate::word_as(owner)
                            )
                        );
                    } else {
                        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) != 0 {
                            let lists =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change));
                            let slot =
                                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lists));
                            extra = e.mem.u32(slot);
                        }
                        let mut point = 0u32;
                        let location = typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0055_b980,
                            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
                        )
                        .into_ret()
                        .u32();
                        if location != 0 {
                            let mut reference = typed_call!(
                                crate::ai_queries::FAMILY,
                                0x0067_f390,
                                crate::ai_queries::queries::location_reference(
                                    e,
                                    crate::word_as(location)
                                )
                            )
                            .into_ret()
                            .u32();
                            if reference == 0 {
                                reference = word(e, p, 0x44);
                            }
                            if reference != 0 {
                                let mut special = typed_call!(
                                    leaf::FAMILY,
                                    0x007a_f430,
                                    leaf::word_at_20(e, reference)
                                ) == e.global::<u32>(ACTIVATE_FORM_B);
                                if !special {
                                    special = typed_call!(
                                        leaf::FAMILY,
                                        0x007a_f430,
                                        leaf::word_at_20(e, reference)
                                    ) == e.global::<u32>(ACTIVATE_FORM_A);
                                }
                                if special {
                                    point = e.vcall(reference, 0x1f4, &[]).u32();
                                }
                            }
                        }
                        let count = typed_call!(
                            crate::forms::FAMILY,
                            0x0067_2930,
                            crate::forms::package::initial_target_count(e, crate::word_as(package))
                        )
                        .into_ret()
                        .u32();
                        let form =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                        e.vcall(actor, 0x3cc, &args![form, extra, count, point, 0u32]);
                    }
                }
                if change != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_59e0,
                        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                            e,
                            crate::word_as(change),
                            crate::word_as(1u32)
                        )
                    );
                }
                e.vcall(p, 0x288, &args![actor, 1u32]);
            } else {
                let length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(offset))
                )
                .into_ret()
                .f64();
                if f64::from(distance) >= length {
                    e.vcall(p, 0x288, &args![actor, 1u32]);
                    let leader = word(e, p, 0x40);
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                    if e.vcall(process, 0x27c, &[]).u32() != 0 {
                        let process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                        e.vcall(process, 0x288, &args![actor, 1u32]);
                        let process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                        let running = e.vcall(process, 0x27c, &[]).u32();
                        if typed_call!(
                            crate::forms::FAMILY,
                            0x0067_4d40,
                            crate::forms::package::is_created(e, crate::word_as(running))
                        )
                        .into_ret()
                        .bool()
                        {
                            let process =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                            let running = e.vcall(process, 0x27c, &[]).u32();
                            if running != 0 {
                                e.vcall(running, 0x10, &args![1u32]);
                            }
                            let process =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                            e.vcall(process, 0x234, &[]);
                            if typed_call!(
                                crate::ai::FAMILY,
                                0x008b_3bb0,
                                crate::ai::actor_pathing::is_pathing_complete(
                                    e,
                                    crate::word_as(leader)
                                )
                            )
                            .into_ret()
                            .bool()
                            {
                                typed_call!(
                                    crate::ai::FAMILY,
                                    0x0087_faa0,
                                    crate::ai::actor_core_values::end_movement(
                                        e,
                                        crate::word_as(leader)
                                    )
                                );
                            }
                            e.vcall(p, 0x24, &args![actor, 0u32]);
                            return;
                        }
                    }
                }
            }
            if !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            {
                e.vcall(p, 0x294, &args![actor]);
            }
            return;
        }
        if escort {
            let coord = typed_call!(
                crate::forms::FAMILY,
                0x0067_5de0,
                crate::forms::package_place::location_coord(
                    e,
                    crate::word_as(package),
                    crate::word_as(scratch),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            let actor_at = e.vcall(actor, 0x1f4, &[]).u32();
            e.with_stack(12, |e, difference| {
                subtract_into(e, actor_offset, difference.addr(), actor_at, coord);
            });
            let coord = typed_call!(
                crate::forms::FAMILY,
                0x0067_5de0,
                crate::forms::package_place::location_coord(
                    e,
                    crate::word_as(package),
                    crate::word_as(scratch),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            let leader_at = e.vcall(leader, 0x1f4, &[]).u32();
            e.with_stack(12, |e, difference| {
                subtract_into(e, leader_offset, difference.addr(), leader_at, coord);
            });
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(offset))
            )
            .into_ret()
            .f64();
            let mut wait = false;
            let mut check_leader = true;
            if f64::from(distance) < length {
                let actor_length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(actor_offset))
                )
                .into_ret()
                .f64();
                let leader_length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(leader_offset))
                )
                .into_ret()
                .f64();
                // FCOMP: the jump to the wait is taken unless C0 (less or
                // unordered).
                if !(leader_length < actor_length
                    || leader_length.is_nan()
                    || actor_length.is_nan())
                {
                    wait = true;
                    check_leader = false;
                }
            }
            if check_leader
                && leader != e.global::<u32>(PLAYER)
                && typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0093_44a0,
                    crate::ai_queries::queries::current_package(e, crate::word_as(leader))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let current = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0093_44a0,
                    crate::ai_queries::queries::current_package(e, crate::word_as(leader))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0067_8610,
                    crate::forms::package::is_interrupt_package(e, crate::word_as(current))
                )
                .into_ret()
                .bool()
                {
                    wait = true;
                }
            }
            if wait
                && !typed_call!(
                    crate::ai::FAMILY,
                    0x008b_3bb0,
                    crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
            {
                e.vcall(p, 0x120, &args![1u32]);
                e.vcall(p, 0x288, &args![actor, u32::MAX]);
                return;
            }
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            let go = if escort {
                let length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(offset))
                )
                .into_ret()
                .f64();
                f64::from(distance) >= length
            } else {
                true
            };
            if go {
                let world = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_5a50,
                    crate::forms::package_place::location_world(
                        e,
                        crate::word_as(package),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let cell = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_5c20,
                    crate::forms::package_place::location_cell(
                        e,
                        crate::word_as(package),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let coord = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_5de0,
                    crate::forms::package_place::location_coord(
                        e,
                        crate::word_as(package),
                        crate::word_as(scratch),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let (x, y, z) = (word(e, coord, 0), word(e, coord, 4), word(e, coord, 8));
                if !e
                    .vcall(p, 0x824, &args![actor, x, y, z, cell, world])
                    .bool()
                {
                    return;
                }
            }
        }
        if !typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            unused_hours_calls(e, p);
        }
    });
}

// Typed from 009177d0
/// `MiddleHighProcess::ProcessSleep` (Xbox PDB): an actor that is not
/// sitting (slot 0x214 zero) and passes slot 0x218 looks for beds
/// (`FindBedChairs`) when it has no furniture and the bed list (+0xD0) is
/// empty. Unless sleeping (state 9), it then takes a bed under the lock
/// `011e043c`: the first of the list when that one has an owner (and it
/// is removed from the list), else a random one; targets it (slot 0x12C),
/// activates it (slot 0x7C8) and drops it again when `00915ef0` answers.
/// Sleeping, or without furniture and beds, marks the action complete
/// (slot 0x118) and empties the list. Then slot 0x44 with `(actor, 0, 2,
/// 1, 0, 1)`.
pub fn middle_high_process_process_sleep(e: &mut Engine, this: Ptr<MiddleHighProcess>, actor: u32) {
    let p = this.addr();
    if e.vcall(actor, 0x218, &[]).bool()
        && e.vcall(actor, 0x214, &[]).u32() == 0
        && word(e, p, 0x140) == 0
        && typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, p + 0xd0)
        )
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0092_2670,
            crate::ai::middle_high_process::middle_high_process_find_bed_chairs(
                e,
                crate::word_as(p),
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    if e.vcall(actor, 0x214, &[]).u32() != 9 && e.vcall(actor, 0x218, &[]).bool() {
        take_furniture(e, p, false);
        let furniture = word(e, p, 0x140);
        e.vcall(p, 0x12c, &args![furniture]);
        if word(e, p, 0x140) != 0 {
            e.vcall(p, 0x7c8, &args![actor, 0u32]);
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            e.mem.set_u32(p + 0x140, 0);
            typed_call!(
                crate::ai::FAMILY,
                0x0092_c680,
                crate::ai::middle_high_process_p2::middle_high_process_clear_furniture_marker(
                    e,
                    crate::word_as(p)
                )
            );
        }
    }
    let done = if e.vcall(actor, 0x218, &[]).bool() && e.vcall(actor, 0x214, &[]).u32() == 9 {
        true
    } else {
        word(e, p, 0x140) == 0
            && typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, p + 0xd0)
            )
    };
    if done {
        e.vcall(p, 0x118, &args![1u32]);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(p + 0xd0))
        );
    }
    e.vcall(p, 0x44, &args![actor, 0u32, 2u32, 1u32, 0u32, 1u32]);
}

/// Without furniture (+0x140) and with a non-empty furniture list
/// (+0xD0), under the lock `011e043c` (only when it can be entered at
/// once): takes the list's first entry; one with an owner is removed from
/// the list, else a random entry is taken instead (removed from the list
/// too when `remove_random`). The furniture marker is cleared after each
/// choice.
fn take_furniture(e: &mut Engine, p: u32, remove_random: bool) {
    if word(e, p, 0x140) != 0
        || typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(p + 0xd0))
        )
        .into_ret()
        .u32()
            == 0
        || !typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b130,
            crate::cell_refs::methods::modelloader_test_try_enter_critical_section(
                e,
                crate::word_as(FURNITURE_LOCK)
            )
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let first = node_item(e, p + 0xd0);
    e.mem.set_u32(p + 0x140, first);
    typed_call!(
        crate::ai::FAMILY,
        0x0092_c680,
        crate::ai::middle_high_process_p2::middle_high_process_clear_furniture_marker(
            e,
            crate::word_as(p)
        )
    );
    let furniture = word(e, p, 0x140);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(furniture))
    )
    .into_ret()
    .u32()
        != 0
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(p + 0xd0),
                crate::word_as(p + 0x140)
            )
        );
    } else {
        let count = typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(p + 0xd0))
        )
        .into_ret()
        .u32();
        let random = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_7f50,
            crate::forms::leveled_list::random_number(e)
        );
        let mut index = random % count;
        if (index as i32) >= (count as i32) {
            index = count;
        }
        let mut node = p + 0xd0;
        let mut step = 0i32;
        while step < index as i32 {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            step += 1;
        }
        let chosen = node_item(e, node);
        e.mem.set_u32(p + 0x140, chosen);
        typed_call!(
            crate::ai::FAMILY,
            0x0092_c680,
            crate::ai::middle_high_process_p2::middle_high_process_clear_furniture_marker(
                e,
                crate::word_as(p)
            )
        );
        if remove_random {
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(p + 0xd0),
                    crate::word_as(p + 0x140)
                )
            );
        }
    }
    typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(
            e,
            crate::word_as(FURNITURE_LOCK)
        )
    );
}

// Typed from 00917a70
/// `MiddleHighProcess::ProcessEat` (Xbox PDB): with the action complete
/// (slot 0x11C) only slot 0x44 runs. Otherwise like
/// [`middle_high_process_process_sleep`] with chairs (`FindBedChairs` with
/// `(actor, 1, search)`, state 4 instead of 9, the random chair removed
/// from the list too, slot 0x84 instead of dropping the furniture); when
/// done the actor eats its best food item (`Actor::Eat` with the item's
/// form, its first extra list and 1). Then slot 0x44 with `(actor, 0, 2,
/// 1, 0, 1)` and, with bit 0x400 of `008846e0`, `00884f80` and
/// `Actor::ClearMoveMode` with 0x400.
pub fn middle_high_process_process_eat(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    search: u32,
) {
    let p = this.addr();
    e.vcall(p, 0x27c, &[]);
    let food = typed_call!(
        crate::ai::FAMILY,
        0x0089_1d30,
        crate::ai::actor_p2_items::best_food_item(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if e.vcall(p, 0x11c, &[]).bool() {
        e.vcall(p, 0x44, &args![actor, 0u32, 2u32, 1u32, 0u32, 1u32]);
        return;
    }
    if e.vcall(actor, 0x218, &[]).bool()
        && e.vcall(actor, 0x214, &[]).u32() == 0
        && word(e, p, 0x140) == 0
        && typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, p + 0xd0)
        )
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0092_2670,
            crate::ai::middle_high_process::middle_high_process_find_bed_chairs(
                e,
                crate::word_as(p),
                crate::word_as(actor),
                crate::word_as(1u32),
                crate::word_as(search)
            )
        );
    }
    if e.vcall(actor, 0x218, &[]).bool() && e.vcall(actor, 0x214, &[]).u32() != 4 {
        take_furniture(e, p, true);
        let furniture = word(e, p, 0x140);
        e.vcall(p, 0x12c, &args![furniture]);
        if word(e, p, 0x140) != 0 {
            e.vcall(p, 0x7c8, &args![actor, 0u32]);
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            e.vcall(p, 0x84, &args![actor]);
        }
    }
    let done = if e.vcall(actor, 0x218, &[]).bool() && e.vcall(actor, 0x214, &[]).u32() == 4 {
        true
    } else {
        word(e, p, 0x140) == 0
            && typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, p + 0xd0)
            )
    };
    if done {
        if food != 0 {
            let mut extra = 0u32;
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, food)) != 0 {
                let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, food));
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lists));
                extra = e.mem.u32(slot);
            }
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, food));
            typed_call!(
                crate::ai::FAMILY,
                0x008c_1de0,
                crate::ai::actor_magic::eat(
                    e,
                    crate::word_as(actor),
                    crate::word_as(form),
                    crate::word_as(extra),
                    crate::word_as(1u32)
                )
            );
        }
        e.vcall(p, 0x118, &args![1u32]);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(p + 0xd0))
        );
    }
    e.vcall(p, 0x44, &args![actor, 0u32, 2u32, 1u32, 0u32, 1u32]);
    if typed_call!(
        crate::ai::FAMILY,
        0x0088_46e0,
        crate::ai::actor_frame::mover_flags(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        & 0x400
        != 0
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0088_4f80,
            crate::ai::actor_p2_speed::clear_cached_speeds(e, crate::word_as(actor))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008b_3a80,
            crate::ai::actor_steps::mover_slot_8(
                e,
                crate::word_as(actor),
                crate::word_as(0x400u32)
            )
        );
    }
}

/// Puts the default outfit back on `actor` as `CheckforNewPackage` does:
/// its base form as `TESNPC` (`006047c0` with `(1, second, 0, 1)`) or as
/// `TESCreature` (`InitDefaultWorn` with `(1, second, 1)`), where `second`
/// is cleared by a current package (slot 0x22C) with flag 0x200000.
fn reset_outfit(e: &mut Engine, p: u32, actor: u32) {
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
    let npc = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_NPC),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
    let creature = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_CREATURE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let package = e.vcall(p, 0x22c, &[]).u32();
    let mut second = 1u32;
    if package != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_1b00,
            crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
    {
        second = 0;
    }
    if npc != 0 {
        e.call(
            NPC_INIT_DEFAULT_WORN,
            &args![npc, actor, 1u32, second, 0u32, 1u32],
        );
    } else if creature != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_9e00,
            crate::forms::creature::init_default_worn(
                e,
                crate::word_as(creature),
                crate::word_as(actor),
                crate::word_as(1u32),
                crate::word_as(second),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 00917df0
/// `MiddleHighProcess::CheckforNewPackage` (Xbox PDB): nothing for an
/// actor with byte +0x104, in dialogue, alarmed or running a run-once
/// package, or whose slot 0x214 is not 0, 4 or 9. A run-once package
/// (slot 0x20C) is cleared (slot 0x214). With `force`, without a current
/// package (slot 0x22C) or once the game hour (truncated, `_ftol2`)
/// differs from `iHourPackageEvaluated` (+0xB4),
/// `LowProcess::CheckforNewPackage` runs and the hour is stored. A new
/// package resets the procedure state (+0x22A to 2, slots 0x4E4, 0x118,
/// 0x4EC with 0, process flag 0x40 cleared), deletes the objects to
/// acquire (+0x5C) and, when the previous package was of type 4 or had
/// flag 0x200000, puts the default outfit back. Returns whether a new
/// package was chosen.
pub fn middle_high_process_checkfor_new_package(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    force: u8,
) -> bool {
    let p = this.addr();
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
        || typed_call!(
            crate::ai::FAMILY,
            0x0093_36c0,
            crate::ai::mobile_object::is_in_dialogue(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        || typed_call!(
            crate::ai::FAMILY,
            0x008a_61b0,
            crate::ai::actor_alert::is_alarmed(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        || typed_call!(
            crate::ai_queries::FAMILY,
            0x0088_1570,
            crate::ai_queries::queries::is_running_run_once(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
    {
        return false;
    }
    let state = e.vcall(actor, 0x214, &[]).u32();
    if state != 0 && state != 4 && state != 9 {
        return false;
    }
    if e.vcall(p, 0x20c, &[]).u32() != 0 {
        e.vcall(p, 0x214, &[]);
    }
    let hour = typed_call!(
        crate::save::FAMILY,
        0x0086_7da0,
        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
    )
    .into_ret()
    .f64() as f32;
    let mut changed = false;
    let current = typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let mut outfit = false;
    if current != 0
        && (typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(current))
        )
        .into_ret()
        .u32()
            == 4
            || typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1b00,
                crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(current))
            )
            .into_ret()
            .bool())
    {
        outfit = true;
    }
    let evaluate = force != 0
        || e.vcall(p, 0x22c, &[]).u32() == 0
        || typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, f64::from(hour))
        )
        .into_ret()
        .u32()
            != word(e, p, 0xb4);
    if evaluate {
        changed = typed_call!(
            crate::ai::FAMILY,
            0x0090_a1a0,
            crate::ai::lowprocess::low_process_check_for_new_package(
                e,
                crate::word_as(p),
                crate::word_as(actor),
                crate::word_as(u32::from(force))
            )
        )
        .into_ret()
        .bool();
        let truncated = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, f64::from(hour))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0xb4, truncated);
    }
    if !changed {
        return false;
    }
    e.mem.set_u16(p + 0x22a, 2);
    e.vcall(p, 0x4e4, &args![0u32]);
    e.vcall(p, 0x118, &args![0u32]);
    typed_call!(
        crate::ai::FAMILY,
        0x0090_ac20,
        crate::ai::low_process::set_flag_40(e, crate::word_as(p), crate::word_as(0u32))
    );
    e.vcall(p, 0x4ec, &args![0u32]);
    while !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x5c)
    ) {
        let item = node_item(e, p + 0x5c);
        if item != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(
                    e,
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            );
        }
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), item);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(p + 0x5c),
                    crate::word_as(local)
                )
            );
        });
    }
    if outfit {
        reset_outfit(e, p, actor);
    }
    true
}

// Typed from 00918120
/// `MiddleHighProcess::ProcessPursue` (Xbox PDB): one step of pursuing
/// the target (+0x40, set through slot 0x8C when missing). Ends the move
/// against the player when flag 8 of its byte +0x680 is set. Under a
/// `TrespassPackage` a target whose slot 0x448 answers false ends the
/// procedure (slot 0x288 with `(target, 2)`). Farther than 200 units it
/// follows instead (slot 0x298 with `(actor, 0, follow_word, 1)`). A
/// `HighProcess` actor whose slot 0x4BC gives 0 gets `008bb520` with the
/// target's position. Under a trespass package: an `Actor` target whose
/// slot 0x448 answers false ends with 2; when the package's +0x94 is 0,
/// or its +0x84 exceeds +0x94 and its float +0x80 is not positive, a
/// target gets `008c0ec0`; with +0x80 not positive the procedure advances;
/// else +0x80 is lowered by the seconds passed (`0084d030`, `008db4c0`),
/// and once more past the setting `011cd2c4`. Then, when the actor is alarmed and the target is an
/// `Actor`: the player gets `005c1a00` (sleeping), an activation or combat;
/// another actor is attacked (slot 0x33C, `EnterCombat`).
pub fn middle_high_process_process_pursue(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    _unused_2: u32,
    _unused_3: u32,
    follow_word: u32,
) {
    let p = this.addr();
    if word(e, p, 0x40) == 0 {
        e.vcall(p, 0x8c, &args![actor]);
    }
    let player = e.global::<u32>(PLAYER);
    if word(e, p, 0x40) == player
        && typed_call!(
            crate::game_update::FAMILY,
            0x005a_03f0,
            crate::game_update::readers::controls_disabled(
                e,
                crate::word_as(player),
                crate::word_as(8u32)
            )
        )
        .into_ret()
        .bool()
    {
        e.vcall(p, 0x294, &args![actor]);
        return;
    }
    let running = e.vcall(p, 0x27c, &[]).u32();
    let trespass = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(running),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_PACKAGE),
            crate::word_as(TYPE_TRESPASS_PACKAGE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let target = word(e, p, 0x40);
    if trespass != 0 && target != 0 && !e.vcall(target, 0x448, &[]).bool() {
        e.vcall(p, 0x288, &args![target, 2u32]);
        return;
    }
    let current = word(e, p, 0x40);
    let distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(current),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64();
    if distance > e.global::<f64>(PURSUE_FOLLOW_DISTANCE) {
        e.vcall(p, 0x298, &args![actor, 0u32, follow_word, 1u32]);
        return;
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bb0,
        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        e.vcall(p, 0x294, &args![actor]);
    }
    if word(e, p, 0x40) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let high = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(process),
                crate::word_as(0u32),
                crate::word_as(TYPE_BASE_PROCESS),
                crate::word_as(TYPE_HIGH_PROCESS),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if high != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(process, 0x4bc, &[]).u32() == 0 {
                let target = word(e, p, 0x40);
                let at = e.vcall(target, 0x1f4, &[]).u32();
                let (x, y, z) = (word(e, at, 0), word(e, at, 4), word(e, at, 8));
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_b520,
                    crate::ai::actor_p6::rotate_towards(
                        e,
                        crate::word_as(actor),
                        crate::word_as(x),
                        crate::word_as(y),
                        crate::word_as(z),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    }
    if trespass != 0 {
        let current = word(e, p, 0x40);
        let character = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(current),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_OBJECT_REFR),
                crate::word_as(TYPE_ACTOR),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if character != 0 && !e.vcall(character, 0x448, &[]).bool() {
            e.vcall(p, 0x288, &args![actor, 2u32]);
            return;
        }
        let zero = e.global::<f64>(ZERO_DOUBLE);
        let mut warn = true;
        if typed_call!(
            crate::ai::FAMILY,
            0x0091_85e0,
            crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(trespass))
        )
        .into_ret()
        .u32()
            != 0
        {
            let warnings = typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(trespass))
            )
            .into_ret()
            .i32();
            warn = warnings
                > typed_call!(
                    crate::ai::FAMILY,
                    0x0091_85e0,
                    crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(trespass))
                )
                .into_ret()
                .u32() as i32
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0064_4790,
                    crate::forms::fields::combatformulas_read_f32_at_80(
                        e,
                        crate::word_as(trespass)
                    )
                )
                .into_ret()
                .f64()
                    <= zero;
        }
        if warn && target != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x008c_0ec0,
                crate::ai::actor_p7::faction_attacks_player(
                    e,
                    crate::word_as(target),
                    crate::word_as(actor),
                    crate::word_as(0u32),
                    crate::word_as(u32::MAX)
                )
            );
            return;
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0064_4790,
            crate::forms::fields::combatformulas_read_f32_at_80(e, crate::word_as(trespass))
        )
        .into_ret()
        .f64()
            <= zero
        {
            e.vcall(p, 0x288, &args![actor, 1u32]);
            return;
        }
        let factor = e.global::<f64>(MINUS_ONE_DOUBLE);
        let step = (typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
        )
        .into_ret()
        .f64()
            * factor) as f32;
        typed_call!(
            crate::ai::FAMILY,
            0x008d_b4c0,
            crate::ai::process_actions::highprocess_set_offset(
                e,
                crate::word_as(trespass),
                crate::word_as(step.to_bits())
            )
        );
        let time = typed_call!(
            crate::forms::FAMILY,
            0x0064_4790,
            crate::forms::fields::combatformulas_read_f32_at_80(e, crate::word_as(trespass))
        )
        .into_ret()
        .f64();
        let cap = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(PURSUE_TIME_SETTING))
        )
        .into_ret()
        .u32();
        if f64::from(e.mem.f32(cap)) < time {
            let again = (typed_call!(
                crate::forms::FAMILY,
                0x0064_4790,
                crate::forms::fields::combatformulas_read_f32_at_80(e, crate::word_as(trespass))
            )
            .into_ret()
            .f64()
                * factor) as f32;
            typed_call!(
                crate::ai::FAMILY,
                0x008d_b4c0,
                crate::ai::process_actions::highprocess_set_offset(
                    e,
                    crate::word_as(trespass),
                    crate::word_as(again.to_bits())
                )
            );
        }
    }
    let current = word(e, p, 0x40);
    let as_character = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(current),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_CHARACTER),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let current = word(e, p, 0x40);
    let as_actor = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(current),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_ACTOR),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if !typed_call!(
        crate::ai::FAMILY,
        0x008a_61b0,
        crate::ai::actor_alert::is_alarmed(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
        || as_actor == 0
    {
        return;
    }
    let player = e.global::<u32>(PLAYER);
    if as_character == player {
        if word(e, p, 0x40) == player
            && typed_call!(
                crate::ai::FAMILY,
                0x0094_df60,
                crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
            )
            .into_ret()
            .bool()
            && byte(e, player, 0x20c) == 0
        {
            typed_call!(
                crate::scripts::FAMILY,
                0x005c_1a00,
                crate::scripts::lifecycle::tesscriptfunctions_initialize_field_654(
                    e,
                    crate::word_as(player),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
            return;
        }
        let attack = if !e.vcall(p, 0x2d8, &[]).bool()
            && !typed_call!(
                crate::ai::FAMILY,
                0x008a_08c0,
                crate::ai::actor_p3::fn_008a08c0(e, crate::word_as(player))
            )
            .into_ret()
            .bool()
        {
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(player),
                    crate::word_as(actor),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool()
            {
                e.vcall(p, 0x288, &args![actor, 1u32]);
            }
            false
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_08c0,
                crate::ai::actor_p3::fn_008a08c0(e, crate::word_as(player))
            )
            .into_ret()
            .bool()
        };
        if attack {
            let player = e.global::<u32>(PLAYER);
            e.vcall(
                p,
                0x33c,
                &args![
                    actor, player, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32
                ],
            );
        }
    } else {
        e.vcall(p, 0x288, &args![actor, 2u32]);
        e.vcall(
            p,
            0x33c,
            &args![
                actor, as_actor, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32
            ],
        );
    }
}

/// The flee distance of a package: the integer behind its +0x30 when it
/// has one, else its radius (`00676280`, unsigned), as a float.
fn flee_distance(e: &mut Engine, package: u32, actor: u32) -> f32 {
    if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0 {
        let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data))
            .into_ret()
            .i32() as f32
    } else {
        let radius = typed_call!(
            crate::forms::FAMILY,
            0x0067_6280,
            crate::forms::package_place::location_radius_for(
                e,
                crate::word_as(package),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        f64::from(radius) as f32
    }
}

// Typed from 00918600
/// `MiddleHighProcess::ProcessFleeNonCombat` (Xbox PDB): sets the package
/// target (slot 0x8C, when missing) and location (slot 0x90 with
/// `(actor, 0)`). A target nearer than the flee distance makes the actor
/// flee (its slot 0x410 with `(actor, 1, 1, 1, 0, 0, -1.0, -1.0)`) and,
/// under a `FleePackage`, an actor target is added to its avoided
/// references. Without a target and with the package's slot 0x13C false,
/// the actor paths to the package location (slot 0x824) when done
/// pathing, else slot 0x350 runs with `(actor, 0x201, 1)`; otherwise a
/// moving actor ends its move.
pub fn middle_high_process_process_flee_non_combat(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let running = e.vcall(p, 0x27c, &[]).u32();
    if word(e, p, 0x40) == 0 {
        e.vcall(p, 0x8c, &args![actor]);
    }
    e.vcall(p, 0x90, &args![actor, 0u32]);
    let distance = flee_distance(e, running, actor);
    if word(e, p, 0x40) != 0 {
        let target = word(e, p, 0x40);
        let between = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        if f64::from(distance) < between {
            let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
            let minus_one_again = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
            e.vcall(
                actor,
                0x410,
                &args![
                    actor,
                    1u32,
                    1u32,
                    1u32,
                    0u32,
                    0u32,
                    minus_one_again,
                    minus_one
                ],
            );
            let running = e.vcall(p, 0x27c, &[]).u32();
            let flee = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(running),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_PACKAGE),
                    crate::word_as(TYPE_FLEE_PACKAGE),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            let target = word(e, p, 0x40);
            let avoided = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(target),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_OBJECT_REFR),
                    crate::word_as(TYPE_ACTOR),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if flee != 0 && avoided != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009f_1310,
                    crate::ai::combat_groups::flee_package_add_avoided_ref(
                        e,
                        crate::word_as(flee),
                        crate::word_as(avoided)
                    )
                );
            }
            return;
        }
    }
    let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
    if word(e, p, 0x40) == 0
        && !e
            .vcall(running, 0x13c, &args![actor, 0u32, minus_one, 0u32])
            .bool()
    {
        let cell = typed_call!(
            crate::forms::FAMILY,
            0x0067_5c20,
            crate::forms::package_place::location_cell(
                e,
                crate::word_as(running),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        e.with_stack(12, |e, point| {
            typed_call!(
                crate::forms::FAMILY,
                0x0067_5de0,
                crate::forms::package_place::location_coord(
                    e,
                    crate::word_as(running),
                    crate::word_as(point),
                    crate::word_as(actor)
                )
            );
            if typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            {
                let world = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5d70,
                    crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                        e,
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let at = point.addr();
                let (x, y, z) = (word(e, at, 0), word(e, at, 4), word(e, at, 8));
                e.vcall(p, 0x824, &args![actor, x, y, z, cell, world]);
            } else {
                e.vcall(p, 0x350, &args![actor, 0x201u32, 1u32]);
            }
        });
    } else if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bb0,
        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        e.vcall(p, 0x294, &args![actor]);
    }
}

/// The end of a flee step: the package's byte +0x94 set (`00810530` with
/// 1), the seconds passed added to its +0x90 (`00898250`), and the
/// procedure advanced (slot 0x288) once the setting `011cd348` is not
/// above `start` (the package's +0x90 at the start of the step).
fn flee_tick(e: &mut Engine, p: u32, actor: u32, flee: u32, start: f32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0530,
        crate::magic::magic_ball_projectile::fn_00810530(
            e,
            crate::word_as(flee),
            crate::word_as(1u32)
        )
    );
    let passed = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
    )
    .into_ret()
    .f64() as f32;
    typed_call!(
        crate::ai::FAMILY,
        0x0089_8250,
        crate::ai::actor_p3::fn_00898250(e, crate::word_as(flee), crate::word_as(passed.to_bits()))
    );
    let limit = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(FLEE_TIME_SETTING))
    )
    .into_ret()
    .u32();
    let limit = e.mem.f32(limit);
    // FCOMPP with the setting on top; JP skips when it is greater or
    // unordered.
    if f64::from(limit) <= f64::from(start) {
        e.vcall(p, 0x288, &args![actor, 1u32]);
    }
}

// Typed from 00918860
/// `MiddleHighProcess::ProcessFlee` (Xbox PDB): a package spell (slot
/// 0x4C) is cast on the actor once loaded (`MagicCaster::CastSpell` from
/// the actor's +0x88 at its +0x94, then unloaded and cleared through slot
/// 0x50), or preloaded and the step ends. Under a `FleePackage` with a
/// target reference: `009f1830` updates it; without an avoided reference
/// nearby the flee time runs ([`flee_tick`]); an actor whose slot 0x214
/// gives 4 or 9 runs slot 0x418; otherwise, in a cell, the time runs down
/// and, nearer than the setting `011ce570` (cells with `00425fd0`) or
/// `011cf998` and done pathing, the actor flees: `+0xA4` counts down, and
/// without the package's door (+0xA4) a `PathingRequestFlee` (heading,
/// radius, `009f1440`, 1000.0) is handed to `Actor::SetPathfindingFlee`,
/// else it paths to the door (slot 0x824). Still pathing, only the unused
/// elapsed-hours calls run; done, the flee time runs.
pub fn middle_high_process_process_flee(e: &mut Engine, this: Ptr<MiddleHighProcess>, actor: u32) {
    let p = this.addr();
    let running = e.vcall(p, 0x27c, &[]).u32();
    let flee = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(running),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_PACKAGE),
            crate::word_as(TYPE_FLEE_PACKAGE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let mut target = 0u32;
    if e.vcall(p, 0x4c, &[]).u32() != 0 {
        let spell = e.vcall(p, 0x4c, &[]).u32();
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_b470,
            crate::magic::effect_updates::magic_item_is_loaded(e, crate::word_as(spell))
        )
        .into_ret()
        .bool()
        {
            let magic_target = if actor == 0 { 0 } else { actor + 0x94 };
            let spell = e.vcall(p, 0x4c, &[]).u32();
            typed_call!(
                crate::magic::FAMILY,
                0x0081_5480,
                crate::magic::magic_caster::magic_caster_cast_spell(
                    e,
                    crate::word_as(actor + 0x88),
                    crate::word_as(spell),
                    crate::word_as(magic_target),
                    crate::word_as(0u32)
                )
            );
            let spell = e.vcall(p, 0x4c, &[]).u32();
            typed_call!(
                crate::magic::FAMILY,
                0x0040_b800,
                crate::magic::effect_updates::magic_item_unload(
                    e,
                    crate::word_as(spell),
                    crate::word_as(0u32)
                )
            );
            e.vcall(p, 0x50, &args![0u32]);
        } else {
            let spell = e.vcall(p, 0x4c, &[]).u32();
            if !typed_call!(
                crate::magic::FAMILY,
                0x0040_b6b0,
                crate::magic::effect_updates::magic_item_is_loading(e, crate::word_as(spell))
            )
            .into_ret()
            .bool()
            {
                let spell = e.vcall(p, 0x4c, &[]).u32();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_a420,
                    crate::magic::effect_updates::magic_item_preload(
                        e,
                        crate::word_as(spell),
                        crate::word_as(0u32)
                    )
                );
            }
            return;
        }
    }
    if flee == 0 {
        return;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009f_1830,
        crate::ai::combat_coordination::prune_avoidance_spheres(
            e,
            crate::word_as(flee),
            crate::word_as(p)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, flee)) != 0 {
        let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, flee));
        if typed_call!(
            crate::forms::FAMILY,
            0x0068_0020,
            crate::forms::package_target::targ_reference(e, crate::word_as(data))
        )
        .into_ret()
        .u32()
            != 0
        {
            let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, flee));
            target = typed_call!(
                crate::forms::FAMILY,
                0x0068_0020,
                crate::forms::package_target::targ_reference(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
        }
    }
    if target == 0 {
        return;
    }
    let start = typed_call!(
        crate::pathing::FAMILY,
        0x006c_a4e0,
        crate::pathing::builder_accessors::initial_heading(e, crate::word_as(flee))
    )
    .into_ret()
    .f64() as f32;
    let avoided = typed_call!(
        crate::ai::FAMILY,
        0x009f_1210,
        crate::ai::combat_coordination::flee_package_get_closest_avoided_ref(
            e,
            crate::word_as(flee),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32();
    if avoided == 0 {
        flee_tick(e, p, actor, flee, start);
        return;
    }
    let state = e.vcall(actor, 0x214, &[]).u32();
    if state == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 {
        e.vcall(actor, 0x418, &[]);
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if cell == 0 {
        return;
    }
    let factor = e.global::<f64>(MINUS_ONE_DOUBLE);
    let back = (x87_step(
        typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
        )
        .into_ret()
        .f64(),
    ) * factor)
        .single();
    typed_call!(
        crate::ai::FAMILY,
        0x0089_8250,
        crate::ai::actor_p3::fn_00898250(e, crate::word_as(flee), crate::word_as(back.to_bits()))
    );
    let distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(avoided),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64() as f32;
    let setting = if typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    )
    .into_ret()
    .bool()
    {
        FLEE_NEAR_CELL_SETTING
    } else {
        FLEE_NEAR_SETTING
    };
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    let near = x87_quiet(e.mem.f32(value));
    if f64::from(near) > f64::from(distance)
        && typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
    {
        let door = typed_call!(
            crate::forms::FAMILY,
            0x005e_3fc0,
            crate::forms::run_005e::impact_set_id(e, crate::word_as(flee))
        )
        .into_ret()
        .u32();
        let countdown = f64::from(e.mem.f32(p + 0xa4));
        if countdown > 0.0 || countdown.is_nan() {
            let passed = typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
            )
            .into_ret()
            .f64();
            e.mem
                .set_f32(p + 0xa4, (x87_step(countdown) - passed).single());
        }
        if door == 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x009f_1140,
                crate::ai::operations::flee_package_find_teleport_door(
                    e,
                    crate::word_as(flee),
                    crate::word_as(actor),
                    crate::word_as(avoided)
                )
            );
            e.with_stack(0xbc, |e, request| {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_5390,
                    crate::pathing::requests::flee_new(e, crate::word_as(request))
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_29f0,
                    crate::pathing::requests::fill_from_actor(
                        e,
                        crate::word_as(request),
                        crate::word_as(actor)
                    )
                );
                let heading = e.vcall(actor, 0x2bc, &args![0u32]).f64() as f32;
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2bb0,
                    crate::pathing::requests::set_initial_heading(
                        e,
                        crate::word_as(request),
                        crate::word_as(heading.to_bits())
                    )
                );
                if e.vcall(actor, 0x21c, &[]).bool() {
                    let object = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .u32()
                        + 0x30;
                    let flag = e.vcall(object, 0x28, &[]).u8();
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_2b50,
                        crate::pathing::requests::set_cant_open_doors(
                            e,
                            crate::word_as(request),
                            crate::word_as(u32::from(flag))
                        )
                    );
                }
                let radius = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_6280,
                    crate::forms::package_place::location_radius_for(
                        e,
                        crate::word_as(flee),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let radius = f64::from(radius) as f32;
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_3b00,
                    crate::pathing::pathfind_request_fields::set_target_radius(
                        e,
                        crate::word_as(request),
                        crate::word_as(radius.to_bits())
                    )
                );
                let mode = typed_call!(
                    crate::ai::FAMILY,
                    0x009f_1440,
                    crate::ai::combat_coordination::add_avoidance_sphere(e, crate::word_as(flee))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_61e0,
                    crate::pathing::pathfind_cover_objects::set_avoid_node_array(
                        e,
                        crate::word_as(request),
                        crate::word_as(mode)
                    )
                );
                let range = x87_quiet_bits(e.global::<u32>(FLEE_PATH_RANGE));
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_7610,
                    crate::forms::unplaced_a_004::set_float_b0(
                        e,
                        crate::word_as(request),
                        crate::word_as(range)
                    )
                );
                if door != 0 {
                    e.with_stack(0x34, |e, location| {
                        let built = e
                            .call(PATHING_LOCATION_CONSTRUCT, &args![location, door])
                            .u32();
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006d_1bc0,
                            crate::pathing::pathfind_accessors::set_embedded_location(
                                e,
                                crate::word_as(request),
                                crate::word_as(built)
                            )
                        );
                        typed_call!(
                            crate::forms::FAMILY,
                            0x004f_f7e0,
                            crate::forms::fields::write_save_game_vtable(
                                e,
                                crate::word_as(location)
                            )
                        );
                    });
                } else {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x008d_f000,
                        crate::dispatch::forward::highprocess_forward_to_member(
                            e,
                            crate::word_as(request)
                        )
                    );
                }
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_b630,
                    crate::ai::actor_p6::set_pathfinding_flee(
                        e,
                        crate::word_as(actor),
                        crate::word_as(request)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_ad70,
                    crate::pathing::pathfind_solvers_a::request_base_destruct(
                        e,
                        crate::word_as(request)
                    )
                );
            });
        } else {
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(door)
                )
            )
            .into_ret()
            .u32();
            let door_cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(door))
            )
            .into_ret()
            .u32();
            let at = e.vcall(door, 0x1f4, &[]).u32();
            let (x, y, z) = (word(e, at, 0), word(e, at, 4), word(e, at, 8));
            if !e
                .vcall(p, 0x824, &args![actor, x, y, z, door_cell, world])
                .bool()
            {
                return;
            }
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0530,
            crate::magic::magic_ball_projectile::fn_00810530(
                e,
                crate::word_as(flee),
                crate::word_as(0u32)
            )
        );
        let undo = (x87_step(
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_a4e0,
                crate::pathing::builder_accessors::initial_heading(e, crate::word_as(flee))
            )
            .into_ret()
            .f64(),
        ) * factor)
            .single();
        typed_call!(
            crate::ai::FAMILY,
            0x0089_8250,
            crate::ai::actor_p3::fn_00898250(
                e,
                crate::word_as(flee),
                crate::word_as(undo.to_bits())
            )
        );
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bb0,
        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        unused_hours_calls(e, p);
    } else {
        flee_tick(e, p, actor, flee, start);
    }
}

/// Copies the three floats slot 0x1F4 of `reference` points at into the
/// process's last-seen position (+0xFC).
fn store_last_seen(e: &mut Engine, p: u32, reference: u32) {
    let at = e.vcall(reference, 0x1f4, &[]).u32();
    for offset in [0u32, 4, 8] {
        let value = word(e, at, offset);
        e.mem.set_u32(p + 0xfc + offset, value);
    }
}

// Typed from 00918ee0
/// `MiddleHighProcess::ProcessFollow` (Xbox PDB): one step of following
/// the target (+0x40). A package with flag 0x10000 stops when the player
/// test `00962720` answers true or the player's count (`00962620`)
/// reached the integer setting `011cdad0`, else `00674f30` runs with 0.
/// A missing or flagged (form flag 0x20) target is set again (slot 0x8C)
/// and its position remembered (+0xFC); without one the procedure
/// advances when `advance`. A follow package (type 1) whose location
/// (type below 2) the package's slot 0x13C accepts, ends: the procedure
/// advances when `advance`, and a created package is dropped (slot 0x214
/// or 0x234) before `CheckforNewPackage`. Otherwise the actor paths
/// (`Actor::SetMoveMode` with `move_mode`, slot 0x824) when the target
/// moved more than the setting `011cd950` since last seen, or is beyond
/// the package radius while the actor is done pathing. Within the radius
/// a moving actor stops (`Actor::EndMovement`). The fifth word is not
/// read.
pub fn middle_high_process_process_follow(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    advance: u8,
    move_mode: u32,
    _unused_4: u32,
) {
    let p = this.addr();
    let running = e.vcall(p, 0x27c, &[]).u32();
    if running != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_6290,
            crate::ai::actor_alert::package_flag_10000(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
    {
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            crate::ai::FAMILY,
            0x0096_2720,
            crate::ai::player_character_p3::fn_00962720(
                e,
                crate::word_as(player),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
        let player = e.global::<u32>(PLAYER);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x0096_2620,
            crate::ai::player_character_p3::fn_00962620(e, crate::word_as(player))
        )
        .into_ret()
        .i32();
        let limit = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(
                e,
                crate::word_as(FOLLOW_COUNT_LIMIT_SETTING)
            )
        )
        .into_ret()
        .u32();
        if count >= e.mem.i32(limit) {
            return;
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0067_4f30,
            crate::forms::package::set_pack_flag_10000(
                e,
                crate::word_as(running),
                crate::word_as(0u32)
            )
        );
    }
    let reset = if word(e, p, 0x40) == 0 {
        true
    } else {
        let target = word(e, p, 0x40);
        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
    };
    if reset {
        e.vcall(p, 0x8c, &args![actor]);
        if word(e, p, 0x40) != 0 {
            let target = word(e, p, 0x40);
            store_last_seen(e, p, target);
        }
    }
    if word(e, p, 0x40) == 0 {
        if advance != 0 {
            e.vcall(p, 0x288, &args![actor, 1u32]);
        }
        return;
    }
    let target = word(e, p, 0x40);
    let mut distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(target),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64() as f32;
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(actor)
        )
    );
    let target = word(e, p, 0x40);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(target)
        )
    );
    let radius = typed_call!(
        crate::forms::FAMILY,
        0x0067_87e0,
        crate::forms::package_place::radius_actor_to_ref_target(
            e,
            crate::word_as(running),
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64() as f32;
    let saved = word(e, p, 0x40);
    let mut finished = saved == 0;
    if !finished
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            == 1
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            != 0
    {
        let location = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_8ca0,
            crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
        )
        .into_ret()
        .i32()
            < 2
        {
            let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
            finished = e
                .vcall(running, 0x13c, &args![actor, 0u32, minus_one, 0u32])
                .bool();
        }
    }
    if finished {
        if advance != 0 {
            e.vcall(p, 0x288, &args![actor, 1u32]);
            if typed_call!(
                crate::forms::FAMILY,
                0x0067_4d40,
                crate::forms::package::is_created(e, crate::word_as(running))
            )
            .into_ret()
            .bool()
            {
                if e.vcall(p, 0x20c, &[]).u32() != 0 {
                    e.vcall(p, 0x214, &[]);
                } else {
                    e.vcall(p, 0x234, &[]);
                }
                e.vcall(p, 0x24, &args![actor, 0u32]);
                return;
            }
            if !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            {
                e.vcall(p, 0x294, &args![actor]);
            }
        }
    } else {
        let target = word(e, p, 0x40);
        let at = e.vcall(target, 0x1f4, &[]).u32();
        let moved = e.with_stack(12, |e, offset| {
            let result = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(p + 0xfc),
                    crate::word_as(offset),
                    crate::word_as(at)
                )
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(result))
            )
            .into_ret()
            .f64() as f32
        });
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(FOLLOW_MOVED_SETTING))
        )
        .into_ret()
        .u32();
        let limit = e.mem.f32(value);
        let go = if f64::from(limit) < f64::from(moved) {
            true
        } else {
            f64::from(radius) < f64::from(distance)
                && typed_call!(
                    crate::ai::FAMILY,
                    0x008b_3bb0,
                    crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
        };
        if go {
            e.call(ACTOR_SET_MOVE_MODE, &args![actor, move_mode]);
            if !setup_path_to(e, p, actor, |e| {
                let target = word(e, p, 0x40);
                e.vcall(target, 0x1f4, &[]).u32()
            }) {
                return;
            }
            let target = word(e, p, 0x40);
            store_last_seen(e, p, target);
        }
        if !typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            unused_hours_calls(e, p);
        }
    }
    distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(saved),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64() as f32;
    if f64::from(radius) > f64::from(distance)
        && !typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0087_faa0,
            crate::ai::actor_core_values::end_movement(e, crate::word_as(actor))
        );
    }
}

/// Slot 0x824 (`SetupPathFinding`) toward `reference`: its worldspace,
/// its cell and then its position (slot 0x1F4), as the pushes run.
fn setup_path_to_reference(e: &mut Engine, p: u32, actor: u32, reference: u32) -> bool {
    let world = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    let at = e.vcall(reference, 0x1f4, &[]).u32();
    let (x, y, z) = (word(e, at, 0), word(e, at, 4), word(e, at, 8));
    e.vcall(p, 0x824, &args![actor, x, y, z, cell, world])
        .bool()
}

/// Slot 0x824 toward the package location of `package` (its world, cell
/// and coordinates, in that order).
fn setup_path_to_location(e: &mut Engine, p: u32, actor: u32, package: u32) -> bool {
    let world = typed_call!(
        crate::forms::FAMILY,
        0x0067_5a50,
        crate::forms::package_place::location_world(
            e,
            crate::word_as(package),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32();
    let cell = typed_call!(
        crate::forms::FAMILY,
        0x0067_5c20,
        crate::forms::package_place::location_cell(
            e,
            crate::word_as(package),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32();
    e.with_stack(12, |e, out| {
        let coord = typed_call!(
            crate::forms::FAMILY,
            0x0067_5de0,
            crate::forms::package_place::location_coord(
                e,
                crate::word_as(package),
                crate::word_as(out),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        let (x, y, z) = (word(e, coord, 0), word(e, coord, 4), word(e, coord, 8));
        e.vcall(p, 0x824, &args![actor, x, y, z, cell, world])
            .bool()
    })
}

/// `TESDataHandler::EnumReferencesCloseToPoint` around `actor` with the
/// radius at `01030020` (5000.0) and `callback`.
fn enumerate_near_actor(e: &mut Engine, actor: u32, callback: u32) {
    let radius = x87_quiet_bits(e.global::<u32>(TRAVEL_SEARCH_RADIUS));
    let first = e.vcall(actor, 0x1f4, &[]).u32();
    let radius_again = x87_quiet_bits(e.global::<u32>(TRAVEL_SEARCH_RADIUS));
    let second = e.vcall(actor, 0x1f4, &[]).u32();
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let handler = e.global::<u32>(DATA_HANDLER);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_f280,
        crate::forms::components::tes_data_handler_enum_references_close_to_point(
            e,
            crate::word_as(handler),
            crate::word_as(cell),
            crate::word_as(second),
            crate::word_as(radius_again),
            crate::word_as(first),
            crate::word_as(radius),
            crate::word_as(callback),
            crate::word_as(actor)
        )
    );
}

/// The package's slot 0x13C with `(actor, 0, -1.0, 0)`.
fn package_reached(e: &mut Engine, package: u32, actor: u32) -> bool {
    let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
    e.vcall(package, 0x13c, &args![actor, 0u32, minus_one, 0u32])
        .bool()
}

/// The sitting part of an arrived travel package while the player sleeps
/// or rests: the actor is placed on the furniture's marker (heading, the
/// marker's target offset rotated by the heading, the marker taken), its
/// sit state set (slot 0x4C0: 6 then 9 to sleep, 1 then 4 to sit) once
/// the dynamic idle is loaded (slot 0x4D8).
fn travel_place_in_furniture(e: &mut Engine, p: u32, actor: u32, running: u32, location: u32) {
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, location));
    let furniture = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_FURNITURE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let mark = e.vcall(p, 0x4d4, &[]).u32();
    let heading = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8650,
        crate::cell_refs::reference_updates::tesobjectrefr_get_offset(e, crate::word_as(mark))
    )
    .into_ret()
    .f64() as f32;
    e.vcall(actor, 0x2c4, &args![heading.to_bits()]);
    e.with_stack(0x3c, |e, locals| {
        let offset = locals.addr();
        let rotation = offset + 0xc;
        let scratch = offset + 0x30;
        let scale = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(actor))
        )
        .into_ret()
        .f64() as f32;
        let markers = typed_call!(
            crate::forms::FAMILY,
            0x0050_94b0,
            crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(mark))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0050_9920,
            crate::forms::record_values::tes_furniture_get_marker_target_offset(
                e,
                crate::word_as(furniture),
                crate::word_as(offset),
                crate::word_as(markers),
                crate::word_as(scale.to_bits())
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        let heading = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8650,
            crate::cell_refs::reference_updates::tesobjectrefr_get_offset(e, crate::word_as(mark))
        )
        .into_ret()
        .f64() as f32;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(rotation),
                crate::word_as(heading.to_bits())
            )
        );
        let rotated = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(rotation),
                crate::word_as(scratch),
                crate::word_as(offset)
            )
        )
        .addr();
        for index in [0u32, 4, 8] {
            let value = word(e, rotated, index);
            e.mem.set_u32(offset + index, value);
        }
        let index = u32::from(byte(e, p, 0x144));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8020,
            crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                e,
                crate::word_as(location),
                crate::word_as(index),
                crate::word_as(1u32)
            )
        );
        let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mark));
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(point),
                crate::word_as(scratch),
                crate::word_as(offset)
            )
        )
        .addr();
        e.vcall(actor, 0x2a8, &args![sum]);
    });
    let markers = typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(mark))
    )
    .into_ret()
    .u32();
    let angle = typed_call!(
        crate::forms::FAMILY,
        0x0050_99c0,
        crate::forms::record_values::query_limit(
            e,
            crate::word_as(furniture),
            crate::word_as(markers)
        )
    )
    .into_ret()
    .f64() as f32;
    typed_call!(
        crate::ai::FAMILY,
        0x0093_1d30,
        crate::ai::mobile_object::turn_by(
            e,
            crate::word_as(actor),
            crate::word_as(angle.to_bits())
        )
    );
    let sleep = typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(running))
    )
    .into_ret()
    .u32()
        == 4;
    let furniture_ref = word(e, p, 0x140);
    let index = u32::from(byte(e, p, 0x144));
    if sleep {
        e.vcall(p, 0x4c0, &args![actor, 6u32, furniture_ref, index]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x284, &args![1u32]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0xc4, &args![actor, 0u32]);
    } else {
        e.vcall(p, 0x4c0, &args![actor, 1u32, furniture_ref, index]);
    }
    if !e.vcall(p, 0x4d8, &args![actor]).bool() {
        return;
    }
    let furniture_ref = word(e, p, 0x140);
    let index = u32::from(byte(e, p, 0x144));
    if sleep {
        let face = typed_call!(
            crate::ai::FAMILY,
            0x008a_dcb0,
            crate::ai::actor_life_state::face_animation_data(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        if face != 0 {
            e.vcall(face, 0xd8, &args![1u32, 0u32]);
        }
        let furniture_ref = word(e, p, 0x140);
        let index = u32::from(byte(e, p, 0x144));
        e.vcall(p, 0x4c0, &args![actor, 9u32, furniture_ref, index]);
    } else {
        e.vcall(p, 0x4c0, &args![actor, 4u32, furniture_ref, index]);
    }
}

// Typed from 00919320
/// `MiddleHighProcess::ProcessTravel` (Xbox PDB): one step of travelling
/// to the package location. The actor paths there (`Actor::SetMoveMode`
/// with `move_mode`, slot 0x824) when `check_location` and the package's
/// slot 0x13C says it is not there, or when done pathing, not there and
/// `00915ef0` answers false. The location reference is the package's (or
/// +0x44 without a run-once package); type 5 uses radius 20.0. Furniture
/// at the location becomes the process's furniture; an actor whose slot
/// 0x214 is non-zero has arrived, one whose marker is taken while still
/// pathing gives up (slot 0x84, procedure advanced). On arrival: searches
/// near the actor (`EnumReferencesCloseToPoint` with `0090d480` once,
/// locking the location, and with `0090d570`) as the package asks
/// (`00670f40`, `00670f60`), unequips the weapon once for packages with
/// flag 0x200000, then sits in the furniture (states 4 and 9 end the step;
/// a sleeping player has the actor placed at once, else it aligns), or at
/// `011ca248` or a location of type 3 takes its heading (slot 0x2C4);
/// ends the move and advances. Not arrived: furniture's closest free
/// marker is pathed to (or the procedure jumps to its last step), else an
/// actor at the location is followed when it moved more than the setting
/// `011cd950` or is out of the radius. The fifth word is not read.
pub fn middle_high_process_process_travel(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    check_location: u8,
    advance: u8,
    move_mode: u32,
    _unused_4: u32,
) {
    let p = this.addr();
    let running = e.vcall(p, 0x27c, &[]).u32();
    let go = if check_location != 0 && !package_reached(e, running, actor) {
        true
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
            && !package_reached(e, running, actor)
            && typed_call!(
                crate::dispatch::FAMILY,
                0x0091_5ef0,
                crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                    e,
                    crate::word_as(this),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u8()
                == 0
    };
    if go {
        e.call(ACTOR_SET_MOVE_MODE, &args![actor, move_mode]);
        if !setup_path_to_location(e, p, actor, running) {
            return;
        }
    }
    let distance = e.with_stack(12, |e, out| {
        let coord = typed_call!(
            crate::forms::FAMILY,
            0x0067_5de0,
            crate::forms::package_place::location_coord(
                e,
                crate::word_as(running),
                crate::word_as(out),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2380,
            crate::refr_3d::queries::fn_00572380(e, crate::word_as(actor), crate::word_as(coord))
        )
        .into_ret()
        .f64() as f32
    });
    let mut radius = typed_call!(
        crate::forms::FAMILY,
        0x0067_8670,
        crate::forms::package_place::radius_actor_to_location(
            e,
            crate::word_as(running),
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64() as f32;
    let mut location = 0u32;
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
    )
    .into_ret()
    .u32()
        != 0
    {
        let data = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
        )
        .into_ret()
        .u32();
        location = typed_call!(
            crate::ai_queries::FAMILY,
            0x0067_f390,
            crate::ai_queries::queries::location_reference(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
    }
    if word(e, p, 0x44) != 0 && e.vcall(p, 0x20c, &[]).u32() == 0 {
        location = word(e, p, 0x44);
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(running))
    )
    .into_ret()
    .u32()
        == 5
    {
        radius = x87_quiet(e.global::<f32>(TRAVEL_SMALL_RADIUS));
    }
    let arrived = if location != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(location))
        )
        .into_ret()
        .bool()
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            != 5
    {
        if word(e, p, 0x140) == 0 {
            e.mem.set_u32(p + 0x140, location);
            typed_call!(
                crate::ai::FAMILY,
                0x0092_c680,
                crate::ai::middle_high_process_p2::middle_high_process_clear_furniture_marker(
                    e,
                    crate::word_as(p)
                )
            );
        }
        if e.vcall(actor, 0x214, &[]).u32() != 0 {
            true
        } else {
            if e.vcall(actor, 0x214, &[]).u32() == 0 {
                let furniture = word(e, p, 0x140);
                let index = u32::from(byte(e, p, 0x144));
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7f80,
                    crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_used(
                        e,
                        crate::word_as(furniture),
                        crate::word_as(index),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                    && !typed_call!(
                        crate::ai::FAMILY,
                        0x008b_3bb0,
                        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .bool()
                {
                    e.vcall(p, 0x84, &args![actor]);
                    e.vcall(p, 0x288, &args![actor, 1u32]);
                    return;
                }
            }
            package_reached(e, running, actor)
        }
    } else {
        package_reached(e, running, actor)
    };
    if arrived
        || typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            != 0
    {
        if !e.vcall(p, 0x1bc, &[]).bool() {
            if typed_call!(
                crate::forms::FAMILY,
                0x0067_0f40,
                crate::forms::package::pack_flag_20(e, crate::word_as(running))
            )
            .into_ret()
            .bool()
            {
                enumerate_near_actor(e, actor, TRAVEL_SEARCH_CALLBACK_A);
            }
            e.vcall(p, 0x1c0, &args![1u32]);
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_0f60,
            crate::forms::package::pack_flag_100(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
        {
            enumerate_near_actor(e, actor, TRAVEL_SEARCH_CALLBACK_B);
        }
        if running != 0
            && byte(e, p, 0x189) == 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1b00,
                crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(running))
            )
            .into_ret()
            .bool()
        {
            e.mem.set_u8(p + 0x189, 1);
            let weapon = e.vcall(p, 0x148, &[]).u32();
            if weapon != 0 {
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_c790,
                    crate::ai::actor_p2_equip::queue_un_equip_object(
                        e,
                        crate::word_as(actor),
                        crate::word_as(form),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        if location != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8680,
                crate::cell_refs::methods::tes_object_refr_is_furniture(
                    e,
                    crate::word_as(location)
                )
            )
            .into_ret()
            .bool()
        {
            let state = e.vcall(actor, 0x214, &[]).u32();
            if state == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 {
                if advance != 0 {
                    e.vcall(p, 0x288, &args![actor, 1u32]);
                }
                e.vcall(p, 0x294, &args![actor]);
                return;
            }
            let player = e.global::<u32>(PLAYER);
            if typed_call!(
                crate::ai::FAMILY,
                0x0094_df60,
                crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
            )
            .into_ret()
            .bool()
            {
                travel_place_in_furniture(e, p, actor, running, location);
            } else {
                typed_call!(crate::ai::FAMILY, 0x0092_1350, crate::ai::process_actions::middle_high_process_align_to_furniture_and_add_post_anim_sit_sleep(e, crate::word_as(p), crate::word_as(actor)));
            }
            return;
        }
        let faces = if location != 0
            && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, location))
                == e.global::<u32>(ACTIVATE_FORM_A)
        {
            true
        } else if typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            != 0
        {
            let data = typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0067_8ca0,
                crate::forms::records::package_location_get_loc_type(e, crate::word_as(data))
            )
            .into_ret()
            .i32()
                == 3
        } else {
            false
        };
        if faces
            && typed_call!(
                crate::dispatch::FAMILY,
                0x0091_5ef0,
                crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                    e,
                    crate::word_as(this),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u8()
                == 0
            && e.vcall(actor, 0x214, &[]).u32() == 0
        {
            let heading = if location != 0 {
                let data = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_0830,
                    crate::extra_data::objects::angles_of(e, crate::word_as(location))
                )
                .into_ret()
                .u32();
                x87_quiet(e.mem.f32(data + 8))
            } else {
                e.with_stack(12, |e, out| {
                    let data = e.vcall(actor, 0x16c, &args![out]).u32();
                    x87_quiet(e.mem.f32(data + 8))
                })
            };
            e.vcall(actor, 0x2c4, &args![x87_quiet(heading).to_bits()]);
        }
        e.vcall(p, 0x294, &args![actor]);
        if advance != 0
            && (typed_call!(
                crate::dispatch::FAMILY,
                0x0091_5ef0,
                crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                    e,
                    crate::word_as(this),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u8()
                == 0
                || !typed_call!(
                    crate::forms::FAMILY,
                    0x0067_efd0,
                    crate::forms::package_list::is_missable(e, crate::word_as(running))
                )
                .into_ret()
                .bool())
        {
            e.vcall(p, 0x288, &args![actor, 1u32]);
        }
        return;
    }
    if actor == 0 {
        return;
    }
    let state = e.vcall(actor, 0x214, &[]).u32();
    if state == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 {
        e.vcall(actor, 0x418, &[]);
        return;
    }
    if location != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(location))
        )
        .into_ret()
        .bool()
    {
        let at = e.vcall(actor, 0x1f4, &[]).u32();
        let marker = e.with_stack(16, |e, locals| {
            let point = locals.addr();
            let index = locals.addr() + 12;
            for offset in [0u32, 4, 8] {
                let value = word(e, at, offset);
                e.mem.set_u32(point + offset, value);
            }
            e.mem.set_u32(index, 0);
            if word(e, p, 0x140) == 0 {
                e.mem.set_u32(p + 0x140, location);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0092_c680,
                    crate::ai::middle_high_process_p2::middle_high_process_clear_furniture_marker(
                        e,
                        crate::word_as(p)
                    )
                );
            }
            let furniture = word(e, p, 0x140);
            let found = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_86b0,
                crate::cell_refs::object_refr_p2::tes_object_refr_get_closest_free_marker(
                    e,
                    crate::word_as(furniture),
                    crate::word_as(point),
                    crate::word_as(1u32),
                    crate::word_as(1u32),
                    crate::word_as(p + 0x148),
                    crate::word_as(index),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool();
            found.then(|| e.mem.u8(index))
        });
        match marker {
            Some(index) => {
                let world = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_5a50,
                    crate::forms::package_place::location_world(
                        e,
                        crate::word_as(running),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let cell = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_5c20,
                    crate::forms::package_place::location_cell(
                        e,
                        crate::word_as(running),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let (x, y, z) = (word(e, p, 0x148), word(e, p, 0x14c), word(e, p, 0x150));
                if !e
                    .vcall(p, 0x824, &args![actor, x, y, z, cell, world])
                    .bool()
                {
                    return;
                }
                e.mem.set_u32(p + 0x140, location);
                e.mem.set_u8(p + 0x144, index);
            }
            None => {
                e.vcall(p, 0x294, &args![actor]);
                let procedure = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
                )
                .into_ret()
                .u32();
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a820,
                    crate::ai::combat_behavior::procedure_get_procedure_count(
                        e,
                        crate::word_as(procedure)
                    )
                )
                .into_ret()
                .u32();
                e.vcall(p, 0x284, &args![count.wrapping_sub(1)]);
            }
        }
        return;
    }
    let mut destination = 0u32;
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
    )
    .into_ret()
    .u32()
        != 0
    {
        let data = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x0067_f390,
            crate::ai_queries::queries::location_reference(e, crate::word_as(data))
        )
        .into_ret()
        .u32()
            != 0
        {
            let data = typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
            )
            .into_ret()
            .u32();
            let reference = typed_call!(
                crate::ai_queries::FAMILY,
                0x0067_f390,
                crate::ai_queries::queries::location_reference(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
            destination = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(reference),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_OBJECT_REFR),
                    crate::word_as(TYPE_ACTOR),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
        }
    }
    if destination == 0 {
        return;
    }
    let at = e.vcall(destination, 0x1f4, &[]).u32();
    let moved = e.with_stack(12, |e, offset| {
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(p + 0xfc),
                crate::word_as(offset),
                crate::word_as(at)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(result))
        )
        .into_ret()
        .f64() as f32
    });
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(FOLLOW_MOVED_SETTING))
    )
    .into_ret()
    .u32();
    let limit = e.mem.f32(value);
    let follow = if f64::from(limit) < f64::from(moved) {
        true
    } else {
        f64::from(radius) < f64::from(distance)
            && typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
    };
    if follow && setup_path_to_reference(e, p, actor, destination) {
        store_last_seen(e, p, destination);
    }
}

/// The escort-distance check of a follow-like procedure in
/// [`middle_high_process_update`] (procedure kind 13).
fn update_follow_target(e: &mut Engine, p: u32, actor: u32, running: u32) {
    typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(running))
    );
    if word(e, p, 0x40) == 0 {
        e.vcall(p, 0x8c, &args![actor]);
    }
    let flagged = if word(e, p, 0x40) == 0 {
        true
    } else {
        let target = word(e, p, 0x40);
        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
    };
    if flagged {
        e.vcall(p, 0x288, &args![actor, 1u32]);
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_6290,
        crate::ai::actor_alert::package_flag_10000(e, crate::word_as(running))
    )
    .into_ret()
    .bool()
    {
        let player = e.global::<u32>(PLAYER);
        if !typed_call!(
            crate::ai::FAMILY,
            0x0096_2720,
            crate::ai::player_character_p3::fn_00962720(
                e,
                crate::word_as(player),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .bool()
        {
            let player = e.global::<u32>(PLAYER);
            let count = typed_call!(
                crate::ai::FAMILY,
                0x0096_2620,
                crate::ai::player_character_p3::fn_00962620(e, crate::word_as(player))
            )
            .into_ret()
            .i32();
            let limit = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(
                    e,
                    crate::word_as(FOLLOW_COUNT_LIMIT_SETTING)
                )
            )
            .into_ret()
            .u32();
            if count < e.mem.i32(limit) {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0067_4f30,
                    crate::forms::package::set_pack_flag_10000(
                        e,
                        crate::word_as(running),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        return;
    }
    let current = typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(current))
    )
    .into_ret()
    .u32()
        == 1
    {
        let package = e.vcall(p, 0x22c, &[]).u32();
        let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
        let reach = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data))
            .into_ret()
            .i32() as f32;
        let target = word(e, p, 0x40);
        let distance = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        if f64::from(reach) >= distance {
            e.vcall(p, 0x288, &args![actor, 1u32]);
        }
        return;
    }
    let mut reach = 0.0f32;
    let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, running));
    let mut range = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data))
        .into_ret()
        .i32();
    if range <= 0 {
        range = 200;
    }
    let zero = e.global::<f64>(ZERO_DOUBLE);
    let mut done = false;
    if f64::from(reach) == zero {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        {
            let value = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(ESCORT_CELL_DISTANCE_SETTING)
                )
            )
            .into_ret()
            .u32();
            reach = x87_quiet(e.mem.f32(value));
            done = true;
        }
    }
    if !done && f64::from(reach) == zero {
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(
                e,
                crate::word_as(ESCORT_DISTANCE_FACTOR_SETTING)
            )
        )
        .into_ret()
        .u32();
        reach = (f64::from(e.mem.f32(value)) * f64::from(range)) as f32;
    }
    let target = word(e, p, 0x40);
    let distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(target),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64();
    let half = f64::from(reach) / e.global::<f64>(TWO_DOUBLE);
    if half >= distance {
        e.vcall(p, 0x288, &args![actor, 1u32]);
    }
}

/// The end-of-procedure block of [`middle_high_process_update`]
/// (procedure kind 54, also reached after kind 10). Returns true when
/// `Update` returns at once (without its last calls).
fn update_procedure_done(e: &mut Engine, p: u32, actor: u32, running: u32) -> bool {
    if !e.vcall(p, 0x5a4, &[]).bool()
        && !typed_call!(
            crate::forms::FAMILY,
            0x0067_4d40,
            crate::forms::package::is_created(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
        && typed_call!(
            crate::forms::FAMILY,
            0x0067_8610,
            crate::forms::package::is_interrupt_package(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
    {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        e.call(SCRIPT_SET_ACTION_FLAG, &args![running, list, 0x400u32]);
        e.vcall(p, 0x5a0, &args![actor, running]);
        e.vcall(p, 0x5a8, &args![1u32]);
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
    )
    .into_ret()
    .u32()
        == 0x26
    {
        let data = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d8a0,
            crate::extra_data::packages::package_time_stamp(e, crate::word_as(running))
        )
        .into_ret()
        .u32();
        if data != 0 {
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, data))
                .into_ret()
                .i32();
            let zero = e.global::<f64>(ZERO_DOUBLE);
            if f64::from(count) > zero {
                return true;
            }
        }
        let patrol = typed_call!(
            crate::forms::FAMILY,
            0x0067_5920,
            crate::forms::package::patrol_data(e, crate::word_as(running))
        )
        .into_ret()
        .u32();
        if patrol == 0
            || typed_call!(
                crate::dispatch::FAMILY,
                0x004f_1540,
                crate::dispatch::refs::extra_kind(e, crate::word_as(patrol))
            )
            .into_ret()
            .bool()
        {
            return true;
        }
        e.vcall(p, 0x118, &args![1u32]);
        e.vcall(p, 0x524, &args![actor]);
        e.vcall(p, 0x234, &[]);
        e.vcall(p, 0x24, &args![actor, 1u32]);
        return true;
    }
    let kind = typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(running))
    )
    .into_ret()
    .u32();
    if kind == 3
        || typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            == 4
    {
        e.vcall(p, 0x288, &args![actor, u32::MAX]);
        return true;
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(running))
    )
    .into_ret()
    .u32()
        == 6
        && !package_reached(e, running, actor)
    {
        e.vcall(p, 0x288, &args![actor, u32::MAX]);
        return true;
    }
    if running != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0067_0f90,
            crate::forms::package::once_per_day(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
    {
        let day = typed_call!(
            crate::ai::FAMILY,
            0x0086_7d60,
            crate::ai::middle_low_process::calendar_day(e, crate::word_as(CALENDAR))
        )
        .into_ret()
        .u8();
        e.vcall(actor, 0x28c, &args![running, u32::from(day)]);
    }
    e.call(INTERFACE_GET_TARGET_REFR, &[]);
    let data = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_d8a0,
        crate::extra_data::packages::package_time_stamp(e, crate::word_as(running))
    )
    .into_ret()
    .u32();
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, data)) != 0 {
        return false;
    }
    e.vcall(p, 0x12c, &args![0u32]);
    if e.vcall(p, 0x20c, &[]).u32() != 0 {
        e.vcall(p, 0x214, &[]);
    } else {
        let current = e.vcall(p, 0x22c, &[]).u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_4d40,
            crate::forms::package::is_created(e, crate::word_as(current))
        )
        .into_ret()
        .bool()
        {
            e.vcall(p, 0x234, &[]);
            if !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            {
                e.vcall(p, 0x294, &args![actor]);
            }
        }
    }
    let acquire = word(e, p, 0x64);
    if acquire != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(
                e,
                crate::word_as(acquire),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u32(p + 0x64, 0);
    while !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x5c)
    ) {
        let item = node_item(e, p + 0x5c);
        if item != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(
                    e,
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            );
        }
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), item);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(p + 0x5c),
                    crate::word_as(local)
                )
            );
        });
    }
    e.mem.set_u32(p + 0x44, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(p + 0x6c))
    );
    false
}

// Typed from 00919f60
/// `MiddleHighProcess::Update` (Xbox PDB): the per-frame AI step of an
/// actor, between two calls of the empty function on `011e0460`. Without
/// an actor nothing runs; an actor whose slot 0x1D0 gives 0, with form
/// flag 0x20 or 0x800, or not in a cell with `00450fb0` only records
/// the time (slot 0x28) and returns. A non-actor (slot 0x100) only has its
/// process record the time. Otherwise: byte +0x18A is updated through
/// `0080ced0`; `CheckforNewPackage` (slot 0x24) runs, then the current data
/// is cleared (slot 0x524) for a new package or a moving actor without
/// one; the target is reset (slot 0x82C); a new package re-runs
/// `008a8f60` and the location (slot 0x90). The running package's
/// procedure (`011a3ff0[kind][index]`, slot 0x280) then dispatches to its
/// process slot: travel, activate, acquire, eat, follow, escort, alarm,
/// flee, dialogue, pursue, get up, notify, accompany, use item, ambush,
/// remove worn, summon, avoid, patrol and the done-checks of kinds 13, 17
/// and 54. Unless waiting on a path, the actor's process records the time.
pub fn middle_high_process_update(e: &mut Engine, this: Ptr<MiddleHighProcess>, actor: u32) {
    let p = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(UPDATE_SCOPE_OBJECT))
    );
    if actor == 0 {
        return;
    }
    let skip = e.vcall(actor, 0x1d0, &[]).u32() == 0
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        || typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32()
            == 0
        || {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            !typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_0fb0,
                crate::cell_refs::methods::tes_test_limit(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
        };
    if skip {
        e.vcall(p, 0x28, &[]);
        return;
    }
    let is_actor = e.vcall(actor, 0x100, &[]).bool();
    let mover = if is_actor { actor } else { 0 };
    if mover == 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x28, &[]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(UPDATE_SCOPE_OBJECT))
        );
        return;
    }
    if byte(e, p, 0x18a) != 0 {
        let flag = u32::from(byte(e, p, 0x18a));
        let updated = typed_call!(
            crate::magic::FAMILY,
            0x0080_ced0,
            crate::magic::hit_effects::shader_hit_distance_test(
                e,
                crate::word_as(mover),
                crate::word_as(flag)
            )
        )
        .into_ret()
        .u8();
        e.mem.set_u8(p + 0x18a, updated);
    }
    let decided = e.vcall(p, 0x24, &args![mover, 0u32]).u8();
    let running = e.vcall(p, 0x27c, &[]).u32();
    if decided != 0
        || (running == 0
            && !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(mover))
            )
            .into_ret()
            .bool())
    {
        e.vcall(p, 0x524, &args![mover]);
    }
    let running = e.vcall(p, 0x27c, &[]).u32();
    e.vcall(p, 0x82c, &[]);
    if decided != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_8f60,
            crate::ai::actor_save_load::reset_followers_procedure(e, crate::word_as(mover))
        );
        e.vcall(p, 0x90, &args![mover, 0u32]);
    }
    if running != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            != u32::MAX
        && !typed_call!(
            crate::ai::FAMILY,
            0x008a_6290,
            crate::ai::actor_alert::package_flag_10000(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
    {
        let kind = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
        )
        .into_ret()
        .u32();
        let index = e.vcall(p, 0x280, &[]).u32();
        let table = e
            .mem
            .u32(PROCEDURE_TABLES.wrapping_add(kind.wrapping_mul(4)));
        let procedure = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        let a = args![mover];
        match procedure {
            0 => {
                e.vcall(
                    p,
                    0x2bc,
                    &args![mover, u32::from(decided), 1u32, 0x101u32, 0u32],
                );
            }
            2 => {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(running))
                );
                e.vcall(p, 0x7c8, &args![mover, 1u32]);
            }
            3 => {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(running))
                );
                e.vcall(p, 0x7d0, &a);
            }
            4 => {
                e.call(INTERFACE_GET_TARGET_REFR, &[]);
            }
            5 => {
                e.vcall(p, 0x7bc, &args![mover, 0u32]);
            }
            6 => {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(running))
                );
                e.vcall(p, 0x298, &args![mover, 1u32, 0x101u32, 0u32]);
            }
            7 => {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(running))
                );
                e.vcall(p, 0x7b4, &a);
            }
            8 => {
                e.vcall(p, 0x7c4, &a);
            }
            10 | 54 => {
                if procedure == 10 {
                    typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0041_ca90,
                        crate::ai_queries::queries::package_type(e, crate::word_as(running))
                    );
                    e.vcall(p, 0x2a0, &a);
                }
                if update_procedure_done(e, p, mover, running) {
                    return;
                }
            }
            12 => {
                e.vcall(p, 0x83c, &a);
            }
            13 => update_follow_target(e, p, mover, running),
            14 => {
                e.vcall(p, 0x7c8, &args![mover, 0u32]);
            }
            15 => {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(running))
                );
                e.vcall(p, 0x29c, &args![mover, 0u32, 1u32, 0x101u32]);
            }
            17 => {
                if word(e, p, 0x40) == 0 {
                    e.vcall(p, 0x8c, &a);
                }
                if word(e, p, 0x40) == 0 {
                    e.vcall(p, 0x288, &args![mover, 1u32]);
                    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008b_3bb0,
                        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(a[0]))
                    ))
                    .bool()
                    {
                        e.vcall(p, 0x294, &a);
                    }
                }
                if word(e, p, 0x40) != e.global::<u32>(PLAYER) {
                    e.vcall(p, 0xc8, &args![mover, running, 1u32]);
                }
                e.vcall(p, 0x288, &args![mover, 1u32]);
            }
            22 => {
                e.vcall(p, 0x2b8, &a);
                if e.vcall(mover, 0x214, &[]).u32() == 0 {
                    e.vcall(p, 0x288, &args![mover, 1u32]);
                }
            }
            26 => {
                e.vcall(p, 0x808, &a);
            }
            27 => {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(running))
                );
                e.vcall(p, 0x7cc, &a);
            }
            28 => {
                e.vcall(p, 0x7d8, &a);
            }
            30 => {
                e.vcall(p, 0x7d4, &a);
            }
            33 => {
                e.vcall(p, 0x7e0, &a);
            }
            34 => {
                e.vcall(p, 0x7e4, &a);
            }
            35 => {
                e.vcall(p, 0x848, &args![mover, 1u32, 0u32]);
            }
            38 => {
                e.vcall(p, 0x800, &a);
            }
            39 => {
                e.vcall(p, 0x7e8, &a);
            }
            41 => {
                e.vcall(p, 0x288, &args![mover, 2u32]);
            }
            44 => {
                e.vcall(p, 0x7fc, &a);
            }
            49 => {
                e.vcall(p, 0x840, &a);
            }
            50 => {
                e.vcall(p, 0x7dc, &a);
            }
            _ => {}
        }
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bf0,
        crate::ai::actor_pathing::is_waiting_on_path(e, crate::word_as(mover))
    )
    .into_ret()
    .bool()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x28, &[]);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(UPDATE_SCOPE_OBJECT))
    );
}

/// A reference target that the package's slot 0x22C (with 1) refuses while
/// the package is not created makes the package never run (`SetNeverRun`)
/// and gives 0; otherwise the reference.
fn checked_reference_target(e: &mut Engine, package: u32, reference: u32) -> u32 {
    if reference != 0
        && e.vcall(reference, 0x22c, &args![1u32]).bool()
        && !typed_call!(
            crate::forms::FAMILY,
            0x0067_4d40,
            crate::forms::package::is_created(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0067_4e70,
            crate::forms::package::set_never_run(
                e,
                crate::word_as(package),
                crate::word_as(reference),
                crate::word_as(1u32)
            )
        );
        return 0;
    }
    reference
}

/// Fills the objects-to-acquire list of the process for `SetTargetData`
/// (the block that runs while the list is empty): the target object
/// (`+0x84`), object type (`+0x8C`) and faction (`+0x90`) from the target
/// data, form lists stepped through `+0x4C`/`+0x50`, multi-target types
/// built by `LowProcess::BuildMulitTargetObjectList`, and otherwise a
/// search of the references around (`EnumReferencesCloseToPoint` with
/// `0090dd80`) ordered by slot 0x818 (`EvaluateOrderAcquireList`).
fn build_acquire_list(e: &mut Engine, p: u32, actor: u32, package: u32, data: u32, location: u32) {
    let mut search = true;
    let mut cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    e.with_stack(0x18, |e, locals| {
        let point = locals.addr();
        let scratch = point + 0xc;
        let at = e.vcall(actor, 0x1f4, &[]).u32();
        for offset in [0u32, 4, 8] {
            let value = word(e, at, offset);
            e.mem.set_u32(point + offset, value);
        }
        let kind = typed_call!(
            crate::forms::FAMILY,
            0x0051_9b00,
            crate::forms::package_target::targ_type(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        if kind == 1 {
            let object = typed_call!(
                crate::forms::FAMILY,
                0x0068_0050,
                crate::forms::package_target::targ_object(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
            )
            .into_ret()
            .u32()
                == 0x55
            {
                if word(e, p, 0x4c) == 0 {
                    e.mem.set_u32(p + 0x4c, object);
                    e.mem.set_u16(p + 0x50, 0);
                } else {
                    let number = e.mem.u16(p + 0x50).wrapping_add(1);
                    e.mem.set_u16(p + 0x50, number);
                }
                let list = word(e, p, 0x4c);
                let mut node = typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(list))
                )
                .into_ret()
                .u32();
                if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                    let mut index = 0i32;
                    while node != 0
                        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
                        && i32::from(e.mem.i16(p + 0x50)) <= index
                    {
                        node_item(e, node);
                        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                        index += 1;
                    }
                }
                if object != 0 {
                    e.mem.set_u32(p + 0x84, object);
                }
                e.mem.set_u32(p + 0x8c, 0);
            } else if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
            )
            .into_ret()
            .u32()
                == 8
            {
                e.mem.set_u32(p + 0x90, object);
                e.mem.set_u32(p + 0x8c, 0x1c);
            } else if typed_call!(
                crate::forms::FAMILY,
                0x0068_0050,
                crate::forms::package_target::targ_object(e, crate::word_as(data))
            )
            .into_ret()
            .u32()
                != 0
            {
                let object = typed_call!(
                    crate::forms::FAMILY,
                    0x0068_0050,
                    crate::forms::package_target::targ_object(e, crate::word_as(data))
                )
                .into_ret()
                .u32();
                if e.vcall(object, 0xe4, &[]).bool() {
                    let object = typed_call!(
                        crate::forms::FAMILY,
                        0x0068_0050,
                        crate::forms::package_target::targ_object(e, crate::word_as(data))
                    )
                    .into_ret()
                    .u32();
                    e.mem.set_u32(p + 0x84, object);
                    e.mem.set_u32(p + 0x8c, 0);
                }
            }
        } else if kind == 2 {
            e.mem.set_u32(p + 0x84, 0);
            let object_type = typed_call!(
                crate::forms::FAMILY,
                0x0068_0080,
                crate::forms::package_target::targ_object_type(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(p + 0x8c, object_type);
            e.mem.set_u32(p + 0x108, object_type);
        }
        if word(e, p, 0x84) == 0 {
            match word(e, p, 0x8c) {
                0 => {
                    let object = typed_call!(
                        crate::forms::FAMILY,
                        0x0068_0050,
                        crate::forms::package_target::targ_object(e, crate::word_as(data))
                    )
                    .into_ret()
                    .u32();
                    let magic = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_43fb,
                        crate::crt::rtti::rt_dyn_cast(
                            e,
                            crate::word_as(object),
                            crate::word_as(0u32),
                            crate::word_as(TYPE_TES_FORM),
                            crate::word_as(TYPE_MAGIC_ITEM),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    if magic != 0 {
                        e.mem.set_u32(p + 0x164, magic);
                    }
                    search = false;
                }
                12 | 19 | 20 | 22 | 23 => {
                    if !typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0049_3bb0,
                        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .bool()
                    {
                        let object_type = word(e, p, 0x8c);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0091_0e20,
                            crate::ai::lowprocess::low_process_build_mulit_target_object_list(
                                e,
                                crate::word_as(p),
                                crate::word_as(actor),
                                crate::word_as(location),
                                crate::word_as(object_type)
                            )
                        );
                        e.mem.set_u32(p + 0x108, object_type);
                        search = false;
                    }
                }
                24..=27 => {
                    let object_type = word(e, p, 0x8c);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_34f0,
                        crate::dispatch::refs::nothing_2(
                            e,
                            crate::word_as(actor),
                            crate::word_as(object_type)
                        )
                    );
                    let object_type = word(e, p, 0x8c);
                    e.mem.set_u32(p + 0x108, object_type);
                    search = false;
                }
                _ => {}
            }
        }
        if search {
            let handler_call = |e: &mut Engine, cell: u32, second: u32, radius: f32| {
                let handler = e.global::<u32>(DATA_HANDLER);
                let bits = x87_quiet(radius).to_bits();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_f280,
                    crate::forms::components::tes_data_handler_enum_references_close_to_point(
                        e,
                        crate::word_as(handler),
                        crate::word_as(cell),
                        crate::word_as(point),
                        crate::word_as(bits),
                        crate::word_as(second),
                        crate::word_as(bits),
                        crate::word_as(ACQUIRE_SEARCH_CALLBACK),
                        crate::word_as(actor)
                    )
                );
            };
            if typed_call!(
                crate::forms::FAMILY,
                0x0067_2f20,
                crate::forms::package::search_location(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                != 0
            {
                let radius = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_58a0,
                    crate::forms::package_place::search_location_radius(
                        e,
                        crate::word_as(package),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let location_cell = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_57e0,
                    crate::forms::package_place::search_location_cell(
                        e,
                        crate::word_as(package),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                if location_cell != 0 {
                    cell = location_cell;
                }
                let coord = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_5830,
                    crate::forms::package_place::search_location_coord(
                        e,
                        crate::word_as(package),
                        crate::word_as(scratch),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                for offset in [0u32, 4, 8] {
                    let value = word(e, coord, offset);
                    e.mem.set_u32(point + offset, value);
                }
                let range = if radius > 0 {
                    f64::from(radius) as f32
                } else if cell != 0
                    && typed_call!(
                        crate::game_update::FAMILY,
                        0x0042_5fd0,
                        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .bool()
                {
                    x87_quiet(e.global::<f32>(FLOAT_MAX))
                } else {
                    let value = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(ACQUIRE_RADIUS_SETTING)
                        )
                    )
                    .into_ret()
                    .u32();
                    x87_quiet(e.mem.f32(value))
                };
                handler_call(e, cell, point, range);
            } else {
                let range = e.with_stack(4, |e, out| {
                    let current = e.vcall(p, 0x22c, &[]).u32();
                    let found = current != 0 && {
                        let current = e.vcall(p, 0x22c, &[]).u32();
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0067_28a0,
                            crate::forms::package::acquire_radius(
                                e,
                                crate::word_as(current),
                                crate::word_as(actor),
                                crate::word_as(out)
                            )
                        )
                        .into_ret()
                        .bool()
                    };
                    if !found {
                        let value = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_3e20,
                            crate::game_update::readers::setting_float(
                                e,
                                crate::word_as(ACQUIRE_RADIUS_SETTING)
                            )
                        )
                        .into_ret()
                        .u32();
                        let radius = x87_quiet(e.mem.f32(value));
                        e.mem.set_f32(out.addr(), radius);
                    }
                    e.mem.f32(out.addr())
                });
                let at = e.vcall(actor, 0x1f4, &[]).u32();
                handler_call(e, cell, at, range);
            }
            e.mem.set_u32(p + 0x8c, 0);
            e.mem.set_u32(p + 0x84, 0);
            e.mem.set_u32(p + 0x90, 0);
            e.vcall(p, 0x818, &args![actor]);
        }
    });
    if data != 0 {
        let count = typed_call!(
            crate::forms::FAMILY,
            0x0067_2930,
            crate::forms::package::initial_target_count(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0x58, count);
    }
}

// Typed from 0091ae00
/// `MiddleHighProcess::SetTargetData` (Xbox PDB): the target `actor` should
/// take for `package` from its target data. A reference target (type 0)
/// or the actor's own reference (type 3, `00569b80`) is returned unless
/// refused ([`checked_reference_target`]). Otherwise the objects to
/// acquire (+0x5C) are taken one by one (each becomes `pAcquireObject`,
/// +0x64, and leaves the list): an unowned non-actor of kind 2 stands for
/// its owner's high-process actor (owners of form type 0x2A only); when
/// targets are reserved (not the player, `GetShouldReserveTarget`), one
/// that is neither the current furniture nor the target and has no free
/// marker is skipped. An empty list is built ([`build_acquire_list`]) once
/// when the process has no target. Returns the chosen reference, or 0.
pub fn middle_high_process_set_target_data(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    package: u32,
    data: u32,
) -> u32 {
    let p = this.addr();
    if package == 0 || data == 0 {
        return 0;
    }
    let location = if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    )
    .into_ret()
    .u32()
        == 2
        || typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            == 0
    {
        actor
    } else {
        let place = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai_queries::FAMILY,
            0x0067_f390,
            crate::ai_queries::queries::location_reference(e, crate::word_as(place))
        )
        .into_ret()
        .u32()
    };
    if typed_call!(
        crate::forms::FAMILY,
        0x0051_9b00,
        crate::forms::package_target::targ_type(e, crate::word_as(data))
    )
    .into_ret()
    .u32()
        == 0
    {
        let reference = typed_call!(
            crate::forms::FAMILY,
            0x0068_0020,
            crate::forms::package_target::targ_reference(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        return checked_reference_target(e, package, reference);
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0051_9b00,
        crate::forms::package_target::targ_type(e, crate::word_as(data))
    )
    .into_ret()
    .u32()
        == 3
    {
        let reference = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9b80,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        return checked_reference_target(e, package, reference);
    }
    let mut built = false;
    loop {
        if typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, p + 0x5c)
        ) {
            built = true;
            build_acquire_list(e, p, actor, package, data, location);
        }
        let player = e.global::<u32>(PLAYER);
        let reserve = actor != player
            && typed_call!(
                crate::forms::FAMILY,
                0x0067_8d00,
                crate::forms::package::should_reserve_target(e, crate::word_as(package))
            )
            .into_ret()
            .bool();
        while !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, p + 0x5c)
        ) {
            let item = node_item(e, p + 0x5c);
            e.mem.set_u32(p + 0x64, item);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(p + 0x5c),
                    crate::word_as(p + 0x64)
                )
            );
            let acquire = word(e, p, 0x64);
            let mut reference = word(e, acquire, 0);
            if word(e, acquire, 0x18) == 2 && !e.vcall(reference, 0x100, &[]).bool() {
                let acquire = word(e, p, 0x64);
                let first = word(e, acquire, 0);
                let owner = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(first))
                )
                .into_ret()
                .u32();
                let mut owner_npc = 0u32;
                if owner != 0
                    && typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner))
                    )
                    .into_ret()
                    .u32()
                        == 0x2a
                {
                    owner_npc = owner;
                }
                if owner_npc == 0 {
                    continue;
                }
                reference = typed_call!(
                    crate::ai::FAMILY,
                    0x0097_0a20,
                    crate::ai::process_lists::get_actor_ref_in_high(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(owner_npc),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
            }
            if reserve
                && reference != 0
                && e.vcall(p, 0x4c8, &[]).u32() != reference
                && word(e, p, 0x40) != reference
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_82c0,
                    crate::cell_refs::object_refr_p2::tes_object_refr_get_first_free_marker_index(
                        e,
                        crate::word_as(reference),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .i32()
                    < 0
            {
                continue;
            }
            return reference;
        }
        if word(e, p, 0x40) != 0 || built {
            return 0;
        }
    }
}

/// Bubble-sorts the objects to acquire (+0x5C) by the signed word at
/// `offset` of each entry, ascending: at most as many passes as entries
/// (`005ae380`), while a pass swapped. A pass compares the outer node's
/// entry with each node from the outer one on and swaps the two entries
/// (`00726c60`, which stores only non-null values) when the outer one is
/// greater. The `JZ` on `this + 0x5C` (its `ADD` flags) skips everything
/// when that sum is zero.
fn sort_acquire_list(e: &mut Engine, p: u32, offset: u32) {
    let mut outer = p.wrapping_add(0x5c);
    if outer == 0 {
        return;
    }
    let mut count = typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(outer))
    )
    .into_ret()
    .u32();
    let mut swapped = true;
    while count != 0 && swapped {
        swapped = false;
        let mut inner = outer;
        while inner != 0 {
            let first = node_item(e, outer);
            let second = node_item(e, inner);
            if (word(e, first, offset) as i32) > (word(e, second, offset) as i32) {
                e.with_stack(8, |e, locals| {
                    e.mem.set_u32(locals.addr(), second);
                    e.mem.set_u32(locals.addr() + 4, first);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(outer),
                            crate::word_as(locals)
                        )
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(inner),
                            crate::word_as(locals.addr() + 4)
                        )
                    );
                });
                swapped = true;
            }
            inner = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, inner));
        }
        outer = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, outer));
        count = count.wrapping_sub(1);
    }
}

// Typed from 0091b580
/// Unnamed in the map: sorts the objects to acquire (+0x5C) by the word
/// at +0x18 of each entry ([`sort_acquire_list`]).
pub fn fn_0091b580(e: &mut Engine, this: Ptr<MiddleHighProcess>) {
    sort_acquire_list(e, this.addr(), 0x18);
}

// Typed from 0091b640
/// Unnamed in the map: sorts the objects to acquire (+0x5C) by the word
/// at +0x10 of each entry ([`sort_acquire_list`]).
pub fn fn_0091b640(e: &mut Engine, this: Ptr<MiddleHighProcess>) {
    sort_acquire_list(e, this.addr(), 0x10);
}

// Typed from 0091b700
/// `MiddleHighProcess::EvaluateOrderAcquireList` (Xbox PDB): moves the
/// found objects (+0x74) into the objects to acquire (+0x5C), each marked
/// targeted, deleting those that do not qualify, then sorts the list (by
/// +0x18, then +0x10) and empties +0x74. The running package's flags
/// 0x100, 0x400 and 0x200 (`008e30e0`, `008e3120`, `008e3100`) allow
/// buying, taking and the third kind. An unowned non-actor gets its
/// distance (+0x10, `_ftol2`). Otherwise an affordable item an owner
/// (the reference itself, or the `TESNPC` owner's high-process actor)
/// sells (`TESAIForm::SellBuysItem`) is bought (+0x18 = 2, distance);
/// else the allowed kinds set +0x18 (4 for taking, 5 for the third kind,
/// 3/4 for non-actors with a lock check through `Actor::HasObjects` with
/// `011ca268`) and the flags +0x08/+0x09; with none allowed, an actor
/// owned by someone else than the actor's base is kept with +0x18 = 5.
/// Actors with byte +0x18D set are skipped in several places.
pub fn middle_high_process_evaluate_order_acquire_list(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let mut node = p + 0x74;
    let running = e.vcall(p, 0x27c, &[]).u32();
    let may_buy = running != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008e_30e0,
            crate::ai::fields::highprocess_test_bit_8_at_24(e, crate::word_as(running))
        )
        .into_ret()
        .bool();
    let may_take = running != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008e_3120,
            crate::ai::fields::highprocess_test_bit_10_at_24(e, crate::word_as(running))
        )
        .into_ret()
        .bool();
    let may_other = running != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008e_3100,
            crate::ai::fields::highprocess_test_bit_9_at_24(e, crate::word_as(running))
        )
        .into_ret()
        .bool();
    loop {
        if node == 0 || node_item(e, node) == 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0091_b580,
                crate::ai::middle_high_process::fn_0091b580(e, crate::word_as(this))
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0091_b640,
                crate::ai::middle_high_process::fn_0091b640(e, crate::word_as(this))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(p + 0x74))
            );
            return;
        }
        let object = node_item(e, node);
        let reference = word(e, object, 0);
        let as_actor = if e.vcall(reference, 0x100, &[]).bool() {
            reference
        } else {
            0
        };
        let item = word(e, object, 4);
        let mut bought = false;
        let mut keep = true;
        if as_actor != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0056_6950,
                crate::ai::movement::force_next_update(e, crate::word_as(as_actor))
            )
            .into_ret()
            .bool()
        {
            keep = false;
        }
        let forced = |e: &mut Engine| {
            as_actor != 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0056_6950,
                    crate::ai::movement::force_next_update(e, crate::word_as(as_actor))
                )
                .into_ret()
                .bool()
        };
        let owned = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
        )
        .into_ret()
        .u32()
            != 0;
        if !owned && !e.vcall(reference, 0x100, &[]).bool() {
            let distance = typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_23b0,
                crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                    e,
                    crate::word_as(actor),
                    crate::word_as(reference),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f64();
            let distance = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, distance)
            )
            .into_ret()
            .u32();
            e.mem.set_u32(object + 0x10, distance);
        } else {
            let mut take = false;
            let mut other = false;
            let value = typed_call!(
                crate::forms::FAMILY,
                0x0048_e8a0,
                crate::forms::inventory_updates::tes_value_form_get_form_value(
                    e,
                    crate::word_as(item)
                )
            )
            .into_ret()
            .i32();
            if !e.vcall(reference, 0x22c, &args![0u32]).bool()
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0089_1d70,
                    crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(actor))
                )
                .into_ret()
                .i32()
                    >= value
            {
                let mut seller = 0u32;
                if e.vcall(reference, 0x218, &[]).bool() {
                    seller = reference;
                } else {
                    let owner = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_7790,
                        crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .u32();
                    let npc = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_43fb,
                        crate::crt::rtti::rt_dyn_cast(
                            e,
                            crate::word_as(owner),
                            crate::word_as(0u32),
                            crate::word_as(TYPE_TES_FORM),
                            crate::word_as(TYPE_TES_NPC),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    if npc != 0 {
                        seller = typed_call!(
                            crate::ai::FAMILY,
                            0x0097_0a20,
                            crate::ai::process_lists::get_actor_ref_in_high(
                                e,
                                crate::word_as(PROCESS_LISTS),
                                crate::word_as(npc),
                                crate::word_as(0u32)
                            )
                        )
                        .into_ret()
                        .u32();
                    }
                }
                if seller != 0 && may_buy {
                    let base = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(seller))
                    )
                    .into_ret()
                    .u32();
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0047_f600,
                        crate::forms::ai_form::sells_buys_item(
                            e,
                            crate::word_as(base + 0x90),
                            crate::word_as(item)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let gold = typed_call!(
                            crate::ai::FAMILY,
                            0x0089_1d70,
                            crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(actor))
                        )
                        .into_ret()
                        .i32();
                        let price = word(e, object, 4);
                        if gold
                            >= typed_call!(
                                crate::forms::FAMILY,
                                0x0048_e8a0,
                                crate::forms::inventory_updates::tes_value_form_get_form_value(
                                    e,
                                    crate::word_as(price)
                                )
                            )
                            .into_ret()
                            .i32()
                        {
                            if !typed_call!(
                                crate::ai_queries::FAMILY,
                                0x0049_3bb0,
                                crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
                            )
                            .into_ret()
                            .bool()
                            {
                                e.mem.set_u32(object + 0x18, 2);
                                let distance = typed_call!(crate::refr_3d::FAMILY, 0x0057_23b0, crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(e, crate::word_as(actor), crate::word_as(reference), crate::word_as(0u32), crate::word_as(0u32))).into_ret().f64();
                                let distance = typed_call!(
                                    crate::crt::FAMILY,
                                    0x00ec_62c0,
                                    crate::crt::math::ftol2_sse(e, distance)
                                )
                                .into_ret()
                                .u32();
                                e.mem.set_u32(object + 0x10, distance);
                                bought = true;
                            } else {
                                keep = false;
                            }
                        }
                    }
                }
            }
            if !bought && !forced(e) {
                if !e.vcall(reference, 0x100, &[]).bool() {
                    if may_take {
                        take = true;
                    }
                } else if e.vcall(reference, 0x22c, &args![0u32]).bool() {
                    keep = true;
                } else if e.vcall(reference, 0x218, &[]).bool() {
                    if may_take {
                        take = true;
                    }
                    if may_other {
                        other = true;
                    }
                }
                if (take || other) && !forced(e) {
                    if !e.vcall(reference, 0x100, &[]).bool() {
                        if word(e, object, 0x18) == 1 {
                            e.mem.set_u32(object + 0x18, 4);
                            let has = e.with_stack(4, |e, out| {
                                let key = e.global::<u32>(LOCK_KEY_FORM);
                                typed_call!(
                                    crate::ai::FAMILY,
                                    0x0089_1db0,
                                    crate::ai::actor_p3::actor_has_objects(
                                        e,
                                        crate::word_as(actor),
                                        crate::word_as(key),
                                        crate::word_as(0u32),
                                        crate::word_as(1u32),
                                        crate::word_as(0u32),
                                        crate::word_as(out)
                                    )
                                )
                                .into_ret()
                                .bool()
                            });
                            if !has
                                && typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x0056_9160,
                                    crate::cell_refs::components::tes_object_refr_get_lock(
                                        e,
                                        crate::word_as(reference)
                                    )
                                )
                                .into_ret()
                                .u32()
                                    != 0
                            {
                                keep = false;
                            }
                        } else {
                            e.mem.set_u32(object + 0x18, 3);
                        }
                    } else if take {
                        if !typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0049_3bb0,
                            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
                        )
                        .into_ret()
                        .bool()
                        {
                            e.mem.set_u32(object + 0x18, 4);
                        } else {
                            keep = false;
                        }
                    } else if other {
                        if !typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0049_3bb0,
                            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
                        )
                        .into_ret()
                        .bool()
                            && !typed_call!(
                                crate::ai::FAMILY,
                                0x0056_6950,
                                crate::ai::movement::force_next_update(e, crate::word_as(actor))
                            )
                            .into_ret()
                            .bool()
                        {
                            if !forced(e) {
                                e.mem.set_u32(object + 0x18, 5);
                            }
                        } else {
                            keep = false;
                        }
                    }
                    e.mem.set_u8(object + 8, u8::from(take));
                    e.mem.set_u8(object + 9, u8::from(other));
                } else if e.vcall(actor, 0x21c, &[]).bool() {
                    keep = false;
                } else if e.vcall(reference, 0x100, &[]).bool()
                    && !e.vcall(reference, 0x218, &[]).bool()
                    && typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_7790,
                        crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .u32()
                        != typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor))
                    && !typed_call!(
                        crate::ai::FAMILY,
                        0x0056_6950,
                        crate::ai::movement::force_next_update(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .bool()
                {
                    if !forced(e) && as_actor != 0 {
                        e.mem.set_u32(object + 0x18, 5);
                        keep = true;
                    }
                } else {
                    keep = false;
                }
            }
        }
        if keep {
            let first = word(e, object, 0);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4db0,
                crate::cell_refs::refr_lifecycle::set_targeted(
                    e,
                    crate::word_as(first),
                    crate::word_as(1u32)
                )
            );
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), object);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(p + 0x5c),
                        crate::word_as(local)
                    )
                );
            });
        } else if object != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(
                    e,
                    crate::word_as(object),
                    crate::word_as(1u32)
                )
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// Slot 0x2AC (`ProcessGetUpOneHour`) for an actor whose slot 0x214 is
/// non-zero.
fn get_up_if_sitting(e: &mut Engine, p: u32, actor: u32) {
    if e.vcall(actor, 0x214, &[]).u32() != 0 {
        e.vcall(p, 0x2ac, &args![actor]);
    }
}

/// The end-of-procedure block of [`middle_high_process_update_ov2`] for a
/// high-level actor. Returns true when `Update_ov2` returns at once.
fn update_ov2_procedure_done(e: &mut Engine, p: u32, actor: u32) -> bool {
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        != 1
    {
        return false;
    }
    let running = e.vcall(p, 0x27c, &[]).u32();
    if running == 0
        || typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            == u32::MAX
    {
        return false;
    }
    let kind = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
    )
    .into_ret()
    .u32();
    let index = e.vcall(p, 0x280, &[]).u32();
    let table = e
        .mem
        .u32(PROCEDURE_TABLES.wrapping_add(kind.wrapping_mul(4)));
    if e.mem.u32(table.wrapping_add(index.wrapping_mul(4))) != 0x36 {
        return false;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
    )
    .into_ret()
    .u32()
        == 0
    {
        if !package_reached(e, running, actor) {
            e.vcall(p, 0x288, &args![actor, u32::MAX]);
            return true;
        }
    } else {
        if typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            == 3
        {
            e.vcall(p, 0x288, &args![actor, u32::MAX]);
            return true;
        }
        let kind = typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(running))
        )
        .into_ret()
        .u32();
        if kind == 3
            || typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(running))
            )
            .into_ret()
            .u32()
                == 4
        {
            e.vcall(p, 0x288, &args![actor, u32::MAX]);
            return true;
        }
    }
    e.vcall(p, 0x294, &args![actor]);
    if running != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0067_0f90,
            crate::forms::package::once_per_day(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
    {
        let day = typed_call!(
            crate::ai::FAMILY,
            0x0086_7d60,
            crate::ai::middle_low_process::calendar_day(e, crate::word_as(CALENDAR))
        )
        .into_ret()
        .u8();
        e.vcall(actor, 0x28c, &args![running, u32::from(day)]);
    }
    let data = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_d8a0,
        crate::extra_data::packages::package_time_stamp(e, crate::word_as(running))
    )
    .into_ret()
    .u32();
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, data)) != 0 {
        return false;
    }
    e.vcall(p, 0x12c, &args![0u32]);
    if e.vcall(p, 0x20c, &[]).u32() == 0 || e.vcall(p, 0x4e0, &[]).bool() {
        let current = e.vcall(p, 0x22c, &[]).u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_4d40,
            crate::forms::package::is_created(e, crate::word_as(current))
        )
        .into_ret()
        .bool()
        {
            e.vcall(p, 0x22c, &[]);
            let current = e.vcall(p, 0x22c, &[]).u32();
            if typed_call!(
                crate::forms::FAMILY,
                0x0067_8610,
                crate::forms::package::is_interrupt_package(e, crate::word_as(current))
            )
            .into_ret()
            .bool()
            {
                e.vcall(p, 0x714, &args![actor]);
            } else {
                e.vcall(p, 0x234, &[]);
            }
            if !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            {
                e.vcall(p, 0x294, &args![actor]);
            }
        }
    } else {
        e.vcall(p, 0x214, &[]);
    }
    let acquire = word(e, p, 0x64);
    if acquire != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(
                e,
                crate::word_as(acquire),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u32(p + 0x64, 0);
    e.mem.set_u32(p + 0x34, 0);
    while !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x5c)
    ) {
        let item = node_item(e, p + 0x5c);
        if item != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(
                    e,
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            );
        }
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), item);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(p + 0x5c),
                    crate::word_as(local)
                )
            );
        });
    }
    e.mem.set_u32(p + 0x44, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(p + 0x6c))
    );
    false
}

/// Whether the actor's current package accepts it (`accepts`) and its
/// process (+0x68) is at level 1 (+0x28).
fn current_package_done_high(
    e: &mut Engine,
    actor: u32,
    accepts: impl FnOnce(&mut Engine, u32) -> bool,
) -> bool {
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        == 0
    {
        return false;
    }
    let current = typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if !accepts(e, current) {
        return false;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 1
}

// Typed from 0091bc60
/// `MiddleHighProcess::Update_ov2` (Xbox PDB): the hourly update of a
/// persistent actor (`MobileObject` cast to `Actor`, `GetRefPersists`):
/// `CheckforNewPackage` and `ResetTarget`, then while the running
/// package's procedure (as in [`middle_high_process_update`]) asks to go
/// on, its one-hour variant runs: travel (and whether the package is
/// reached at a non-furniture location), activate, eat, follow (3600.0),
/// `0091c810`, alarm, combat (with `hours`), flee, dialogue, the
/// follow-target checks of kinds 13 and 14, pursue, notify, accompany,
/// use item, avoid, remove worn; after each, a high-level actor's
/// finished procedure (value 54) ends the package as `Update` does.
/// Unless waiting on a path, the reference's process records the time.
pub fn middle_high_process_update_ov2(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    reference: u32,
    hours: f32,
) {
    let p = this.addr();
    if reference == 0 {
        return;
    }
    let actor = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(reference),
            crate::word_as(0u32),
            crate::word_as(TYPE_MOBILE_OBJECT),
            crate::word_as(TYPE_ACTOR),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let mut go_on = true;
    if actor != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
    {
        e.vcall(p, 0x24, &args![actor, 0u32]);
        let mut running = e.vcall(p, 0x27c, &[]).u32();
        e.vcall(p, 0x82c, &[]);
        // The package checks run once; the loop itself only tests `go_on`
        // (the jump back lands after them).
        let usable = running != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
            )
            .into_ret()
            .u32()
                != u32::MAX
            && !typed_call!(
                crate::ai::FAMILY,
                0x008a_6290,
                crate::ai::actor_alert::package_flag_10000(e, crate::word_as(running))
            )
            .into_ret()
            .bool();
        while usable && go_on {
            let kind = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(running))
            )
            .into_ret()
            .u32();
            let index = e.vcall(p, 0x280, &[]).u32();
            let table = e
                .mem
                .u32(PROCEDURE_TABLES.wrapping_add(kind.wrapping_mul(4)));
            let procedure = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
            let a = args![actor];
            match procedure {
                0 => {
                    let mut location = 0u32;
                    if typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0055_b980,
                        crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        let data = typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0055_b980,
                            crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
                        )
                        .into_ret()
                        .u32();
                        location = typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0067_f390,
                            crate::ai_queries::queries::location_reference(e, crate::word_as(data))
                        )
                        .into_ret()
                        .u32();
                    }
                    if word(e, p, 0x44) != 0 && e.vcall(p, 0x20c, &[]).u32() == 0 {
                        location = word(e, p, 0x44);
                    }
                    if e.vcall(actor, 0x214, &[]).u32() != 0 {
                        let current = engine_core::typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0093_44a0,
                            crate::ai_queries::queries::current_package(e, crate::word_as(a[0]))
                        );
                        if !package_reached(e, current, actor) {
                            e.vcall(p, 0x2ac, &a);
                        }
                    }
                    e.vcall(p, 0x2bc, &args![actor, 1u32, 1u32, 0x101u32, 0u32]);
                    go_on = e.vcall(actor, 0x214, &[]).u32() == 0
                        && current_package_done_high(e, actor, |e, current| {
                            typed_call!(
                                crate::ai_queries::FAMILY,
                                0x0041_ca90,
                                crate::ai_queries::queries::package_type(
                                    e,
                                    crate::word_as(current)
                                )
                            )
                            .into_ret()
                            .u32()
                                != 6
                                && {
                                    let current = typed_call!(
                                        crate::ai_queries::FAMILY,
                                        0x0093_44a0,
                                        crate::ai_queries::queries::current_package(
                                            e,
                                            crate::word_as(actor)
                                        )
                                    )
                                    .into_ret()
                                    .u32();
                                    package_reached(e, current, actor)
                                }
                        })
                        && (location == 0
                            || !typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0056_8680,
                                crate::cell_refs::methods::tes_object_refr_is_furniture(
                                    e,
                                    crate::word_as(location)
                                )
                            )
                            .into_ret()
                            .bool());
                }
                2 => {
                    go_on = typed_call!(
                    crate::ai::FAMILY,
                    0x0091_d810,
                    crate::ai::middle_high_process::middle_high_process_process_activate_one_hour(
                        e,
                        crate::word_as(this),
                        crate::word_as(actor)
                    )
                )
                    .into_ret()
                    .bool()
                }
                5 => {
                    go_on = e
                        .inline_helper()
                        .call(0x0091_d790, &args![this, actor])
                        .bool()
                }
                6 => {
                    get_up_if_sitting(e, p, actor);
                    let seconds = x87_quiet(e.global::<f32>(ACCOMPANY_SECONDS));
                    go_on = typed_call!(
                        crate::ai::FAMILY,
                        0x0091_d3c0,
                        crate::ai::middle_high_process::middle_high_process_process_follow_one_hour(
                            e,
                            crate::word_as(this),
                            crate::word_as(actor),
                            crate::word_as(seconds.to_bits()),
                            crate::word_as(1)
                        )
                    )
                    .into_ret()
                    .bool();
                }
                7 => {
                    get_up_if_sitting(e, p, actor);
                    go_on = typed_call!(
                        crate::ai::FAMILY,
                        0x0091_c810,
                        crate::ai::middle_high_process::fn_0091c810(
                            e,
                            crate::word_as(this),
                            crate::word_as(actor)
                        )
                    )
                    .into_ret()
                    .bool();
                }
                8 => {
                    get_up_if_sitting(e, p, actor);
                    e.vcall(p, 0x7c4, &a);
                    go_on = false;
                }
                9 => {
                    let hours = x87_quiet_bits(hours.to_bits());
                    go_on = e.vcall(p, 0x81c, &args![actor, hours]).bool();
                }
                10 => {
                    get_up_if_sitting(e, p, actor);
                    e.vcall(p, 0x2a0, &a);
                    go_on = false;
                }
                12 => {
                    e.vcall(p, 0x83c, &a);
                    go_on = false;
                }
                13 => {
                    if word(e, p, 0x40) == 0 {
                        e.vcall(p, 0x8c, &a);
                    }
                    let flagged = word(e, p, 0x40) == 0 || {
                        let target = word(e, p, 0x40);
                        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
                    };
                    if flagged {
                        e.vcall(p, 0x288, &args![actor, 1u32]);
                    } else {
                        let current = e.vcall(p, 0x22c, &[]).u32();
                        let radius = typed_call!(
                            crate::forms::FAMILY,
                            0x0067_6280,
                            crate::forms::package_place::location_radius_for(
                                e,
                                crate::word_as(current),
                                crate::word_as(actor)
                            )
                        )
                        .into_ret()
                        .u32();
                        let value = if radius == 0 { 0x190u32 } else { 0 };
                        if e.vcall(running, 0x144, &args![actor, value]).bool() {
                            e.vcall(p, 0x288, &args![actor, 1u32]);
                        }
                    }
                    go_on = false;
                }
                14 => {
                    if word(e, p, 0x40) == 0 {
                        e.vcall(p, 0x8c, &a);
                    }
                    if word(e, p, 0x40) == 0 {
                        e.vcall(p, 0x288, &args![actor, 1u32]);
                    }
                    let target = word(e, p, 0x40);
                    if target != 0
                        && e.vcall(target, 0x100, &[]).bool()
                        && word(e, p, 0x40) != e.global::<u32>(PLAYER)
                        && typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0041_ca90,
                            crate::ai_queries::queries::package_type(e, crate::word_as(running))
                        )
                        .into_ret()
                        .u32()
                            == 2
                    {
                        let current = e.vcall(p, 0x22c, &[]).u32();
                        e.vcall(p, 0xc8, &args![actor, current, 1u32]);
                    }
                    typed_call!(crate::ai::FAMILY, 0x0091_d810, crate::ai::middle_high_process::middle_high_process_process_activate_one_hour(e, crate::word_as(this), crate::word_as(actor))).into_ret().bool();
                    go_on = current_package_done_high(e, actor, |e, current| {
                        e.vcall(current, 0x144, &args![actor, 0u32]).bool()
                    });
                }
                15 => {
                    get_up_if_sitting(e, p, actor);
                    e.vcall(p, 0x29c, &args![actor, 0u32, 1u32, 0x101u32]);
                    go_on = false;
                }
                18 | 23 => {
                    e.vcall(p, 0x288, &args![actor, 1u32]);
                    go_on = false;
                }
                22 => {
                    e.vcall(p, 0x2ac, &a);
                    e.vcall(p, 0x288, &args![actor, 1u32]);
                }
                26 => {
                    e.vcall(p, 0x808, &a);
                    go_on = false;
                }
                27 => {
                    e.vcall(p, 0x86c, &a);
                    go_on = false;
                }
                28 => {
                    e.vcall(p, 0x7d8, &a);
                    go_on = false;
                }
                35 => {
                    e.vcall(p, 0x848, &args![actor, 1u32, 0u32]);
                    go_on = false;
                }
                39 => {
                    e.vcall(p, 0x7e8, &a);
                    go_on = false;
                }
                41 => {
                    e.vcall(p, 0x288, &args![actor, 2u32]);
                }
                50 => {
                    e.vcall(p, 0x7dc, &a);
                    go_on = false;
                }
                _ => go_on = false,
            }
            if update_ov2_procedure_done(e, p, actor) {
                return;
            }
            running = e.vcall(p, 0x27c, &[]).u32();
        }
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bf0,
        crate::ai::actor_pathing::is_waiting_on_path(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
        e.vcall(process, 0x28, &[]);
    }
}

/// The escort distance of a package as `ProcessEscort` and `0091c810`
/// compute it: the package's integer (`00671d10`, 200 when not positive)
/// for the player, the setting `011cdbac` in cells with `00425fd0`, else
/// that integer times the setting `011cd82c`.
fn escort_distance(e: &mut Engine, p: u32, actor: u32, package: u32) -> f32 {
    let mut distance = 0.0f32;
    let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    let mut range = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data))
        .into_ret()
        .i32();
    if range <= 0 {
        range = 200;
    }
    let zero = e.global::<f64>(ZERO_DOUBLE);
    if word(e, p, 0x40) == e.global::<u32>(PLAYER) && f64::from(distance) == zero {
        return range as f32;
    }
    if f64::from(distance) == zero {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        {
            let value = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(ESCORT_CELL_DISTANCE_SETTING)
                )
            )
            .into_ret()
            .u32();
            return x87_quiet(e.mem.f32(value));
        }
    }
    if f64::from(distance) == zero {
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(
                e,
                crate::word_as(ESCORT_DISTANCE_FACTOR_SETTING)
            )
        )
        .into_ret()
        .u32();
        distance = (f64::from(e.mem.f32(value)) * f64::from(range)) as f32;
    }
    distance
}

/// The first extra list of an item change (0 without one).
fn first_extra_list(e: &mut Engine, change: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) == 0 {
        return 0;
    }
    let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change));
    node_item(e, lists)
}

/// Hands the item change over as `0091c810` does: into `container` when
/// it has one (`00892e90` with the package's target count and `owner`),
/// else through the actor's slot 0x3CC (count 1 unless the target data
/// has no reference, and the position of a location reference whose base
/// is `011ca244`/`011ca248`).
#[allow(clippy::too_many_arguments)]
fn hand_over_item(
    e: &mut Engine,
    p: u32,
    actor: u32,
    package: u32,
    change: u32,
    extra: &mut u32,
    owner: u32,
    container: u32,
    location: u32,
    data: u32,
) {
    if container != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(container))
        )
        .into_ret()
        .u32()
            != 0
    {
        let count = typed_call!(
            crate::forms::FAMILY,
            0x0067_2930,
            crate::forms::package::initial_target_count(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
        typed_call!(
            crate::ai::FAMILY,
            0x0089_2e90,
            crate::ai::actor_p3::fn_00892e90(
                e,
                crate::word_as(actor),
                crate::word_as(form),
                crate::word_as(*extra),
                crate::word_as(container),
                crate::word_as(count),
                crate::word_as(owner)
            )
        );
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) != 0 {
        *extra = first_extra_list(e, change);
    }
    let mut point = 0u32;
    if location != 0 {
        let mut reference = typed_call!(
            crate::ai_queries::FAMILY,
            0x0067_f390,
            crate::ai_queries::queries::location_reference(e, crate::word_as(location))
        )
        .into_ret()
        .u32();
        if reference == 0 {
            reference = word(e, p, 0x44);
        }
        if reference != 0 {
            let mut special =
                typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                    == e.global::<u32>(ACTIVATE_FORM_B);
            if !special {
                special = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                    == e.global::<u32>(ACTIVATE_FORM_A);
            }
            if special {
                point = e.vcall(reference, 0x1f4, &[]).u32();
            }
        }
    }
    let mut count = 1u32;
    if typed_call!(
        crate::forms::FAMILY,
        0x0068_0020,
        crate::forms::package_target::targ_reference(e, crate::word_as(data))
    )
    .into_ret()
    .u32()
        == 0
    {
        count = typed_call!(
            crate::forms::FAMILY,
            0x0067_2930,
            crate::forms::package::initial_target_count(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
    }
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
    e.vcall(actor, 0x3cc, &args![form, *extra, count, point, 0u32]);
}

// Typed from 0091c810
/// Unnamed in the map (`Update_ov2`'s procedure 7, the one-hour escort):
/// like [`middle_high_process_process_escort`] without pathing. Without
/// the actor's item change, the acquire object's item (+0x64) of this
/// actor is taken (`GetInventoryItem`). When the package location is
/// reached (slot 0x13C): without an escort the item change is handed
/// over ([`hand_over_item`]) and deleted, and for target object types
/// 0x0C and 0x13 to 0x17 every object still to acquire is handed over in
/// turn, then the default outfit is put back and the action completes
/// (slot 0x118); the procedure advances. With an escort within the
/// distance the procedure advances and the escorted actor's created
/// package ends as in `ProcessEscort`. Otherwise the radius and distance
/// are computed and not used. Always returns false.
///
/// The two offsets the escort branch compares (`-0x14`, `-0x30` in the
/// game's frame) are never written by the function; the game reads
/// whatever its stack holds there, the translation zero (both lengths
/// 0.0, so the comparison passes).
pub fn fn_0091c810(e: &mut Engine, this: Ptr<MiddleHighProcess>, actor: u32) -> bool {
    let p = this.addr();
    let running = e.vcall(p, 0x27c, &[]).u32();
    if running == 0 {
        return false;
    }
    let mut change = typed_call!(
        crate::ai::FAMILY,
        0x008a_2d40,
        crate::ai::actor_p3::fn_008a2d40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if change == 0 {
        let accepted = |e: &mut Engine| {
            let target = word(e, p, 0x40);
            if e.vcall(target, 0x100, &[]).bool() {
                return true;
            }
            let target = word(e, p, 0x40);
            let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
            typed_call!(
                crate::forms::FAMILY,
                0x0057_5450,
                crate::forms::unplaced_a_005::inventory::ref_has_item_by_form_id(
                    e,
                    crate::word_as(actor),
                    crate::word_as(owner)
                )
            )
            .into_ret()
            .bool()
        };
        let ok = word(e, p, 0x40) != 0 && accepted(e);
        if !ok {
            e.vcall(p, 0x8c, &args![actor]);
            if word(e, p, 0x40) == 0 || !accepted(e) {
                e.vcall(p, 0x288, &args![actor, 1u32]);
                if !typed_call!(
                    crate::ai::FAMILY,
                    0x008b_3bb0,
                    crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
                {
                    e.vcall(p, 0x294, &args![actor]);
                }
                return false;
            }
        }
    }
    if change == 0 && word(e, p, 0x64) != 0 && word(e, word(e, p, 0x64), 0) == actor {
        let item = word(e, word(e, p, 0x64), 4);
        change = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_6260,
            crate::cell_refs::components::tes_object_refr_get_inventory_item(
                e,
                crate::word_as(actor),
                crate::word_as(item),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
    }
    let mut escort = false;
    if word(e, p, 0x40) != 0 {
        let target = word(e, p, 0x40);
        if e.vcall(target, 0x100, &[]).bool() && word(e, p, 0x40) != actor {
            escort = true;
            let target = word(e, p, 0x40);
            let leader = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(target),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_OBJECT_REFR),
                    crate::word_as(TYPE_ACTOR),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
            let leader_package = e.vcall(process, 0x22c, &[]).u32();
            if word(e, p, 0x40) != e.global::<u32>(PLAYER)
                && (leader_package == 0
                    || (typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0041_ca90,
                        crate::ai_queries::queries::package_type(e, crate::word_as(leader_package))
                    )
                    .into_ret()
                    .u32()
                        != 1
                        && !typed_call!(
                            crate::forms::FAMILY,
                            0x0067_4d40,
                            crate::forms::package::is_created(e, crate::word_as(leader_package))
                        )
                        .into_ret()
                        .bool()))
            {
                e.vcall(p, 0x284, &args![0u32]);
                return false;
            }
        }
    }
    e.with_stack(0x30, |e, locals| {
        let offset = locals.addr();
        let first = offset + 0xc;
        let second = offset + 0x18;
        let scratch = offset + 0x24;
        let at = e.vcall(actor, 0x1f4, &[]).u32();
        for index in [0u32, 4, 8] {
            let value = word(e, at, index);
            e.mem.set_u32(offset + index, value);
        }
        if escort {
            let target = word(e, p, 0x40);
            let target_at = e.vcall(target, 0x1f4, &[]).u32();
            let actor_at = e.vcall(actor, 0x1f4, &[]).u32();
            subtract_into(e, offset, scratch, actor_at, target_at);
        }
        let mut distance = 0.0f32;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
        if escort {
            distance = escort_distance(e, p, actor, running);
        }
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
        let location = typed_call!(crate::ai_queries::FAMILY, 0x0055_b980, crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))).into_ret().u32();
        if location == 0
            || !e
                .vcall(running, 0x13c, &args![actor, 0u32, minus_one, 0u32])
                .bool()
        {
            let current = e.vcall(p, 0x22c, &[]).u32();
            let radius = typed_call!(crate::forms::FAMILY, 0x0067_87e0, crate::forms::package_place::radius_actor_to_ref_target(e, crate::word_as(current), crate::word_as(actor), crate::word_as(0u32))).into_ret().f64();
            typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, radius));
            let target = word(e, p, 0x40);
            if target != 0 && e.vcall(target, 0x100, &[]).bool() {
                let target = word(e, p, 0x40);
                typed_call!(crate::refr_3d::FAMILY, 0x0057_23b0, crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(e, crate::word_as(actor), crate::word_as(target), crate::word_as(0u32), crate::word_as(0u32)));
            }
            return;
        }
        if !escort {
            let place = typed_call!(crate::ai_queries::FAMILY, 0x0055_b980, crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))).into_ret().u32();
            let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, running));
            if change != 0 {
                let mut extra = first_extra_list(e, change);
                let mut owner = 0u32;
                if extra != 0 && typed_call!(crate::extra_data::FAMILY, 0x0041_c8d0, crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))).into_ret().u32() != 0 {
                    let reference = typed_call!(crate::extra_data::FAMILY, 0x0041_c8d0, crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))).into_ret().u32();
                    owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
                }
                let location = typed_call!(crate::ai_queries::FAMILY, 0x0055_b980, crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))).into_ret().u32();
                let mut container = typed_call!(crate::ai_queries::FAMILY, 0x0067_f390, crate::ai_queries::queries::location_reference(e, crate::word_as(location))).into_ret().u32();
                if container == 0 {
                    container = word(e, p, 0x44);
                }
                hand_over_item(
                    e, p, actor, running, change, &mut extra, owner, container, place, data,
                );
                if change != 0 {
                    typed_call!(crate::cell_refs::FAMILY, 0x0044_59e0, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(e, crate::word_as(change), crate::word_as(1u32)));
                }
                let kind = typed_call!(crate::forms::FAMILY, 0x0068_0080, crate::forms::package_target::targ_object_type(e, crate::word_as(data))).into_ret().i32();
                let several = kind == 0xc || {
                    let kind = typed_call!(crate::forms::FAMILY, 0x0068_0080, crate::forms::package_target::targ_object_type(e, crate::word_as(data))).into_ret().i32();
                    kind >= 0x13 && typed_call!(crate::forms::FAMILY, 0x0068_0080, crate::forms::package_target::targ_object_type(e, crate::word_as(data))).into_ret().i32() <= 0x17
                };
                if several {
                    while !typed_call!(
                        leaf::FAMILY,
                        0x0082_56d0,
                        leaf::both_words_zero(e, p + 0x5c)
                    ) {
                        let item = node_item(e, p + 0x5c);
                        e.mem.set_u32(p + 0x64, item);
                        typed_call!(crate::ai::FAMILY, 0x0090_5330, crate::ai::combat_behavior::remove_list_item_by_pointer(e, crate::word_as(p + 0x5c), crate::word_as(p + 0x64)));
                        let acquire = word(e, p, 0x64);
                        let reference = word(e, acquire, 0);
                        e.vcall(p, 0x12c, &args![reference]);
                        let acquire = word(e, p, 0x64);
                        let object = word(e, acquire, 4);
                        let next = typed_call!(crate::cell_refs::FAMILY, 0x0057_6260, crate::cell_refs::components::tes_object_refr_get_inventory_item(e, crate::word_as(actor), crate::word_as(object), crate::word_as(0u32))).into_ret().u32();
                        let acquire = word(e, p, 0x64);
                        if acquire != 0 {
                            typed_call!(crate::interface::FAMILY, 0x007b_3fa0, crate::interface::methods::racesexmenu_destruct_2(e, crate::word_as(acquire), crate::word_as(1u32)));
                        }
                        e.mem.set_u32(p + 0x64, 0);
                        hand_over_item(
                            e, p, actor, running, next, &mut extra, owner, container, place, data,
                        );
                        if next != 0 {
                            typed_call!(crate::cell_refs::FAMILY, 0x0044_59e0, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(e, crate::word_as(next), crate::word_as(1u32)));
                        }
                    }
                    reset_outfit_by_kind(e, p, actor);
                }
                e.vcall(p, 0x118, &args![1u32]);
            }
            e.vcall(p, 0x288, &args![actor, 1u32]);
        } else {
            let length = typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(offset))).into_ret().f64();
            if f64::from(distance) >= length {
                let first_length = typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(first))).into_ret().f64();
                let second_length = typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(second))).into_ret().f64();
                if second_length >= first_length {
                    e.vcall(p, 0x288, &args![actor, 1u32]);
                    let leader = word(e, p, 0x40);
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                    if e.vcall(process, 0x27c, &[]).u32() != 0 {
                        let process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                        e.vcall(process, 0x288, &args![actor, 1u32]);
                        let process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                        let package = e.vcall(process, 0x27c, &[]).u32();
                        if typed_call!(crate::forms::FAMILY, 0x0067_4d40, crate::forms::package::is_created(e, crate::word_as(package))).into_ret().bool() {
                            let process =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, leader));
                            e.vcall(process, 0x234, &[]);
                            if typed_call!(crate::ai::FAMILY, 0x008b_3bb0, crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(leader))).into_ret().bool() {
                                typed_call!(crate::ai::FAMILY, 0x0087_faa0, crate::ai::actor_core_values::end_movement(e, crate::word_as(leader)));
                            }
                            e.vcall(p, 0x118, &args![1u32]);
                            e.vcall(p, 0x24, &args![actor, 0u32]);
                            return;
                        }
                    }
                }
            }
        }
        if !typed_call!(crate::ai::FAMILY, 0x008b_3bb0, crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))).into_ret().bool() {
            e.vcall(p, 0x294, &args![actor]);
        }
    });
    false
}

/// The outfit reset at the end of `0091c810`'s hand-over: both flags set
/// unless the current package (slot 0x22C) has flag 0x200000 (second
/// cleared); an actor whose slot 0x218 answers true as `TESNPC`
/// (`006047c0` with `(first, second, 0, 1)`), else as `TESCreature`
/// (`InitDefaultWorn`).
fn reset_outfit_by_kind(e: &mut Engine, p: u32, actor: u32) {
    let mut second = 1u32;
    if e.vcall(p, 0x22c, &[]).u32() != 0 {
        let current = e.vcall(p, 0x22c, &[]).u32();
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_1b00,
            crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(current))
        )
        .into_ret()
        .bool()
        {
            second = 0;
        }
    }
    if e.vcall(actor, 0x218, &[]).bool() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let npc = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_TES_NPC),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if npc != 0 {
            e.call(
                NPC_INIT_DEFAULT_WORN,
                &args![npc, actor, 1u32, second, 0u32, 1u32],
            );
        }
    } else {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let creature = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_TES_CREATURE),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if creature != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_9e00,
                crate::forms::creature::init_default_worn(
                    e,
                    crate::word_as(creature),
                    crate::word_as(actor),
                    crate::word_as(1u32),
                    crate::word_as(second),
                    crate::word_as(1u32)
                )
            );
        }
    }
}

// Typed from 0091d3c0
/// `MiddleHighProcess::ProcessFollowOneHour` (Xbox PDB): an hour of
/// [`middle_high_process_process_follow`] without the move mode and the
/// unused elapsed-hours calls (the second word, a float, is not read).
/// Returns true only when pathing to the target (slot 0x824) fails.
pub fn middle_high_process_process_follow_one_hour(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    _unused_2: u32,
    advance: u8,
) -> bool {
    let p = this.addr();
    let running = e.vcall(p, 0x27c, &[]).u32();
    if running != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_6290,
            crate::ai::actor_alert::package_flag_10000(e, crate::word_as(running))
        )
        .into_ret()
        .bool()
    {
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            crate::ai::FAMILY,
            0x0096_2720,
            crate::ai::player_character_p3::fn_00962720(
                e,
                crate::word_as(player),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
        let player = e.global::<u32>(PLAYER);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x0096_2620,
            crate::ai::player_character_p3::fn_00962620(e, crate::word_as(player))
        )
        .into_ret()
        .i32();
        let limit = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(
                e,
                crate::word_as(FOLLOW_COUNT_LIMIT_SETTING)
            )
        )
        .into_ret()
        .u32();
        if count >= e.mem.i32(limit) {
            return false;
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0067_4f30,
            crate::forms::package::set_pack_flag_10000(
                e,
                crate::word_as(running),
                crate::word_as(0u32)
            )
        );
    }
    let reset = if word(e, p, 0x40) == 0 {
        true
    } else {
        let target = word(e, p, 0x40);
        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
    };
    if reset {
        e.vcall(p, 0x8c, &args![actor]);
        if word(e, p, 0x40) != 0 {
            let target = word(e, p, 0x40);
            store_last_seen(e, p, target);
        }
    }
    if word(e, p, 0x40) == 0 {
        if advance != 0 {
            e.vcall(p, 0x288, &args![actor, 1u32]);
        }
        return false;
    }
    let target = word(e, p, 0x40);
    let distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(target),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64() as f32;
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(actor)
        )
    );
    let target = word(e, p, 0x40);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(target)
        )
    );
    let radius = typed_call!(
        crate::forms::FAMILY,
        0x0067_87e0,
        crate::forms::package_place::radius_actor_to_ref_target(
            e,
            crate::word_as(running),
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64() as f32;
    let saved = word(e, p, 0x40);
    let mut finished = saved == 0;
    if !finished
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            == 1
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
        )
        .into_ret()
        .u32()
            != 0
    {
        let location = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(running))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_8ca0,
            crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
        )
        .into_ret()
        .i32()
            < 2
        {
            finished = package_reached(e, running, actor);
        }
    }
    if finished {
        if advance != 0 {
            e.vcall(p, 0x288, &args![actor, 1u32]);
            if typed_call!(
                crate::forms::FAMILY,
                0x0067_4d40,
                crate::forms::package::is_created(e, crate::word_as(running))
            )
            .into_ret()
            .bool()
            {
                if e.vcall(p, 0x20c, &[]).u32() != 0 {
                    e.vcall(p, 0x214, &[]);
                } else {
                    e.vcall(p, 0x234, &[]);
                }
                e.vcall(p, 0x24, &args![actor, 0u32]);
                return false;
            }
            if !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            {
                e.vcall(p, 0x294, &args![actor]);
            }
        }
    } else {
        let target = word(e, p, 0x40);
        let at = e.vcall(target, 0x1f4, &[]).u32();
        let moved = e.with_stack(12, |e, offset| {
            let result = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(p + 0xfc),
                    crate::word_as(offset),
                    crate::word_as(at)
                )
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(result))
            )
            .into_ret()
            .f64() as f32
        });
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(FOLLOW_MOVED_SETTING))
        )
        .into_ret()
        .u32();
        let limit = e.mem.f32(value);
        let go = if f64::from(limit) < f64::from(moved) {
            true
        } else {
            f64::from(radius) < f64::from(distance)
                && typed_call!(
                    crate::ai::FAMILY,
                    0x008b_3bb0,
                    crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
        };
        if go {
            if !setup_path_to(e, p, actor, |e| {
                let target = word(e, p, 0x40);
                e.vcall(target, 0x1f4, &[]).u32()
            }) {
                return true;
            }
            let target = word(e, p, 0x40);
            store_last_seen(e, p, target);
        }
    }
    let distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(saved),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64() as f32;
    if f64::from(radius) > f64::from(distance)
        && !typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0087_faa0,
            crate::ai::actor_core_values::end_movement(e, crate::word_as(actor))
        );
    }
    false
}

/// Whether the player is the target and sleeping or resting with its
/// byte +0x20C clear; then it gets `005c1a00` with `(0, 1)` and the
/// procedure goes back by `step` (slot 0x288).
fn wake_player_target(e: &mut Engine, p: u32, actor: u32, step: u32) -> bool {
    let player = e.global::<u32>(PLAYER);
    if word(e, p, 0x40) != player
        || !typed_call!(
            crate::ai::FAMILY,
            0x0094_df60,
            crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        || byte(e, e.global::<u32>(PLAYER), 0x20c) != 0
    {
        return false;
    }
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_1a00,
        crate::scripts::lifecycle::tesscriptfunctions_initialize_field_654(
            e,
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    e.vcall(p, 0x288, &args![actor, step]);
    true
}

// Typed from 0091d810
/// `MiddleHighProcess::ProcessActivateOneHour` (Xbox PDB): an hour of
/// activating the target (+0x40, set through slot 0x8C; a missing or
/// flagged target advances the procedure). A type-9 package whose slot
/// 0x148 refuses goes back. The actor is close within 128.0 of a door's
/// teleport point, or as the current package's slot 0x144 says. Not
/// close: a sitting actor gets up (slot 0x2AC) and the target point is
/// read; false. Close: a sleeping or resting player target is woken
/// (steps -2 and -1); a non-actor target is activated
/// (`TESObjectREFR::Activate`); the target is marked activated (slot
/// 0x4EC) and the procedure advances; true.
pub fn middle_high_process_process_activate_one_hour(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) -> bool {
    let p = this.addr();
    let running = e.vcall(p, 0x27c, &[]).u32();
    if word(e, p, 0x40) == 0 {
        e.vcall(p, 0x8c, &args![actor]);
    }
    let missing = word(e, p, 0x40) == 0 || {
        let target = word(e, p, 0x40);
        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
    };
    if missing {
        e.vcall(p, 0x288, &args![actor, 1u32]);
        return false;
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(running))
    )
    .into_ret()
    .u32()
        == 9
        && !e.vcall(running, 0x148, &args![actor, 300u32]).bool()
    {
        e.vcall(p, 0x288, &args![actor, u32::MAX]);
    }
    let target = word(e, p, 0x40);
    let door = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(target)
        )
    )
    .into_ret()
    .u32();
    let close = if door != 0 {
        let at = e.vcall(actor, 0x1f4, &[]).u32();
        let length = e.with_stack(12, |e, offset| {
            let target = word(e, p, 0x40);
            let door_point = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8fa0,
                crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                    e,
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(door_point),
                    crate::word_as(offset),
                    crate::word_as(at)
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(offset))
            )
            .into_ret()
            .f64()
        });
        length <= e.global::<f64>(ACTIVATE_DOOR_DISTANCE)
    } else {
        let current = e.vcall(p, 0x22c, &[]).u32();
        e.vcall(current, 0x144, &args![actor, 0u32]).bool()
    };
    if !close {
        if e.vcall(actor, 0x214, &[]).u32() != 0 {
            e.vcall(p, 0x2ac, &args![actor]);
        }
        e.with_stack(12, |e, point| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            let target = word(e, p, 0x40);
            let at = if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                let target = word(e, p, 0x40);
                e.vcall(target, 0x1f4, &[]).u32()
            } else {
                let target = word(e, p, 0x40);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8fa0,
                    crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                        e,
                        crate::word_as(target)
                    )
                )
                .into_ret()
                .u32()
            };
            for offset in [0u32, 4, 8] {
                let value = word(e, at, offset);
                e.mem.set_u32(point.addr() + offset, value);
            }
        });
        return false;
    }
    if wake_player_target(e, p, actor, 0xffff_fffe) {
        return false;
    }
    let target = word(e, p, 0x40);
    if !e.vcall(target, 0x100, &[]).bool() {
        e.vcall(p, 0x4ec, &args![1u32]);
        let target = word(e, p, 0x40);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3170,
            crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                e,
                crate::word_as(target),
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        e.vcall(p, 0x288, &args![actor, 1u32]);
        return true;
    }
    if wake_player_target(e, p, actor, u32::MAX) {
        return false;
    }
    e.vcall(p, 0x4ec, &args![1u32]);
    e.vcall(p, 0x288, &args![actor, 1u32]);
    true
}
/// `Actor::CanKnockDown` (name unconfirmed).
pub(crate) const ACTOR_CAN_KNOCK_DOWN: u32 = 0x008845a0;
/// `Actor` call clearing the look-at target (name unconfirmed).
pub(crate) const ACTOR_CLEAR_LOOK_AT_TARGET: u32 = 0x008b3d30;
/// `Actor` call finding an animation group (name unconfirmed).
pub(crate) const ACTOR_GET_ANIM_GROUP: u32 = 0x00897910;
/// `Actor` call returning the character controller (name unconfirmed).
pub(crate) const ACTOR_GET_CHAR_CONTROLLER: u32 = 0x009306d0;
/// `Actor::GetClass` (name unconfirmed).
pub(crate) const ACTOR_GET_CLASS: u32 = 0x00884350;
/// `Actor::GetFatigue`, the `double` result in ST0.
pub(crate) const ACTOR_GET_FATIGUE: u32 = 0x00893500;
/// `Actor` call reading the iron sights state (name unconfirmed).
pub(crate) const ACTOR_GET_IRON_SIGHTS: u32 = 0x008bbc10;
/// `Actor` call returning a `float` in ST0 (name unconfirmed).
pub(crate) const ACTOR_GET_LOOKING: u32 = 0x00931d70;
/// `Actor::GetOutofFurnitureQuick` (name unconfirmed).
pub(crate) const ACTOR_GET_OUT_OF_FURNITURE_QUICK: u32 = 0x0088d640;
/// `Actor::GetShouldAttackActor`.
pub(crate) const ACTOR_GET_SHOULD_ATTACK_ACTOR: u32 = 0x008b06d0;
/// `Actor` call (name unconfirmed).
pub(crate) const ACTOR_IS_ANIM_IDLE_QUEUED: u32 = 0x008ba4a0;
/// `Actor::IsCloseToGround` (name unconfirmed).
pub(crate) const ACTOR_IS_CLOSE_TO_GROUND: u32 = 0x008a8300;
/// `Actor` call paying gold to an actor `(actor, amount)` (name unconfirmed).
pub(crate) const ACTOR_PAY_GOLD_TO_ACTOR: u32 = 0x008924e0;
/// `Actor` call `(1.0, 1.0)` (name unconfirmed).
pub(crate) const ACTOR_PICK_ANIMATIONS: u32 = 0x00895110;
/// `Actor` call setting the animation action `(-1, 0)` (name unconfirmed).
pub(crate) const ACTOR_SET_ANIM_ACTION: u32 = 0x008a73e0;
/// `MobileObject::SetChaseBip` (Xbox PDB).
pub(crate) const ACTOR_SET_CHASE_BIP: u32 = 0x00931fb0;
/// `Actor::SetHavokWeapon` (Xbox PDB).
pub(crate) const ACTOR_SET_HAVOK_WEAPON: u32 = 0x008a5eb0;
/// `Actor` call setting the iron sights `(0, 0, 0)` (name unconfirmed).
pub(crate) const ACTOR_SET_IRON_SIGHTS: u32 = 0x008bb650;
/// `Actor` call setting a `float` value (name unconfirmed).
pub(crate) const ACTOR_SET_LOOKING: u32 = 0x00931d90;
/// `Actor` call stopping the movement (name unconfirmed).
pub(crate) const ACTOR_STOP_MOVING: u32 = 0x008b3ab0;
/// Adds an explosion impulse to a rigid body holder (name unconfirmed).
pub(crate) const ADD_EXPLOSION_IMPULSE: u32 = 0x0062b660;
/// Integer game setting used as the alarm search radius.
pub(crate) const ALARM_RADIUS_SETTING: u32 = 0x011cdbec;
/// Callback of the alarm search around the actor.
pub(crate) const ALARM_SEARCH_CALLBACK: u32 = 0x008e3ea0;
/// Answers true when the alarm item needs no search (name unconfirmed).
pub(crate) const ALARM_SKIP_SEARCH: u32 = 0x00833c20;
/// `Animation` call blending a group out `(group, 0)` (name unconfirmed).
pub(crate) const ANIMATION_BLEND_OUT: u32 = 0x004994f0;
/// Size the save data of an animation takes (name unconfirmed).
pub(crate) const ANIMATION_GET_SAVE_SIZE: u32 = 0x0049aa20;
/// `Animation` call playing a group `(group, 1, -1, -1)` (name unconfirmed).
pub(crate) const ANIMATION_PLAY_GROUP: u32 = 0x00494740;
/// Writes the save data of an animation (name unconfirmed).
pub(crate) const ANIMATION_SAVE_ANIMATION: u32 = 0x0049aa80;
/// `Animation` update `(actor, 0.0, time)` (name unconfirmed).
pub(crate) const ANIMATION_UPDATE: u32 = 0x00491180;
/// `Animation` movement update `(actor)` (name unconfirmed).
pub(crate) const ANIMATION_UPDATE_MOVEMENT: u32 = 0x00493900;
/// Type of an animation group id (name unconfirmed).
pub(crate) const ANIM_GROUP_TYPE: u32 = 0x005f2440;
/// Audio manager call building a sound handle from a file name (name unconfirmed).
pub(crate) const AUDIO_GET_SOUND_HANDLE_BY_FILENAME: u32 = 0x00ad7480;
/// `BSAudio::QInstance`.
pub(crate) const AUDIO_INSTANCE: u32 = 0x00453a70;
/// Audio call pre-caching a sound `(sound, kind, fallback)` (name unconfirmed).
pub(crate) const AUDIO_PRECACHE: u32 = 0x00ad8100;
/// Starts a knock-down on a rigid body holder (name unconfirmed).
pub(crate) const BLEND_DO_KNOCK_DOWN: u32 = 0x00c9b670;
/// `GetBipBlendValue`, the `double` result in ST0.
pub(crate) const BLEND_GET_BIP_BLEND_VALUE: u32 = 0x00c82580;
/// Calendar time scale as a `double` in ST0 (name unconfirmed).
pub(crate) const CALENDAR_GET_TIME_SCALE: u32 = 0x00867950;
/// `TESClass::IsGuard` (name unconfirmed).
pub(crate) const CLASS_IS_GUARD: u32 = 0x005f6e60;
/// Clears the gun wobble of an object group entry (name unconfirmed).
pub(crate) const CLEAR_GUN_WOBBLE: u32 = 0x008d6a80;
/// Collision query `(related, 0)` (name unconfirmed).
pub(crate) const COLLISION_GET_FACE_UP: u32 = 0x00c6b7b0;
/// Double 300.0, the distance a combat target counts as near.
pub(crate) const COMBAT_NEAR_DISTANCE: u32 = 0x01077e08;
/// Float game setting, the number of combat rounds.
pub(crate) const COMBAT_ROUNDS_SETTING: u32 = 0x011cd6cc;
/// Character controller position getter `(controller, out)` (name unconfirmed).
pub(crate) const CONTROLLER_GET_POSITION: u32 = 0x00812b00;
/// Sets a controller flag `(0x8000000, on)` on the object at +0x410 (name unconfirmed).
pub(crate) const CONTROLLER_SET_FLAG: u32 = 0x00629670;
/// Sets the velocity modifier of the controller `(vector, scale)` (name unconfirmed).
pub(crate) const CONTROLLER_SET_VELOCITY_MODIFIER: u32 = 0x00c6d4d0;
/// Returns the address of the debug flag byte of the object in ECX (name unconfirmed).
pub(crate) const DEBUG_BYTE_ADDRESS: u32 = 0x00408d60;
/// Size the active effects take in a save (name unconfirmed).
pub(crate) const EFFECTS_GET_SAVE_SIZE: u32 = 0x00805a00;
/// Writes the active effects to a save (name unconfirmed).
pub(crate) const EFFECTS_SAVE_GAME: u32 = 0x00805b40;
/// Text "Equip".
pub(crate) const EQUIP_NAME: u32 = 0x0104837c;
/// Reads the weapon idle sound handle of an extra list.
pub(crate) const EXTRA_GET_WEAPON_IDLE_SOUND: u32 = 0x004189c0;
/// Stores the weapon idle sound handle in an extra list.
pub(crate) const EXTRA_SET_WEAPON_IDLE_SOUND: u32 = 0x0041a3e0;
/// Callback of the furniture search (this unit `fn_00922960`).
pub(crate) const FIND_BED_CHAIRS_CALLBACK: u32 = 0x00922960;
/// Follower bark `(actor, 0)` (name unconfirmed).
pub(crate) const FOLLOWER_BARK: u32 = 0x008d5cb0;
/// Answers whether a furniture marker value is a sit marker (cdecl, name unconfirmed).
pub(crate) const FORM_IS_SIT_MARKER: u32 = 0x00509510;
/// Answers whether a furniture marker value is a sleep marker (cdecl, name unconfirmed).
pub(crate) const FORM_IS_SLEEP_MARKER: u32 = 0x005094f0;
/// Global list of the furniture found by the search.
pub(crate) const FOUND_FURNITURE_LIST: u32 = 0x011e0424;
/// Game setting used as the furniture search radius.
pub(crate) const FURNITURE_SEARCH_SETTING: u32 = 0x011cd24c;
/// Global byte: the furniture search looks for seats.
pub(crate) const FURNITURE_SEARCH_SIT: u32 = 0x011e040c;
/// `LowProcess::GetGenericLocation`.
pub(crate) const GENERIC_LOCATION: u32 = 0x008041a0;
/// `TESIdleManager::GetIdleToPlay`.
pub(crate) const GET_IDLE_TO_PLAY: u32 = 0x00600950;
/// Heading of a vector as a `double` in ST0 (name unconfirmed).
pub(crate) const GET_Z_ANGLE_FROM_VECTOR: u32 = 0x004b13c0;
/// Table of animation group types, 0x24 bytes per entry.
pub(crate) const GROUP_TYPE_TABLE: u32 = 0x011977e4;
/// Double 3.14159274101257, half a turn in radians.
pub(crate) const HALF_TURN: u32 = 0x0101ff40;
/// Rigid body holder update `(holder, flag, 1, 0)` (cdecl, name unconfirmed).
pub(crate) const HOLDER_UPDATE: u32 = 0x00c69fc0;
/// Text "Holster".
pub(crate) const HOLSTER_NAME: u32 = 0x01048384;
/// Double 23.0, the hour wrap of the knock timer.
pub(crate) const HOURS_WRAP: u32 = 0x01035838;
/// `TESIdleForm::GetIdleAnimGroupSection`.
pub(crate) const IDLE_GET_ANIM_GROUP_SECTION: u32 = 0x005ff160;
/// The idle manager object.
pub(crate) const IDLE_MANAGER: u32 = 0x011cb6a0;
/// Answers whether the Pip-Boy menu is open (name unconfirmed).
pub(crate) const INTERFACE_IS_IN_PIPBOY_MENU: u32 = 0x00705a00;
/// Full name of the form of an item change (name unconfirmed).
pub(crate) const ITEM_CHANGE_FULL_NAME: u32 = 0x004be2d0;
/// Float 16.0, the distance for `IsCloseToGround`.
pub(crate) const KNOCK_CLOSE_TO_GROUND: u32 = 0x0101e57c;
/// Float game setting dividing the knock strength.
pub(crate) const KNOCK_DIVISOR_SETTING: u32 = 0x011d1884;
/// Float game setting scaling the knock velocity.
pub(crate) const KNOCK_FIRST_SETTING: u32 = 0x011d16bc;
/// Returns the rigid body holder of an actor (also the target of `Actor` vtable slot 0x1D0; name unconfirmed).
pub(crate) const KNOCK_HOLDER: u32 = 0x0043fcd0;
/// Double 0.00066, hours per time-scale unit before the first get-up threshold.
pub(crate) const KNOCK_HOURS_FIRST: u32 = 0x01089910;
/// Double 0.0015, hours per time-scale unit before the second get-up threshold.
pub(crate) const KNOCK_HOURS_SECOND: u32 = 0x01089908;
/// Double 50.0, the knock impulse factor.
pub(crate) const KNOCK_IMPULSE_SCALE: u32 = 0x0101e2c0;
/// Float game setting scaling the knock velocity modifier.
pub(crate) const KNOCK_SECOND_SETTING: u32 = 0x011d15bc;
/// Text "##LightOn".
pub(crate) const LIGHT_ON_NAME: u32 = 0x01030e48;
/// Removes the first node of a list (name unconfirmed).
pub(crate) const LIST_POP_FRONT: u32 = 0x0063f7b0;
/// Cell of a package location (name unconfirmed).
pub(crate) const LOCATION_GET_CELL: u32 = 0x0067f3e0;
/// Object of a type 4 package location (name unconfirmed).
pub(crate) const LOCATION_GET_OBJECT: u32 = 0x0067f430;
/// Object type of a type 5 package location (name unconfirmed).
pub(crate) const LOCATION_GET_OBJECT_TYPE: u32 = 0x0067f480;
/// Answers whether a package location is generic (name unconfirmed).
pub(crate) const LOCATION_IS_GENERIC: u32 = 0x0067f970;
/// Callback of the location search around the actor.
pub(crate) const LOCATION_SEARCH_CALLBACK: u32 = 0x0090e660;
/// Float game setting used as the default location search radius.
pub(crate) const LOCATION_SEARCH_SETTING: u32 = 0x011cdebc;
/// `MagicCaster::InterruptCast` (name unconfirmed).
pub(crate) const MAGIC_CASTER_INTERRUPT_CAST: u32 = 0x00815b00;
/// Form id of a magic item (name unconfirmed).
pub(crate) const MAGIC_ITEM_FORM_ID: u32 = 0x0040a1e0;
/// Form id of a magic target (name unconfirmed).
pub(crate) const MAGIC_TARGET_FORM_ID: u32 = 0x008254c0;
/// Sets the heading of the marker at +0x148 (name unconfirmed).
pub(crate) const MARK_SET_HEADING: u32 = 0x00c54550;
/// `MiddleLowProcess::GetSaveSize`.
pub(crate) const MIDDLE_LOW_GET_SAVE_SIZE: u32 = 0x0092e420;
/// `MiddleLowProcess::SaveGame`.
pub(crate) const MIDDLE_LOW_SAVE_GAME: u32 = 0x0092e560;
/// Log message for a missing dynamic idle.
pub(crate) const MISSING_DYNAMIC_IDLE_MESSAGE: u32 = 0x010899b0;
/// Log message for a missing furniture entry animation.
pub(crate) const MISSING_ENTRY_ANIMATION_MESSAGE: u32 = 0x01089948;
/// Log message for a missing furniture exit animation.
pub(crate) const MISSING_EXIT_ANIMATION_MESSAGE: u32 = 0x01089a10;
/// Log message for a missing get-up animation.
pub(crate) const MISSING_GET_UP_MESSAGE: u32 = 0x01089918;
/// Log message for a missing weapon PRN node.
pub(crate) const MISSING_PRN_MESSAGE: u32 = 0x01089ac0;
/// Log message for a missing weapon animation.
pub(crate) const MISSING_WEAPON_ANIMATION_MESSAGE: u32 = 0x01089a88;
/// Text "##NifRound".
pub(crate) const NIF_ROUND_NAME: u32 = 0x01089a7c;
/// Text "NONE".
pub(crate) const NONE_NAME: u32 = 0x0101a6c0;
/// `PlayerCharacter::GetAnimation`.
pub(crate) const PLAYER_GET_ANIMATION: u32 = 0x00950a60;
/// `PlayerCharacter` animation getter variant (name unconfirmed).
pub(crate) const PLAYER_GET_ANIMATION_B: u32 = 0x00950bb0;
/// Answers whether the Pip-Boy is active (name unconfirmed).
pub(crate) const PLAYER_IS_PIPBOY_ACTIVE: u32 = 0x00967ae0;
/// Global word: the weapon bone node of the player.
pub(crate) const PLAYER_WEAPON_BONE_POINTER: u32 = 0x011e0410;
/// `MiddleHighProcess::ClearReservation`.
pub(crate) const PROCESS_CLEAR_RESERVATION: u32 = 0x00914b40;
/// Queues the knock explosion for the AI thread (name unconfirmed).
pub(crate) const QUEUE_ACTOR_KNOCK_EXPLOSION: u32 = 0x0087b090;
/// Queues a holder update for the AI thread (name unconfirmed).
pub(crate) const QUEUE_HOLDER_UPDATE: u32 = 0x0087b300;
/// Queues the model files of the weapon `(5, queued file, flag)` (name unconfirmed).
pub(crate) const QUEUE_WEAPON_FILES: u32 = 0x00525510;
/// Ragdoll call `(on)` (name unconfirmed).
pub(crate) const RAGDOLL_DISABLE_ANIM: u32 = 0x00c7c150;
/// Ragdoll call (name unconfirmed).
pub(crate) const RAGDOLL_ENABLE_ANIM: u32 = 0x00c7a8d0;
/// Ragdoll call `(on)` (name unconfirmed).
pub(crate) const RAGDOLL_ENABLE_FEEDBACK: u32 = 0x00c7ba10;
/// Ragdoll call (name unconfirmed).
pub(crate) const RAGDOLL_SYNC_TO_3D: u32 = 0x00c7d810;
/// Reference dead check `(0)` (name unconfirmed).
pub(crate) const REFERENCE_IS_DEAD: u32 = 0x005722c0;
/// Rigid body holder call `(a, b)` (name unconfirmed).
pub(crate) const RIGID_BODY_SET_FIXED: u32 = 0x00c8f210;
/// Log message for a save block above 0xFFFF bytes.
pub(crate) const SAVE_BLOCK_TOO_BIG_MESSAGE: u32 = 0x01015318;
/// Object whose debug byte (`00408d60`) enables the save size log.
pub(crate) const SAVE_DEBUG_OBJECT: u32 = 0x011de4e8;
/// Form currently being saved, or 0 (name unconfirmed).
pub(crate) const SAVE_LOAD_CURRENT_FORM: u32 = 0x004fd3e0;
/// `TESSaveLoadGame::SaveNumericID`.
pub(crate) const SAVE_NUMERIC_ID: u32 = 0x00857a10;
/// Save version byte of the save/load object (name unconfirmed).
pub(crate) const SAVE_VERSION: u32 = 0x008df040;
/// Writes bytes `(data, size)` to the save.
pub(crate) const SAVE_WRITE_BYTES: u32 = 0x008579b0;
/// `HUDMainMenu::SetMenuMode` (cdecl, one argument).
pub(crate) const SET_MENU_MODE: u32 = 0x00771700;
/// Sets ragdoll data on an extra list `(0)` (name unconfirmed).
pub(crate) const SET_RAGDOLL_DATA: u32 = 0x0041d490;
/// Float 0.1, the speed set while sitting or sleeping.
pub(crate) const SIT_SLEEP_SPEED: u32 = 0x0101e2bc;
/// Base flags of a sound record (cdecl, name unconfirmed).
pub(crate) const SOUND_BASE_FLAGS: u32 = 0x005e39b0;
/// Assigns a sound handle.
pub(crate) const SOUND_HANDLE_ASSIGN: u32 = 0x00418900;
/// Initialises a sound handle.
pub(crate) const SOUND_HANDLE_INIT: u32 = 0x0041a250;
/// Answers whether a sound handle is playing.
pub(crate) const SOUND_HANDLE_IS_PLAYING: u32 = 0x00ad8930;
/// Answers whether a sound handle is valid.
pub(crate) const SOUND_HANDLE_IS_VALID: u32 = 0x00ad8ce0;
/// Plays a sound handle `(0)`.
pub(crate) const SOUND_HANDLE_PLAY: u32 = 0x00ad8830;
/// Stores a byte at +4 (same function as `SET_FORM_TYPE`).
pub(crate) const SOUND_HANDLE_SET_BYTE_4: u32 = 0x004f15a0;
/// Sets the object a sound handle follows.
pub(crate) const SOUND_HANDLE_SET_OBJECT_TO_FOLLOW: u32 = 0x00ad8f20;
/// Sets the position of a sound handle.
pub(crate) const SOUND_HANDLE_SET_POSITION: u32 = 0x0068a7d0;
/// Stops a sound handle.
pub(crate) const SOUND_HANDLE_STOP: u32 = 0x00ad88f0;
/// `Animation` special idle done check (name unconfirmed).
pub(crate) const SPECIAL_IDLE_DONE_PLAYING: u32 = 0x004985f0;
/// `Animation::SpecialIdleFree`.
pub(crate) const SPECIAL_IDLE_FREE: u32 = 0x00498910;
/// `Animation` special idle loaded check (name unconfirmed).
pub(crate) const SPECIAL_IDLE_LOADED: u32 = 0x004981f0;
/// `Animation` special idle playing check (name unconfirmed).
pub(crate) const SPECIAL_IDLE_PLAYING: u32 = 0x004985b0;
/// `Animation` special idle queue (name unconfirmed).
pub(crate) const SPECIAL_IDLE_QUEUE: u32 = 0x00497ca0;
/// `Animation` special idle working check (name unconfirmed).
pub(crate) const SPECIAL_IDLE_WORKING: u32 = 0x00498f80;
/// Stops the dialogue of an actor (name unconfirmed).
pub(crate) const STOP_CURRENT_DIALOGUE: u32 = 0x00934250;
/// Returns the AI task queue interface (name unconfirmed).
pub(crate) const TASK_QUEUE_INTERFACE: u32 = 0x004537b0;
/// RTTI descriptor of `MiddleHighProcess`.
pub(crate) const TYPE_MIDDLE_HIGH_PROCESS: u32 = 0x0118c64c;
/// Answers whether the save uses sized blocks (name unconfirmed).
pub(crate) const USE_SAVE_GAME_BLOCKS: u32 = 0x00862110;
/// Normalises the vector in ECX (name unconfirmed).
pub(crate) const VECTOR_NORMALISE: u32 = 0x004a0c10;
/// Scales the vector in ECX by a float (name unconfirmed).
pub(crate) const VECTOR_SCALE: u32 = 0x00439180;
/// Animation group kind of a weapon form (name unconfirmed).
pub(crate) const WEAPON_FORM_GROUP_KIND: u32 = 0x0051f610;
/// The player's third-person byte (+0x64B, `is3rdPerson` in xNVSE's headers), `thiscall`.
pub(crate) const PLAYER_IS_THIRD_PERSON: u32 = 0x00524d10;
/// Sound form of a weapon (name unconfirmed).
pub(crate) const WEAPON_SOUND_FORM: u32 = 0x00522500;
/// Sound record of a sound form `(buffer)` (name unconfirmed).
pub(crate) const WEAPON_SOUND_RECORD: u32 = 0x004e75d0;
/// Returns the word at +0x14 of `this`.
pub(crate) const WORD_14: u32 = 0x00825c00;
/// Rigid body holder motion call `(1, 1, 0, 1)` (name unconfirmed).
pub(crate) const WORLD_SET_MOTION: u32 = 0x00c6a350;
/// Call at 00436AA0 (name unconfirmed).
pub(crate) const ACTOR_CALL_00436AA0: u32 = 0x00436aa0;
/// Call at 004997B0 (name unconfirmed).
pub(crate) const ACTOR_CALL_004997B0: u32 = 0x004997b0;
/// Call at 00569B80 (name unconfirmed).
pub(crate) const ACTOR_CALL_00569B80: u32 = 0x00569b80;
/// Call at 005CE9D0 (name unconfirmed).
pub(crate) const ACTOR_CALL_005CE9D0: u32 = 0x005ce9d0;
/// Call at 00884F80 (name unconfirmed).
pub(crate) const ACTOR_CALL_00884F80: u32 = 0x00884f80;
/// Call at 00893500 (name unconfirmed).
pub(crate) const ACTOR_CALL_00893500: u32 = 0x00893500;
/// Call at 008A5170 (name unconfirmed).
pub(crate) const ACTOR_CALL_008A5170: u32 = 0x008a5170;
/// Call at 008A6840 (name unconfirmed).
pub(crate) const ACTOR_CALL_008A6840: u32 = 0x008a6840;
/// Call at 00931D30 (name unconfirmed).
pub(crate) const ACTOR_CALL_00931D30: u32 = 0x00931d30;
/// Call at 00931ED0 (name unconfirmed).
pub(crate) const ACTOR_CALL_00931ED0: u32 = 0x00931ed0;
/// Call at 0055D520 (name unconfirmed).
pub(crate) const ACTOR_NAME_0055D520: u32 = 0x0055d520;
/// Call at 004F8960 (name unconfirmed).
pub(crate) const ACTOR_STATE_004F8960: u32 = 0x004f8960;
/// Call at 008C7AA0 (name unconfirmed).
pub(crate) const AI_THREAD_CHECK_008C7AA0: u32 = 0x008c7aa0;
/// Call at 004301B0 (name unconfirmed).
pub(crate) const ANIMATION_CALL_004301B0: u32 = 0x004301b0;
/// Call at 00491040 (name unconfirmed).
pub(crate) const ANIMATION_CALL_00491040: u32 = 0x00491040;
/// Call at 00494390 (name unconfirmed).
pub(crate) const ANIMATION_CALL_00494390: u32 = 0x00494390;
/// Call at 00496280 (name unconfirmed).
pub(crate) const ANIMATION_CALL_00496280: u32 = 0x00496280;
/// Call at 004974A0 (name unconfirmed).
pub(crate) const ANIMATION_CALL_004974A0: u32 = 0x004974a0;
/// Call at 00498230 (name unconfirmed).
pub(crate) const ANIMATION_CALL_00498230: u32 = 0x00498230;
/// Call at 005585E0 (name unconfirmed).
pub(crate) const ANIMATION_CALL_005585E0: u32 = 0x005585e0;
/// Call at 00511840 (name unconfirmed).
pub(crate) const AUDIO_MAP_00511840: u32 = 0x00511840;
/// Call at 00C9BDF0 (name unconfirmed).
pub(crate) const BLEND_CALL_00C9BDF0: u32 = 0x00c9bdf0;
/// Call at 0046E8C0 (name unconfirmed).
pub(crate) const CALL_0046E8C0: u32 = 0x0046e8c0;
/// Call at 005620E0 (name unconfirmed).
pub(crate) const CONTROLLER_CALL_005620E0: u32 = 0x005620e0;
/// Call at 00CA2AD0 (name unconfirmed).
pub(crate) const CONTROLLER_CALL_00CA2AD0: u32 = 0x00ca2ad0;
/// Call at 004A3A20 (name unconfirmed).
pub(crate) const CONVERT_004A3A20: u32 = 0x004a3a20;
/// Call at 004A3E00 (name unconfirmed).
pub(crate) const CONVERT_004A3E00: u32 = 0x004a3e00;
/// Call at 005F9E00 (name unconfirmed).
pub(crate) const CREATURE_CALL_005F9E00: u32 = 0x005f9e00;
/// Call at 004A0BD0 (name unconfirmed).
pub(crate) const DECAL_CALL_004A0BD0: u32 = 0x004a0bd0;
/// Call at 00483710 (name unconfirmed).
pub(crate) const EMPTY_00483710: u32 = 0x00483710;
/// Call at 004AAE30 (name unconfirmed).
pub(crate) const FIND_NODE_004AAE30: u32 = 0x004aae30;
/// Call at 005099C0 (name unconfirmed).
pub(crate) const FURNITURE_CALL_005099C0: u32 = 0x005099c0;
/// Call at 005A07F0 (name unconfirmed).
pub(crate) const GLOBAL_CALL_005A07F0: u32 = 0x005a07f0;
/// Call at 008A30F0 (name unconfirmed).
pub(crate) const GLOBAL_CALL_008A30F0: u32 = 0x008a30f0;
/// Call at 00A59C60 (name unconfirmed).
pub(crate) const HOLDER_CALL_00A59C60: u32 = 0x00a59c60;
/// Call at 0043D410 (name unconfirmed).
pub(crate) const KNOCK_CALL_0043D410: u32 = 0x0043d410;
/// Call at 0043FCD0 (name unconfirmed).
pub(crate) const KNOCK_HOLDER_0043FCD0: u32 = 0x0043fcd0;
/// Call at 0053D280 (name unconfirmed).
pub(crate) const LAND_CALL_0053D280: u32 = 0x0053d280;
/// Call at 006130E0 (name unconfirmed).
pub(crate) const LIST_HEAD_006130E0: u32 = 0x006130e0;
/// Call at 00568AB0 (name unconfirmed).
pub(crate) const MARK_CALL_00568AB0: u32 = 0x00568ab0;
/// Call at 0098DDD0 (name unconfirmed).
pub(crate) const MARK_CALL_0098DDD0: u32 = 0x0098ddd0;
/// Call at 00413F40 (name unconfirmed).
pub(crate) const NODE_CALL_00413F40: u32 = 0x00413f40;
/// Call at 0043B1B0 (name unconfirmed).
pub(crate) const NODE_CALL_0043B1B0: u32 = 0x0043b1b0;
/// Call at 0043B4A0 (name unconfirmed).
pub(crate) const NODE_CALL_0043B4A0: u32 = 0x0043b4a0;
/// Call at 0045BC00 (name unconfirmed).
pub(crate) const NODE_CALL_0045BC00: u32 = 0x0045bc00;
/// Call at 0048F7F0 (name unconfirmed).
pub(crate) const NODE_CALL_0048F7F0: u32 = 0x0048f7f0;
/// Call at 00508100 (name unconfirmed).
pub(crate) const NODE_CALL_00508100: u32 = 0x00508100;
/// Call at 005F2420 (name unconfirmed).
pub(crate) const NODE_CALL_005F2420: u32 = 0x005f2420;
/// Call at 0098ADB0 (name unconfirmed).
pub(crate) const NODE_CALL_0098ADB0: u32 = 0x0098adb0;
/// Call at 004ADE00 (name unconfirmed).
pub(crate) const NODE_CHILD_004ADE00: u32 = 0x004ade00;
/// Call at 0045BB80 (name unconfirmed).
pub(crate) const NODE_POSITION_0045BB80: u32 = 0x0045bb80;
/// Call at 006047C0 (name unconfirmed).
pub(crate) const NPC_CALL_006047C0: u32 = 0x006047c0;
/// Call at 00441B00 (name unconfirmed).
pub(crate) const PACKAGE_CALL_00441B00: u32 = 0x00441b00;
/// Call at 00672DD0 (name unconfirmed).
pub(crate) const PACKAGE_CALL_00672DD0: u32 = 0x00672dd0;
/// Call at 00524D30 (name unconfirmed).
pub(crate) const PLAYER_CALL_00524D30: u32 = 0x00524d30;
/// Call at 008ACED0 (name unconfirmed).
pub(crate) const PROCESS_CALL_008ACED0: u32 = 0x008aced0;
/// Call at 00571530 (name unconfirmed).
pub(crate) const REFERENCE_CALL_00571530: u32 = 0x00571530;
/// Call at 005B5E40 (name unconfirmed).
pub(crate) const SCRIPT_LOG_005B5E40: u32 = 0x005b5e40;
/// Call at 005215A0 (name unconfirmed).
pub(crate) const WEAPON_FORM_005215A0: u32 = 0x005215a0;
/// Call at 00522440 (name unconfirmed).
pub(crate) const WEAPON_FORM_00522440: u32 = 0x00522440;
/// Call at 00522470 (name unconfirmed).
pub(crate) const WEAPON_FORM_00522470: u32 = 0x00522470;
/// Call at 005224C0 (name unconfirmed).
pub(crate) const WEAPON_FORM_005224C0: u32 = 0x005224c0;
/// Call at 00450F90 (name unconfirmed).
pub(crate) const WORD_CALL_00450F90: u32 = 0x00450f90;
/// Log messages of the size log in `GetSaveSize`: with a form, without one.
pub(crate) const SAVE_SIZE_MESSAGES_GET: (u32, u32) = (0x0101_2cb0, 0x0101_2c78);
/// Log messages of the size log in `SaveGame`: with a form, without one.
pub(crate) const SAVE_SIZE_MESSAGES_SAVE: (u32, u32) = (0x0101_53a0, 0x0101_536c);
/// Double 10.0.
pub(crate) const TEN: u32 = 0x0102_0758;

// Typed from 0091db40
/// `MiddleHighProcess::ProcessCombat` (Xbox PDB): `actor`'s combat target
/// (+0x40) is cast to an actor. Without one (or when its form has flag
/// 0x800) the actor's slot 0x434 gets it and nothing else happens. A target
/// in the same cell as the actor (or closer than the double at `01077e08`,
/// 300.0; the comparison is false for NaN) whose process (`008d8520`) is at
/// level 1 is fought for as many rounds as the setting `011cd6cc`
/// truncates to: a round ends the loop when the actor's slot 0x22C answers
/// true, otherwise runs the actor's slot 0x438 and the target's when its
/// slot 0x22C answers false and its process is at level 1 (then its
/// process's slot 0x28 runs after the rounds). In every other case slot
/// 0x298 of this process runs with `(actor, 1, 0x101, 0)`.
pub fn middle_high_process_process_combat(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(COMBAT_ROUNDS_SETTING))
    )
    .into_ret()
    .u32();
    let mut rounds = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(e.mem.f32(setting)))
    )
    .into_ret()
    .u32();
    let mut target = cast_to_actor(e, word(e, p, 0x40));
    if target == 0 || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, target)) {
        e.vcall(actor, 0x434, &args![target]);
        return;
    }
    let mut check_distance = true;
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        != 0
    {
        let actor_cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let target_cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        check_distance = actor_cell != target_cell;
    }
    let near = !check_distance || {
        let distance = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        distance < e.global::<f64>(COMBAT_NEAR_DISTANCE)
    };
    let mut engaged = false;
    if near {
        let target_process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
        if target_process != 0 {
            let target_process =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            engaged = typed_call!(
                leaf::FAMILY,
                0x0045_cd60,
                leaf::word_at_28(e, target_process)
            ) == 1;
        }
    }
    if !engaged {
        e.vcall(p, 0x298, &args![actor, 1u32, 0x101u32, 0u32]);
        return;
    }
    let mut acted = false;
    while rounds != 0 && !e.vcall(actor, 0x22c, &args![0u32]).bool() {
        e.vcall(actor, 0x438, &[]);
        target = cast_to_actor(e, word(e, p, 0x40));
        if target != 0 && !e.vcall(target, 0x22c, &args![0u32]).bool() {
            let target_process =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            if typed_call!(
                leaf::FAMILY,
                0x0045_cd60,
                leaf::word_at_28(e, target_process)
            ) == 1
            {
                e.vcall(target, 0x438, &[]);
                acted = true;
            }
        }
        rounds = rounds.wrapping_sub(1);
    }
    if acted && target != 0 {
        let target_process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
        e.vcall(target_process, 0x28, &[]);
    }
}

/// `__RTDynamicCast(object, 0, TESObjectREFR, Actor, 0)`.
fn cast_to_actor(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_ACTOR),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 0091ded0
/// `MiddleHighProcess::ProcessAlarm` (Xbox PDB): with the package of slot
/// 0x22C (`alarm`; nothing happens without one): a guard class
/// (`TESClass::IsGuard` of `Actor::GetClass`) advances the procedure (slot
/// 0x288 with `(actor, 1)`). Otherwise each item of the list
/// `006130e0(alarm)` returns, until a null item, is searched around the
/// actor (`TESDataHandler::EnumReferencesCloseToPoint` with the integer
/// setting `011cdbec` as radius) unless `00833c20` answers true, and, while
/// no attack is wanted yet, `Actor::GetShouldAttackActor(target, 0, &out,
/// 0)` is asked (for items whose word +4 is above 2 only when the item's
/// form is an actor; the form is the `ItemChange` form, cast when its slot
/// 0x100 answers true). An attack runs slot 0x33C with `(actor, target, 0 x9,
/// 1, 0)`, none slot 0x288 with `(actor, 3)`.
pub fn middle_high_process_process_alarm(e: &mut Engine, this: Ptr<MiddleHighProcess>, actor: u32) {
    let p = this.addr();
    let alarm = e.vcall(p, 0x22c, &[]).u32();
    let package_word = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, alarm));
    let target = typed_call!(
        crate::forms::FAMILY,
        0x0068_0020,
        crate::forms::package_target::targ_reference(e, crate::word_as(package_word))
    )
    .into_ret()
    .u32();
    let mut attack = false;
    if alarm == 0 {
        return;
    }
    let class = typed_call!(
        crate::ai::FAMILY,
        0x0088_4350,
        crate::ai::actor_core_packages::class(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::forms::FAMILY,
        0x005f_6e60,
        crate::forms::records::tes_class_is_guard(e, crate::word_as(class))
    )
    .into_ret()
    .bool()
    {
        e.vcall(p, 0x288, &args![actor, 1u32]);
        return;
    }
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0061_30e0,
        crate::forms::fields::tesrace_member_address_at_80(e, crate::word_as(alarm))
    )
    .addr();
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        let mut form_as_actor = 0;
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        if form != 0 && e.vcall(form, 0x100, &[]).bool() {
            form_as_actor = cast_to_actor(e, form);
        }
        if !typed_call!(
            crate::audio::FAMILY,
            0x0083_3c20,
            crate::audio::radio::fn_00833c20(e, crate::word_as(item))
        )
        .into_ret()
        .bool()
        {
            let handler = e.global::<u32>(DATA_HANDLER);
            let radius = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(ALARM_RADIUS_SETTING))
            )
            .into_ret()
            .u32();
            let first_radius = (e.mem.i32(radius) as f32).to_bits();
            let first = e.vcall(actor, 0x1f4, &[]).u32();
            let radius = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(ALARM_RADIUS_SETTING))
            )
            .into_ret()
            .u32();
            let second_radius = (e.mem.i32(radius) as f32).to_bits();
            let second = e.vcall(actor, 0x1f4, &[]).u32();
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0046_f280,
                crate::forms::components::tes_data_handler_enum_references_close_to_point(
                    e,
                    crate::word_as(handler),
                    crate::word_as(cell),
                    crate::word_as(second),
                    crate::word_as(second_radius),
                    crate::word_as(first),
                    crate::word_as(first_radius),
                    crate::word_as(ALARM_SEARCH_CALLBACK),
                    crate::word_as(item)
                )
            );
        }
        if !attack {
            let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
                .into_ret()
                .i32();
            if level <= 2 || form_as_actor != 0 {
                attack = should_attack(e, actor, target);
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if attack {
        e.vcall(
            p,
            0x33c,
            &args![actor, target, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
    } else {
        e.vcall(p, 0x288, &args![actor, 3u32]);
    }
}

/// `Actor::GetShouldAttackActor(target, 0, &out, 0)` with `out` zeroed.
fn should_attack(e: &mut Engine, actor: u32, target: u32) -> bool {
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_06d0,
            crate::ai::actor_reactions::should_attack_actor(
                e,
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(0u32),
                crate::word_as(out.addr()),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
    })
}

// Typed from 0091e100
/// `MiddleHighProcess::SetCurrentWeapon` (Xbox PDB): `weapon` is the new
/// weapon `ItemChange` (+0x114), `group` the animation group word and
/// `force` makes it run even for the same weapon. A different weapon (or a
/// forced non-null one): the gun wobble (`ClearGunWobble`) is cleared for
/// the old weapon's group, for both player animations when the process's
/// animation (+0x1C0) is the player's first, else for the animation's
/// `005585e0` word or `group`; the old weapon change is deleted
/// (`ItemChange` deleting destructor); +0x114 and +0x130 are set,
/// [`middle_high_process_set_weapon_flags`] runs and the weapon form's
/// sounds are precached (`BSAudio::Precache_ov3`) through the four sound
/// getters `005215a0`, `00522440`, `00522470`, `005224c0`, using 0xB or
/// 0x10 mod effects to pick the variant; a new `QueuedFile` (0x28 bytes)
/// is stored at +0x11C and `TESObjectWEAP::QueueFiles(5, file, isPlayer)`
/// runs (or +0x11C is cleared without a form). +0x120 is cleared and, for
/// the player's process, `00524d30(0)` runs. Then, without animation or
/// `group`, +0x12C/+0x130 are cleared (and the global `011e0410` for the
/// player's process); else slot 0x18C gets the animation's data (for the
/// player's first animation also the second's). Finally slot 0x78C runs
/// with -1. Always true.
pub fn middle_high_process_set_current_weapon(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    weapon: u32,
    group: u32,
    force: u8,
) -> bool {
    let p = this.addr();
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard.addr()),
                crate::word_as(0x32u32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(0x10b1u32)
            )
        );
        if word(e, p, 0x114) != weapon || (weapon != 0 && force != 0) {
            let old = word(e, p, 0x114);
            if old != 0
                && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, old)) != 0
                && word(e, p, 0x1c0) != 0
            {
                clear_gun_wobbles(e, p, group);
            }
            let old = word(e, p, 0x114);
            if old != weapon && old != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_59e0,
                    crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                        e,
                        crate::word_as(old),
                        crate::word_as(1u32)
                    )
                );
            }
            e.mem.set_u32(p + 0x114, weapon);
            e.mem.set_u32(p + 0x130, 0);
            e.inline_helper().call(0x0091_e780, &args![this]);
            let weapon_now = word(e, p, 0x114);
            let form = if weapon_now != 0 {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon_now))
            } else {
                0
            };
            if form == 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x006f_74f0,
                    crate::cell_refs::queue::task_pointer_assign(
                        e,
                        crate::word_as(p + 0x11c),
                        crate::word_as(0u32)
                    )
                );
            } else {
                precache_weapon_sounds(e, p, form);
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0x28u32))
                )
                .into_ret()
                .u32();
                let file = if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::lockfree::FAMILY,
                        0x00c3_c590,
                        crate::lockfree::queued_files::construct(
                            e,
                            crate::word_as(block),
                            crate::word_as(5u32)
                        )
                    )
                    .into_ret()
                    .u32()
                };
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x006f_74f0,
                    crate::cell_refs::queue::task_pointer_assign(
                        e,
                        crate::word_as(p + 0x11c),
                        crate::word_as(file)
                    )
                );
                let player = e.global::<u32>(PLAYER);
                let is_player = player != 0
                    && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player)) == p;
                let queued = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, p + 0x11c));
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_5510,
                    crate::forms::inventory_updates::tes_object_weap_queue_files(
                        e,
                        crate::word_as(form),
                        crate::word_as(5u32),
                        crate::word_as(queued),
                        crate::word_as(u32::from(is_player))
                    )
                );
            }
            typed_call!(
                crate::ai::FAMILY,
                0x0092_c8b0,
                crate::ai::methods::middlehighprocess_update_cell_release(
                    e,
                    crate::word_as(p + 0x120),
                    crate::word_as(0u32)
                )
            );
            let player = e.global::<u32>(PLAYER);
            if player != 0
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player)) == p
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4d30,
                    crate::forms::fields::tesobjectweap_write_u8_at_1f8(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        let animation = word(e, p, 0x1c0);
        if animation == 0 || group == 0 {
            e.mem.set_u32(p + 0x12c, 0);
            e.mem.set_u32(p + 0x130, 0);
            let player = e.global::<u32>(PLAYER);
            if player != 0
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player)) == p
            {
                e.mem.set_u32(PLAYER_WEAPON_BONE_POINTER, 0);
            }
        } else {
            let word_of_animation = typed_call!(
                crate::scene::FAMILY,
                0x0055_85e0,
                crate::scene::frame::held_at_8(e, crate::word_as(animation))
            )
            .into_ret()
            .u32();
            if word_of_animation == 0 {
                e.vcall(p, 0x18c, &args![0u32, group]);
            } else {
                let word_of_animation = typed_call!(
                    crate::scene::FAMILY,
                    0x0055_85e0,
                    crate::scene::frame::held_at_8(e, crate::word_as(animation))
                )
                .into_ret()
                .u32();
                let data = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6940,
                    crate::animation::helpers::manager_of(e, crate::word_as(animation))
                )
                .into_ret()
                .u32();
                e.vcall(p, 0x18c, &args![data, word_of_animation]);
            }
            let player = e.global::<u32>(PLAYER);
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
            if word(e, p, 0x1c0) == first {
                let player = e.global::<u32>(PLAYER);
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
                let word_of_second = typed_call!(
                    crate::scene::FAMILY,
                    0x0055_85e0,
                    crate::scene::frame::held_at_8(e, crate::word_as(second))
                )
                .into_ret()
                .u32();
                let player = e.global::<u32>(PLAYER);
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
                let data = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6940,
                    crate::animation::helpers::manager_of(e, crate::word_as(second))
                )
                .into_ret()
                .u32();
                e.vcall(p, 0x18c, &args![data, word_of_second]);
            }
        }
        e.vcall(p, 0x78c, &args![0xffff_ffffu32]);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard.addr()))
        );
        true
    })
}

/// `ClearGunWobble(table[OBJECT_GROUP_INDEX(form)], animation)` for the
/// weapon's group: both player animations when the process's animation is
/// the player's first, else one for the `005585e0` word of the animation
/// or `group`.
fn clear_gun_wobbles(e: &mut Engine, p: u32, group: u32) {
    let player = e.global::<u32>(PLAYER);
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
    if word(e, p, 0x1c0) == first {
        for which in [1u32, 0u32] {
            let player = e.global::<u32>(PLAYER);
            let animation = typed_call!(
                crate::ai::FAMILY,
                0x0095_0bb0,
                crate::ai::actor_update::player_3d(
                    e,
                    crate::word_as(player),
                    crate::word_as(which)
                )
            )
            .into_ret()
            .u32();
            clear_gun_wobble_for_weapon(e, p, animation);
        }
    } else {
        let animation = word(e, p, 0x1c0);
        let from_animation = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(animation))
        )
        .into_ret()
        .u32();
        if from_animation != 0 {
            let animation = word(e, p, 0x1c0);
            let from_animation = typed_call!(
                crate::scene::FAMILY,
                0x0055_85e0,
                crate::scene::frame::held_at_8(e, crate::word_as(animation))
            )
            .into_ret()
            .u32();
            clear_gun_wobble_for_weapon(e, p, from_animation);
        } else {
            clear_gun_wobble_for_weapon(e, p, group);
        }
    }
}

/// `ClearGunWobble(table[OBJECT_GROUP_INDEX(weapon form)], argument)`.
fn clear_gun_wobble_for_weapon(e: &mut Engine, p: u32, argument: u32) {
    let weapon = word(e, p, 0x114);
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
    let index = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    let entry = e
        .mem
        .u32(OBJECT_GROUP_TABLE.wrapping_add(index.wrapping_mul(4)));
    typed_call!(
        crate::ai::FAMILY,
        0x008d_6a80,
        crate::ai::actor_state::clear_gun_wobble(
            e,
            crate::word_as(entry),
            crate::word_as(argument)
        )
    );
}

/// 1 when the weapon change (+0x114) has mod effect 0xB or 0x10 active.
fn weapon_mod_effect_flag(e: &mut Engine, p: u32) -> u32 {
    let weapon = word(e, p, 0x114);
    if e.call(ITEM_CHANGE_MOD_EFFECT_ACTIVE, &args![weapon, 0xbu32])
        .bool()
    {
        return 1;
    }
    let weapon = word(e, p, 0x114);
    u32::from(
        e.call(ITEM_CHANGE_MOD_EFFECT_ACTIVE, &args![weapon, 0x10u32])
            .bool(),
    )
}

/// `BSAudio::Precache_ov3` on the singleton (`BSAudio::QInstance`) with
/// `(map(sound), kind, fallback)` where `map` is `00511840`.
fn precache_sound(e: &mut Engine, fallback: u32, kind: u32, sound: u32) {
    let mapped = typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
    )
    .into_ret()
    .u32();
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    e.call(AUDIO_PRECACHE, &args![audio, mapped, kind, fallback]);
}

/// The sound precaching of [`middle_high_process_set_current_weapon`]:
/// the getters `005215a0` and `00522440` (kind 0x102) and `00522470` (kind
/// 0x101) take the mod-effect flag, `005224c0` none.
fn precache_weapon_sounds(e: &mut Engine, p: u32, form: u32) {
    for (getter, kind) in [
        (WEAPON_FORM_005215A0, 0x102u32),
        (WEAPON_FORM_00522440, 0x102),
        (WEAPON_FORM_00522470, 0x101),
    ] {
        let flag = weapon_mod_effect_flag(e, p);
        if e.call(getter, &args![form, flag]).u32() != 0 {
            let flag = weapon_mod_effect_flag(e, p);
            let fallback = e.call(getter, &args![form, 0u32]).u32();
            let sound = e.call(getter, &args![form, flag]).u32();
            precache_sound(e, fallback, kind, sound);
        }
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_24c0,
        crate::forms::unplaced_a_005::weapons::word_at_22c(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
        != 0
    {
        let fallback = typed_call!(
            crate::forms::FAMILY,
            0x0052_24c0,
            crate::forms::unplaced_a_005::weapons::word_at_22c(e, crate::word_as(form))
        )
        .into_ret()
        .u32();
        let sound = typed_call!(
            crate::forms::FAMILY,
            0x0052_24c0,
            crate::forms::unplaced_a_005::weapons::word_at_22c(e, crate::word_as(form))
        )
        .into_ret()
        .u32();
        precache_sound(e, fallback, 0x102, sound);
    }
}

/// The tail shared by the acquire paths of
/// [`middle_high_process_process_acquire`]: slot 0x294 (done in the
/// caller), then with the run-once package (slot 0x20C) the procedure
/// advances by 2 when the package's `009611e0` word is 0x1A, else by 1;
/// otherwise the package's slot 0x13C with `(actor, 0, -1.0, 0)` decides:
/// if it fails and the package type (`0041ca90`) is not 2 the index is
/// reset (slot 0x284 with 0), else the advance is as above.
fn acquire_advance(e: &mut Engine, p: u32, actor: u32, package: u32) {
    if e.vcall(p, 0x20c, &[]).u32() == 0 {
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
        let reached = e
            .vcall(package, 0x13c, &args![actor, 0u32, minus_one, 0u32])
            .bool();
        if !reached
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                != 2
        {
            e.vcall(p, 0x284, &args![0u32]);
            return;
        }
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
    )
    .into_ret()
    .u32()
        == 0x1a
    {
        e.vcall(p, 0x288, &args![actor, 2u32]);
    } else {
        e.vcall(p, 0x288, &args![actor, 1u32]);
    }
}

// Typed from 0091f130
/// `MiddleHighProcess::ProcessAcquire` (Xbox PDB): with a running package
/// (slot 0x27C; nothing without one), whose target count is
/// `TESPackage::GetInitialTargetCount` (1 without a `00671d10` word):
/// - package type 0 with a target word whose object type
///   (`00680080`) is 0x13 or 0x14: slot 0x7C8 with `(actor, 1)`; with the
///   index (slot 0x280) at least 2, the next entry of the list +0x5C
///   (`LIST_REMOVE` into +0x64) becomes the target (slot 0x12C with its
///   first word) and the index moves by -1 (slot 0x288), while an empty
///   list advances by 1 and the actor's base form gets its default worn
///   items (creature or NPC, chosen by the actor's slot 0x218);
/// - else slot 0x80C `(actor, count)`: when true, slot 0x294 and
///   [`acquire_advance`]; when false the target (+0x40) is refreshed
///   (slot 0x8C) if missing or flagged (0x20, 0x800) and, by the target's
///   slot 0x100 and the +0x64 entry (type at +0x18: 3 slot 0x834, 4 slot
///   0x838, else 0x830 or 0x7C8), the actor is made to go for it;
///   afterwards, for an actor in process type 1 at desired level 1 whose
///   slot 0x80C now answers true, slot 0x294 and [`acquire_advance`] again.
pub fn middle_high_process_process_acquire(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let package = e.vcall(p, 0x27c, &[]).u32();
    if package == 0 {
        return;
    }
    let mut count = 1;
    if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0 {
        count = typed_call!(
            crate::forms::FAMILY,
            0x0067_2930,
            crate::forms::package::initial_target_count(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
    }
    let target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    )
    .into_ret()
    .u32()
        == 0
        && target != 0
        && (typed_call!(
            crate::forms::FAMILY,
            0x0068_0080,
            crate::forms::package_target::targ_object_type(e, crate::word_as(target))
        )
        .into_ret()
        .u32()
            == 0x13
            || typed_call!(
                crate::forms::FAMILY,
                0x0068_0080,
                crate::forms::package_target::targ_object_type(e, crate::word_as(target))
            )
            .into_ret()
            .u32()
                == 0x14)
    {
        e.vcall(p, 0x7c8, &args![actor, 1u32]);
        if (e.vcall(p, 0x280, &[]).u32() as i32) < 2 {
            return;
        }
        if !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, p + 0x5c)
        ) {
            e.vcall(p, 0x288, &args![actor, 0xffff_ffffu32]);
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x5c));
            let first = e.mem.u32(slot);
            e.mem.set_u32(p + 0x64, first);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(p + 0x5c),
                    crate::word_as(p + 0x64)
                )
            );
            let entry = word(e, p, 0x64);
            let entry_target = e.mem.u32(entry);
            e.vcall(p, 0x12c, &args![entry_target]);
            return;
        }
        e.vcall(p, 0x288, &args![actor, 1u32]);
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        if !e.vcall(actor, 0x218, &[]).bool() {
            let creature = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(base),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_BOUND_OBJECT),
                    crate::word_as(TYPE_TES_CREATURE),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if creature != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_9e00,
                    crate::forms::creature::init_default_worn(
                        e,
                        crate::word_as(creature),
                        crate::word_as(actor),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(1u32)
                    )
                );
            }
        } else {
            let npc = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(base),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_BOUND_OBJECT),
                    crate::word_as(TYPE_TES_NPC),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if npc != 0 {
                e.call(
                    NPC_INIT_DEFAULT_WORN,
                    &args![npc, actor, 1u32, 1u32, 0u32, 1u32],
                );
            }
        }
        return;
    }
    if e.vcall(p, 0x80c, &args![actor, count]).bool() {
        e.vcall(p, 0x294, &args![actor]);
        acquire_advance(e, p, actor, package);
        return;
    }
    let refresh = word(e, p, 0x40) == 0 || {
        let current = word(e, p, 0x40);
        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, current)) || {
            let current = word(e, p, 0x40);
            typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, current))
        }
    };
    if refresh {
        e.vcall(p, 0x8c, &args![actor]);
    }
    if word(e, p, 0x40) == 0 {
        e.vcall(p, 0x288, &args![actor, 1u32]);
        return;
    }
    let current = word(e, p, 0x40);
    if e.vcall(current, 0x100, &[]).bool() {
        let entry = word(e, p, 0x64);
        if entry != 0 {
            if e.mem.u32(entry + 0x18) == 4 {
                e.vcall(p, 0x838, &args![actor]);
            } else {
                e.vcall(p, 0x830, &args![actor]);
            }
        }
    } else {
        let entry = word(e, p, 0x64);
        if entry == 0 {
            if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0 {
                let target_word =
                    typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                let reference = typed_call!(
                    crate::forms::FAMILY,
                    0x0068_0020,
                    crate::forms::package_target::targ_reference(e, crate::word_as(target_word))
                )
                .into_ret()
                .u32();
                if reference == word(e, p, 0x40) {
                    e.vcall(p, 0x7c8, &args![actor, 1u32]);
                    acquire_after_go(e, p, actor, package, count);
                    return;
                }
            }
            e.vcall(p, 0x288, &args![actor, 1u32]);
            return;
        }
        if e.mem.u32(entry + 0x18) == 3 {
            e.vcall(p, 0x834, &args![actor]);
        } else {
            e.vcall(p, 0x7c8, &args![actor, 0u32]);
        }
    }
    acquire_after_go(e, p, actor, package, count);
}

/// The end of [`middle_high_process_process_acquire`]: an actor in process
/// type 1 at desired level 1 whose slot 0x80C `(actor, count)` answers
/// true gets slot 0x294 and [`acquire_advance`].
fn acquire_after_go(e: &mut Engine, p: u32, actor: u32, package: u32, count: u32) {
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        != 1
    {
        return;
    }
    if e.call(GET_DESIRED_PROCESS_LEVEL, &args![actor]).u32() != 1 {
        return;
    }
    if !e.vcall(p, 0x80c, &args![actor, count]).bool() {
        return;
    }
    e.vcall(p, 0x294, &args![actor]);
    acquire_advance(e, p, actor, package);
}

// Typed from 0091f6c0
/// `MiddleHighProcess::ProcessBuyObject` (Xbox PDB): after slot 0x27C
/// (its result is not used) the target (+0x40) is refreshed through slot
/// 0x8C when missing; a missing or flagged (0x20, 0x800) target advances
/// the procedure (slot 0x288 with `(actor, 1)`). Without an entry (+0x64)
/// nothing more happens. When the entry's reference has the entry's base
/// form at +4 the target becomes that reference (slot 0x12C). Otherwise
/// the target is close when it has a linked door and the distance from
/// the actor to the door position is at most the double at `0102e430`
/// (128.0), or, without a door, when the package's slot 0x144 `(actor,
/// 0)` answers true. When not close (and `00915ef0` answers 0) the actor
/// paths to the target or its door (slot 0x824 as in
/// [`setup_path_to`]; nothing more when that fails) and, while pathing is
/// not complete, the calls of the elapsed-hours value stored in a local
/// nothing reads follow. When close, a pathing actor ends the move (slot
/// 0x294) and, unless `00915ef0` answers nonzero, the trade is made: the
/// entry's reference is activated (`TESObjectREFR::Activate(actor, 0,
/// item, 1)`; for a reference whose slot 0x100 answers true, the target's
/// slot 0x17C gives the item to the actor instead), the seller (the
/// owner cast to an actor, through `ProcessLists::GetActorRefInHigh`, or
/// the target) is paid `count * value` (`Actor::PayGoldToActor`) and
/// `Script::SetActionFlag(seller, entry +0x14, 0x4000)` runs. Then the
/// entry is deleted (`007b3fa0(1)`), the target cleared (slot 0x12C with
/// 0) and +0x64 zeroed.
pub fn middle_high_process_process_buy_object(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    e.vcall(p, 0x27c, &[]);
    if word(e, p, 0x40) == 0 {
        e.vcall(p, 0x8c, &args![actor]);
    }
    let refresh_failed = word(e, p, 0x40) == 0 || {
        let target = word(e, p, 0x40);
        typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target)) || {
            let target = word(e, p, 0x40);
            typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, target))
        }
    };
    if refresh_failed {
        e.vcall(p, 0x288, &args![actor, 1u32]);
        return;
    }
    let entry = word(e, p, 0x64);
    if entry == 0 {
        return;
    }
    let entry_reference = e.mem.u32(entry);
    let base = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, entry_reference)
    );
    if e.mem.u32(entry + 4) == base {
        let entry = word(e, p, 0x64);
        let reference = e.mem.u32(entry);
        e.vcall(p, 0x12c, &args![reference]);
        return;
    }
    let target = word(e, p, 0x40);
    let door = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(target)
        )
    )
    .into_ret()
    .u32();
    let close = if door != 0 {
        let at = e.vcall(actor, 0x1f4, &[]).u32();
        let length = e.with_stack(12, |e, offset| {
            let target = word(e, p, 0x40);
            let door_point = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8fa0,
                crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                    e,
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(door_point),
                    crate::word_as(offset),
                    crate::word_as(at)
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(offset))
            )
            .into_ret()
            .f64()
        });
        // The exe branches away on `length > limit` and on unordered.
        length <= e.global::<f64>(ACTIVATE_DOOR_DISTANCE)
    } else {
        let package = e.vcall(p, 0x22c, &[]).u32();
        e.vcall(package, 0x144, &args![actor, 0u32]).bool()
    };
    if close
        || typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            != 0
    {
        if !typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            e.vcall(p, 0x294, &args![actor]);
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0091_5ef0,
            crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            make_purchase(e, p, actor);
        }
        let entry = word(e, p, 0x64);
        if entry != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(
                    e,
                    crate::word_as(entry),
                    crate::word_as(1u32)
                )
            );
        }
        e.vcall(p, 0x12c, &args![0u32]);
        e.mem.set_u32(p + 0x64, 0);
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_3bb0,
        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        let target = word(e, p, 0x40);
        let started = if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(target)
            )
        )
        .into_ret()
        .u32()
            == 0
        {
            setup_path_to(e, p, actor, |e| {
                let target = word(e, p, 0x40);
                e.vcall(target, 0x1f4, &[]).u32()
            })
        } else {
            setup_path_to(e, p, actor, |e| {
                let target = word(e, p, 0x40);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8fa0,
                    crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                        e,
                        crate::word_as(target)
                    )
                )
                .into_ret()
                .u32()
            })
        };
        if !started {
            return;
        }
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bb0,
        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        unused_hours_calls(e, p);
    }
}

/// The exchange of [`middle_high_process_process_buy_object`]: activates
/// the entry's reference (or hands the item over through the target's slot
/// 0x17C), pays the seller `count * value` and sets action flag 0x4000.
fn make_purchase(e: &mut Engine, p: u32, actor: u32) {
    let mut seller = 0;
    let entry = word(e, p, 0x64);
    let reference = e.mem.u32(entry);
    if !e.vcall(reference, 0x100, &[]).bool() {
        let owner = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        let owner_actor = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(owner),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_NPC),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if owner_actor != 0 {
            seller = typed_call!(
                crate::ai::FAMILY,
                0x0097_0a20,
                crate::ai::process_lists::get_actor_ref_in_high(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(owner_actor),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
        }
        let entry = word(e, p, 0x64);
        let reference = e.mem.u32(entry);
        let item = e.mem.u32(entry + 4);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3170,
            crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                e,
                crate::word_as(reference),
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(item),
                crate::word_as(1u32)
            )
        );
    } else {
        seller = word(e, p, 0x40);
        let entry = word(e, p, 0x64);
        let item = e.mem.u32(entry + 4);
        e.vcall(
            seller,
            0x17c,
            &args![item, 0u32, 1u32, 0u32, 0u32, actor, 0u32, 0u32, 1u32, 0u32],
        );
    }
    if seller != 0 {
        let entry = word(e, p, 0x64);
        let item = e.mem.u32(entry + 4);
        let value = typed_call!(
            crate::forms::FAMILY,
            0x0048_e8a0,
            crate::forms::inventory_updates::tes_value_form_get_form_value(e, crate::word_as(item))
        )
        .into_ret()
        .i32();
        let entry = word(e, p, 0x64);
        let count = e.mem.i32(entry + 0xc);
        typed_call!(
            crate::ai::FAMILY,
            0x0089_24e0,
            crate::ai::actor_p3::actor_pay_gold_to_actor(
                e,
                crate::word_as(actor),
                crate::word_as(actor),
                crate::word_as(count.wrapping_mul(value) as u32)
            )
        );
    }
    let entry = word(e, p, 0x64);
    let flag_source = e.mem.u32(entry + 0x14);
    {
        // JIP LN NVSE's MarkScriptEvent reads this call's caller's first stack word.
        let _caller = e.mark_caller_word(engine_core::extend::Hook::MarkScriptEvent, actor);
        e.call(
            SCRIPT_SET_ACTION_FLAG,
            &args![seller, flag_source, 0x4000u32],
        );
    }
}

// Typed from 0091fee0
/// `MiddleHighProcess::KnockExplosion` (Xbox PDB): `actor` is hit by an
/// explosion at the point `(x, y, z)` with `strength`. When `008c7aa0`
/// answers true the request goes to the task queue
/// (`TaskQueueInterface::QueueActorKnockExplosion` on `004537b0`'s
/// object). Otherwise, for an actor that `Actor::CanKnockDown`: slot
/// 0x6C4 runs, then, with the actor's slot 0x38C false, the character
/// controller (`MobileObject::GetCharController`) takes a velocity
/// modifier: its position minus the point (z cleared), normalised
/// (`004a0c10`), scaled (`00439180`) by `strength / s(011d1884) *
/// s(011d16bc)` and `strength / s(011d1884) * s(011d15bc)`
/// (`SetVelocityModifier`). With slot 0x38C true: the actor leaves its
/// furniture (slot 0x214 nonzero: `GetOutofFurnitureQuick`), +0x13C is set
/// to 2, slot 0x28 runs, the world holder is the player's second
/// animation word (`00950bb0(0)`) or the actor's (`0043fcd0`), a ragdoll
/// controller (+0xAC) switches its feedback off and its animation off, the
/// havok weapon is set, the motion is set (`bhkWorld::SetMotion(holder, 1,
/// 1, 0, 1)`) and the explosion impulse is added
/// (`TESHavokUtilities::AddExplosionImpulse(holder, point, strength, 0)`).
pub fn middle_high_process_knock_explosion(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    x: u32,
    y: u32,
    z: u32,
    strength: f32,
) {
    let p = this.addr();
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) {
        let interface = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b090,
            crate::task_queue::interface::task_queue_interface_queue_actor_knock_explosion(
                e,
                crate::word_as(interface),
                crate::word_as(actor),
                crate::word_as(x_word(x)),
                crate::word_as(x_word(y)),
                crate::word_as(x_word(z)),
                crate::word_as(x_word(strength.to_bits()))
            )
        );
        return;
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x0088_45a0,
        crate::ai::actor_frame::can_knock_down(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    e.vcall(p, 0x6c4, &[]);
    if !e.vcall(actor, 0x38c, &[]).bool() {
        knock_by_velocity(e, actor, [x, y, z], strength);
        return;
    }
    if e.vcall(actor, 0x214, &[]).u32() != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0088_d640,
            crate::ai::actor_p2_equip::get_out_of_furniture_quick(e, crate::word_as(actor))
        );
    }
    e.mem.set_u8(p + 0x13c, 2);
    e.vcall(p, 0x28, &[]);
    let holder = if actor == e.global::<u32>(PLAYER) {
        let player = e.global::<u32>(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(0u32))
        )
        .into_ret()
        .u32()
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr()
    };
    let ragdoll = word(e, actor, 0xac);
    if ragdoll != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_ba10,
            crate::havok::operations::bhk_ragdoll_controller_enable_ragdoll_feedback(
                e,
                crate::word_as(ragdoll),
                crate::word_as(0u32)
            )
        );
        let ragdoll = word(e, actor, 0xac);
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_c150,
            crate::havok::ragdoll_motion::disable_ragdoll_anim(
                e,
                crate::word_as(ragdoll),
                crate::word_as(1u32)
            )
        );
    }
    e.with_stack(4, |e, out| {
        let owner = typed_call!(crate::ai::FAMILY, 0x0093_1ed0, crate::ai::movement::controller_word(e, crate::word_as(actor), crate::word_as(out.addr()))).into_ret().u32();
        let converted = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(owner))).into_ret().u32();
        let controller = word(e, actor, 0xb0);
        typed_call!(crate::havok::FAMILY, 0x00ca_2ad0, crate::havok::triangle_and_weapon_shapes::support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state::without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(e, crate::word_as(controller), crate::word_as(holder), crate::word_as(converted)));
    });
    typed_call!(
        crate::ai::FAMILY,
        0x008a_5eb0,
        crate::ai::actor_alert::set_havok_weapon(e, crate::word_as(actor))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a350,
        crate::havok::display_streams::bhk_world_set_motion(
            e,
            crate::word_as(holder),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    e.with_stack(16, |e, local| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(local.addr()),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(holder), crate::word_as(local.addr()))
        );
    });
    e.with_stack(16, |e, impulse| {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, impulse.addr())
        );
        e.with_stack(12, |e, point| {
            e.mem.set_u32(point.addr(), x);
            e.mem.set_u32(point.addr() + 4, y);
            e.mem.set_u32(point.addr() + 8, z);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(
                    e,
                    crate::word_as(impulse.addr()),
                    crate::word_as(point.addr())
                )
            );
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_b660,
                crate::env::collision::explosion(
                    e,
                    crate::word_as(holder),
                    crate::word_as(impulse.addr()),
                    crate::word_as(x_word(strength.to_bits())),
                    crate::word_as(0u32)
                )
            );
        });
    });
}

/// The word an `FLD` / `FSTP` copy of a float leaves.
fn x_word(bits: u32) -> u32 {
    x87_quiet_bits(bits)
}

/// The velocity branch of [`middle_high_process_knock_explosion`]: the
/// controller's position minus the point, z set to 0, normalised and
/// scaled twice by `strength / s(011d1884) * s(...)`.
fn knock_by_velocity(e: &mut Engine, actor: u32, point: [u32; 3], strength: f32) {
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    e.with_stack(36, |e, locals| {
        let position = locals.addr();
        let offset = locals.addr() + 12;
        let point_address = locals.addr() + 24;
        for (index, word_value) in point.iter().enumerate() {
            e.mem.set_u32(point_address + 4 * index as u32, *word_value);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        typed_call!(
            crate::magic::FAMILY,
            0x0081_2b00,
            crate::magic::magic_bolt_projectile::bhk_character_controller_get_position(
                e,
                crate::word_as(controller),
                crate::word_as(position)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(position),
                crate::word_as(offset),
                crate::word_as(point_address)
            )
        );
        e.mem.set_f32(offset + 8, 0.0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(offset))
        );
        let first = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(KNOCK_FIRST_SETTING))
        )
        .into_ret()
        .u32();
        let divisor = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(KNOCK_DIVISOR_SETTING))
        )
        .into_ret()
        .u32();
        let first_scale = scaled_strength(e, strength, divisor, first);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(
                e,
                crate::word_as(offset),
                crate::word_as(x87_quiet(first_scale).to_bits())
            )
        );
        let second = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(KNOCK_SECOND_SETTING))
        )
        .into_ret()
        .u32();
        let divisor = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(KNOCK_DIVISOR_SETTING))
        )
        .into_ret()
        .u32();
        let second_scale = scaled_strength(e, strength, divisor, second);
        e.call(
            CONTROLLER_SET_VELOCITY_MODIFIER,
            &args![controller, offset, x87_quiet(second_scale).to_bits()],
        );
    });
}

/// `(strength / *divisor) * *factor` in extended precision, stored as a
/// `float`.
fn scaled_strength(e: &mut Engine, strength: f32, divisor: u32, factor: u32) -> f32 {
    ((x87_step(f64::from(strength)) / f64::from(e.mem.f32(divisor))) * f64::from(e.mem.f32(factor)))
        .single()
}

// Typed from 00920150
/// `MiddleHighProcess::UpdateKnockState` (Xbox PDB): the knock state byte
/// (+0x13C) of `actor`'s process, per frame. Without an animation (slot
/// 0x1E4) or with the player's second animation nothing happens; an actor
/// that cannot be knocked down (`Actor::CanKnockDown`) gets the state 0.
/// A negative fatigue (`Actor::GetFatigue`, when `008aced0(0x40000000)`
/// answers true), slot 0x234 or `004f8960 == 6` starts a knock (state 0):
/// the actor leaves its furniture (slot 0x214 other than 0 and 5:
/// `GetOutofFurnitureQuick`), `MagicCaster::InterruptCast` runs on +0x88,
/// slot 0x6C4 of the process and slot 0x48 of the actor with 4; with slot
/// 0x234 true the state becomes 3 (ragdoll synchronised and its animation
/// off, havok motion set, rigid body fixed, group 0x14 of the animation
/// cleared with 0.0, `00496280`, end of move), else a follower bark (when
/// `00566950` answers true), state 4 and a knock-down impulse from the
/// frame time times the double at `0101e2c0` (50.0). Then by state: 1 gets
/// up when the hours since `007df1f0` pass the time-scale thresholds
/// (`0.00066`, `0.0015` times `Calendar::GetTimeScale`), the fatigue is not
/// negative and slot 0x234 is false, queueing the idle of
/// `TESIdleManager::GetIdleToPlay` (state 5, or a logged message and slot
/// 0x420 when there is none); 2 and 4 wait until the blend value is
/// 0 or below and then stop dialogue, lower the player's iron sights and
/// return to state 3 or 1; 3 plays the get-up idle likewise; 5 waits for
/// the idle to load and finishes the ragdoll (state 6); 6 waits for the
/// idle to finish playing and releases the weapon nodes.
pub fn middle_high_process_update_knock_state(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if animation == 0 {
        return;
    }
    if actor == e.global::<u32>(PLAYER) {
        let player = e.global::<u32>(PLAYER);
        if animation
            == typed_call!(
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
        {
            return;
        }
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x0088_45a0,
        crate::ai::actor_frame::can_knock_down(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        e.mem.set_u8(p + 0x13c, 0);
        return;
    }
    let mut low_fatigue = false;
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_ced0,
        crate::ai::actor_update::process_flag(e, crate::word_as(p), crate::word_as(0x4000_0000u32))
    )
    .into_ret()
    .bool()
    {
        low_fatigue = actor_fatigue(e, actor) < e.global::<f64>(ZERO_DOUBLE);
    }
    let knock_now = low_fatigue
        || e.vcall(actor, 0x234, &[]).bool()
        || typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(actor))
        )
        .into_ret()
        .u32()
            == 6;
    if knock_now && e.mem.u8(p + 0x13c) as i8 == 0 {
        start_knock(e, p, actor, animation);
    }
    match e.mem.u8(p + 0x13c) as i8 {
        1 => knock_state_get_up_wait(e, p, actor, animation),
        2 | 4 => knock_state_recover(e, p, actor, animation),
        3 => knock_state_play_get_up(e, p, actor, animation),
        5 => knock_state_idle_loading(e, p, actor, animation),
        6 => knock_state_idle_playing(e, p, actor, animation),
        _ => {}
    }
}

/// `Actor::GetFatigue` as the `double` it leaves in ST0.
fn actor_fatigue(e: &mut Engine, actor: u32) -> f64 {
    typed_call!(
        crate::ai::FAMILY,
        0x0089_3500,
        crate::ai::actor_update::fatigue(e, crate::word_as(actor))
    )
    .into_ret()
    .f64()
}

/// The start of a knock in [`middle_high_process_update_knock_state`].
fn start_knock(e: &mut Engine, p: u32, actor: u32, animation: u32) {
    if e.vcall(actor, 0x214, &[]).u32() != 0 && e.vcall(actor, 0x214, &[]).u32() != 5 {
        typed_call!(
            crate::ai::FAMILY,
            0x0088_d640,
            crate::ai::actor_p2_equip::get_out_of_furniture_quick(e, crate::word_as(actor))
        );
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0081_5b00,
        crate::magic::magic_caster::magic_caster_interrupt_cast(e, crate::word_as(actor + 0x88))
    );
    e.vcall(p, 0x6c4, &[]);
    e.vcall(actor, 0x48, &args![4u32]);
    if e.vcall(actor, 0x234, &[]).bool() {
        e.mem.set_u8(p + 0x13c, 3);
        let ragdoll = word(e, actor, 0xac);
        if ragdoll != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c7_ba10,
                crate::havok::operations::bhk_ragdoll_controller_enable_ragdoll_feedback(
                    e,
                    crate::word_as(ragdoll),
                    crate::word_as(0u32)
                )
            );
            let ragdoll = word(e, actor, 0xac);
            typed_call!(
                crate::havok::FAMILY,
                0x00c7_d810,
                crate::havok::entity_simulation::bhk_ragdoll_controller_sync_ragdoll_to_3d(
                    e,
                    crate::word_as(ragdoll)
                )
            );
            let ragdoll = word(e, actor, 0xac);
            typed_call!(
                crate::havok::FAMILY,
                0x00c7_c150,
                crate::havok::ragdoll_motion::disable_ragdoll_anim(
                    e,
                    crate::word_as(ragdoll),
                    crate::word_as(0u32)
                )
            );
        }
        let holder = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(holder),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        let holder = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_f210,
            crate::havok::ragdoll_motion::set_fixed(
                e,
                crate::word_as(holder),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_6080,
            crate::animation::anim_object::clear_group(
                e,
                crate::word_as(animation),
                crate::word_as(0x14u32),
                crate::word_as(0.0f32.to_bits())
            )
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_6280,
            crate::animation::anim_object::reset_accum_root(e, crate::word_as(animation))
        );
        e.vcall(p, 0x294, &args![actor]);
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0056_6950,
        crate::ai::movement::force_next_update(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x008d_5cb0,
            crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                e,
                crate::word_as(actor),
                crate::word_as(0u32)
            )
        );
    }
    e.mem.set_u8(p + 0x13c, 4);
    e.with_stack(40, |e, locals| {
        let impulse = locals.addr();
        let scratch_a = locals.addr() + 12;
        let scratch_b = locals.addr() + 28;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, impulse));
        typed_call!(
            crate::animation::FAMILY,
            0x0049_4390,
            crate::animation::anim_object::movement(
                e,
                crate::word_as(animation),
                crate::word_as(impulse),
                crate::word_as(actor),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let frame = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
        )
        .into_ret()
        .f64();
        let scale = (frame * e.global::<f64>(KNOCK_IMPULSE_SCALE)) as f32;
        let scale = x87_quiet(scale).to_bits();
        let converted = typed_call!(
            crate::pathing::FAMILY,
            0x004a_0bd0,
            crate::pathing::point::negated(e, crate::word_as(impulse), crate::word_as(scratch_a))
        )
        .addr();
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(
                e,
                crate::word_as(converted),
                crate::word_as(scratch_b),
                crate::word_as(scale)
            )
        )
        .addr();
        for offset in [0u32, 4, 8] {
            let value = word(e, scaled, offset);
            e.mem.set_u32(impulse + offset, value);
        }
        let ragdoll = word(e, actor, 0xac);
        if ragdoll != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c7_ba10,
                crate::havok::operations::bhk_ragdoll_controller_enable_ragdoll_feedback(
                    e,
                    crate::word_as(ragdoll),
                    crate::word_as(0u32)
                )
            );
            let ragdoll = word(e, actor, 0xac);
            typed_call!(
                crate::havok::FAMILY,
                0x00c7_c150,
                crate::havok::ragdoll_motion::disable_ragdoll_anim(
                    e,
                    crate::word_as(ragdoll),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008a_5eb0,
            crate::ai::actor_alert::set_havok_weapon(e, crate::word_as(actor))
        );
        let holder = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_b670,
            crate::havok::blend_controller::bhk_blend_controller_do_knock_down(
                e,
                crate::word_as(holder),
                crate::word_as(impulse),
                crate::word_as(0u32),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(1u32)
            )
        );
        let holder = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_f210,
            crate::havok::ragdoll_motion::set_fixed(
                e,
                crate::word_as(holder),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
    });
}

/// State 1 of [`middle_high_process_update_knock_state`]: the hours
/// between `007df1f0` and the calendar hour (wrapped by 23 as the code
/// does) are compared with the time-scale thresholds; past both (or the
/// first and close to the ground, `Actor::IsCloseToGround(16.0)`) with a
/// non-negative fatigue and slot 0x234 false the actor gets up.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-faithful negated float compares, as the exe's flag tests
fn knock_state_get_up_wait(e: &mut Engine, p: u32, actor: u32, animation: u32) {
    let before = typed_call!(
        crate::process::FAMILY,
        0x007d_f1f0,
        crate::process::levels::hour_last_processed(e, crate::word_as(p))
    )
    .into_ret()
    .f64() as f32;
    let hour = typed_call!(
        crate::save::FAMILY,
        0x0086_7da0,
        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
    )
    .into_ret()
    .f64() as f32;
    let elapsed = if !(before > hour) {
        (f64::from(hour) - f64::from(before)) as f32
    } else {
        ((x87_step(f64::from(before)) + e.global::<f64>(HOURS_WRAP)) - f64::from(hour)).single()
    };
    let scale = typed_call!(
        crate::save::FAMILY,
        0x0086_7950,
        crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR))
    )
    .into_ret()
    .f64();
    let first_threshold = (x87_step(scale) * e.global::<f64>(KNOCK_HOURS_FIRST)).value();
    let past_first = f64::from(elapsed) > first_threshold;
    let scale = typed_call!(
        crate::save::FAMILY,
        0x0086_7950,
        crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR))
    )
    .into_ret()
    .f64();
    let second_threshold = (x87_step(scale) * e.global::<f64>(KNOCK_HOURS_SECOND)).value();
    let past_second = f64::from(elapsed) > second_threshold;
    let fatigue = actor_fatigue(e, actor);
    if !(fatigue >= e.global::<f64>(ZERO_DOUBLE)) {
        return;
    }
    if e.vcall(actor, 0x234, &[]).bool() || !past_first {
        return;
    }
    if !past_second {
        let sixteen = x87_quiet_bits(e.global::<u32>(KNOCK_CLOSE_TO_GROUND));
        if !typed_call!(
            crate::ai::FAMILY,
            0x008a_8300,
            crate::ai::actor_ammo::is_close_to_ground(
                e,
                crate::word_as(actor),
                crate::word_as(sixteen)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
    }
    let saved = e.mem.u8(p + 0x13c);
    e.mem.set_u8(p + 0x13c, 3);
    let manager = e.global::<u32>(IDLE_MANAGER);
    let idle = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0950,
        crate::forms::idle_manager::idle_to_play(
            e,
            crate::word_as(manager),
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u8(p + 0x13c, saved);
    clear_face_animation(e, actor, 0);
    e.mem.set_u8(p + 0x13c, 5);
    if idle != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_7ca0,
            crate::animation::special::special_idle_queue(
                e,
                crate::word_as(animation),
                crate::word_as(idle),
                crate::word_as(0x14u32)
            )
        );
    } else {
        log_missing_get_up(e, p, actor);
    }
}

/// `Actor::GetFaceAnimationData` and, when present, its slot 0xD8 with
/// `(first, 0)`.
fn clear_face_animation(e: &mut Engine, actor: u32, first: u32) {
    let face = typed_call!(
        crate::ai::FAMILY,
        0x008a_dcb0,
        crate::ai::actor_life_state::face_animation_data(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if face != 0 {
        e.vcall(face, 0xd8, &args![first, 0u32]);
    }
}

/// The message "AI: No 'GetUp' animation found for actor '%s'." (with the
/// actor's `0055d520` name) and slot 0x420 of the process.
fn log_missing_get_up(e: &mut Engine, p: u32, actor: u32) {
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    e.call(SCRIPT_LOG_005B5E40, &args![MISSING_GET_UP_MESSAGE, name]);
    e.vcall(p, 0x420, &args![actor]);
}

/// States 2 and 4 of [`middle_high_process_update_knock_state`]: once the
/// animation has no blend node (`0084e3a0`) or its `GetBipBlendValue` is
/// 0 or below, dialogue stops, the player lowers the iron sights, the
/// state becomes 3 (from 4) or 1, the face animation is reset with
/// `(1, 0)`, group 0x14 is cleared and the end of move runs (slot 0x294).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-faithful negated float compares, as the exe's flag tests
fn knock_state_recover(e: &mut Engine, p: u32, actor: u32, animation: u32) {
    let blend = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, animation));
    if blend != 0 {
        let value = typed_call!(
            crate::havok::FAMILY,
            0x00c8_2580,
            crate::havok::blend::bhk_blend_collision_object_get_bip_blend_value(
                e,
                crate::word_as(blend)
            )
        )
        .into_ret()
        .f64();
        if !(value <= e.global::<f64>(ZERO_DOUBLE)) {
            return;
        }
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0093_4250,
        crate::ai::mobile_object_dialogue::stop_current_dialogue(e, crate::word_as(actor))
    );
    if actor == e.global::<u32>(PLAYER) {
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            let player = e.global::<u32>(PLAYER);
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
        }
    }
    if e.mem.u8(p + 0x13c) as i8 == 4 {
        e.mem.set_u8(p + 0x13c, 3);
    } else {
        e.mem.set_u8(p + 0x13c, 1);
    }
    clear_face_animation(e, actor, 1);
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6080,
        crate::animation::anim_object::clear_group(
            e,
            crate::word_as(animation),
            crate::word_as(0x14u32),
            crate::word_as(0.0f32.to_bits())
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6280,
        crate::animation::anim_object::reset_accum_root(e, crate::word_as(animation))
    );
    e.vcall(p, 0x294, &args![actor]);
}

/// State 3 of [`middle_high_process_update_knock_state`]: unless the
/// fatigue is negative (or NaN), slot 0x234 is true or `004f8960` is 6
/// (that call is then repeated), the get-up idle is queued (state 5 and
/// the face reset), or its absence is logged and slot 0x420 runs.
fn knock_state_play_get_up(e: &mut Engine, p: u32, actor: u32, animation: u32) {
    let fatigue = actor_fatigue(e, actor);
    if fatigue < e.global::<f64>(ZERO_DOUBLE)
        || fatigue.is_nan()
        || e.vcall(actor, 0x234, &[]).bool()
        || typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(actor))
        )
        .into_ret()
        .u32()
            == 6
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(actor))
        );
        return;
    }
    let manager = e.global::<u32>(IDLE_MANAGER);
    let idle = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0950,
        crate::forms::idle_manager::idle_to_play(
            e,
            crate::word_as(manager),
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    );
    if idle != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_7ca0,
            crate::animation::special::special_idle_queue(
                e,
                crate::word_as(animation),
                crate::word_as(idle),
                crate::word_as(0x14u32)
            )
        );
        clear_face_animation(e, actor, 0);
        e.mem.set_u8(p + 0x13c, 5);
    } else {
        log_missing_get_up(e, p, actor);
    }
}

/// State 5 of [`middle_high_process_update_knock_state`]: once the
/// special idle is loaded (and `00491040(1)` of the animation is absent or
/// its `GetGenericLocation` is 1) it is freed (when the actor's `0005a2030`
/// answers true or `00498230(actor)` false), the ragdoll holder and the
/// animation's node are fixed up and the actor is turned to the angle of
/// the node's offset (slot 0x2C4), the holder is released, slot 0x4C gets
/// 4, the actor's extra list ragdoll data is cleared and the state is 6.
/// While not loaded and neither +0x124 nor +0x128 of the animation holds a
/// value, the state returns to 3.
fn knock_state_idle_loading(e: &mut Engine, p: u32, actor: u32, animation: u32) {
    let mut ready = typed_call!(
        crate::animation::FAMILY,
        0x0049_81f0,
        crate::animation::special::special_idle_loaded(e, crate::word_as(animation))
    )
    .into_ret()
    .bool();
    if ready
        && typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(1u32)
            )
        )
        .addr()
            != 0
    {
        let entry = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(1u32)
            )
        )
        .addr();
        ready = typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(entry))
        )
        .into_ret()
        .u32()
            == 1;
    }
    if !ready {
        if typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, animation + 0x124)
        ) == 0
            && typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, animation + 0x128)
            ) == 0
        {
            e.mem.set_u8(p + 0x13c, 3);
        }
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x005a_2030,
        crate::dispatch::refs::byte_14d(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
        || !typed_call!(
            crate::animation::FAMILY,
            0x0049_8230,
            crate::animation::special::idle_start_on_actor(
                e,
                crate::word_as(animation),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .bool()
    {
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
    }
    let holder = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    let node = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, animation));
    if node != 0 {
        align_ragdoll_to_node(e, p, actor, holder, node);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_f210,
        crate::havok::ragdoll_motion::set_fixed(
            e,
            crate::word_as(holder),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_bdf0,
        crate::havok::blend_controller::fn_00c9bdf0(
            e,
            crate::word_as(holder),
            crate::word_as(0.0f32.to_bits())
        )
    );
    e.vcall(actor, 0x4c, &args![4u32]);
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_d490,
        crate::extra_data::packages::set_rag_doll_data(
            e,
            crate::word_as(list),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u8(p + 0x13c, 6);
}

/// The middle of state 5: finds the child of the animation's node
/// (`00571530` with the names from `0092 0b60` and `00920b70`), the offset
/// between the two points (`00439ef0`), reverses it (`00439180(-1.0)`)
/// when the ground node is face up, and turns the actor to its Z angle
/// through slot 0x2C4 (the state returns to 0).
fn align_ragdoll_to_node(e: &mut Engine, p: u32, actor: u32, holder: u32, node: u32) {
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(node), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let size = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008a_30f0,
        crate::ai::actor_p3::fn_008a30f0(e)
    );
    let mut child = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_1530,
        crate::refr_3d::set_3d::fn_00571530(
            e,
            crate::word_as(actor),
            crate::word_as(node),
            crate::word_as(size)
        )
    )
    .into_ret()
    .u32();
    if child == 0 {
        let name = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0092_0b60,
            crate::ai::fields::middlehighprocess_read_knock_node_name_first(e)
        );
        child = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_de00,
            crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                e,
                crate::word_as(node),
                crate::word_as(name)
            )
        )
        .addr();
    }
    if child == 0 {
        let name = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0092_0b70,
            crate::ai::fields::middlehighprocess_read_knock_node_name_second(e)
        );
        child = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_de00,
            crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                e,
                crate::word_as(node),
                crate::word_as(name)
            )
        )
        .addr();
    }
    if child == 0 {
        return;
    }
    e.with_stack(12, |e, offset| {
        let from_node = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        let from_child = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(child))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(from_child),
                crate::word_as(offset.addr()),
                crate::word_as(from_node)
            )
        );
        let owner = e.vcall(p, 0x28c, &[]).u32();
        if !typed_call!(
            crate::ai::FAMILY,
            0x008a_5170,
            crate::ai::actor_update::flag_bit_0(e, crate::word_as(owner + 0x410))
        )
        .into_ret()
        .bool()
        {
            let size = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_07f0,
                crate::scripts::conditions::fn_005a07f0(e)
            );
            let related = typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_1530,
                crate::refr_3d::set_3d::fn_00571530(
                    e,
                    crate::word_as(actor),
                    crate::word_as(holder),
                    crate::word_as(size)
                )
            )
            .into_ret()
            .u32();
            if related != 0
                && typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_b7b0,
                    crate::havok::shape_resources::bhk_ni_collision_object_get_face_up(
                        e,
                        crate::word_as(related),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .bool()
            {
                let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9180,
                    crate::pathing::point::scale_by(
                        e,
                        crate::word_as(offset.addr()),
                        crate::word_as(minus_one)
                    )
                );
            }
        }
        let angle = typed_call!(
            crate::forms::FAMILY,
            0x004b_13c0,
            crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(offset.addr()))
        )
        .into_ret()
        .f64() as f32;
        e.mem.set_u8(p + 0x13c, 0);
        e.vcall(actor, 0x2c4, &args![x87_quiet(angle).to_bits()]);
    });
}

/// State 6 of [`middle_high_process_update_knock_state`]: when the special
/// idle has finished playing the state returns to 0, the idle is freed
/// and the ragdoll feedback and animation are enabled, the havok weapon
/// is set and the weapon nodes are released as in
/// [`release_weapon_nodes`].
fn knock_state_idle_playing(e: &mut Engine, p: u32, actor: u32, animation: u32) {
    if !typed_call!(
        crate::animation::FAMILY,
        0x0049_85f0,
        crate::animation::special::special_idle_done_playing(e, crate::word_as(animation))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    e.mem.set_u8(p + 0x13c, 0);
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
    let ragdoll = word(e, actor, 0xac);
    if ragdoll != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_ba10,
            crate::havok::operations::bhk_ragdoll_controller_enable_ragdoll_feedback(
                e,
                crate::word_as(ragdoll),
                crate::word_as(1u32)
            )
        );
        let ragdoll = word(e, actor, 0xac);
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_a8d0,
            crate::havok::entity_simulation::bhk_ragdoll_controller_enable_ragdoll_anim(
                e,
                crate::word_as(ragdoll)
            )
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008a_5eb0,
        crate::ai::actor_alert::set_havok_weapon(e, crate::word_as(actor))
    );
    release_weapon_nodes(e, p, actor);
}

/// With a weapon (+0x114), a weapon node (+0x12C) and the flag byte
/// +0x124 or +0x126 set: when `0045bc00(node, 0)` answers nonzero the node
/// is released (`0043b4a0`, then `00450f90`, both with 0); for the player's
/// process also the node held in the global `011e0410`.
fn release_weapon_nodes(e: &mut Engine, p: u32, actor: u32) {
    if word(e, p, 0x114) == 0 || word(e, p, 0x12c) == 0 {
        return;
    }
    if e.mem.u8(p + 0x124) == 0 && e.mem.u8(p + 0x126) == 0 {
        return;
    }
    let node = word(e, p, 0x12c);
    if typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(node), crate::word_as(0u32))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let node = word(e, p, 0x12c);
    let released = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(0u32))
    )
    .addr();
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(released), crate::word_as(0u32))
    );
    if actor != e.global::<u32>(PLAYER) {
        return;
    }
    let global = e.mem.u32(PLAYER_WEAPON_BONE_POINTER);
    if global == 0 {
        return;
    }
    if typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(global), crate::word_as(0u32))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let global = e.mem.u32(PLAYER_WEAPON_BONE_POINTER);
    let released = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(global), crate::word_as(0u32))
    )
    .addr();
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(released), crate::word_as(0u32))
    );
}

// Typed from 00920d00
/// `MiddleHighProcess::SetSitSleepState` (Xbox PDB): for an actor other
/// than the player with a holder (slot 0x1D0) entering or leaving the
/// states 4 and 9 (which the process keeps at +0x13D) the holder is
/// updated through `0087b300` (the task queue, when `008c7aa0` answers
/// true) or `00c69fc0` with `(holder, 0, 1, 0)` on leaving and `(holder,
/// 1, 1, 0)` on entering; on entering a given reference also gets
/// `00568020(byte, 1)`. For an actor the looking value is stored back
/// (`00931d70` into `00931d90`) and, with a character controller
/// (`009306d0`), slot 0x2B4 of the process runs with `(reference, marker
/// byte)`: the states 2, 7, 4 (from 1) and 9 (from 6) set slot 0x2E0 of the
/// actor to 0.1 and the controller's flag 0x8000000 when that answered
/// true, and the actor's `00931fb0(1)`; the states 5, 10 and 0 set slot
/// 0x2E0 to 0.0 and clear the flag. The state, reference and byte are then
/// stored (+0x13D, +0x140, +0x144) and `00920fb0` runs on the actor.
pub fn middle_high_process_set_sit_sleep_state(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    state: u32,
    reference: u32,
    marker: u8,
) {
    let p = this.addr();
    let holder = if actor == 0 {
        0
    } else {
        e.vcall(actor, 0x1d0, &[]).u32()
    };
    let previous = u32::from(e.mem.u8(p + 0x13d));
    if holder != 0 && actor != e.global::<u32>(PLAYER) {
        let was = previous == 9 || previous == 4;
        let now = state == 9 || state == 4;
        if was && !now {
            update_holder(e, holder, 0);
        } else if now && !was {
            update_holder(e, holder, 1);
            if reference != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8020,
                    crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                        e,
                        crate::word_as(reference),
                        crate::word_as(u32::from(marker)),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
    if actor != 0 {
        let looking = typed_call!(
            crate::ai::FAMILY,
            0x0093_1d70,
            crate::ai::movement::looking(e, crate::word_as(actor))
        )
        .into_ret()
        .f64() as f32;
        typed_call!(
            crate::ai::FAMILY,
            0x0093_1d90,
            crate::ai::movement::set_looking(
                e,
                crate::word_as(actor),
                crate::word_as(x87_quiet(looking).to_bits())
            )
        );
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        if controller != 0 {
            let marker_byte = typed_call!(
                crate::forms::FAMILY,
                0x0050_94b0,
                crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))
            )
            .into_ret()
            .u32();
            let found = e.vcall(p, 0x2b4, &args![reference, marker_byte]).bool();
            if state == 2
                || state == 7
                || (previous == 1 && state == 4)
                || (previous == 6 && state == 9)
            {
                if found {
                    let tenth = x87_quiet_bits(e.global::<u32>(SIT_SLEEP_SPEED));
                    e.vcall(actor, 0x2e0, &args![tenth]);
                    typed_call!(
                        crate::env::FAMILY,
                        0x0062_9670,
                        crate::env::loadedareabound::fn_00629670(
                            e,
                            crate::word_as(controller + 0x410),
                            crate::word_as(0x0800_0000u32),
                            crate::word_as(1u32)
                        )
                    );
                }
                typed_call!(
                    crate::ai::FAMILY,
                    0x0093_1fb0,
                    crate::ai::mobile_object::set_chase_bip(
                        e,
                        crate::word_as(actor),
                        crate::word_as(1u32)
                    )
                );
            } else if state == 5 || state == 10 || state == 0 {
                e.vcall(actor, 0x2e0, &args![0.0f32.to_bits()]);
                typed_call!(
                    crate::env::FAMILY,
                    0x0062_9670,
                    crate::env::loadedareabound::fn_00629670(
                        e,
                        crate::word_as(controller + 0x410),
                        crate::word_as(0x0800_0000u32),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    }
    e.mem.set_u8(p + 0x13d, state as u8);
    e.mem.set_u32(p + 0x140, reference);
    e.mem.set_u8(p + 0x144, marker);
    typed_call!(
        crate::ai::FAMILY,
        0x0092_0fb0,
        crate::ai::fields::middlehighprocess_write_u32_at_1ac(
            e,
            crate::word_as(actor),
            crate::word_as(state)
        )
    );
}

/// The holder update of [`middle_high_process_set_sit_sleep_state`]:
/// `(holder, flag, 1, 0)` through the task queue when `008c7aa0` answers
/// true, directly through `00c69fc0` otherwise.
fn update_holder(e: &mut Engine, holder: u32, flag: u32) {
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) {
        let queue = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b300,
            crate::task_queue::interface::task_queue_interface_queue_havok_adjust_force_add_count(
                e,
                crate::word_as(queue),
                crate::word_as(holder),
                crate::word_as(flag),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
    } else {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_9fc0,
            crate::havok::display_streams::bhk_world_adjust_force_add_count(
                e,
                crate::word_as(holder),
                crate::word_as(flag),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
    }
}

/// Whether the furniture reference (+0x140) is a sleep marker: its base
/// (`007af430`, result unused) and then `TESFurniture::IsSleepMarker` of
/// the marker byte `005094b0` finds at +0x148.
fn furniture_is_sleep_marker(e: &mut Engine, p: u32) -> bool {
    let furniture = word(e, p, 0x140);
    if furniture == 0 {
        return false;
    }
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x0050_94f0,
        crate::forms::methods::tes_furniture_is_sleep_marker(e, crate::word_as(marker))
    )
    .into_ret()
    .u32() as u8
        != 0
}

/// Whether the furniture reference (+0x140) is a sit marker, as
/// [`furniture_is_sleep_marker`] with `TESFurniture::IsSitMarker`.
fn furniture_is_sit_marker(e: &mut Engine, p: u32) -> bool {
    let furniture = word(e, p, 0x140);
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x0050_9510,
        crate::forms::component_queries::tes_furniture_is_sit_marker(e, crate::word_as(marker))
    )
    .into_ret()
    .u32() as u8
        != 0
}

/// Slot 0x4C0 (`SetSitSleepState`) with the stored reference (+0x140) and
/// byte (+0x144).
fn set_state_with_furniture(e: &mut Engine, p: u32, actor: u32, state: u32) {
    let furniture = word(e, p, 0x140);
    let marker = u32::from(e.mem.u8(p + 0x144));
    e.vcall(p, 0x4c0, &args![actor, state, furniture, marker]);
}

/// The message `format` logged with the marker byte, the name slot 0x130
/// of the furniture reference gives and the marker index (+0x144).
fn log_missing_furniture_animation(e: &mut Engine, p: u32, format: u32) {
    let furniture = word(e, p, 0x140);
    let name = e.vcall(furniture, 0x130, &[]).u32();
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))
    )
    .into_ret()
    .u32();
    let index = u32::from(e.mem.u8(p + 0x144));
    e.call(SCRIPT_LOG_005B5E40, &args![format, marker, name, index]);
}

/// Sets the furniture marker used flag (`TESObjectREFR::SetMarkerUsed`)
/// of the stored reference and index.
fn set_furniture_marker_used(e: &mut Engine, p: u32, used: u32) {
    let furniture = word(e, p, 0x140);
    let index = u32::from(e.mem.u8(p + 0x144));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8020,
        crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
            e,
            crate::word_as(furniture),
            crate::word_as(index),
            crate::word_as(used)
        )
    );
}

/// Sets the furniture marker reserved flag of the stored reference and
/// index.
fn set_furniture_marker_reserved(e: &mut Engine, p: u32, reserved: u32) {
    let furniture = word(e, p, 0x140);
    let index = u32::from(e.mem.u8(p + 0x144));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8150,
        crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
            e,
            crate::word_as(furniture),
            crate::word_as(index),
            crate::word_as(reserved)
        )
    );
}

/// The idle manager's pick for the actor at the stored furniture.
fn furniture_idle(e: &mut Engine, p: u32, actor: u32) -> u32 {
    let manager = e.global::<u32>(IDLE_MANAGER);
    let furniture = word(e, p, 0x140);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0950,
        crate::forms::idle_manager::idle_to_play(
            e,
            crate::word_as(manager),
            crate::word_as(actor),
            crate::word_as(furniture)
        )
    )
}

/// The marker offset (+0x148) handed to slot 0x2A8 of the actor.
fn pass_marker_offset(e: &mut Engine, p: u32, actor: u32) {
    let offset = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x148));
    e.vcall(actor, 0x2a8, &args![offset]);
}

// Typed from 009213e0
/// `MiddleHighProcess::SitOrSleep` (Xbox PDB): without a furniture
/// reference that has a node (slot 0x1D0) and without a package of type
/// 0x25 (both from slot 0x27C) nothing is done (false). When slot 0x454
/// is true and slot 0x31C false `008a6840(0)` runs on the actor (true).
/// Otherwise +0x44 is cleared and, unless the actor's `Actor::GetAnimAction`
/// is 0, 1, 2, 4, 7, 8, 10 or 11, the sit or sleep state (+0x13D, with
/// the sleep marker found by [`furniture_is_sleep_marker`]) advances: from
/// 0 the high process is told to stop idles, the actor stops moving, the
/// furniture is marked used (state 2 or 7, sleeping: slot 0x4C0 with
/// 6 or 1 and 7 or 2, `SetSitSleepState`, and a logged message when no
/// dynamic idle or entry animation is found, returning false); from 2 and 7
/// the actor is aligned to the marker heading and the state becomes 3 or
/// 8; from 3 and 8 the idle plays out and the state moves on (4 and 9) or
/// is cleared (when the process took too long or the animation is done and
/// slot 0x36C is true: false). Returns true otherwise.
pub fn middle_high_process_sit_or_sleep(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) -> bool {
    let p = this.addr();
    let package = e.vcall(p, 0x27c, &[]).u32();
    let furniture = word(e, p, 0x140);
    let has_node = furniture != 0 && e.vcall(furniture, 0x1d0, &[]).u32() != 0;
    if !has_node
        && (package == 0
            || typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                != 0x25)
    {
        return false;
    }
    if e.vcall(p, 0x454, &[]).bool() && !e.vcall(p, 0x31c, &[]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_6840,
            crate::ai::actor_packages::set_weapon_out(
                e,
                crate::word_as(actor),
                crate::word_as(0u32)
            )
        );
        return true;
    }
    e.mem.set_u32(p + 0x44, 0);
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    let action = typed_call!(
        crate::ai::FAMILY,
        0x008a_7570,
        crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if matches!(action, 0 | 1 | 2 | 4 | 7 | 8 | 10 | 11) {
        return true;
    }
    let sleeping = furniture_is_sleep_marker(e, p);
    if e.mem.u8(p + 0x13d) == 0 {
        if let Some(result) = sit_or_sleep_start(e, p, actor, animation, package, sleeping) {
            return result;
        }
    }
    match e.mem.u8(p + 0x13d) {
        2 | 7 => {
            let heading = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8650,
                crate::cell_refs::reference_updates::tesobjectrefr_get_offset(
                    e,
                    crate::word_as(p + 0x148)
                )
            )
            .into_ret()
            .f64() as f32;
            typed_call!(
                crate::ai::FAMILY,
                0x008b_3ab0,
                crate::ai::actor_pathing::stop_moving(e, crate::word_as(actor))
            );
            e.vcall(actor, 0x2c4, &args![x87_quiet(heading).to_bits()]);
            pass_marker_offset(e, p, actor);
            e.inline_helper()
                .call(0x0092_1e00, &engine_core::args![animation]);
            set_state_with_furniture(e, p, actor, if sleeping { 8 } else { 3 });
            true
        }
        3 | 8 => sit_or_sleep_settle(e, p, actor, animation, package, sleeping),
        _ => true,
    }
}

/// The first step of [`middle_high_process_sit_or_sleep`] (state 0). The
/// result is `Some` where the function returns at once.
fn sit_or_sleep_start(
    e: &mut Engine,
    p: u32,
    actor: u32,
    animation: u32,
    package: u32,
    sleeping: bool,
) -> Option<bool> {
    let high = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(p),
            crate::word_as(0u32),
            crate::word_as(TYPE_MIDDLE_HIGH_PROCESS),
            crate::word_as(TYPE_HIGH_PROCESS),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if high != 0 {
        let busy = e.vcall(high, 0x718, &[]).u32() != 0
            || typed_call!(
                crate::ai::FAMILY,
                0x008b_a4a0,
                crate::ai::actor_p6::anim_idle_queued(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            || typed_call!(
                crate::animation::FAMILY,
                0x0049_8f80,
                crate::animation::special::special_idle_working_ov3(e, crate::word_as(animation))
            )
            .into_ret()
            .bool()
            || typed_call!(
                crate::animation::FAMILY,
                0x0049_85b0,
                crate::animation::special::special_idle_playing(e, crate::word_as(animation))
            )
            .into_ret()
            .bool();
        if busy {
            e.vcall(high, 0x71c, &args![0u32]);
            e.vcall(high, 0x61c, &[]);
            typed_call!(
                crate::animation::FAMILY,
                0x0049_8910,
                crate::animation::special::special_idle_free(
                    e,
                    crate::word_as(animation),
                    crate::word_as(1u32),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if e.vcall(actor, 0x360, &[]).bool() {
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(10u32))
        );
    }
    if sleeping && e.vcall(p, 0x22c, &[]).u32() == 0 {
        e.vcall(p, 0x848, &args![actor, 0u32, 0u32]);
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0088_4f80,
            crate::ai::actor_p2_speed::clear_cached_speeds(e, crate::word_as(actor))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008b_3a80,
        crate::ai::actor_steps::mover_slot_8(e, crate::word_as(actor), crate::word_as(0x400u32))
    );
    if actor != e.global::<u32>(PLAYER) {
        e.vcall(p, 0x294, &args![actor]);
    }
    let furniture = word(e, p, 0x140);
    let index = u32::from(e.mem.u8(p + 0x144));
    let used = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7f80,
        crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_used(
            e,
            crate::word_as(furniture),
            crate::word_as(index),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .bool();
    let package_type_ok = package != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            != 0x25;
    if used && package_type_ok {
        e.vcall(p, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
        return Some(true);
    }
    if package_type_ok {
        set_state_with_furniture(e, p, actor, if sleeping { 6 } else { 1 });
        let marker = sleeping || furniture_is_sit_marker(e, p);
        if marker && !e.vcall(p, 0x4d8, &args![actor]).bool() {
            log_missing_furniture_animation(e, p, MISSING_DYNAMIC_IDLE_MESSAGE);
        }
    }
    e.vcall(p, 0x720, &args![0u32, 0u32]);
    e.vcall(p, 0x620, &args![0x2000u32]);
    e.vcall(p, 0x620, &args![0x10u32]);
    set_state_with_furniture(e, p, actor, if sleeping { 7 } else { 2 });
    let idle = furniture_idle(e, p, actor);
    if idle == 0 {
        log_missing_furniture_animation(e, p, MISSING_ENTRY_ANIMATION_MESSAGE);
        e.mem.set_u8(p + 0x13d, 0);
        return Some(false);
    }
    let section = typed_call!(
        crate::forms::FAMILY,
        0x005f_f160,
        crate::forms::methods::tes_idle_form_get_idle_anim_group_section(e, crate::word_as(idle))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0049_7ca0,
        crate::animation::special::special_idle_queue(
            e,
            crate::word_as(animation),
            crate::word_as(idle),
            crate::word_as(section)
        )
    );
    pass_marker_offset(e, p, actor);
    e.inline_helper()
        .call(0x0092_1e00, &engine_core::args![animation]);
    set_furniture_marker_used(e, p, 1);
    None
}

/// States 3 and 8 of [`middle_high_process_sit_or_sleep`]: the entry idle
/// is loaded (and `491040(1)` of the animation is absent or its generic
/// location is 1, with slot 0x3E4 answering -1): the marker offset is
/// applied, `00498230(actor)` and `Actor::PickAnimations(1.0, 1.0)` run.
/// While the idle is still playing and not loaded, the furniture is
/// dropped again for an item change of form type 3 (`Actor::
/// GetOutofFurnitureQuick`). When it has finished playing: with slot 0x36C
/// true the sit or sleep state is cleared (false); with a position
/// counter (slot 0x4C4) above 0x14 the furniture is released; otherwise
/// the state advances to 4 or 9.
fn sit_or_sleep_settle(
    e: &mut Engine,
    p: u32,
    actor: u32,
    animation: u32,
    package: u32,
    sleeping: bool,
) -> bool {
    let mut ready = false;
    if typed_call!(
        crate::animation::FAMILY,
        0x0049_81f0,
        crate::animation::special::special_idle_loaded(e, crate::word_as(animation))
    )
    .into_ret()
    .bool()
        && e.vcall(p, 0x3e4, &[]).i32() == -1
    {
        ready = true;
        if typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(1u32)
            )
        )
        .addr()
            != 0
        {
            let entry = typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(1u32)
                )
            )
            .addr();
            ready = typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(entry))
            )
            .into_ret()
            .u32()
                == 1;
        }
    }
    if ready {
        e.inline_helper()
            .call(0x0092_1e00, &engine_core::args![animation]);
        pass_marker_offset(e, p, actor);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_8230,
            crate::animation::special::idle_start_on_actor(
                e,
                crate::word_as(animation),
                crate::word_as(actor)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0089_5110,
            crate::ai::actor_p3::actor_pick_animations(
                e,
                crate::word_as(actor),
                crate::word_as(1.0f32.to_bits()),
                crate::word_as(1.0f32.to_bits())
            )
        );
        return true;
    }
    if !typed_call!(
        crate::animation::FAMILY,
        0x0049_85f0,
        crate::animation::special::special_idle_done_playing(e, crate::word_as(animation))
    )
    .into_ret()
    .bool()
    {
        if typed_call!(
            crate::ai::FAMILY,
            0x0092_1e30,
            crate::ai::methods::middlehighprocess_query_animation_call(
                e,
                crate::word_as(animation)
            )
        )
        .into_ret()
        .u32()
            == 0
            && typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, animation + 0x124)
            ) != 0
        {
            let first = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, animation + 0x124)
            );
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, first)) == 3 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_d640,
                    crate::ai::actor_p2_equip::get_out_of_furniture_quick(e, crate::word_as(actor))
                );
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
            }
        }
        return true;
    }
    if e.vcall(actor, 0x36c, &[]).bool() {
        e.vcall(p, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_1fb0,
            crate::ai::mobile_object::set_chase_bip(e, crate::word_as(actor), crate::word_as(0u32))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008a_73e0,
            crate::ai::actor_packages::set_anim_action(
                e,
                crate::word_as(actor),
                crate::word_as(u32::MAX),
                crate::word_as(0u32)
            )
        );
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
        if actor == e.global::<u32>(PLAYER) {
            typed_call!(
                crate::interface::FAMILY,
                0x0077_1700,
                crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(
                    e,
                    crate::word_as(2u32)
                )
            );
        }
        return false;
    }
    if e.vcall(p, 0x4c4, &[]).u32() > 0x14 {
        leave_furniture(e, p, actor, package);
    } else {
        settle_on_furniture(e, p, actor, animation, sleeping);
    }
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
    true
}

/// The idle has played out and the position counter is above 0x14 in
/// [`sit_or_sleep_settle`]: the marker used and reserved flags are
/// cleared, the state returns to 0, the heading and marker are reset, the
/// reference (+0x140) cleared, and a package whose procedure is not 0x2C
/// advances (slot 0x288 `(actor, 1)`).
fn leave_furniture(e: &mut Engine, p: u32, actor: u32, package: u32) {
    set_furniture_marker_used(e, p, 0);
    set_furniture_marker_reserved(e, p, 0);
    e.vcall(p, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
    typed_call!(
        crate::scene::FAMILY,
        0x00c5_4550,
        crate::scene::bsfurnituremarker::furniture_mark_set_heading(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(0.0f32.to_bits())
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8ab0,
        crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0098_ddd0,
        crate::ai::combat_behavior::combatgroup_initialize(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(FURNITURE_MARK_ORIGIN)
        )
    );
    e.mem.set_u32(p + 0x140, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0093_1fb0,
        crate::ai::mobile_object::set_chase_bip(e, crate::word_as(actor), crate::word_as(0u32))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008a_73e0,
        crate::ai::actor_packages::set_anim_action(
            e,
            crate::word_as(actor),
            crate::word_as(u32::MAX),
            crate::word_as(0u32)
        )
    );
    if package != 0 {
        let index = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        let procedure = e.vcall(p, 0x280, &[]).u32();
        let table = e.mem.u32(PROCEDURE_TABLES + index * 4);
        if e.mem.u32(table + procedure * 4) != 0x2c {
            e.vcall(p, 0x288, &args![actor, 1u32]);
        }
    }
    if actor == e.global::<u32>(PLAYER) {
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(2u32))
        );
    }
}

/// The idle has played out and the position counter is 0x14 or below in
/// [`sit_or_sleep_settle`]: the marker reserved flag is cleared, the
/// actor's `00931d30` gets the value `005099c0` finds for the marker, the
/// animation's group is cleared when it has one (`BlendOut` through
/// `00825c00`), and the state becomes 4 (sit) or 9 (sleep, with the face
/// animation reset by slot 0xD8 `(1, 0)`); the player's menu mode is set
/// for an actor whose slot 0x360 is true (0x0B).
fn settle_on_furniture(e: &mut Engine, p: u32, actor: u32, animation: u32, sleeping: bool) {
    set_furniture_marker_reserved(e, p, 0);
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))
    )
    .into_ret()
    .u32();
    let furniture = word(e, p, 0x140);
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
    let value = typed_call!(
        crate::forms::FAMILY,
        0x0050_99c0,
        crate::forms::record_values::query_limit(e, crate::word_as(base), crate::word_as(marker))
    )
    .into_ret()
    .f64() as f32;
    typed_call!(
        crate::ai::FAMILY,
        0x0093_1d30,
        crate::ai::mobile_object::turn_by(
            e,
            crate::word_as(actor),
            crate::word_as(x87_quiet(value).to_bits())
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_74a0,
        crate::animation::idle_save::skip_next_blend(e, crate::word_as(animation))
    );
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, animation + 0x124)
    ) != 0
    {
        let first = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, animation + 0x124)
        );
        let group = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(first))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0049_94f0,
            crate::animation::clear::blend_out(
                e,
                crate::word_as(animation),
                crate::word_as(group),
                crate::word_as(0u32)
            )
        );
    }
    if sleeping {
        clear_face_animation(e, actor, 1);
        set_state_with_furniture(e, p, actor, 9);
    } else {
        set_state_with_furniture(e, p, actor, 4);
    }
    if e.vcall(actor, 0x360, &[]).bool() {
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(0xbu32))
        );
    }
}

// Typed from 00921e80
/// `MiddleHighProcess::ProcessGetUp` (Xbox PDB): the actor leaves its
/// furniture (sit or sleep state at +0x13D). Without an animation (slot
/// 0x1E4) or while the Pipboy is active nothing happens (false). Without a
/// furniture reference (+0x140) the state is cleared (slot 0x4C0, `(actor,
/// 0, 0, 0x7F)`), the procedure advances (slot 0x288) and, when slot 0x604
/// is true, slot 0x280 of the actor runs for the player; false. Sitting
/// (4) on a bed or sleeping (9) elsewhere is false. The states then
/// advance: 3 (a position counter, slot 0x4C4, above 0x14) releases the
/// marker and moves to 5; 4 and 9 start the exit idle (state 5 or 10,
/// logging a missing exit animation and giving up when there is none:
/// the marker is freed, the actor turned half a turn, the default outfit
/// put back for a sleeper, fatigue lowered through slot 0x3AC and the
/// procedure advanced; false); 5 and 10 finish once the idle has played
/// (face the actor, `PickAnimations(1.0, 1.0)`, put the character
/// controller back); any other state becomes 4 (sit) or 9 (sleep).
pub fn middle_high_process_process_get_up(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) -> bool {
    let p = this.addr();
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if animation == 0 {
        return false;
    }
    let player = e.global::<u32>(PLAYER);
    if typed_call!(
        crate::ai::FAMILY,
        0x0096_7ae0,
        crate::ai::playercharacter_p4::player_character_is_pipboy_active(e, crate::word_as(player))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    if word(e, p, 0x140) == 0 {
        e.vcall(p, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
        e.vcall(p, 0x288, &args![actor, 1u32]);
        wake_player(e, p, actor);
        return false;
    }
    let furniture = word(e, p, 0x140);
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))
    )
    .into_ret()
    .u32();
    let sleeping = typed_call!(
        crate::forms::FAMILY,
        0x0050_94f0,
        crate::forms::methods::tes_furniture_is_sleep_marker(e, crate::word_as(marker))
    )
    .into_ret()
    .u32() as u8
        != 0;
    let state = e.mem.u8(p + 0x13d);
    if (state == 4 && sleeping) || (state == 9 && !sleeping) {
        return false;
    }
    match e.mem.u8(p + 0x13d) {
        3 => {
            if e.vcall(p, 0x4c4, &[]).u32() > 0x14 {
                e.inline_helper()
                    .call(0x0092_2650, &engine_core::args![animation, 1u32, 0u32]);
                if e.vcall(p, 0x4c8, &[]).u32() != 0 {
                    let marker = e.vcall(p, 0x4d0, &[]).u32();
                    let furniture = e.vcall(p, 0x4c8, &[]).u32();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_8020,
                        crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                            e,
                            crate::word_as(furniture),
                            crate::word_as(marker),
                            crate::word_as(0u32)
                        )
                    );
                }
                set_state_with_furniture(e, p, actor, 5);
            }
            true
        }
        4 | 9 => get_up_start_exit(e, p, actor, animation, sleeping),
        5 | 10 => {
            get_up_finish(e, p, actor, animation);
            true
        }
        _ => {
            e.mem.set_u8(p + 0x13d, if sleeping { 9 } else { 4 });
            true
        }
    }
}

/// When slot 0x604 of the process is true, slot 0x280 of the actor runs
/// with `(player, 0, 0, 1, 0, 0, 0, 0, 0)`.
fn wake_player(e: &mut Engine, p: u32, actor: u32) {
    if e.vcall(p, 0x604, &[]).bool() {
        let player = e.global::<u32>(PLAYER);
        e.vcall(
            actor,
            0x280,
            &args![player, 0u32, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
        );
    }
}

/// `TESObjectREFR::GetOwner`-independent part of the exit: the value
/// `005099c0` finds for the marker of the stored furniture, negated, goes
/// to the actor's `00931d30`.
fn apply_negated_marker_value(e: &mut Engine, p: u32, actor: u32) {
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))
    )
    .into_ret()
    .u32();
    let furniture = word(e, p, 0x140);
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
    let value = typed_call!(
        crate::forms::FAMILY,
        0x0050_99c0,
        crate::forms::record_values::query_limit(e, crate::word_as(base), crate::word_as(marker))
    )
    .into_ret()
    .f64();
    typed_call!(
        crate::ai::FAMILY,
        0x0093_1d30,
        crate::ai::mobile_object::turn_by(
            e,
            crate::word_as(actor),
            crate::word_as(x87_quiet((-value) as f32).to_bits())
        )
    );
}

/// The actor's slot 0x2BC plus half a turn (the double at `0101ff40`),
/// handed to slot 0x2C4.
fn turn_actor_half_a_turn(e: &mut Engine, actor: u32) {
    let angle = e.vcall(actor, 0x2bc, &args![0u32]).f64();
    let turned = (angle + e.global::<f64>(HALF_TURN)) as f32;
    e.vcall(actor, 0x2c4, &args![x87_quiet(turned).to_bits()]);
}

/// States 4 and 9 of [`middle_high_process_process_get_up`].
fn get_up_start_exit(e: &mut Engine, p: u32, actor: u32, animation: u32, sleeping: bool) -> bool {
    if e.vcall(actor, 0x360, &[]).bool() {
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(10u32))
        );
    }
    if typed_call!(
        crate::animation::FAMILY,
        0x0049_8f80,
        crate::animation::special::special_idle_working_ov3(e, crate::word_as(animation))
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    if sleeping {
        clear_face_animation(e, actor, 0);
        set_state_with_furniture(e, p, actor, 10);
    } else {
        set_state_with_furniture(e, p, actor, 5);
    }
    let idle = furniture_idle(e, p, actor);
    if idle != 0 {
        let section = typed_call!(
            crate::forms::FAMILY,
            0x005f_f160,
            crate::forms::methods::tes_idle_form_get_idle_anim_group_section(
                e,
                crate::word_as(idle)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0049_7ca0,
            crate::animation::special::special_idle_queue(
                e,
                crate::word_as(animation),
                crate::word_as(idle),
                crate::word_as(section)
            )
        );
        return true;
    }
    let furniture = word(e, p, 0x140);
    let name = e.vcall(furniture, 0x130, &[]).u32();
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x0050_94b0,
        crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))
    )
    .into_ret()
    .u32();
    let index = u32::from(e.mem.u8(p + 0x144));
    e.call(
        SCRIPT_LOG_005B5E40,
        &args![MISSING_EXIT_ANIMATION_MESSAGE, index, marker, name, index],
    );
    set_furniture_marker_used(e, p, 0);
    typed_call!(
        crate::animation::FAMILY,
        0x0049_74a0,
        crate::animation::idle_save::skip_next_blend(e, crate::word_as(animation))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6080,
        crate::animation::anim_object::clear_group(
            e,
            crate::word_as(animation),
            crate::word_as(0u32),
            crate::word_as(0.0f32.to_bits())
        )
    );
    let furniture = word(e, p, 0x140);
    e.vcall(p, 0x4c0, &args![actor, 0u32, furniture, 0x7fu32]);
    apply_negated_marker_value(e, p, actor);
    turn_actor_half_a_turn(e, actor);
    e.vcall(p, 0x84, &args![actor]);
    typed_call!(
        crate::ai::FAMILY,
        0x0093_1fb0,
        crate::ai::mobile_object::set_chase_bip(e, crate::word_as(actor), crate::word_as(0u32))
    );
    if sleeping {
        put_default_outfit_back(e, p, actor);
    }
    let fatigue = typed_call!(
        crate::ai::FAMILY,
        0x0089_3500,
        crate::ai::actor_update::fatigue(e, crate::word_as(actor))
    )
    .into_ret()
    .f64();
    let lowered =
        ((x87_step(fatigue) + e.global::<f64>(TEN)) * e.global::<f64>(MINUS_ONE_DOUBLE)).single();
    e.vcall(
        actor,
        0x3ac,
        &args![0x16u32, x87_quiet(lowered).to_bits(), 0u32],
    );
    e.vcall(p, 0x288, &args![actor, 1u32]);
    wake_player(e, p, actor);
    false
}

/// A sleeper that gave up getting out of bed gets its default outfit
/// back: an NPC (slot 0x218) through `006047c0(actor, true, keep, 0, 1)`,
/// a creature through `005f9e00(actor, true, keep, 1)`, where `keep` is
/// false when the running package (slot 0x27C) answers `00441b00`.
fn put_default_outfit_back(e: &mut Engine, p: u32, actor: u32) {
    let mut keep = 1u32;
    let package = e.vcall(p, 0x27c, &[]).u32();
    if package != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_1b00,
            crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
    {
        keep = 0;
    }
    if e.vcall(actor, 0x218, &[]).bool() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let npc = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_TES_NPC),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if npc != 0 {
            e.call(
                NPC_CALL_006047C0,
                &args![npc, actor, 1u32, keep, 0u32, 1u32],
            );
        }
    } else {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let creature = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_TES_CREATURE),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if creature != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_9e00,
                crate::forms::creature::init_default_worn(
                    e,
                    crate::word_as(creature),
                    crate::word_as(actor),
                    crate::word_as(1u32),
                    crate::word_as(keep),
                    crate::word_as(1u32)
                )
            );
        }
    }
}

/// States 5 and 10 of [`middle_high_process_process_get_up`]: once the
/// special idle is loaded (and `491040(1)` is absent or has the generic
/// location 1) the state is cleared for a moment (slot 0x4C0), the marker
/// value applied negated, the state set back, `004974a0` and `00498230`
/// run. Otherwise, once the idle has finished: the position counter
/// (slot 0x4C4) decides whether `004974a0` and the half turn happen,
/// slot 0x84 runs, the menu mode is 2 for an actor with slot 0x360 true,
/// `PickAnimations(1.0, 1.0)`, the chase bip is cleared, the character
/// controller (slot 0x28C) position is set (`005620e0`) and slot 0x604
/// wakes the player.
fn get_up_finish(e: &mut Engine, p: u32, actor: u32, animation: u32) {
    let mut ready = false;
    if typed_call!(
        crate::animation::FAMILY,
        0x0049_81f0,
        crate::animation::special::special_idle_loaded(e, crate::word_as(animation))
    )
    .into_ret()
    .bool()
    {
        let entry = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(1u32)
            )
        )
        .addr();
        ready = entry == 0 || {
            let entry = typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(1u32)
                )
            )
            .addr();
            typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(entry))
            )
            .into_ret()
            .u32()
                == 1
        };
    }
    if ready {
        let state = u32::from(e.mem.u8(p + 0x13d));
        set_state_with_furniture(e, p, actor, 0);
        apply_negated_marker_value(e, p, actor);
        set_state_with_furniture(e, p, actor, state);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_74a0,
            crate::animation::idle_save::skip_next_blend(e, crate::word_as(animation))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_8230,
            crate::animation::special::idle_start_on_actor(
                e,
                crate::word_as(animation),
                crate::word_as(actor)
            )
        );
        return;
    }
    if !typed_call!(
        crate::animation::FAMILY,
        0x0049_85f0,
        crate::animation::special::special_idle_done_playing(e, crate::word_as(animation))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let counter = e.vcall(p, 0x4c4, &[]).u32();
    if counter <= 0x14 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_74a0,
            crate::animation::idle_save::skip_next_blend(e, crate::word_as(animation))
        );
    }
    e.vcall(p, 0x84, &args![actor]);
    if e.vcall(actor, 0x360, &[]).bool() {
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(2u32))
        );
    }
    if counter <= 0x14 {
        turn_actor_half_a_turn(e, actor);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0089_5110,
        crate::ai::actor_p3::actor_pick_animations(
            e,
            crate::word_as(actor),
            crate::word_as(1.0f32.to_bits()),
            crate::word_as(1.0f32.to_bits())
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0093_1fb0,
        crate::ai::mobile_object::set_chase_bip(e, crate::word_as(actor), crate::word_as(0u32))
    );
    let controller = e.vcall(p, 0x28c, &[]).u32();
    if controller != 0 {
        let position = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(actor))
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_20e0,
            crate::cell_refs::object_refr::bhk_character_controller_set_position(
                e,
                crate::word_as(controller),
                crate::word_as(position)
            )
        );
    }
    wake_player(e, p, actor);
}

// Typed from 00922670
/// `MiddleHighProcess::FindBedChairs` (Xbox PDB), `(actor, sit, near)`:
/// stores `sit` in the global at `011e040c`, and with the running package
/// (slot 0x27C) and a nonzero `actor` computes the search radius (a
/// type 3 package: the package's own radius, or the largest float when the
/// location is a cell with `CELL_FLAG`; other types: `GetAcquireRadius`,
/// else the largest float for such a cell, else the float game setting at
/// `011cd24c`). Enumerates the references close to the actor (or to `near`)
/// with the callback `00922960`, which collects furniture into the global
/// list `011e0424`. That list is copied into this process's list at +0xD0
/// (cleared first) and the global list cleared; the copied entries are then
/// bubble-sorted so owned furniture comes before unowned. At last +0x258
/// receives `00825c00` of the time data.
pub fn middle_high_process_find_bed_chairs(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    sit: u8,
    near: u32,
) {
    let p = this.addr();
    e.mem.set_u8(FURNITURE_SEARCH_SIT, sit);
    e.with_stack(24, |e, locals| {
        let point = locals.addr();
        let coord_buffer = locals.addr() + 12;
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let at = e.vcall(actor, 0x1f4, &[]).u32();
        for offset in [0u32, 4, 8] {
            let value = e.mem.u32(at + offset);
            e.mem.set_u32(point + offset, value);
        }
        let package = e.vcall(p, 0x27c, &[]).u32();
        if package == 0 || actor == 0 {
            return;
        }
        let location = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        let radius = x87_quiet(find_bed_chairs_radius(e, package, location, actor)).to_bits();
        let handler = e.global::<u32>(DATA_HANDLER);
        if near != 0 {
            let near_at = e.vcall(near, 0x1f4, &[]).u32();
            let near_cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(near))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0046_f280,
                crate::forms::components::tes_data_handler_enum_references_close_to_point(
                    e,
                    crate::word_as(handler),
                    crate::word_as(near_cell),
                    crate::word_as(near_at),
                    crate::word_as(radius),
                    crate::word_as(near_at),
                    crate::word_as(radius),
                    crate::word_as(FIND_BED_CHAIRS_CALLBACK),
                    crate::word_as(actor)
                )
            );
        } else {
            let coord = typed_call!(
                crate::forms::FAMILY,
                0x0067_5de0,
                crate::forms::package_place::location_coord(
                    e,
                    crate::word_as(package),
                    crate::word_as(coord_buffer),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0046_f280,
                crate::forms::components::tes_data_handler_enum_references_close_to_point(
                    e,
                    crate::word_as(handler),
                    crate::word_as(cell),
                    crate::word_as(point),
                    crate::word_as(radius),
                    crate::word_as(coord),
                    crate::word_as(radius),
                    crate::word_as(FIND_BED_CHAIRS_CALLBACK),
                    crate::word_as(actor)
                )
            );
        }
        copy_found_furniture(e, p);
        sort_owned_furniture_first(e, p);
        let time = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(GLOBAL_TIME_DATA))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0x258, time);
    });
}

/// The search radius of [`middle_high_process_find_bed_chairs`].
fn find_bed_chairs_radius(e: &mut Engine, package: u32, location: u32, actor: u32) -> f32 {
    let in_big_cell = |e: &mut Engine| {
        location != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0067_8ca0,
                crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
            )
            .into_ret()
            .i32()
                == 1
            && {
                let cell = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f3e0,
                    crate::forms::methods::package_location_get_loc_cell(
                        e,
                        crate::word_as(location)
                    )
                )
                .addr();
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0042_5fd0,
                    crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
            }
    };
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    )
    .into_ret()
    .u32()
        == 3
    {
        if in_big_cell(e) {
            return e.global::<f32>(FLOAT_MAX);
        }
        let count = typed_call!(
            crate::forms::FAMILY,
            0x0067_6280,
            crate::forms::package_place::location_radius_for(
                e,
                crate::word_as(package),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        return f64::from(count) as f32;
    }
    let (found, radius) = e.with_stack(4, |e, out| {
        e.mem.set_f32(out.addr(), 0.0);
        let found = typed_call!(
            crate::forms::FAMILY,
            0x0067_28a0,
            crate::forms::package::acquire_radius(
                e,
                crate::word_as(package),
                crate::word_as(actor),
                crate::word_as(out.addr())
            )
        )
        .into_ret()
        .bool();
        (found, e.mem.f32(out.addr()))
    });
    if found {
        return radius;
    }
    if in_big_cell(e) {
        return e.global::<f32>(FLOAT_MAX);
    }
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(FURNITURE_SEARCH_SETTING))
    )
    .into_ret()
    .u32();
    e.mem.f32(value)
}

/// Clears the process's furniture list (+0xD0), copies the found list
/// (`011e0424`) into it and clears the found list.
fn copy_found_furniture(e: &mut Engine, p: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(p + 0xd0))
    );
    let mut node = FOUND_FURNITURE_LIST;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(p + 0xd0),
                crate::word_as(slot)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(FOUND_FURNITURE_LIST))
    );
}

/// Bubble-sorts the process's furniture list (+0xD0): where an entry has
/// no owner (`GetOwner` 0) and a later one has, the two swap.
fn sort_owned_furniture_first(e: &mut Engine, p: u32) {
    let mut outer = p + 0xd0;
    let mut remaining = typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(outer))
    )
    .into_ret()
    .i32();
    let mut swapped = true;
    while remaining != 0 && swapped {
        swapped = false;
        let mut inner = outer;
        while inner != 0 {
            let first_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, outer));
            let first = e.mem.u32(first_slot);
            let second_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, inner));
            let second = e.mem.u32(second_slot);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, crate::word_as(first))
            )
            .into_ret()
            .u32()
                == 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(second))
                )
                .into_ret()
                .u32()
                    != 0
            {
                e.with_stack(8, |e, items| {
                    e.mem.set_u32(items.addr(), first);
                    e.mem.set_u32(items.addr() + 4, second);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(outer),
                            crate::word_as(items.addr() + 4)
                        )
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(inner),
                            crate::word_as(items.addr())
                        )
                    );
                });
                swapped = true;
            }
            inner = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, inner));
        }
        outer = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, outer));
        remaining -= 1;
    }
}

// Typed from 009231d0
/// `MiddleHighProcess::ForceWeaponDrawnSheathed` (Xbox PDB), `(draw,
/// bones, animation, actor)`: slot 0x190 of the process gives the weapon
/// bone for `bones`. With a bone: its `0045bc00(0)` node is released when
/// drawing (`00450f90(0)`); for the player the weapon is reparented
/// ([`middle_high_process_reparent_weapon`]); for others, while slot 0x44C
/// or 0x454 is true or slot 0x148 is nonzero the reparent flags (+0xE2,
/// +0xE3 = `draw`) are set (the other case only calls `0042ce10` and
/// `ItemChange::GetObject`: the game tests a local it never writes, so
/// nothing is set); the first node of the list for `bones` (else the
/// actor's node, slot 0x1D0) then gets the `##NifRound` node released
/// or kept (`00450f90`, 0 when the list at +0x118 has a second entry, else
/// 1) and the `##LightOn` node kept. Without a bone and with a weapon
/// change (+0x114) whose object passes `0046e8c0`, the reparent flags are
/// set. For an animation with a blend node (`0084e3a0`) outside the
/// Pipboy menu and whose `004301b0(0)` is not 1, the player plays the group
/// for the weapon (`Actor::GetAnimGroup` then `PlayGroup`), others get slot
/// 0x614 with 0x40; drawing a weapon plays the group `0051f610` of slot
/// 0x148's item (player; others slot 0x614 with 0x100) while an animation
/// with `491040(2)` whose group is 0xE6..=0xEB is blended out otherwise.
/// Then the havok weapon is set (player or when `0042ce10` is true; else
/// slot 0x614 with 0x4000) and the weapon form's idle sound is started or
/// stopped. At last `00884f80` runs on the actor.
pub fn middle_high_process_force_weapon_drawn_sheathed(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    draw: u8,
    bones: u32,
    animation: u32,
    actor: u32,
) {
    let p = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(p))
    );
    let bone = e.vcall(p, 0x190, &args![bones]).u32();
    let mut node = 0;
    if bones != 0 {
        node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, bones));
    }
    if node == 0 {
        node = e.vcall(actor, 0x1d0, &[]).u32();
    }
    if bone != 0 {
        let released = typed_call!(
            crate::multibound::FAMILY,
            0x0045_bc00,
            crate::multibound::getters::node_child(e, crate::word_as(bone), crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        if released != 0 && draw != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(
                    e,
                    crate::word_as(released),
                    crate::word_as(0u32)
                )
            );
        }
        if actor == e.global::<u32>(PLAYER) {
            typed_call!(
                crate::ai::FAMILY,
                0x0092_3960,
                crate::ai::middle_high_process::middle_high_process_reparent_weapon(
                    e,
                    crate::word_as(this),
                    crate::word_as(draw),
                    crate::word_as(bones),
                    crate::word_as(animation),
                    crate::word_as(actor)
                )
            );
        } else {
            let busy = e.vcall(p, 0x44c, &[]).bool()
                || e.vcall(p, 0x148, &[]).u32() != 0
                || e.vcall(p, 0x454, &[]).bool();
            if busy {
                e.mem.set_u8(p + 0xe2, 1);
                e.mem.set_u8(p + 0xe3, draw);
            } else if e.mem.u8(p + 0xe3) != draw {
                let global = e.global::<u32>(SAVE_LOAD_GAME);
                if !typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce10,
                    crate::extra_data::classes::flag_2_of_244(e, crate::word_as(global))
                )
                .into_ret()
                .bool()
                    && word(e, p, 0x114) != 0
                {
                    let change = word(e, p, 0x114);
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
                }
            }
        }
        if node != 0 {
            let round = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(node),
                    crate::word_as(NIF_ROUND_NAME)
                )
            )
            .addr();
            if round != 0 {
                let list = word(e, p, 0x118);
                if list != 0
                    && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) != 0
                {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0045_0f90,
                        crate::scene::trees::set_app_culled(
                            e,
                            crate::word_as(round),
                            crate::word_as(0u32)
                        )
                    );
                } else {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0045_0f90,
                        crate::scene::trees::set_app_culled(
                            e,
                            crate::word_as(round),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
            let light = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(node),
                    crate::word_as(LIGHT_ON_NAME)
                )
            )
            .addr();
            if light != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(light),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    } else if word(e, p, 0x114) != 0 {
        let global = e.global::<u32>(SAVE_LOAD_GAME);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(global))
        );
        let change = word(e, p, 0x114);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
        if form != 0
            && !typed_call!(
                crate::forms::FAMILY,
                0x0046_e8c0,
                crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(form))
            )
            .into_ret()
            .bool()
        {
            e.mem.set_u8(p + 0xe2, 1);
            e.mem.set_u8(p + 0xe3, draw);
        }
    }
    play_drawn_or_sheathed(e, p, draw, animation, actor);
    let global = e.global::<u32>(SAVE_LOAD_GAME);
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(global))
    )
    .into_ret()
    .bool()
        && actor != e.global::<u32>(PLAYER)
    {
        e.vcall(p, 0x614, &args![0x4000u32]);
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_5eb0,
            crate::ai::actor_alert::set_havok_weapon(e, crate::word_as(actor))
        );
    }
    let mut weapon = 0;
    if word(e, p, 0x114) != 0 {
        let change = word(e, p, 0x114);
        weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change));
    }
    if weapon != 0 {
        weapon_idle_sound(e, draw, weapon, actor);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0088_4f80,
        crate::ai::actor_p2_speed::clear_cached_speeds(e, crate::word_as(actor))
    );
}

/// The animation part of [`middle_high_process_force_weapon_drawn_sheathed`]:
/// plays the group for the weapon (or queues slot 0x614) and blends out
/// the animation's third node.
fn play_drawn_or_sheathed(e: &mut Engine, p: u32, draw: u8, animation: u32, actor: u32) {
    let player = e.global::<u32>(PLAYER);
    if animation != 0
        && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, animation)) != 0
        && !e.call(INTERFACE_IS_IN_PIPBOY_MENU, &[]).bool()
        && typed_call!(
            crate::extra_data::FAMILY,
            0x0043_01b0,
            crate::extra_data::objects::sequence_word(
                e,
                crate::word_as(animation),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u16()
            != 1
    {
        if actor == player {
            let weapon = word(e, p, 0x114);
            let (kind, unarmed) = if draw != 0 {
                (weapon, u32::from(weapon == 0))
            } else {
                (u32::MAX, 0)
            };
            let group = typed_call!(
                crate::ai::FAMILY,
                0x0089_7910,
                crate::ai::actor_p3::actor_get_anim_group(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0u32),
                    crate::word_as(kind),
                    crate::word_as(unarmed),
                    crate::word_as(animation)
                )
            )
            .into_ret()
            .u16();
            typed_call!(
                crate::animation::FAMILY,
                0x0049_4740,
                crate::animation::anim_object::play_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(u32::from(group)),
                    crate::word_as(1u32),
                    crate::word_as(u32::MAX),
                    crate::word_as(u32::MAX)
                )
            );
        } else {
            e.vcall(p, 0x614, &args![0x40u32]);
        }
    }
    if draw != 0
        && e.vcall(p, 0x148, &[]).u32() != 0
        && animation != 0
        && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, animation)) != 0
        && !(e.call(INTERFACE_IS_IN_PIPBOY_MENU, &[]).bool() && {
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
            animation != first
        })
    {
        let item = e.vcall(p, 0x148, &[]).u32();
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let group_kind = typed_call!(
            crate::forms::FAMILY,
            0x0051_f610,
            crate::forms::unplaced_a_005::weapons::byte_at_101(e, crate::word_as(form))
        )
        .into_ret()
        .u32();
        if group_kind != 0xff {
            if actor == player {
                let weapon = word(e, p, 0x114);
                let group = typed_call!(
                    crate::ai::FAMILY,
                    0x0089_7910,
                    crate::ai::actor_p3::actor_get_anim_group(
                        e,
                        crate::word_as(actor),
                        crate::word_as(group_kind),
                        crate::word_as(weapon),
                        crate::word_as(0u32),
                        crate::word_as(animation)
                    )
                )
                .into_ret()
                .u16();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_4740,
                    crate::animation::anim_object::play_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(u32::from(group)),
                        crate::word_as(1u32),
                        crate::word_as(u32::MAX),
                        crate::word_as(u32::MAX)
                    )
                );
            } else {
                e.vcall(p, 0x614, &args![0x100u32]);
            }
        }
    } else if (draw == 0 || e.vcall(p, 0x148, &[]).u32() == 0)
        && animation != 0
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
        let node = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(2u32)
            )
        )
        .addr();
        let kind = node_group(e, node);
        if (0xe6..=0xeb).contains(&kind) {
            typed_call!(
                crate::animation::FAMILY,
                0x0049_94f0,
                crate::animation::clear::blend_out(
                    e,
                    crate::word_as(animation),
                    crate::word_as(2u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

/// `005f2420(0048f7f0(node))`, the animation group of a node, as the signed
/// value the game compares.
fn node_group(e: &mut Engine, node: u32) -> i32 {
    let sequence = typed_call!(
        crate::animation::FAMILY,
        0x0048_f7f0,
        crate::animation::anim_object::sequence_group(e, crate::word_as(node))
    )
    .addr();
    typed_call!(
        crate::animation::FAMILY,
        0x005f_2420,
        crate::animation::anim_group::kind(e, crate::word_as(sequence))
    )
    .into_ret()
    .i32()
}

/// The weapon form's idle sound of
/// [`middle_high_process_force_weapon_drawn_sheathed`]: the sound handle
/// kept in the actor's extra list is created when missing (flags from the
/// weapon's sound `005e39b0`, 0x240000 for the player or 0 for others,
/// 0x40000 flipped while the player is in third person, `00524d10`), then started
/// when drawing (unless playing) or stopped when sheathing (if playing)
/// and stored back (`ExtraDataList::SetWeaponIdleSound`).
fn weapon_idle_sound(e: &mut Engine, draw: u8, weapon: u32, actor: u32) {
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_2500,
        crate::forms::unplaced_a_005::weapons::word_at_234(e, crate::word_as(weapon))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let sound_form = typed_call!(
        crate::forms::FAMILY,
        0x0052_2500,
        crate::forms::unplaced_a_005::weapons::word_at_234(e, crate::word_as(weapon))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(
            e,
            crate::word_as(sound_form)
        )
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    // The game's frame from `EBP-0x78`: the 12-byte temporary handle, the 0x24-byte record
    // `004e75d0` copies nine words into (`EBP-0x6c`, 009237e4), the two flag words
    // (`EBP-0x48`, `EBP-0x44`, kept in registers here) and the sound handle (`EBP-0x40`).
    e.with_stack(0x44, |e, locals| {
        let temporary = locals.addr();
        let record_buffer = locals.addr() + 0xc;
        let handle = locals.addr() + 0x38;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_89c0,
            crate::extra_data::access::weapon_idle_sound(
                e,
                crate::word_as(list),
                crate::word_as(handle)
            )
        );
        if !typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
        )
        .into_ret()
        .bool()
        {
            let sound_form = typed_call!(
                crate::forms::FAMILY,
                0x0052_2500,
                crate::forms::unplaced_a_005::weapons::word_at_234(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32();
            let record = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_75d0,
                crate::cell_refs::reference_updates::copy_water_matrix(
                    e,
                    crate::word_as(sound_form),
                    crate::word_as(record_buffer)
                )
            )
            .into_ret()
            .u32();
            let base = e.mem.u32(record + 4);
            let base_flags = typed_call!(
                crate::forms::FAMILY,
                0x005e_39b0,
                crate::forms::run_005e::map_sound_flags(e, crate::word_as(base))
            )
            .into_ret()
            .u32();
            let mut flags = if actor != e.global::<u32>(PLAYER) {
                0
            } else {
                0x0024_0000
            };
            {
                let player = e.global::<u32>(PLAYER);
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4d10,
                    crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
                )
                .into_ret()
                .bool()
                {
                    flags ^= 0x0004_0000;
                }
            }
            let sound_form = typed_call!(
                crate::forms::FAMILY,
                0x0052_2500,
                crate::forms::unplaced_a_005::weapons::word_at_234(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32();
            let named_form = typed_call!(
                crate::forms::FAMILY,
                0x0052_2500,
                crate::forms::unplaced_a_005::weapons::word_at_234(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x0051_1840,
                crate::dispatch::forward::forward_to_member_get_location_name(
                    e,
                    crate::word_as(named_form)
                )
            )
            .into_ret()
            .u32();
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            let created = e
                .call(
                    AUDIO_GET_SOUND_HANDLE_BY_FILENAME,
                    &args![audio, temporary, name, base_flags | 2 | flags, sound_form],
                )
                .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(created)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
            e.call(SOUND_HANDLE_SET_BYTE_4, &args![handle, 1u32]);
            let follow = e.vcall(actor, 0x1d0, &[]).u32();
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8f20,
                crate::bs_audio::handle::set_object_to_follow(
                    e,
                    crate::word_as(handle),
                    crate::word_as(follow)
                )
            );
            let at = e.vcall(actor, 0x1f4, &[]).u32();
            typed_call!(
                crate::magic::FAMILY,
                0x0068_a7d0,
                crate::magic::methods::bstempeffectparticle_invoke_bs_sound_handle_set_position(
                    e,
                    crate::word_as(handle),
                    crate::word_as(at)
                )
            );
        }
        let playing = typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8930,
            crate::bs_audio::handle::is_playing(e, crate::word_as(handle))
        )
        .into_ret()
        .bool();
        if draw != 0 && !playing {
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
            );
        } else if draw == 0 && playing {
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88f0,
                crate::bs_audio::handle::stop(e, crate::word_as(handle))
            );
        }
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a3e0,
            crate::extra_data::access::set_weapon_idle_sound(
                e,
                crate::word_as(list),
                crate::word_as(handle)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

// Typed from 00923960
/// `MiddleHighProcess::ReparentWeapon` (Xbox PDB), `(equip, bones,
/// animation, actor)`: without an animation (or one without data) nothing
/// happens. The weapon bone comes from slot 0x190 `(bones)`; a node
/// (`491040(4)`) whose group kind `0048f7f0` / `005f2420` indexes the table
/// at `011977e4` (stride 0x24) with 8, or 7, stops the function. Unless
/// that kind is 0x18 or 0x19 the group of `Actor::GetAnimGroup(kind =
/// 0x18 when equipping else 0x17)` is played when its type is that kind
/// (and slot 0x3EC runs for 0x18). Without a node the missing animation is
/// logged. With one: a dead actor updates its animation once; the bone list
/// gives the node to reparent to (else the actor's node, slot 0x1D0; slot
/// 0x160 creates the weapon bone first when the weapon change (+0x114) has
/// none); the node found with the name `00671d10` gives through slot 0xDC
/// `(bone, 1)`, followed by `SetHavokWeapon`, or a message that the
/// animation has no `prn:` to reparent the bone.
pub fn middle_high_process_reparent_weapon(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    equip: u8,
    bones: u32,
    animation: u32,
    actor: u32,
) {
    let p = this.addr();
    if animation == 0
        || typed_call!(
            crate::animation::FAMILY,
            0x0049_6940,
            crate::animation::helpers::manager_of(e, crate::word_as(animation))
        )
        .into_ret()
        .u32()
            == 0
    {
        return;
    }
    let mut bone = e.vcall(p, 0x190, &args![bones]).u32();
    let mut node = typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            crate::word_as(4u32)
        )
    )
    .addr();
    let kind: u32 = if equip != 0 { 0x18 } else { 0x17 };
    if node != 0 {
        let group = node_group(e, node);
        if e.mem
            .u32(GROUP_TYPE_TABLE.wrapping_add((group as u32).wrapping_mul(0x24)))
            == 8
        {
            return;
        }
        let group = node_group(e, node);
        if e.mem
            .u32(GROUP_TYPE_TABLE.wrapping_add((group as u32).wrapping_mul(0x24)))
            == 7
        {
            return;
        }
    }
    let already_playing =
        node != 0 && { node_group(e, node) == 0x18 || node_group(e, node) == 0x19 };
    if !already_playing {
        let weapon = word(e, p, 0x114);
        let id = typed_call!(
            crate::ai::FAMILY,
            0x0089_7910,
            crate::ai::actor_p3::actor_get_anim_group(
                e,
                crate::word_as(actor),
                crate::word_as(kind),
                crate::word_as(weapon),
                crate::word_as(u32::from(weapon == 0)),
                crate::word_as(animation)
            )
        )
        .into_ret()
        .u16();
        if typed_call!(
            crate::animation::FAMILY,
            0x005f_2440,
            crate::animation::anim_group::type_of(e, crate::word_as(u32::from(id)))
        )
        .into_ret()
        .u32()
            == kind
        {
            node = typed_call!(
                crate::animation::FAMILY,
                0x0049_4740,
                crate::animation::anim_object::play_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(u32::from(id)),
                    crate::word_as(1u32),
                    crate::word_as(u32::MAX),
                    crate::word_as(u32::MAX)
                )
            )
            .into_ret()
            .u32();
            if kind == 0x18 {
                e.vcall(p, 0x3ec, &args![0u32, node]);
            }
        }
    }
    if node == 0 {
        let name = if word(e, p, 0x114) != 0 {
            let change = word(e, p, 0x114);
            typed_call!(
                crate::forms::FAMILY,
                0x004b_e2d0,
                crate::forms::operations::item_change_get_full_name(e, crate::word_as(change))
            )
            .into_ret()
            .u32()
        } else {
            NONE_NAME
        };
        let kind_name = if equip != 0 { EQUIP_NAME } else { HOLSTER_NAME };
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
        let actor_name = e.vcall(actor, 0x130, &[]).u32();
        e.call(
            SCRIPT_LOG_005B5E40,
            &args![
                MISSING_WEAPON_ANIMATION_MESSAGE,
                kind_name,
                actor_name,
                form_id,
                name
            ],
        );
        return;
    }
    if typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_22c0,
        crate::refr_3d::queries::tes_object_refr_is_dead(
            e,
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .bool()
    {
        let time = typed_call!(
            crate::forms::FAMILY,
            0x0050_8100,
            crate::forms::fields::read_f32_at_30(e, crate::word_as(node))
        )
        .into_ret()
        .f64() as f32;
        typed_call!(
            crate::ai::FAMILY,
            0x0098_adb0,
            crate::ai::fields::combatgroup_write_f32_at_48(
                e,
                crate::word_as(node),
                crate::word_as(x87_quiet(time).to_bits())
            )
        );
        let time = typed_call!(
            crate::forms::FAMILY,
            0x0050_8100,
            crate::forms::fields::read_f32_at_30(e, crate::word_as(node))
        )
        .into_ret()
        .f64() as f32;
        typed_call!(
            crate::animation::FAMILY,
            0x0049_1180,
            crate::animation::anim_object::update(
                e,
                crate::word_as(animation),
                crate::word_as(actor),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(x87_quiet(time).to_bits())
            )
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0049_3900,
            crate::animation::anim_object::update_movement(
                e,
                crate::word_as(animation),
                crate::word_as(actor)
            )
        );
    }
    let mut target = if bones == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, bones))
    };
    if target == 0 {
        target = e.vcall(actor, 0x1d0, &[]).u32();
    }
    if target != 0 && bone == 0 && word(e, p, 0x114) != 0 {
        let weapon = word(e, p, 0x114);
        e.vcall(p, 0x160, &args![weapon, target, 0u32]);
        bone = e.vcall(p, 0x190, &args![bones]).u32();
    }
    let sequence = typed_call!(
        crate::animation::FAMILY,
        0x0048_f7f0,
        crate::animation::anim_object::sequence_group(e, crate::word_as(node))
    )
    .addr();
    let name = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, sequence));
    let found = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(target),
            crate::word_as(name)
        )
    )
    .addr();
    if found != 0 {
        e.vcall(found, 0xdc, &args![bone, 1u32]);
        typed_call!(
            crate::ai::FAMILY,
            0x008a_5eb0,
            crate::ai::actor_alert::set_havok_weapon(e, crate::word_as(actor))
        );
    } else {
        let first = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(first))
        )
        .into_ret()
        .u32();
        e.call(SCRIPT_LOG_005B5E40, &args![MISSING_PRN_MESSAGE, text]);
    }
}

// Typed from 00923c60
/// `MiddleHighProcess::ClearCurrentDataforProcess` (Xbox PDB): resets the
/// process for `actor`: +0x22A is 2, slots 0x118 `(0)`, 0x120 `(1)` and
/// 0x12C `(0)` (the target) run, the reservation is cleared (`00914b40`,
/// `0090ac20(0)`), +0x164 and the acquire object (+0x64, deleted with
/// `007b3fa0(1)`) are cleared, the actor's look-at target is cleared
/// (`008b3d30`, `005ce9d0(0)`), slot 0x434 `(0)` runs, +0x189 is cleared
/// and every object of the list at +0x5C is deleted and removed. Then
/// +0x194, +0x19C and +0x19D are cleared, the lists at +0xD0 and +0x6C
/// emptied and +0x44 cleared. An actor whose slot 0x214 answers 0 with a
/// furniture reference (slot 0x4C8) leaves it (slot 0x84). Slot 0x654
/// `(1)` runs last.
pub fn middle_high_process_clear_current_data_for_process(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    e.mem.set_u16(p + 0x22a, 2);
    e.vcall(p, 0x118, &args![0u32]);
    e.vcall(p, 0x120, &args![1u32]);
    e.vcall(p, 0x12c, &args![0u32]);
    e.vcall(p, 0x4a0, &[]);
    typed_call!(
        crate::ai::FAMILY,
        0x0091_4b40,
        crate::ai::operations::middle_high_process_clear_reservation(e, crate::word_as(p))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0090_ac20,
        crate::ai::low_process::set_flag_40(e, crate::word_as(p), crate::word_as(0u32))
    );
    e.mem.set_u32(p + 0x164, 0);
    let acquire = word(e, p, 0x64);
    if acquire != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(
                e,
                crate::word_as(acquire),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u32(p + 0x64, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x008b_3d30,
        crate::ai::actor_pathing::clear_look_at_target(e, crate::word_as(actor))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_e9d0,
        crate::scripts::fields::tesscriptfunctions_write_u8_at_125_2(
            e,
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    );
    e.vcall(p, 0x434, &args![0u32]);
    e.mem.set_u8(p + 0x189, 0);
    while !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x5c)
    ) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x5c));
        let item = e.mem.u32(slot);
        if item != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(
                    e,
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            );
        }
        e.with_stack(4, |e, removed| {
            e.mem.set_u32(removed.addr(), item);
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(p + 0x5c),
                    crate::word_as(removed.addr())
                )
            );
        });
    }
    e.mem.set_u32(p + 0x194, 0);
    e.mem.set_u8(p + 0x19c, 0);
    e.mem.set_u8(p + 0x19d, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(p + 0xd0))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(p + 0x6c))
    );
    e.mem.set_u32(p + 0x44, 0);
    if e.vcall(actor, 0x214, &[]).u32() == 0 && e.vcall(p, 0x4c8, &[]).u32() != 0 {
        e.vcall(p, 0x84, &args![actor]);
    }
    e.vcall(p, 0x654, &args![1u32]);
}

// Typed from 00923e40
/// `MiddleHighProcess::GetLocationForPackage` (Xbox PDB), `(actor,
/// package, other)`: the reference the package's location (`00672dd0`
/// when `other`, else the package's own, `0055b980`) stands for. Nothing
/// (0) without a package or location. A type 0 location gives its
/// reference (`0067f390`); type 6 gives `00569b80` of the actor. For a
/// generic location (`0067f970`) while the list at +0x6C is empty the
/// references close to the actor (search radius from `GetAcquireRadius`
/// or the float setting at `011cdebc`; type 4 and 5 locations store their
/// object or object type at +0x88 / +0x8C during the search) are collected
/// by the callback `0090e660` into the list at +0x7C, which is moved to the
/// list at +0x6C; the first entry of that list is then taken and removed
/// (`0063f7b0`) as the result.
pub fn middle_high_process_get_location_for_package(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    package: u32,
    other: u8,
) -> u32 {
    let p = this.addr();
    if package == 0 {
        return 0;
    }
    let mut result = 0;
    let location = if other != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0067_2dd0,
            crate::forms::package::second_location(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
    } else {
        typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
    };
    if location == 0 {
        return result;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0067_8ca0,
        crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
    )
    .into_ret()
    .i32()
        == 0
    {
        result = typed_call!(
            crate::ai_queries::FAMILY,
            0x0067_f390,
            crate::ai_queries::queries::location_reference(e, crate::word_as(location))
        )
        .into_ret()
        .u32();
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0067_8ca0,
        crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
    )
    .into_ret()
    .i32()
        == 6
    {
        return typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9b80,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
    }
    if !typed_call!(
        crate::forms::FAMILY,
        0x0067_f970,
        crate::forms::operations::package_location_is_location_generic(e, crate::word_as(location))
    )
    .into_ret()
    .bool()
    {
        return result;
    }
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x6c)
    ) {
        collect_locations_near_actor(e, p, actor, package, location);
    }
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x6c)
    ) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x6c));
        result = e.mem.u32(slot);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(p + 0x6c))
        );
    }
    result
}

/// The search of [`middle_high_process_get_location_for_package`].
fn collect_locations_near_actor(e: &mut Engine, p: u32, actor: u32, package: u32, location: u32) {
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let at = e.vcall(actor, 0x1f4, &[]).u32();
    e.with_stack(16, |e, locals| {
        let point = locals.addr();
        let radius_out = locals.addr() + 12;
        for offset in [0u32, 4, 8] {
            let value = e.mem.u32(at + offset);
            e.mem.set_u32(point + offset, value);
        }
        match typed_call!(
            crate::forms::FAMILY,
            0x0067_8ca0,
            crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
        )
        .into_ret()
        .i32()
        {
            4 => {
                let object = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f430,
                    crate::forms::methods::package_location_get_loc_object(
                        e,
                        crate::word_as(location)
                    )
                )
                .addr();
                e.mem.set_u32(p + 0x88, object);
                e.mem.set_u32(p + 0x8c, 0);
            }
            5 => {
                e.mem.set_u32(p + 0x88, 0);
                let object_type = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f480,
                    crate::forms::methods::package_location_get_loc_object_type(
                        e,
                        crate::word_as(location)
                    )
                )
                .into_ret()
                .u32();
                e.mem.set_u32(p + 0x8c, object_type);
            }
            _ => {}
        }
        e.mem.set_f32(radius_out, 0.0);
        let found = typed_call!(
            crate::forms::FAMILY,
            0x0067_28a0,
            crate::forms::package::acquire_radius(
                e,
                crate::word_as(package),
                crate::word_as(actor),
                crate::word_as(radius_out)
            )
        )
        .into_ret()
        .bool();
        let radius = if found {
            e.mem.f32(radius_out)
        } else {
            let value = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(LOCATION_SEARCH_SETTING)
                )
            )
            .into_ret()
            .u32();
            x87_quiet(e.mem.f32(value))
        };
        let radius = radius.to_bits();
        let handler = e.global::<u32>(DATA_HANDLER);
        let again = e.vcall(actor, 0x1f4, &[]).u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0046_f280,
            crate::forms::components::tes_data_handler_enum_references_close_to_point(
                e,
                crate::word_as(handler),
                crate::word_as(cell),
                crate::word_as(point),
                crate::word_as(radius),
                crate::word_as(again),
                crate::word_as(radius),
                crate::word_as(LOCATION_SEARCH_CALLBACK),
                crate::word_as(actor)
            )
        );
        e.mem.set_u32(p + 0x8c, 0);
        e.mem.set_u32(p + 0x88, 0);
        let source = p + 0x7c;
        loop {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, source));
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, source));
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(p + 0x6c),
                    crate::word_as(slot)
                )
            );
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(source))
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(source))
        );
    });
}

/// The save version byte (`008df040`) of the save/load singleton.
fn save_version(e: &mut Engine) -> u32 {
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    u32::from(
        typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save))
        )
        .into_ret()
        .u8(),
    )
}

// Typed from 00924220
/// `MiddleHighProcess::GetSaveSize` (Xbox PDB), `(flags, reference)`: the
/// size `MiddleLowProcess::GetSaveSize` gives plus the fields
/// [`middle_high_process_save_game`] writes (6 more bytes when the save
/// uses blocks (`00862110`); the rest by save version: 5 bytes from
/// version 0x34, 4 from 0x4D, 1 from 0x45, 2 from 0x49, 6 plus 4 per
/// entry of the list at +0xC8 from 0x65, 1 from 0x6D, 4 from 0x71) and,
/// for flags with 0x10000000, the animation's `0049aa20` size. When the
/// debug byte at `011de4e8` is set the size is logged. The sum wraps as
/// 16 bits.
pub fn middle_high_process_get_save_size(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    flags: u32,
    reference: u32,
) -> u16 {
    let p = this.addr();
    let actor = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(reference),
            crate::word_as(0u32),
            crate::word_as(TYPE_MOBILE_OBJECT),
            crate::word_as(TYPE_ACTOR),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let mut total = typed_call!(
        crate::ai::FAMILY,
        0x0092_e420,
        crate::ai::middle_low_process::get_save_size(
            e,
            crate::word_as(p),
            crate::word_as(flags),
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u16();
    let mark = total;
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    if typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save)
        )
    )
    .into_ret()
    .bool()
    {
        total = total.wrapping_add(6);
    }
    total = total.wrapping_add(2);
    if save_version(e) >= 0x34 {
        total = total.wrapping_add(5);
    }
    if save_version(e) >= 0x4d {
        total = total.wrapping_add(4);
    }
    total = total.wrapping_add(0x31);
    if flags & 0x1000_0000 != 0 {
        let animation = word(e, p, 0x1c0);
        let size = typed_call!(
            crate::animation::FAMILY,
            0x0049_aa20,
            crate::animation::save_game::fn_0049aa20(
                e,
                crate::word_as(reference),
                crate::word_as(animation)
            )
        )
        .into_ret()
        .u16();
        total = total.wrapping_add(size);
    }
    total = total.wrapping_add(8);
    let effects = word(e, p, 0x1b8);
    let size = typed_call!(
        crate::magic::FAMILY,
        0x0080_5a00,
        crate::magic::active_effect::fn_00805a00(e, crate::word_as(effects), crate::word_as(actor))
    )
    .into_ret()
    .u16();
    total = total.wrapping_add(size);
    if save_version(e) >= 0x45 {
        total = total.wrapping_add(1);
    }
    if save_version(e) >= 0x49 {
        total = total.wrapping_add(2);
    }
    if save_version(e) >= 0x65 {
        total = total.wrapping_add(6);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(p + 0xc8))
        )
        .into_ret()
        .u32();
        total = total.wrapping_add(count.wrapping_mul(4) as u16);
    }
    if save_version(e) >= 0x6d {
        total = total.wrapping_add(1);
    }
    if save_version(e) >= 0x71 {
        total = total.wrapping_add(4);
    }
    let debug = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_DEBUG_OBJECT))
    )
    .into_ret()
    .u32();
    if e.mem.u8(debug) != 0 {
        let used = u32::from(total).wrapping_sub(u32::from(mark));
        log_save_size(e, SAVE_SIZE_MESSAGES_GET, 0x1b89, used);
    }
    total
}

/// The size log of the save functions: with a form being saved
/// (`004fd3e0`) the message `with_form` gets `(used, form id, name, form
/// flags, line, file)`, else `without_form` gets `(used, line, file)`.
fn log_save_size(e: &mut Engine, messages: (u32, u32), line: u32, used: u32) {
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    let current = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(save))
    )
    .into_ret()
    .u32();
    if current != 0 {
        let id = e.mem.u32(current);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        let flags = e.mem.u32(current + 5);
        let name = e.vcall(form, 0x130, &[]).u32();
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words messages.0, used, id, name, flags, line, SOURCE_FILE);
    } else {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words messages.1, used, line, SOURCE_FILE);
    }
}

/// Writes `size` bytes at `data` to the save (`008579b0`).
fn save_bytes(e: &mut Engine, data: u32, size: u32) {
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(save),
            crate::word_as(data),
            crate::word_as(size)
        )
    );
}

/// Writes the form id `value` to the save through the numeric id table
/// (`00857a10`); `value` is the address of a local holding the id.
fn save_id(e: &mut Engine, value: u32) {
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_7a10,
        crate::forms::record_streams::tes_save_load_game_save_numeric_id(
            e,
            crate::word_as(save),
            crate::word_as(value),
            crate::word_as(4u32)
        )
    );
}

/// Saves the id `getter` finds for `object` (0 for no object).
fn save_form_id(e: &mut Engine, object: u32, getter: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        if object != 0 {
            let id = e.call(getter, &args![object]).u32();
            e.mem.set_u32(local.addr(), id);
        }
        save_id(e, local.addr());
    });
}

// Typed from 00924560
/// `MiddleHighProcess::SaveGame` (Xbox PDB), `(flags, reference)`: after
/// `MiddleLowProcess::SaveGame` the process fields are written to the
/// save: a `BLOK` marker with a size placeholder when the save uses blocks
/// (`00862110`), the bytes at +0x134 and +0x135, by save version 0x34 the
/// bytes +0x168 and +0x170 (4), 0x4D +0x174 (4), the form ids of +0x158
/// and +0x140, +0x108 (4), +0x1DA, +0xFC (12), +0xDC (4), +0x13D and
/// +0x144, the marker heading, +0x156 and the point +0x148, +0x13C, the
/// animation (flags with 0x10000000: `0049aa80`), the form ids of +0x160
/// and +0x1BC, the effects (`00805b40`), then by version 0x45 +0xE0, 0x49
/// +0x188 and +0x189, 0x65 +0xD8 (4) and a counted list of ids (+0xC8),
/// 0x6D +0x18B, 0x71 the id of +0x164. When the debug byte at `011de4e8`
/// is set the size is logged; with blocks the block size is patched in
/// (a size above 0xFFFF is reported).
pub fn middle_high_process_save_game(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    flags: u32,
    reference: u32,
) {
    let p = this.addr();
    let actor = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(reference),
            crate::word_as(0u32),
            crate::word_as(TYPE_MOBILE_OBJECT),
            crate::word_as(TYPE_ACTOR),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0092_e560,
        crate::ai::middle_low_process::save_game(
            e,
            crate::word_as(p),
            crate::word_as(flags),
            crate::word_as(reference)
        )
    );
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    let mut start = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(save))
    )
    .into_ret()
    .u32();
    let debug = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_DEBUG_OBJECT))
    )
    .into_ret()
    .u32();
    if e.mem.u8(debug) != 0 {
        let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
        start = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        )
        .into_ret()
        .u32();
    }
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    let uses_blocks = typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save)
        )
    )
    .into_ret()
    .bool();
    let mut block_size = 0;
    e.with_stack(8, |e, locals| {
        if uses_blocks {
            e.mem.set_u32(locals.addr(), 0x424c_4f4b);
            save_bytes(e, locals.addr(), 4);
            let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
            block_size = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            )
            .into_ret()
            .u32();
            e.mem.set_u16(locals.addr() + 4, 0);
            save_bytes(e, locals.addr() + 4, 2);
        }
    });
    save_bytes(e, p + 0x134, 1);
    save_bytes(e, p + 0x135, 1);
    if save_version(e) >= 0x34 {
        save_bytes(e, p + 0x168, 1);
        save_bytes(e, p + 0x170, 4);
    }
    if save_version(e) >= 0x4d {
        save_bytes(e, p + 0x174, 4);
    }
    save_form_id(e, word(e, p, 0x158), WORD_C);
    save_bytes(e, p + 0x108, 4);
    save_bytes(e, p + 0x1da, 1);
    save_bytes(e, p + 0xfc, 0xc);
    save_bytes(e, p + 0xdc, 4);
    save_bytes(e, p + 0x13d, 1);
    save_bytes(e, p + 0x144, 1);
    save_form_id(e, word(e, p, 0x140), WORD_C);
    save_marker(e, p);
    save_bytes(e, p + 0x13c, 1);
    if flags & 0x1000_0000 != 0 {
        let animation = word(e, p, 0x1c0);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_aa80,
            crate::animation::save_game::animation_save_animation(
                e,
                crate::word_as(reference),
                crate::word_as(animation)
            )
        );
    }
    save_form_id(e, word(e, p, 0x160), MAGIC_ITEM_FORM_ID);
    save_form_id(e, word(e, p, 0x1bc), MAGIC_TARGET_FORM_ID);
    let effects = word(e, p, 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_5b40,
        crate::magic::active_effect::fn_00805b40(e, crate::word_as(effects), crate::word_as(actor))
    );
    if save_version(e) >= 0x45 {
        save_bytes(e, p + 0xe0, 1);
    }
    if save_version(e) >= 0x49 {
        save_bytes(e, p + 0x188, 1);
        save_bytes(e, p + 0x189, 1);
    }
    if save_version(e) >= 0x65 {
        save_counted_ids(e, p);
    }
    if save_version(e) >= 0x6d {
        save_bytes(e, p + 0x18b, 1);
    }
    if save_version(e) >= 0x71 {
        save_form_id(e, word(e, p, 0x164), MAGIC_ITEM_FORM_ID);
    }
    let debug = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_DEBUG_OBJECT))
    )
    .into_ret()
    .u32();
    if e.mem.u8(debug) != 0 {
        let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
        let end = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        )
        .into_ret()
        .u32();
        log_save_size(e, SAVE_SIZE_MESSAGES_SAVE, 0x1c11, end.wrapping_sub(start));
    }
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    if typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save)
        )
    )
    .into_ret()
    .bool()
    {
        let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
        let end = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        )
        .into_ret()
        .u32();
        if end > block_size.wrapping_add(0xffff) {
            e.call(
                SCRIPT_LOG_005B5E40,
                &args![SAVE_BLOCK_TOO_BIG_MESSAGE, SOURCE_FILE, 0x1c11u32],
            );
        }
        e.mem
            .set_u16(block_size, end.wrapping_sub(block_size) as u16);
    }
}

/// The marker part of [`middle_high_process_save_game`]: the heading
/// (`00568650`, 4 bytes), the byte at +0x156 and the 12 bytes at +0x148.
fn save_marker(e: &mut Engine, p: u32) {
    e.with_stack(20, |e, locals| {
        let heading = locals.addr();
        let flag = locals.addr() + 4;
        let point = locals.addr() + 8;
        let value = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8650,
            crate::cell_refs::reference_updates::tesobjectrefr_get_offset(
                e,
                crate::word_as(p + 0x148)
            )
        )
        .into_ret()
        .f64() as f32;
        e.mem.set_f32(heading, value);
        let byte = e.mem.u8(p + 0x156);
        e.mem.set_u8(flag, byte);
        for offset in [0u32, 4, 8] {
            let word = e.mem.u32(p + 0x148 + offset);
            e.mem.set_u32(point + offset, word);
        }
        save_bytes(e, heading, 4);
        save_bytes(e, flag, 1);
        save_bytes(e, point, 0xc);
    });
}

/// The counted id list of [`middle_high_process_save_game`] (version
/// 0x65): +0xD8 (4 bytes), a 16-bit count patched in after the entries
/// of the list at +0xC8 are written as form ids.
fn save_counted_ids(e: &mut Engine, p: u32) {
    save_bytes(e, p + 0xd8, 4);
    let mut count: u16 = 0;
    let save = e.global::<u32>(TES_SAVE_LOAD_GAME);
    let place = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(save))
    )
    .into_ret()
    .u32();
    e.with_stack(4, |e, local| {
        e.mem.set_u16(local.addr(), 0);
        save_bytes(e, local.addr(), 2);
    });
    let mut node = p + 0xc8;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        save_form_id(e, item, WORD_C);
        count = count.wrapping_add(1);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.mem.set_u16(place, count);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0091_3a20, fn_00913a20(Ptr<QueuedItem>, u32) -> bool),
        entry!(0x0091_3e80, queued_item_load_game(Ptr<QueuedItem>, u32)),
        entry!(
            0x0091_3fe0,
            fn_00913fe0(Ptr<MiddleHighProcess>) -> Ptr<MiddleHighProcess>
        ),
        entry!(
            0x0091_4610,
            middle_high_process_destructor(Ptr<MiddleHighProcess>)
        ),
        entry!(
            0x0091_4c60,
            middle_high_process_middle_high_copy(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_54b0,
            middle_high_process_resolve_equipment_queue(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_57e0,
            middle_high_process_is_item_queued(Ptr<MiddleHighProcess>, u32, u32, u8) -> bool
        ),
        entry!(
            0x0091_5870,
            middle_high_process_remove_queued_item(Ptr<MiddleHighProcess>, u32, u32)
        ),
        entry!(
            0x0091_5950,
            middle_high_process_add_queued_item(
                Ptr<MiddleHighProcess>,
                u32,
                u8,
                u32,
                i32,
                u32,
                u8,
                u8,
                u32,
                u8,
                u8,
                u8,
            )
        ),
        entry!(
            0x0091_5ae0,
            middle_high_process_remove_all_queued_items(Ptr<MiddleHighProcess>)
        ),
        entry!(
            0x0091_5bc0,
            middle_high_process_process_remove_worn(Ptr<MiddleHighProcess>, u32, u8, u8)
        ),
        entry!(
            0x0091_5f10,
            middle_high_process_process_activate(Ptr<MiddleHighProcess>, u32, u8) -> bool
        ),
        entry!(
            0x0091_6880,
            middle_high_process_enter_combat(
                Ptr<MiddleHighProcess>,
                u32,
                u32,
                u8,
                u8,
                u32,
                u8,
                u8,
                u8,
                u8,
                u8,
                u8,
                u8,
                u32,
            ) -> bool
        ),
        entry!(
            0x0091_6df0,
            middle_high_process_process_escort(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_77d0,
            middle_high_process_process_sleep(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_7a70,
            middle_high_process_process_eat(Ptr<MiddleHighProcess>, u32, u32)
        ),
        entry!(
            0x0091_7df0,
            middle_high_process_checkfor_new_package(Ptr<MiddleHighProcess>, u32, u8) -> bool
        ),
        entry!(
            0x0091_8120,
            middle_high_process_process_pursue(Ptr<MiddleHighProcess>, u32, u32, u32, u32)
        ),
        entry!(
            0x0091_8600,
            middle_high_process_process_flee_non_combat(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_8860,
            middle_high_process_process_flee(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_8ee0,
            middle_high_process_process_follow(Ptr<MiddleHighProcess>, u32, u8, u32, u32)
        ),
        entry!(
            0x0091_9320,
            middle_high_process_process_travel(Ptr<MiddleHighProcess>, u32, u8, u8, u32, u32)
        ),
        entry!(
            0x0091_9f60,
            middle_high_process_update(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_ae00,
            middle_high_process_set_target_data(Ptr<MiddleHighProcess>, u32, u32, u32) -> u32
        ),
        entry!(0x0091_b580, fn_0091b580(Ptr<MiddleHighProcess>)),
        entry!(0x0091_b640, fn_0091b640(Ptr<MiddleHighProcess>)),
        entry!(
            0x0091_b700,
            middle_high_process_evaluate_order_acquire_list(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_bc60,
            middle_high_process_update_ov2(Ptr<MiddleHighProcess>, u32, f32)
        ),
        entry!(
            0x0091_c810,
            fn_0091c810(Ptr<MiddleHighProcess>, u32) -> bool
        ),
        entry!(
            0x0091_d3c0,
            middle_high_process_process_follow_one_hour(
                Ptr<MiddleHighProcess>,
                u32,
                u32,
                u8,
            ) -> bool
        ),
        entry!(
            0x0091_d810,
            middle_high_process_process_activate_one_hour(Ptr<MiddleHighProcess>, u32) -> bool
        ),
        entry!(
            0x0091_db40,
            middle_high_process_process_combat(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_ded0,
            middle_high_process_process_alarm(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_e100,
            middle_high_process_set_current_weapon(Ptr<MiddleHighProcess>, u32, u32, u8) -> bool
        ),
        entry!(
            0x0091_f130,
            middle_high_process_process_acquire(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_f6c0,
            middle_high_process_process_buy_object(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0091_fee0,
            middle_high_process_knock_explosion(Ptr<MiddleHighProcess>, u32, u32, u32, u32, f32)
        ),
        entry!(
            0x0092_0150,
            middle_high_process_update_knock_state(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_0d00,
            middle_high_process_set_sit_sleep_state(Ptr<MiddleHighProcess>, u32, u32, u32, u8)
        ),
        entry!(
            0x0092_13e0,
            middle_high_process_sit_or_sleep(Ptr<MiddleHighProcess>, u32) -> bool
        ),
        entry!(
            0x0092_1e80,
            middle_high_process_process_get_up(Ptr<MiddleHighProcess>, u32) -> bool
        ),
        entry!(
            0x0092_2670,
            middle_high_process_find_bed_chairs(Ptr<MiddleHighProcess>, u32, u8, u32)
        ),
        entry!(
            0x0092_31d0,
            middle_high_process_force_weapon_drawn_sheathed(
                Ptr<MiddleHighProcess>,
                u8,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x0092_3960,
            middle_high_process_reparent_weapon(Ptr<MiddleHighProcess>, u8, u32, u32, u32)
        ),
        entry!(
            0x0092_3c60,
            middle_high_process_clear_current_data_for_process(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_3e40,
            middle_high_process_get_location_for_package(
                Ptr<MiddleHighProcess>,
                u32,
                u32,
                u8,
            ) -> u32
        ),
        entry!(
            0x0092_4220,
            middle_high_process_get_save_size(Ptr<MiddleHighProcess>, u32, u32) -> u16
        ),
        entry!(
            0x0092_4560,
            middle_high_process_save_game(Ptr<MiddleHighProcess>, u32, u32)
        ),
    ]
}
