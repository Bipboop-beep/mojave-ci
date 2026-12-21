use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `LowProcess` (Xbox PDB), the fields `0x8d7dc0` to `0x8d80c0` use.
    pub struct LowProcess: 0xb4 {
        /// `m_uFlags` (Xbox PDB).
        0x30 m_uFlags: u8,
        /// `pItemBeingUsed` (Xbox PDB): `TESBoundObject*`.
        0x34 pItemBeingUsed: Ptr,
        /// `pGenericLocation` (Xbox PDB): `TESObjectREFR*`.
        0x44 pGenericLocation: Ptr,
        /// `fEssentialDownTimer` (Xbox PDB).
        0xa4 fEssentialDownTimer: f32,
    }
}

/// `CurrentPackage` (Xbox PDB): the embedded `ActorPackage` at `+0x04`.
const PACKAGE: u32 = 0x04;
/// `pTarget` (Xbox PDB), `+0x40`.
const TARGET: u32 = 0x40;
/// `iNumberItemsActivate` (Xbox PDB), `+0x58`.
const NUMBER_ITEMS_ACTIVATE: u32 = 0x58;
/// `pAcquireObject` (Xbox PDB), `+0x64`.
const ACQUIRE_OBJECT: u32 = 0x64;
/// Vtable slot `+0x12c`, `SetTarget` (Xbox PDB name; PC slot used by this copy).
const SET_TARGET_SLOT: u32 = 0x12c;

/// `007b3fa0` (`thiscall`, `RET 4`): a scalar deleting destructor whose destructor is empty
/// (identical-code folding: many classes share the body); frees the object when bit 0 of
/// its argument is set.
const DELETE_EMPTY_DESTRUCTOR: u32 = 0x007b_3fa0;
/// `00905330` (`thiscall`, `RET 4`): removes from a `BSSimpleList` the item held in the word
/// its argument points to.
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;

/// `pGenericLocation` (Xbox PDB), `+0x44`.
const GENERIC_LOCATION: u32 = 0x44;
/// `ObjectList` (Xbox PDB `BSSimpleList<ObjectstoAcquire *>`), `+0x5c`.
const OBJECT_LIST: u32 = 0x5c;
/// `pObjecttoAcquire` (Xbox PDB, typed `TESBoundObject*` there), `+0x84`.
const OBJECT_TO_ACQUIRE: u32 = 0x84;
/// `+0x8c` `SetTargetForPackage` (actor).
const SET_TARGET_FOR_PACKAGE_SLOT: u32 = 0x8c;
/// `+0x90` `SetLocationForPackage` (actor, flag).
const SET_LOCATION_FOR_PACKAGE_SLOT: u32 = 0x90;
/// `+0x22c` `GetCurrentPackage`.
const GET_CURRENT_PACKAGE_SLOT: u32 = 0x22c;
/// `+0x284` `SetProcedureIndexRunning` (index).
const SET_PROCEDURE_INDEX_RUNNING_SLOT: u32 = 0x284;
/// `Calendar::GetHour` (engine map, `00867da0`, ST0) on the calendar
/// singleton `011de7b8`.
const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
const CALENDAR: u32 = 0x011d_e7b8;
/// `0041ca90` (`thiscall` on a package, plain `RET`): its procedure type.
const PACKAGE_GET_TYPE: u32 = 0x0041_ca90;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, 5 words) and the type
/// descriptors `Update_ov2` casts between (`MobileObject` to `Actor`).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `0055b980` (`thiscall`, plain `RET`): read by `SetLocationForPackage`
/// and `ChangePackage` (its value is only stored or tested).
const GET_0055B980: u32 = 0x0055_b980;
/// `_ftol2` (`00ec62c0`): ST0 to an integer.
const FTOL: u32 = 0x00ec_62c0;
/// `005d43c0` (`thiscall` on a reference, plain `RET`): its extra data list
/// (by its use with `ExtraDataList::GetScriptLocals`).
const REFERENCE_GET_EXTRA_LIST: u32 = 0x005d_43c0;
/// `+0x118` `SetCurrentActionComplete` (flag).
const SET_CURRENT_ACTION_COMPLETE_SLOT: u32 = 0x118;
/// `+0x230` `SetCurrentPackage` (package, actor).
const SET_CURRENT_PACKAGE_SLOT: u32 = 0x230;
/// `+0x27c` `GetPackageThatIsRunning`.
const GET_PACKAGE_RUNNING_SLOT: u32 = 0x27c;
/// `+0x288` `AddToProcedureIndexRunning` (actor, delta).
const ADD_TO_PROCEDURE_INDEX_RUNNING_SLOT: u32 = 0x288;
/// `+0x4ec` `SetTargetActivated` (flag).
const SET_TARGET_ACTIVATED_SLOT: u32 = 0x4ec;
/// `+0x5a0` `PackageDone` (actor, package).
const PACKAGE_DONE_SLOT: u32 = 0x5a0;
/// `+0x5a4` `IsPackageDoneOnce`.
const IS_PACKAGE_DONE_ONCE_SLOT: u32 = 0x5a4;
/// `+0x5a8` `SetPackageDoneOnce` (flag).
const SET_PACKAGE_DONE_ONCE_SLOT: u32 = 0x5a8;

/// A package's vtable slot `+0x13c` (4 words: actor, 0, a `float`, 0; its
/// `AL` tested): asked by `ProcessUseItemAt` and `ProcessFleeNonCombat`
/// with -1.0 (`01012054`).
const PACKAGE_SLOT_13C: u32 = 0x13c;
const MINUS_ONE: u32 = 0x0101_2054;
/// `0067efd0` (`thiscall` on a package, plain `RET`): tested by
/// `ProcessUseItemAt`.
const PACKAGE_TEST_0067EFD0: u32 = 0x0067_efd0;
/// `PackageTarget::GetTargReference` (engine map, `00680020`).
const PACKAGE_TARGET_GET_REFERENCE: u32 = 0x0068_0020;
/// `TESObjectREFR::GetDistanceFromReference` (engine map, `005723b0`,
/// `RET 0xc`; ST0).
const REFERENCE_GET_DISTANCE: u32 = 0x0057_23b0;
/// `009611e0` (`thiscall` on a package, plain `RET`): its type (the word
/// at `+0x18`).
const PACKAGE_GET_PROCEDURE_TYPE: u32 = 0x0096_11e0;
/// The per-type procedure lists (`011a3ff0`, a pointer per type to an array
/// of procedure numbers) and the number `AddToProcedureIndexRunning` treats
/// as the end of the package (0x36).
const PROCEDURE_LISTS: u32 = 0x011a_3ff0;
const PROCEDURE_DONE: u32 = 0x36;
/// `Script::SetActionFlag` (engine map, `005ac750`, `cdecl`, three words:
/// the package, the actor's extra data list, 0x400).
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `PackageLocation::GetLocType` (engine map, `00678ca0`).
const PACKAGE_LOCATION_GET_TYPE: u32 = 0x0067_8ca0;
/// `00430830` (`thiscall` on the actor, plain `RET`): the object whose
/// `float` at `+8` is the start location's angle argument.
const ACTOR_GET_00430830: u32 = 0x0043_0830;
/// The actor's vtable slot `+0x1f4` (`Actor::GetLocationOnReference` in the
/// `Character` table) and its combat controller getter `+0x428` (`008a02d0`).
const ACTOR_GET_LOCATION_SLOT: u32 = 0x1f4;
/// `008d6f30` (`thiscall`, plain `RET`) and `TESObjectREFR::GetWorldSpace`
/// (`00575d70`).
const ACTOR_GET_008D6F30: u32 = 0x008d_6f30;
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
/// `TESObjectREFR::SetPackageStartLocation` (engine map, `0056ae10`, `RET
/// 0x10`).
const REFERENCE_SET_PACKAGE_START_LOCATION: u32 = 0x0056_ae10;

/// The actor's vtable slot `+0x22c` (`008844f0` in the `Character` table,
/// one word; its `AL` tested), slot `+0x214` (`008d8800`, no words; its
/// `EAX` tested) and slot `+0x418` (`008a75a0`, no words).
const ACTOR_SLOT_22C: u32 = 0x22c;
const FORM_GET_TYPE: u32 = 0x0040_1170;
/// `00425fd0` (`thiscall`, plain `RET`): tested on `008d6f30`'s object.
const TEST_00425FD0: u32 = 0x0042_5fd0;
/// `008d0430` (`thiscall` on the process, plain `RET`; the
/// `GetInstanceDataThatIsRunning` slot's function): the running package's
/// instance data.
const PROCESS_GET_INSTANCE_DATA: u32 = 0x008d_0430;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `PatrolActorPackageData::GetCurrentReference` (engine map, `009f3390`)
/// and `SetNextReferenceForPatrol` (`009f2ea0`, `RET 4`).
const PATROL_GET_CURRENT_REFERENCE: u32 = 0x009f_3390;
/// `TESPackage::SetNeverRun` (engine map, `00674e70`, `RET 8`).
const PACKAGE_SET_NEVER_RUN: u32 = 0x0067_4e70;

/// The player (`011dea3c`, `PlayerCharacter*`) and
/// `PlayerCharacter::IsSleepingorResting` (engine map, `0094df60`).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
const ANGLED_FORM: u32 = 0x011c_a248;
/// `008b3b90` and `Actor::IsPathingComplete` (`008b3bb0`): `thiscall` on
/// the actor, plain `RET`.
const ACTOR_TEST_008B3B90: u32 = 0x008b_3b90;
const ACTOR_IS_PATHING_COMPLETE: u32 = 0x008b_3bb0;

/// More process vtable slots (Xbox PDB `BaseProcess` names).
/// `+0x11c` `GetCurrentActionComplete`, `+0x234` `ClearCurrentPackage`,
/// `+0x4e8` `IsTargetActivated`, `+0x524` `ClearCurrentDataforProcess`.
const GET_CURRENT_ACTION_COMPLETE_SLOT: u32 = 0x11c;
const CLEAR_CURRENT_PACKAGE_SLOT: u32 = 0x234;
const CLEAR_CURRENT_DATA_SLOT: u32 = 0x524;
const ACTOR_SLOT_100: u32 = 0x100;
/// `TESPackage::GetIsCreated` (engine map, `00674d40`).
const PACKAGE_GET_IS_CREATED: u32 = 0x0067_4d40;

/// More process vtable slots (Xbox PDB `BaseProcess` names; `+0x7f8` is
/// PC-only, `LowProcess::ProcessGuardStartTravelToLocation` in the
/// `LowProcess` table).
const CHECK_FOR_NEW_PACKAGE_SLOT: u32 = 0x24;
const GET_RUN_ONCE_PACKAGE_SLOT: u32 = 0x20c;
/// `008a6290` (`thiscall` on a package, plain `RET`): bit 0x10000 of its
/// flags word at `+0x1c`.
const PACKAGE_TEST_008A6290: u32 = 0x008a_6290;
/// `00962720` (`thiscall` on the player, `RET 4`: the actor) and
/// `00962620` (on the player, plain `RET`): tested by `ProcessFollow`.
const PLAYER_TEST_00962720: u32 = 0x0096_2720;
const PLAYER_COUNT_00962620: u32 = 0x0096_2620;
/// `0043d4d0` (`thiscall`, plain `RET`) on the object at `011cdad0`: the
/// address of its value (`+4`; a shared zero word when the object is null).
const SETTING_VALUE_0043D4D0: u32 = 0x0043_d4d0;
const FOLLOW_LIMIT_SETTING: u32 = 0x011c_dad0;
/// `00674f30` (`thiscall` on a package, `RET 4`).
const PACKAGE_SET_00674F30: u32 = 0x0067_4f30;
/// `Actor::SetPathfindingGoal_ov2` (engine map, `008b3690`, `RET 0x14`) and
/// `_ov3` (`008b36f0`, `RET 0xc`).
const ACTOR_SET_PATHFINDING_GOAL_TO_LOCATION: u32 = 0x008b_3690;
const EXTRA_GET_REFERENCE_POINTER: u32 = 0x0041_c8d0;

