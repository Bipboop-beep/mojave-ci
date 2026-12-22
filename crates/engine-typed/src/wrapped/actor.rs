use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
use engine_core::x87::{x87_quiet, x87_step};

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

/// `ProcessLists *` (the singleton object itself).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `PlayerCharacter *`.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// A global pointer to the object that `004226e0` is called on.
const SHUTDOWN_CHECK_OBJECT_POINTER: u32 = 0x011c_3f2c;

// ---------------------------------------------------------------------------
// Helpers shared with the part files

/// `TESObjectREFR`'s base form (`004181e0`).
pub(crate) fn base_form(e: &mut Engine, this: Ptr<Actor>) -> Ptr {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .ptr()
}

/// The reference's `ExtraDataList` (`005d43c0`).
pub(crate) fn extra_data_list(e: &mut Engine, this: Ptr<Actor>) -> Ptr {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    )
    .into_ret()
    .ptr()
}
/// Offset of the actor-value owner sub-object inside an `Actor`.
const ACTOR_VALUE_OWNER: u32 = 0xa4;

/// Copies three words (a `NiPoint3`).
fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// The actor's process (`008d8520`).
fn actor_process(e: &mut Engine, this: Ptr<Actor>) -> Ptr {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr()
}
/// The calendar singleton (`ECX` of the two calendar getters below).
const CALENDAR_OBJECT: u32 = 0x011d_e7b8;
/// The text `"Lily"` the transitions look for in a reference's name.
const LILY_TEXT: u32 = 0x0102_fdc8;
/// The object `0040fbf0(flag)` and `0040fba0()` are called on.
const PROCESS_LOCK: u32 = 0x011f_11a0;
/// A global pointer to an object tested with `0042ce10`.
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// A global pointer to an object tested with `0047c850`.
const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
/// `HighProcess::HighProcess` (Xbox PDB), object size `0x46c`.
const HIGH_PROCESS_CONSTRUCTOR: u32 = 0x008d_7510;
/// Constructor of the low process (object size `0xb4`).
const LOW_PROCESS_CONSTRUCTOR: u32 = 0x0090_6dc0;
/// Constructor of the middle-low process (object size `0xc8`).
const MIDDLE_LOW_PROCESS_CONSTRUCTOR: u32 = 0x0092_c950;
/// Constructor of the middle-high process (object size `0x25c`).
const MIDDLE_HIGH_PROCESS_CONSTRUCTOR: u32 = 0x0091_3fe0;
/// The callback `00883800` passes to that enumeration.
const ENUM_CALLBACK: u32 = 0x0090_d480;
/// The object `00891170` is called with.
const ZERO_POINT: u32 = 0x011f_426c;
/// `FLT_MAX` as a `double`.
const FLT_MAX_DOUBLE: u32 = 0x0102_31b0;
/// `0.0` as a `double`.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `1.0` as a `double`.
const ONE_DOUBLE: u32 = 0x0101_2070;
/// `0.5` as a `double`.
const HALF_DOUBLE: u32 = 0x0101_1588;
/// `5000.0f`.
const ENUM_RADIUS_FLOAT: u32 = 0x0103_0020;

/// The actor's current process (`this + 0x68`).
fn process_of(e: &Engine, this: Ptr<Actor>) -> u32 {
    e.get(this, Actor::pCurrentProcess).addr()
}

/// The level of `process` (`0045cd60`).
fn process_level(e: &mut Engine, process: u32) -> i32 {
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
        .into_ret()
        .i32()
}

/// The type word of a package (`0041ca90`).
fn package_type(e: &mut Engine, package: u32) -> u32 {
    typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    )
    .into_ret()
    .u32()
}

/// The object `ECX` points at in `004226e0(*SHUTDOWN_CHECK_OBJECT_POINTER)`.
fn shutdown_check(e: &mut Engine) -> bool {
    let object = e.global::<u32>(SHUTDOWN_CHECK_OBJECT_POINTER);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(object))
    )
    .into_ret()
    .bool()
}

/// `Calendar::GetHour` of the calendar singleton.
fn calendar_hour(e: &mut Engine) -> f64 {
    typed_call!(
        crate::save::FAMILY,
        0x0086_7da0,
        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR_OBJECT))
    )
    .into_ret()
    .f64()
}

/// The constant 'double' stored at `addr`.
fn double_at(e: &Engine, addr: u32) -> f64 {
    e.global::<f64>(addr)
}

/// Replaces the actor's process with `new_process`: `new_process.vcall(4)(old)`,
/// the old process's deleting destructor, and the store into `this + 0x68`.
fn swap_process(e: &mut Engine, this: Ptr<Actor>, new_process: u32) {
    let old = process_of(e, this);
    e.vcall(new_process, 4, &args![old]);
    let old = process_of(e, this);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    e.set(this, Actor::pCurrentProcess, Ptr::new(new_process));
}

/// Allocates `size` bytes with `operator new` and runs `constructor` on them
/// (null stays null).
fn construct_process(e: &mut Engine, size: u32, constructor: u32) -> u32 {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if memory != 0 {
        e.call(constructor, &args![memory]).u32()
    } else {
        0
    }
}

/// Ends an interrupt package when the actor's package is an interrupt package
/// that the actor does not need any more; the opening test the process
/// transitions share (`008d8520` process, its virtual `+0x27c` package of type
/// `0x1c`, then its virtual `+0x2d8`).
fn end_interrupt_if_requested(e: &mut Engine, this: Ptr<Actor>) {
    if actor_process(e, this).is_null() {
        return;
    }
    let process = actor_process(e, this).addr();
    let package = e.vcall(process, 0x27c, &args![]).u32();
    if package != 0 && package_type(e, package) == 0x1c {
        let process = actor_process(e, this).addr();
        if e.vcall(process, 0x2d8, &args![]).bool() {
            typed_call!(
                crate::ai::FAMILY,
                0x0088_1680,
                crate::ai::actor_core_packages::end_interrupt_package(
                    e,
                    crate::word_as(this),
                    crate::word_as(false)
                )
            );
        }
    }
}

/// Enters the guard object (`0040fbf0(flag)`).
fn guard_enter(e: &mut Engine, flag: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(PROCESS_LOCK), crate::word_as(flag))
    );
}

