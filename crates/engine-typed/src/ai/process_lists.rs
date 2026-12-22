//! `ProcessLists` (its Xbox PDB source unit): the passes over the high-process (level 0) actors
//! each frame. AI thread 1: the level-0 update (`0096bcd0`: each actor's own update, a
//! character's package check when it is due, the rest while the player sleeps and the followers
//! kept or let go, then the excess dead, `00977130`), the animation step (`0096cca0`), the
//! slot-0x350 pass and its task (`0096cda0`, `0096cf60`), the ragdoll pass, `Actor::Update` for
//! the actors to process (`0096c7c0`), the magic pass and a visitor over one level (`0096bbc0`).
//! AI thread 2: the movement pass (`0096db30`) and the player's detection pass (`0096c330`).
//! Main: the temporary change list and its followers, the player's followers check and the
//! actors close to the player's insert, sort and rebuild.
//!
//! Each walks the process array with its level's start and end (the process family's), the
//! element store (the dispatch family's) and the leaf tests directly; the actors' and processes'
//! own slots stay virtual unless they hold a known body (the character test, slot 0x100, and the
//! excess dead's two process slots are answered in place), and the heavy callees (the profiling
//! scope, the health calls, the temporary change list) stay by address. The one
//! getter bodies are done in place: the process level (`00931850`), the extra data list
//! (`005d43c0`, +0x44), the parent cell (`008d6f30`, +0x40), the package's procedure
//! (`0041ca90`), the list's empty test (`008256d0`) and the frame time (`0084d030`).
//!
//! **Floats:** the hour less 1.0 (both exact floats, rounded to a float), the detection spread
//! (an integer count times the frame time, exact in a double, then stored as a float) and the
//! excess dead's timer less the time (one subtraction, stored as a float): each the same on either
//! thread's precision. The movement pass's time above level 0 is double maths stored as a float:
//! the AI threads' 53-bit result; no caller of the exe reaches it (`008c7bd0`, `008c7f50` and
//! `FastTravel` pass level 0). The rest are moved, compared, or loaded with `FLD` (which quiets a
//! signalling NaN).
//!
//! The second part (batch ai-056, `006abe40` to `00974420`) adds the scrap array's reallocation,
//! the animation scenegraph update and its task, the `ProcessLists` constructor and destructor,
//! the reference add and remove, the temporary change list (the main thread's level changes), the
//! fast-travel advance, the actors close to the player (their removal and membership), the
//! calendar publication, the actor and faction searches, the crime lists and their helpers, the
//! alarm broadcasts, the combat target pass, the fatigue pass, the follower list, the notice
//! value, the furniture placement pass and the temporary effect lists. The same conventions
//! hold: list nodes are walked through the leaf accessors, embedded extra data lists are read at
//! their offset, and callees that are not native stay by address.

use super::actor_update::list_next as node_next;
use super::low_process::{delete_list, list_empty, new_list, process_level};
use super::middle_low_process::{check_for_new_package, procedure, procedure_index_running};
use super::mobile_object_dialogue::item_of as node_item;
use super::{
    actor_ammo, actor_core_packages, actor_p2_frame, actor_p3, actor_p6b, actor_reactions,
    mobile_object, movement, movement_step, word_as, FAMILY,
};
use crate::{cell_refs, dispatch, extra_data, process, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::x87::{x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The profiling scope's enter and leave and the name of the source file the exe passes.
const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
const SOURCE_FILE: u32 = 0x0108_c11c;
/// The player and the byte that, when set, stops the per-actor updates.
const PLAYER: u32 = 0x011d_ea3c;
const UPDATES_DISABLED: u32 = 0x011e_0e34;
/// The characters counted by the level-0 update (`ProcessLists` +0x103b0).
const CHARACTER_COUNT: u32 = 0x103b0;
/// The frame timer (its float at +0xc: `0084d030`), the game calendar and the float the resting
/// characters regain (2.0, `010162c0`).
const FRAME_TIMER: u32 = 0x011f_6394;
const CALENDAR: u32 = 0x011d_e7b8;
const REST_AMOUNT: u32 = 0x0101_62c0;
/// An actor's extra data list (+0x44, `005d43c0`), its parent cell (+0x40, `008d6f30`) and
/// `bProcessMe` (+0xbc); a followers extra's list (+0xc).
const EXTRA_LIST: u32 = 0x44;
const PARENT_CELL: u32 = 0x40;
const PROCESS_ME: u32 = 0xbc;
const FOLLOWER_LIST: u32 = 0xc;
const CELL_TEST: u32 = 0x0045_0ff0;
/// Actor slots: `IsActor` (+0x100), the 3D node (+0x1d0), the update with the time (+0x25c), the
/// animation step (+0x268) and `Actor::Update` (+0x2f8); the process's package check (+0x24).
const SLOT_IS_ACTOR: u32 = 0x100;
/// The two bodies slot 0x100 holds: `Actor`'s (`008d0360`, true) and the references' (`0047c850`,
/// false).
const IS_ACTOR_TRUE: u32 = 0x008d_0360;
const IS_ACTOR_FALSE: u32 = 0x0047_c850;
const SLOT_GET_NODE: u32 = 0x1d0;
const SLOT_UPDATE: u32 = 0x25c;
const SLOT_ANIMATION_STEP: u32 = 0x268;
const SLOT_ACTOR_UPDATE: u32 = 0x2f8;
/// The byte the level-0 update clears first (`008c8bd0`).
const LEVEL_0_BYTE: u32 = 0x011e_01dd;
/// The game's own process lists (`011e0e80`), which the movement pass walks.
const PROCESS_LISTS: u32 = 0x011e_0e80;
const TASKLET_SETTING: u32 = 0x011f_126c;
const TASK_MANAGER: u32 = 0x0120_2df4;
const SLOT_350_TASK: u32 = 0x0096_cf60;
/// The ragdoll pass: an actor's ragdoll controller (+0xac), its test (`00552490`), the node's test
/// (`00552470`), the dialogue with the player (`00933840`); the fade-in skip
/// (`HighProcess::SkipFadeIn`, `008ff030`).
const RAGDOLL_CONTROLLER: u32 = 0xac;
/// The player's followers: the float the kept ones get (`01084838`).
const FOLLOWER_DELAY: u32 = 0x0108_4838;
const MILLISECONDS_PER_SECOND: u32 = 0x0101_7b70;
/// The detection pass: the spread's upper end (5.0, a float), the call for an empty level or the
/// first index (`008c8bb0`), `TESObjectREFR::GetDistanceFromReference` (`005723b0`), the test
/// before a check (`00437bd0`), the fader manager and its alpha (`FaderManager::GetFaderAlpha`,
/// `007014e0`), `RandomFloat` (`00476b70`), the detection level (`008a0d10`), the reaction test
/// (`00705cf0`), a setting's value address (`00403e20`) and the two
/// settings, the report (`00966f20`) and
/// `PlayerCharacter::RemovePerceivedActor` (`00967350`).
const FACTIONS: u32 = 0x30;
const REACTION_DATA: u32 = 0x90;
const SPREAD_CAP: u32 = 0x0101_712c;
const FADER_MANAGER: u32 = 0x011d_8804;
const REACTION_TEST: u32 = 0x0070_5cf0;
const CLOSE_SETTING: u32 = 0x011c_cf94;
const REPORT_SETTING: u32 = 0x011d_13c8;
/// The temporary change list (`TempShouldMoveList`, +0x78), its contains test (`005f65d0`) and
/// the desired process level (`009334b0`).
const TEMP_CHANGE_LIST: u32 = 0x78;
const DESIRED_LEVEL: u32 = 0x0093_34b0;
const NODE_LIMIT: u32 = 0x0103_0ff0;
/// More actor slots: `SetNeedToChangeProcess` (+0xd8), +0x160, the walk's +0x220 (and +0x224,
/// `mobile_object::slot_224`; objects that are not actors), +0x22c, the check's +0x2b0, +0x2b4 (a
/// float) and +0x2b8, the move (+0x348), +0x350 and +0x434; the process's +0x70 (accepts a
/// detection), +0x22c, +0x280, +0x360, +0x5f8 and +0x5fc.
const SLOT_CHANGE_PROCESS: u32 = 0xd8;
const SLOT_160: u32 = 0x160;
const SLOT_220: u32 = 0x220;
const SLOT_22C: u32 = 0x22c;
const SLOT_2B0: u32 = 0x2b0;
const SLOT_2B4: u32 = 0x2b4;
const SLOT_2B8: u32 = 0x2b8;
const SLOT_MOVE: u32 = 0x348;
/// The actors' movement step (`00886cb0`, slot 0x348 of `Character` and `Creature`).
const MOVEMENT_STEP: u32 = 0x0088_6cb0;
const SLOT_350: u32 = 0x350;
const SLOT_434: u32 = 0x434;
const SLOT_ACCEPTS: u32 = 0x70;
const SLOT_360: u32 = 0x360;
const SLOT_5F8: u32 = 0x5f8;
const SLOT_5FC: u32 = 0x5fc;
/// The magic pass's `Actor::UpdateMagic` (`008c3c40`); the process's package (+0x27c) and +0xc8.
const SLOT_PACKAGE: u32 = 0x27c;
const SLOT_C8: u32 = 0xc8;

/// The process array (the lists' +4), a level's start and end and the object at an index.
fn array_at(this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(4))
}
fn level_start(e: &mut Engine, this: Ptr, level: u32) -> u32 {
    typed_call!(
        process::FAMILY,
        0x005d_e0f0,
        process::array::level_head(e, array_at(this), level)
    )
}
fn level_end(e: &mut Engine, this: Ptr, level: u32) -> u32 {
    typed_call!(
        process::FAMILY,
        0x005b_e5c0,
        process::array::level_tail(e, array_at(this), level)
    )
}
fn object_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0096_8670,
        dispatch::refs::array_item(e, array_at(this), index)
    )
}

/// The process object of an actor (`008d8520`, its word at +0x68).
fn process_of(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// Whether an object is a character (its slot 0x100): in place when the slot holds `Actor`'s
/// `008d0360` (`MOV AL, 1`) or a reference's `0047c850` (`XOR AL, AL`), through the slot otherwise.
fn is_actor(e: &mut Engine, object: u32) -> bool {
    match crate::slot_target(e, object, SLOT_IS_ACTOR) {
        IS_ACTOR_TRUE => true,
        IS_ACTOR_FALSE => false,
        _ => e.vcall(object, SLOT_IS_ACTOR, &[]).bool(),
    }
}

/// A double stored as the float the exe stores (`FSTP dword`).
fn stored(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

// Typed from 0096bbc0
/// The visitor pass (`thiscall(lists, visitor)`, `RET 4`): for the level the visitor's word +4
/// names (asked twice: the end first, then the start), each actor that is not null and not
/// `00576d30` goes to the visitor's slot 0.
pub fn visit_level(e: &mut Engine, this: Ptr, visitor: u32) {
    let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, visitor));
    let end = level_end(e, this, level);
    let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, visitor));
    let mut index = level_start(e, this, level);
    while index < end {
        let actor = object_at(e, this, index);
        if actor != 0 && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, actor)) {
            e.vcall(visitor, 0, &args![actor]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096c7c0
/// `Actor::Update` for the actors to process (`thiscall(lists)`): every character of level 0 (the
/// end asked again each step) whose `bProcessMe` (+0xbc) is set gets its slot 0x2f8 with 0.0.
pub fn update_actors(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) && e.mem.u8(actor.wrapping_add(PROCESS_ME)) != 0 {
            e.vcall(actor, SLOT_ACTOR_UPDATE, &args![0.0f32]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096cca0
/// The animation step (`thiscall(lists)`): every character of level 0 (the end asked again each
/// step) with a 3D node (slot 0x1d0, asked after its parent cell is read), neither form flag 0x20
/// nor 0x800, a parent cell that passes `00450ff0` and `bProcessMe` set gets its slot 0x268 with
/// 0.0.
pub fn animation_step(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            let cell = e.mem.u32(actor.wrapping_add(PARENT_CELL));
            let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
            if node != 0
                && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
                && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
                && cell != 0
                && e.call(CELL_TEST, &args![cell]).bool()
                && e.mem.u8(actor.wrapping_add(PROCESS_ME)) != 0
            {
                e.vcall(actor, SLOT_ANIMATION_STEP, &args![0.0f32]);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096bcd0
/// The level-0 update (no map name; `thiscall(lists, time, unused)`, `RET 8`), inside its
/// profiling scope (line 0x235): `008c8bd0` first and the character count cleared; then each
/// actor of level 0 (the end asked again each step) that is not null and not `00576d30`:
/// with neither form flag 0x20 nor 0x800, a process object of level 0 and updates not disabled, a
/// character is counted, and one that `008b0520` holds for goes to its process's package check
/// (slot 0x24 with 0) and `008c8fd0(process, 1)`, every other actor to its slot 0x25c with
/// `time`; a character regains 2.0 health and fatigue while the player sleeps or rests; then,
/// unless it went to the package check, its followers are kept or let go ([`level_0_followers`]).
/// An actor that fails the first tests with form flag 0x800 goes to the temporary change list.
/// Last `00977130` with the frame time.
pub fn update_high(e: &mut Engine, this: Ptr, time: f32, _unused: u32) {
    e.with_stack(8, |e, scope| {
        e.call(
            SCOPE_ENTER,
            &args![scope, 0x2au32, 1u32, SOURCE_FILE, 0x235u32],
        );
        // `008c8bd0`, in place.
        e.mem.set_u8(LEVEL_0_BYTE, 0);
        e.mem.set_u32(this.addr().wrapping_add(CHARACTER_COUNT), 0);
        let mut index = level_start(e, this, 0);
        while index < level_end(e, this, 0) {
            let actor = object_at(e, this, index);
            if actor != 0
                && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, actor))
            {
                level_0_actor(e, this, actor, time);
            }
            index = index.wrapping_add(1);
        }
        let step = x87_quiet_bits(e.mem.u32(FRAME_TIMER + 0xc));
        typed_call!(
            super::FAMILY,
            0x0097_7130,
            remove_excess_dead(e, this, f32::from_bits(step))
        );
        e.call(SCOPE_LEAVE, &args![scope]);
    });
}

/// One actor of [`update_high`]'s loop.
fn level_0_actor(e: &mut Engine, this: Ptr, actor: u32, time: f32) {
    let eligible = !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        && process_of(e, actor) != 0
        && process_level(e, actor) == 0
        && e.mem.u8(UPDATES_DISABLED) == 0;
    if !eligible {
        if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor)) {
            typed_call!(
                super::FAMILY,
                0x0096_e870,
                add_to_temp_change_list(e, this, actor)
            );
        }
        return;
    }
    let character = is_actor(e, actor);
    if character {
        let at = this.addr().wrapping_add(CHARACTER_COUNT);
        let count = e.mem.u32(at);
        e.mem.set_u32(at, count.wrapping_add(1));
    }
    let checked = character
        && typed_call!(
            super::FAMILY,
            0x008b_0520,
            package_check_due(e, Ptr::new(actor))
        );
    if checked {
        let process = process_of(e, actor);
        check_for_new_package(e, process, actor, 0);
        let process = process_of(e, actor);
        // `008c8fd0(process, 1)`, in place.
        e.mem.set_u8(process.wrapping_add(0x2c7), 1);
    } else {
        e.vcall(actor, SLOT_UPDATE, &args![x87_quiet_bits(time.to_bits())]);
    }
    if character {
        let player = e.mem.u32(PLAYER);
        if movement::sleeping(e, player) {
            let amount = f32::from_bits(x87_quiet_bits(e.mem.u32(REST_AMOUNT)));
            typed_call!(
                FAMILY,
                0x0088_b510,
                super::actor_update::restore_health(e, Ptr::new(actor), amount)
            );
            let amount = f32::from_bits(x87_quiet_bits(e.mem.u32(REST_AMOUNT)));
            typed_call!(
                FAMILY,
                0x0088_b5a0,
                super::actor_update::restore_fatigue(e, Ptr::new(actor), amount)
            );
        }
    }
    if !checked {
        level_0_followers(e, actor);
    }
}

/// The followers of a level-0 actor (with a followers extra): its follower list copied; each
/// follower other than the player with a process keeps following while its package
/// (`GetPackageSetAsPcurrent`, or the extra package when it has one) has procedure 1 or 7, and
/// then, unless its process level is 0, its process is told the hour less 1.0
/// (`ProcessSetHour`); the others are let go. Those let go are removed from the extra, both
/// lists emptied and deleted, and an emptied follower list removes the extra.
fn level_0_followers(e: &mut Engine, actor: u32) {
    let extra = actor.wrapping_add(EXTRA_LIST);
    let followers = typed_call!(
        dispatch::FAMILY,
        0x0042_2700,
        dispatch::extra::followers(e, Ptr::new(extra))
    )
    .addr();
    if followers == 0 {
        return;
    }
    let removed = new_list(e);
    let copy = new_list(e);
    let mut node = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    while node != 0 && e.mem.u32(node) != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(copy),
                crate::word_as(node)
            )
        );
        node = e.mem.u32(node.wrapping_add(4));
    }
    let player = e.mem.u32(PLAYER);
    e.with_stack(4, |e, local| {
        let mut node = copy;
        while node != 0 && e.mem.u32(node) != 0 {
            let follower = e.mem.u32(node);
            e.mem.set_u32(local.addr(), follower);
            if follower != 0 && follower != player && process_of(e, follower) != 0 {
                let current = typed_call!(
                    FAMILY,
                    0x0088_1510,
                    actor_core_packages::package_set_as_current(e, Ptr::new(follower))
                );
                let package = match typed_call!(
                    extra_data::FAMILY,
                    0x0041_cb10,
                    extra_data::packages::package(e, follower.wrapping_add(EXTRA_LIST))
                ) {
                    0 => current,
                    extra_package => extra_package,
                };
                if package == 0 || !matches!(procedure(e, package), 1 | 7) {
                    crate::forms::unplaced_a_005::prepend(e, removed, local);
                } else if process_level(e, follower) != 0 {
                    let hour = typed_call!(
                        crate::save::FAMILY,
                        0x0086_7da0,
                        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
                    );
                    let earlier = hour - 1.0;
                    let process = process_of(e, follower);
                    typed_call!(
                        dispatch::FAMILY,
                        0x0069_3d50,
                        dispatch::refs::set_hour(e, Ptr::new(process), earlier)
                    );
                }
            }
            node = e.mem.u32(node.wrapping_add(4));
        }
    });
    let mut node = removed;
    while node != 0 && e.mem.u32(node) != 0 {
        let follower = e.mem.u32(node);
        typed_call!(
            extra_data::FAMILY,
            0x0042_2690,
            extra_data::followers::remove_follower(e, extra, follower)
        );
        node = e.mem.u32(node.wrapping_add(4));
    }
    delete_list(e, removed);
    delete_list(e, copy);
    let list = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    if list_empty(e, list) {
        typed_call!(
            extra_data::FAMILY,
            0x0042_2720,
            extra_data::followers::remove_follower_extra(e, extra)
        );
    }
}

/// Whether the slot-0x350 pass (`0096cda0`) takes an actor: a 3D node (slot 0x1d0), neither form
/// flag 0x20 nor 0x800, then a parent cell (+0x40, read after the node and the flags, as
/// `0096cda0` reads it: once here where the exe reads it for the test and again for `00450ff0`,
/// which nothing between writes) that passes `00450ff0`, and `bProcessMe` set.
fn processable(e: &mut Engine, actor: u32) -> bool {
    let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
    if node == 0
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
    {
        return false;
    }
    let cell = e.mem.u32(actor.wrapping_add(PARENT_CELL));
    cell != 0
        && e.call(CELL_TEST, &args![cell]).bool()
        && e.mem.u8(actor.wrapping_add(PROCESS_ME)) != 0
}

// Typed from 0096cda0
/// The slot-0x350 pass (`thiscall(lists)`; AI thread 1, after the animation step): every
/// character of level 0 (its start and end asked once, before the switch) that the animation
/// step would take ([`processable`]) gets its slot 0x350; with the game's switch at `011f126c` on,
/// the actors go into a scrap array instead, which goes to the parallel task manager (`0096cf60`
/// on each) when it holds any. An empty level returns before the scrap array is made.
pub fn update_slot_350(e: &mut Engine, this: Ptr) {
    let first = level_start(e, this, 0);
    let last = level_end(e, this, 0);
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(TASKLET_SETTING))
    );
    let tasklets = e.mem.u8(setting) != 0;
    if last == first {
        return;
    }
    e.with_stack(0x30, |e, frame| {
        let scrap = frame.addr();
        let slot = scrap.wrapping_add(0x14);
        let task = scrap.wrapping_add(0x20);
        typed_call!(FAMILY, 0x0097_8ae0, fn_00978ae0(e, crate::word_as(scrap)));
        let mut index = first;
        while index < last {
            let actor = object_at(e, this, index);
            if actor != 0 && is_actor(e, actor) && processable(e, actor) {
                if tasklets {
                    e.mem.set_u32(slot, actor);
                    typed_call!(
                        FAMILY,
                        0x007c_b2e0,
                        super::components::hitdata_update_array_reserve_slot(
                            e,
                            crate::word_as(scrap),
                            crate::word_as(slot)
                        )
                    );
                } else {
                    e.vcall(actor, SLOT_350, &[]);
                }
            }
            index = index.wrapping_add(1);
        }
        // The scrap array's count (+8, `0044ddc0`), read twice as the exe does.
        if e.mem.u32(scrap.wrapping_add(8)) != 0 {
            let queued = e.mem.u32(scrap.wrapping_add(8));
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_cf10,
                crate::task_queue::interface::fn_0087cf10(
                    e,
                    crate::word_as(task),
                    crate::word_as(SLOT_350_TASK),
                    crate::word_as(scrap),
                    crate::word_as(queued)
                )
            );
            let manager = e.mem.u32(TASK_MANAGER);
            engine_core::typed_call!(
                crate::task_queue::FAMILY,
                0x00c4_4c90,
                crate::task_queue::parallel::split(
                    e,
                    crate::word_as(manager),
                    crate::word_as(task)
                )
            );
        }
        typed_call!(FAMILY, 0x0097_8b60, fn_00978b60(e, crate::word_as(scrap)));
    });
}

// Typed from 0096cf60
/// The task body of [`update_slot_350`] (`cdecl(scrap, index)`): slot 0x350 of the actor at
/// `index` of the scrap array (`006a7ad0`, its element block at +4, in place).
pub fn slot_350_task(e: &mut Engine, scrap: u32, index: u32) {
    let element = e
        .mem
        .u32(scrap.wrapping_add(4))
        .wrapping_add(index.wrapping_mul(4));
    let actor = e.mem.u32(element);
    e.vcall(actor, SLOT_350, &[]);
}

// Typed from 0096cb50
/// The ragdoll pass (`thiscall(lists)`; AI thread 2): for every character of level 0 (the end
/// asked again each step) whose ragdoll controller (+0xac) passes `00552490`: with a 3D node
/// (slot 0x1d0, asked again for the test) that fails `00552470` and no dialogue with the player
/// (`00933840`), the ragdoll and face step ([`actor_p2_frame::ragdoll_face_step`] with 1);
/// otherwise the controller's byte +0x50 is set (`0096cc80`).
/// The 3D node is asked even when the controller is missing or fails.
pub fn ragdoll_pass(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER));
            let ragdoll_ok = ragdoll != 0
                && (typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_2490,
                    crate::cell_refs::fields::tesobjectcell_read_u8_at_41(
                        e,
                        crate::word_as(ragdoll)
                    )
                ) != 0);
            let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
            let handled = node != 0
                && ragdoll_ok
                && {
                    let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
                    !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00552470, crate::cell_refs::cell_state::has_cell_world_flag(e, crate::word_as(node)); registers node).bool()
                    && !typed_call!(
                        FAMILY,
                        0x0093_3840,
                        mobile_object::in_dialogue_with_player(e, Ptr::new(actor))
                    )
                };
            if handled {
                typed_call!(
                    FAMILY,
                    0x0088_8970,
                    actor_p2_frame::ragdoll_face_step(e, Ptr::new(actor), 1)
                );
            } else if ragdoll_ok {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_cc80,
                    set_ragdoll_byte(e, Ptr::new(ragdoll), 1)
                );
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096cc80
/// The ragdoll controller's byte +0x50 (`thiscall(controller, byte)`, `RET 4`).
pub fn set_ragdoll_byte(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x50), value);
}

// Typed from 0096cfa0
/// The skip of the fade-in (`thiscall(lists)`): for every character from index 0 to level 0's end
/// (asked again each step), `HighProcess::SkipFadeIn(process, actor)` (`008ff030`, by address)
/// with its process object (0 when it has none).
pub fn skip_fade_in(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            let process = process_of(e, actor);
            typed_call!(
                FAMILY,
                0x008f_f030,
                super::methods::high_process_skip_fade_in(
                    e,
                    crate::word_as(process),
                    crate::word_as(actor)
                )
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096d520
/// The player's followers check (no words; `ECX` not read; AI thread 1, after the level-0
/// update): with a followers extra on the player, its list is copied; each follower other than
/// the player with a process keeps following while its package (`GetPackageSetAsPcurrent`, or the
/// extra package when it has one) has procedure 1 or 7, and then, unless its process level is 0,
/// gets slot 0x434 with 0, `Actor::EndInterruptPackage(0)` and slot 0x25c with the float at
/// `01084838`; the others are let go: removed from the player's extra, both lists emptied and
/// deleted, and an emptied follower list removes the extra.
pub fn check_player_followers(e: &mut Engine) {
    let player = e.mem.u32(PLAYER);
    let extra = player.wrapping_add(EXTRA_LIST);
    let followers = typed_call!(
        dispatch::FAMILY,
        0x0042_2700,
        dispatch::extra::followers(e, Ptr::new(extra))
    )
    .addr();
    if followers == 0 {
        return;
    }
    let dropped = new_list(e);
    let all = new_list(e);
    let mut node = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    while node != 0 && e.mem.u32(node) != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(all),
                crate::word_as(node)
            )
        );
        node = e.mem.u32(node.wrapping_add(4));
    }
    let mut node = all;
    while node != 0 && e.mem.u32(node) != 0 {
        let follower = e.mem.u32(node);
        if follower != player && process_of(e, follower) != 0 {
            let current = typed_call!(
                FAMILY,
                0x0088_1510,
                actor_core_packages::package_set_as_current(e, Ptr::new(follower))
            );
            let package = match typed_call!(
                extra_data::FAMILY,
                0x0041_cb10,
                extra_data::packages::package(e, follower.wrapping_add(EXTRA_LIST))
            ) {
                0 => current,
                extra_package => extra_package,
            };
            if package == 0 || !matches!(procedure(e, package), 1 | 7) {
                e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), follower);
                    crate::forms::unplaced_a_005::prepend(e, dropped, local);
                });
            } else if process_level(e, follower) != 0 {
                e.vcall(follower, SLOT_434, &args![0u32]);
                typed_call!(
                    FAMILY,
                    0x0088_1680,
                    actor_core_packages::end_interrupt_package(e, Ptr::new(follower), false)
                );
                let delay = e.mem.u32(FOLLOWER_DELAY);
                e.vcall(follower, SLOT_UPDATE, &args![delay]);
            }
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    let mut node = dropped;
    while node != 0 && e.mem.u32(node) != 0 {
        let follower = e.mem.u32(node);
        typed_call!(
            extra_data::FAMILY,
            0x0042_2690,
            extra_data::followers::remove_follower(e, extra, follower)
        );
        node = e.mem.u32(node.wrapping_add(4));
    }
    delete_list(e, dropped);
    delete_list(e, all);
    let list = e.mem.u32(followers.wrapping_add(FOLLOWER_LIST));
    if list_empty(e, list) {
        typed_call!(
            extra_data::FAMILY,
            0x0042_2720,
            extra_data::followers::remove_follower_extra(e, extra)
        );
    }
}

// Typed from 0096db30
/// The movement pass of one level (`thiscall(lists, time, flag, level)`, `RET 0xc`, `this` not
/// read; AI thread 2 runs it for level 0): over the process lists' array (`00717e50` on
/// `011e0e80`: its +4), every object that is not `00576d30`: a character gets slot 0x348 with a
/// time and `flag` (level 0: `time`; otherwise the frame timer's milliseconds (`00825c00`) over
/// 1000.0 less its process's last hour (`007df1f0`), in doubles stored as a float, and kept for
/// the next ones), then at level 0 `008e51b0(process, actor)`; any other object gets
/// `009bec10(object, 0.0)` when its slot 0x224 holds, else `009ae580(object, 0.0)` when its slot
/// 0x220 does.
pub fn movement_pass(e: &mut Engine, _this: Ptr, time: f32, flag: u8, level: u32) {
    let lists = Ptr::new(PROCESS_LISTS);
    let mut time = time;
    let mut index = level_start(e, lists, level);
    while index < level_end(e, lists, level) {
        let object = object_at(e, lists, index);
        let skip = object != 0
            && typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object));
        if !skip {
            if object != 0 && is_actor(e, object) {
                if level != 0 {
                    let milliseconds = typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(FRAME_TIMER))
                    );
                    let now = (x87_step(f64::from(milliseconds))
                        / f64::from_bits(e.mem.u64(MILLISECONDS_PER_SECOND)))
                    .value();
                    // `008d8520` in place here and below: the actor's word at +0x68.
                    let process = e.mem.u32(object.wrapping_add(0x68));
                    let last = typed_call!(
                        process::FAMILY,
                        0x007d_f1f0,
                        process::levels::hour_last_processed(e, Ptr::new(process))
                    );
                    time = stored((x87_step(now) - f64::from(last)).value());
                }
                // `FLD`/`FSTP` of the time onto the stack (0096dc11): a signalling NaN quieted.
                // The actors' own step (`00886cb0`) as a typed call when the slot holds it.
                let quiet = f32::from_bits(x87_quiet_bits(time.to_bits()));
                if crate::slot_target(e, object, SLOT_MOVE) == MOVEMENT_STEP {
                    typed_call!(
                        FAMILY,
                        0x0088_6cb0,
                        movement_step::step(e, Ptr::new(object), quiet, u32::from(flag))
                    );
                } else {
                    e.vcall(object, SLOT_MOVE, &args![quiet, flag]);
                }
                if level == 0 {
                    let process = e.mem.u32(object.wrapping_add(0x68));
                    typed_call!(
                        FAMILY,
                        0x008e_51b0,
                        super::active_process::check_for_closed_door(
                            e,
                            Ptr::new(process),
                            Ptr::new(object)
                        )
                    );
                }
            } else if mobile_object::slot_224(e, object) {
                // Slot 0x224 in place for its known bodies (`008d0360`, `005725b0`), as `Move` does.
                typed_call!(
                    FAMILY,
                    0x009b_ec10,
                    super::projectile::fn_009bec10(e, crate::word_as(object), 0.0f32)
                );
            } else if e.vcall(object, SLOT_220, &[]).bool() {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009a_e580,
                    crate::ai::combat_procedures::explosion_update_record(
                        e,
                        crate::word_as(object),
                        crate::word_as(0.0f32)
                    )
                );
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096c330
/// The player's perception pass over level 0 (`thiscall(lists)`; AI thread 2): the spread, the
/// level's end times the frame time stored as a float, no more than the float at `0101712c`
/// (`0040ebd0`, in place); with no actor `008c8bb0(player, 0)`. Then each character (the end
/// asked again each step) goes to [`perceive`].
pub fn detection_pass(e: &mut Engine, this: Ptr) {
    let count = level_end(e, this, 0);
    let frame = f32::from_bits(x87_quiet_bits(e.mem.u32(FRAME_TIMER + 0xc)));
    let spread = stored((x87_step(f64::from(frame)) * f64::from(count)).value());
    let cap = f32::from_bits(x87_quiet_bits(e.mem.u32(SPREAD_CAP)));
    let spread = if cap > spread { spread } else { cap };
    let spread = x87_quiet_bits(spread.to_bits());
    if count == 0 {
        let player = e.mem.u32(PLAYER);
        typed_call!(
            FAMILY,
            0x008c_8bb0,
            super::fields::aitaskmanager_write_u8_at_5f8(e, crate::word_as(player), 0u8)
        );
    }
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            perceive(e, actor, index, spread);
        }
        index = index.wrapping_add(1);
    }
}