/// `+0x280` `GetProcedureIndexRunning` (Xbox PDB `BaseProcess` name).
const GET_PROCEDURE_INDEX_RUNNING_SLOT: u32 = 0x280;
/// `00672dd0` (`thiscall` on a package, plain `RET`): its second location.
const PACKAGE_GET_SECOND_LOCATION: u32 = 0x0067_2dd0;
/// `00569b80` (`thiscall` on the actor, plain `RET`): its location for a
/// package location of type 6.
const ACTOR_GET_00569B80: u32 = 0x0056_9b80;
const FORM_TYPE_FOR_LOCATION: u32 = 0x8c;
/// `TESPackage::GetAcquireRadius` (engine map, `006728a0`, `RET 8`: actor,
/// the address of a `float`; its `AL`).
const PACKAGE_GET_ACQUIRE_RADIUS: u32 = 0x0067_28a0;
/// `00403e20` (`thiscall`, plain `RET`) on the setting at `011cdebc`: the
/// address of its `float` value (the radius without an acquire radius).
const SETTING_VALUE_00403E20: u32 = 0x0040_3e20;
const ACQUIRE_RADIUS_SETTING: u32 = 0x011c_debc;
/// The data handler (`011c3f2c`) and
/// `TESDataHandler::EnumReferencesCloseToPoint` (engine map, `0046f280`,
/// `RET 0x1c`) with the callback `0090e660` (this unit) that fills
/// `TempLocList`.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const ENUM_REFERENCES_CLOSE_TO_POINT: u32 = 0x0046_f280;
/// `005ae3d0` (`thiscall` on a list, `RET 4`: the address of the item):
/// adds an item.
const LIST_ADD_ITEM: u32 = 0x005a_e3d0;
/// `TESPackage::GetLocationCell` / `GetLocationWorld` (engine map,
/// `00675c20`, `00675a50`, `RET 4`: the actor) and `GetLocationCoord`
/// (`00675de0`, `RET 8`: the address of a result point, the actor).
const PACKAGE_GET_LOCATION_CELL: u32 = 0x0067_5c20;
const PACKAGE_GET_LOCATION_WORLD: u32 = 0x0067_5a50;
const PACKAGE_GET_LOCATION_COORD: u32 = 0x0067_5de0;
/// `TESPackage::IsInterruptPackage` (engine map, `00678610`).
const PACKAGE_IS_INTERRUPT: u32 = 0x0067_8610;

/// The procedure number the running package is at: its type's procedure
/// list (`011a3ff0`) at the running procedure index (vtable `+0x280`).
fn running_procedure(e: &mut Engine, this: u32, package: u32) -> u32 {
    let kind = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
    )
    .into_ret()
    .u32();
    let index = e
        .vcall(this, GET_PROCEDURE_INDEX_RUNNING_SLOT, &args![])
        .u32();
    let list = e
        .mem
        .u32(PROCEDURE_LISTS.wrapping_add(kind.wrapping_mul(4)));
    e.mem.u32(list.wrapping_add(index.wrapping_mul(4)))
}

/// Copies the three words of a point.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
}
const PROCESS_ESCORT_SLOT: u32 = 0x7b4;
const PROCESS_ACTIVATE_SLOT: u32 = 0x7c8;
const EVALUATE_ORDER_ACQUIRE_LIST_SLOT: u32 = 0x818;
/// `TESPackage::GetInitialTargetCount` (engine map, `00672930`).
const PACKAGE_GET_INITIAL_TARGET_COUNT: u32 = 0x0067_2930;
/// `MobileObject::GetCurrentProcessType` (engine map, `00931850`).
const MOBILE_GET_PROCESS_TYPE: u32 = 0x0093_1850;
/// `PackageTarget::GetTargType` / `GetTargObject` / `GetTargObjectType`
/// (engine map, `00519b00`, `00680050`, `00680080`).
const PACKAGE_TARGET_GET_TYPE: u32 = 0x0051_9b00;
const PACKAGE_TARGET_GET_OBJECT: u32 = 0x0068_0050;
const PACKAGE_TARGET_GET_OBJECT_TYPE: u32 = 0x0068_0080;
/// `TESPackage::IsTargetAnActor` (engine map, `00678ec0`, `RET 4`) and
/// `006780e0` (`RET 8`: actor, 0).
const PACKAGE_IS_TARGET_AN_ACTOR: u32 = 0x0067_8ec0;
const PACKAGE_GET_ACTOR_TARGET: u32 = 0x0067_80e0;
/// `PatrolActorPackageData::GetInitialReferenceForSetup` (engine map,
/// `009f2d40`, `cdecl`: actor, package).
const PATROL_INITIAL_REFERENCE: u32 = 0x009f_2d40;
/// `pTargetFormList` (Xbox PDB) +0x4c, `sFormListNumb` +0x50,
/// `pObjecttoAcquire` +0x84, `pFactiontoAquire` +0x90.
const TARGET_FORM_LIST: u32 = 0x4c;
const FORM_LIST_NUMBER: u32 = 0x50;
const FACTION_TO_ACQUIRE: u32 = 0x90;
/// `00500940` (`thiscall` on a form list, plain `RET`): its list (`+0x18`).
const FORM_LIST_GET_LIST: u32 = 0x0050_0940;
/// `TESPackage::GetPackageSearchLocation`, `GetSearchLocationRadius`,
/// `GetSearchLocationCell`, `GetSearchLocationCoord` (engine map,
/// `00672f20`, `006758a0`, `006757e0`, `00675830`).
const PACKAGE_GET_SEARCH_LOCATION: u32 = 0x0067_2f20;
const PACKAGE_GET_SEARCH_RADIUS: u32 = 0x0067_58a0;
const PACKAGE_GET_SEARCH_CELL: u32 = 0x0067_57e0;
const PACKAGE_GET_SEARCH_COORD: u32 = 0x0067_5830;
/// `FLT_MAX` (`float`, `01016970`): the search radius in cells where
/// `00425fd0` holds.
const SEARCH_RADIUS_MAX: u32 = 0x0101_6970;
/// The callback `0090dd80` (this unit) `GetTargetForPackage` collects
/// acquire candidates with.
const COLLECT_TARGET_CALLBACK: u32 = 0x0090_dd80;
/// The type descriptors the acquire object's owner is cast with (`TESForm`
/// to `TESNPC`), `TESObjectREFR::GetOwner` (`00567790`), the process lists
/// (`011e0e80`) and `ProcessLists::GetActorRefInHigh` (`00970a20`, `RET 8`).
const FORM_TYPE: u32 = 0x0118_3028;
const NPC_TYPE: u32 = 0x0118_3a1c;
const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PROCESS_LISTS_ACTOR_IN_HIGH: u32 = 0x0097_0a20;

/// The reference pointer of a reference's extra data (`0041c8d0`), taking
/// its place when `00440d80` holds for the reference and it has one.
fn reference_pointer(e: &mut Engine, reference: u32) -> u32 {
    if reference == 0 || !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference)) {
        return reference;
    }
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
        0x0041_c8d0,
        crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))
    )
    .into_ret()
    .u32()
        == 0
    {
        return reference;
    }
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
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_c8d0,
        crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))
    )
    .into_ret()
    .u32()
}

/// How `GetTargetForPackage` treats a package type (the byte maps
/// `00908990` / `009089ac` on type - 1).
#[derive(Clone, Copy, PartialEq)]
enum TargetCase {
    /// Types 1, 2 and 7: an actor target (`IsTargetAnActor`), else as the
    /// patrol case.
    Actor,
    /// Type 0xd: the patrol's reference.
    Patrol,
    /// Every other type.
    Other,
}

fn target_case(kind: u32) -> TargetCase {
    match kind {
        1 | 2 | 7 => TargetCase::Actor,
        0xd => TargetCase::Patrol,
        _ => TargetCase::Other,
    }
}

// Typed from 009082d0
/// `LowProcess::GetTargetForPackage` (Xbox PDB; `RET 8`): the target for
/// the actor and package (0 without a package). With a package target of
/// type 0 (a reference): none without its reference; a reference whose
/// slot `+0x22c` (1) holds makes the package never run for it
/// (`SetNeverRun(reference, 1)`) and gives none; by the package type an
/// actor target (`006780e0`), the patrol's current or initial reference, or
/// the target reference, followed through its extra data's reference
/// pointer for non-actor references `00440d80` holds for. Type 3 gives the
/// actor's `00569b80`. Other types, for packages `0067efd0` holds for: with
/// `ObjectList` empty the candidates are found (an actor target, the
/// patrol's references, or a search: the object, form list entry, faction
/// or object type to look for into `+0x84`/`+0x88`/`+0x8c`/`+0x90`, then
/// `EnumReferencesCloseToPoint` around the search location or the actor
/// with the search, acquire or default radius and the callback `0090dd80`,
/// then `EvaluateOrderAcquireList`, and the initial target count into
/// `+0x58`); the first `ObjectList` entry becomes the acquire object and
/// gives the target (for entries of kind 2 the owner's high-process actor
/// when the reference is not an actor) and is taken off the list. Last, a
/// reference `00440d80` holds for is replaced by its reference pointer.
pub fn low_process_get_target_for_package(
    e: &mut Engine,
    this: Ptr<LowProcess>,
    actor: Ptr,
    package: Ptr,
) -> u32 {
    let base = this.addr();
    let package = package.addr();
    if package == 0 {
        return 0;
    }
    let mut result = 0u32;
    let is_current = package == e.vcall(base, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
    if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0 {
        let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
        let kind = typed_call!(
            crate::forms::FAMILY,
            0x0051_9b00,
            crate::forms::package_target::targ_type(e, crate::word_as(package_target))
        )
        .into_ret()
        .u32();
        if kind == 0 {
            if typed_call!(
                crate::forms::FAMILY,
                0x0068_0020,
                crate::forms::package_target::targ_reference(e, crate::word_as(package_target))
            )
            .into_ret()
            .u32()
                == 0
            {
                return result;
            }
            let reference = typed_call!(
                crate::forms::FAMILY,
                0x0068_0020,
                crate::forms::package_target::targ_reference(e, crate::word_as(package_target))
            )
            .into_ret()
            .u32();
            if e.vcall(reference, ACTOR_SLOT_22C, &args![1u32]).bool() {
                let reference = typed_call!(
                    crate::forms::FAMILY,
                    0x0068_0020,
                    crate::forms::package_target::targ_reference(e, crate::word_as(package_target))
                )
                .into_ret()
                .u32();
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
                return result;
            }
            let case = target_case(
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(package))
                )
                .into_ret()
                .u32(),
            );
            let mut patrol = case == TargetCase::Patrol;
            if case == TargetCase::Actor {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0067_8ec0,
                    crate::forms::package_place::target_is_actor(
                        e,
                        crate::word_as(package),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .bool()
                {
                    result = typed_call!(
                        crate::forms::FAMILY,
                        0x0067_80e0,
                        crate::forms::package_place::follow_target(
                            e,
                            crate::word_as(package),
                            crate::word_as(actor),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                } else {
                    patrol = true;
                }
            } else if case == TargetCase::Other {
                result = typed_call!(
                    crate::forms::FAMILY,
                    0x0068_0020,
                    crate::forms::package_target::targ_reference(e, crate::word_as(package_target))
                )
                .into_ret()
                .u32();
            }
            if patrol {
                let data = typed_call!(
                    crate::ai::FAMILY,
                    0x008d_0430,
                    crate::ai::base_process::running_package_word(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                if data != 0 {
                    result = typed_call!(
                        crate::ai::FAMILY,
                        0x009f_3390,
                        crate::ai::components::patrol_actor_package_data_get_current_reference(
                            e,
                            crate::word_as(data)
                        )
                    )
                    .into_ret()
                    .u32();
                }
                if e.mem.u32(base.wrapping_add(TARGET)) == 0 {
                    result = typed_call!(crate::ai::FAMILY, 0x009f_2d40, crate::ai::components::patrol_actor_package_data_get_initial_reference_for_setup(e, crate::word_as(actor), crate::word_as(package))).into_ret().u32();
                }
            }
            if result != 0
                && typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, result))
                && !e.vcall(result, ACTOR_SLOT_100, &args![]).bool()
                && typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(result)
                    )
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
                        crate::word_as(result)
                    )
                )
                .into_ret()
                .u32();
                result = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c8d0,
                    crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))
                )
                .into_ret()
                .u32();
            }
        } else if typed_call!(
            crate::forms::FAMILY,
            0x0051_9b00,
            crate::forms::package_target::targ_type(e, crate::word_as(package_target))
        )
        .into_ret()
        .u32()
            == 3
        {
            result = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9b80,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                    e,
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
        } else if typed_call!(
            crate::forms::FAMILY,
            0x0067_efd0,
            crate::forms::package_list::is_missable(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
        {
            let objects = base.wrapping_add(OBJECT_LIST);
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, objects)) {
                result = find_acquire_candidates(e, this, actor, package, is_current);
            }
            if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, objects)) {
                let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, objects));
                let first = e.mem.u32(head);
                e.mem.set_u32(base.wrapping_add(ACQUIRE_OBJECT), first);
                let object = e.mem.u32(base.wrapping_add(ACQUIRE_OBJECT));
                if e.mem.u32(object.wrapping_add(0x18)) == 2 {
                    let reference = e.mem.u32(object);
                    if e.vcall(reference, ACTOR_SLOT_100, &args![]).bool() {
                        let object = e.mem.u32(base.wrapping_add(ACQUIRE_OBJECT));
                        result = e.mem.u32(object);
                    } else {
                        let object = e.mem.u32(base.wrapping_add(ACQUIRE_OBJECT));
                        let reference = e.mem.u32(object);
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
                                crate::word_as(FORM_TYPE),
                                crate::word_as(NPC_TYPE),
                                crate::word_as(0u32)
                            )
                        )
                        .into_ret()
                        .u32();
                        if npc != 0 {
                            result = typed_call!(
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
                } else {
                    let object = e.mem.u32(base.wrapping_add(ACQUIRE_OBJECT));
                    result = e.mem.u32(object);
                }
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(objects),
                        crate::word_as(base.wrapping_add(ACQUIRE_OBJECT))
                    )
                );
            }
        }
    }
    reference_pointer(e, result)
}