/// Leaves the guard object (`0040fba0()`).
fn guard_leave(e: &mut Engine) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(PROCESS_LOCK))
    );
}

/// The test the transitions end with: the process's virtual `+0x31c`, or a
/// current package (virtual `+0x22c`) that `0067a460` accepts; when it holds,
/// the process's virtual `+0x450` with 1. `package` is the package already
/// read by the caller (`0` to read it from the process).
fn request_process_update(e: &mut Engine, this: Ptr<Actor>, package: Option<u32>) {
    let process = process_of(e, this);
    let mut wanted = e.vcall(process, 0x31c, &args![]).bool();
    if !wanted {
        wanted = match package {
            Some(package) => {
                package != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0067_a460,
                        crate::forms::package_flags::pack_flag_800000(e, crate::word_as(package))
                    )
                    .into_ret()
                    .bool()
            }
            None => {
                let process = process_of(e, this);
                e.vcall(process, 0x22c, &args![]).u32() != 0 && {
                    let process = process_of(e, this);
                    let package = e.vcall(process, 0x22c, &args![]).u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0067_a460,
                        crate::forms::package_flags::pack_flag_800000(e, crate::word_as(package))
                    )
                    .into_ret()
                    .bool()
                }
            }
        };
    }
    if wanted {
        let process = process_of(e, this);
        e.vcall(process, 0x450, &args![1u32]);
    }
}