/// One character of [`detection_pass`]: with `bProcessMe` and a 3D node, its distance to the
/// player is read (`GetDistanceFromReference(player, 0, 0)`, stored as a float); the player itself
/// is skipped (the base data's test `0047c850` answers false: no skip). Its slot 0x2b4 (stored as
/// a float) below 0.0, with neither `00437bd0` nor its slot 0x22c (with 0), starts a check when
/// the fader's alpha is not above 0.0 (a NaN is): slot 0x2b0 gets `RandomFloat(0.0, spread)`;
/// unless the slot 0x20 of its form's extra data (`004181e0`, +0x20) +0x30 holds and
/// when its process's slot 0x70 accepts it, [`detect`]. Otherwise a negative one is removed from
/// the perceived actors and its slot 0x2b8 runs. The first index runs `008c8bb0(player, 0)` after
/// the slot is read.
fn perceive(e: &mut Engine, actor: u32, index: u32, spread: u32) {
    if e.mem.u8(actor.wrapping_add(PROCESS_ME)) == 0
        || e.vcall(actor, SLOT_GET_NODE, &[]).u32() == 0
    {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let distance = f64::from(typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(player),
            0u8,
            0u8
        )
    ));
    let distance = stored(distance);
    if actor == player {
        return;
    }
    let value = stored(e.vcall(actor, SLOT_2B4, &[]).f64());
    if index == 0 {
        typed_call!(
            FAMILY,
            0x008c_8bb0,
            super::fields::aitaskmanager_write_u8_at_5f8(e, crate::word_as(player), 0u8)
        );
    }
    let negative = value < 0.0;
    if negative
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                e,
                crate::word_as(actor)
            )
        )
        && !e.vcall(actor, SLOT_22C, &args![0u32]).bool()
    {
        let fader = e.mem.u32(FADER_MANAGER);
        let alpha = engine_core::typed_call!(crate::interface::FAMILY,0x0070_14e0,crate::interface::faders::alpha(e,engine_core::Ptr::new(fader),1i32); registers fader, 1u32).f64();
        if alpha > 0.0 || alpha.is_nan() {
            return;
        }
        let random = stored(typed_call!(crate::forms::FAMILY, 0x0047_6b70, crate::forms::operations::random_float(e, 0.0f32, crate::word_as(spread)); registers 0.0f32, spread).f64());
        e.vcall(actor, SLOT_2B0, &args![x87_quiet_bits(random.to_bits())]);
        let data = super::actor_steps::base_form(e, actor).wrapping_add(FACTIONS);
        if e.vcall(data, 0x20, &[]).bool() {
            return;
        }
        let process = process_of(e, actor);
        if e.vcall(process, SLOT_ACCEPTS, &args![actor]).bool() {
            detect(e, actor, distance);
        }
        return;
    }
    if negative {
        typed_call!(
            FAMILY,
            0x0096_7350,
            super::playercharacter_p3::player_character_remove_perceived_actor(
                e,
                crate::word_as(player),
                crate::word_as(actor)
            )
        );
    }
    e.vcall(actor, SLOT_2B8, &[]);
}

/// The detection of a character [`perceive`] checks: its detection level against the player
/// (`Actor::GetDetectionLevelAgainstActor`, `008a0d10`, with the crouch byte +0x104 and two stack
/// bytes it may set) and its hostility (`GetShouldAttackActor` with a reaction word it may set,
/// `IsInCombatWithActor`, or a reaction of 0 or 1 with `00705cf0` on its form's extra data +0x90
/// and not `ShouldSkipFallOutBehavior(6)`). Closer than the setting `011ccf94`: inserted near the
/// player (`0096e3c0`); a level above the setting `011d13c8` reports it (`00966f20(player, actor,
/// hostile, 0)`), else a noticed or unseen one (`.., 1`), else it is removed from the perceived
/// actors.
fn detect(e: &mut Engine, actor: u32, distance: f32) {
    e.with_stack(8, |e, locals| {
        let noticed = locals.addr();
        let unseen = noticed.wrapping_add(1);
        let reaction = noticed.wrapping_add(4);
        e.mem.set_u8(noticed, 0);
        let crouching = e.mem.u8(actor.wrapping_add(0x104));
        e.mem.set_u8(unseen, 0);
        let player = e.mem.u32(PLAYER);
        let level = typed_call!(
            FAMILY,
            0x008a_0d10,
            actor_p3::actor_get_detection_level_against_actor(
                e,
                Ptr::new(player),
                1u8,
                Ptr::new(actor),
                Ptr::new(noticed),
                crouching,
                0u8,
                0u32,
                Ptr::new(unseen)
            )
        );
        e.mem.set_u32(reaction, 0);
        let mut hostile = typed_call!(
            FAMILY,
            0x008b_06d0,
            actor_reactions::should_attack_actor(
                e,
                Ptr::new(actor),
                Ptr::new(player),
                false,
                Ptr::new(reaction),
                false
            )
        ) || typed_call!(
            FAMILY,
            0x008b_c700,
            actor_p6b::in_combat_with_actor(e, Ptr::new(actor), player)
        );
        if !hostile && matches!(e.mem.u32(reaction), 0 | 1) {
            let data = super::actor_steps::base_form(e, actor).wrapping_add(REACTION_DATA);
            hostile = e.call(REACTION_TEST, &args![data]).bool()
                && !typed_call!(
                    FAMILY,
                    0x008a_78f0,
                    actor_ammo::should_skip_fall_out_behavior(e, Ptr::new(actor), 6u32)
                );
        }
        let close = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(CLOSE_SETTING))
        );
        if f32::from_bits(e.mem.u32(close)) > distance {
            typed_call!(
                super::FAMILY,
                0x0096_e3c0,
                insert_close_to_player(e, Ptr::new(PROCESS_LISTS), actor)
            );
        }
        let report = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(REPORT_SETTING))
        );
        let threshold = f32::from_bits(e.mem.u32(report));
        if f64::from(threshold) < f64::from(level) {
            typed_call!(
                FAMILY,
                0x0096_6f20,
                super::playercharacter_p3::fn_00966f20(
                    e,
                    crate::word_as(player),
                    crate::word_as(actor),
                    crate::word_as(u32::from(hostile)),
                    0u8
                )
            );
        } else if e.mem.u8(unseen) != 0 || e.mem.u8(noticed) != 0 {
            typed_call!(
                FAMILY,
                0x0096_6f20,
                super::playercharacter_p3::fn_00966f20(
                    e,
                    crate::word_as(player),
                    crate::word_as(actor),
                    crate::word_as(u32::from(hostile)),
                    1u8
                )
            );
        } else {
            typed_call!(
                FAMILY,
                0x0096_7350,
                super::playercharacter_p3::player_character_remove_perceived_actor(
                    e,
                    crate::word_as(player),
                    crate::word_as(actor)
                )
            );
        }
    });
}

// Typed from 0096e870
/// `ProcessLists::AddActorToTempChangeList` (Xbox PDB; `thiscall(lists, actor)`, `RET 4`): an
/// actor already on the list (`005f65d0`) stays as it is; anything else that is not a character
/// is told to change process (slot 0xd8 with 1) and pushed. A character with a process is too,
/// with its byte +0x82 set, when its slot 0x22c (with 0) holds, its process level (+0x28) is not
/// the desired one (`009334b0`), its process's slot 0x360 holds, form flag 0x20 is set or the
/// player sleeps or rests.
pub fn add_to_temp_change_list(e: &mut Engine, this: Ptr, actor: u32) {
    let list = this.addr().wrapping_add(TEMP_CHANGE_LIST);
    let present = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), actor);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(e, crate::word_as(list), crate::word_as(local))
        ))
        .bool()
    });
    if present {
        return;
    }
    let push = |e: &mut Engine| {
        e.vcall(actor, SLOT_CHANGE_PROCESS, &args![1u32]);
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), actor);
            crate::forms::unplaced_a_005::prepend(e, list, local);
        });
    };
    if !is_actor(e, actor) {
        push(e);
        return;
    }
    let process = process_of(e, actor);
    if process == 0 {
        return;
    }
    let level = e.mem.u32(process.wrapping_add(0x28));
    let desired = e.call(DESIRED_LEVEL, &args![actor]).u32();
    let change = e.vcall(actor, SLOT_22C, &args![0u32]).bool()
        || level != desired
        || {
            let process = process_of(e, actor);
            e.vcall(process, SLOT_360, &[]).bool()
        }
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        || {
            let player = e.mem.u32(PLAYER);
            movement::sleeping(e, player)
        };
    if change {
        push(e);
        e.mem.set_u8(actor.wrapping_add(0x82), 1);
    }
}

// Typed from 008b0520
/// The test before a level-0 character's package check (`thiscall(actor)`): false
/// when its slot 0x160 holds; when its process's slot 0x22c names an object, only one of
/// procedure 5 or 6 (`0041ca90`, in place) whose process's slot 0x280 answers goes on; a process
/// whose slot 0x5fc holds gets slot 0x5f8 with 0 and false; then true when the 3D node (slot
/// 0x1d0) answers its slot 0x10 and `00b4e030(node, 00524c90(), 0.8)` fails.
pub fn package_check_due(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if e.vcall(actor, SLOT_160, &[]).bool() {
        return false;
    }
    let process = process_of(e, actor);
    let object = e.vcall(process, SLOT_22C, &[]).u32();
    if object != 0 {
        let goes_on = matches!(procedure(e, object), 5 | 6) && {
            let process = process_of(e, actor);
            procedure_index_running(e, process) != 0
        };
        if !goes_on {
            return false;
        }
    }
    let process = process_of(e, actor);
    if e.vcall(process, SLOT_5FC, &[]).bool() {
        let process = process_of(e, actor);
        e.vcall(process, SLOT_5F8, &args![0u32]);
        return false;
    }
    let node = e.vcall(actor, SLOT_GET_NODE, &[]).u32();
    if node != 0 && e.vcall(node, 0x10, &[]).u32() != 0 {
        let first = typed_call!(
            crate::forms::FAMILY,
            0x0052_4c90,
            crate::forms::methods::tesobjectweap_read_global(e)
        );
        let limit = e.mem.u32(NODE_LIMIT);
        if !engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00b4_e030,
            crate::culling::fade::within_limit(
                e,
                crate::word_as(node),
                crate::word_as(first),
                crate::word_as(limit)
            )
        ) {
            return true;
        }
    }
    false
}

// Typed from 008c8bd0
/// Clears the byte at `011e01dd` (no words; the AI task manager's), the level-0 update's start.
pub fn clear_level_0_byte(e: &mut Engine) {
    e.mem.set_u8(LEVEL_0_BYTE, 0);
}

// Typed from 008c8fd0
/// A process's byte +0x2c7 (`thiscall(process, byte)`, `RET 4`; the AI task manager's).
pub fn set_package_step(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x2c7), value);
}

// Typed from 009784c0
/// The magic pass (`thiscall(lists)`; AI thread 1, before the level-0 update): `Actor::UpdateMagic`
/// (`008c3c40`, by address, two zero words) for every character of level 0 (the end asked again
/// each step).
pub fn update_magic(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            typed_call!(
                FAMILY,
                0x008c_3c40,
                super::actor_update::update_magic(e, Ptr::new(actor), false, false)
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096e9b0
/// The temporary change list's followers (`thiscall(lists)`; the main loop runs it): for each
/// character on the list (+0x78) that is not `00576d30`, with a process whose slot 0x27c names a
/// package: a package of procedure 2 (`0041ca90`, in place) whose leader (`00881650`, asked again)
/// is a character tells the process slot 0xc8 (`actor, package, 0`); any other package with a
/// leader that is a character other than the player makes it follow (`Actor::AddFollower`,
/// `008bc790`).
pub fn temp_list_followers(e: &mut Engine, this: Ptr) {
    let mut node = this.addr().wrapping_add(TEMP_CHANGE_LIST);
    while node != 0 && e.mem.u32(node) != 0 {
        let object = e.mem.u32(node);
        if is_actor(e, object)
            && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object))
        {
            let process = process_of(e, object);
            if process != 0 && e.vcall(process, SLOT_PACKAGE, &[]).u32() != 0 {
                let leader = typed_call!(
                    FAMILY,
                    0x0088_1650,
                    actor_core_packages::current_package_target(e, Ptr::new(object))
                );
                let process = process_of(e, object);
                let package = e.vcall(process, SLOT_PACKAGE, &[]).u32();
                if package != 0 && procedure(e, package) == 2 {
                    let leader = typed_call!(
                        FAMILY,
                        0x0088_1650,
                        actor_core_packages::current_package_target(e, Ptr::new(object))
                    );
                    if leader != 0 && is_actor(e, leader) {
                        let process = process_of(e, object);
                        e.vcall(process, SLOT_C8, &args![object, package, 0u32]);
                    }
                } else if leader != 0 && is_actor(e, leader) && leader != e.mem.u32(PLAYER) {
                    typed_call!(
                        FAMILY,
                        0x008b_c790,
                        actor_p6b::add_follower(e, Ptr::new(object), leader)
                    );
                }
            }
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
}

/// The level-0 update's end: `fRemoveExcessDeadTimer` (+0x103bc), the byte `00525420` answers
/// (in place), the settings' value addresses (a float's `00403e20` by address, an integer's
/// `0043d4d0`: its +4, in place) and the settings, the largest float (`01016970`), the
/// death test (`00577de0`), `IsDead` (`005722c0`), the actor's list `0056ac90`, the fade of a dead
/// actor (`008feb60`), the stack list's destructor (`0046ffb0`) and the list's clear (`00470470`)
/// and construct (`0096a2d0`).
const DEAD_TIMER: u32 = 0x103bc;
const PROCESSING_PAUSED: u32 = 0x011d_ea2a;
const DEAD_TIMER_SETTINGS: [u32; 2] = [0x011d_0a84, 0x011d_1530];
const COLLECTED_SETTINGS: [u32; 2] = [0x011d_0cd8, 0x011d_0964];
const SEEN_SETTINGS: [u32; 2] = [0x011d_09a0, 0x011d_08f8];
const LARGEST_FLOAT: u32 = 0x0101_6970;
const SLOT_610: u32 = 0x610;
const SLOT_4B0: u32 = 0x4b0;
/// The bodies `HighProcess` holds in those two slots.
const DEAD_TIME: u32 = 0x008d_8f90;
const SLOT_610_BODY: u32 = 0x008d_9610;

// Typed from 00977130
/// The excess dead (`thiscall(lists, time)`, `RET 4`; the level-0 update's end): the timer at
/// +0x103bc counts down by `time` (in doubles, stored as a float); when it is no longer positive
/// (a NaN is), every character of level 0 (from index 0; the end asked again each step) that is
/// not `00576d30` is seen, and collected on a stack list when its +0x108 is 2, its process is at
/// level 0 with neither slot 0x610 nor its own slot 0x160, neither `00577de0` nor `IsDead(0)`
/// holds, its process's slot 0x4b0 (a float) is below 0.0 and its list `0056ac90` is missing or
/// empty. Processing not held back with 25 or more seen picks the settings `011d1530` (the
/// timer), `011d0964` (the collected minimum) and `011d08f8` (the seen minimum), otherwise
/// `011d0a84`, `011d0cd8` and `011d09a0`. With both minimums met: held back or not, the first
/// collected are faded (`008feb60(process, actor)`) while more than the minimum remain in the
/// first case; in the other only the one whose slot 0x4b0 is smallest.
pub fn remove_excess_dead(e: &mut Engine, this: Ptr, time: f32) {
    let timer_at = this.addr().wrapping_add(DEAD_TIMER);
    let timer = stored(
        (x87_step(f64::from(f32::from_bits(e.mem.u32(timer_at)))) - f64::from(time)).value(),
    );
    e.mem.set_u32(timer_at, timer.to_bits());
    if timer.is_nan() || timer > 0.0 {
        return;
    }
    e.with_stack(8, |e, list| {
        let list = list.addr();
        typed_call!(
            FAMILY,
            0x0096_a2d0,
            super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        );
        let mut collected = 0u32;
        let mut seen = 0u32;
        let mut index = 0u32;
        while index < level_end(e, this, 0) {
            let actor = object_at(e, this, index);
            if actor != 0
                && is_actor(e, actor)
                && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, actor))
            {
                seen = seen.wrapping_add(1);
                if excess_dead(e, actor) {
                    collected = collected.wrapping_add(1);
                    e.with_stack(4, |e, local| {
                        e.mem.set_u32(local.addr(), actor);
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x0090_5820,
                            crate::ai::actor_state::highprocess_update_operator_new(
                                e,
                                crate::word_as(list),
                                crate::word_as(local)
                            )
                        );
                    });
                }
            }
            index = index.wrapping_add(1);
        }
        let quiet = e.mem.u8(PROCESSING_PAUSED) != 0 && seen >= 0x19;
        let pick = usize::from(quiet);
        let reload = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(
                e,
                crate::word_as(DEAD_TIMER_SETTINGS[pick])
            )
        );
        let reload = e.mem.u32(reload);
        // `FLD`/`FSTP` twice (0097733b, 00977354): a signalling NaN quieted.
        e.mem.set_u32(timer_at, x87_quiet_bits(reload));
        let minimum_collected = e.mem.u32(COLLECTED_SETTINGS[pick].wrapping_add(4));
        let minimum_seen = e.mem.u32(SEEN_SETTINGS[pick].wrapping_add(4));
        if collected >= minimum_collected && seen >= minimum_seen {
            if quiet {
                let mut node = list;
                while node != 0 && !list_empty(e, node) && collected >= minimum_collected {
                    let actor = e.mem.u32(node);
                    if actor != 0 {
                        let process = process_of(e, actor);
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x008f_eb60,
                            crate::ai::process_actions::high_process_fade_and_disable(
                                e,
                                crate::word_as(process),
                                crate::word_as(actor)
                            )
                        );
                        collected = collected.wrapping_sub(1);
                    }
                    node = e.mem.u32(node.wrapping_add(4));
                }
            } else {
                let mut best = 0u32;
                let mut best_value = f32::from_bits(e.mem.u32(LARGEST_FLOAT));
                let mut node = list;
                while node != 0 && !list_empty(e, node) {
                    let actor = e.mem.u32(node);
                    if actor != 0 {
                        let better = best == 0 || {
                            let process = process_of(e, actor);
                            best_value > dead_time(e, process)
                        };
                        if better {
                            best = actor;
                            let process = process_of(e, actor);
                            best_value = dead_time(e, process);
                        }
                    }
                    node = e.mem.u32(node.wrapping_add(4));
                }
                if best != 0 {
                    let process = process_of(e, best);
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008f_eb60,
                        crate::ai::process_actions::high_process_fade_and_disable(
                            e,
                            crate::word_as(process),
                            crate::word_as(best)
                        )
                    );
                }
            }
        }
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, Ptr::new(list))
        );
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, Ptr::new(list))
        );
    });
}

/// The process's slot 0x4b0 (a float): `HighProcess`' `008d8f90` in place (`FLD` of its float at
/// +0x330) when the slot holds it.
fn dead_time(e: &mut Engine, process: u32) -> f32 {
    if crate::slot_target(e, process, SLOT_4B0) == DEAD_TIME {
        f32::from_bits(x87_quiet_bits(e.mem.u32(process.wrapping_add(0x330))))
    } else {
        e.vcall(process, SLOT_4B0, &[]).f32()
    }
}

/// The process's slot 0x610: `HighProcess`' `008d9610` in place (its word at +0x3e8) when the slot
/// holds it.
fn slot_610(e: &mut Engine, process: u32) -> u32 {
    if crate::slot_target(e, process, SLOT_610) == SLOT_610_BODY {
        e.mem.u32(process.wrapping_add(0x3e8))
    } else {
        e.vcall(process, SLOT_610, &[]).u32()
    }
}

/// Whether [`remove_excess_dead`] collects a character it has seen.
fn excess_dead(e: &mut Engine, actor: u32) -> bool {
    if e.mem.u32(actor.wrapping_add(0x108)) != 2 {
        return false;
    }
    let process = process_of(e, actor);
    let collect = process != 0
        && e.mem.u32(process.wrapping_add(0x28)) == 0
        && slot_610(e, process) == 0
        && !e.vcall(actor, SLOT_160, &[]).bool()
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7de0,
            crate::cell_refs::methods::tesobjectrefr_test_in_order(e, crate::word_as(actor))
        )
        && !typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_22c0,
            crate::refr_3d::queries::tes_object_refr_is_dead(e, crate::word_as(actor), 0u32)
        )
        && dead_time(e, process) < 0.0;
    collect
        && match typed_call!(
            cell_refs::FAMILY,
            0x0056_ac90,
            cell_refs::refr_members::enable_children(e, actor)
        ) {
            0 => true,
            _ => {
                let inner = typed_call!(
                    cell_refs::FAMILY,
                    0x0056_ac90,
                    cell_refs::refr_members::enable_children(e, actor)
                );
                list_empty(e, inner)
            }
        }
}

/// The actors close to the player: their array (+0x88, 50 words), their count (+0x150), the lock
/// (+0x10300, the dispatch family's enter and leave), the integer setting that caps them
/// (`011cde2c`, its +4: `0043d4d0` in place), the character controller (`009306d0`),
/// `DistanceListCompareFn` (`00970ee0`) and the move of the array's tail
/// (`008661e0`, `memmove_s`).
const CLOSE_ACTORS: u32 = 0x88;
const CLOSE_COUNT: u32 = 0x150;
const CLOSE_LOCK: u32 = 0x10300;
const CLOSE_CAPACITY: i32 = 50;
const CLOSE_CAP_SETTING: u32 = 0x011c_de2c;

fn close_lock(e: &mut Engine, this: Ptr) {
    let lock = Ptr::new(this.addr().wrapping_add(CLOSE_LOCK));
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, lock, 0u32)
    );
}

fn close_unlock(e: &mut Engine, this: Ptr) {
    let lock = Ptr::new(this.addr().wrapping_add(CLOSE_LOCK));
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, lock)
    );
}

/// The slot of the close actor `i`.
fn close_slot(this: Ptr, i: i32) -> u32 {
    this.addr()
        .wrapping_add(CLOSE_ACTORS)
        .wrapping_add((i as u32).wrapping_mul(4))
}

fn close_count(e: &Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr().wrapping_add(CLOSE_COUNT))
}

fn close_cap(e: &Engine) -> i32 {
    e.mem.i32(CLOSE_CAP_SETTING.wrapping_add(4))
}

/// An actor's distance key: its character controller's distance, none without a controller.
fn distance_key(e: &mut Engine, actor: u32) -> Option<f32> {
    match typed_call!(
        FAMILY,
        0x0093_06d0,
        mobile_object::char_controller(e, Ptr::new(actor))
    ) {
        0 => None,
        controller => Some(typed_call!(
            FAMILY,
            0x008a_3b50,
            actor_p3::fn_008a3b50(e, word_as(controller))
        )),
    }
}

// Typed from 0096e3c0
/// `ProcessLists::InsertActorCloseToPlayer` (Xbox PDB; `thiscall(lists, actor)`, `RET 4`): an
/// actor with a character controller goes into the distance-sorted array under the lock, unless
/// it is there already: before the first entry with a controller whose distance is above its own
/// (a NaN on either side goes on), when that index is below 50 and the cap (`011cde2c`); the rest
/// moves up one (`memmove_s`), and the count grows while below both.
pub fn insert_close_to_player(e: &mut Engine, this: Ptr, actor: u32) {
    if actor == 0 {
        return;
    }
    let Some(distance) = distance_key(e, actor) else {
        return;
    };
    close_lock(e, this);
    let count = close_count(e, this);
    let present = (0..count).any(|i| e.mem.u32(close_slot(this, i)) == actor);
    if !present {
        let mut i = 0i32;
        while i < close_count(e, this) {
            let other = e.mem.u32(close_slot(this, i));
            if let Some(other_distance) = distance_key(e, other) {
                if distance < other_distance {
                    break;
                }
            }
            i += 1;
        }
        if i < CLOSE_CAPACITY && i < close_cap(e) {
            let moved = (CLOSE_CAPACITY - 1 - i) as u32;
            let slot = close_slot(this, i);
            typed_call!(
                crate::save::FAMILY,
                0x0086_61e0,
                crate::save::misc_small::checked_move_bytes(
                    e,
                    crate::word_as(slot.wrapping_add(4)),
                    200u32,
                    crate::word_as(slot),
                    crate::word_as(moved * 4)
                )
            );
            e.mem.set_u32(slot, actor);
            let count = close_count(e, this);
            if count < close_cap(e) && count < CLOSE_CAPACITY {
                e.mem
                    .set_u32(this.addr().wrapping_add(CLOSE_COUNT), (count + 1) as u32);
            }
        }
    }
    close_unlock(e, this);
}

// Typed from 0096e570
/// `ProcessLists::SortActorsCloseToPlayer` (Xbox PDB; `thiscall(lists)`; the player's update runs
/// it): a shell sort (gaps 1, 4, 13, ...) of the actors close to the player with
/// `DistanceListCompareFn` under the lock, then the last entries cleared while the count is above
/// the cap (`011cde2c`).
pub fn sort_close_to_player(e: &mut Engine, this: Ptr) {
    close_lock(e, this);
    let high = close_count(e, this) - 1;
    let mut gap = 1i32;
    while gap <= high / 9 {
        gap = gap * 3 + 1;
    }
    while gap > 0 {
        let mut i = gap;
        while i <= high {
            let item = e.mem.u32(close_slot(this, i));
            let mut j = i;
            while j >= gap {
                let before = e.mem.u32(close_slot(this, j - gap));
                if typed_call!(
                    FAMILY,
                    0x0097_0ee0,
                    distance_list_compare_fn(e, crate::word_as(item), crate::word_as(before))
                ) >= 0
                {
                    break;
                }
                e.mem.set_u32(close_slot(this, j), before);
                j -= gap;
            }
            e.mem.set_u32(close_slot(this, j), item);
            i += 1;
        }
        gap /= 3;
    }
    while close_count(e, this) > close_cap(e) {
        let count = close_count(e, this);
        e.mem.set_u32(close_slot(this, count).wrapping_sub(4), 0);
        e.mem
            .set_u32(this.addr().wrapping_add(CLOSE_COUNT), (count - 1) as u32);
    }
    close_unlock(e, this);
}

// Typed from 00977660
/// `ProcessLists::RebuildActorsCloseToPlayer` (Xbox PDB; `thiscall(lists)`): the array of the
/// actors close to the player emptied under its lock (the count and the 200 bytes, `memset` in
/// place); then every level-0 object from index 0 (the end asked again each step; an object that
/// is not a character keeps the last character seen) whose distance to the player is below the
/// setting `011ccf94` is inserted into the game's lists (`011e0e80`), which are sorted last.
pub fn rebuild_close_to_player(e: &mut Engine, this: Ptr) {
    close_lock(e, this);
    e.mem.set_u32(this.addr().wrapping_add(CLOSE_COUNT), 0);
    for i in 0..CLOSE_CAPACITY {
        e.mem.set_u32(close_slot(this, i), 0);
    }
    close_unlock(e, this);
    let lists = Ptr::new(PROCESS_LISTS);
    let mut actor = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0 {
            let player = e.mem.u32(PLAYER);
            let distance = typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_23b0,
                crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                    e,
                    crate::word_as(actor),
                    crate::word_as(player),
                    0u8,
                    0u8
                )
            );
            let close = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(CLOSE_SETTING))
            );
            if distance < f32::from_bits(e.mem.u32(close)) {
                typed_call!(
                    super::FAMILY,
                    0x0096_e3c0,
                    insert_close_to_player(e, lists, actor)
                );
            }
        }
        index = index.wrapping_add(1);
    }
    typed_call!(super::FAMILY, 0x0096_e570, sort_close_to_player(e, lists));
}

// --- ProcessLists, second part (006abe40 .. 00974420, batch ai-056) -----------
//
// The same source unit's later functions: the scrap array's reallocation, the animation
// scenegraph update, the constructor and destructor, the reference add and remove, the
// temporary change list, the close-to-player helpers, the crime lists, the furniture pass,
// the followers and the temporary effects.