/// `GetTargetForPackage` with `ObjectList` empty: the candidates by package
/// type (see there); returns the target found directly (0 for a search).
fn find_acquire_candidates(
    e: &mut Engine,
    this: Ptr<LowProcess>,
    actor: Ptr,
    package: u32,
    is_current: bool,
) -> u32 {
    let base = this.addr();
    let case = target_case(
        typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        )
        .into_ret()
        .u32(),
    );
    if case == TargetCase::Actor
        && typed_call!(
            crate::forms::FAMILY,
            0x0067_8ec0,
            crate::forms::package_place::target_is_actor(
                e,
                crate::word_as(package),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .bool()
    {
        return typed_call!(
            crate::forms::FAMILY,
            0x0067_80e0,
            crate::forms::package_place::follow_target(
                e,
                crate::word_as(package),
                crate::word_as(actor),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
    }
    if case != TargetCase::Other {
        let mut result = 0u32;
        if is_current {
            let data = typed_call!(
                crate::ai::FAMILY,
                0x008d_0430,
                crate::ai::base_process::running_package_word(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if data != 0 {
                result = typed_call!(
                    crate::ai::FAMILY,
                    0x009f_3390,
                    crate::ai::components::patrol_actor_package_data_get_current_reference(
                        e,
                        crate::word_as(data)
                    )
                )
                .into_ret()
                .u32();
            }
        }
        if result == 0 {
            result = typed_call!(
                crate::ai::FAMILY,
                0x009f_2d40,
                crate::ai::components::patrol_actor_package_data_get_initial_reference_for_setup(
                    e,
                    crate::word_as(actor),
                    crate::word_as(package)
                )
            )
            .into_ret()
            .u32();
        }
        return result;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let position = e
        .vcall(actor.addr(), ACTOR_GET_LOCATION_SLOT, &args![])
        .u32();
    e.with_stack(0x1c, |e, frame| {
        let point = frame.addr();
        let radius = point + 12;
        let coord = point + 16;
        copy_point(e, point, position);
        let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
        let kind = typed_call!(
            crate::forms::FAMILY,
            0x0051_9b00,
            crate::forms::package_target::targ_type(e, crate::word_as(package_target))
        )
        .into_ret()
        .u32();
        if kind == 1 {
            let object = typed_call!(
                crate::forms::FAMILY,
                0x0068_0050,
                crate::forms::package_target::targ_object(e, crate::word_as(package_target))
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
                if e.mem.u32(base.wrapping_add(TARGET_FORM_LIST)) == 0 {
                    e.mem.set_u32(base.wrapping_add(TARGET_FORM_LIST), object);
                    e.mem.set_u16(base.wrapping_add(FORM_LIST_NUMBER), 0);
                } else {
                    let number = e.mem.u16(base.wrapping_add(FORM_LIST_NUMBER));
                    e.mem
                        .set_u16(base.wrapping_add(FORM_LIST_NUMBER), number.wrapping_add(1));
                }
                let form_list = e.mem.u32(base.wrapping_add(TARGET_FORM_LIST));
                let mut node = typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(form_list))
                )
                .into_ret()
                .u32();
                if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                    // The walk reads each entry into a local nothing uses
                    // later; it runs while the list number is not above
                    // the step count.
                    let mut steps = 0i32;
                    while node != 0
                        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
                        && i32::from(e.mem.i16(base.wrapping_add(FORM_LIST_NUMBER))) <= steps
                    {
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                        steps = steps.wrapping_add(1);
                    }
                }
                if object != 0 {
                    e.mem.set_u32(base.wrapping_add(OBJECT_TO_ACQUIRE), object);
                }
                e.mem.set_u32(base.wrapping_add(FORM_TYPE_FOR_LOCATION), 0);
            } else if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
            )
            .into_ret()
            .u32()
                == 8
            {
                e.mem.set_u32(base.wrapping_add(FACTION_TO_ACQUIRE), object);
                e.mem
                    .set_u32(base.wrapping_add(FORM_TYPE_FOR_LOCATION), 0x1c);
            } else {
                let object = typed_call!(
                    crate::forms::FAMILY,
                    0x0068_0050,
                    crate::forms::package_target::targ_object(e, crate::word_as(package_target))
                )
                .into_ret()
                .u32();
                e.mem.set_u32(base.wrapping_add(OBJECT_TO_ACQUIRE), object);
                e.mem.set_u32(base.wrapping_add(FORM_TYPE_FOR_LOCATION), 0);
            }
        } else if kind == 2 {
            e.mem.set_u32(base.wrapping_add(OBJECT_TO_ACQUIRE), 0);
            let object_type = typed_call!(
                crate::forms::FAMILY,
                0x0068_0080,
                crate::forms::package_target::targ_object_type(e, crate::word_as(package_target))
            )
            .into_ret()
            .u32();
            e.mem
                .set_u32(base.wrapping_add(FORM_TYPE_FOR_LOCATION), object_type);
        }
        e.mem.set_u32(radius, 0);
        let handler = e.global::<u32>(DATA_HANDLER);
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_2f20,
            crate::forms::package::search_location(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            != 0
        {
            let search_radius = typed_call!(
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
            let search_cell = typed_call!(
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
            let coord_at = typed_call!(
                crate::forms::FAMILY,
                0x0067_5830,
                crate::forms::package_place::search_location_coord(
                    e,
                    crate::word_as(package),
                    crate::word_as(coord),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            copy_point(e, point, coord_at);
            let bits = if search_radius != 0 {
                x87_store32(f64::from(search_radius))
            } else if typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(search_cell))
            )
            .into_ret()
            .bool()
            {
                x87_quiet_bits(e.global::<u32>(SEARCH_RADIUS_MAX))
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
                x87_quiet_bits(e.mem.u32(value))
            };
            e.mem.set_u32(radius, bits);
            let bits = x87_quiet_bits(e.mem.u32(radius));
            typed_call!(
                crate::forms::FAMILY,
                0x0046_f280,
                crate::forms::components::tes_data_handler_enum_references_close_to_point(
                    e,
                    crate::word_as(handler),
                    crate::word_as(search_cell),
                    crate::word_as(point),
                    crate::word_as(bits),
                    crate::word_as(point),
                    crate::word_as(bits),
                    crate::word_as(COLLECT_TARGET_CALLBACK),
                    crate::word_as(actor)
                )
            );
        } else {
            if package == 0
                || !typed_call!(
                    crate::forms::FAMILY,
                    0x0067_28a0,
                    crate::forms::package::acquire_radius(
                        e,
                        crate::word_as(package),
                        crate::word_as(actor),
                        crate::word_as(radius)
                    )
                )
                .into_ret()
                .bool()
            {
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
                let bits = x87_quiet_bits(e.mem.u32(value));
                e.mem.set_u32(radius, bits);
            }
            let bits = x87_quiet_bits(e.mem.u32(radius));
            let position = e
                .vcall(actor.addr(), ACTOR_GET_LOCATION_SLOT, &args![])
                .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0046_f280,
                crate::forms::components::tes_data_handler_enum_references_close_to_point(
                    e,
                    crate::word_as(handler),
                    crate::word_as(cell),
                    crate::word_as(point),
                    crate::word_as(bits),
                    crate::word_as(position),
                    crate::word_as(bits),
                    crate::word_as(COLLECT_TARGET_CALLBACK),
                    crate::word_as(actor)
                )
            );
        }
    });
    e.mem.set_u32(base.wrapping_add(FORM_TYPE_FOR_LOCATION), 0);
    e.mem.set_u32(base.wrapping_add(OBJECT_TO_ACQUIRE), 0);
    e.vcall(base, EVALUATE_ORDER_ACQUIRE_LIST_SLOT, &args![actor]);
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    if package_target != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0051_9b00,
            crate::forms::package_target::targ_type(e, crate::word_as(package_target))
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
        e.mem
            .set_u32(base.wrapping_add(NUMBER_ITEMS_ACTIVATE), count);
    }
    0
}

/// More process vtable slots (Xbox PDB `BaseProcess` names; `+0x7f4` is
/// PC-only, `LowProcess::ProcessGuard` in the `LowProcess` table).
const SET_LOCKED_LOCATION_SLOT: u32 = 0x1c0;
const CLEAR_RUN_ONCE_PACKAGE_SLOT: u32 = 0x214;
const SET_CONTINUING_PACKAGE_SLOT: u32 = 0x4e4;
const START_NEW_PACKAGE_SLOT: u32 = 0x598;
const PROCESS_GUARD_SLOT: u32 = 0x7f4;
/// The actor's vtable slots `+0x26c` (`0087d770` in the `Character` table,
/// no words; its `AL`), `+0x28c` (`008bc750`, two words: package, day) and
/// `+0x2c8` (`008815a0`, no words; its `EAX`).
const ACTOR_SLOT_26C: u32 = 0x26c;
const ACTOR_SLOT_28C: u32 = 0x28c;
const ACTOR_SLOT_2C8: u32 = 0x2c8;
/// `00401000` (`cdecl`, one word): allocates; `0096a2d0` (`thiscall`,
/// plain `RET`) constructs the 8-byte package list `GetMissedPacks` fills;
/// `00470470` empties it and `004702f0` (`RET 4`, flag 1) deletes it.
const ALLOCATE: u32 = 0x0040_1000;
/// `Actor::UnlockLockDoorsProcedure` (engine map, `008a6a40`).
const ACTOR_UNLOCK_LOCK_DOORS: u32 = 0x008a_6a40;
/// `TESPackage::GetOncePerDay` (`00670f90`), `00670ef0`, `00670f10`,
/// `00670ed0` and `005394a0` (package flag tests; their `AL`),
/// `TESPackage::IsScriptPackage` (`00674dd0`), `008b1ff0` (`thiscall` on a
/// package; its `AL`).
const PACKAGE_GET_ONCE_PER_DAY: u32 = 0x0067_0f90;
const PACKAGE_TEST_00670EF0: u32 = 0x0067_0ef0;
const PACKAGE_TEST_00670F10: u32 = 0x0067_0f10;
const PACKAGE_TEST_00670ED0: u32 = 0x0067_0ed0;
const PACKAGE_TEST_005394A0: u32 = 0x0053_94a0;
const PACKAGE_IS_SCRIPT: u32 = 0x0067_4dd0;
const PACKAGE_TEST_008B1FF0: u32 = 0x008b_1ff0;
/// `Calendar::GetDay` (engine map, `00867d60`; its `AL`).
const CALENDAR_GET_DAY: u32 = 0x0086_7d60;
/// `5000.0` (`01030020`, a `float`): the door search radius; and the door
/// callbacks `0090d480` (lock) and `0090d570` (unlock) of this unit.
const DOOR_SEARCH_RADIUS: u32 = 0x0103_0020;
const LOCK_DOORS_CALLBACK: u32 = 0x0090_d480;
const UNLOCK_DOORS_CALLBACK: u32 = 0x0090_d570;
/// `Actor::IsAlarmed` (engine map, `008a61b0`), `00493bb0` (`thiscall` on
/// the actor; its `AL`), `Actor::EndInterruptPackage` (`00881680`, `RET 4`)
/// and `008840f0` (`thiscall` on a package; its `AL`).
const ACTOR_IS_ALARMED: u32 = 0x008a_61b0;
const ACTOR_TEST_00493BB0: u32 = 0x0049_3bb0;
const ACTOR_END_INTERRUPT_PACKAGE: u32 = 0x0088_1680;
const PACKAGE_TEST_008840F0: u32 = 0x0088_40f0;
/// `0041d8a0` (`thiscall` on a package, plain `RET`): its schedule
/// (`+0x38`), whose hour byte `0086a460` reads (signed; -1 for any hour)
/// and whose duration is the word at `+4` (`00726070`).
const PACKAGE_GET_SCHEDULE: u32 = 0x0041_d8a0;
const SCHEDULE_GET_HOUR: u32 = 0x0086_a460;
/// `00621b00` (`thiscall` on the `ActorPackage`; ST0): the `float` at
/// `+0x10` (its start hour by its use).
const ACTOR_PACKAGE_GET_START_HOUR: u32 = 0x0062_1b00;

/// `EnumReferencesCloseToPoint` around the actor with the door search
/// radius and a door callback (the call `UpdateMissedPackages` and
/// `CheckforNewPackage` make for packages that lock or unlock doors): the
/// actor's position is asked for twice, the second answer first in the
/// argument list, as the exe pushes them.
fn enumerate_doors(e: &mut Engine, actor: u32, callback: u32) {
    let radius = x87_quiet_bits(e.global::<u32>(DOOR_SEARCH_RADIUS));
    let first = e.vcall(actor, ACTOR_GET_LOCATION_SLOT, &args![]).u32();
    let second = e.vcall(actor, ACTOR_GET_LOCATION_SLOT, &args![]).u32();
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
            crate::word_as(radius),
            crate::word_as(first),
            crate::word_as(radius),
            crate::word_as(callback),
            crate::word_as(actor)
        )
    );
}

// Typed from 0090a1a0
/// `LowProcess::CheckforNewPackage` (Xbox PDB; `RET 8`): whether the actor
/// changed package. Without `flag` an alarmed actor (or one `00493bb0`
/// holds for) keeps its package (false). Without a current package the
/// schedule's (`SetCurrentPackageFromSchedule`) is taken, the target and
/// target-activated flag cleared. With one, whether it ended: a timed
/// `0067efd0` package once its action is complete, its procedure is 0x36
/// or its type is 3, 4, 5 or 0xc (those also set the script action flag
/// 0x400 and the once-per-day mark) and the hour is outside its schedule
/// (the end hour wraps by 23, as the exe does); an untimed `0067efd0`
/// package once complete or at 0x36 (else `flag` is dropped); an
/// `008b1ff0` package once the actor's slot `+0x26c` holds or it finished
/// (slot `+0x13c`, or 0x36); any other package always. An ended package
/// (or with `flag` a non-script one) is replaced from the schedule (a
/// created package ends its interrupt first and is dropped); getting none
/// returns false, and an `008840f0` package the player shares a cell with
/// is kept (continuing, false) when the new one is another non-interrupt
/// package. On a change: door callbacks for the old and new packages, a
/// target for actor-target packages, the doors procedure, the locked
/// location and package start location reset, the continuing flag,
/// target, run-once package (unless of type 0x1a), action complete, flag
/// 0x40 and target activated cleared, `ObjectList` emptied,
/// `StartNewPackage` and the done-once flag cleared.
pub fn low_process_check_for_new_package(
    e: &mut Engine,
    this: Ptr<LowProcess>,
    actor: Ptr,
    flag: u8,
) -> bool {
    let base = this.addr();
    let current = |e: &mut Engine| e.vcall(base, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
    let mut flag = flag;
    let hour = x87_store32(
        typed_call!(
            crate::save::FAMILY,
            0x0086_7da0,
            crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
        )
        .into_ret()
        .f64(),
    );
    let mut package = current(e);
    if flag == 0
        && (typed_call!(
            crate::ai::FAMILY,
            0x008a_61b0,
            crate::ai::actor_alert::is_alarmed(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
            || typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
            )
            .into_ret()
            .bool())
    {
        return false;
    }
    if current(e) != 0 {
        let doors = {
            let p = current(e);
            typed_call!(
                crate::forms::FAMILY,
                0x0067_0ef0,
                crate::forms::package::pack_flag_10(e, crate::word_as(p))
            )
            .into_ret()
            .bool()
        } || {
            let p = current(e);
            typed_call!(
                crate::forms::FAMILY,
                0x0067_0f10,
                crate::forms::package::pack_flag_80(e, crate::word_as(p))
            )
            .into_ret()
            .bool()
        };
        if doors {
            // The package is kept in a local the function never reads.
            current(e);
        }
    }
    let once_per_day = |e: &mut Engine, package: u32| {
        if package != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0067_0f90,
                crate::forms::package::once_per_day(e, crate::word_as(package))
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
            e.vcall(
                actor.addr(),
                ACTOR_SLOT_28C,
                &args![package, u32::from(day)],
            );
        }
    };
    let mut changed;
    let mut replace = false;
    if package == 0 {
        changed = true;
        typed_call!(
            crate::ai::FAMILY,
            0x0090_7700,
            crate::ai::low_process::set_current_package_from_schedule(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        );
        if current(e) == 0 {
            changed = false;
        }
        package = current(e);
        e.vcall(base, SET_TARGET_SLOT, &args![0u32]);
        e.vcall(base, SET_TARGET_ACTIVATED_SLOT, &args![0u32]);
    } else {
        changed = false;
        let timed = {
            let schedule = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d8a0,
                crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
            )
            .into_ret()
            .u32();
            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, schedule)) != 0
        } && typed_call!(
            crate::forms::FAMILY,
            0x0067_efd0,
            crate::forms::package_list::is_missable(e, crate::word_as(package))
        )
        .into_ret()
        .bool();
        if timed {
            let mut done = false;
            let mut run_script = false;
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(process, GET_CURRENT_ACTION_COMPLETE_SLOT, &args![])
                .bool()
                || running_procedure(e, base, package) == PROCEDURE_DONE
            {
                done = true;
            } else if [5u32, 4, 3, 0xc].iter().any(|&kind| {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(package))
                )
                .into_ret()
                .u32()
                    == kind
            }) {
                done = true;
                run_script = true;
            }
            if done {
                let schedule = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_d8a0,
                    crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
                )
                .into_ret()
                .u32();
                let start = typed_call!(
                    crate::misc_arrays::FAMILY,
                    0x0086_a460,
                    crate::misc_arrays::arrays::fn_0086a460(e, crate::word_as(schedule))
                )
                .into_ret()
                .u8() as i8;
                let mut end = if start == -1 {
                    let start = e
                        .call(
                            ACTOR_PACKAGE_GET_START_HOUR,
                            &args![base.wrapping_add(PACKAGE)],
                        )
                        .f64();
                    let start = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_62c0,
                        crate::crt::math::ftol2_sse(e, start)
                    )
                    .into_ret()
                    .i32();
                    let schedule = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d8a0,
                        crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
                    )
                    .into_ret()
                    .u32();
                    start.wrapping_add(
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, schedule))
                            .into_ret()
                            .i32(),
                    )
                } else {
                    let schedule = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d8a0,
                        crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
                    )
                    .into_ret()
                    .u32();
                    let start = i32::from(
                        typed_call!(
                            crate::misc_arrays::FAMILY,
                            0x0086_a460,
                            crate::misc_arrays::arrays::fn_0086a460(e, crate::word_as(schedule))
                        )
                        .into_ret()
                        .u8() as i8,
                    );
                    let schedule = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d8a0,
                        crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
                    )
                    .into_ret()
                    .u32();
                    start.wrapping_add(
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, schedule))
                            .into_ret()
                            .i32(),
                    )
                };
                if end > 0x17 {
                    end = end.wrapping_sub(0x17);
                } else {
                    let schedule = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d8a0,
                        crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
                    )
                    .into_ret()
                    .u32();
                    let start = i32::from(
                        typed_call!(
                            crate::misc_arrays::FAMILY,
                            0x0086_a460,
                            crate::misc_arrays::arrays::fn_0086a460(e, crate::word_as(schedule))
                        )
                        .into_ret()
                        .u8() as i8,
                    );
                    if x87_load32(hour) < f64::from(start) {
                        changed = true;
                    }
                }
                if typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, x87_load32(hour))
                )
                .into_ret()
                .i32()
                    >= end
                {
                    changed = true;
                }
                if !changed && flag != 0 && !e.vcall(actor.addr(), ACTOR_SLOT_26C, &args![]).bool()
                {
                    flag = 0;
                }
                if run_script {
                    let extra = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(actor)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.call(SET_ACTION_FLAG, &args![package, extra, 0x400u32]);
                    once_per_day(e, package);
                }
            }
        } else if typed_call!(
            crate::forms::FAMILY,
            0x0067_efd0,
            crate::forms::package_list::is_missable(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
        {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let finished = e
                .vcall(process, GET_CURRENT_ACTION_COMPLETE_SLOT, &args![])
                .bool()
                || (typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
                )
                .into_ret()
                .u32()
                    != u32::MAX
                    && running_procedure(e, base, package) == PROCEDURE_DONE);
            if finished {
                once_per_day(e, package);
                changed = true;
            } else {
                changed = false;
                flag = 0;
            }
        } else if typed_call!(
            crate::ai::FAMILY,
            0x008b_1ff0,
            crate::ai::actor_dialogue::package_flag_2(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
        {
            if e.vcall(actor.addr(), ACTOR_SLOT_26C, &args![]).bool() {
                changed = true;
            } else if typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                == u32::MAX
            {
                flag = 0;
            } else {
                let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                let finished = e
                    .vcall(
                        package,
                        PACKAGE_SLOT_13C,
                        &args![actor, 0u32, minus_one, 0u32],
                    )
                    .bool()
                    || running_procedure(e, base, package) == PROCEDURE_DONE;
                if finished {
                    if running_procedure(e, base, package) == PROCEDURE_DONE {
                        once_per_day(e, package);
                    }
                    changed = true;
                } else {
                    flag = 0;
                }
            }
        } else {
            changed = true;
        }
        replace = changed
            || (flag != 0
                && !typed_call!(
                    crate::forms::FAMILY,
                    0x0067_4dd0,
                    crate::forms::package::is_script_package(e, crate::word_as(package))
                )
                .into_ret()
                .bool());
    }
    if replace {
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_4d40,
            crate::forms::package::is_created(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0088_1680,
                crate::ai::actor_core_packages::end_interrupt_package(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0u32)
                )
            );
            if current(e) != 0 && current(e) == package {
                e.vcall(base, CLEAR_CURRENT_DATA_SLOT, &args![actor]);
                e.vcall(base, CLEAR_CURRENT_PACKAGE_SLOT, &args![]);
            }
            package = 0;
        }
        if !typed_call!(
            crate::ai::FAMILY,
            0x0090_7700,
            crate::ai::low_process::set_current_package_from_schedule(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
        let new_package = current(e);
        if package != 0
            && package != new_package
            && (new_package == 0
                || !typed_call!(
                    crate::forms::FAMILY,
                    0x0067_8610,
                    crate::forms::package::is_interrupt_package(e, crate::word_as(new_package))
                )
                .into_ret()
                .bool())
        {
            if typed_call!(
                crate::ai::FAMILY,
                0x0088_40f0,
                crate::ai::actor_core_packages::package_flag_200(e, crate::word_as(package))
            )
            .into_ret()
            .bool()
                && {
                    let player = e.global::<u32>(PLAYER);
                    let player_cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                    )
                    .into_ret()
                    .u32();
                    player_cell
                        == typed_call!(
                            crate::ai_queries::FAMILY,
                            0x008d_6f30,
                            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
                        )
                        .into_ret()
                        .u32()
                }
            {
                if e.vcall(base, GET_PROCEDURE_INDEX_RUNNING_SLOT, &args![])
                    .u32()
                    != 0
                {
                    e.vcall(base, SET_CONTINUING_PACKAGE_SLOT, &args![1u32]);
                }
                e.vcall(base, SET_CURRENT_PACKAGE_SLOT, &args![package, actor]);
                return false;
            }
        } else {
            changed = false;
        }
    }
    if changed {
        if package != 0 && current(e) != package {
            if typed_call!(
                crate::forms::FAMILY,
                0x0067_0ef0,
                crate::forms::package::pack_flag_10(e, crate::word_as(package))
            )
            .into_ret()
            .bool()
            {
                enumerate_doors(e, actor.addr(), LOCK_DOORS_CALLBACK);
            } else if typed_call!(
                crate::forms::FAMILY,
                0x0067_0f10,
                crate::forms::package::pack_flag_80(e, crate::word_as(package))
            )
            .into_ret()
            .bool()
            {
                enumerate_doors(e, actor.addr(), UNLOCK_DOORS_CALLBACK);
            }
        }
        if current(e) != 0 && current(e) != package {
            let p = current(e);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_94a0,
                crate::cell_refs::tesland::fn_005394a0(e, crate::word_as(p))
            )
            .into_ret()
            .bool()
            {
                enumerate_doors(e, actor.addr(), LOCK_DOORS_CALLBACK);
            } else {
                let p = current(e);
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0067_0ed0,
                    crate::forms::package::pack_flag_40(e, crate::word_as(p))
                )
                .into_ret()
                .bool()
                {
                    enumerate_doors(e, actor.addr(), UNLOCK_DOORS_CALLBACK);
                }
            }
        }
        if current(e) != 0 {
            let keep =
                package == current(e) && e.vcall(actor.addr(), ACTOR_SLOT_2C8, &args![]).u32() != 0;
            if !keep {
                let p = current(e);
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0067_8ec0,
                    crate::forms::package_place::target_is_actor(
                        e,
                        crate::word_as(p),
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .bool()
                    && {
                        let p = current(e);
                        typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0041_ca90,
                            crate::ai_queries::queries::package_type(e, crate::word_as(p))
                        )
                        .into_ret()
                        .u32()
                            != 0
                    }
                {
                    let p = current(e);
                    let target = typed_call!(
                        crate::forms::FAMILY,
                        0x0067_80e0,
                        crate::forms::package_place::follow_target(
                            e,
                            crate::word_as(p),
                            crate::word_as(actor),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.vcall(base, SET_TARGET_SLOT, &args![target]);
                }
            }
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008a_6a40,
            crate::ai::actor_packages::unlock_lock_doors_procedure(e, crate::word_as(actor))
        );
        e.vcall(base, SET_LOCKED_LOCATION_SLOT, &args![0u32]);
        let object = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let angle = x87_quiet_bits(e.mem.u32(object.wrapping_add(8)));
        let position = e
            .vcall(actor.addr(), ACTOR_GET_LOCATION_SLOT, &args![])
            .u32();
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_ae10,
            crate::cell_refs::refr_members::set_package_start_location(
                e,
                crate::word_as(actor),
                crate::word_as(world_space),
                crate::word_as(cell),
                crate::word_as(position),
                crate::word_as(angle)
            )
        );
        e.vcall(base, SET_CONTINUING_PACKAGE_SLOT, &args![0u32]);
        e.vcall(base, SET_TARGET_SLOT, &args![0u32]);
        let run_once = e.vcall(base, GET_RUN_ONCE_PACKAGE_SLOT, &args![]).u32();
        if run_once != 0
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(run_once))
            )
            .into_ret()
            .u32()
                != 0x1a
        {
            e.vcall(base, CLEAR_RUN_ONCE_PACKAGE_SLOT, &args![]);
        }
        e.vcall(base, SET_CURRENT_ACTION_COMPLETE_SLOT, &args![0u32]);
        typed_call!(
            crate::ai::FAMILY,
            0x0090_ac20,
            crate::ai::low_process::set_flag_40(e, crate::word_as(this), crate::word_as(0u32))
        );
        e.vcall(base, SET_TARGET_ACTIVATED_SLOT, &args![0u32]);
        let list = base.wrapping_add(OBJECT_LIST);
        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let item = e.mem.u32(head);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), item);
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
    }
    if changed {
        let p = current(e);
        e.vcall(base, START_NEW_PACKAGE_SLOT, &args![actor, p]);
        e.vcall(base, SET_PACKAGE_DONE_ONCE_SLOT, &args![0u32]);
    }
    changed
}