/// The equip step of the transitions: when the reference has container
/// changes, the worn item of slot 5 goes to the process's virtual `+0x160`.
fn worn_item(e: &mut Engine, changes: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x004c_8c10,
        crate::forms::inventory_stacks::worn_item_at_slot(
            e,
            crate::word_as(changes),
            crate::word_as(5u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 00881d30
/// Moves the actor to the high process, building and registering a new one unless it is there already. Always true.
pub fn fn_00881d30(e: &mut Engine, this: Ptr<Actor>) -> bool {
    let old_process = process_of(e, this);
    if old_process == 0 || process_level(e, old_process) == 0 {
        // No process, or already high.
        let process = process_of(e, this);
        if process != 0 && e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0 {
            let list = extra_data_list(e, this);
            let changes = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8520,
                crate::extra_data::access::container_changes(e, crate::word_as(list))
            )
            .into_ret()
            .u32();
            if changes != 0 {
                let mut with_node = false;
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0056_6950,
                    crate::ai::movement::force_next_update(e, crate::word_as(this))
                )
                .into_ret()
                .bool()
                    && e.vcall(this.addr(), 0x21c, &args![]).bool()
                {
                    let name = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_d520,
                        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    if typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_7750,
                        crate::crt::unplaced_b_g5::strstr(
                            e,
                            crate::word_as(name),
                            crate::word_as(LILY_TEXT)
                        )
                    )
                    .addr()
                        != 0
                    {
                        let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
                        let worn = worn_item(e, changes);
                        let process = process_of(e, this);
                        e.vcall(process, 0x160, &args![worn, node, 1u32]);
                        with_node = true;
                    }
                }
                if !with_node {
                    let worn = worn_item(e, changes);
                    let process = process_of(e, this);
                    e.vcall(process, 0x160, &args![worn, 0u32, 1u32]);
                }
            }
            request_process_update(e, this, None);
        }
        return true;
    }

    // A lower process: build a high one.
    let ignore_flag = {
        let object = e.global::<u32>(SAVE_LOAD_GAME);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
            || typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, this))
    };
    e.mem.set_u8(this.addr() + 0x83, 0);
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(this))
    )
    .into_ret()
    .i32()
        != 1
    {
        let process = actor_process(e, this).addr();
        e.vcall(process, 0x84, &args![this]);
    }
    let animation_flag = typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(this))
    )
    .into_ret()
    .bool();
    if !animation_flag && process_of(e, this) != 0 && !ignore_flag {
        let process = process_of(e, this);
        e.vcall(process, 0x24, &args![this, 1u32]);
    }
    // The result (a "fleeing" flag) is stored by the game and never read.
    typed_call!(
        crate::ai_queries::FAMILY,
        0x008a_6650,
        crate::ai_queries::queries::is_fleeing(e, crate::word_as(this), crate::word_as(0u32))
    );
    guard_enter(e, 0);
    if !e.vcall(this.addr(), 0x22c, &args![0u32]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_e2b0,
            crate::ai::process_lists::add_alive_actor(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(this)
            )
        );
    }
    let mut level = 3;
    let mut package = 0;
    if process_of(e, this) != 0 {
        let process = process_of(e, this);
        level = process_level(e, process);
        package = e.vcall(process, 0x22c, &args![]).u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0096_d470,
            crate::ai::process_lists::remove_reference(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(this),
                crate::word_as(level as u32)
            )
        );
    }
    let mut wants_move = false;
    let mut flag_12 = false;
    let float_pointer = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let value = e.mem.f32(float_pointer) as f64;
    if value == double_at(e, FLT_MAX_DOUBLE) {
        wants_move = true;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5770,
            crate::cell_refs::methods::x_angle(e, crate::word_as(this), crate::word_as(0.0f32))
        );
        let owner = this.addr() + ACTOR_VALUE_OWNER;
        if e.vcall(owner, 4, &args![0x10u32]).f64() > double_at(e, ZERO_DOUBLE) {
            flag_12 = true;
        }
    } else {
        let note = typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        // 00882116: `00891170` takes no stack word; the pushed note object is
        // the word of `004390c0`.
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_90c0,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                e,
                crate::word_as(note + 0x10),
                crate::word_as(ZERO_POINT)
            )
        )
        .into_ret()
        .bool()
        {
            wants_move = true;
        }
    }
    if !wants_move {
        let object = e.global::<u32>(SAVE_LOAD_GAME);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
            && (2..=3).contains(&level)
        {
            wants_move = true;
        }
    }
    let mut failed = true;
    if wants_move
        && typed_call!(
            crate::ai::FAMILY,
            0x0088_1860,
            crate::ai::actor_core_packages::move_to_navmesh_point(
                e,
                crate::word_as(this),
                crate::word_as(flag_12)
            )
        )
        .into_ret()
        .bool()
    {
        failed = false;
    }
    if failed {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this))
        );
    }

    let new_process = construct_process(e, 0x46c, HIGH_PROCESS_CONSTRUCTOR);
    swap_process(e, this, new_process);
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0 {
        let form = base_form(e, this).addr();
        let first = e.vcall(form, 0x180, &args![]).u32();
        let second = e.vcall(this.addr(), 0x1d0, &args![]).u32();
        let process = process_of(e, this);
        e.vcall(process, 0x6c8, &args![second, first]);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d450,
        crate::ai::process_lists::add_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    guard_leave(e);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_a1a0,
        crate::ai::process_tasks::highprocess_clear(
            e,
            crate::word_as(new_process),
            crate::word_as(this)
        )
    );
    e.vcall(new_process, 0x58, &args![]);
    let list = extra_data_list(e, this);
    let changes = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    if changes != 0 {
        if typed_call!(
            crate::ai::FAMILY,
            0x0056_6950,
            crate::ai::movement::force_next_update(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_7750,
                crate::crt::unplaced_b_g5::strstr(
                    e,
                    crate::word_as(name),
                    crate::word_as(LILY_TEXT)
                )
            )
            .addr()
                != 0
                && e.vcall(this.addr(), 0x21c, &args![]).bool()
            {
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
                typed_call!(
                    crate::forms::FAMILY,
                    0x005f_9e00,
                    crate::forms::creature::init_default_worn(
                        e,
                        crate::word_as(form),
                        crate::word_as(this),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        let worn = worn_item(e, changes);
        if level != 1 {
            let process = process_of(e, this);
            e.vcall(process, 0x160, &args![worn, 0u32, 0u32]);
        }
    }
    request_process_update(e, this, Some(package));
    let process = process_of(e, this);
    e.vcall(process, 0x48, &args![]);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_6a40,
        crate::ai::actor_packages::unlock_lock_doors_procedure(e, crate::word_as(this))
    );
    if animation_flag {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_0680,
            crate::ai::actor_p3::fn_008a0680(
                e,
                crate::word_as(this),
                crate::word_as(level as u32),
                crate::word_as(0u32)
            )
        );
    }
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr();
    let mut may_ragdoll = true;
    let mut character = 0;
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
        == 0x2b
    {
        character = this.addr();
    }
    if character != 0 && node != 0 && !e.vcall(character, 0x38c, &args![]).bool() {
        may_ragdoll = false;
    }
    if e.vcall(this.addr(), 0x22c, &args![1u32]).bool() && may_ragdoll {
        let list = extra_data_list(e, this);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d6d0,
            crate::extra_data::packages::rag_doll_data(e, crate::word_as(list))
        )
        .into_ret()
        .u32()
            == 0
        {
            let list = extra_data_list(e, this);
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0042_2b90,
                crate::extra_data::followers::saved_havok_data(e, crate::word_as(list))
            )
            .into_ret()
            .u32()
                == 0
            {
                e.set(this, Actor::bDeadFlag, true);
            }
        }
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008e_4e50,
        crate::ai::active_process::attach_shape_phantom(
            e,
            crate::word_as(new_process),
            crate::word_as(this)
        )
    );
    e.vcall(this.addr(), 0x1fc, &args![0u32]);
    if e.get(this, Actor::bDeadFlag) && node != 0 {
        wake_from_death_pose(e, this, node);
    }
    if node != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(this))
        );
    }
    let process = actor_process(e, this).addr();
    let current = typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if current != 0 && package_type(e, current) == 6 {
        e.vcall(process, 0x284, &args![0u32]);
    }
    if !e.vcall(this.addr(), 0x22c, &args![0u32]).bool() && (level == 3 || level == 2) {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_26e0,
            crate::ai::actor_magic::cast_permanent_magic(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    if process != 0 && e.vcall(process, 0x360, &args![]).bool() {
        let target = e.vcall(process, 0x128, &args![]).u32();
        if target != 0 {
            let target = e.vcall(process, 0x128, &args![]).u32();
            if e.vcall(target, 0x100, &args![]).bool() {
                let target = e.vcall(process, 0x128, &args![]).u32();
                if target != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0093_1850,
                        crate::ai::mobile_object::current_process_type(e, crate::word_as(target))
                    )
                    .into_ret()
                    .i32()
                        != 0
                {
                    e.vcall(process, 0x364, &args![0u32]);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0096_d470,
                        crate::ai::process_lists::remove_reference(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(this),
                            crate::word_as(0u32)
                        )
                    );
                    e.vcall(process, 0x364, &args![1u32]);
                }
            }
        }
    }
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0 {
        let value = e.vcall(this.addr(), 0x1d0, &args![]).u32();
        let object = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::setup::FAMILY,
            0x00b5_cbd0,
            crate::setup::lists::shadow_light_of(e, crate::word_as(object), crate::word_as(value))
        );
    }
    let mover = e.get(this, Actor::pActorMover).addr();
    typed_call!(
        crate::ai::FAMILY,
        0x009d_c7f0,
        crate::ai::actor_mover::react_to_process_level(e, crate::word_as(mover))
    );
    let process = actor_process(e, this).addr();
    if e.vcall(process, 0x20c, &args![]).u32() == 0 {
        let process = actor_process(e, this).addr();
        if !e.vcall(process, 0x228, &args![this]).bool() && !ignore_flag {
            let process = actor_process(e, this).addr();
            let package = e.vcall(process, 0x22c, &args![]).u32();
            if package != 0 {
                let process = actor_process(e, this).addr();
                let attached = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0049_3bb0,
                    crate::ai_queries::queries::byte_at_104(e, crate::word_as(this))
                )
                .into_ret()
                .u8() as u32;
                e.vcall(process, 0xb0, &args![this, package, attached]);
            }
        }
    }
    let process = process_of(e, this);
    e.vcall(process, 0x7a8, &args![this]);
    true
}