/// The scrap array's heap pointer (+0x10), the alignment it allocates with, the heap's
/// allocate and deallocate and `memcpy`.
const SCRAP_ARRAY_HEAP: u32 = 0x10;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_DEALLOCATE: u32 = 0x00aa_5610;
/// The animation step: the actor's animation slot (0x1e4), the queued scenegraph update,
/// `bUpdateLighting` (+0x14e), the shadow scene node (`00450b80`), the object lighting update
/// and the actor's notice.
const SLOT_ANIMATION: u32 = 0x1e4;
const B_UPDATE_LIGHTING: u32 = 0x14e;
/// `AliveActorList` (+0x80).
const ALIVE_ACTOR_LIST: u32 = 0x80;
/// `bUpdateLighting`'s offset and the player flag (+0x66c) the followers pass sets.
const PLAYER_FLAG: u32 = 0x66c;

// Typed from 006abe40
pub fn effect_task_array_reallocate(e: &mut Engine, this: Ptr, old_buffer: u32, count: u32) -> u32 {
    let heap = e.mem.u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP));
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    let new_buffer = e
        .call(
            SCRAP_ALLOCATE,
            &args![heap, count.wrapping_mul(12), alignment],
        )
        .u32();
    let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(new_buffer),
            crate::word_as(old_buffer),
            crate::word_as(size.wrapping_mul(12))
        )
    );
    e.call(SCRAP_DEALLOCATE, &args![heap, old_buffer]);
    new_buffer
}

// Typed from 008d0600
pub fn print_lists(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) {}

// Typed from 0096c860
/// `ProcessLists::UpdateAnimationScenegraph` (Xbox PDB): for every actor of the first two process
/// levels (level 0 head to level 1 tail) that is an actor and has an animation (slot 0x1e4),
/// updates the animation's queued scenegraph; if the actor wants its lighting updated
/// (`bUpdateLighting`) and the update reported a change, updates the object lighting of its 3D
/// node.
pub fn update_animation_scenegraph(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 1) {
        let actor = object_at(e, this, index);
        if actor != 0 && is_actor(e, actor) {
            let animation = e.vcall(actor, SLOT_ANIMATION, &[]).u32();
            let mut updated = false;
            if animation != 0 {
                updated = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_3930,
                    crate::animation::queued::update_queued_scenegraph(
                        e,
                        crate::word_as(animation)
                    )
                );
            }
            if typed_call!(FAMILY, 0x0096_c950, b_update_lighting(e, Ptr::new(actor))) != 0
                && updated
            {
                update_object_lighting(e, actor);
            }
        }
        index = index.wrapping_add(1);
    }
}

/// The lighting update both animation loops end with: the shadow scene node updates the
/// lighting of the actor's 3D node, then the actor is told.
fn update_object_lighting(e: &mut Engine, actor: u32) {
    let node = e.vcall(actor, SLOT_GET_NODE, &args![]).u32();
    let shadow_scene = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x00b5_d9f0,
        crate::cell_refs::lighting::update_object_lighting(
            e,
            crate::word_as(shadow_scene),
            crate::word_as(node),
            0u8
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6960,
        crate::animation::helpers::actor_add_on_flag(e, crate::word_as(actor), 0u8)
    );
}

// Typed from 0096c950
/// `Actor::bUpdateLighting` (+0x14e) getter.
pub fn b_update_lighting(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(B_UPDATE_LIGHTING))
}

// Typed from 0096cb20
pub fn animation_task(e: &mut Engine, scrap: u32, index: u32) {
    let element = typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(scrap), crate::word_as(index))
    );
    let animation = e.mem.u32(element);
    typed_call!(
        crate::animation::FAMILY,
        0x0049_3930,
        crate::animation::queued::update_queued_scenegraph(e, crate::word_as(animation))
    );
}

// Typed from 0096e290
/// `&AliveActorList`.
pub fn alive_actor_list(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(ALIVE_ACTOR_LIST)
}

// Typed from 009707f0
/// Stores `value` in the dword at +0xfc of the object it is called on (the callers pass a
/// non-high mobile object, an `Actor`).
pub fn set_word_fc(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0xfc), value);
}

// Typed from 00973a70
/// Stores `value` in the byte at +0x66c of the object it is called on (the callers pass the
/// player).
pub fn set_player_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(PLAYER_FLAG), value);
}

// Typed from 00973a90
/// The byte at +0x66c of the object it is called on (see [`set_player_flag`]).
pub fn player_flag(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(PLAYER_FLAG))
}
const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
const PERFORMANCE_FREQUENCY: u32 = 0x011e_0e20;
/// `ProcessLists` members by offset (Xbox PDB names in the translation's layout).
const GLOBAL_TEMP_EFFECT_LIST: u32 = 0x58;
const MAGIC_EFFECT_LIST: u32 = 0x60;
const REFERENCE_MUZZLE_FLASH_LIST: u32 = 0x68;
const PROJECTILE_POST_PROCESS_LIST: u32 = 0x70;
const TEMP_SHOULD_MOVE_LIST: u32 = 0x78;
const TASK_MANAGER_AI: u32 = 0x160;
const UNNAMED_LIST_102E4: u32 = 0x102e4;
const ACTORS_CLOSE_TO_PLAYER_LOCK: u32 = 0x10300;
const LOCK_OFFSET: u32 = 0x10320;
const LIP_BACKGROUND_MANAGER: u32 = 0x10360;
const MOVEMENT_SYNC_SEMAPHORE: u32 = 0x103c0;
const ACTORS_CLOSE_TO_PLAYER: u32 = 0x88;
const ACTORS_CLOSE_TO_PLAYER_BYTES: u32 = 200;
const GAME_LOCK: u32 = 0x011f_11a0;
/// The constructor's switches and timers by offset.
const RUN_DETECTION: u32 = 0x103a1;
const RUN_SCHEDUALS: u32 = 0x103a0;
const PROCESS_HIGH: u32 = 0x103a8;
const PROCESS_LOW: u32 = 0x103a9;
const PROCESS_MHIGH: u32 = 0x103aa;
const PROCESS_MLOW: u32 = 0x103ab;
const PROCESS_SCHE: u32 = 0x103ac;
const SHOW_DETECTION_STATS: u32 = 0x103a2;
const PLAYER_IN_RADIATION_AREA: u32 = 0x15c;
const PLAYER_IN_RADIATED_WATER: u32 = 0x15d;
const STATDETECT: u32 = 0x103a4;
const PREV_MOB_LIST: u32 = 0x10340;
const MOB_LIST: u32 = 0x10344;
const SHOW_SUBTITLE: u32 = 0x103ad;
const UPDATING_LOW_LIST: u32 = 0x103ae;
const REMOVE_EXCESS_DEAD_TIMER: u32 = 0x103bc;
const NUMBER_HIGH_ACTORS: u32 = 0x103b0;
const PLAYER_ACTION_COMMENT_TIMER: u32 = 0x154;
const PLAYER_KNOCK_OBJECT_COMMENT_TIMER: u32 = 0x158;
const CRIME_NUMBER: u32 = 0x103b8;
const CRIME_UPDATE_TIMER: u32 = 0x103b4;
/// `GlobalCrimeListArray` (+0x44).
const GLOBAL_CRIME_LIST_ARRAY: u32 = 0x44;
/// The temporary actor the change list works on (`011e0e38`).
const TEMP_CHANGE_ACTOR: u32 = 0x011e_0e38;

pub(super) fn list_is_empty(e: &mut Engine, list: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
}
fn node_value(e: &mut Engine, node: u32) -> u32 {
    let item = node_item(e, node);
    e.mem.u32(item)
}
/// Pushes `value` on a list (the list function takes the address of a local holding it).
fn list_push_value(e: &mut Engine, list: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        crate::forms::unplaced_a_005::prepend(e, list, slot.addr());
    });
}
/// Removes `value` from a list (same convention as [`list_push_value`]).
fn list_remove_value(e: &mut Engine, list: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot.addr())
            )
        );
    });
}
/// Whether `list` holds `value` (same convention).
fn list_contains_value(e: &mut Engine, list: u32, value: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(
                e,
                crate::word_as(list),
                crate::word_as(slot.addr())
            )
        ))
        .bool()
    })
}
fn lock_enter(e: &mut Engine, lock: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(lock), 0u32)
    );
}
fn lock_leave(e: &mut Engine, lock: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(lock))
    );
}

// Typed from 0096d020
/// `ProcessLists` constructor: constructs the process array, the embedded lists, the task
/// manager, the lip-sync background manager and the movement semaphore (initial count 0, maximum
/// 0x28), turns the update switches on, clears the timers and the close-to-player array (200
/// bytes), reads the starting value of `fRemoveExcessDeadTimer` from the setting at `011d1530`,
/// enters and leaves the close-to-player lock once and stores the performance counter frequency.
/// Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a850,
        crate::ai::run_0096a850::fn_0096a850(e, crate::word_as(base.wrapping_add(4)))
    );
    for list in [GLOBAL_TEMP_EFFECT_LIST, MAGIC_EFFECT_LIST] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004e_e810,
            crate::dispatch::decal_node::list_node_construct(
                e,
                crate::word_as(base.wrapping_add(list))
            )
        );
    }
    for list in [
        REFERENCE_MUZZLE_FLASH_LIST,
        PROJECTILE_POST_PROCESS_LIST,
        TEMP_SHOULD_MOVE_LIST,
        ALIVE_ACTOR_LIST,
    ] {
        typed_call!(
            FAMILY,
            0x0096_a2d0,
            super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base.wrapping_add(list)))
        );
    }
    engine_core::typed_call!(crate::ai::FAMILY, 0x008c_9330, crate::ai::combat_coordination::ai_task_manager_constructor(e, crate::word_as(base.wrapping_add(TASK_MANAGER_AI))); registers base.wrapping_add(TASK_MANAGER_AI));
    for list in [UNNAMED_LIST_102E4, ACTORS_CLOSE_TO_PLAYER_LOCK, LOCK_OFFSET] {
        typed_call!(
            FAMILY,
            0x0096_a2d0,
            super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base.wrapping_add(list)))
        );
    }
    typed_call!(
        FAMILY,
        0x0090_5e30,
        super::lifecycle::lipsyncbackgroundmanager_construct(
            e,
            crate::word_as(base.wrapping_add(LIP_BACKGROUND_MANAGER))
        )
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_c6a0,
        crate::main_unit::unit::fn_0086c6a0(
            e,
            crate::word_as(base.wrapping_add(MOVEMENT_SYNC_SEMAPHORE)),
            0u32,
            0x28u32
        )
    );
    for (at, value) in [
        (RUN_DETECTION, 1u8),
        (RUN_SCHEDUALS, 1),
        (PROCESS_HIGH, 1),
        (PROCESS_LOW, 1),
        (PROCESS_MHIGH, 1),
        (PROCESS_MLOW, 1),
        (PROCESS_SCHE, 1),
        (SHOW_DETECTION_STATS, 0),
        (PLAYER_IN_RADIATION_AREA, 0),
        (PLAYER_IN_RADIATED_WATER, 0),
        (SHOW_SUBTITLE, 0),
        (UPDATING_LOW_LIST, 0),
    ] {
        e.mem.set_u8(base.wrapping_add(at), value);
    }
    for at in [STATDETECT, PREV_MOB_LIST, MOB_LIST] {
        e.mem.set_u32(base.wrapping_add(at), 0);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base.wrapping_add(GLOBAL_CRIME_LIST_ARRAY)),
            crate::word_as(0u32),
            4u32
        )
    );
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011d_1530u32)
    );
    let timer = e.mem.f32(setting);
    e.mem
        .set_u32(base.wrapping_add(REMOVE_EXCESS_DEAD_TIMER), timer.to_bits());
    e.mem.set_u32(base.wrapping_add(NUMBER_HIGH_ACTORS), 0);
    e.mem
        .set_u32(base.wrapping_add(PLAYER_ACTION_COMMENT_TIMER), 0);
    e.mem
        .set_u32(base.wrapping_add(PLAYER_KNOCK_OBJECT_COMMENT_TIMER), 0);
    e.mem.set_u32(base.wrapping_add(CRIME_NUMBER), 0);
    e.mem.set_u32(base.wrapping_add(CRIME_UPDATE_TIMER), 0);
    lock_enter(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base.wrapping_add(ACTORS_CLOSE_TO_PLAYER)),
            crate::word_as(0u32),
            crate::word_as(ACTORS_CLOSE_TO_PLAYER_BYTES)
        )
    );
    e.mem.set_u32(base.wrapping_add(CLOSE_COUNT), 0);
    lock_leave(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    e.call(QUERY_PERFORMANCE_FREQUENCY, &args![PERFORMANCE_FREQUENCY]);
    this
}

// Typed from 0096d290
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for i in 0..5u32 {
        let list = e.mem.u32(
            base.wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        loop {
            if list == 0 || node_value(e, list) == 0 {
                break;
            }
            let crime = node_value(e, list);
            if crime != 0 {
                typed_call!(
                    FAMILY,
                    0x008f_25e0,
                    super::destroy::highprocess_scalar_deleting_destructor_2(
                        e,
                        crate::word_as(crime),
                        1u32
                    )
                );
            }
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(list))
            );
        }
        list_delete(e, list);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(base.wrapping_add(PROJECTILE_POST_PROCESS_LIST))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(base.wrapping_add(ALIVE_ACTOR_LIST))
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(
            e,
            crate::word_as(base.wrapping_add(MOVEMENT_SYNC_SEMAPHORE))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_5e50,
        crate::ai::process_tasks::ni_pointer_update_iterator_at_end(
            e,
            crate::word_as(base.wrapping_add(LIP_BACKGROUND_MANAGER))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(base.wrapping_add(UNNAMED_LIST_102E4))
        )
    );
    typed_call!(
        FAMILY,
        0x008c_9430,
        super::operations::ai_task_manager_destructor(
            e,
            crate::word_as(base.wrapping_add(TASK_MANAGER_AI))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(base.wrapping_add(ALIVE_ACTOR_LIST))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(base.wrapping_add(TEMP_SHOULD_MOVE_LIST))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(base.wrapping_add(PROJECTILE_POST_PROCESS_LIST))
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(base.wrapping_add(REFERENCE_MUZZLE_FLASH_LIST))
        )
    );
    for list in [MAGIC_EFFECT_LIST, GLOBAL_TEMP_EFFECT_LIST] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004e_e840,
            crate::dispatch::decal_node::destroy_list(e, crate::word_as(base.wrapping_add(list)))
        );
    }
    typed_call!(
        FAMILY,
        0x0096_a950,
        super::operations::invoke_4(e, crate::word_as(base.wrapping_add(4)))
    );
}

// Typed from 0096d450
/// `ProcessLists::AddReference` (Xbox PDB): `ProcessArray::AddActor(actor, level)` on the process
/// array. Takes three more stack words it never reads.
pub fn add_reference(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    level: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    typed_call!(
        crate::process::FAMILY,
        0x0096_a970,
        crate::process::array::process_array_add_actor(
            e,
            crate::word_as(this.addr().wrapping_add(4)),
            crate::word_as(actor),
            crate::word_as(level)
        )
    );
}

// Typed from 0096d470
pub fn remove_reference(e: &mut Engine, this: Ptr, actor: u32, level: u32) {
    typed_call!(
        crate::process::FAMILY,
        0x0096_aaf0,
        crate::process::array::remove_actor(
            e,
            crate::word_as(this.addr().wrapping_add(4)),
            crate::word_as(actor),
            crate::word_as(level)
        )
    );
}

/// The list delete on its own (`004702f0`), and the fast-travel advance's hour reads and
/// doubles: the process's last processed hour (`007df1f0`), the hours in a day, the small time,
/// the package type and the follow test (`008842c0`).
pub(super) fn list_delete(e: &mut Engine, list: u32) {
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
}
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const SMALL_TIME: u32 = 0x0108_2cb0;
const SLOT_IS_MOBILE_OBJECT: u32 = 0xfc;
const SLOT_0X22C: u32 = 0x22c;

/// The fast travel advance of one actor: the elapsed hours since its process last ran (a day
/// added when the hour went back, 0 below the small time), then slot 0x25c with it unless its
/// package is a follow package targeting the player (or `008842c0` holds and it targets the
/// player).
fn advance_actor_for_fast_travel(e: &mut Engine, actor: u32) {
    let process = process_of(e, actor);
    let last = typed_call!(
        crate::process::FAMILY,
        0x007d_f1f0,
        crate::process::levels::hour_last_processed(e, crate::word_as(process))
    );
    let hour = typed_call!(
        crate::save::FAMILY,
        0x0086_7da0,
        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
    );
    let mut elapsed = stored((x87_step(f64::from(hour)) - f64::from(last)).value());
    if last > hour {
        let day = f64::from_bits(e.mem.u64(HOURS_PER_DAY));
        elapsed = stored(((x87_step(f64::from(hour)) + day) - f64::from(last)).value());
    }
    let small = f64::from_bits(e.mem.u64(SMALL_TIME));
    let mut has_follow_package = false;
    if f64::from(elapsed) < small {
        elapsed = 0.0;
    }
    let process = process_of(e, actor);
    if process != 0 && e.vcall(process, SLOT_0X22C, &[]).u32() != 0 {
        let process = process_of(e, actor);
        let package = e.vcall(process, SLOT_0X22C, &[]).u32();
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ))
        .u32()
            == 2
        {
            has_follow_package = true;
        }
    }
    let mut skip = false;
    if has_follow_package
        || typed_call!(
            FAMILY,
            0x0088_42c0,
            super::actor_core_packages::is_following(e, crate::word_as(actor))
        )
    {
        let process = process_of(e, actor);
        let target = e.vcall(process, 0x128, &[]).u32();
        skip = target == e.mem.u32(PLAYER);
    }
    if !skip {
        e.vcall(actor, SLOT_UPDATE, &args![elapsed]);
    }
}

// Typed from 0096dcb0
/// Builds a list of the items of the list at node `list` that answer true to vtable slot 0x100,
/// then for each of them that is not the player, has a process, passes the two model-loader
/// tests and `00493bb0`: advances it for fast travel. Each node is popped after its turn and
/// the list freed at the end. `this` is not read.
pub fn advance_fast_travel_actors(e: &mut Engine, _this: Ptr, list: u32) {
    let actors = new_list(e);
    let mut node = list;
    while node != 0 {
        if node_value(e, node) == 0 {
            break;
        }
        let object = node_value(e, node);
        if is_actor(e, object) {
            let item = node_item(e, node);
            crate::forms::unplaced_a_005::prepend(e, actors, item);
        }
        node = node_next(e, node);
    }
    loop {
        if actors == 0 || node_value(e, actors) == 0 {
            break;
        }
        let actor = node_value(e, actors);
        if actor != 0
            && actor != e.mem.u32(PLAYER)
            && process_of(e, actor) != 0
            && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            && !(typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
            ) != 0)
        {
            advance_actor_for_fast_travel(e, actor);
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(actors))
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(actors))
    );
    list_delete(e, actors);
}

// Typed from 0096df40
/// `ProcessLists::ProcessHighActorsForFastTravel` (Xbox PDB): for every object of process level 0
/// (from index 0) that is an actor, is not skipped by `00576d30`, has a cell (`008d6f30`) or a
/// world space (`00575d70`), is not the player, has a process, passes the model-loader tests and
/// `00493bb0`: advances it for fast travel.
pub fn process_high_actors_for_fast_travel(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0
            && is_actor(e, object)
            && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object))
            && (typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(object))
            ) != 0
                || engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5d70,
                    crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                        e,
                        crate::word_as(object)
                    )
                ) != 0)
            && object != e.mem.u32(PLAYER)
            && process_of(e, object) != 0
            && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, object))
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, object))
            && !(typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(object))
            ) != 0)
        {
            advance_actor_for_fast_travel(e, object);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096e150
/// Walks the list at `list`. For each node whose item answers true to vtable slot 0xfc
/// (`IsMobileObject`): with `flag` false it adds the item to the temp change list; with `flag`
/// true it either (when `00440d80` or `00440da0` holds) removes it from the process array when
/// it has a process and the lock could be entered, or, if it is not the player, has a process
/// and slot 0x260 is false, starts the walk again at the first node.
pub fn release_or_remove_list(e: &mut Engine, this: Ptr, list: u32, flag: u8) {
    let first = list;
    let mut node = list;
    while node != 0 {
        if node_value(e, node) == 0 {
            break;
        }
        let mut found = 0u32;
        let object = node_value(e, node);
        if e.vcall(object, SLOT_IS_MOBILE_OBJECT, &[]).bool() {
            found = node_value(e, node);
        }
        node = node_next(e, node);
        if found == 0 {
            continue;
        }
        if flag == 0 {
            typed_call!(
                FAMILY,
                0x0096_e870,
                add_to_temp_change_list(e, crate::word_as(this), crate::word_as(found))
            );
            continue;
        }
        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, found))
            || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, found))
        {
            if process_of(e, found) != 0
                && typed_call!(
                    crate::interface::FAMILY,
                    0x0078_d200,
                    crate::interface::methods::loadingmenu_test_current_thread_id(
                        e,
                        crate::word_as(GAME_LOCK)
                    )
                )
            {
                let level = process_level(e, found) as u32;
                typed_call!(
                    crate::process::FAMILY,
                    0x0096_aaf0,
                    crate::process::array::remove_actor(
                        e,
                        crate::word_as(this.addr().wrapping_add(4)),
                        crate::word_as(found),
                        crate::word_as(level)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x0093_1e80,
                    super::mobile_object::delete_process(e, crate::word_as(found))
                );
                lock_leave(e, GAME_LOCK);
            }
        } else if found != e.mem.u32(PLAYER)
            && process_of(e, found) != 0
            && !e.vcall(found, 0x260, &[]).bool()
        {
            node = first;
        }
    }
}

// Typed from 0096e2b0
/// Adds `actor` to the `AliveActorList` unless it is null or already in it.
pub fn add_alive_actor(e: &mut Engine, this: Ptr, actor: u32) {
    if actor == 0 {
        return;
    }
    let list = this.addr().wrapping_add(ALIVE_ACTOR_LIST);
    if !list_contains_value(e, list, actor) {
        list_push_value(e, list, actor);
    }
}

// Typed from 0096e2f0
/// Removes `actor` from the `AliveActorList`.
pub fn remove_alive_actor(e: &mut Engine, this: Ptr, actor: u32) {
    list_remove_value(e, this.addr().wrapping_add(ALIVE_ACTOR_LIST), actor);
}

// Typed from 0096e310
pub fn rebuild_alive_actors(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(ALIVE_ACTOR_LIST);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let lists = Ptr::new(PROCESS_LISTS);
    let mut index = level_start(e, lists, 0);
    while index < level_end(e, lists, 0) {
        let object = object_at(e, lists, index);
        if object != 0 && is_actor(e, object) && !e.vcall(object, SLOT_0X22C, &args![0u32]).bool() {
            list_push_value(e, list, object);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0096e6f0
pub fn remove_actor_close_to_player(e: &mut Engine, this: Ptr, actor: u32) {
    let base = this.addr();
    lock_enter(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    let mut i = 0i32;
    while i < e.mem.i32(base.wrapping_add(CLOSE_COUNT)) {
        let slot = base
            .wrapping_add(ACTORS_CLOSE_TO_PLAYER)
            .wrapping_add(4 * i as u32);
        if e.mem.u32(slot) == actor {
            let moved = (50 - i - 1) as u32;
            typed_call!(
                crate::save::FAMILY,
                0x0086_61e0,
                crate::save::misc_small::checked_move_bytes(
                    e,
                    crate::word_as(slot),
                    crate::word_as(ACTORS_CLOSE_TO_PLAYER_BYTES),
                    crate::word_as(slot.wrapping_add(4)),
                    crate::word_as(moved * 4)
                )
            );
            let count = e.mem.i32(base.wrapping_add(CLOSE_COUNT));
            e.mem.set_u32(
                base.wrapping_add(ACTORS_CLOSE_TO_PLAYER)
                    .wrapping_sub(4)
                    .wrapping_add(4 * count as u32),
                0,
            );
            e.mem
                .set_i32(base.wrapping_add(CLOSE_COUNT), count.wrapping_sub(1));
            break;
        }
        i += 1;
    }
    lock_leave(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
}

// Typed from 0096e7d0
pub fn is_actor_close_to_player(e: &mut Engine, this: Ptr, actor: u32, max: i32) -> bool {
    if actor == 0 || actor == e.mem.u32(PLAYER) {
        return true;
    }
    let base = this.addr();
    lock_enter(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    let count = e.mem.i32(base.wrapping_add(CLOSE_COUNT));
    let limit = typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(max), crate::word_as(count))
    );
    let mut found = false;
    let mut i = 0i32;
    while i < limit {
        if e.mem.u32(
            base.wrapping_add(ACTORS_CLOSE_TO_PLAYER)
                .wrapping_add(4 * i as u32),
        ) == actor
        {
            found = true;
            break;
        }
        i += 1;
    }
    lock_leave(e, base.wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
    found
}

const FACTION_RANK: u32 = 0x0047_d680;
/// The published calendar words (`011e0358` hour, `011e035c` year, `011a39c4` month,
/// `011e0360` day).
const GAME_HOUR: u32 = 0x011e_0358;
const GAME_YEAR: u32 = 0x011e_035c;
const GAME_MONTH: u32 = 0x011a_39c4;
const GAME_DAY: u32 = 0x011e_0360;
/// The starting best distance of the faction picker (`01022958`).
const BEST_DISTANCE: u32 = 0x0102_2958;

// Typed from 0096f400
pub fn remove_actor_from_temp_change_list(e: &mut Engine, this: Ptr, actor: u32) {
    if actor == e.mem.u32(TEMP_CHANGE_ACTOR) {
        e.mem.set_u32(TEMP_CHANGE_ACTOR, 0);
    }
    list_remove_value(e, this.addr().wrapping_add(TEMP_SHOULD_MOVE_LIST), actor);
    if actor != 0 {
        e.mem.set_u8(actor.wrapping_add(0x82), 0);
    }
}

// Typed from 0096f450
pub fn collect_actors_for(e: &mut Engine, this: Ptr, a: u32, b: u32) -> u32 {
    let mut result = 0u32;
    let level = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(a))
    );
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this.addr().wrapping_add(4)))
        )
    {
        let object = object_at(e, this, index);
        let mut high = 0u32;
        if object != 0 && is_actor(e, object) {
            high = object;
        }
        if high != 0 {
            let process = process_of(e, high);
            if process != 0 {
                e.vcall(process, 0x480, &args![a]);
                if level != 0 {
                    e.vcall(process, 0x664, &args![level]);
                }
            }
            if e.vcall(high, 0x2c8, &[]).u32() != 0 {
                let holder = e.vcall(high, 0x2c8, &[]).u32();
                if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, holder)) == a
                    && b != high
                {
                    if result == 0 {
                        result = new_list(e);
                    }
                    list_push_value(e, result, high);
                }
            }
        }
        index = index.wrapping_add(1);
    }
    result
}