/// More process vtable slots used by `Update` (Xbox PDB `BaseProcess`
/// names below `+0x7b4`; the PC-only ones after the function the
/// `LowProcess` table holds there).
const COMPUTE_LAST_TIME_PROCESSED_SLOT: u32 = 0x28;
const PROCESS_REMOVE_WORN_SLOT: u32 = 0xc4;
const CREATE_FOLLOW_FOR_ESCORT_SLOT: u32 = 0xc8;
const GET_LOCKED_LOCATION_SLOT: u32 = 0x1bc;
const SET_IS_AGGRESSOR_SLOT: u32 = 0x1c8;
const PROCESS_FOLLOW_SLOT: u32 = 0x298;
const PROCESS_PURSUE_SLOT: u32 = 0x29c;
const PROCESS_FLEE_SLOT: u32 = 0x2a0;
const PROCESS_ALARM_SLOT: u32 = 0x7c4;
const PROCESS_ACCOMPANY_SLOT: u32 = 0x7cc;
const PROCESS_ACQUIRE_SLOT: u32 = 0x7d0;
const PROCESS_AMBUSH_WAIT_SLOT: u32 = 0x7d4;
const PROCESS_USE_ITEM_AT_SLOT: u32 = 0x7d8;
const PROCESS_USE_ITEM_AT_2_SLOT: u32 = 0x7dc;
/// `+0x7e0`: empty (`004534f0`) in the `LowProcess` table.
const PROCESS_SLOT_7E0: u32 = 0x7e0;
const PROCESS_FLEE_NON_COMBAT_SLOT: u32 = 0x7e4;
const PROCESS_SANDBOX_SLOT: u32 = 0x7ec;
const PROCESS_MOVEMENT_BLOCKED_SLOT: u32 = 0x7f0;
const PROCESS_PATROL_SLOT: u32 = 0x7fc;
const PROCESS_SUMMON_CREATURE_DEFEND_SLOT: u32 = 0x800;
const PROCESS_AVOID_AREA_SLOT: u32 = 0x808;
/// The actor's vtable slots used by `Update` (the `Character` table's
/// functions): `+0x274` (`008a0270`, one word), `+0x434`
/// (`Actor::StopCombat`, one word), `+0x16c` (`008a8290`, the address of a
/// result), `+0x2c4` (`008a6a00`, a `float`: the angle).
const ACTOR_SLOT_274: u32 = 0x274;
const ACTOR_STOP_COMBAT_SLOT: u32 = 0x434;
const ACTOR_SLOT_16C: u32 = 0x16c;
const ACTOR_SET_ANGLE_SLOT: u32 = 0x2c4;
/// `00483710` (`thiscall`, plain `RET`): an empty function.
const EMPTY_00483710: u32 = 0x0048_3710;
/// The object `Update` calls the empty `00483710` on at its start
/// and end.
const UPDATE_MARKER: u32 = 0x011e_0361;
/// `008a8f60` (`thiscall` on the actor, plain `RET`): run after a new
/// package.
const ACTOR_AFTER_CHECK_008A8F60: u32 = 0x008a_8f60;
/// `00670f40` / `00670f60` (`thiscall` on a package; their `AL`): its
/// lock / unlock door flags at a location.
const PACKAGE_TEST_00670F40: u32 = 0x0067_0f40;
const PACKAGE_TEST_00670F60: u32 = 0x0067_0f60;
/// `Actor::IsWaitingOnPath` (engine map, `008b3bf0`).
const ACTOR_IS_WAITING_ON_PATH: u32 = 0x008b_3bf0;
/// `bSkippedTimeStampForPathing` (Xbox PDB) +0xb0.
const SKIPPED_TIME_STAMP: u32 = 0xb0;
/// The debug messages for the console target: `Interface::GetTargetREFR`
/// (`00703180`), the procedure-type name table (`0119bcb0`) through
/// `00464f30` (`cdecl`, two words), the reference's name (`0055d520`),
/// `sprintf` (`00ec623a`) into a stack buffer, and the console print
/// `00703c00` (`cdecl`); the formats "%s is sleeping with %s"
/// (`01088f2c`), "%s is eating with %s" (`01088f14`) and "%s is done with
/// %s" (`01088f00`).
const INTERFACE_GET_TARGET: u32 = 0x0070_3180;
const PROCEDURE_TYPE_NAMES: u32 = 0x0119_bcb0;
const NAME_00464F30: u32 = 0x0046_4f30;
const REFERENCE_GET_NAME: u32 = 0x0055_d520;
const SPRINTF: u32 = 0x00ec_623a;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SLEEPING_FORMAT: u32 = 0x0108_8f2c;
const EATING_FORMAT: u32 = 0x0108_8f14;
const DONE_FORMAT: u32 = 0x0108_8f00;
/// The size of the stack buffer the messages are printed into.
const MESSAGE_BUFFER_SIZE: u32 = 0x100;
/// The settings `Update` reads for the wander radius (`011cdbac` in cells
/// where `00425fd0` holds, else `011cd82c` times the package target's
/// integer) and the default count 200.
const WANDER_RADIUS_SETTING: u32 = 0x011c_dbac;
const WANDER_SCALE_SETTING: u32 = 0x011c_d82c;
const WANDER_DEFAULT_COUNT: i32 = 200;