/// The part of `00881d30` that wakes an actor flagged `bDeadFlag` whose 3D
/// `node` is loaded: forces the death-pose animation section when the
/// animation has it, or knocks the node down, then clears the flag.
fn wake_from_death_pose(e: &mut Engine, this: Ptr<Actor>, node: u32) {
    e.vcall(this.addr(), 0x2a0, &args![]);
    let animation = typed_call!(
        crate::ai::FAMILY,
        0x008b_70d0,
        crate::ai::actor_frame::actor_animation(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let controller = e.get(this, Actor::pRagdollController).addr();
    if controller != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_c150,
            crate::havok::ragdoll_motion::disable_ragdoll_anim(
                e,
                crate::word_as(controller),
                crate::word_as(1u32)
            )
        );
    }
    let penetration = e.get(this, Actor::pPenetrationDetection).addr();
    if penetration != 0 {
        e.with_stack(0x20, |e, scratch| {
            let object = typed_call!(crate::ai::FAMILY, 0x0093_1ed0, crate::ai::movement::controller_word(e, crate::word_as(this), crate::word_as(scratch))).into_ret().u32();
            let value = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(object))).into_ret().u32();
            typed_call!(crate::havok::FAMILY, 0x00ca_2ad0, crate::havok::triangle_and_weapon_shapes::support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state::without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(e, crate::word_as(penetration), crate::word_as(node), crate::word_as(value)));
        });
    }
    if animation != 0
        && typed_call!(
            crate::animation::FAMILY,
            0x0049_4710,
            crate::animation::anim_object::group_loaded(
                e,
                crate::word_as(animation),
                crate::word_as(0xe0u32)
            )
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_55c0,
            crate::animation::anim_object::force_section(
                e,
                crate::word_as(animation),
                crate::word_as(0x14u32),
                crate::word_as(0xe0u32),
                crate::word_as(u32::MAX),
                crate::word_as(0.0f32),
                crate::word_as(u32::MAX)
            ); words animation, 0x14u32, 0xe0u32, u32::MAX, 0.0f32, u32::MAX);
        let current = typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(1u32)
            )
        )
        .addr();
        if current != 0 {
            if !e.vcall(this.addr(), 0x38c, &args![]).bool() {
                let time = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_8100,
                    crate::forms::fields::read_f32_at_30(e, crate::word_as(current))
                )
                .into_ret()
                .f32();
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_adb0,
                    crate::ai::fields::combatgroup_write_f32_at_48(
                        e,
                        crate::word_as(current),
                        crate::word_as(time)
                    )
                );
                let time = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_8100,
                    crate::forms::fields::read_f32_at_30(e, crate::word_as(current))
                )
                .into_ret()
                .f32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1180,
                    crate::animation::anim_object::update(
                        e,
                        crate::word_as(animation),
                        crate::word_as(this),
                        crate::word_as(0.0f32),
                        crate::word_as(time)
                    )
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_3900,
                    crate::animation::anim_object::update_movement(
                        e,
                        crate::word_as(animation),
                        crate::word_as(this)
                    )
                );
            } else {
                let group = typed_call!(
                    crate::animation::FAMILY,
                    0x0048_f7f0,
                    crate::animation::anim_object::sequence_group(e, crate::word_as(current))
                )
                .addr();
                // 008826d3: the pushed 1 is the word of `005f3780`.
                let time = typed_call!(
                    crate::animation::FAMILY,
                    0x005f_3780,
                    crate::animation::anim_group::time_at(
                        e,
                        crate::word_as(group),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .f32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1180,
                    crate::animation::anim_object::update(
                        e,
                        crate::word_as(animation),
                        crate::word_as(this),
                        crate::word_as(0.0f32),
                        crate::word_as(time)
                    )
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_3900,
                    crate::animation::anim_object::update_movement(
                        e,
                        crate::word_as(animation),
                        crate::word_as(this)
                    )
                );
                knock_down(e, this, node, true);
            }
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0089_f580,
            crate::ai::actor_p3::fn_0089f580(e, crate::word_as(this))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008a_1800,
            crate::ai::actor_p3::actor_set_life_state(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
    } else if e.get(this, Actor::bDeadFlag) {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_1800,
            crate::ai::actor_p3::actor_set_life_state(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
        knock_down(e, this, node, false);
    }
    let process = process_of(e, this);
    e.vcall(process, 0x28, &args![]);
    e.set(this, Actor::bDeadFlag, false);
}

/// The knock-down both branches of [`wake_from_death_pose`] end with: builds
/// a vector (0, 1, 0) rotated by a z angle and calls
/// `DoKnockDown(node, vector, 1, 0.0, 1)`, then the actor's virtual `+0x48`
/// with 4. The angle is the float at `+8` of `00430830` (and the node a fresh
/// `0043fcd0`) when `from_reference_float`, else the actor's virtual `+0x2bc`
/// result and the caller's `node`.
fn knock_down(e: &mut Engine, this: Ptr<Actor>, node: u32, from_reference_float: bool) {
    e.with_stack(0x40, |e, frame| {
        let matrix = frame.addr();
        let vector = frame.addr() + 0x24;
        let rotated = frame.addr() + 0x30;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let angle = if from_reference_float {
            let pointer = typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0830,
                crate::extra_data::objects::angles_of(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            x87_quiet(e.mem.f32(pointer + 8))
        } else {
            e.vcall(this.addr(), 0x2bc, &args![0u32]).f32()
        };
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
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, vector, 0.0f32, 1.0f32, 0.0f32)
        );
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(matrix),
                crate::word_as(rotated),
                crate::word_as(vector)
            )
        )
        .addr();
        copy_point(e, result, vector);
        let node = if from_reference_float {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(this))
            )
            .addr()
        } else {
            node
        };
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_b670,
            crate::havok::blend_controller::bhk_blend_controller_do_knock_down(
                e,
                crate::word_as(node),
                crate::word_as(vector),
                crate::word_as(1u32),
                crate::word_as(0.0f32),
                crate::word_as(1u32)
            )
        );
        e.vcall(this.addr(), 0x48, &args![4u32]);
    });
}