// Typed from 00970a20
pub fn get_actor_ref_in_high(e: &mut Engine, this: Ptr, base: u32, _unused_1: u32) -> u32 {
    let mut found = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0
            && found == 0
            && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object))
        {
            let mut actor = 0u32;
            if is_actor(e, object) {
                actor = object;
            }
            if actor != 0 {
                let mut form = 0u32;
                if e.vcall(actor, 0x218, &[]).bool() {
                    form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
                }
                if form != 0 && base == form {
                    found = actor;
                } else {
                    let extra = actor.wrapping_add(EXTRA_LIST);
                    if typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_16f0,
                        crate::extra_data::followers::lev_crea_original_base(
                            e,
                            crate::word_as(extra)
                        )
                    ) == base
                    {
                        found = actor;
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }
    found
}

// Typed from 00970b30
/// Picks an actor of the process array (level 0) that does not answer slot 0x22c (with 0) or
/// `00437bd0` and whose rank in the faction `faction` is not negative. With `need_alert` the
/// actor's process must also answer slot 0x2d4 (`player, 0`) with a positive value. Without
/// `closest` the search goes to the end and the last such actor is the result; with `closest` it
/// ends at the first such actor, and the one nearer to the player than the best so far
/// (`005723b0`, starting at `01022958`) is the result. Actors whose slot 0x21c answers true are
/// remembered separately and are used only when no other actor was found.
pub fn pick_actor_in_faction(
    e: &mut Engine,
    this: Ptr,
    faction: u32,
    need_alert: u8,
    closest: u8,
) -> u32 {
    let mut result = 0u32;
    let mut nearest = 0u32;
    let mut best_distance: f32 = f32::from_bits(e.mem.u32(BEST_DISTANCE));
    let mut first_flagged = 0u32;
    let mut nearest_flagged = 0u32;
    let mut index = 0u32;
    loop {
        if (result != 0 && closest != 0) || index >= level_end(e, this, 0) {
            if result == 0 && first_flagged != 0 {
                result = first_flagged;
                if closest != 0 {
                    nearest = nearest_flagged;
                    result = nearest;
                }
            } else if closest != 0 && nearest != 0 {
                result = nearest;
            }
            return result;
        }
        let object = object_at(e, this, index);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0
            && !e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7bd0,
                crate::cell_refs::methods::extradataobjects_test_reference_kind(
                    e,
                    crate::word_as(actor)
                )
            )
        {
            let is_player = u32::from(actor == e.mem.u32(PLAYER));
            let data = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(actor))
            );
            let rank = e
                .call(
                    FACTION_RANK,
                    &args![data.wrapping_add(0x30), faction, is_player],
                )
                .i32();
            let mut accepted = rank > -1;
            if accepted && need_alert != 0 {
                let process = process_of(e, actor);
                let player = e.mem.u32(PLAYER);
                accepted = e.vcall(process, 0x2d4, &args![player, 0u32]).i32() > 0;
            }
            if accepted {
                result = actor;
                if closest != 0 {
                    let player = e.mem.u32(PLAYER);
                    let distance = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_23b0,
                        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                            e,
                            crate::word_as(actor),
                            crate::word_as(player),
                            0u8,
                            0u8
                        )
                    );
                    if best_distance > distance {
                        nearest = actor;
                        if e.vcall(nearest, 0x21c, &[]).bool() {
                            nearest_flagged = nearest;
                            nearest = 0;
                        }
                        best_distance = distance;
                    }
                }
                if e.vcall(actor, 0x21c, &[]).bool() {
                    first_flagged = result;
                    result = 0;
                }
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00970d50
/// Publishes the calendar's hour, year, month and day in the globals the AI reads, then goes
/// through every actor of process level 3: sets up its action list. An actor that is not
/// `00440d80`, has a form and whose embedded object at +0xA4 answers slot 8 (argument 0x10) with
/// a positive value gets its package locations initialised (with 0). Otherwise an actor that is
/// not `00440d80`, has a form and the answer is not positive has its life state set (2), and an
/// actor that still has a process is removed from the array at level 3.
pub fn publish_calendar(e: &mut Engine, this: Ptr) {
    let hour = typed_call!(
        crate::save::FAMILY,
        0x0086_7da0,
        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
    );
    e.mem.set_u32(GAME_HOUR, hour.to_bits());
    let year = typed_call!(
        crate::save::FAMILY,
        0x0086_7c60,
        crate::save::calendar::fn_00867c60(e, crate::word_as(CALENDAR))
    );
    e.mem.set_u32(GAME_YEAR, year as u32);
    let month = typed_call!(
        crate::save::FAMILY,
        0x0086_7d20,
        crate::save::calendar::calendar_get_month(e, crate::word_as(CALENDAR))
    );
    e.mem.set_u32(GAME_MONTH, month as u32);
    let day = engine_core::abi::RetVal::into_ret(typed_call!(
        FAMILY,
        0x0086_7d60,
        super::middle_low_process::calendar_day(e, crate::word_as(CALENDAR))
    ))
    .u8();
    e.mem.set_u8(GAME_DAY, day);
    let mut index = level_start(e, this, 3);
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0 {
            let extra = extra_list(e, actor);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x005a_c190,
                crate::cell_refs::init_action_list(e, crate::word_as(actor), crate::word_as(extra))
            );
            if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
                && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor)) != 0
                && e.vcall(actor.wrapping_add(0xa4), 8, &args![0x10u32]).i32() > 0
            {
                typed_call!(
                    FAMILY,
                    0x0089_3340,
                    super::actor_p3::actor_init_package_locations(e, crate::word_as(actor), 0u8)
                );
            } else {
                if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
                    && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor)) != 0
                    && e.vcall(actor.wrapping_add(0xa4), 8, &args![0x10u32]).i32() <= 0
                {
                    typed_call!(
                        FAMILY,
                        0x008a_1800,
                        super::actor_p3::actor_set_life_state(e, crate::word_as(actor), 2u32)
                    );
                }
                if process_of(e, actor) != 0 {
                    typed_call!(
                        crate::process::FAMILY,
                        0x0096_aaf0,
                        crate::process::array::remove_actor(
                            e,
                            crate::word_as(this.addr().wrapping_add(4)),
                            crate::word_as(object),
                            crate::word_as(3u32)
                        )
                    );
                }
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00970ee0
pub fn distance_list_compare_fn(e: &mut Engine, first: u32, second: u32) -> i32 {
    let player_ref = e.mem.u32(PLAYER);
    let first_distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(first),
            crate::word_as(player_ref),
            0u8,
            0u8
        )
    );
    let player_ref = e.mem.u32(PLAYER);
    let second_distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(second),
            crate::word_as(player_ref),
            0u8,
            0u8
        )
    );
    if second_distance > first_distance {
        -1
    } else if second_distance < first_distance {
        1
    } else {
        0
    }
}

/// The crime lists: the crime's kind (`00726070`, its word at +4), the list of actors that know
/// it (`009e32d0`), the error message printer (`005b5e40`) and the victim's extra data's
/// player-crime list (`0041cf00`).
fn crime_list(e: &Engine, this: Ptr, kind: i32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * kind as u32),
    )
}
fn crime_kind(e: &mut Engine, crime: u32) -> i32 {
    node_next(e, crime) as i32
}
fn crime_known_by(e: &mut Engine, crime: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x009e_32d0,
        super::fields::detailedactorpathhandler_read_u32_at_38(e, crate::word_as(crime))
    )
}
const ERROR_MESSAGE: u32 = 0x005b_5e40;

// Typed from 00971fd0
/// Takes out of the crime list `GlobalCrimeListArray[3]` (+0x50) every crime whose elapsed time
/// is not greater than `age` and returns them in a new list (0 when there are none). The crime's
/// age is `00435e00` on the time `008bcc60` reads from the crime; a crime for which
/// `age < elapsed` stays. For each crime that goes: every actor that knows it and for which
/// `009722e0` finds no other crime is told `0047eb90(0)`; the crime leaves the player crime list
/// of its victim (when it is an actor) and the list it was in, and goes on the result. The
/// result list is released at the end when it is empty.
pub fn take_old_crimes(e: &mut Engine, this: Ptr, age: f32) -> u32 {
    let head = this
        .addr()
        .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
        .wrapping_add(0xc);
    let mut node = e.mem.u32(head);
    let result = new_list(e);
    let mut previous = 0u32;
    while node != 0 && !list_is_empty(e, node) {
        let item = node_item(e, node);
        let crime = e.mem.u32(item);
        let elapsed = e.with_stack(4, |e, out| {
            typed_call!(
                FAMILY,
                0x008b_cc60,
                super::actor_p6b::copy_word_34(
                    e,
                    crate::word_as(crime),
                    crate::word_as(out.addr())
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_5e00,
                crate::cell_refs::reference_updates::extradataobjects_query(
                    e,
                    crate::word_as(out.addr())
                )
            )
        });
        // 2099 FCOMPP, 209d TEST AH,1, 20a0 JNZ: C0 is also set when unordered, so NaN keeps it.
        if age < elapsed || age.is_nan() || elapsed.is_nan() {
            previous = node;
            node = node_next(e, node);
            continue;
        }
        let mut known = crime_known_by(e, crime);
        while known != 0 && !list_is_empty(e, known) {
            let item = node_item(e, known);
            let actor = e.mem.u32(item);
            if !e
                .call(0x0097_22e0, &args![PROCESS_LISTS, actor, crime])
                .bool()
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_eb90,
                    crate::forms::actor_data_factions::set_flag_10(e, crate::word_as(actor), 0u8)
                );
            }
            known = node_next(e, known);
        }
        let victim = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, crime));
        if victim != 0 && is_actor(e, victim) {
            let extra = extra_list(e, victim);
            let player_crimes = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_cf00,
                crate::extra_data::packages::player_crime_list(e, crate::word_as(extra))
            );
            if player_crimes != 0 {
                list_remove_value(e, player_crimes, crime);
            }
        }
        list_remove_value(e, node, crime);
        node = previous;
        if node == 0 {
            node = e.mem.u32(head);
        }
        list_push_value(e, result, crime);
    }
    if list_is_empty(e, result) {
        list_delete(e, result);
        return 0;
    }
    result
}

// Typed from 009721f0
pub fn file_crime(e: &mut Engine, this: Ptr, crime: u32) {
    if crime == 0 {
        return;
    }
    let kind = crime_kind(e, crime);
    if kind > -1 && crime_kind(e, crime) < 5 {
        let kind = crime_kind(e, crime);
        let mut list = crime_list(e, this, kind);
        if list == 0 {
            list = new_list(e);
        }
        if !list_contains_value(e, list, crime) {
            list_push_value(e, list, crime);
        }
        let kind = crime_kind(e, crime);
        e.mem.set_u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * kind as u32),
            list,
        );
    }
}

// Typed from 009722e0
/// Whether another crime than `crime` in the list `GlobalCrimeListArray[3]` (+0x50) is known by
/// the actor `actor` (its known-by list contains it). The list at +0x54 is searched the same way
/// afterwards, but its result is not used: the return value is the first answer only.
pub fn another_known_crime(e: &mut Engine, this: Ptr, actor: u32, crime: u32) -> bool {
    let known_by = |e: &mut Engine, node: u32| -> bool {
        let item = node_item(e, node);
        let other = e.mem.u32(item);
        if other == crime {
            return false;
        }
        let known = crime_known_by(e, other);
        if known == 0 {
            return false;
        }
        let known = crime_known_by(e, other);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), actor);
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_65d0,
                crate::forms::record_values::get_offset(
                    e,
                    crate::word_as(known),
                    crate::word_as(slot.addr())
                )
            ))
            .bool()
        })
    };
    let mut node = e.mem.u32(this.addr().wrapping_add(0x50));
    let mut found = false;
    while node != 0 && !list_is_empty(e, node) && !found {
        if known_by(e, node) {
            found = true;
        }
        node = node_next(e, node);
    }
    if !found {
        let mut node = e.mem.u32(this.addr().wrapping_add(0x54));
        let mut second = false;
        while node != 0 && !list_is_empty(e, node) && !second {
            if known_by(e, node) {
                second = true;
            }
            node = node_next(e, node);
        }
    }
    found
}

// Typed from 009724e0
/// The first crime of the list `GlobalCrimeListArray[kind]` (kind 0 to 5; the sixth slot is the
/// list at +0x58) whose dword at +0x28 is `value`, or 0.
pub fn first_crime_with_word(e: &mut Engine, this: Ptr, kind: i32, value: u32) -> u32 {
    if !(0..=5).contains(&kind) {
        return 0;
    }
    let mut node = crime_list(e, this, kind);
    let mut found = 0u32;
    while node != 0 && found == 0 {
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = node_item(e, node);
        let crime = e.mem.u32(item);
        node = node_next(e, node);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, crime)) == value {
            found = crime;
        }
    }
    found
}

// Typed from 00972570
pub fn first_crime_of_actor(e: &mut Engine, this: Ptr, actor: u32, victim: u32, kind: i32) -> u32 {
    if !(0..=5).contains(&kind) {
        return 0;
    }
    let mut node = crime_list(e, this, kind);
    let mut found = 0u32;
    while node != 0 && found == 0 {
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = node_item(e, node);
        let crime = e.mem.u32(item);
        node = node_next(e, node);
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, crime)) == actor
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, crime)) == victim
        {
            found = crime;
        }
    }
    found
}

// Typed from 00972600
/// Whether the list `GlobalCrimeListArray[kind]` (kind 0 to 5) holds a crime of that `kind` (any
/// kind is accepted when it is -1, which the range check makes unreachable) whose first actor is
/// `actor`, whose victim is `victim` (or `victim` is 0), whose dword at +0x28 is `value` (or
/// `value` is -1) and for which `009eb9a0(crime, extra)` holds (or `extra` is 0). The word at
/// +0x18 of the arguments is not read.
#[allow(clippy::too_many_arguments)]
pub fn crime_matches(
    e: &mut Engine,
    this: Ptr,
    victim: u32,
    actor: u32,
    extra: u32,
    kind: i32,
    _unused_5: u32,
    value: i32,
) -> bool {
    if !(0..=5).contains(&kind) {
        return false;
    }
    let mut node = crime_list(e, this, kind);
    while node != 0 {
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = node_item(e, node);
        let crime = e.mem.u32(item);
        node = node_next(e, node);
        if (crime_kind(e, crime) == kind || kind == -1)
            && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, crime)) == actor
            && (typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, crime)) == victim
                || victim == 0)
            && (value == -1
                || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, crime)) as i32
                    == value)
            && (extra == 0 || engine_core::typed_call!(crate::ai::FAMILY, 0x009e_b9a0, crate::ai::combat_coordination::crime_knows_actor(e, crate::word_as(crime), crate::word_as(extra)); registers crime, extra).bool())
        {
            return true;
        }
    }
    false
}

// Typed from 009726e0
pub fn remove_crime_from_kind_list(e: &mut Engine, this: Ptr, crime: u32) {
    if crime == 0 {
        return;
    }
    let kind = crime_kind(e, crime);
    if kind > -1 && crime_kind(e, crime) <= 5 {
        let kind = crime_kind(e, crime);
        let list = crime_list(e, this, kind);
        if list != 0 {
            list_remove_value(e, list, crime);
        }
    }
}

// Typed from 00972740
/// `ProcessLists::GetCrimeIndex` (Xbox PDB): the position of `crime` in the list
/// `GlobalCrimeListArray[kind]` (no range check). When it is not there, logs the message at
/// `0108c168` and returns 0.
pub fn get_crime_index(e: &mut Engine, this: Ptr, kind: u32, crime: u32) -> u16 {
    let mut index = 0u16;
    let mut node = e.mem.u32(
        this.addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * kind),
    );
    while node != 0 && !list_is_empty(e, node) {
        let item = node_item(e, node);
        if crime == e.mem.u32(item) {
            return index;
        }
        index = index.wrapping_add(1);
        node = node_next(e, node);
    }
    e.call(ERROR_MESSAGE, &args![0x0108_c168u32]);
    0
}

// Typed from 009727c0
/// `ProcessLists::GetCrimeByIndex` (Xbox PDB): the crime at position `index` of the list
/// `GlobalCrimeListArray[kind]` (no range check). When the list is shorter, logs the message at
/// `0108c1c0` and returns 0.
pub fn get_crime_by_index(e: &mut Engine, this: Ptr, kind: u32, index: u16) -> u32 {
    let mut position = 0u16;
    let mut node = e.mem.u32(
        this.addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * kind),
    );
    while node != 0 && !list_is_empty(e, node) {
        if position == index {
            let item = node_item(e, node);
            return e.mem.u32(item);
        }
        position = position.wrapping_add(1);
        node = node_next(e, node);
    }
    e.call(ERROR_MESSAGE, &args![0x0108_c1c0u32]);
    0
}

// Typed from 00972aa0
/// Takes every crime of `actor` (`0084e3a0`) out of the five crime lists: the actors that know
/// it, unless `009722e0` finds another crime for them, are told `0047eb90(0)` first.
pub fn remove_actor_crimes(e: &mut Engine, this: Ptr, actor: u32) {
    for kind in 0..5 {
        let head = crime_list(e, this, kind);
        let mut node = head;
        while node != 0 {
            let item = node_item(e, node);
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = node_item(e, node);
            let crime = e.mem.u32(item);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, crime)) == actor {
                let mut known = crime_known_by(e, crime);
                while known != 0 && !list_is_empty(e, known) {
                    let item = node_item(e, known);
                    let knower = e.mem.u32(item);
                    if !e
                        .call(0x0097_22e0, &args![PROCESS_LISTS, knower, crime])
                        .bool()
                    {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_eb90,
                            crate::forms::actor_data_factions::set_flag_10(
                                e,
                                crate::word_as(knower),
                                0u8
                            )
                        );
                    }
                    known = node_next(e, known);
                }
                list_remove_value(e, head, crime);
                node = head;
            } else {
                node = node_next(e, node);
            }
        }
    }
}

/// The alarm distance setting (`011cdbec`), the two cell tests (`00425fd0`), the reference's
/// location (`00568e50`), the world space (`00575d70`), the list sort (`0083fd60`), the alarm
/// package's crime test and removal (`009ec810`, `009ec850`) and the package the actor runs
/// (`009344a0`).
const ALARM_DISTANCE_SETTING: u32 = 0x011c_dbec;

/// Whether `actor` is within the alarm distance of `reference`: `005723b0` (the distance
/// between two references) is not above the integer setting.
fn within_alarm_distance(e: &mut Engine, actor: u32, reference: u32) -> bool {
    let distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(actor),
            crate::word_as(reference),
            0u8,
            0u8
        )
    );
    let setting = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(ALARM_DISTANCE_SETTING))
    );
    let limit = e.mem.u32(setting) as i32;
    f64::from(distance) <= f64::from(limit)
}

/// Whether an actor in `cell` and world space `space` hears an alarm raised in `target_cell`
/// and `target_space` without a go-between: the case where the tests of both alarm functions
/// route to the distance check. `strict` is the variant of `009715c0` (a shared cell counts only
/// when it also satisfies `00425fd0`) against that of `SendActorsYellAlarm` (any shared cell
/// counts).
fn hears_directly(
    e: &mut Engine,
    strict: bool,
    cell: u32,
    space: u32,
    target_cell: u32,
    target_space: u32,
) -> bool {
    let cell_is_interior = |e: &mut Engine, cell: u32| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
    };
    if strict {
        if cell != 0 && cell_is_interior(e, cell) && cell == target_cell {
            return true;
        }
    } else if cell != 0 && cell == target_cell {
        return true;
    }
    if target_space != space {
        return false;
    }
    if cell != 0 && !cell_is_interior(e, cell) {
        return true;
    }
    !(target_cell == 0 || cell_is_interior(e, target_cell))
}

/// The go-between search of both alarm functions: walks the nodes of the list `nodes` and
/// returns true at the first reference whose location is in the cell `cell`, or in no cell but
/// in the world space of `actor`, and within the alarm distance of `actor`.
fn go_between_hears(e: &mut Engine, nodes: u32, actor: u32, cell: u32) -> bool {
    let mut node = nodes;
    loop {
        if node == 0 {
            return false;
        }
        let item = node_item(e, node);
        if e.mem.u32(item) == 0 {
            return false;
        }
        let item = node_item(e, node);
        let reference = e.mem.u32(item);
        if reference != 0 {
            let holder = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(reference)
                )
            );
            if holder != 0 {
                let location = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                let location_cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(location))
                );
                let mut near = location_cell == cell;
                if !near
                    && typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(location))
                    ) == 0
                {
                    near = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_5d70,
                        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                            e,
                            crate::word_as(location)
                        )
                    ) == engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_5d70,
                        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                            e,
                            crate::word_as(actor)
                        )
                    );
                }
                if near && within_alarm_distance(e, actor, location) {
                    return true;
                }
            }
        }
        node = node_next(e, node);
    }
}

// Typed from 009711e0
/// `ProcessLists::SendActorsYellAlarm` (Xbox PDB): builds the list of the level-3 actors that
/// hear the alarm of the actor behind `reference` (`0084e3a0`), sorted by distance to the player
/// (`DistanceListCompareFn`). `nodes` is a list of references that can carry the alarm. Returns
/// the (empty, allocated) list when there is no such actor, unsorted. The actors that answer
/// slot 0x22c (with 0), `00440da0` or `00440d80` are left out, as are those whose alarm package
/// (type 0x15 package of `009344a0`) already has the crime (`AlarmPackage::IsCrimeInList`,
/// `009ec810`). An actor that shares the cell of the target, or is in the same world space with
/// at least one of the two cells not interior, is added when it is within the alarm distance of the
/// target; otherwise the go-between list decides. First calls `00632d20` on `reference` with 1. The
/// followers loop that the compiled code has (a list node that starts as 0) never runs and is left
/// out.
pub fn send_actors_yell_alarm(e: &mut Engine, this: Ptr, reference: u32, nodes: u32) -> u32 {
    let list = new_list(e);
    let target = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    let target_cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
    );
    let target_space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(target)
        )
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2d20,
        crate::env::cast::set_pick_mode(e, crate::word_as(reference), crate::word_as(1u32))
    );
    if target == 0 {
        return list;
    }
    let mut index = 0u32;
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        index = index.wrapping_add(1);
        if actor == 0
            || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
            || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
            || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
        {
            continue;
        }
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        );
        let space = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(actor)
            )
        );
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        );
        let mut alarm = 0u32;
        if package != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                == 0x15
        {
            alarm = package;
        }
        if alarm != 0 && engine_core::typed_call!(crate::ai::FAMILY, 0x009e_c810, crate::ai::combat_coordination::alarm_package_is_crime_in_list(e, crate::word_as(alarm), crate::word_as(reference)); registers alarm, reference).bool() {
            continue;
        }
        let direct = hears_directly(e, false, cell, space, target_cell, target_space);
        if direct {
            if within_alarm_distance(e, actor, target) {
                list_push_value(e, list, actor);
            }
        } else if go_between_hears(e, nodes, actor, cell) {
            list_push_value(e, list, actor);
        }
    }
    if list != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0083_fd60,
            crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
                e,
                Ptr::new(list),
                0x0097_0ee0u32
            )
        );
    }
    list
}

// Typed from 009715c0
/// Like `SendActorsYellAlarm`, for the actors of level 3 that answer slot 0x304 and are not
/// `00493bb0`: lists those that hear `target` (a reference, not an actor to resolve) and tells
/// each one's process slot 0x33c with `actor, target, 0 (nine times), 1, 0`. Before that, the
/// player's process (slot 0x5c0) gives a count and the process is told slot 0x5c4 with
/// `1 - count`. The listener test is the same, with the cell of the listener needing
/// `00425fd0` for the shared-cell case. Returns the list (unsorted), which is empty when
/// `target` is 0.
pub fn send_actors_alarm(e: &mut Engine, this: Ptr, target: u32, nodes: u32) -> u32 {
    let list = new_list(e);
    let target_cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
    );
    let target_space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(target)
        )
    );
    if target == 0 {
        return list;
    }
    let player_ref = e.mem.u32(PLAYER);
    let process = process_of(e, player_ref);
    let count = e.vcall(process, 0x5c0, &[]).i32();
    let process = process_of(e, player_ref);
    e.vcall(process, 0x5c4, &args![count.wrapping_sub(1).wrapping_neg()]);
    let mut index = 0u32;
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object == 0 || !is_actor(e, object) {
            continue;
        }
        let actor = object;
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        );
        let space = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(actor)
            )
        );
        if (typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
        ) != 0)
            || !e.vcall(actor, 0x304, &[]).bool()
        {
            continue;
        }
        let hears = hears_directly(e, true, cell, space, target_cell, target_space);
        let hit = if hears {
            within_alarm_distance(e, actor, target)
        } else {
            go_between_hears(e, nodes, actor, cell)
        };
        if hit {
            let process = process_of(e, actor);
            e.vcall(
                process,
                0x33c,
                &args![
                    actor, target, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32
                ],
            );
            list_push_value(e, list, actor);
        }
    }
    list
}

// Typed from 009719e0
pub fn get_actors_process_crime_alarm(e: &mut Engine, this: Ptr, crime: u32, remove: u8) -> u32 {
    let mut list = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object == 0 || !is_actor(e, object) {
            continue;
        }
        let actor = object;
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        );
        let mut alarm = 0u32;
        if package != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                == 0x15
        {
            alarm = package;
        }
        if alarm != 0 && engine_core::typed_call!(crate::ai::FAMILY, 0x009e_c810, crate::ai::combat_coordination::alarm_package_is_crime_in_list(e, crate::word_as(alarm), crate::word_as(crime)); registers alarm, crime).bool() {
            if list == 0 {
                list = new_list(e);
            }
            if remove != 0 {
                engine_core::typed_call!(crate::ai::FAMILY, 0x009e_c850, crate::ai::combat_coordination::alarm_package_remove_crime(e, crate::word_as(alarm), crate::word_as(crime), crate::word_as(actor)); registers alarm, crime, actor);
            } else {
                list_push_value(e, list, actor);
            }
        }
    }
    if remove != 0 {
        list_delete(e, list);
        list = 0;
    }
    list
}

// Typed from 00971ba0
pub fn turn_off_movement_in_high(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 {
            e.vcall(object, 0x204, &args![1u32]);
            typed_call!(
                FAMILY,
                0x0089_5110,
                super::actor_p3::actor_pick_animations(e, crate::word_as(object), 1.0f32, 1.0f32)
            );
        }
        index = index.wrapping_add(1);
    }
}

/// Puts `actor` on `list`, or, for an actor of the middle levels that is flagged (slot 0x21c) or
/// does not persist (`005653d0`), tells it slot 0x434 with 0 instead.
fn push_or_release(e: &mut Engine, list: u32, actor: u32, middle_level: bool) {
    if middle_level
        && (e.vcall(actor, 0x21c, &[]).bool()
            || !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(actor))
            ))
    {
        e.vcall(actor, 0x434, &args![0u32]);
    } else {
        list_push_value(e, list, actor);
    }
}

// Typed from 00971c30
/// Lists the level-3 actors (only those below the tail of level 0 with `high_only`) that work on
/// a package of type `kind` for `owner`. Actors that are `00493bb0` and a `kind` of 0x12
/// (combat) are judged by their combat package (`00881510`, type 0x12): with `high_only` by
/// `004030b0(package) == owner`, otherwise by `CombatController::IsActoraCombatTarget`
/// (`0097fa10(package, owner)`); in the middle level (between the head and tail of level 2) such
/// actors are not listed but told slot 0x434 (with 0) when they are flagged (slot 0x21c) or do
/// not persist (`005653d0`). All other actors are listed when their current package
/// (`009344a0`) has type `kind`, their process's slot 0x128 is `owner`, and they answer slot
/// 0x304 or `kind` is not 0x15. The list is created with the first hit and returned, 0 when
/// there is none.
pub fn list_actors_working_on(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    kind: u32,
    high_only: u8,
) -> u32 {
    let mut list = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 3) {
        let object = object_at(e, this, index);
        let current = index;
        index = index.wrapping_add(1);
        if object == 0 || (high_only != 0 && current >= level_end(e, this, 0)) {
            continue;
        }
        let middle_level = current >= level_start(e, this, 2) && current < level_end(e, this, 2);
        if !is_actor(e, object) {
            continue;
        }
        let actor = object;
        if (typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
        ) != 0)
            && kind == 0x12
        {
            let package = typed_call!(
                FAMILY,
                0x0088_1510,
                actor_core_packages::package_set_as_current(e, Ptr::new(actor))
            );
            let mut combat = 0u32;
            if package != 0
                && engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(package))
                ))
                .u32()
                    == 0x12
            {
                combat = package;
            }
            let listed = if high_only != 0 && combat != 0 {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_30b0,
                    crate::magic::alchemy_item::addiction_item(e, crate::word_as(combat))
                ) == owner
            } else {
                combat != 0
                    && typed_call!(
                        FAMILY,
                        0x0097_fa10,
                        super::methods::combat_controller_is_actora_combat_target(
                            e,
                            crate::word_as(combat),
                            crate::word_as(owner)
                        )
                    )
            };
            if listed {
                if list == 0 {
                    list = new_list(e);
                }
                push_or_release(e, list, actor, middle_level);
            }
        } else {
            let package = typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(actor))
            );
            if package == 0 {
                continue;
            }
            if !e.vcall(actor, 0x304, &[]).bool() && kind == 0x15 {
                continue;
            }
            let process = process_of(e, actor);
            if e.vcall(process, 0x128, &[]).u32() != owner {
                continue;
            }
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                != kind
            {
                continue;
            }
            if list == 0 {
                list = new_list(e);
            }
            list_push_value(e, list, actor);
        }
    }
    list
}

// Typed from 00972840
/// For every actor of process levels 0 to 3 (from the head of level 0 to the tail of level 3):
/// if it is in combat with `target` it is told slot 0x434 with `target`; otherwise, unless
/// `keep_package` is set, an alarmed actor whose package target is `target` (or `target` is 0)
/// ends its interrupt package and its process is told slot 0x644 with 1. When `target` is the
/// player, each actor also gets `008bcb40`, loses its player crime list extra (`0041cf30`) and,
/// if slot 0x21c is true, every faction-list entry found by `Actor::IntegrateFactionLists`
/// (`008b8ca0`, 128 slots) whose flags have bit 4 (`005a2270`) is told `0047eb90(0)`. `this` is
/// not read.
pub fn update_combat_targets(e: &mut Engine, _this: Ptr, target: u32, keep_package: u8) {
    let lists = Ptr::new(PROCESS_LISTS);
    let mut index = level_start(e, lists, 0);
    while index < level_end(e, lists, 3) {
        let object = object_at(e, lists, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor == 0 {
            continue;
        }
        if typed_call!(
            FAMILY,
            0x008b_c700,
            super::actor_p6b::in_combat_with_actor(
                e,
                crate::word_as(actor),
                crate::word_as(target)
            )
        ) {
            e.vcall(actor, 0x434, &args![target]);
        } else if keep_package == 0
            && typed_call!(
                FAMILY,
                0x008a_61b0,
                super::actor_alert::is_alarmed(e, crate::word_as(actor))
            )
        {
            let package = typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(actor))
            );
            if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0 {
                let package = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0093_44a0,
                    crate::ai_queries::queries::current_package(e, crate::word_as(actor))
                );
                let holder = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                let reference = typed_call!(
                    crate::forms::FAMILY,
                    0x0068_0020,
                    crate::forms::package_target::targ_reference(e, crate::word_as(holder))
                );
                if reference == target || target == 0 {
                    typed_call!(
                        FAMILY,
                        0x0088_1680,
                        super::actor_core_packages::end_interrupt_package(
                            e,
                            crate::word_as(actor),
                            false
                        )
                    );
                    let process = process_of(e, actor);
                    e.vcall(process, 0x644, &args![1u32]);
                }
            }
        }
        if target == e.mem.u32(PLAYER) {
            typed_call!(
                FAMILY,
                0x008b_cb40,
                super::actor_p6b::clear_crime_marks(e, crate::word_as(actor))
            );
            let extra = actor.wrapping_add(EXTRA_LIST);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_cf30,
                crate::extra_data::packages::remove_player_crime_list(
                    e,
                    crate::word_as(extra),
                    crate::word_as(actor)
                )
            );
            if e.vcall(actor, 0x21c, &[]).bool() {
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(actor))
                );
                let factions = engine_core::typed_call!(
                    engine_core::typed::shared::FAMILY,
                    0x005d_8a70,
                    engine_core::typed::shared::address_plus_2c(e, base.wrapping_add(0x30))
                );
                let extra = actor.wrapping_add(EXTRA_LIST);
                let record = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_e800,
                    crate::extra_data::more_setters::faction_changes(e, crate::word_as(extra))
                );
                let rank = if record == 0 {
                    0
                } else {
                    e.mem.u32(record.wrapping_add(0xc))
                };
                e.with_stack(0x200, |e, found| {
                    let count = e
                        .call(
                            0x008b_8ca0,
                            &args![actor, found.addr(), 0x80u32, factions, rank],
                        )
                        .u32();
                    for i in 0..count {
                        let entry = e.mem.u32(found.addr().wrapping_add(4 * i));
                        if entry != 0
                            && typed_call!(
                                crate::scripts::FAMILY,
                                0x005a_2270,
                                crate::scripts::conditions::fn_005a2270(e, crate::word_as(entry))
                            )
                        {
                            typed_call!(
                                crate::forms::FAMILY,
                                0x0047_eb90,
                                crate::forms::actor_data_factions::set_flag_10(
                                    e,
                                    crate::word_as(entry),
                                    0u8
                                )
                            );
                        }
                    }
                });
            }
        }
    }
}