/// The console message for the console target: `format` with the
/// actor's name and the current package's procedure-type name.
fn print_procedure_message(e: &mut Engine, this: u32, actor: u32, format: u32) {
    if e.call(INTERFACE_GET_TARGET, &args![]).u32() != actor {
        return;
    }
    let package = e.vcall(this, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
    let kind = typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    )
    .into_ret()
    .u32();
    let entry = e
        .mem
        .u32(PROCEDURE_TYPE_NAMES.wrapping_add(kind.wrapping_mul(4)));
    let type_name = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(entry)); words entry ; unused 0u32);
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    e.with_stack(MESSAGE_BUFFER_SIZE, |e, buffer| {
        e.call(SPRINTF, &args![buffer, format, name, type_name]);
        e.call(CONSOLE_PRINT, &args![buffer]);
    });
}

/// `Update`'s door and angle steps of procedure 0 (see there).
fn update_location_doors(e: &mut Engine, this: u32, actor: u32) {
    let current = |e: &mut Engine| e.vcall(this, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
    if !e.vcall(this, GET_LOCKED_LOCATION_SLOT, &args![]).bool() {
        let package = current(e);
        if typed_call!(
            crate::forms::FAMILY,
            0x0067_0f40,
            crate::forms::package::pack_flag_20(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
        {
            enumerate_doors(e, actor, LOCK_DOORS_CALLBACK);
        }
        e.vcall(this, SET_LOCKED_LOCATION_SLOT, &args![1u32]);
    }
    let package = current(e);
    if typed_call!(
        crate::forms::FAMILY,
        0x0067_0f60,
        crate::forms::package::pack_flag_100(e, crate::word_as(package))
    )
    .into_ret()
    .bool()
    {
        enumerate_doors(e, actor, UNLOCK_DOORS_CALLBACK);
    }
}

/// `Update`'s angle step of procedure 0: for a generic location whose base
/// form is `011ca248`, or a package location of type 3, the actor takes the
/// angle of the location (the float at +8 of `00430830`) or, without a
/// location, of its own slot `+0x16c` result (slot `+0x2c4`).
fn update_location_angle(e: &mut Engine, this: u32, actor: u32, location: u32) {
    let current = |e: &mut Engine| e.vcall(this, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
    let furniture = location != 0
        && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, location))
            == e.global::<u32>(ANGLED_FORM);
    let angled = furniture || {
        let package = current(e);
        typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            != 0
            && {
                let package = current(e);
                let package_location = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0055_b980,
                    crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0067_8ca0,
                    crate::forms::records::package_location_get_loc_type(
                        e,
                        crate::word_as(package_location)
                    )
                )
                .into_ret()
                .u32()
                    == 3
            }
    };
    if !angled {
        return;
    }
    let angle = if location != 0 {
        let object = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(location))
        )
        .into_ret()
        .u32();
        x87_quiet_bits(e.mem.u32(object.wrapping_add(8)))
    } else {
        e.with_stack(12, |e, result| {
            let point = e.vcall(actor, ACTOR_SLOT_16C, &args![result]).u32();
            x87_quiet_bits(e.mem.u32(point.wrapping_add(8)))
        })
    };
    e.vcall(actor, ACTOR_SET_ANGLE_SLOT, &args![angle]);
}