/// The opening the low, middle-low and middle-high transitions share: when the
/// actor is in the high process (level 0), stamps its last-seen time, resets
/// its process (`reset_process` is true for the low and middle-low
/// transitions) and registers the shader value with the accumulator.
fn leave_high_process(e: &mut Engine, this: Ptr<Actor>, reset_process: bool) {
    if process_of(e, this) != 0 {
        let process = process_of(e, this);
        if process_level(e, process) == 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0088_1d10,
                crate::ai::actor_core_packages::note_last_seen(e, crate::word_as(this))
            );
            if reset_process {
                let process = process_of(e, this);
                typed_call!(
                    crate::ai::FAMILY,
                    0x008e_56b0,
                    crate::ai::methods::highprocess_invoke_ni_pointer_set(
                        e,
                        crate::word_as(process)
                    )
                );
            }
            let accumulator = typed_call!(
                crate::render::FAMILY,
                0x00b4_f5c0,
                crate::render::passes::shader_accumulator(e)
            )
            .into_ret()
            .u32();
            if accumulator != 0 {
                let value = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_6050,
                    crate::shader::accumulator_passes::remove_reference(
                        e,
                        crate::word_as(accumulator),
                        crate::word_as(value)
                    )
                );
            }
        }
    }
}

/// The "killed or not" step of the low-process transitions: with the actor's
/// virtual `+0x2e8` true, runs the death hooks; otherwise an actor whose
/// virtual `+0x22c(0)` is true and which is in the high process gets its
/// virtual `+0xd4` with 1.
fn run_death_step(e: &mut Engine, this: Ptr<Actor>) {
    if e.vcall(this.addr(), 0x2e8, &args![]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_01c0,
            crate::ai::actor_reactions::do_death_stuff(e, crate::word_as(this))
        );
        let process = process_of(e, this);
        e.vcall(process, 0x354, &args![this]);
        typed_call!(
            crate::game_update::FAMILY,
            0x0056_5870,
            crate::game_update::scripts::reference_run_script(e, crate::word_as(this))
        );
    } else if e.vcall(this.addr(), 0x22c, &args![0u32]).bool() {
        let process = process_of(e, this);
        if process_level(e, process) == 0 {
            e.vcall(this.addr(), 0xd4, &args![1u32]);
        }
    }
}

/// Resets the actor's life state when `004f8960` says 6: `SetLifeState(0)`, the
/// process's virtual `+0xe8` with `0.0`, optionally the full health restore,
/// and the process's virtual `+0x420`.
fn reset_dead_state(e: &mut Engine, this: Ptr<Actor>, restore_health: bool, call_420: bool) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x004f_8960,
        crate::dispatch::refs::word_108(e, crate::word_as(this))
    )
    .into_ret()
    .i32()
        == 6
    {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_1800,
            crate::ai::actor_p3::actor_set_life_state(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        let process = process_of(e, this);
        e.vcall(process, 0xe8, &args![0.0f32]);
        if restore_health {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_0960,
                crate::ai::actor_p3::actor_restore_full_health_and_conditions(
                    e,
                    crate::word_as(this)
                )
            );
        }
        if call_420 {
            let process = process_of(e, this);
            e.vcall(process, 0x420, &args![this]);
        }
    }
}

/// Ends the interrupt package when the actor has a package that is an
/// interrupt package and the actor is neither flagged (`animation_flag`) nor
/// alarmed.
fn end_interrupt_unless_flagged(e: &mut Engine, this: Ptr<Actor>, animation_flag: bool) {
    let process = process_of(e, this);
    if e.vcall(process, 0x22c, &args![]).u32() == 0 {
        return;
    }
    let process = process_of(e, this);
    let package = e.vcall(process, 0x22c, &args![]).u32();
    if typed_call!(
        crate::forms::FAMILY,
        0x0067_8610,
        crate::forms::package::is_interrupt_package(e, crate::word_as(package))
    )
    .into_ret()
    .bool()
        && !animation_flag
        && !typed_call!(
            crate::ai::FAMILY,
            0x008a_61b0,
            crate::ai::actor_alert::is_alarmed(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0088_1680,
            crate::ai::actor_core_packages::end_interrupt_package(
                e,
                crate::word_as(this),
                crate::word_as(false)
            )
        );
    }
}