/// The exe's double 0.0 the fatigue pass compares with (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;

// Typed from 00972bb0
pub fn fatigue_pass(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0 && e.vcall(actor, SLOT_0X22C, &args![0u32]).bool() {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(actor))
            );
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::forms::FAMILY,
                0x005f_0b00,
                crate::forms::actor_base::get_health(e, crate::word_as(base))
            ))
            .i32()
                > 0
                && !e.vcall(actor, 0x9c, &[]).bool()
            {
                let process = process_of(e, actor);
                e.vcall(process, 0x4d8, &args![actor]);
            }
        } else if actor != 0 {
            let fatigue = f64::from(typed_call!(
                FAMILY,
                0x0089_3530,
                super::actor_p3::actor_get_fatigue_percentage(e, crate::word_as(actor))
            ));
            let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
            if fatigue <= zero {
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(actor))
                );
                let embedded = base.wrapping_add(0x30);
                if e.vcall(embedded, 0x60, &[]).u16() != 0 {
                    let process = process_of(e, actor);
                    if process != 0 {
                        let vector = e.vcall(actor, 0x1f4, &args![]).u32();
                        let (x, y, z) = (
                            e.mem.u32(vector),
                            e.mem.u32(vector.wrapping_add(4)),
                            e.mem.u32(vector.wrapping_add(8)),
                        );
                        e.vcall(process, 0x418, &args![actor, x, y, z, 0.0f32]);
                    }
                }
            }
        }
    }
}

// Typed from 00973460
/// Whether some actor of level 0 (the tail index is checked before each step, and the walk stops
/// at the first hit) is a mobile object whose slot 0x218 is true and for which
/// `008a81e0(actor, reference)` is 3, unless it is `00493bb0` with a package target (slot 0x428)
/// that is `reference` and for which `009818b0` holds.
pub fn actor_wants_reference(e: &mut Engine, this: Ptr, reference: u32) -> bool {
    let mut found = false;
    let mut actor = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 0) && !found {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0
            && e.vcall(actor, 0x218, &[]).bool()
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_81e0,
                crate::ai::run_008a81e0::fn_008a81e0(
                    e,
                    crate::word_as(actor),
                    crate::word_as(reference)
                )
            ) == 3
        {
            let mut excused = false;
            if (typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
            ) != 0)
                && e.vcall(actor, 0x428, &[]).u32() != 0
            {
                let package = e.vcall(actor, 0x428, &[]).u32();
                if typed_call!(
                    crate::magic::FAMILY,
                    0x0040_30b0,
                    crate::magic::alchemy_item::addiction_item(e, crate::word_as(package))
                ) == reference
                {
                    let package = e.vcall(actor, 0x428, &[]).u32();
                    excused = typed_call!(
                        FAMILY,
                        0x0098_18b0,
                        super::methods::combatcontroller_test_p_combat_state(
                            e,
                            crate::word_as(package)
                        )
                    );
                }
            }
            if !excused {
                found = true;
            }
        }
        index = index.wrapping_add(1);
    }
    found
}

// Typed from 00973590
pub fn build_follower_list_recursive(e: &mut Engine, this: Ptr, reference: u32, list: u32) {
    walk_followers(e, this, reference, list);
}

fn walk_followers(e: &mut Engine, this: Ptr, reference: u32, list: u32) {
    let extra = extra_list(e, reference);
    let record = typed_call!(
        crate::dispatch::FAMILY,
        0x0042_2700,
        crate::dispatch::extra::followers(e, crate::word_as(extra))
    )
    .addr();
    if record != 0 {
        let mut node = e.mem.u32(record.wrapping_add(0xc));
        while node != 0 && !list_is_empty(e, node) {
            let follower = node_value(e, node);
            if !list_contains_value(e, list, follower) {
                list_push_value(e, list, follower);
                typed_call!(
                    FAMILY,
                    0x0097_3590,
                    build_follower_list_recursive(e, this, follower, list)
                );
            }
            node = node_next(e, node);
        }
    }
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object == 0 || !is_actor(e, object) {
            continue;
        }
        let actor = object;
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        );
        if package == 0 {
            continue;
        }
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        );
        let mut kind = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ))
        .u32();
        if kind != 2 {
            let package = typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(actor))
            );
            kind = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32();
            if kind != 7 {
                continue;
            }
        }
        if typed_call!(
            FAMILY,
            0x0088_1650,
            super::actor_core_packages::current_package_target(e, crate::word_as(actor))
        ) == reference
            && !list_contains_value(e, list, actor)
        {
            list_push_value(e, list, actor);
            typed_call!(
                FAMILY,
                0x0097_3590,
                build_follower_list_recursive(e, this, actor, list)
            );
        }
    }
}

// Typed from 00973ab0
/// The first actor of level 0 that owns `reference` (`TESObjectREFR::IsAnOwner`,
/// `005785e0(actor, 1)`) and whose base data's `SellBuysItem` (`0047f600` on
/// `004181e0(actor) + 0x90`, with the form `007af430(reference)`) holds, or 0.
pub fn owner_actor_of(e: &mut Engine, this: Ptr, reference: u32) -> u32 {
    let mut result = 0u32;
    let mut index = 0u32;
    while result == 0 && index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor != 0
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_85e0,
                crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                    e,
                    crate::word_as(reference),
                    crate::word_as(actor),
                    crate::word_as(1u32)
                )
            ))
            .bool()
        {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(actor))
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_f600,
                crate::forms::ai_form::sells_buys_item(
                    e,
                    crate::word_as(base.wrapping_add(0x90)),
                    crate::word_as(form)
                )
            ) {
                result = actor;
            }
        }
    }
    result
}

// Typed from 00973cb0
pub fn tell_processes_reference(e: &mut Engine, this: Ptr, reference: u32) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object != 0 && is_actor(e, object) {
            let process = process_of(e, object);
            e.vcall(process, 0x2c4, &args![reference, 3u32]);
        }
    }
}

// Typed from 00973d50
pub fn object_with_base_value(e: &mut Engine, this: Ptr, value: u32) -> bool {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        if object != 0 && (crate::forms::unplaced_a_005::read_byte_81(e, object) != 0) {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
            if typed_call!(
                crate::forms::FAMILY,
                0x0051_6bf0,
                crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(form))
            ) == value
            {
                return true;
            }
        }
    }
    false
}

// Typed from 00973de0
pub fn end_interrupt_far_actors(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this.addr().wrapping_add(4)))
        )
    {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor == 0 || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool() {
            continue;
        }
        let player_ref = e.mem.u32(PLAYER);
        let mut ends = false;
        let mut decided = false;
        if typed_call!(
            FAMILY,
            0x0095_49a0,
            super::actor_steps::would_talk_to_player(
                e,
                crate::word_as(player_ref),
                crate::word_as(actor)
            )
        ) {
            let distance = f64::from(typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_23b0,
                crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                    e,
                    crate::word_as(player_ref),
                    crate::word_as(actor),
                    0u8,
                    0u8
                )
            ));
            let far = f64::from_bits(e.mem.u64(0x0102_c188));
            if distance > far {
                ends = true;
                decided = true;
            }
        }
        if !decided {
            ends = (typed_call!(
                FAMILY,
                0x0056_6950,
                super::movement::force_next_update(e, crate::word_as(actor))
            ) != 0);
        }
        if ends {
            typed_call!(
                FAMILY,
                0x0088_1680,
                super::actor_core_packages::end_interrupt_package(e, crate::word_as(actor), false)
            );
            let player_ref = e.mem.u32(PLAYER);
            typed_call!(
                FAMILY,
                0x008a_d910,
                super::actor_life_state::move_group_to(
                    e,
                    crate::word_as(actor),
                    crate::word_as(player_ref),
                    false,
                    false
                )
            );
        }
    }
}

// Typed from 00973ee0
pub fn end_interrupt_for_reference(e: &mut Engine, this: Ptr, reference: u32) {
    if reference == 0 {
        return;
    }
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this.addr().wrapping_add(4)))
        )
    {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor == 0 || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool() {
            continue;
        }
        let player_ref = e.mem.u32(PLAYER);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_4a70,
            crate::ai::player_character_p2::fn_00954a70(
                e,
                crate::word_as(player_ref),
                crate::word_as(actor),
                crate::word_as(0u32)
            )
        ))
        .bool()
            || (typed_call!(
                FAMILY,
                0x0056_6950,
                super::movement::force_next_update(e, crate::word_as(actor))
            ) != 0)
        {
            typed_call!(
                FAMILY,
                0x0088_1680,
                super::actor_core_packages::end_interrupt_package(e, crate::word_as(actor), false)
            );
            typed_call!(
                FAMILY,
                0x008a_d910,
                super::actor_life_state::move_group_to(
                    e,
                    crate::word_as(actor),
                    crate::word_as(reference),
                    false,
                    false
                )
            );
        }
    }
}

const DELETING_DESTRUCTOR_SLOT: u32 = 0x10;
const TES: u32 = 0x011d_ea10;

/// What the temp change list does after handling one entry.
enum TempStep {
    /// Go on with the next node.
    Next,
    /// Start again at the head of the list.
    Restart,
}

/// The actor the list is working on (`TEMP_CHANGE_ACTOR`, re-read at every use).
fn temp_actor(e: &Engine) -> u32 {
    e.mem.u32(TEMP_CHANGE_ACTOR)
}

/// Removes `actor` from the temp change list and clears its byte at +0x82.
fn remove_from_temp_list(e: &mut Engine, head: u32, actor: u32) {
    list_remove_value(e, head, actor);
    if actor != 0 {
        e.mem.set_u8(actor.wrapping_add(0x82), 0);
    }
}

/// The same for the current actor (read from the global again).
fn remove_temp_actor_from_list(e: &mut Engine, head: u32) {
    let actor = temp_actor(e);
    remove_from_temp_list(e, head, actor);
}

/// `ProcessArray::RemoveActor(current, level)` when the current actor has a process.
fn remove_temp_actor_from_array(e: &mut Engine, array: u32) {
    let actor = temp_actor(e);
    if process_of(e, actor) != 0 {
        let level = process_level(e, actor) as u32;
        typed_call!(
            crate::process::FAMILY,
            0x0096_aaf0,
            crate::process::array::remove_actor(
                e,
                crate::word_as(array),
                crate::word_as(actor),
                crate::word_as(level)
            )
        );
    }
}

/// Deletes the current actor under the game lock (`~TESForm`, flags 1).
fn delete_temp_actor_under_lock(e: &mut Engine) {
    lock_enter(e, GAME_LOCK);
    let actor = temp_actor(e);
    if actor != 0 {
        e.vcall(actor, DELETING_DESTRUCTOR_SLOT, &args![1u32]);
    }
    lock_leave(e, GAME_LOCK);
}

/// A reference without a file the engine could reload it from: the model loader test
/// `00440d80` holds and the file lookup `00484e60(actor, -1)` finds none.
fn temp_actor_has_no_file(e: &mut Engine) -> bool {
    let actor = temp_actor(e);
    typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        && typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(actor),
                crate::word_as(0xffff_ffffu32)
            )
        ) == 0
}

/// When one of the model-loader tests (`00440d80`, `00440da0`) holds for the current actor: if
/// it has a process and the lock can be entered, removes it from the process array, runs
/// `00931e80` on it and leaves the lock. Returns whether the model-loader test held.
fn release_loaded_model_actor(e: &mut Engine, array: u32) -> bool {
    let actor = temp_actor(e);
    if !(typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor)))
    {
        return false;
    }
    let actor = temp_actor(e);
    if process_of(e, actor) != 0
        && typed_call!(
            crate::interface::FAMILY,
            0x0078_d200,
            crate::interface::methods::loadingmenu_test_current_thread_id(
                e,
                crate::word_as(GAME_LOCK)
            )
        )
    {
        let actor = temp_actor(e);
        let level = process_level(e, actor) as u32;
        typed_call!(
            crate::process::FAMILY,
            0x0096_aaf0,
            crate::process::array::remove_actor(
                e,
                crate::word_as(array),
                crate::word_as(actor),
                crate::word_as(level)
            )
        );
        typed_call!(
            FAMILY,
            0x0093_1e80,
            super::mobile_object::delete_process(e, crate::word_as(actor))
        );
        lock_leave(e, GAME_LOCK);
    }
    true
}

// Typed from 0096eb40
/// `ProcessLists::ChangeProcessLevelTempList` (Xbox PDB): works through the
/// `TempShouldMoveList` changing the process level of each mobile object (`TEMP_CHANGE_ACTOR`
/// is the one being handled; the global is re-read at every use). It returns at once while the
/// player is sleeping or resting. For each entry that answers true to slot 0xfc
/// (`IsMobileObject`) and is not skipped by `00576d30`, [`handle_temp_change_actor`] decides what
/// happens and whether the walk restarts at the head of the list; when the list is exhausted
/// every remaining item is flagged with `SetNeedToChangeProcess(true)`.
///
/// An entry for which slot 0xfc is false is retried without advancing (the game relies on the
/// slot being true for everything in the list).
pub fn change_process_level_temp_list(e: &mut Engine, this: Ptr) {
    let player = e.mem.u32(PLAYER);
    if typed_call!(
        FAMILY,
        0x0094_df60,
        super::movement::is_sleeping_or_resting(e, crate::word_as(player))
    ) {
        return;
    }
    let head = this.addr().wrapping_add(TEMP_SHOULD_MOVE_LIST);
    let mut node = head;
    while node != 0 && node_value(e, node) != 0 {
        e.mem.set_u32(TEMP_CHANGE_ACTOR, 0);
        let first = node_value(e, node);
        if e.vcall(first, SLOT_IS_MOBILE_OBJECT, &[]).bool() {
            let value = node_value(e, node);
            e.mem.set_u32(TEMP_CHANGE_ACTOR, value);
        }
        if temp_actor(e) == 0 {
            continue;
        }
        let mut high = 0u32;
        let current = temp_actor(e);
        if is_actor(e, current) {
            high = temp_actor(e);
        }
        node = node_next(e, node);
        let current = temp_actor(e);
        if typed_call!(
            leaf::FAMILY,
            0x0057_6d30,
            leaf::form_flag_200000(e, current)
        ) {
            continue;
        }
        if let TempStep::Restart = handle_temp_change_actor(e, this, high) {
            node = head;
        }
    }
    // Everything left is flagged to be looked at again.
    let mut node = head;
    while node != 0 && node_value(e, node) != 0 {
        let object = node_value(e, node);
        e.vcall(object, SLOT_CHANGE_PROCESS, &args![1u32]);
        node = node_next(e, node);
    }
}

/// Handles the current actor (`TEMP_CHANGE_ACTOR`; `high` is it when it is an actor). Four
/// cases, tried in this order:
///
/// 1. it is an actor without a process, or the player is talking to somebody else about a
///    reference (`00574900`, `Interface::InDialogWith`): it leaves the process array (and is
///    deleted, `AddReference`d or released as the flags say) and the list;
/// 2. a dead, non-essential high actor whose death time has passed and whose cell is not
///    loaded is removed with its dropped items;
/// 3. a loaded-model actor is released at once if the lock is free;
/// 4. otherwise, depending on the menu mode and `iFormFlags`, the actor is taken out of the
///    list and put on the process level it asks for.
fn handle_temp_change_actor(e: &mut Engine, this: Ptr, high: u32) -> TempStep {
    let array = this.addr().wrapping_add(4);
    let head = this.addr().wrapping_add(TEMP_SHOULD_MOVE_LIST);

    // Case 1: the negation of `(!actor || process != 0) && (!574900 || dialog == current)`.
    let current = temp_actor(e);
    let mut case_one = false;
    if is_actor(e, current) {
        let current = temp_actor(e);
        case_one = process_of(e, current) == 0;
    }
    if !case_one {
        let current = temp_actor(e);
        if crate::forms::unplaced_a_005::read_byte_81(e, current) != 0 {
            let talking_to = typed_call!(
                crate::interface::FAMILY,
                0x0070_5190,
                crate::interface::interface_cpp::interface_in_dialog_with(e)
            );
            case_one = talking_to != temp_actor(e);
        }
    }
    if case_one {
        let current = temp_actor(e);
        if (crate::forms::unplaced_a_005::read_byte_81(e, current) != 0)
            && (typed_call!(
                FAMILY,
                0x0092_f160,
                super::mobile_object::is_talking(e, crate::word_as(current))
            ) != 0)
        {
            typed_call!(
                FAMILY,
                0x0096_d450,
                add_reference(e, Ptr::new(PROCESS_LISTS), current, 0, 0, 0, 0)
            );
        } else if temp_actor_has_no_file(e)
            || ((crate::forms::unplaced_a_005::read_byte_81(e, temp_actor(e)) != 0)
                && !(typed_call!(
                    FAMILY,
                    0x0092_f160,
                    super::mobile_object::is_talking(e, crate::word_as(temp_actor(e)))
                ) != 0))
        {
            remove_temp_actor_from_array(e, array);
            delete_temp_actor_under_lock(e);
        } else {
            release_loaded_model_actor(e, array);
        }
        remove_temp_actor_from_list(e, head);
        return TempStep::Restart;
    }

    // Case 2.
    if high != 0
        && e.vcall(high, SLOT_0X22C, &args![0u32]).bool()
        && !typed_call!(
            FAMILY,
            0x0087_f3d0,
            super::actor_core_values::get_essential(e, crate::word_as(high))
        )
        && typed_call!(
            FAMILY,
            0x0087_f4a0,
            super::actor_core_values::base_respawns(e, crate::word_as(high))
        )
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(high))
        );
        let tes = e.mem.u32(TES);
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(tes),
                crate::word_as(cell),
                0u8
            )
        ) {
            let process = process_of(e, high);
            let death_time = e.vcall(process, 0x69c, &[]).f32();
            if death_time != 0.0 {
                let process = process_of(e, high);
                let death_time = e.vcall(process, 0x69c, &[]).f32();
                let ticks = typed_call!(
                    crate::forms::FAMILY,
                    0x0052_6100,
                    crate::forms::bgs_encounter_zone::reset_time_setting(e)
                );
                let deadline = (x87_step(f64::from(ticks)) + f64::from(death_time)).value();
                let now = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0086_7e30,
                    crate::dispatch::misc_018::fn_00867e30(e, crate::word_as(CALENDAR))
                );
                if f64::from(now) > deadline {
                    let zone = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_7d20,
                        crate::cell_refs::refr_ownership::encounter_zone(e, crate::word_as(high))
                    );
                    if zone != 0
                        && typed_call!(
                            crate::forms::FAMILY,
                            0x0052_6320,
                            crate::forms::bgs_encounter_zone::flag_bit_0(e, crate::word_as(zone))
                        )
                    {
                        return TempStep::Next;
                    }
                    delete_dead_actor(e, head, high);
                    return TempStep::Restart;
                }
            }
        }
    }

    // Case 3.
    let current = temp_actor(e);
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, current))
        && typed_call!(
            crate::interface::FAMILY,
            0x0078_d200,
            crate::interface::methods::loadingmenu_test_current_thread_id(
                e,
                crate::word_as(GAME_LOCK)
            )
        )
    {
        remove_temp_actor_from_array(e, array);
        let current = temp_actor(e);
        typed_call!(
            FAMILY,
            0x0093_1e80,
            super::mobile_object::delete_process(e, crate::word_as(current))
        );
        remove_temp_actor_from_list(e, head);
        lock_leave(e, GAME_LOCK);
        return TempStep::Restart;
    }

    // Case 4.
    let current = temp_actor(e);
    let talking = crate::forms::unplaced_a_005::read_byte_81(e, current) != 0;
    let menu_other = talking
        && typed_call!(
            crate::interface::FAMILY,
            0x0070_2640,
            crate::interface::interface_cpp::interface_get_menu_mode_type(e)
        ) != 0x3f1;
    if !menu_other {
        let current = temp_actor(e);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, current)) & 0x2_0000 == 0 {
            return TempStep::Next;
        }
        let current = temp_actor(e);
        if crate::forms::unplaced_a_005::read_byte_81(e, current) != 0 {
            return TempStep::Next;
        }
    }
    let current = temp_actor(e);
    e.vcall(current, SLOT_CHANGE_PROCESS, &args![0u32]);
    remove_temp_actor_from_list(e, head);
    // Slot 0x224 is called; the game keeps its result in a local it never reads.
    let current = temp_actor(e);
    e.vcall(current, 0x224, &[]);
    if temp_actor_has_no_file(e) {
        remove_temp_actor_from_array(e, array);
        delete_temp_actor_under_lock(e);
        return TempStep::Restart;
    }
    if release_loaded_model_actor(e, array) {
        return TempStep::Restart;
    }
    let current = temp_actor(e);
    let process = process_of(e, current);
    if process != 0 && e.vcall(process, 0x360, &[]).bool() {
        let process = process_of(e, current);
        let package = e.vcall(process, SLOT_0X22C, &[]).u32();
        if package == 0
            || (engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                != 1
                && engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(package))
                ))
                .u32()
                    != 2)
        {
            let process = process_of(e, current);
            e.vcall(process, 0x364, &args![0u32]);
            let process = process_of(e, current);
            let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
            typed_call!(
                crate::process::FAMILY,
                0x0096_a970,
                crate::process::array::process_array_add_actor(
                    e,
                    crate::word_as(array),
                    crate::word_as(current),
                    crate::word_as(level)
                )
            );
        }
    } else {
        e.vcall(current, 0x260, &[]);
        let current = temp_actor(e);
        if current != 0
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, current)) & 0x2_0000 != 0
        {
            e.vcall(current, SLOT_CHANGE_PROCESS, &args![0u32]);
        }
    }
    TempStep::Restart
}

/// A dead high actor is gone for good: slot 0x324 (1, 0, 0), then every item in its dropped-item
/// list is taken out, marked as deleted unless slot 0x160 says it should stay, the list is
/// removed, and the actor leaves the temp list.
fn delete_dead_actor(e: &mut Engine, head: u32, high: u32) {
    e.vcall(high, 0x324, &args![1u32, 0u32, 0u32]);
    let extra = high.wrapping_add(EXTRA_LIST);
    let dropped = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_df90,
        crate::extra_data::links::dropped_item_list(e, crate::word_as(extra))
    );
    if dropped != 0 {
        while !list_is_empty(e, dropped) {
            let item = node_value(e, dropped);
            let extra = item.wrapping_add(EXTRA_LIST);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_de40,
                crate::extra_data::links::add_dropped_item(e, crate::word_as(extra), 0u32)
            );
            if !e.vcall(item, 0x160, &[]).bool() {
                typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_2270,
                    crate::refr_3d::queries::tes_object_refr_mark_as_deleted(
                        e,
                        crate::word_as(item)
                    )
                );
            }
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(dropped))
            );
        }
        let extra = high.wrapping_add(EXTRA_LIST);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_dfd0,
            crate::extra_data::links::remove_dropped_item_list(e, crate::word_as(extra))
        );
    }
    remove_temp_actor_from_list(e, head);
}

const GLOBAL_OBJECT: u32 = 0x011d_df38;

// Typed from 00970810
/// For every object of process level 3 (from the head of level 0 to the tail of level 3) that is
/// an actor and not skipped by `00576d30`: if the actor's process has a package (slot 0x27c)
/// other than its current one (slot 0x22c) and the process level is 0 or 1, and the package is
/// `target`, tells the process slot 0x214; if its current package (slot 0x22c) is `target`,
/// tells slot 0x234 and (unless `0042ce10` of the global at `011ddf38` holds) slot 0x24 with
/// `actor, 1`; and if the actor's package extra (`0041cb10`) is `target`, calls
/// `ExtraDataList::SetPackageExtra` with zeros. `this` is not read.
pub fn update_package_targets(e: &mut Engine, _this: Ptr, target: u32) {
    let lists = Ptr::new(PROCESS_LISTS);
    let mut index = level_start(e, lists, 0);
    while index < level_end(e, lists, 3) {
        let object = object_at(e, lists, index);
        let mut actor = 0u32;
        if object != 0
            && is_actor(e, object)
            && !typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, object))
        {
            actor = object;
        }
        if actor != 0 {
            let mut package = 0u32;
            if process_of(e, actor) != 0 {
                let process = process_of(e, actor);
                package = e.vcall(process, 0x27c, &[]).u32();
            }
            if process_of(e, actor) != 0 && {
                let process = process_of(e, actor);
                package != e.vcall(process, SLOT_0X22C, &[]).u32()
            } {
                let mut level_zero_or_one = 0u32;
                if process_of(e, actor) != 0 {
                    let process = process_of(e, actor);
                    let level =
                        typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
                    if (0..=1).contains(&level) {
                        level_zero_or_one = process_of(e, actor);
                    }
                }
                if package == target && level_zero_or_one != 0 {
                    e.vcall(level_zero_or_one, 0x214, &[]);
                }
            }
            if process_of(e, actor) != 0 && {
                let process = process_of(e, actor);
                e.vcall(process, SLOT_0X22C, &[]).u32() == target
            } {
                let process = process_of(e, actor);
                e.vcall(process, 0x234, &[]);
                let object = e.mem.u32(GLOBAL_OBJECT);
                if !typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce10,
                    crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
                ) {
                    let process = process_of(e, actor);
                    e.vcall(process, 0x24, &args![actor, 1u32]);
                }
            }
            let extra = extra_list(e, actor);
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0041_cb10,
                crate::extra_data::packages::package(e, crate::word_as(extra))
            ) == target
            {
                let extra = extra_list(e, actor);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c930,
                    crate::extra_data::packages::set_package(
                        e,
                        crate::word_as(extra),
                        0u32,
                        crate::word_as(0u32),
                        0u32,
                        0u8,
                        0u8,
                        0u8
                    )
                );
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00970f60
/// Builds the list of the level-0 actors that can detect the actor behind `reference`
/// (`0084e3a0`), sorted by distance to the player. Returns 0 when that actor is `00440da0`,
/// `00440d80` or answers slot 0x22c (with 1). First, when the actor's process (slot 0x5c0)
/// reports a positive count, the count is replaced by the number of entries of the list
/// `00971c30(actor, 0x15, 0)` (0 when there is none) and handed to the process (slot 0x348).
/// Then every level-0 actor that is not `00437bd0`, does not answer slot 0x234, is not the
/// target, does not answer slot 0x22c (with 0) and is not `00440da0`, and for which
/// `Actor::GetDetectionLevelAgainstActor(target)` (`008a0d10`) is positive, is pushed on the
/// list, which is created on the first hit. The list is sorted with `0083fd60` and
/// `DistanceListCompareFn`.
pub fn actors_detecting_reference(e: &mut Engine, this: Ptr, reference: u32) -> u32 {
    let actor = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    if actor != 0
        && (typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
            || e.vcall(actor, SLOT_0X22C, &args![1u32]).bool())
    {
        return 0;
    }
    let mut count = 0i32;
    if actor != 0 {
        let process = process_of(e, actor);
        count = e.vcall(process, 0x5c0, &[]).i32();
    }
    if count > 0 {
        let source = e
            .call(0x0097_1c30, &args![this, actor, 0x15u32, 0u32])
            .u32();
        count = if source != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(source))
            )
        } else {
            0
        };
        let process = process_of(e, actor);
        e.vcall(process, 0x348, &args![count]);
    }
    let mut list = 0u32;
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let mut candidate = 0u32;
        if object != 0 && is_actor(e, object) {
            candidate = object;
        }
        if candidate != 0
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7bd0,
                crate::cell_refs::methods::extradataobjects_test_reference_kind(
                    e,
                    crate::word_as(candidate)
                )
            )
            && !e.vcall(candidate, 0x234, &[]).bool()
            && candidate != actor
            && !e.vcall(candidate, SLOT_0X22C, &args![0u32]).bool()
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, candidate))
        {
            let level = e.with_stack(4, |e, flag| {
                typed_call!(
                    FAMILY,
                    0x008a_0d10,
                    super::actor_p3::actor_get_detection_level_against_actor(
                        e,
                        crate::word_as(candidate),
                        0u8,
                        crate::word_as(actor),
                        crate::word_as(flag.addr()),
                        0u8,
                        0u8,
                        0u32,
                        engine_core::Ptr::new(0)
                    )
                )
            });
            if level > 0 {
                if list == 0 {
                    list = new_list(e);
                }
                list_push_value(e, list, candidate);
            }
        }
        index = index.wrapping_add(1);
    }
    if list != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0083_fd60,
            crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
                e,
                Ptr::new(list),
                0x0097_0ee0u32
            )
        );
    }
    list
}