/// `Update`'s procedure 13 (a timed wander step; see there).
fn update_wander(e: &mut Engine, this: Ptr<LowProcess>, actor: u32, package: u32) {
    let base = this.addr();
    let step = |e: &mut Engine| {
        e.vcall(
            base,
            ADD_TO_PROCEDURE_INDEX_RUNNING_SLOT,
            &args![actor, 1u32],
        );
    };
    if e.mem.u32(base.wrapping_add(TARGET)) == 0 {
        e.vcall(base, SET_TARGET_FOR_PACKAGE_SLOT, &args![actor]);
    }
    let target = e.mem.u32(base.wrapping_add(TARGET));
    if target == 0 || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target)) {
        step(e);
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_6290,
        crate::ai::actor_alert::package_flag_10000(e, crate::word_as(package))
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
        let value = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(FOLLOW_LIMIT_SETTING))
        )
        .into_ret()
        .u32();
        if count < e.mem.i32(value) {
            let current = e.vcall(base, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0067_4f30,
                crate::forms::package::set_pack_flag_10000(
                    e,
                    crate::word_as(current),
                    crate::word_as(0u32)
                )
            );
        }
        return;
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    )
    .into_ret()
    .u32()
        == 0x1c
        || typed_call!(
            crate::ai::FAMILY,
            0x008a_6290,
            crate::ai::actor_alert::package_flag_10000(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
    {
        return;
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    )
    .into_ret()
    .u32()
        == 1
    {
        let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
        let value = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, package_target)
        )
        .into_ret()
        .i32();
        let reach = x87_store32(f64::from(value));
        let target = e.mem.u32(base.wrapping_add(TARGET));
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
        if x87_load32(reach) >= distance {
            step(e);
        }
        return;
    }
    // A radius is worked out here and never used (the exe's dead store).
    let mut radius = 0u32;
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    let mut count = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, package_target)
    )
    .into_ret()
    .i32();
    if count <= 0 {
        count = WANDER_DEFAULT_COUNT;
    }
    let zero: f64 = e.global(ZERO);
    let mut found = false;
    if x87_load32(radius) == zero {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        if cell != 0 {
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
                        crate::word_as(WANDER_RADIUS_SETTING)
                    )
                )
                .into_ret()
                .u32();
                radius = x87_quiet_bits(e.mem.u32(value));
                found = true;
            }
        }
    }
    if !found && x87_load32(radius) == zero {
        let scale = f64::from(count);
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(WANDER_SCALE_SETTING))
        )
        .into_ret()
        .u32();
        radius = x87_store32(x87_mul(x87_load32(e.mem.u32(value)), scale));
    }
    let _ = radius;
    step(e);
}