/// The scheduling step the three lower transitions end with, for process
/// `level` (3, 2 or 1) and `step` hours (the constant subtracted from the
/// calendar hour): re-times the new process and moves the actor between the
/// process lists, or hands it to `008a0680`.
fn schedule_in_process_lists(
    e: &mut Engine,
    this: Ptr<Actor>,
    old_level: i32,
    new_level: u32,
    animation_flag: bool,
    leave_hours: f64,
) {
    if animation_flag {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_0680,
            crate::ai::actor_p3::fn_008a0680(
                e,
                crate::word_as(this),
                crate::word_as(old_level as u32),
                crate::word_as(new_level)
            )
        );
    } else {
        let mut due = false;
        if e.vcall(this.addr(), 0x160, &args![]).bool() && e.mem.u8(this.addr() + 0x126) != 0 {
            due = true;
        } else if typed_call!(
            crate::ai::FAMILY,
            0x0088_42c0,
            crate::ai::actor_core_packages::is_following(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
            || typed_call!(
                crate::ai::FAMILY,
                0x0088_4110,
                crate::ai::actor_core_packages::is_escorter_behind(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
        {
            let process = actor_process(e, this).addr();
            let player = e.global::<u32>(PLAYER_POINTER);
            if e.vcall(process, 0x128, &args![]).u32() == player {
                due = true;
            }
        }
        if due {
            let hour = calendar_hour(e);
            let time = (x87_step(hour) - leave_hours).single();
            let process = process_of(e, this);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0069_3d50,
                crate::dispatch::refs::set_hour(e, crate::word_as(process), crate::word_as(time))
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0096_d470,
                crate::ai::process_lists::remove_reference(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this),
                    crate::word_as(new_level)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0096_d450,
                crate::ai::process_lists::add_reference(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this),
                    crate::word_as(new_level),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 00882b90
/// Moves the actor to the low process and ends what only the high process runs. Always true.
pub fn fn_00882b90(e: &mut Engine, this: Ptr<Actor>) -> bool {
    let process = process_of(e, this);
    if process != 0 && process_level(e, process) == 3 {
        return true;
    }
    leave_high_process(e, this, true);
    e.set(this, Actor::cCurrentSitSleepState, 0);
    end_interrupt_if_requested(e, this);
    if e.vcall(this.addr(), 0x274, &args![0u32]).bool()
        && !typed_call!(leaf::FAMILY, 0x0043_7bb0, leaf::byte_at_87(e, this))
            .into_ret()
            .bool()
    {
        e.vcall(this.addr(), 0x434, &args![0u32]);
    }
    guard_enter(e, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_e2f0,
        crate::ai::process_lists::remove_alive_actor(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_e6f0,
        crate::ai::process_lists::remove_actor_close_to_player(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this)
        )
    );
    reset_dead_state(e, this, true, true);
    let process = process_of(e, this);
    if process != 0 && e.vcall(process, 0x22c, &args![]).u32() != 0 {
        let process = process_of(e, this);
        let package = e.vcall(process, 0x22c, &args![]).u32();
        if package_type(e, package) == 0x1c {
            let process = process_of(e, this);
            let target = e.vcall(process, 0x128, &args![]).u32();
            if target != e.global::<u32>(PLAYER_POINTER) {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_1680,
                    crate::ai::actor_core_packages::end_interrupt_package(
                        e,
                        crate::word_as(this),
                        crate::word_as(false)
                    )
                );
            }
        }
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_61b0,
        crate::ai::actor_alert::is_alarmed(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
        && !e.vcall(this.addr(), 0x304, &args![]).bool()
    {
        let player = e.global::<u32>(PLAYER_POINTER);
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let in_cell = cell != 0 && {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
        };
        if !in_cell {
            typed_call!(
                crate::ai::FAMILY,
                0x0088_1680,
                crate::ai::actor_core_packages::end_interrupt_package(
                    e,
                    crate::word_as(this),
                    crate::word_as(false)
                )
            );
        }
    }
    let process = process_of(e, this);
    let level = process_level(e, process);
    typed_call!(
        crate::ai::FAMILY,
        0x008c_2b60,
        crate::ai::actor_magic::dispel_permanent_magic(e, crate::word_as(this))
    );
    if level == 1 || level == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_30a0,
            crate::ai::actor_magic::unload_permanent_magic(e, crate::word_as(this))
        );
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0082_4970,
        crate::magic::magic_target::dispel_all(e, crate::word_as(this.addr() + 0x94))
    );
    if !shutdown_check(e) {
        let object = e.global::<u32>(SAVE_LOAD_MANAGER);
        if !typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_3cb0,
                crate::ai::process_lists::tell_processes_reference(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this)
                )
            );
        }
    }
    run_death_step(e, this);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d470,
        crate::ai::process_lists::remove_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this),
            crate::word_as(level as u32)
        )
    );
    let continuing = typed_call!(
        crate::ai::FAMILY,
        0x008a_69d0,
        crate::ai::actor_packages::is_continuing_package_for_pc(e, crate::word_as(this))
    )
    .into_ret()
    .bool();
    let animation_flag = typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(this))
    )
    .into_ret()
    .bool();
    end_interrupt_unless_flagged(e, this, animation_flag);
    let new_process = construct_process(e, 0xb4, LOW_PROCESS_CONSTRUCTOR);
    let process = process_of(e, this);
    if e.vcall(process, 0x4c8, &args![]).u32() != 0 {
        let process = process_of(e, this);
        e.vcall(process, 0x540, &args![0u32, 0u32, 0u32]);
    }
    swap_process(e, this, new_process);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d450,
        crate::ai::process_lists::add_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this),
            crate::word_as(3u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    if !animation_flag && continuing {
        let process = process_of(e, this);
        e.vcall(process, 0x24, &args![this, 0u32]);
    }
    if e.global::<u32>(SHUTDOWN_CHECK_OBJECT_POINTER) != 0 && !shutdown_check(e) {
        if continuing {
            let process = process_of(e, this);
            e.vcall(process, 0x24, &args![this, 0u32]);
        }
        schedule_in_process_lists(e, this, level, 3, animation_flag, double_at(e, ONE_DOUBLE));
        e.mem.set_u8(this.addr() + 0x126, 1);
    }
    guard_leave(e);
    if level == 0 {
        let mover = e.get(this, Actor::pActorMover).addr();
        typed_call!(
            crate::ai::FAMILY,
            0x009d_c780,
            crate::ai::actor_mover::sync_level_changed(e, crate::word_as(mover))
        );
    }
    let process = process_of(e, this);
    e.vcall(process, 0x7a8, &args![this]);
    e.vcall(this.addr(), 0x4c, &args![0x0010_0000u32]);
    true
}