// Typed from 00973710
/// The highest "how much `reference` is noticed" value of the actors of level 0 (-100 to 100; 0
/// when there is no actor), 100 at once for an actor in combat with it. First clears the flag at
/// +0x66C of the player. Unless `skip_followers` is set, actors that are followers of
/// `reference` (`BuildFollowerListRecursive`), or when `reference` is the player and `00566950`
/// holds, are not looked at. For the others (slot 0x22c with 0, `00440da0` and `00437bd0` all
/// false): when `reference` is the player and the flag is not set, an actor within the distance
/// of the integer setting `011cd850` sets it; an actor in combat (`00493bb0`) that targets
/// `reference` (slot 0x428, `004030b0`) without `009818b0`, or an alarmed one (`008a61b0`) whose
/// package target (`00881650`) is the player, gives 100; otherwise the actor's process (slot
/// 0x2d4, `reference, 0`) gives the value (0x7fffffff meaning 0), clamped to -100..=100, and a
/// positive value of an actor that should attack the player (`008b06d0`) sets
/// `008c8bb0(player, 1)`. The value of the last actor looked at carries over to the actors
/// skipped afterwards.
pub fn highest_notice_value(e: &mut Engine, this: Ptr, reference: u32, skip_followers: u8) -> i32 {
    let mut value: i32 = -100;
    let mut highest: i32 = 0x7fff_ffff;
    let player_ref = e.mem.u32(PLAYER);
    typed_call!(
        FAMILY,
        0x0097_3a70,
        set_player_flag(e, Ptr::new(player_ref), 0)
    );
    let mut index = 0u32;
    loop {
        if index >= level_end(e, this, 0) {
            if highest == 0x7fff_ffff {
                highest = 0;
            }
            return highest;
        }
        let object = object_at(e, this, index);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        let mut skip = false;
        if skip_followers == 0 && actor != 0 {
            e.with_stack(8, |e, list| {
                typed_call!(
                    FAMILY,
                    0x0096_a2d0,
                    super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list.addr()))
                );
                typed_call!(
                    FAMILY,
                    0x0097_3590,
                    build_follower_list_recursive(e, this, reference, list.addr())
                );
                if list_contains_value(e, list.addr(), actor)
                    || (reference == e.mem.u32(PLAYER)
                        && (typed_call!(
                            FAMILY,
                            0x0056_6950,
                            super::movement::force_next_update(e, crate::word_as(actor))
                        ) != 0))
                {
                    skip = true;
                }
                typed_call!(
                    crate::scene::FAMILY,
                    0x0046_ffb0,
                    crate::scene::containers::list_destruct(e, crate::word_as(list.addr()))
                );
            });
        }
        if !skip
            && actor != 0
            && !e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7bd0,
                crate::cell_refs::methods::extradataobjects_test_reference_kind(
                    e,
                    crate::word_as(actor)
                )
            )
        {
            let player_ref = e.mem.u32(PLAYER);
            if reference == player_ref
                && typed_call!(FAMILY, 0x0097_3a90, player_flag(e, Ptr::new(player_ref))) == 0
            {
                let distance = typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_23b0,
                    crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                        e,
                        crate::word_as(reference),
                        crate::word_as(actor),
                        0u8,
                        0u8
                    )
                );
                let setting = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(
                        e,
                        engine_core::Ptr::new(0x011c_d850)
                    )
                );
                let limit = e.mem.u32(setting) as i32;
                if f64::from(distance) <= f64::from(limit) {
                    typed_call!(
                        FAMILY,
                        0x0097_3a70,
                        set_player_flag(e, Ptr::new(player_ref), 1)
                    );
                }
            }
            if (typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
            ) != 0)
                || typed_call!(
                    FAMILY,
                    0x008a_61b0,
                    super::actor_alert::is_alarmed(e, crate::word_as(actor))
                )
            {
                if (typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0049_3bb0,
                    crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
                ) != 0)
                    && e.vcall(actor, 0x428, &[]).u32() != 0
                {
                    let package = e.vcall(actor, 0x428, &[]).u32();
                    if typed_call!(
                        crate::magic::FAMILY,
                        0x0040_30b0,
                        crate::magic::alchemy_item::addiction_item(e, crate::word_as(package))
                    ) == reference
                    {
                        let package = e.vcall(actor, 0x428, &[]).u32();
                        if !typed_call!(
                            FAMILY,
                            0x0098_18b0,
                            super::methods::combatcontroller_test_p_combat_state(
                                e,
                                crate::word_as(package)
                            )
                        ) {
                            return 100;
                        }
                    }
                }
                if typed_call!(
                    FAMILY,
                    0x008a_61b0,
                    super::actor_alert::is_alarmed(e, crate::word_as(actor))
                ) && typed_call!(
                    FAMILY,
                    0x0088_1650,
                    super::actor_core_packages::current_package_target(e, crate::word_as(actor))
                ) == e.mem.u32(PLAYER)
                {
                    return 100;
                }
            }
            let process = process_of(e, actor);
            value = e.vcall(process, 0x2d4, &args![reference, 0u32]).i32();
            if value == 0x7fff_ffff {
                value = 0;
            }
            value = value.clamp(-100, 100);
            if value > 0 {
                let player_ref = e.mem.u32(PLAYER);
                let attack = e.with_stack(4, |e, out| {
                    typed_call!(
                        FAMILY,
                        0x008b_06d0,
                        super::actor_reactions::should_attack_actor(
                            e,
                            crate::word_as(actor),
                            crate::word_as(player_ref),
                            false,
                            crate::word_as(out.addr()),
                            false
                        )
                    )
                });
                if attack {
                    typed_call!(
                        FAMILY,
                        0x008c_8bb0,
                        super::fields::aitaskmanager_write_u8_at_5f8(
                            e,
                            crate::word_as(player_ref),
                            1u8
                        )
                    );
                }
            }
        }
        if highest == 0x7fff_ffff || highest < value {
            highest = value;
        }
        index = index.wrapping_add(1);
    }
}

const PUT_ACTOR_IN: u32 = 0x0088_d2f0;
const PLACEMENT_MANAGER: u32 = 0x0120_2d98;
const MANAGER_CALL: u32 = 0x00c3_dfa0;

/// `TESObjectREFR::GetFirstFreeMarkerIndex(1)` (Xbox PDB, `005682c0`) of a piece of furniture;
/// -1 when none is free.
fn first_free_marker(e: &mut Engine, furniture: u32) -> i32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_82c0,
        crate::cell_refs::object_refr_p2::tes_object_refr_get_first_free_marker_index(
            e,
            crate::word_as(furniture),
            crate::word_as(1u32)
        )
    )
}

/// `TESObjectREFR::GetMarkerAtIndex(index, data)` (Xbox PDB, `00568500`): whether the marker can
/// be used with the process's marker data.
fn marker_usable(e: &mut Engine, furniture: u32, index: i32, data: u32) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8500,
        crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_at_index(
            e,
            crate::word_as(furniture),
            crate::word_as(index),
            crate::word_as(data)
        )
    )
}

/// Whether `furniture` can be used by `actor`: it has no owner (`TESObjectREFR::GetOwner`,
/// `00567790`) or the actor is an owner (`TESObjectREFR::IsAnOwner`, `005785e0(actor, 1)`).
fn furniture_allowed(e: &mut Engine, furniture: u32, actor: u32) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(furniture))
    ) == 0
        || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_85e0,
            crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                e,
                crate::word_as(furniture),
                crate::word_as(actor),
                crate::word_as(1u32)
            )
        ))
        .bool()
}

// Typed from 00972d30
/// `ProcessLists::PlaceActorsinBedsOrChairs` (Xbox PDB): for every actor of level 0 that is not
/// skipped (slot 0x22c with 0 false, slot 0x218 true, not `004938e0`, not `008a3b30`, slot 0x214
/// zero, and the level of its process, `0045cd60`, zero) updates its magic (`008c3c40(0, 0)`)
/// and finds a piece of furniture for it: the furniture its package targets (`00881650`, or the
/// current reference of a patrol package, type 0xd, `009f3390`), else the furniture of its
/// package location (`00886080`: `0067f390` its reference, `00569b80` for a location of type 6,
/// else the process's slot 0x514), if it is furniture (`00568680`) in the actor's space
/// (`00575ca0`). Without one: with a sleep package (type 4) whose slot 0x13c holds, the first
/// bed (`CanSleepOn`, `00509420`) of the furniture list `0055ac00(TES)` the actor may use and
/// that has a free marker (`005682c0`, `00568500`); with an eat package (type 3) whose slot
/// 0x13c holds and that has a best food item (`00891d30`), the first chair (`CanSitOn`,
/// `005093f0`) likewise. Furniture without a usable marker is removed from the list the search
/// walks. When furniture was found and the actor has a 3D node (slot 0x1d0),
/// `Actor::PutActorInChairBedQuick` (`0088d2f0(furniture, marker data, marker index, sleep)`)
/// places it; when the package's furniture had no usable marker, the actor is moved to the
/// closest navmesh point (`006d6f80`) of its position instead. If an actor was placed (the
/// result of the last placing), `00c3dfa0` is called on the global at `01202d98`; finally
/// `00450b60` on `TES`.
pub fn place_actors_in_beds_or_chairs(e: &mut Engine, this: Ptr) {
    let tes = e.mem.u32(TES);
    let mut node = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_ac00,
        crate::cell_refs::fields::tesobjectrefr_member_address_at_94(e, crate::word_as(tes))
    )
    .addr();
    let mut placed = false;
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        index = index.wrapping_add(1);
        let mut actor = 0u32;
        if object != 0 && is_actor(e, object) {
            actor = object;
        }
        if actor == 0
            || e.vcall(actor, SLOT_0X22C, &args![0u32]).bool()
            || !e.vcall(actor, 0x218, &[]).bool()
            || typed_call!(
                crate::game_update::FAMILY,
                0x0049_38e0,
                crate::game_update::readers::is_moving(e, crate::word_as(actor))
            )
            || (typed_call!(
                FAMILY,
                0x008a_3b30,
                super::actor_p3::fn_008a3b30(e, crate::word_as(actor))
            ) != 0)
            || e.vcall(actor, 0x214, &[]).u32() != 0
        {
            continue;
        }
        let process = process_of(e, actor);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
            continue;
        }
        typed_call!(
            FAMILY,
            0x008c_3c40,
            super::actor_update::update_magic(e, crate::word_as(actor), false, false)
        );
        let space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5ca0,
            crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(actor))
        );
        let mut chosen = 0u32;
        let mut sleep = 0u8;
        let mut no_marker = false;
        let location = typed_call!(
            FAMILY,
            0x0088_6080,
            super::actor_p2_speed::current_package_location(e, crate::word_as(actor))
        );
        let mut target = typed_call!(
            FAMILY,
            0x0088_1650,
            super::actor_core_packages::current_package_target(e, crate::word_as(actor))
        );
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        );
        if package != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                == 0xd
        {
            let process = process_of(e, actor);
            let patrol = e.vcall(process, 0x274, &[]).u32();
            if patrol != 0 && e.vcall(patrol, 8, &[]).u32() == 0xd {
                target = typed_call!(
                    FAMILY,
                    0x009f_3390,
                    super::components::patrol_actor_package_data_get_current_reference(
                        e,
                        crate::word_as(patrol)
                    )
                );
            }
        }
        let mut location_reference = 0u32;
        if location != 0 {
            location_reference = typed_call!(
                crate::ai_queries::FAMILY,
                0x0067_f390,
                crate::ai_queries::queries::location_reference(e, crate::word_as(location))
            );
        }
        if location != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::forms::FAMILY,
                0x0067_8ca0,
                crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
            ))
            .u32()
                == 6
        {
            location_reference = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9b80,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                    e,
                    crate::word_as(actor)
                )
            );
        }
        if location_reference == 0 {
            location_reference = if process_of(e, actor) == 0 {
                0
            } else {
                let process = process_of(e, actor);
                e.vcall(process, 0x514, &[]).u32()
            };
        }
        let process = process_of(e, actor);
        let marker_data = e.vcall(process, 0x4d4, &[]).u32();
        let mut marker_index: i32 = -1;

        let target_usable = target != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8680,
                crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(target))
            )
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(target))
            ) == space;
        let location_usable = !target_usable
            && location_reference != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8680,
                crate::cell_refs::methods::tes_object_refr_is_furniture(
                    e,
                    crate::word_as(location_reference)
                )
            )
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(
                    e,
                    crate::word_as(location_reference)
                )
            ) == space;
        if target_usable || location_usable {
            chosen = if target_usable {
                target
            } else {
                location_reference
            };
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, chosen));
            if typed_call!(
                crate::forms::FAMILY,
                0x0050_9420,
                crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(base))
            ) {
                sleep = 1;
            }
            marker_index = first_free_marker(e, chosen);
            if marker_index == -1 || !marker_usable(e, chosen, marker_index, marker_data) {
                chosen = 0;
                no_marker = true;
            }
        } else if package != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                == 4
            && e.vcall(package, 0x13c, &args![actor, 0u32, -1.0f32, 0u32])
                .bool()
        {
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9670,
                crate::cell_refs::methods::tesobjectrefr_get_offset_3(e, crate::word_as(actor))
            ) {
                let process = process_of(e, actor);
                e.vcall(process, 0x284, &args![1u32]);
            }
            while node != 0 && !list_is_empty(e, node) && chosen == 0 {
                let item = node_item(e, node);
                let furniture = e.mem.u32(item);
                let mut removed = false;
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5ca0,
                    crate::cell_refs::components::tes_object_refr_get_space(
                        e,
                        crate::word_as(furniture)
                    )
                ) == space
                    && furniture_allowed(e, furniture, actor)
                {
                    let base =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0050_9420,
                        crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(base))
                    ) {
                        marker_index = first_free_marker(e, furniture);
                        if marker_index == -1
                            || !marker_usable(e, furniture, marker_index, marker_data)
                        {
                            list_remove_value(e, node, furniture);
                            node = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0055_ac00,
                                crate::cell_refs::fields::tesobjectrefr_member_address_at_94(
                                    e,
                                    crate::word_as(tes)
                                )
                            )
                            .addr();
                            removed = true;
                        } else {
                            chosen = furniture;
                            sleep = 1;
                        }
                    }
                }
                if !removed {
                    node = node_next(e, node);
                }
            }
        } else if package != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                == 3
            && e.vcall(package, 0x13c, &args![actor, 0u32, -1.0f32, 0u32])
                .bool()
            && typed_call!(
                FAMILY,
                0x0089_1d30,
                super::actor_p2_items::best_food_item(e, crate::word_as(actor))
            ) != 0
        {
            if !typed_call!(
                FAMILY,
                0x008a_7870,
                super::actor_update::is_eating(e, crate::word_as(actor))
            ) {
                let process = process_of(e, actor);
                e.vcall(process, 0x288, &args![actor, 1u32]);
                e.vcall(actor, 0x200, &args![1u32]);
            }
            while node != 0 && !list_is_empty(e, node) && chosen == 0 {
                let item = node_item(e, node);
                let furniture = e.mem.u32(item);
                let mut removed = false;
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5ca0,
                    crate::cell_refs::components::tes_object_refr_get_space(
                        e,
                        crate::word_as(furniture)
                    )
                ) == space
                    && furniture != 0
                    && furniture_allowed(e, furniture, actor)
                {
                    let base =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0050_93f0,
                        crate::forms::records::tes_furniture_can_sit_on(e, crate::word_as(base))
                    ) {
                        marker_index = first_free_marker(e, furniture);
                        if marker_index == -1
                            || !marker_usable(e, furniture, marker_index, marker_data)
                        {
                            list_remove_value(e, node, furniture);
                            node = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0055_ac00,
                                crate::cell_refs::fields::tesobjectrefr_member_address_at_94(
                                    e,
                                    crate::word_as(tes)
                                )
                            )
                            .addr();
                            removed = true;
                        } else {
                            chosen = furniture;
                            sleep = 0;
                        }
                    }
                }
                if !removed {
                    node = node_next(e, node);
                }
            }
        }

        if chosen != 0 && e.vcall(actor, SLOT_GET_NODE, &[]).u32() != 0 {
            placed = e
                .call(
                    PUT_ACTOR_IN,
                    &args![actor, chosen, marker_data, marker_index, u32::from(sleep)],
                )
                .bool();
        } else if no_marker {
            let vector = e.vcall(actor, 0x1f4, &[]).u32();
            let words = [
                e.mem.u32(vector),
                e.mem.u32(vector.wrapping_add(4)),
                e.mem.u32(vector.wrapping_add(8)),
            ];
            e.with_stack(12, |e, position| {
                for (i, word) in (0u32..).zip(words.iter()) {
                    e.mem.set_u32(position.addr().wrapping_add(4 * i), *word);
                }
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
                );
                let world_space = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5d70,
                    crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                        e,
                        crate::word_as(actor)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_6f80,
                    crate::pathing::pathfind_solvers_c::find_closest_point_on_navmesh(
                        e,
                        crate::word_as(world_space),
                        crate::word_as(cell),
                        crate::word_as(vector),
                        crate::word_as(position.addr())
                    )
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5830,
                    crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                        e,
                        crate::word_as(actor),
                        crate::word_as(position.addr())
                    )
                );
            });
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_2020,
                crate::cell_refs::reference_lifecycle::tes_object_refr_update_3d_position(
                    e,
                    crate::word_as(actor)
                )
            );
        }
    }
    if placed {
        let manager = e.mem.u32(PLACEMENT_MANAGER);
        e.call(MANAGER_CALL, &args![manager, 0u32]);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0b60,
        crate::cell_refs::lifecycle::tes_invoke_listof_beds_and_chairs(e, crate::word_as(tes))
    );
}

/// The effect held by a node of a temporary effect list: `00559450` on the node's item address.
fn effect_of_node(e: &mut Engine, node: u32) -> u32 {
    let item = node_item(e, node);
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item))
}

/// Removes `effect` from the list headed by `list` through a `NiPointer` temporary.
fn remove_effect_from_list(e: &mut Engine, list: u32, effect: u32) {
    e.with_stack(4, |e, pointer| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer.addr()),
                crate::word_as(effect)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_1620,
            crate::pathing::obstacle_containers::obstacle_list_remove(
                e,
                crate::word_as(list),
                crate::word_as(pointer.addr())
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer.addr()))
        );
    });
}

/// The removal tail of the temporary effect sweeps: with a previous node, the effect is removed
/// by value from the list (starting at `previous`) and the walk goes on at the node after
/// `previous`; without one the head node is replaced by its successor (`RemoveHead`) and the
/// walk stays on `node`.
fn drop_effect_node(e: &mut Engine, node: u32, previous: u32, effect: u32) -> u32 {
    if previous != 0 {
        remove_effect_from_list(e, previous, effect);
        node_next(e, previous)
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004e_e8a0,
            crate::dispatch::decal_node::remove_head(e, crate::word_as(node))
        );
        node
    }
}

// Typed from 00973fd0
/// `ProcessLists::AddTempEffect` (Xbox PDB): adds `effect` (a `BSTempEffect`) to the
/// `MagicEffectList` (+0x60) when its slot 0x9c answers 4 to 6, else to the
/// `GlobalTempEffectList` (+0x58). Nothing happens for a null effect.
pub fn add_temp_effect(e: &mut Engine, this: Ptr, effect: u32) {
    if effect == 0 {
        return;
    }
    let kind = e.vcall(effect, 0x9c, &[]).i32();
    let list = if (4..=6).contains(&kind) {
        this.addr().wrapping_add(MAGIC_EFFECT_LIST)
    } else {
        this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST)
    };
    e.with_stack(4, |e, pointer| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer.addr()),
                crate::word_as(effect)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0052_a9b0,
            crate::forms::fallout_shared::append_item(e, crate::word_as(list), pointer.addr())
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer.addr()))
        );
    });
}

// Typed from 009740a0
pub fn remove_effects_of_reference(e: &mut Engine, this: Ptr, reference: u32) {
    for list_offset in [GLOBAL_TEMP_EFFECT_LIST, MAGIC_EFFECT_LIST] {
        let list = this.addr().wrapping_add(list_offset);
        if typed_call!(
            crate::scene::FAMILY,
            0x004a_4460,
            crate::scene::frame::list_is_empty(e, crate::word_as(list))
        ) {
            continue;
        }
        let mut node = list;
        let mut previous = 0u32;
        while node != 0
            && !typed_call!(
                crate::scene::FAMILY,
                0x004a_4460,
                crate::scene::frame::list_is_empty(e, crate::word_as(node))
            )
        {
            let effect = effect_of_node(e, node);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect)) == reference {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0041_fd00,
                    crate::magic::fields::non_actor_magic_caster_set_current_spell(
                        e,
                        crate::word_as(effect),
                        0u32
                    )
                );
                engine_core::typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_8490,
                    crate::garbage::collect::garbage_collector_add_ov3(e, crate::word_as(effect))
                );
                node = drop_effect_node(e, node, previous, effect);
            } else {
                previous = node;
                node = node_next(e, node);
            }
        }
    }
}

// Typed from 00974290
/// Removes from the `GlobalTempEffectList` (+0x58) the effects whose slot 0x9c answers 2 and
/// that are a magic caster effect (`__RTDynamicCast` between the two type descriptors at
/// `0119c08c` and `0119c1e8`) whose `00700300` is `owner`: the effect's `00490e40` (when it has
/// one) gets `00450f90(1)`, the spell is cleared and the effect is handed to the garbage
/// collector and removed. Nothing happens for a null `owner`.
pub fn remove_caster_effects(e: &mut Engine, this: Ptr, owner: u32) {
    if owner == 0 {
        return;
    }
    let list = this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST);
    if typed_call!(
        crate::scene::FAMILY,
        0x004a_4460,
        crate::scene::frame::list_is_empty(e, crate::word_as(list))
    ) {
        return;
    }
    let mut node = list;
    let mut previous = 0u32;
    while node != 0
        && !typed_call!(
            crate::scene::FAMILY,
            0x004a_4460,
            crate::scene::frame::list_is_empty(e, crate::word_as(node))
        )
    {
        let effect = effect_of_node(e, node);
        let mut matched = false;
        if e.vcall(effect, 0x9c, &[]).i32() == 2 {
            let caster = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(effect),
                    0u32,
                    0x0119_c08cu32,
                    0x0119_c1e8u32,
                    0u32
                )
            );
            if caster != 0
                && typed_call!(
                    crate::interface::FAMILY,
                    0x0070_0300,
                    crate::interface::interface_ranges::fn_00700300(e, crate::word_as(caster))
                ) == owner
            {
                matched = true;
                let helper = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_0e40,
                    crate::animation::anim_object::idle_sequence(e, crate::word_as(caster))
                )
                .addr();
                if helper != 0 {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0045_0f90,
                        crate::scene::trees::set_app_culled(e, crate::word_as(helper), 1u8)
                    );
                }
                typed_call!(
                    crate::magic::FAMILY,
                    0x0041_fd00,
                    crate::magic::fields::non_actor_magic_caster_set_current_spell(
                        e,
                        crate::word_as(caster),
                        0u32
                    )
                );
                engine_core::typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_8490,
                    crate::garbage::collect::garbage_collector_add_ov3(e, crate::word_as(effect))
                );
                node = drop_effect_node(e, node, previous, effect);
            }
        }
        if !matched {
            previous = node;
            node = node_next(e, node);
        }
    }
}

/// One walk of [`update_temp_effects`] over a temporary effect list: updates every effect (slot
/// 0x94 with the time `delta`) and removes those whose update returns false, which (for
/// `release_first`, the `GlobalTempEffectList`) first get slot 0x90.
fn update_effect_list(e: &mut Engine, list: u32, delta: f32, release_first: bool) {
    if typed_call!(
        crate::scene::FAMILY,
        0x004a_4460,
        crate::scene::frame::list_is_empty(e, crate::word_as(list))
    ) {
        return;
    }
    let mut node = list;
    let mut first = true;
    while node != 0 {
        let effect = effect_of_node(e, node);
        if !first {
            node = node_next(e, node);
        }
        if effect == 0 || e.vcall(effect, 0x94, &args![delta]).bool() {
            if first {
                node = node_next(e, node);
                first = false;
            }
        } else {
            if release_first {
                e.vcall(effect, 0x90, &[]);
            }
            engine_core::typed_call!(
                crate::garbage::FAMILY,
                0x0086_8490,
                crate::garbage::collect::garbage_collector_add_ov3(e, crate::word_as(effect))
            );
            remove_effect_from_list(e, list, effect);
        }
    }
}

// Typed from 00974420
/// Per-frame update of the temporary effects, one after the other. First tells the process
/// (`008d8520`) of every object of level 0 that is an actor and answers slot 0x57c with true
/// slot 0x584 with the actor. Then updates the `GlobalTempEffectList` and the `MagicEffectList`
/// with the time `delta` (slot 0x94 of each effect; an effect whose update returns false is
/// released, slot 0x90 for the first list, handed to the garbage collector and taken out of the
/// list).
pub fn update_temp_effects(e: &mut Engine, this: Ptr, delta: f32) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let process = if object != 0 {
            process_of(e, object)
        } else {
            0
        };
        if is_actor(e, object) && process != 0 && e.vcall(process, 0x57c, &[]).bool() {
            e.vcall(process, 0x584, &args![object]);
        }
        index = index.wrapping_add(1);
    }
    update_effect_list(
        e,
        this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST),
        delta,
        true,
    );
    update_effect_list(e, this.addr().wrapping_add(MAGIC_EFFECT_LIST), delta, false);
}

// --- 009746c0 .. 00974e90: temporary effects, shader hit effects -----------------------------

/// The effect classes the sweeps test.
const EFFECT_CLASS_SHADER_HIT_SWEEP: u32 = 0x011d_c6b4;
const EFFECT_CLASS_MAGIC_SHADER: u32 = 0x011d_c804;
const EFFECT_CLASS_NAME_SWEEP: u32 = 0x011d_c724;
const EFFECT_CLASS_TEMP_EFFECT_SWEEP: u32 = 0x011d_6b04;
const OBJECT_TYPE_SOURCE: u32 = 0x0118_4920;
const TYPE_PROJECTILE: u32 = 0x0118_9dbc;
const TYPE_KILL_TARGET_LIGHT: u32 = 0x011a_0e88;
const TYPE_KILL_TARGET_HEAVY: u32 = 0x011a_28e0;
/// The save-game stream (a global pointer), its append and its position.
const SAVE_STREAM: u32 = 0x011d_e45c;
/// The per-frame clock the save writes, and `MobileObject::IsinDialogue`.
const SYSTEM_TIME_CLOCK: u32 = 0x011e_0e2c;

fn extra_list(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(object))
    )
}

/// The player pointer the game keeps in a global.
fn player(e: &Engine) -> u32 {
    e.global(PLAYER)
}

/// Visits every non-null effect of the `NiPointer` list at `list` of class `effect_type`, in
/// order (the walk begins with the list's own emptiness test, as the game's loops do).
fn for_each_effect_of_type(
    e: &mut Engine,
    list: u32,
    effect_type: u32,
    mut visit: impl FnMut(&mut Engine, u32),
) {
    if typed_call!(
        crate::scene::FAMILY,
        0x004a_4460,
        crate::scene::frame::list_is_empty(e, crate::word_as(list))
    ) {
        return;
    }
    let mut node = list;
    while node != 0 {
        let effect = effect_of_node(e, node);
        if effect != 0
            && typed_call!(
                crate::draw_f::FAMILY,
                0x0043_b300,
                crate::draw_f::helpers::is_kind_of(
                    e,
                    crate::word_as(effect_type),
                    crate::word_as(effect)
                )
            )
        {
            visit(e, effect);
        }
        node = node_next(e, node);
    }
}

/// The worldspace of an effect (`PathingLocation::GetWorldspace`).
fn effect_worldspace(e: &mut Engine, effect: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(effect))
    )
}

// Typed from 009746c0
/// `ProcessLists::UpdateTempEffects`: without the byte setting at `011f127c`, the per-frame
/// temporary effect update runs. With it, the effects of the two temporary effect lists are
/// copied to a stack scrap array (`effect`, `delta`, "in the first list", "expired" at +8/+9),
/// the task manager runs `fn_00974960` over them, and the expired effects go to the garbage
/// collector and are removed from their list.
pub fn fn_009746c0(e: &mut Engine, this: Ptr, delta: f32) {
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, 0x011f_127cu32)
    );
    if e.mem.u8(setting) == 0 {
        typed_call!(FAMILY, 0x0097_4420, update_temp_effects(e, this, delta));
        return;
    }
    let first_list = this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST);
    let second_list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    let first_count = typed_call!(FAMILY, 0x0097_8990, fn_00978990(e, Ptr::new(first_list)));
    let second_count = typed_call!(FAMILY, 0x0097_8990, fn_00978990(e, Ptr::new(second_list)));
    if first_count.wrapping_add(second_count) == 0 {
        return;
    }
    e.with_stack(0x14, |e, array| {
        typed_call!(FAMILY, 0x0097_8c50, fn_00978c50(e, Ptr::new(array.addr())));
        for (list, in_first) in [(first_list, 1u8), (second_list, 0u8)] {
            let mut node = list;
            while node != 0 {
                let effect = effect_of_node(e, node);
                if effect != 0 {
                    let slot =
                        typed_call!(FAMILY, 0x0097_8bc0, fn_00978bc0(e, Ptr::new(array.addr())));
                    let record = typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_1440,
                        crate::pathing::navmesh::entry_12(
                            e,
                            crate::word_as(array.addr()),
                            crate::word_as(slot)
                        )
                    );
                    e.mem.set_u32(record, effect);
                    let record = typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_1440,
                        crate::pathing::navmesh::entry_12(
                            e,
                            crate::word_as(array.addr()),
                            crate::word_as(slot)
                        )
                    );
                    e.mem.set_u32(record.wrapping_add(4), delta.to_bits());
                    let record = typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_1440,
                        crate::pathing::navmesh::entry_12(
                            e,
                            crate::word_as(array.addr()),
                            crate::word_as(slot)
                        )
                    );
                    e.mem.set_u8(record.wrapping_add(8), in_first);
                    let record = typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_1440,
                        crate::pathing::navmesh::entry_12(
                            e,
                            crate::word_as(array.addr()),
                            crate::word_as(slot)
                        )
                    );
                    e.mem.set_u8(record.wrapping_add(9), 0);
                }
                node = node_next(e, node);
            }
        }
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array.addr())) != 0 {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array.addr()));
            e.with_stack(0x20, |e, task| {
                typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_cf10,
                    crate::task_queue::interface::fn_0087cf10(
                        e,
                        crate::word_as(task.addr()),
                        0x0097_4960u32,
                        array.addr(),
                        crate::word_as(count)
                    )
                );
                let manager: u32 = e.global(TASK_MANAGER);
                engine_core::typed_call!(
                    crate::task_queue::FAMILY,
                    0x00c4_4c90,
                    crate::task_queue::parallel::split(e, crate::word_as(manager), task.addr())
                );
            });
            let mut position = 0u32;
            while position
                < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array.addr()))
            {
                let record = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7af0,
                    crate::pathing::navmesh::entry_12_of(
                        e,
                        crate::word_as(array.addr()),
                        crate::word_as(position)
                    )
                );
                if e.mem.u8(record.wrapping_add(9)) != 0 {
                    let effect = e.mem.u32(record);
                    engine_core::typed_call!(
                        crate::garbage::FAMILY,
                        0x0086_8490,
                        crate::garbage::collect::garbage_collector_add_ov3(
                            e,
                            crate::word_as(effect)
                        )
                    );
                    let list = if e.mem.u8(record.wrapping_add(8)) != 0 {
                        first_list
                    } else {
                        second_list
                    };
                    remove_effect_from_list(e, list, effect);
                }
                position = position.wrapping_add(1);
            }
        }
        typed_call!(FAMILY, 0x0097_8cf0, fn_00978cf0(e, Ptr::new(array.addr())));
    });
}