// Typed from 0090ad40
/// `LowProcess::Update` (Xbox PDB; `RET 4`): one update of the low process
/// for the mobile object. Without an actor (`mobile`'s slot `+0x100`) only
/// the process's `ComputeLastTimeProcessed` runs. With one: a resting
/// player's combat with it ends (`StopCombat(0)`, when its slot `+0x274`
/// (1) holds); `CheckforNewPackage(actor, 0)` (vtable `+0x24`) and, on a
/// change, the current data cleared, `008a8f60`, the package location set
/// and the items to activate counted. For a current package with a
/// procedure type and without flag 0x10000 (`008a6290`) the target is
/// reset and the running procedure number (`0`-`0x33`; the `switch` through
/// `0090c308`/`0090c28c`, its case for 7 through `0090c344`/`0090c33c`)
/// runs its step: 0 travels to and uses the package location (doors,
/// angle), 1 for procedure type 0x1a steps back, 2 and 49 activate (49 for
/// an actor target whose package's slot `+0x140` holds or with no second
/// location), 3 acquires, 4 and 5 print the sleeping/eating messages for
/// the console target, 6 follows, 7 escorts (package types 1, 2, 7, 0x16),
/// 8 alarms, 10 flees, 12 ends an interrupt package, 13 wanders, 14
/// activates without acquiring, 15 pursues, 17 escorts a target actor, and
/// the others their process slots (accompany, use item at, ambush, flee
/// non-combat, remove worn, summon, sandbox, patrol, guard, movement
/// blocked, avoid area; 41 steps by 2). After the step, for actors of
/// process type 3 at the done procedure 0x36: the package is finished
/// (script flag, `PackageDone`, done once), the aggressor flag cleared, a
/// type-0 package that fails its slot `+0x13c` steps back and returns, the
/// once-per-day mark set, an interrupt package ended, the "done" message
/// printed, the acquire state freed, and an untimed package replaced from
/// the schedule (the running index reset when it changed). Last, unless the
/// actor waits on its path with no skipped time stamp (which sets the
/// flag), the actor's process computes its last time processed and the
/// flag is cleared.
pub fn low_process_update(e: &mut Engine, this: Ptr<LowProcess>, mobile: Ptr) {
    let base = this.addr();
    let current = |e: &mut Engine| e.vcall(base, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(UPDATE_MARKER))
    );
    if mobile.addr() == 0 {
        return;
    }
    // The calendar hour is read and stored, its value unused.
    let _hour = x87_store32(
        typed_call!(
            crate::save::FAMILY,
            0x0086_7da0,
            crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
        )
        .into_ret()
        .f64(),
    );
    let actor = if e.vcall(mobile.addr(), ACTOR_SLOT_100, &args![]).bool() {
        mobile.addr()
    } else {
        0
    };
    if actor == 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile));
        e.vcall(process, COMPUTE_LAST_TIME_PROCESSED_SLOT, &args![]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(UPDATE_MARKER))
        );
        return;
    }
    if e.vcall(actor, ACTOR_SLOT_274, &args![1u32]).bool() {
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            crate::ai::FAMILY,
            0x0094_df60,
            crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            e.vcall(actor, ACTOR_STOP_COMBAT_SLOT, &args![0u32]);
        }
    }
    let mut package = current(e);
    if e.vcall(base, CHECK_FOR_NEW_PACKAGE_SLOT, &args![actor, 0u32])
        .bool()
    {
        e.vcall(base, CLEAR_CURRENT_DATA_SLOT, &args![actor]);
        package = current(e);
        typed_call!(
            crate::ai::FAMILY,
            0x008a_8f60,
            crate::ai::actor_save_load::reset_followers_procedure(e, crate::word_as(actor))
        );
        e.vcall(base, SET_LOCATION_FOR_PACKAGE_SLOT, &args![actor, 0u32]);
        let new_package = current(e);
        if new_package != 0 {
            let package_target =
                typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, new_package));
            if package_target != 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0051_9b00,
                    crate::forms::package_target::targ_type(e, crate::word_as(package_target))
                )
                .into_ret()
                .u32()
                    != 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0051_9b00,
                    crate::forms::package_target::targ_type(e, crate::word_as(package_target))
                )
                .into_ret()
                .u32()
                    != 3
            {
                let count = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_2930,
                    crate::forms::package::initial_target_count(e, crate::word_as(new_package))
                )
                .into_ret()
                .u32();
                e.mem
                    .set_u32(base.wrapping_add(NUMBER_ITEMS_ACTIVATE), count);
            }
        }
    }
    let skipped = e.mem.u8(base.wrapping_add(SKIPPED_TIME_STAMP)) != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008b_3b90,
            crate::ai::actor_pathing::is_pathing_failed(e, crate::word_as(actor))
        )
        .into_ret()
        .bool();
    let mut runs = current(e) != 0;
    if runs {
        let p = current(e);
        runs = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(p))
        )
        .into_ret()
        .u32()
            != u32::MAX;
    }
    if runs {
        let p = current(e);
        runs = !typed_call!(
            crate::ai::FAMILY,
            0x008a_6290,
            crate::ai::actor_alert::package_flag_10000(e, crate::word_as(p))
        )
        .into_ret()
        .bool();
    }
    if runs {
        typed_call!(
            crate::ai::FAMILY,
            0x0090_a070,
            crate::ai::low_process::reset_target(e, crate::word_as(this))
        );
        let p = current(e);
        let procedure = running_procedure(e, base, p);
        let process_slot = |e: &mut Engine, slot: u32| {
            e.vcall(base, slot, &args![actor]);
        };
        let step = |e: &mut Engine, delta: u32| {
            e.vcall(
                base,
                ADD_TO_PROCEDURE_INDEX_RUNNING_SLOT,
                &args![actor, delta],
            );
        };
        match procedure {
            0 => {
                let location = e.mem.u32(base.wrapping_add(GENERIC_LOCATION));
                let p = current(e);
                let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                if e.vcall(p, PACKAGE_SLOT_13C, &args![actor, 0u32, minus_one, 0u32])
                    .bool()
                {
                    update_location_doors(e, base, actor);
                    update_location_angle(e, base, actor, location);
                    step(e, 1);
                } else {
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x008b_3bb0,
                        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .bool()
                    {
                        let p = current(e);
                        let world = typed_call!(
                            crate::forms::FAMILY,
                            0x0067_5a50,
                            crate::forms::package_place::location_world(
                                e,
                                crate::word_as(p),
                                crate::word_as(actor)
                            )
                        )
                        .into_ret()
                        .u32();
                        let p = current(e);
                        let cell = typed_call!(
                            crate::forms::FAMILY,
                            0x0067_5c20,
                            crate::forms::package_place::location_cell(
                                e,
                                crate::word_as(p),
                                crate::word_as(actor)
                            )
                        )
                        .into_ret()
                        .u32();
                        let reached = e.with_stack(12, |e, temp| {
                            let p = current(e);
                            let coord = typed_call!(
                                crate::forms::FAMILY,
                                0x0067_5de0,
                                crate::forms::package_place::location_coord(
                                    e,
                                    crate::word_as(p),
                                    crate::word_as(temp),
                                    crate::word_as(actor)
                                )
                            )
                            .into_ret()
                            .u32();
                            typed_call!(
                                crate::ai::FAMILY,
                                0x008b_3690,
                                crate::ai::actor_pathing::set_pathfinding_goal_ov2(
                                    e,
                                    crate::word_as(actor),
                                    crate::word_as(coord),
                                    crate::word_as(cell),
                                    crate::word_as(world),
                                    crate::word_as(minus_one),
                                    crate::word_as(0u32)
                                )
                            )
                            .into_ret()
                            .bool()
                        });
                        if !reached {
                            return;
                        }
                    }
                    // The time delta is computed and stored, its value unused.
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_7260,
                        crate::ai::low_process::get_time_delta(
                            e,
                            crate::word_as(this),
                            crate::word_as(actor)
                        )
                    );
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 3 {
                        let p = current(e);
                        if e.vcall(p, PACKAGE_SLOT_13C, &args![actor, 0u32, minus_one, 0u32])
                            .bool()
                        {
                            update_location_doors(e, base, actor);
                            step(e, 1);
                            update_location_angle(e, base, actor, location);
                        }
                    }
                }
            }
            1 => {
                let p = current(e);
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(p))
                )
                .into_ret()
                .u32()
                    == 0x1a
                {
                    step(e, u32::MAX);
                }
            }
            2 => {
                e.vcall(base, PROCESS_ACTIVATE_SLOT, &args![actor, 1u32]);
            }
            3 => process_slot(e, PROCESS_ACQUIRE_SLOT),
            4 => print_procedure_message(e, base, actor, SLEEPING_FORMAT),
            5 => print_procedure_message(e, base, actor, EATING_FORMAT),
            6 => {
                e.vcall(
                    base,
                    PROCESS_FOLLOW_SLOT,
                    &args![actor, 1u32, 0x101u32, 0u32],
                );
            }
            7 => {
                let p = current(e);
                if matches!(
                    typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0041_ca90,
                        crate::ai_queries::queries::package_type(e, crate::word_as(p))
                    )
                    .into_ret()
                    .u32(),
                    1 | 2 | 7 | 0x16
                ) {
                    process_slot(e, PROCESS_ESCORT_SLOT);
                }
            }
            8 => process_slot(e, PROCESS_ALARM_SLOT),
            10 => process_slot(e, PROCESS_FLEE_SLOT),
            12 => {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_1680,
                    crate::ai::actor_core_packages::end_interrupt_package(
                        e,
                        crate::word_as(actor),
                        crate::word_as(0u32)
                    )
                );
            }
            13 => update_wander(e, this, actor, package),
            14 => {
                e.vcall(base, PROCESS_ACTIVATE_SLOT, &args![actor, 0u32]);
            }
            15 => {
                e.vcall(
                    base,
                    PROCESS_PURSUE_SLOT,
                    &args![actor, 0u32, 1u32, 0x101u32],
                );
            }
            17 => {
                if e.mem.u32(base.wrapping_add(TARGET)) == 0 {
                    e.vcall(base, SET_TARGET_FOR_PACKAGE_SLOT, &args![actor]);
                }
                let target = e.mem.u32(base.wrapping_add(TARGET));
                if target != 0
                    && target != e.global::<u32>(PLAYER)
                    && e.vcall(target, ACTOR_SLOT_100, &args![]).bool()
                {
                    let p = current(e);
                    e.vcall(base, CREATE_FOLLOW_FOR_ESCORT_SLOT, &args![actor, p, 1u32]);
                }
                step(e, 1);
            }
            26 => process_slot(e, PROCESS_AVOID_AREA_SLOT),
            27 => process_slot(e, PROCESS_ACCOMPANY_SLOT),
            28 => process_slot(e, PROCESS_USE_ITEM_AT_SLOT),
            30 => process_slot(e, PROCESS_AMBUSH_WAIT_SLOT),
            33 => process_slot(e, PROCESS_SLOT_7E0),
            34 => process_slot(e, PROCESS_FLEE_NON_COMBAT_SLOT),
            35 => {
                e.vcall(base, PROCESS_REMOVE_WORN_SLOT, &args![actor, 1u32]);
            }
            38 => process_slot(e, PROCESS_SUMMON_CREATURE_DEFEND_SLOT),
            41 => step(e, 2),
            42 => process_slot(e, PROCESS_SANDBOX_SLOT),
            44 => process_slot(e, PROCESS_PATROL_SLOT),
            47 => process_slot(e, PROCESS_GUARD_SLOT),
            49 => {
                let target = e.mem.u32(base.wrapping_add(TARGET));
                let actor_target =
                    if target != 0 && e.vcall(target, ACTOR_SLOT_100, &args![]).bool() {
                        e.mem.u32(base.wrapping_add(TARGET))
                    } else {
                        0
                    };
                if actor_target != 0 {
                    let p = current(e);
                    let activate = typed_call!(
                        crate::forms::FAMILY,
                        0x0067_2dd0,
                        crate::forms::package::second_location(e, crate::word_as(p))
                    )
                    .into_ret()
                    .u32()
                        == 0
                        || {
                            let p = current(e);
                            let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                            e.vcall(p, 0x140, &args![actor_target, actor, 0u32, minus_one, 1u32])
                                .bool()
                        };
                    if activate {
                        e.vcall(base, PROCESS_ACTIVATE_SLOT, &args![actor, 1u32]);
                    }
                }
            }
            50 => process_slot(e, PROCESS_USE_ITEM_AT_2_SLOT),
            51 => process_slot(e, PROCESS_MOVEMENT_BLOCKED_SLOT),
            _ => {}
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
        )
        .into_ret()
        .u32()
            == 3
            && current(e) != 0
            && {
                let p = current(e);
                running_procedure(e, base, p) == PROCEDURE_DONE
            }
        {
            if !e.vcall(base, IS_PACKAGE_DONE_ONCE_SLOT, &args![]).bool() {
                let extra = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .u32();
                let p = current(e);
                e.call(SET_ACTION_FLAG, &args![p, extra, 0x400u32]);
                let p = current(e);
                e.vcall(base, PACKAGE_DONE_SLOT, &args![actor, p]);
                e.vcall(base, SET_PACKAGE_DONE_ONCE_SLOT, &args![1u32]);
            }
            e.vcall(base, SET_IS_AGGRESSOR_SLOT, &args![0u32]);
            if current(e) != 0 && {
                let p = current(e);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(p))
                )
                .into_ret()
                .u32()
                    == 0
            } {
                let p = current(e);
                let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                if !e
                    .vcall(p, PACKAGE_SLOT_13C, &args![actor, 0u32, minus_one, 0u32])
                    .bool()
                {
                    step(e, u32::MAX);
                    return;
                }
            }
            if current(e) != 0 && {
                let p = current(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0067_0f90,
                    crate::forms::package::once_per_day(e, crate::word_as(p))
                )
                .into_ret()
                .bool()
            } {
                let day = typed_call!(
                    crate::ai::FAMILY,
                    0x0086_7d60,
                    crate::ai::middle_low_process::calendar_day(e, crate::word_as(CALENDAR))
                )
                .into_ret()
                .u8();
                let p = current(e);
                e.vcall(actor, ACTOR_SLOT_28C, &args![p, u32::from(day)]);
            }
            if current(e) != 0 && {
                let p = current(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0067_4d40,
                    crate::forms::package::is_created(e, crate::word_as(p))
                )
                .into_ret()
                .bool()
            } {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_1680,
                    crate::ai::actor_core_packages::end_interrupt_package(
                        e,
                        crate::word_as(actor),
                        crate::word_as(0u32)
                    )
                );
            }
            print_procedure_message(e, base, actor, DONE_FORMAT);
            let object = e.mem.u32(base.wrapping_add(ACQUIRE_OBJECT));
            if object != 0 {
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
            e.mem.set_u32(base.wrapping_add(ACQUIRE_OBJECT), 0);
            let list = base.wrapping_add(OBJECT_LIST);
            while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                let item = e.mem.u32(head);
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), item);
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
            if current(e) != 0 && {
                let p = current(e);
                let schedule = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_d8a0,
                    crate::extra_data::packages::package_time_stamp(e, crate::word_as(p))
                )
                .into_ret()
                .u32();
                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, schedule)) == 0
            } {
                let old = current(e);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_7700,
                    crate::ai::low_process::set_current_package_from_schedule(
                        e,
                        crate::word_as(this),
                        crate::word_as(actor)
                    )
                );
                package = current(e);
                if old != current(e) {
                    e.vcall(base, SET_PROCEDURE_INDEX_RUNNING_SLOT, &args![0u32]);
                }
            }
        }
    }
    let _ = package;
    if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bf0,
        crate::ai::actor_pathing::is_waiting_on_path(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
        || skipped
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mobile));
        e.vcall(process, COMPUTE_LAST_TIME_PROCESSED_SLOT, &args![]);
        e.mem.set_u8(base.wrapping_add(SKIPPED_TIME_STAMP), 0);
    } else {
        e.mem.set_u8(base.wrapping_add(SKIPPED_TIME_STAMP), 1);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(UPDATE_MARKER))
    );
}

/// `__RTDynamicCast`'s type descriptors of `TESBoundObject` (`01183108`), `TESNPC`
/// (`01183a1c`) and `TESCreature` (`01183a00`).
const BOUND_OBJECT_TYPE_DESCRIPTOR: u32 = 0x0118_3108;
const SAVE_DEBUG_PRINT: u32 = 0x005b_5e40;
/// `ObjectstoAcquire` words: the reference `+0`, the form `+4`, the bytes `+8` and `+9`, the
/// distance `+0x10` and the state `+0x18`.
const ACQUIRE_REFERENCE: u32 = 0x0;
const ACQUIRE_FORM: u32 = 0x4;
const ACQUIRE_STATE: u32 = 0x18;
const ITEM_DELETE: u32 = 0x0044_59e0;
const REFERENCE_HAS_CONTAINER: u32 = 0x0055_d310;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
/// The `ObjectstoAcquire` entry's count (`+0xc`) and extra list (`+0x14`).
const ACQUIRE_COUNT: u32 = 0xc;

/// A new `ObjectstoAcquire` (`00401000(0x1c)`, [`fn_0090e600`]; 0 when the allocation fails).
fn new_acquire_entry(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x1cu32))
    )
    .into_ret()
    .u32();
    if block != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0090_e600,
            crate::ai::low_process::objects_to_acquire_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    }
}