// Typed from 00883240
/// Moves the actor to the middle-low process. Always true.
pub fn fn_00883240(e: &mut Engine, this: Ptr<Actor>) -> bool {
    typed_call!(
        crate::ai::FAMILY,
        0x0096_e6f0,
        crate::ai::process_lists::remove_actor_close_to_player(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this)
        )
    );
    e.set(this, Actor::cCurrentSitSleepState, 0);
    let process = process_of(e, this);
    if process != 0 && process_level(e, process) == 2 {
        return true;
    }
    leave_high_process(e, this, true);
    end_interrupt_if_requested(e, this);
    let process = process_of(e, this);
    let level = process_level(e, process);
    typed_call!(
        crate::ai::FAMILY,
        0x008c_2b60,
        crate::ai::actor_magic::dispel_permanent_magic(e, crate::word_as(this))
    );
    if level == 1 || level == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_30a0,
            crate::ai::actor_magic::unload_permanent_magic(e, crate::word_as(this))
        );
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0082_4970,
        crate::magic::magic_target::dispel_all(e, crate::word_as(this.addr() + 0x94))
    );
    run_death_step(e, this);
    guard_enter(e, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d470,
        crate::ai::process_lists::remove_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this),
            crate::word_as(level as u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_e2f0,
        crate::ai::process_lists::remove_alive_actor(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this)
        )
    );
    if !shutdown_check(e) {
        let object = e.global::<u32>(SAVE_LOAD_MANAGER);
        if !typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_3cb0,
                crate::ai::process_lists::tell_processes_reference(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this)
                )
            );
        }
        let process = process_of(e, this);
        if process != 0 && e.vcall(process, 0x22c, &args![]).u32() != 0 {
            let process = process_of(e, this);
            let package = e.vcall(process, 0x22c, &args![]).u32();
            if package_type(e, package) == 5 {
                let process = process_of(e, this);
                e.vcall(process, 0x284, &args![0u32]);
            }
        }
    }
    reset_dead_state(e, this, true, true);
    let continuing = typed_call!(
        crate::ai::FAMILY,
        0x008a_69d0,
        crate::ai::actor_packages::is_continuing_package_for_pc(e, crate::word_as(this))
    )
    .into_ret()
    .bool();
    let new_process = construct_process(e, 0xc8, MIDDLE_LOW_PROCESS_CONSTRUCTOR);
    let animation_flag = typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(this))
    )
    .into_ret()
    .bool();
    if process_of(e, this) != 0 {
        end_interrupt_unless_flagged(e, this, animation_flag);
    }
    swap_process(e, this, new_process);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d450,
        crate::ai::process_lists::add_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this),
            crate::word_as(2u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    if !animation_flag && continuing {
        let process = process_of(e, this);
        e.vcall(process, 0x24, &args![this, 0u32]);
    }
    if e.global::<u32>(SHUTDOWN_CHECK_OBJECT_POINTER) != 0 && !shutdown_check(e) {
        if continuing {
            let process = process_of(e, this);
            e.vcall(process, 0x24, &args![this, 0u32]);
        }
        schedule_in_process_lists(e, this, level, 2, animation_flag, double_at(e, HALF_DOUBLE));
        e.mem.set_u8(this.addr() + 0x126, 1);
    }
    guard_leave(e);
    if level == 0 {
        let mover = e.get(this, Actor::pActorMover).addr();
        typed_call!(
            crate::ai::FAMILY,
            0x009d_c780,
            crate::ai::actor_mover::sync_level_changed(e, crate::word_as(mover))
        );
    }
    let process = process_of(e, this);
    e.vcall(process, 0x7a8, &args![this]);
    true
}