// Typed from 00974960
pub fn fn_00974960(e: &mut Engine, array: u32, index: u32) {
    let record = typed_call!(
        crate::pathing::FAMILY,
        0x006a_7af0,
        crate::pathing::navmesh::entry_12_of(e, crate::word_as(array), crate::word_as(index))
    );
    let delta = f32::from_bits(e.mem.u32(record.wrapping_add(4)));
    let effect = e.mem.u32(record);
    if !e.vcall(effect, 0x94, &args![delta]).bool() {
        e.mem.set_u8(record.wrapping_add(9), 1);
    }
}

// Typed from 009749b0
/// For every effect of the `MagicEffectList` (+0x60) of class `011dc6b4` whose worldspace is
/// `worldspace`: calls its slot 0xc8 and sets its byte at +0x24 (`00461310`).
pub fn fn_009749b0(e: &mut Engine, this: Ptr, worldspace: u32) {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_SHADER_HIT_SWEEP, |e, effect| {
        if effect_worldspace(e, effect) == worldspace {
            e.vcall(effect, 0xc8, &[]);
            typed_call!(
                crate::forms::FAMILY,
                0x0046_1310,
                crate::forms::unplaced_members::set_byte_24(e, crate::word_as(effect), 1u8)
            );
        }
    });
}

// Typed from 00974a50
/// `ProcessLists::FinishMagicShaderHitEffect` (Xbox PDB): for every effect of the
/// `MagicEffectList` of class `011dc804` in `worldspace` whose `00671d10` is `shader`, sets the
/// byte at +0x24 (`00461310`).
pub fn processlists_finish_magic_shader_hit_effect(
    e: &mut Engine,
    this: Ptr,
    worldspace: u32,
    shader: u32,
) {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_MAGIC_SHADER, |e, effect| {
        if effect_worldspace(e, effect) == worldspace
            && typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, effect)) == shader
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_1310,
                crate::forms::unplaced_members::set_byte_24(e, crate::word_as(effect), 1u8)
            );
        }
    });
}

// Typed from 00974af0
/// Like `FinishMagicShaderHitEffect` without the worldspace test: sets the byte at +0x24 of every
/// `MagicEffectList` effect of class `011dc804` whose `00671d10` is `shader`.
pub fn fn_00974af0(e: &mut Engine, this: Ptr, shader: u32) {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_MAGIC_SHADER, |e, effect| {
        if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, effect)) == shader {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_1310,
                crate::forms::unplaced_members::set_byte_24(e, crate::word_as(effect), 1u8)
            );
        }
    });
}

// Typed from 00974b80
/// Sets the byte at +0x24 of every `MagicEffectList` effect of class `011dc724` in `worldspace`
/// for which `00408b20(effect->0055b980(), name)` is zero (the effect's field at +0x2c against
/// `name`).
pub fn fn_00974b80(e: &mut Engine, this: Ptr, worldspace: u32, name: u32) {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_NAME_SWEEP, |e, effect| {
        if effect_worldspace(e, effect) == worldspace {
            let effect_name = typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(effect))
            );
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(effect_name),
                    crate::word_as(name)
                )
            ))
            .u32()
                == 0
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1310,
                    crate::forms::unplaced_members::set_byte_24(e, crate::word_as(effect), 1u8)
                );
            }
        }
    });
}

// Typed from 00974c30
/// Sets the byte at +0x28 (`00929260`) of every effect of the `GlobalTempEffectList` (+0x58) of
/// class `011d6b04`.
pub fn fn_00974c30(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST);
    for_each_effect_of_type(e, list, EFFECT_CLASS_TEMP_EFFECT_SWEEP, |e, effect| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0092_9260,
            crate::game_update::cell_frame::terrain_set_flag(e, crate::word_as(effect), 1u8)
        );
    });
}

// Typed from 00974cb0
/// The effect of the `MagicEffectList` of class `011dc804` in `worldspace` with the smallest value
/// at +0x10 (`00621b00`, a `float`, starting from `FLT_MAX`) among those whose byte at +0x28 is
/// clear; null when none.
pub fn fn_00974cb0(e: &mut Engine, this: Ptr, worldspace: u32) -> u32 {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    let mut best = 0u32;
    let mut best_value: f32 = e.global(LARGEST_FLOAT);
    for_each_effect_of_type(e, list, EFFECT_CLASS_MAGIC_SHADER, |e, effect| {
        if effect_worldspace(e, effect) == worldspace {
            let value = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_1b00,
                crate::havok::decal_caster::float_at_10(e, crate::word_as(effect))
            );
            if value < best_value
                && typed_call!(
                    FAMILY,
                    0x0097_4d90,
                    movement::byte_at_28(e, Ptr::new(effect))
                ) == 0
            {
                best = effect;
                best_value = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_1b00,
                    crate::havok::decal_caster::float_at_10(e, crate::word_as(effect))
                );
            }
        }
    });
    best
}

// Typed from 00974db0
/// `ProcessLists::FindAndCleanupWeaponShaderHitEffect` (Xbox PDB): among the `MagicEffectList`
/// effects of class `011dc804` in `worldspace` whose byte at +0x28 is set and for which
/// `00543c30` is false, keeps the first one whose `00671d10` is `shader` and returns it; every
/// other such effect gets its byte at +0x24 set (`00461310`).
pub fn processlists_find_and_cleanup_weapon_shader_hit_effect(
    e: &mut Engine,
    this: Ptr,
    worldspace: u32,
    shader: u32,
) -> u32 {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    let mut found = 0u32;
    for_each_effect_of_type(e, list, EFFECT_CLASS_MAGIC_SHADER, |e, effect| {
        if effect_worldspace(e, effect) == worldspace
            && typed_call!(
                FAMILY,
                0x0097_4d90,
                movement::byte_at_28(e, Ptr::new(effect))
            ) != 0
            && !(typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_3c30,
                crate::cell_refs::records::get_tes_object_cell_c_cell_flags(
                    e,
                    crate::word_as(effect)
                )
            ) != 0)
        {
            if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, effect)) == shader
                && found == 0
            {
                found = effect;
            } else {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1310,
                    crate::forms::unplaced_members::set_byte_24(e, crate::word_as(effect), 1u8)
                );
            }
        }
    });
    found
}

// Typed from 00974e90
/// Among the `MagicEffectList` effects whose slot 0x9c answers 6 and that have an owner
/// (`009611e0`), takes the one with the smallest value at +0x10 (`00621b00`, a `float`, starting
/// from `FLT_MAX`) whose owner's `0059bb30` object answers `kind` in its slot 4 and for which
/// `007043c0(test)` holds. That effect gets slot 0xc4 and `008216c0`; true is returned; false
/// when the list is empty or nothing qualifies.
pub fn fn_00974e90(e: &mut Engine, this: Ptr, kind: u32, test: u32) -> bool {
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    if typed_call!(
        crate::scene::FAMILY,
        0x004a_4460,
        crate::scene::frame::list_is_empty(e, crate::word_as(list))
    ) {
        return false;
    }
    let mut best = 0u32;
    let mut best_value: f32 = e.global(LARGEST_FLOAT);
    let mut node = list;
    while node != 0 {
        let effect = effect_of_node(e, node);
        if effect != 0 && e.vcall(effect, 0x9c, &[]).i32() == 6 {
            let owner = typed_call!(
                FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, Ptr::new(effect))
            );
            if owner != 0
                && engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_1b00,
                    crate::havok::decal_caster::float_at_10(e, crate::word_as(effect))
                ) < best_value
            {
                let texture = crate::forms::unplaced_a_005::read_word_24(e, owner);
                if texture != 0 {
                    let texture = crate::forms::unplaced_a_005::read_word_24(e, owner);
                    if e.vcall(texture, 4, &[]).u32() == kind
                        && typed_call!(crate::interface::FAMILY, 0x0070_43c0, crate::interface::interface_ranges::fn_007043c0(e); words test)
                    {
                        best = effect;
                        best_value = engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x0062_1b00,
                            crate::havok::decal_caster::float_at_10(e, crate::word_as(effect))
                        );
                    }
                }
            }
        }
        node = node_next(e, node);
    }
    if best == 0 {
        return false;
    }
    e.vcall(best, 0xc4, &[]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_16c0,
        crate::magic::shader_hit_effect::magic_shader_hit_effect_reset_alpha_timer(
            e,
            crate::word_as(best)
        )
    );
    true
}

// --- 00974fc0 .. 00975c50: projectiles, crimes, save and load --------------------------------

const BUFFER_START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
const BUFFER_LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;

// Typed from 00974fc0
pub fn processlists_stop_all_actors_in_dialog(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0
            && is_actor(e, object)
            && typed_call!(
                FAMILY,
                0x0093_36c0,
                super::mobile_object::is_in_dialogue(e, crate::word_as(object))
            )
        {
            let partner = e.vcall(object, 0x2c8, &[]).u32();
            if partner != player(e) {
                e.vcall(object, 0x288, &[]);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00975080
/// Walks the list at +0x70 (`ProjectilePostProcessList`) and removes every entry that is a
/// projectile (`__RTDynamicCast` to `01189dbc`) whose `009bec50(0.0)` answers true.
pub fn fn_00975080(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(PROJECTILE_POST_PROCESS_LIST);
    if list_is_empty(e, list) {
        return;
    }
    let mut previous = list;
    let mut node = list;
    while node != 0 && !list_is_empty(e, node) {
        let item = node_value(e, node);
        let mut remove = false;
        let projectile = cast_object(e, item, TYPE_PROJECTILE);
        if projectile != 0 {
            remove = typed_call!(
                FAMILY,
                0x009b_ec50,
                super::projectile::fn_009bec50(e, crate::word_as(projectile), 0.0f32)
            );
        }
        if remove {
            list_remove_value(e, list, item);
            if node != previous {
                node = node_next(e, previous);
            }
        } else {
            previous = node;
            node = node_next(e, node);
        }
    }
}

/// `__RTDynamicCast(object, 0, OBJECT_TYPE_SOURCE, target, 0)`.
fn cast_object(e: &mut Engine, object: u32, target: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(OBJECT_TYPE_SOURCE),
            crate::word_as(target),
            0u32
        )
    )
}

// Typed from 00975160
/// `ProcessLists::KillAllProjectiles` (Xbox PDB): for every object of level 0, slot 0xc4(1) on a
/// `011a0e88` or else `011a28e0` object; for a projectile (`01189dbc`) whose `004181e0` is null,
/// or whose `004181e0` answers neither `00975300` nor `005de080`, `009bc8f0`. Then slot 0xc4(1)
/// on every `011a28e0` object of level 1.
pub fn processlists_kill_all_projectiles(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let first = cast_object(e, object, TYPE_KILL_TARGET_LIGHT);
        if first != 0 {
            e.vcall(first, 0xc4, &args![1u32]);
        } else {
            let second = cast_object(e, object, TYPE_KILL_TARGET_HEAVY);
            if second != 0 {
                e.vcall(second, 0xc4, &args![1u32]);
            } else {
                let projectile = cast_object(e, object, TYPE_PROJECTILE);
                if projectile != 0 {
                    let mut kill = true;
                    if typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(projectile))
                    ) != 0
                    {
                        let inner = typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_81e0,
                            crate::extra_data::access::save_form(e, crate::word_as(projectile))
                        );
                        if typed_call!(FAMILY, 0x0097_5300, fn_00975300(e, inner)) {
                            kill = false;
                        } else {
                            let inner = typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_81e0,
                                crate::extra_data::access::save_form(e, crate::word_as(projectile))
                            );
                            if typed_call!(
                                crate::dispatch::FAMILY,
                                0x005d_e080,
                                crate::dispatch::forward::tesscriptfunctions_forward_form_flag_test(
                                    e,
                                    crate::word_as(inner)
                                )
                            ) {
                                kill = false;
                            }
                        }
                    }
                    if kill {
                        typed_call!(
                            FAMILY,
                            0x009b_c8f0,
                            super::projectile::fn_009bc8f0(e, crate::word_as(projectile))
                        );
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }
    let mut index = level_start(e, this, 1);
    while index < level_end(e, this, 1) {
        let object = object_at(e, this, index);
        let target = cast_object(e, object, TYPE_KILL_TARGET_HEAVY);
        if target != 0 {
            e.vcall(target, 0xc4, &args![1u32]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00975300
pub fn fn_00975300(e: &mut Engine, this: u32) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(this), 4u32)
    )
}

// Typed from 00975320
pub fn fn_00975320(e: &mut Engine, this: Ptr, reference: u32) {
    for i in 0..5u32 {
        let list: u32 = e.mem.u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        let mut node = list;
        let mut previous = 0u32;
        while node != 0 && !list_is_empty(e, node) {
            let item = node_value(e, node);
            let mut removed = false;
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == reference
                || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == reference
            {
                if previous != 0 {
                    list_remove_value(e, previous, item);
                    node = node_next(e, previous);
                } else {
                    typed_call!(
                        crate::sky::FAMILY,
                        0x0063_f7b0,
                        crate::sky::runs::pop_first_node(e, crate::word_as(node))
                    );
                }
                if item != 0 {
                    typed_call!(
                        FAMILY,
                        0x008f_25e0,
                        super::destroy::highprocess_scalar_deleting_destructor_2(
                            e,
                            crate::word_as(item),
                            1u32
                        )
                    );
                }
                removed = true;
            } else if is_actor(e, reference) {
                engine_core::typed_call!(crate::ai::FAMILY, 0x009e_ba00, crate::ai::combat_coordination::forget_crime_actor(e, crate::word_as(item), crate::word_as(reference)); registers item, reference);
            }
            if !removed {
                previous = node;
                node = node_next(e, node);
            }
        }
    }
}

// Typed from 00975450
pub fn fn_00975450(e: &mut Engine, this: Ptr) -> u16 {
    let mut size: u16 = 4;
    for i in 0..5u32 {
        let list: u32 = e.mem.u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        size = size.wrapping_add(2);
        let mut node = list;
        while node != 0 && !list_is_empty(e, node) {
            let item = node_value(e, node);
            size = size.wrapping_add(engine_core::typed_call!(crate::ai::FAMILY, 0x009e_bb80, crate::ai::combat_coordination::crime_save_size(e, crate::word_as(item)); registers item).u16());
            node = node_next(e, node);
        }
    }
    size
}

// Typed from 009754f0
pub fn processlists_save_game(e: &mut Engine, this: Ptr) {
    let stream: u32 = e.global(SAVE_STREAM);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(stream),
            crate::word_as(SYSTEM_TIME_CLOCK),
            4u32
        )
    );
    e.with_stack(4, |e, count_slot| {
        for i in 0..5u32 {
            let mut count: u16 = 0;
            e.mem.set_u16(count_slot.addr(), count);
            let position = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(stream))
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(stream),
                    crate::word_as(count_slot.addr()),
                    2u32
                )
            );
            let mut node: u32 = e.mem.u32(
                this.addr()
                    .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                    .wrapping_add(4 * i),
            );
            while node != 0 && !list_is_empty(e, node) {
                let item = node_value(e, node);
                engine_core::typed_call!(crate::ai::FAMILY, 0x009e_bca0, crate::ai::combat_coordination::save_crime(e, crate::word_as(item)); registers item);
                count = count.wrapping_add(1);
                node = node_next(e, node);
            }
            e.mem.set_u16(position, count);
        }
    });
}

/// Calls `visit(effect)` for every effect of the `GlobalTempEffectList` (+0x58), then of the
/// `MagicEffectList` (+0x60): each walk stops at the list's first empty node.
fn for_each_saved_effect_list(e: &mut Engine, this: Ptr, mut visit: impl FnMut(&mut Engine, u32)) {
    for offset in [GLOBAL_TEMP_EFFECT_LIST, MAGIC_EFFECT_LIST] {
        let mut node = this.addr().wrapping_add(offset);
        while node != 0
            && !typed_call!(
                crate::scene::FAMILY,
                0x004a_4460,
                crate::scene::frame::list_is_empty(e, crate::word_as(node))
            )
        {
            let effect = effect_of_node(e, node);
            visit(e, effect);
            node = node_next(e, node);
        }
    }
}

// Typed from 009755b0
pub fn fn_009755b0(e: &mut Engine, this: Ptr) -> u32 {
    let mut size = 2u32;
    for_each_saved_effect_list(e, this, |e, effect| {
        if e.vcall(effect, 0xa0, &[]).bool() {
            size = size.wrapping_add(1);
            let own = u32::from(e.vcall(effect, 0xa4, &[]).u16());
            size = size.wrapping_add(own);
        }
    });
    size
}

// Typed from 009756c0
pub fn processlists_save_temp_effects_list(e: &mut Engine, this: Ptr) {
    let stream: u32 = e.global(SAVE_STREAM);
    e.with_stack(4, |e, slot| {
        let mut count: u16 = 0;
        e.mem.set_u16(slot.addr(), count);
        let position = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(stream))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(stream),
                crate::word_as(slot.addr()),
                2u32
            )
        );
        for_each_saved_effect_list(e, this, |e, effect| {
            if e.vcall(effect, 0xa0, &[]).bool() {
                let kind = e.vcall(effect, 0x9c, &[]).u8();
                e.mem.set_u8(slot.addr().wrapping_add(2), kind);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0085_79b0,
                    crate::forms::operations::tessaveloadgame_invoke_memcpy(
                        e,
                        crate::word_as(stream),
                        crate::word_as(slot.addr().wrapping_add(2)),
                        1u32
                    )
                );
                e.vcall(effect, 0xac, &[]);
                count = count.wrapping_add(1);
            }
        });
        e.mem.set_u16(position, count);
    });
}

// Typed from 00975840
pub fn processlists_save_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    for offset in [0x154u32, 0x158, 0x103b4, 0x103b8] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr().wrapping_add(offset)),
                4u32,
                0u32
            )
        );
    }
    for i in 0..5u32 {
        let mut count = 0u32;
        let start = e
            .call(BUFFER_START_VARIABLE_SIZED_VALUE, &args![buffer])
            .u32();
        let mut node: u32 = e.mem.u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        while node != 0 {
            let crime = node_value(e, node);
            if crime != 0 {
                engine_core::typed_call!(crate::ai::FAMILY, 0x009e_bfe0, crate::ai::combat_coordination::crime_save_game(e, crate::word_as(crime), crate::word_as(buffer)); registers crime, buffer);
                count = count.wrapping_add(1);
            }
            node = node_next(e, node);
        }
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
}

// Typed from 00975930
/// `ProcessLists::LoadGame` (Xbox PDB): reads +0x154 (and +0x158 when the buffer's slot 0 answers
/// 0x12 or more), +0x103b4 and +0x103b8 (4 bytes each); then for each of the five crime lists
/// reads the variable sized value (the count), clears the list (or creates it when there is
/// none) and pushes that many crimes, each constructed and loaded from the buffer.
pub fn processlists_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr().wrapping_add(0x154)),
            4u32
        )
    );
    if e.vcall(buffer, 0, &[]).u8() >= 0x12 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr().wrapping_add(0x158)),
                4u32
            )
        );
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr().wrapping_add(0x103b4)),
            4u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr().wrapping_add(0x103b8)),
            4u32
        )
    );
    for i in 0..5u32 {
        let count = e
            .call(BUFFER_LOAD_VARIABLE_SIZED_VALUE, &args![buffer])
            .u32();
        if count == 0 {
            continue;
        }
        let slot = this
            .addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * i);
        if e.mem.u32(slot) == 0 {
            let list = new_list(e);
            e.mem.set_u32(slot, list);
        } else {
            let list = e.mem.u32(slot);
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
        }
        for _ in 0..count {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x3cu32)
            )
            .addr();
            let crime = if memory == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009e_b420,
                    crate::ai::combat_procedures::construct(e, crate::word_as(memory))
                )
                .addr()
            };
            engine_core::typed_call!(crate::ai::FAMILY, 0x009e_c1a0, crate::ai::combat_coordination::crime_load_game(e, crate::word_as(crime), crate::word_as(buffer)); registers crime, buffer);
            let list = e.mem.u32(slot);
            list_push_value(e, list, crime);
        }
    }
}

// Typed from 00975af0
pub fn fn_00975af0(e: &mut Engine, this: Ptr, buffer: u32) {
    for i in 0..5u32 {
        let mut node: u32 = e.mem.u32(
            this.addr()
                .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
                .wrapping_add(4 * i),
        );
        while node != 0 {
            let crime = node_value(e, node);
            if crime != 0 {
                engine_core::typed_call!(crate::ai::FAMILY, 0x009e_c400, crate::ai::combat_coordination::resolve_crime_references(e, crate::word_as(crime), crate::word_as(buffer)); registers crime, buffer);
            }
            node = node_next(e, node);
        }
    }
    typed_call!(FAMILY, 0x0096_e310, rebuild_alive_actors(e, this));
}

// Typed from 00975b60
pub fn fn_00975b60(e: &mut Engine, this: Ptr, _unused_0: u32) {
    e.mem.set_f32(this.addr().wrapping_add(0x154), 0.0);
    e.mem.set_f32(this.addr().wrapping_add(0x158), 0.0);
    e.mem.set_u32(this.addr().wrapping_add(0x103b8), 0);
    for i in 0..5u32 {
        let slot = this
            .addr()
            .wrapping_add(GLOBAL_CRIME_LIST_ARRAY)
            .wrapping_add(4 * i);
        let list = e.mem.u32(slot);
        while list != 0 && node_value(e, list) != 0 {
            let crime = node_value(e, list);
            if crime != 0 {
                typed_call!(
                    FAMILY,
                    0x008f_25e0,
                    super::destroy::highprocess_scalar_deleting_destructor_2(
                        e,
                        crate::word_as(crime),
                        1u32
                    )
                );
            }
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(list))
            );
        }
        list_delete(e, list);
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00975c50
pub fn fn_00975c50(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let list = this.addr().wrapping_add(GLOBAL_TEMP_EFFECT_LIST);
    while !typed_call!(
        crate::scene::FAMILY,
        0x004a_4460,
        crate::scene::frame::list_is_empty(e, crate::word_as(list))
    ) {
        let effect = effect_of_node(e, list);
        if effect != 0 {
            e.vcall(effect, 0x90, &[]);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004e_e8a0,
            crate::dispatch::decal_node::remove_head(e, crate::word_as(list))
        );
    }
    let list = this.addr().wrapping_add(MAGIC_EFFECT_LIST);
    while !typed_call!(
        crate::scene::FAMILY,
        0x004a_4460,
        crate::scene::frame::list_is_empty(e, crate::word_as(list))
    ) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004e_e8a0,
            crate::dispatch::decal_node::remove_head(e, crate::word_as(list))
        );
    }
    typed_call!(FAMILY, 0x0097_5cf0, fn_00975cf0(e));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004e_e7d0,
        crate::dispatch::decal_node::clear_all_nodes(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_fef0,
        crate::cell_refs::operations::initialize_globals(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_42a0,
        crate::cell_refs::decal_picks::fn_004a42a0(e)
    );
}

// Typed from 00975cf0
/// Runs `004ee920` on the object at `011d6a30` and clears the word at `011d6a20`.
pub fn fn_00975cf0(e: &mut Engine) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_e920,
        crate::forms::run_004ee920::fn_004ee920(e, crate::word_as(0x011d_6a30u32))
    );
    e.set_global(0x011d_6a20, 0u32);
}

// --- 00975d10 .. 009764a0: resting, flushing, close-to-player --------------------------------

// Typed from 00975d10
/// `ProcessLists::Update3DAfterResting` (Xbox PDB): unless the byte at `011d8909` is set, walks
/// the whole process array. For each actor: when it has a 3D node (slot 0x1d0) but its cell
/// (`008d6f30`) is missing or not loaded (`004511e0(cell, 0)`), slot 0x1cc(0, 0) is called and
/// nothing else. Otherwise, when it still has no 3D node and neither `00445750(actor)` (on the
/// object at `011c3b3c`), `00440da0` nor `00440d80` hold, and its cell is loaded
/// (`004511e0(cell, 1)`), the actor is added to its cell (`00548230(cell, actor, 0)`) and the walk
/// restarts at index 1. Afterwards the furniture list is rebuilt (`00459870(TES)`) and the actors
/// are placed in beds and chairs.
pub fn processlists_update_3d_after_resting(e: &mut Engine, this: Ptr) {
    if e.global::<u8>(0x011d_8909) != 0 {
        return;
    }
    let array = array_at(this).addr();
    let tes: u32 = e.global(TES);
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(array))
        )
    {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            let actor = object;
            if e.vcall(actor, SLOT_GET_NODE, &[]).u32() != 0 {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
                );
                if cell == 0
                    || !typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_11e0,
                        crate::cell_refs::attach::is_cell_loaded(
                            e,
                            crate::word_as(tes),
                            crate::word_as(cell),
                            0u8
                        )
                    )
                {
                    e.vcall(actor, 0x1cc, &args![0u32, 0u32]);
                    index = index.wrapping_add(1);
                    continue;
                }
            }
            let navigator: u32 = e.global(0x011c_3b3c);
            if e.vcall(actor, SLOT_GET_NODE, &[]).u32() == 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_5750,
                    crate::cell_refs::reference_queries::model_loader_has_queued_reference(
                        e,
                        crate::word_as(navigator),
                        crate::word_as(actor)
                    )
                ) == 0
                && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
                && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, actor))
                && typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
                ) != 0
            {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
                );
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_11e0,
                    crate::cell_refs::attach::is_cell_loaded(
                        e,
                        crate::word_as(tes),
                        crate::word_as(cell),
                        1u8
                    )
                ) {
                    let cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
                    );
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_8230,
                        crate::cell_refs::scene_effects::tes_object_cell_add_reference(
                            e,
                            crate::word_as(cell),
                            crate::word_as(actor),
                            crate::word_as(0u32)
                        )
                    );
                    index = 0;
                }
            }
        }
        index = index.wrapping_add(1);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_9870,
        crate::cell_refs::tes_p2::tes_create_furniture_list(e, crate::word_as(tes))
    );
    typed_call!(FAMILY, 0x0097_2d30, place_actors_in_beds_or_chairs(e, this));
}

// Typed from 00975ea0
pub fn fn_00975ea0(e: &mut Engine, this: Ptr) {
    for level in [3u32, 2] {
        let mut index = level_start(e, this, level);
        while index < level_end(e, this, level) {
            let object = object_at(e, this, index);
            if object != 0 && is_actor(e, object) && !e.vcall(object, SLOT_22C, &args![0u32]).bool()
            {
                e.vcall(object, 0x208, &args![1u32]);
            }
            index = index.wrapping_add(1);
        }
    }
}

// Typed from 00975f90
/// For every actor of level 0 whose slot 0x22c(0) is false, runs `00483710`.
pub fn fn_00975f90(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) && !e.vcall(object, SLOT_22C, &args![0u32]).bool() {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(object))
            );
        }
        index = index.wrapping_add(1);
    }
}

/// Destroys `object` (scalar deleting destructor, slot 0x10) inside the process lists lock, as
/// `FlushNonPersistentActors` does for each actor it drops.
fn destroy_under_lock(e: &mut Engine, object: u32) {
    lock_enter(e, GAME_LOCK);
    if object != 0 {
        e.vcall(object, DELETING_DESTRUCTOR_SLOT, &args![1u32]);
    }
    lock_leave(e, GAME_LOCK);
}

// Typed from 00976030
/// `ProcessLists::FlushNonPersistentActors` (Xbox PDB): `mode` 0, 1 or 2. Goes through the
/// level-0 actors for which `00565450` is false. In mode 2 each one is destroyed under the lock
/// and the walk restarts at index 1. In the other modes the actor goes to a list of the near ones
/// (distance from the player, `005723b0`, at most 3000.0) or to a list of the far ones. Mode 0
/// then destroys the actors of the far list; mode 1 walks the far list (or, when it is empty, the
/// near list): for each actor whose slot 0x21c is true (and only while walking the far list), it
/// drops from the near list the actors whose models (`005715d0`) match according to `00404dc0`
/// is zero, destroying them, and finally destroys the actor itself. Both lists are cleared at
/// the end; the far list is deleted (the near one is not, as in the game).
pub fn processlists_flush_non_persistent_actors(e: &mut Engine, this: Ptr, mode: u32) {
    let near_list = new_list(e);
    let far_list = new_list(e);
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let actor = if object != 0 && is_actor(e, object) {
            object
        } else {
            0
        };
        if actor != 0
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_5450,
                crate::cell_refs::refr_animation::persistent_flag(e, crate::word_as(actor))
            )
        {
            if mode == 2 {
                destroy_under_lock(e, actor);
                index = 0;
            } else {
                let player = player(e);
                let distance = f64::from(typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_23b0,
                    crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                        e,
                        crate::word_as(actor),
                        crate::word_as(player),
                        0u8,
                        0u8
                    )
                ));
                let limit: f64 = e.global(0x0102_ed48);
                if distance.is_nan() || distance <= limit {
                    list_push_value(e, near_list, actor);
                } else {
                    list_push_value(e, far_list, actor);
                }
            }
        }
        index = index.wrapping_add(1);
    }
    if mode == 1 {
        let near_only = list_is_empty(e, far_list);
        let current = if near_only { near_list } else { far_list };
        while current != 0 && node_value(e, current) != 0 {
            let actor = node_value(e, current);
            if e.vcall(actor, 0x21c, &[]).bool() && !near_only {
                let mut inner = near_list;
                while inner != 0 && node_value(e, inner) != 0 {
                    let other = node_value(e, inner);
                    let model_actor = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_15d0,
                        crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(actor))
                    );
                    let model_other = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_15d0,
                        crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(other))
                    );
                    if e.call(0x0040_4dc0, &args![model_other, model_actor]).u32() == 0 {
                        list_remove_value(e, near_list, other);
                        list_remove_value(e, inner, other);
                        inner = near_list;
                        destroy_under_lock(e, other);
                    } else {
                        inner = node_next(e, inner);
                    }
                }
            }
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(current))
            );
            destroy_under_lock(e, actor);
        }
    } else if mode == 0 {
        while far_list != 0 && node_value(e, far_list) != 0 {
            let actor = node_value(e, far_list);
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(far_list))
            );
            destroy_under_lock(e, actor);
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(far_list))
    );
    list_delete(e, far_list);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(near_list))
    );
}