/// The inventory changes' item count (`004c8fd0`, one stack word) and the item at an index
/// (`004c94f0`, one stack word), the weapon tests `006450c0` (`combatformulas.cpp`) and
/// `004c0c30` (`inventorychanges.cpp`) (unnamed; `thiscall`).
const CHANGES_ITEM_COUNT: u32 = 0x004c_8fd0;
const CHANGES_ITEM_AT: u32 = 0x004c_94f0;
const WEAPON_TEST_006450C0: u32 = 0x0064_50c0;
const WEAPON_TEST_004C0C30: u32 = 0x004c_0c30;
/// `__RTDynamicCast`'s type descriptors of `TESObjectARMO` (`01183a34`), `TESObjectWEAP`
/// (`01183998`), `TESAmmo` (`011840c4`) and `TESObjectCLOT` (`01186fcc`).
const ARMOR_DESCRIPTOR: u32 = 0x0118_3a34;
const WEAPON_DESCRIPTOR: u32 = 0x0118_3998;
const AMMO_DESCRIPTOR: u32 = 0x0118_40c4;
const CLOTHING_DESCRIPTOR: u32 = 0x0118_6fcc;
/// `"Package on %s is using an invalid Search Location"`.
const INVALID_SEARCH_LOCATION_FORMAT: u32 = 0x0108_8f90;

/// The item's object cast from `TESBoundObject` to `to`.
fn item_object_as(e: &mut Engine, item: u32, to: u32) -> u32 {
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(BOUND_OBJECT_TYPE_DESCRIPTOR),
            crate::word_as(to),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// Walks the container's inventory changes: every item that `wanted` accepts becomes an
/// `ObjectstoAcquire` (its object, count `00726070`, the container, state 1) added to
/// `ObjectList` (`005ae3d0`); every walked item is deleted (`004459e0(1)`).
fn collect_container_items(
    e: &mut Engine,
    base: u32,
    container: u32,
    changes: u32,
    wanted: impl Fn(&mut Engine, u32) -> bool,
) {
    let count = typed_call!(
        crate::forms::FAMILY,
        0x004c_8fd0,
        crate::forms::actor_inventory::visible_stack_count(
            e,
            crate::word_as(changes),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32();
    let mut index = 0i32;
    while index < count {
        let item = typed_call!(
            crate::forms::FAMILY,
            0x004c_94f0,
            crate::forms::actor_inventory::stack_by_index(
                e,
                crate::word_as(changes),
                crate::word_as(index)
            )
        )
        .into_ret()
        .u32();
        if item != 0 {
            if wanted(e, item) {
                let entry = new_acquire_entry(e);
                let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                e.mem.set_u32(entry + ACQUIRE_FORM, object);
                let item_count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                e.mem.set_u32(entry + ACQUIRE_COUNT, item_count);
                e.mem.set_u32(entry + ACQUIRE_REFERENCE, container);
                e.mem.set_u32(entry + ACQUIRE_STATE, 1);
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), entry);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_e3d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                            e,
                            crate::word_as(base + OBJECT_LIST),
                            crate::word_as(slot)
                        )
                    );
                });
            }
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
        index += 1;
    }
}

// Typed from 00910e20
/// `LowProcess::BuildMulitTargetObjectList` (engine map; `thiscall`, three stack words: the
/// actor, a container and an object type, `RET 0xc`). With a container that has inventory
/// changes (`HasContainer`, `GetInventoryChanges`), by the type (the exe's byte map `0091199c`
/// and jump table `00911984`): 0xc takes its weapons, 0x13 its armor, weapons and ammo, 0x14
/// those and clothing, 0x16 the weapons `006450c0` accepts, 0x17 those `004c0c30` accepts
/// ([`collect_container_items`]). Without one, `eFormType` becomes the type and the references
/// near the actor go through the acquire callback (`0090dd80`, by
/// `TESDataHandler::EnumReferencesCloseToPoint`): around the running package's search location
/// (its radius as a `float`, else `SEARCH_RADIUS_MAX` for an interior cell or the acquire
/// radius setting; a debug print for a search location without a cell) when the actor has a
/// cell and the current package one, else around the actor with the package's acquire radius
/// (`GetAcquireRadius`, else the setting). Then `eFormType`, `pObjecttoAcquire` and
/// `pFactiontoAcquire` are cleared and the list is ordered (slot `+0x818`).
pub fn low_process_build_mulit_target_object_list(
    e: &mut Engine,
    this: Ptr<LowProcess>,
    actor: u32,
    container: u32,
    kind: u32,
) {
    let base = this.addr();
    let has_container = if container != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(container))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    let changes = if has_container != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(container)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if changes != 0 {
        match kind.wrapping_sub(0xc) {
            0 => collect_container_items(e, base, container, changes, |e, item| {
                item_object_as(e, item, WEAPON_DESCRIPTOR) != 0
            }),
            7 => collect_container_items(e, base, container, changes, |e, item| {
                let armor = item_object_as(e, item, ARMOR_DESCRIPTOR);
                let weapon = item_object_as(e, item, WEAPON_DESCRIPTOR);
                let ammo = item_object_as(e, item, AMMO_DESCRIPTOR);
                armor != 0 || weapon != 0 || ammo != 0
            }),
            8 => collect_container_items(e, base, container, changes, |e, item| {
                let armor = item_object_as(e, item, ARMOR_DESCRIPTOR);
                let weapon = item_object_as(e, item, WEAPON_DESCRIPTOR);
                let ammo = item_object_as(e, item, AMMO_DESCRIPTOR);
                let clothing = item_object_as(e, item, CLOTHING_DESCRIPTOR);
                armor != 0 || weapon != 0 || ammo != 0 || clothing != 0
            }),
            10 => collect_container_items(e, base, container, changes, |e, item| {
                let weapon = item_object_as(e, item, WEAPON_DESCRIPTOR);
                weapon != 0
                    && typed_call!(
                        crate::game_update::FAMILY,
                        0x0064_50c0,
                        crate::game_update::readers::is_melee(e, crate::word_as(weapon))
                    )
                    .into_ret()
                    .bool()
            }),
            11 => collect_container_items(e, base, container, changes, |e, item| {
                let weapon = item_object_as(e, item, WEAPON_DESCRIPTOR);
                weapon != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x004c_0c30,
                        crate::forms::component_queries::inventorychanges_get_weapon_type(
                            e,
                            crate::word_as(weapon)
                        )
                    )
                    .into_ret()
                    .bool()
            }),
            _ => {}
        }
        return;
    }
    let mut cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    e.with_stack(0x20, |e, locals| {
        let point = locals.addr();
        let temp = locals.addr() + 0xc;
        let radius_at = locals.addr() + 0x18;
        let position = e.vcall(actor, ACTOR_GET_LOCATION_SLOT, &args![]).u32();
        for i in 0..3 {
            let word = e.mem.u32(position + 4 * i);
            e.mem.set_u32(point + 4 * i, word);
        }
        e.mem.set_u32(base + FORM_TYPE_FOR_LOCATION, kind);
        e.mem.set_u32(radius_at, x87_store32(0.0));
        let running = e.vcall(base, GET_PACKAGE_RUNNING_SLOT, &args![]).u32();
        let searches = cell != 0 && {
            let package = e.vcall(base, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0067_2f20,
                crate::forms::package::search_location(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                != 0
        };
        if searches {
            let search_radius = typed_call!(
                crate::forms::FAMILY,
                0x0067_58a0,
                crate::forms::package_place::search_location_radius(
                    e,
                    crate::word_as(running),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            cell = typed_call!(
                crate::forms::FAMILY,
                0x0067_57e0,
                crate::forms::package_place::search_location_cell(
                    e,
                    crate::word_as(running),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            let coord = typed_call!(
                crate::forms::FAMILY,
                0x0067_5830,
                crate::forms::package_place::search_location_coord(
                    e,
                    crate::word_as(running),
                    crate::word_as(temp),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            for i in 0..3 {
                let word = e.mem.u32(coord + 4 * i);
                e.mem.set_u32(point + 4 * i, word);
            }
            if cell != 0 {
                let radius = if search_radius > 0 {
                    x87_store32(f64::from(search_radius))
                } else if typed_call!(
                    crate::game_update::FAMILY,
                    0x0042_5fd0,
                    crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
                {
                    x87_quiet_bits(e.global::<u32>(SEARCH_RADIUS_MAX))
                } else {
                    let at = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(ACQUIRE_RADIUS_SETTING)
                        )
                    )
                    .into_ret()
                    .u32();
                    x87_quiet_bits(e.mem.u32(at))
                };
                e.mem.set_u32(radius_at, radius);
            } else {
                let name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
                )
                .into_ret()
                .u32();
                e.call(
                    SAVE_DEBUG_PRINT,
                    &args![INVALID_SEARCH_LOCATION_FORMAT, name],
                );
            }
            let radius = x87_quiet_bits(e.mem.u32(radius_at));
            let handler = e.global::<u32>(DATA_HANDLER);
            typed_call!(
                crate::forms::FAMILY,
                0x0046_f280,
                crate::forms::components::tes_data_handler_enum_references_close_to_point(
                    e,
                    crate::word_as(handler),
                    crate::word_as(cell),
                    crate::word_as(point),
                    crate::word_as(radius),
                    crate::word_as(point),
                    crate::word_as(radius),
                    crate::word_as(COLLECT_TARGET_CALLBACK),
                    crate::word_as(actor)
                )
            );
        } else {
            let has_radius = e.vcall(base, GET_CURRENT_PACKAGE_SLOT, &args![]).u32() != 0 && {
                let package = e.vcall(base, GET_CURRENT_PACKAGE_SLOT, &args![]).u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0067_28a0,
                    crate::forms::package::acquire_radius(
                        e,
                        crate::word_as(package),
                        crate::word_as(actor),
                        crate::word_as(radius_at)
                    )
                )
                .into_ret()
                .bool()
            };
            if !has_radius {
                let at = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(ACQUIRE_RADIUS_SETTING)
                    )
                )
                .into_ret()
                .u32();
                let value = x87_quiet_bits(e.mem.u32(at));
                e.mem.set_u32(radius_at, value);
            }
            let radius = x87_quiet_bits(e.mem.u32(radius_at));
            let position = e.vcall(actor, ACTOR_GET_LOCATION_SLOT, &args![]).u32();
            let handler = e.global::<u32>(DATA_HANDLER);
            typed_call!(
                crate::forms::FAMILY,
                0x0046_f280,
                crate::forms::components::tes_data_handler_enum_references_close_to_point(
                    e,
                    crate::word_as(handler),
                    crate::word_as(cell),
                    crate::word_as(point),
                    crate::word_as(radius),
                    crate::word_as(position),
                    crate::word_as(radius),
                    crate::word_as(COLLECT_TARGET_CALLBACK),
                    crate::word_as(actor)
                )
            );
        }
    });
    e.mem.set_u32(base + FORM_TYPE_FOR_LOCATION, 0);
    e.mem.set_u32(base + OBJECT_TO_ACQUIRE, 0);
    e.mem.set_u32(base + FACTION_TO_ACQUIRE, 0);
    e.vcall(base, EVALUATE_ORDER_ACQUIRE_LIST_SLOT, &args![actor]);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0090_82d0,
            low_process_get_target_for_package(Ptr<LowProcess>, Ptr, Ptr) -> u32
        ),
        entry!(
            0x0090_a1a0,
            low_process_check_for_new_package(Ptr<LowProcess>, Ptr, u8) -> bool
        ),
        entry!(0x0090_ad40, low_process_update(Ptr<LowProcess>, Ptr)),
        entry!(
            0x0091_0e20,
            low_process_build_mulit_target_object_list(Ptr<LowProcess>, u32, u32, u32)
        ),
    ]
}