// Typed from 00883800
/// Moves the actor to the middle-high process and equips its worn item anew. Always true.
pub fn fn_00883800(e: &mut Engine, this: Ptr<Actor>) -> bool {
    typed_call!(
        crate::ai::FAMILY,
        0x0096_e6f0,
        crate::ai::process_lists::remove_actor_close_to_player(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this)
        )
    );
    let process = process_of(e, this);
    if process != 0 && process_level(e, process) == 1 {
        return true;
    }
    leave_high_process(e, this, false);
    end_interrupt_if_requested(e, this);
    let process = process_of(e, this);
    let current = e.vcall(process, 0x20c, &args![]).u32();
    if current != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0067_4d40,
            crate::forms::package::is_created(e, crate::word_as(current))
        )
        .into_ret()
        .bool()
    {
        let process = process_of(e, this);
        let package = e.vcall(process, 0x22c, &args![]).u32();
        if package != 0 {
            if !typed_call!(
                crate::ai::FAMILY,
                0x008a_61b0,
                crate::ai::actor_alert::is_alarmed(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0088_40f0,
                    crate::ai::actor_core_packages::package_flag_200(e, crate::word_as(package))
                )
                .into_ret()
                .bool()
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0088_40d0,
                    crate::ai::actor_core_packages::package_flag_1(e, crate::word_as(package))
                )
                .into_ret()
                .bool()
                && typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_6ca0,
                    crate::cell_refs::components::tesobjectcell_test_actor_base_get_faction_rank(
                        e,
                        crate::word_as(cell),
                        crate::word_as(this)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0088_1680,
                        crate::ai::actor_core_packages::end_interrupt_package(
                            e,
                            crate::word_as(this),
                            crate::word_as(false)
                        )
                    );
                }
            }
        } else if typed_call!(
            crate::ai::FAMILY,
            0x008a_61b0,
            crate::ai::actor_alert::is_alarmed(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
            && !e.vcall(this.addr(), 0x304, &args![]).bool()
        {
            let player = e.global::<u32>(PLAYER_POINTER);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            )
            .into_ret()
            .u32();
            if !typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_1680,
                    crate::ai::actor_core_packages::end_interrupt_package(
                        e,
                        crate::word_as(this),
                        crate::word_as(false)
                    )
                );
            }
        }
    }
    let process = process_of(e, this);
    let level = process_level(e, process);
    if e.vcall(this.addr(), 0x2e8, &args![]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_01c0,
            crate::ai::actor_reactions::do_death_stuff(e, crate::word_as(this))
        );
        let process = process_of(e, this);
        e.vcall(process, 0x354, &args![this]);
        typed_call!(
            crate::game_update::FAMILY,
            0x0056_5870,
            crate::game_update::scripts::reference_run_script(e, crate::word_as(this))
        );
    } else {
        let mut high = false;
        if e.vcall(this.addr(), 0x22c, &args![1u32]).bool() {
            let process = process_of(e, this);
            if process_level(e, process) == 0 {
                e.vcall(this.addr(), 0xd4, &args![1u32]);
                high = true;
            }
        }
        if !high {
            reset_dead_state(e, this, false, true);
        }
    }
    let kind = e.vcall(this.addr(), 0x214, &args![]).u32();
    if kind != 0 {
        let mut proceed = false;
        if e.vcall(this.addr(), 0x214, &args![]).u32() == 4
            || e.vcall(this.addr(), 0x214, &args![]).u32() == 9
            || {
                let process = process_of(e, this);
                e.vcall(process, 0x4c8, &args![]).u32() == 0
            }
        {
            let package = typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if package != 0 {
                let package = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0093_44a0,
                    crate::ai_queries::queries::current_package(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                if package_type(e, package) == 0x1a {
                    proceed = true;
                }
            }
        } else {
            proceed = true;
        }
        if proceed {
            let process = process_of(e, this);
            e.vcall(process, 0x2ac, &args![this]);
            let process = process_of(e, this);
            e.vcall(process, 0x214, &args![]);
        }
    }
    if e.vcall(this.addr(), 0x214, &args![]).u32() != 0
        && e.vcall(this.addr(), 0x214, &args![]).u32() != 4
        && e.vcall(this.addr(), 0x214, &args![]).u32() != 9
        && {
            let process = process_of(e, this);
            e.vcall(process, 0x4c8, &args![]).u32() == 0
        }
    {
        let process = process_of(e, this);
        e.vcall(process, 0x4c0, &args![this, 0u32, 0u32, 0x7fu32]);
        e.set(this, Actor::cCurrentSitSleepState, 0);
    }
    if !shutdown_check(e) {
        let object = e.global::<u32>(SAVE_LOAD_MANAGER);
        if !typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(object))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_3cb0,
                crate::ai::process_lists::tell_processes_reference(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this)
                )
            );
        }
    }
    guard_enter(e, 0);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d470,
        crate::ai::process_lists::remove_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this),
            crate::word_as(level as u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_e2f0,
        crate::ai::process_lists::remove_alive_actor(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this)
        )
    );
    reset_dead_state(e, this, true, false);
    let continuing = typed_call!(
        crate::ai::FAMILY,
        0x008a_69d0,
        crate::ai::actor_packages::is_continuing_package_for_pc(e, crate::word_as(this))
    )
    .into_ret()
    .bool();
    let new_process = construct_process(e, 0x25c, MIDDLE_HIGH_PROCESS_CONSTRUCTOR);
    swap_process(e, this, new_process);
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0 {
        let form = base_form(e, this).addr();
        let first = e.vcall(form, 0x180, &args![]).u32();
        let second = e.vcall(this.addr(), 0x1d0, &args![]).u32();
        let process = process_of(e, this);
        e.vcall(process, 0x6c8, &args![second, first]);
    }
    let process = process_of(e, this);
    if e.vcall(process, 0x31c, &args![]).bool() {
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
    typed_call!(
        crate::ai::FAMILY,
        0x0096_d450,
        crate::ai::process_lists::add_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    guard_leave(e);
    let list = extra_data_list(e, this);
    let changes = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    if changes != 0 {
        let worn = worn_item(e, changes);
        if level != 0 {
            let process = process_of(e, this);
            e.vcall(process, 0x160, &args![worn, 0u32, 0u32]);
        } else if worn != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(worn),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if e.global::<u32>(SHUTDOWN_CHECK_OBJECT_POINTER) != 0 && !shutdown_check(e) {
        if continuing {
            let process = process_of(e, this);
            e.vcall(process, 0x24, &args![this, 0u32]);
        }
        let animation_flag = typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(this))
        )
        .into_ret()
        .bool();
        if animation_flag {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_0680,
                crate::ai::actor_p3::fn_008a0680(
                    e,
                    crate::word_as(this),
                    crate::word_as(level as u32),
                    crate::word_as(1u32)
                )
            );
        } else {
            let mut due = false;
            if e.vcall(this.addr(), 0x160, &args![]).bool() && e.mem.u8(this.addr() + 0x126) != 0 {
                due = true;
            } else if typed_call!(
                crate::ai::FAMILY,
                0x0088_42c0,
                crate::ai::actor_core_packages::is_following(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
                || typed_call!(
                    crate::ai::FAMILY,
                    0x0088_4110,
                    crate::ai::actor_core_packages::is_escorter_behind(e, crate::word_as(this))
                )
                .into_ret()
                .bool()
            {
                let process = actor_process(e, this).addr();
                if e.vcall(process, 0x128, &args![]).u32() == e.global::<u32>(PLAYER_POINTER) {
                    due = true;
                }
            }
            if due {
                let time = (x87_step(calendar_hour(e)) - double_at(e, HALF_DOUBLE)).single();
                let process = process_of(e, this);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0069_3d50,
                    crate::dispatch::refs::set_hour(
                        e,
                        crate::word_as(process),
                        crate::word_as(time)
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_d470,
                    crate::ai::process_lists::remove_reference(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(this),
                        crate::word_as(1u32)
                    )
                );
                let kind = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_1850,
                    crate::ai::mobile_object::current_process_type(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_d450,
                    crate::ai::process_lists::add_reference(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(this),
                        crate::word_as(kind),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        e.mem.set_u8(this.addr() + 0x126, 1);
        if typed_call!(
            crate::ai::FAMILY,
            0x008c_0050,
            crate::ai::actor_p7::process_package_test(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            let mut follower = 0;
            let process = process_of(e, this);
            let target = e.vcall(process, 0x128, &args![]).u32();
            if target != 0 && e.vcall(target, 0x100, &args![]).bool() {
                follower = target;
            }
            if follower != 0 && !e.vcall(follower, 0x448, &args![]).bool() {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_1680,
                    crate::ai::actor_core_packages::end_interrupt_package(
                        e,
                        crate::word_as(this),
                        crate::word_as(false)
                    )
                );
                let radius = e.global::<f32>(ENUM_RADIUS_FLOAT);
                let first = e.vcall(this.addr(), 0x1f4, &args![]).u32();
                let second = e.vcall(this.addr(), 0x1f4, &args![]).u32();
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                let handler = e.global::<u32>(SHUTDOWN_CHECK_OBJECT_POINTER);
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
                        crate::word_as(ENUM_CALLBACK),
                        crate::word_as(this)
                    )
                );
            }
        }
    }
    if !e.vcall(this.addr(), 0x22c, &args![0u32]).bool() && (level == 3 || level == 2) {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_26e0,
            crate::ai::actor_magic::cast_permanent_magic(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    if level == 0 {
        let mover = e.get(this, Actor::pActorMover).addr();
        typed_call!(
            crate::ai::FAMILY,
            0x009d_c780,
            crate::ai::actor_mover::sync_level_changed(e, crate::word_as(mover))
        );
    }
    let process = process_of(e, this);
    e.vcall(process, 0x7a8, &args![this]);
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0088_1d30, fn_00881d30(Ptr<Actor>) -> bool),
        entry!(0x0088_2b90, fn_00882b90(Ptr<Actor>) -> bool),
        entry!(0x0088_3240, fn_00883240(Ptr<Actor>) -> bool),
        entry!(0x0088_3800, fn_00883800(Ptr<Actor>) -> bool),
    ]
}