// Typed from 009764a0
/// Whether some level-0 actor other than the player (with slot 0x22c(0) false and `00440da0`
/// false), replaced by its process's saved acquire object (slot 0x52c of the process) when it has
/// one, is within the distance setting (`011d0bb4`, or `011d04b4` when `flag` is set) of the
/// player and is in combat with the player (`008bc700`) or would attack them (`008b06d0`).
pub fn fn_009764a0(e: &mut Engine, this: Ptr, flag: u8) -> bool {
    let setting = if flag != 0 {
        0x011d_04b4u32
    } else {
        0x011d_0bb4
    };
    let address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    let limit = e.mem.f32(address);
    let mut found = false;
    let mut index = 0u32;
    while !found && index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        let mut actor = if object != 0 && is_actor(e, object) {
            object
        } else {
            0
        };
        let player = player(e);
        if actor != 0
            && actor != player
            && !e.vcall(actor, SLOT_22C, &args![0u32]).bool()
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        {
            if process_of(e, actor) != 0 {
                let process = process_of(e, actor);
                if e.vcall(process, 0x52c, &[]).u32() != 0 {
                    let process = process_of(e, actor);
                    actor = e.vcall(process, 0x52c, &[]).u32();
                }
            }
            let distance = typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_23b0,
                crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                    e,
                    crate::word_as(player),
                    crate::word_as(actor),
                    0u8,
                    0u8
                )
            );
            if distance <= limit {
                e.vcall(actor, 0x344, &args![player, 0u32]);
                if typed_call!(
                    FAMILY,
                    0x008b_c700,
                    super::actor_p6b::in_combat_with_actor(
                        e,
                        crate::word_as(actor),
                        crate::word_as(player)
                    )
                ) {
                    found = true;
                } else {
                    let attack = e.with_stack(4, |e, slot| {
                        e.mem.set_u32(slot.addr(), 0);
                        typed_call!(
                            FAMILY,
                            0x008b_06d0,
                            super::actor_reactions::should_attack_actor(
                                e,
                                crate::word_as(actor),
                                crate::word_as(player),
                                false,
                                crate::word_as(slot.addr()),
                                false
                            )
                        )
                    });
                    if attack {
                        found = true;
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }
    found
}

// --- 00977540 .. 00978740: radiation, greetings, per-frame update, muzzle flashes ------------

/// The player pointer, radiated sources and the iterator over them.
const RADIATION_SOURCES: u32 = 0x011c_95c8;

// Typed from 00977540
pub fn fn_00977540(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            typed_call!(
                FAMILY,
                0x008c_30a0,
                super::actor_magic::unload_permanent_magic(e, crate::word_as(object))
            );
        }
        index = index.wrapping_add(1);
    }
    let mut index = level_start(e, this, 1);
    while index < level_end(e, this, 1) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            typed_call!(
                FAMILY,
                0x008c_30a0,
                super::actor_magic::unload_permanent_magic(e, crate::word_as(object))
            );
        }
        index = index.wrapping_add(1);
    }
    let player = player(e);
    if player != 0 {
        typed_call!(
            FAMILY,
            0x008c_30a0,
            super::actor_magic::unload_permanent_magic(e, crate::word_as(player))
        );
    }
}

// Typed from 00977770
/// Does nothing (two stack words it never reads).
pub fn fn_00977770(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) {}

// Typed from 00977c70
/// The `float` at +0x43c of a process (returned in ST0).
pub fn fn_00977c70(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr().wrapping_add(0x43c))
}

// Typed from 00977c90
/// Stores a `float` into the process field at +0x440.
pub fn fn_00977c90(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_f32(this.addr().wrapping_add(0x440), x87_quiet(value));
}

// Typed from 009777a0
/// Per-frame update of the radiation the actors receive from the radiation sources. The sources
/// come from an iterator (`009c1a50` on the object at `011c95c8`, first element `004b9ba0`,
/// advanced by `006b7f20`) whose extra data (`005d43c0`) gives a radius (`00422320`) and a
/// radiation amount (`00422450`). For every level-0 actor whose process's value at +0x43c
/// (`00977c70`) exceeds the setting `011d0db0`, the radiation it gets from the source
/// (`00648e50(radiation, radius, distance)` times the actor's `008c4330` resistance) is, when it
/// exceeds the setting `011cd874` and the process's current level (`00904430`), either turned into
/// an avoid pathing area (`009042a0`), an avoid package (`008982c0`) or a move mode request
/// (`008b39f0(0x200)`), depending on the actor and process, and stored in the process (`00977c90`);
/// the level is then pushed back to the process (slot 0x768). The player gets the same treatment,
/// and `bPlayerInRadiationArea` (+0x15c) is set when any amount was positive. When the iterator has
/// just run out, the byte at `011f12d8` is cleared and every actor's and the player's level is
/// reset (slot 0x768 with 0.0).
pub fn fn_009777a0(e: &mut Engine, this: Ptr) {
    let mut finished = false;
    let mut maximum: f32 = 0.0;
    let source: u32 = e.global(RADIATION_SOURCES);
    let iterator = typed_call!(
        FAMILY,
        0x009c_1a50,
        super::projectile::fn_009c1a50(e, crate::word_as(source))
    );
    if iterator != 0 {
        e.with_stack(12, |e, frame| {
            let cursor_slot = frame.addr();
            let skipped_slot = frame.addr().wrapping_add(4);
            let reference_slot = frame.addr().wrapping_add(8);
            let first = typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(iterator))
            );
            e.mem.set_u32(cursor_slot, first);
            if first != 0 {
                e.set_global(0x011f_12d8, 1u8);
            } else if e.global::<u8>(0x011f_12d8) != 0 {
                e.set_global(0x011f_12d8, 0u8);
                finished = true;
            }
            while e.mem.u32(cursor_slot) != 0 {
                e.mem.set_u32(skipped_slot, 0);
                e.mem.set_u32(reference_slot, 0);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_7f20,
                    crate::pathing::navmesh_info_map::map_step(
                        e,
                        crate::word_as(iterator),
                        crate::word_as(cursor_slot),
                        crate::word_as(skipped_slot),
                        crate::word_as(reference_slot)
                    )
                );
                let reference = e.mem.u32(reference_slot);
                let extra = if reference != 0 {
                    extra_list(e, reference)
                } else {
                    0
                };
                if extra == 0 {
                    continue;
                }
                let radius = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_2320,
                    crate::extra_data::followers::radius(e, crate::word_as(extra))
                );
                let inner = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_2450,
                    crate::extra_data::followers::radiation(e, crate::word_as(extra))
                );
                let mut index = 0u32;
                while index < level_end(e, this, 0) {
                    let object = object_at(e, this, index);
                    index = index.wrapping_add(1);
                    if object == 0 || !is_actor(e, object) {
                        continue;
                    }
                    let actor = object;
                    let process = process_of(e, actor);
                    let exposure =
                        typed_call!(FAMILY, 0x0097_7c70, fn_00977c70(e, Ptr::new(process)));
                    let address = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(e, 0x011d_0db0u32)
                    );
                    let exposed = f64::from(e.mem.f32(address)) < f64::from(exposure);
                    if !exposed {
                        continue;
                    }
                    let distance = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_23b0,
                        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                            e,
                            crate::word_as(actor),
                            crate::word_as(reference),
                            0u8,
                            1u8
                        )
                    );
                    let amount = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x00648e50,
                        crate::forms::forms_016::fn_00648e50(
                            e,
                            crate::word_as(inner),
                            crate::word_as(radius),
                            crate::word_as(distance)
                        )
                    );
                    let resistance = typed_call!(
                        FAMILY,
                        0x008c_4330,
                        super::actor_magic::radiation_resistance_mult(e, crate::word_as(actor))
                    );
                    let amount = stored((x87_step(f64::from(amount)) * f64::from(resistance)).value());
                    let address = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(e, 0x011c_d874u32)
                    );
                    if f64::from(e.mem.f32(address)) < f64::from(amount) {
                        let level = typed_call!(
                            FAMILY,
                            0x0090_4430,
                            super::records::get_high_process_f_highest_radiation(
                                e,
                                crate::word_as(process)
                            )
                        );
                        if level < amount {
                            if typed_call!(
                                FAMILY,
                                0x008b_cc80,
                                super::actor_p6b::should_avoid_radiation(e, crate::word_as(actor))
                            ) {
                                if !e.vcall(process, 0x258, &args![reference]).bool() {
                                    let position = e.vcall(reference, 0x1f4, &[]).u32();
                                    let (x, y, z) = (
                                        e.mem.u32(position),
                                        e.mem.u32(position.wrapping_add(4)),
                                        e.mem.u32(position.wrapping_add(8)),
                                    );
                                    let float_max: u32 = e.global(LARGEST_FLOAT);
                                    engine_core::typed_call!(crate::ai::FAMILY, 0x0090_42a0, crate::ai::high_process_updates::high_process_add_avoid_pathing_area(e, crate::word_as(process), crate::word_as(actor), crate::word_as(x), crate::word_as(y), crate::word_as(z), crate::word_as(radius), crate::word_as(float_max), crate::word_as(amount), crate::word_as(reference), crate::word_as(0u32)));
                                } else if !engine_core::abi::RetVal::into_ret(typed_call!(
                                    FAMILY,
                                    0x008b_3bb0,
                                    super::actor_pathing::is_pathing_complete(
                                        e,
                                        crate::word_as(actor)
                                    )
                                ))
                                .bool()
                                {
                                    e.call(0x008b_39f0, &args![actor, 0x200u32]);
                                } else {
                                    typed_call!(
                                        FAMILY,
                                        0x0089_82c0,
                                        super::actor_p3::actor_initiate_avoid_package(
                                            e,
                                            crate::word_as(actor),
                                            crate::word_as(reference),
                                            0.0f32
                                        )
                                    );
                                }
                            }
                            typed_call!(
                                FAMILY,
                                0x0097_7c90,
                                fn_00977c90(e, Ptr::new(process), amount)
                            );
                        }
                    }
                    let level = typed_call!(
                        FAMILY,
                        0x0090_4430,
                        super::records::get_high_process_f_highest_radiation(
                            e,
                            crate::word_as(process)
                        )
                    );
                    e.vcall(process, 0x768, &args![level]);
                }
                let player = player(e);
                let process = process_of(e, player);
                let distance = typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_23b0,
                    crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                        e,
                        crate::word_as(player),
                        crate::word_as(reference),
                        0u8,
                        1u8
                    )
                );
                let mut amount = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x00648e50,
                    crate::forms::forms_016::fn_00648e50(
                        e,
                        crate::word_as(inner),
                        crate::word_as(radius),
                        crate::word_as(distance)
                    )
                );
                if amount > 0.0 {
                    let resistance = typed_call!(
                        FAMILY,
                        0x008c_4330,
                        super::actor_magic::radiation_resistance_mult(e, crate::word_as(player))
                    );
                    amount = stored((x87_step(f64::from(amount)) * f64::from(resistance)).value());
                }
                if player != 0
                    && amount > 0.0
                    && typed_call!(
                        FAMILY,
                        0x0090_4430,
                        super::records::get_high_process_f_highest_radiation(
                            e,
                            crate::word_as(process)
                        )
                    ) < amount
                {
                    typed_call!(
                        FAMILY,
                        0x0097_7c90,
                        fn_00977c90(e, Ptr::new(process), amount)
                    );
                }
                if amount > maximum {
                    maximum = amount;
                }
                let level = typed_call!(
                    FAMILY,
                    0x0090_4430,
                    super::records::get_high_process_f_highest_radiation(
                        e,
                        crate::word_as(process)
                    )
                );
                e.vcall(process, 0x768, &args![level]);
            }
        });
    }
    e.mem
        .set_u8(this.addr().wrapping_add(0x15c), u8::from(maximum > 0.0));
    if finished {
        let mut index = 0u32;
        while index < level_end(e, this, 0) {
            let object = object_at(e, this, index);
            index = index.wrapping_add(1);
            if object == 0 || !is_actor(e, object) {
                continue;
            }
            let process = process_of(e, object);
            if process != 0 {
                e.vcall(process, 0x768, &args![0.0f32]);
            }
        }
        let player = player(e);
        let process = process_of(e, player);
        if process != 0 {
            e.vcall(process, 0x768, &args![0.0f32]);
        }
    }
}

// Typed from 00977cb0
/// Picks an actor to greet the player for the situation `kind` (1 to 12; nothing happens for 0)
/// and makes it do so. Needs the greeting timer (+0x154) to be due or `force` to be set. For kind
/// 9 the speaker is the player's slot 0x42c actor; for the other kinds the first of the actors
/// close to the player (array at +0x88, searched in widening rings of 350, 550, 750 and 950 units
/// under the lock at +0x10300) that is awake, can speak, is not talking, has a detection level
/// above zero against the player, and so on; for kinds 5 and 7 the reference `owned` must be
/// owned by that actor and the +0x158 timer is reloaded from the setting `011d000c`. Then the
/// kind picks the topic (`0061a2d0`) the speaker starts to greet with (`008bc3d0`), cancelled for
/// kinds 1 to 3 while the player is in combat (`00493bb0`) and, for kind 3, when the speaker has
/// `00566950`; the +0x154 timer is reloaded from `011d0174`.
pub fn fn_00977cb0(e: &mut Engine, this: Ptr, kind: u32, owned: u32, force: u8) {
    if kind == 0 {
        return;
    }
    let timer = e.mem.f32(this.addr().wrapping_add(0x154));
    let due = timer <= 0.0 || force != 0;
    if !due {
        return;
    }
    let player = player(e);
    let mut topic = 0u32;
    let mut speaker = 0u32;
    let mut maximum: i32 = 0x15e;
    e.with_stack(4, |e, detected| {
        e.mem.set_u8(detected.addr(), 0);
        if kind == 9 {
            topic = 8;
            speaker = e.vcall(player, 0x42c, &[]).u32();
            if speaker != 0 {
                let rejected = e.vcall(speaker, 0x214, &[]).u32() == 9
                    || !typed_call!(
                        FAMILY,
                        0x0088_4480,
                        super::actor_core_packages::can_speak(e, crate::word_as(speaker))
                    )
                    || e.vcall(speaker, SLOT_22C, &args![0u32]).bool()
                    || (typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0049_3bb0,
                        crate::ai_queries::queries::byte_at_104(e, crate::word_as(speaker))
                    ) != 0)
                    || (typed_call!(
                        FAMILY,
                        0x008a_78f0,
                        super::actor_ammo::should_skip_fall_out_behavior(
                            e,
                            crate::word_as(speaker),
                            4u32
                        )
                    ) && !(typed_call!(
                        FAMILY,
                        0x0056_6950,
                        super::movement::force_next_update(e, crate::word_as(speaker))
                    ) != 0))
                    || f64::from(maximum)
                        < f64::from(typed_call!(
                            crate::refr_3d::FAMILY,
                            0x0057_23b0,
                            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                                e,
                                crate::word_as(speaker),
                                crate::word_as(player),
                                0u8,
                                0u8
                            )
                        ));
                if rejected {
                    speaker = 0;
                } else if typed_call!(
                    FAMILY,
                    0x008a_67f0,
                    super::actor_packages::is_talking(e, crate::word_as(speaker))
                ) {
                    let process = process_of(e, speaker);
                    if e.vcall(process, 0x30c, &[]).bool() {
                        let level = typed_call!(
                            FAMILY,
                            0x008a_0d10,
                            super::actor_p3::actor_get_detection_level_against_actor(
                                e,
                                crate::word_as(speaker),
                                0u8,
                                crate::word_as(player),
                                crate::word_as(detected.addr()),
                                0u8,
                                0u8,
                                0u32,
                                engine_core::Ptr::new(0)
                            )
                        );
                        if level <= 0 {
                            speaker = 0;
                        }
                    }
                }
            }
        } else {
            lock_enter(e, this.addr().wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
            let mut i = 0i32;
            while i < e.mem.u32(this.addr().wrapping_add(0x150)) as i32 && speaker == 0 {
                let candidate = e.mem.u32(
                    this.addr()
                        .wrapping_add(ACTORS_CLOSE_TO_PLAYER)
                        .wrapping_add(4 * i as u32),
                );
                let mut eligible = true;
                let forced = candidate != 0
                    && (typed_call!(
                        FAMILY,
                        0x0056_6950,
                        super::movement::force_next_update(e, crate::word_as(candidate))
                    ) != 0);
                if candidate != 0
                    && process_of(e, candidate) != 0
                    && e.vcall(candidate, 0x214, &[]).u32() != 9
                    && typed_call!(
                        FAMILY,
                        0x0088_4480,
                        super::actor_core_packages::can_speak(e, crate::word_as(candidate))
                    )
                    && !typed_call!(
                        FAMILY,
                        0x008a_67f0,
                        super::actor_packages::is_talking(e, crate::word_as(candidate))
                    )
                {
                    let process = process_of(e, candidate);
                    if !e.vcall(process, 0x30c, &[]).bool()
                        && typed_call!(
                            FAMILY,
                            0x008a_0d10,
                            super::actor_p3::actor_get_detection_level_against_actor(
                                e,
                                crate::word_as(candidate),
                                0u8,
                                crate::word_as(player),
                                crate::word_as(detected.addr()),
                                0u8,
                                0u8,
                                0u32,
                                engine_core::Ptr::new(0)
                            )
                        ) > 0
                        && (!typed_call!(
                            FAMILY,
                            0x008a_78f0,
                            super::actor_ammo::should_skip_fall_out_behavior(
                                e,
                                crate::word_as(candidate),
                                4u32
                            )
                        ) || forced)
                        && (f64::from(typed_call!(
                            crate::refr_3d::FAMILY,
                            0x0057_23b0,
                            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                                e,
                                crate::word_as(candidate),
                                crate::word_as(player),
                                0u8,
                                0u8
                            )
                        )) < f64::from(maximum))
                        && !e.vcall(candidate, SLOT_22C, &args![0u32]).bool()
                        && !(typed_call!(
                            crate::ai_queries::FAMILY,
                            0x0049_3bb0,
                            crate::ai_queries::queries::byte_at_104(e, crate::word_as(candidate))
                        ) != 0)
                    {
                        if kind == 7 || kind == 5 {
                            let owner_timer = e.mem.f32(this.addr().wrapping_add(0x158));
                            if owned != 0
                                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x0057_85e0,
                                    crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                                        e,
                                        crate::word_as(owned),
                                        crate::word_as(candidate),
                                        crate::word_as(1u32)
                                    )
                                ))
                                .bool()
                                && (owner_timer.is_nan() || owner_timer <= 0.0)
                            {
                                let address = typed_call!(
                                    crate::game_update::FAMILY,
                                    0x0040_3e20,
                                    crate::game_update::readers::setting_float(e, 0x011d_000cu32)
                                );
                                let reload = e.mem.f32(address);
                                e.mem.set_f32(this.addr().wrapping_add(0x158), reload);
                            } else {
                                eligible = false;
                            }
                        }
                        if eligible {
                            speaker = candidate;
                        }
                    }
                }
                i += 1;
                if i >= e.mem.u32(this.addr().wrapping_add(0x150)) as i32
                    && maximum < 1000
                    && speaker == 0
                {
                    i = 0;
                    maximum += 200;
                }
            }
            lock_leave(e, this.addr().wrapping_add(ACTORS_CLOSE_TO_PLAYER_LOCK));
        }
    });
    match kind {
        1 | 2 => {
            topic = kind;
            if (typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(player))
            ) != 0)
            {
                speaker = 0;
            }
        }
        3 => {
            topic = 3;
            if (typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(player))
            ) != 0)
                || (speaker != 0
                    && (typed_call!(
                        FAMILY,
                        0x0056_6950,
                        super::movement::force_next_update(e, crate::word_as(speaker))
                    ) != 0))
            {
                speaker = 0;
            }
        }
        4..=7 => topic = kind,
        8 => topic = 10,
        10 => topic = 9,
        11 => topic = 0xd,
        12 => topic = 0xe,
        _ => {}
    }
    if speaker != 0 {
        let form = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a2d0,
            crate::forms::record_values::tes_topic_get_topic(
                e,
                crate::word_as(0u32),
                crate::word_as(topic)
            )
        ))
        .u32();
        typed_call!(
            FAMILY,
            0x008b_c3d0,
            super::actor_p6::start_greeting_player(
                e,
                crate::word_as(speaker),
                crate::word_as(form)
            )
        );
        let address = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, 0x011d_0174u32)
        );
        let reload = e.mem.f32(address);
        e.mem.set_f32(this.addr().wrapping_add(0x154), reload);
    }
}

// Typed from 009781a0
/// Lowers the greeting timer (+0x154) by 0.5 (the double at `01011598`).
pub fn fn_009781a0(e: &mut Engine, this: Ptr) {
    let step: f64 = e.global(0x0101_1598);
    let timer = e.mem.f32(this.addr().wrapping_add(0x154));
    e.mem.set_f32(
        this.addr().wrapping_add(0x154),
        stored((x87_step(f64::from(timer)) + step).value()),
    );
}

// Typed from 00978420
pub fn fn_00978420(e: &mut Engine, this: Ptr, delta: f32, _unused_0: u32) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            e.vcall(object, SLOT_ANIMATION_STEP, &args![x87_quiet(delta)]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009785d0
/// Calls slot 0x100 of the process of every actor of process level 0.
pub fn fn_009785d0(e: &mut Engine, this: Ptr) {
    let mut index = level_start(e, this, 0);
    while index < level_end(e, this, 0) {
        let object = object_at(e, this, index);
        if object != 0 && is_actor(e, object) {
            let process = process_of(e, object);
            e.vcall(process, 0x100, &[]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00978660
pub fn fn_00978660(e: &mut Engine, this: Ptr, reference: u32) {
    let list = this.addr().wrapping_add(REFERENCE_MUZZLE_FLASH_LIST);
    if list_is_empty(e, list) {
        return;
    }
    let mut node = list;
    let mut first = true;
    while node != 0 {
        let item = node_value(e, node);
        if !first {
            node = node_next(e, node);
        }
        let mut removed = false;
        if item != 0
            && typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(item))
            ) == reference
        {
            list_remove_value(e, list, item);
            typed_call!(
                FAMILY,
                0x008d_9f70,
                super::destroy::muzzle_flash_scalar_deleting_destructor(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
            removed = true;
        }
        if !removed && first {
            node = node_next(e, node);
            first = false;
        }
    }
}

// Typed from 00978740
/// Finds the muzzle flash of the reference muzzle flash list whose key words match
/// `description` (`00825c00` against `004181e0`, `009611e0` against `00476c90`) and whose
/// reference is `reference`; makes one (`operator new` of 0x20 bytes, `009bacb0`,
/// `SetTargeted(reference, true)` and a push on the list) when there is none; then starts it
/// (`009bb690`). Does nothing when either argument is null.
pub fn fn_00978740(e: &mut Engine, this: Ptr, description: u32, reference: u32) {
    if reference == 0 || description == 0 {
        return;
    }
    let list = this.addr().wrapping_add(REFERENCE_MUZZLE_FLASH_LIST);
    let mut found = 0u32;
    let mut node = list;
    while found == 0 && node != 0 && !list_is_empty(e, node) {
        let item = node_value(e, node);
        if item != 0 {
            let key_a = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(item))
            );
            let wanted_a = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(description))
            );
            if key_a == wanted_a {
                let key_b = typed_call!(
                    FAMILY,
                    0x0096_11e0,
                    super::actor_frame::word_at_18(e, crate::word_as(item))
                );
                let wanted_b = typed_call!(
                    crate::scene::FAMILY,
                    0x0047_6c90,
                    crate::scene::frame::word_at_f8(e, crate::word_as(description))
                );
                if key_b == wanted_b
                    && typed_call!(
                        crate::pathing::FAMILY,
                        0x0044_1110,
                        crate::pathing::location::world_space(e, crate::word_as(item))
                    ) == reference
                {
                    found = item;
                }
            }
        }
        node = node_next(e, node);
    }
    if found == 0 {
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x20u32)
        )
        .addr();
        found = if memory != 0 {
            typed_call!(
                FAMILY,
                0x009b_acb0,
                super::run_009ba550::muzzle_flash_construct(
                    e,
                    crate::word_as(memory),
                    crate::word_as(description),
                    crate::word_as(reference)
                )
            )
            .addr()
        } else {
            0
        };
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_4db0,
            crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(reference), 1u8)
        );
        list_push_value(e, list, found);
    }
    if found != 0 {
        typed_call!(
            FAMILY,
            0x009b_b690,
            super::actor_step::flash_fire(e, crate::word_as(found))
        );
    }
}

// --- 009789e0 .. 00978ea0: the scrap arrays and their destructors ----------------------------

const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
/// `ScrapHeap::Allocate(size, alignment)`.
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
/// Vtables of the arrays of this file.
const ANIMATION_ARRAY_VTABLE: u32 = 0x0108_c23c;
const ANIMATION_SCRAP_ARRAY_VTABLE: u32 = 0x0108_c228;
const ACTOR_SCRAP_ARRAY_VTABLE: u32 = 0x0108_c250;
const EFFECT_SCRAP_ARRAY_VTABLE: u32 = 0x0108_c264;
const EFFECT_ARRAY_VTABLE: u32 = 0x0108_c278;

// Typed from 00978990
pub fn fn_00978990(e: &mut Engine, this: Ptr) -> u32 {
    let mut count = 0u32;
    let mut node = this.addr();
    while node != 0 {
        let item = node_item(e, node);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) != 0 {
            count = count.wrapping_add(1);
        }
        node = node_next(e, node);
    }
    count
}

// Typed from 009789e0
pub fn bs_scrap_array_animation_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0097_8e70, fn_00978e70(e, this));
    e.mem.set_u32(this.addr(), ANIMATION_SCRAP_ARRAY_VTABLE);
    let manager = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP), heap);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00978a60
pub fn fn_00978a60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ANIMATION_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 00978a80
/// Destructor of `BSScrapArray<Animation *, 1024>`: installs its vtable, releases the buffer, then
/// runs the base destructor body `00978a60`.
pub fn fn_00978a80(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ANIMATION_SCRAP_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
    typed_call!(FAMILY, 0x0097_8a60, fn_00978a60(e, this));
}

// Typed from 00978ae0
pub fn fn_00978ae0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x008c_1c00,
        super::actor_p7::construct_actor_array(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), ACTOR_SCRAP_ARRAY_VTABLE);
    let manager = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP), heap);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00978b60
pub fn fn_00978b60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ACTOR_SCRAP_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
    typed_call!(
        FAMILY,
        0x008c_1cb0,
        super::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 00978bc0
pub fn fn_00978bc0(e: &mut Engine, this: Ptr) -> u32 {
    if typed_call!(
        crate::scene::FAMILY,
        0x0043_8b90,
        crate::scene::helpers::array_is_full(e, crate::word_as(this))
    ) {
        if e.mem.u32(this.addr().wrapping_add(0xc)) == 0 {
            let capacity = 4u32;
            let buffer = e.vcall(this.addr(), 4, &args![capacity]).u32();
            e.mem.set_u32(this.addr().wrapping_add(4), buffer);
            e.mem.set_u32(this.addr().wrapping_add(0xc), capacity);
        } else {
            let capacity = typed_call!(
                crate::scene::FAMILY,
                0x009a_3910,
                crate::scene::helpers::array_next_capacity(e, crate::word_as(this))
            );
            let size = e.mem.u32(this.addr().wrapping_add(8));
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_c590,
                crate::pathing::arrays::grow_dc590(
                    e,
                    crate::word_as(this),
                    crate::word_as(capacity),
                    crate::word_as(size)
                )
            );
            e.mem.set_u32(this.addr().wrapping_add(0xc), capacity);
        }
    }
    let size = e.mem.u32(this.addr().wrapping_add(8)).wrapping_add(1);
    e.mem.set_u32(this.addr().wrapping_add(8), size);
    size.wrapping_sub(1)
}

// Typed from 00978c50
pub fn fn_00978c50(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0097_8ea0, fn_00978ea0(e, this));
    e.mem.set_u32(this.addr(), EFFECT_SCRAP_ARRAY_VTABLE);
    let manager = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP), heap);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3f40,
        crate::pathing::search::init_nodes(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00978cd0
pub fn fn_00978cd0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EFFECT_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 00978cf0
pub fn fn_00978cf0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EFFECT_SCRAP_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
    typed_call!(FAMILY, 0x0097_8cd0, fn_00978cd0(e, this));
}

// Typed from 00978d50
pub fn bs_scrap_array_effect_task_data_allocate(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    let heap = e.mem.u32(this.addr().wrapping_add(SCRAP_ARRAY_HEAP));
    let alignment: u32 = e.global(SCRAP_ALIGNMENT);
    e.call(
        SCRAP_HEAP_ALLOCATE,
        &args![heap, count.wrapping_mul(12), alignment],
    )
    .u32()
}

// Typed from 00978d80
pub fn bs_simple_array_animation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8a60, fn_00978a60(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00978db0
pub fn bs_scrap_array_animation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8a80, fn_00978a80(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00978de0
pub fn bs_scrap_array_actor_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8b60, fn_00978b60(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00978e10
pub fn bs_simple_array_effect_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8cd0, fn_00978cd0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00978e40
pub fn bs_scrap_array_effect_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0097_8cf0, fn_00978cf0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00978e70
pub fn fn_00978e70(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ANIMATION_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00978ea0
pub fn fn_00978ea0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), EFFECT_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3f40,
        crate::pathing::search::init_nodes(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}
