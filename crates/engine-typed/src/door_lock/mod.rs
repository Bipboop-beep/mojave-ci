//! The door lock family (`NV_TYPED=door_lock`): what a door reference says about getting through
//! it and what an actor brings to the test, from the door lock unit (`00501d20` to
//! `00502670`, Xbox PDB names `DoorLock` and `ActorLockData`).
//!
//! A `DoorLock` is the pathfinder's copy of a door's cell, teleport cell, lock, owner, ownership
//! rank and ownership global; an `ActorLockData` is what an actor brings: its base object, its
//! inventory and whether it is alarmed. The pathing searches build and test them
//! ([`crate::pathing::search_flee`], [`crate::pathing::los`], [`crate::pathing::max_cost`],
//! [`crate::pathing::teleport_door`], [`crate::pathing::info_search`]) by address, which reaches
//! these natives.
//!
//! **Native.** The fields are read in place through the two layouts, and every call the exe makes
//! outside this unit stays a call by address (`e.call`), with the exe's arguments and order; the
//! unit's own functions are `typed_call!`s. The ownership test's `double` compare is kept as the
//! translation has it (an `f32` global value widened and compared with the exe's zero double: a NaN
//! keeps the answer).
//!
//! **Threads.** Both: the main thread tests doors as they are used, and the AI threads' path
//! searches test them while they plan. Integers and logic are exact; the one float comparison is
//! exact too (zero is exactly representable), so nothing depends on the x87's precision.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

pub mod layout;

use layout::{ActorLockData, DoorLock, RefrLock};

/// This family's bit: what each `typed_call!` of it names. Id 57: the next after the highest in
/// use (56, misc).
pub const FAMILY: FamilyId = FamilyId::new(38);

/// `NV_TYPED=door_lock`. A native conversion proved by its differential tests: on unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `door_lock:off`).
pub static DOOR_LOCK: Family = Family {
    name: "door_lock",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The player pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// A lock's `cFlags` bit 0 (`005021a0`) and `Actor::IsAlarmed` (`008a61b0`).
/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words) and the RTTI type descriptors of
/// `TESBoundObject` and `TESActorBase`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_ACTOR_BASE: u32 = 0x0118_46e8;
/// `TESActorBaseData::GetFactionRank` (`0047d680`, `RET 8`).
const GET_FACTION_RANK: u32 = 0x0047_d680;
/// The value of a `TESGlobal` (`00526ac0`) and the `double` it is compared with (`01012060`,
/// 0.0).
const ZERO: u32 = 0x0101_2060;
/// `InventoryChanges::ContainerHasObjects` (`004cffe0`, six words).
const CONTAINER_HAS_OBJECTS: u32 = 0x004c_ffe0;
/// The form `CanActorUnlockDoorLock` looks for in the inventory when the key is missing
/// (`011ca268`).
const UNLOCK_ITEM: u32 = 0x011c_a268;

/// The door's cell, teleport cell and owner fields, with the lock handled between by `lock`: the
/// parts the constructor and `SetFromDoorRef` share, in their order.
fn read_door(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    door: Ptr,
    lock: impl FnOnce(&mut Engine, Ptr<DoorLock>, Ptr),
) {
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(door))
    );
    e.set(this, DoorLock::pDoorCell, cell);
    let teleport = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(door)
        )
    );
    let teleport_cell = if teleport != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_a2b0,
            crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
                e,
                crate::word_as(teleport)
            )
        )
    } else {
        0
    };
    e.set(this, DoorLock::pTeleportDoorCell, teleport_cell);
    let door_lock = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(door))
    ))
    .ptr::<RefrLock>();
    lock(e, this, door_lock.cast());
    let owner = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(door))
    );
    e.set(this, DoorLock::pOwnershipForm, owner);
    let rank = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_79f0,
        crate::cell_refs::refr_ownership::ownership_rank(e, crate::word_as(door))
    );
    e.set(this, DoorLock::iOwnershipRank, rank);
    let global = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7960,
        crate::cell_refs::refr_ownership::ownership_global(e, crate::word_as(door))
    );
    e.set(this, DoorLock::pOwnershipGlobal, global);
}

/// A new zeroed `REFR_LOCK` (`00401000` then `00411b00`), null when the allocation fails.
fn new_lock(e: &mut Engine) -> Ptr<RefrLock> {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x14u32)
    )
    .addr();
    if memory == 0 {
        Ptr::new(0)
    } else {
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0041_1b00,
            crate::cell_refs::extra_list::lock_data_new(e, crate::word_as(memory))
        ))
        .ptr()
    }
}

/// Copies the key, the base level and the flags of `source` into the owned lock copy (in that
/// order, through `pLockData` each time).
fn copy_lock(e: &mut Engine, this: Ptr<DoorLock>, source: Ptr<RefrLock>) {
    let key = e.get(source, RefrLock::pKey);
    let copy = e.get(this, DoorLock::pLockData);
    e.set(copy, RefrLock::pKey, key);
    let level = e.get(source, RefrLock::cBaseLevel);
    let copy = e.get(this, DoorLock::pLockData);
    e.set(copy, RefrLock::cBaseLevel, level);
    let flags = e.get(source, RefrLock::cFlags);
    let copy = e.get(this, DoorLock::pLockData);
    e.set(copy, RefrLock::cFlags, flags);
}

/// The ownership-global part of [`fn_005021c0`] and [`fn_00502550`]: false when there is no global
/// or its value equals the `double` at `01012060` (a NaN keeps the answer, as the exe's flag test
/// does).
fn global_refuses(e: &mut Engine, this: Ptr<DoorLock>) -> bool {
    let global = e.get(this, DoorLock::pOwnershipGlobal);
    if global == 0 {
        return true;
    }
    let value = engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e,crate::word_as(global)); registers global).f32();
    f64::from(value) == e.global::<f64>(ZERO)
}

/// The owner when it is of form type 8 (the faction case), else 0.
fn owner_faction(e: &mut Engine, this: Ptr<DoorLock>) -> u32 {
    let owner = e.get(this, DoorLock::pOwnershipForm);
    if owner != 0
        && u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner))
        )) == 8
    {
        e.get(this, DoorLock::pOwnershipForm)
    } else {
        0
    }
}

// Typed from 00501d20
/// `DoorLock::DoorLock` (Xbox PDB): fills the lock from a door reference: its parent cell, the
/// teleport cell of its teleport data (null without data), a new copy of its lock's key, base level
/// and flags (null without a lock) and its owner, ownership rank and ownership global. Returns
/// `this`.
pub fn door_lock_door_lock(e: &mut Engine, this: Ptr<DoorLock>, door: Ptr) -> Ptr<DoorLock> {
    read_door(e, this, door, |e, this, door_lock| {
        if door_lock.is_null() {
            e.set(this, DoorLock::pLockData, Ptr::new(0));
        } else {
            let copy = new_lock(e);
            e.set(this, DoorLock::pLockData, copy);
            copy_lock(e, this, door_lock.cast());
        }
    });
    this
}

// Typed from 00501e50
/// `DoorLock::~DoorLock` (Xbox PDB): frees the lock copy (`00401030`) when there is one.
pub fn door_lock_destructor(e: &mut Engine, this: Ptr<DoorLock>) {
    let copy = e.get(this, DoorLock::pLockData);
    if !copy.is_null() {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(copy))
        );
    }
}

// Typed from 00501e80
pub fn door_lock_set_from_door_ref(e: &mut Engine, this: Ptr<DoorLock>, door: Ptr) {
    read_door(e, this, door, |e, this, door_lock| {
        if door_lock.is_null() {
            let copy = e.get(this, DoorLock::pLockData);
            if !copy.is_null() {
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(copy))
                );
                e.set(this, DoorLock::pLockData, Ptr::new(0));
            }
        } else {
            if e.get(this, DoorLock::pLockData).is_null() {
                let copy = new_lock(e);
                e.set(this, DoorLock::pLockData, copy);
            }
            copy_lock(e, this, door_lock.cast());
        }
    });
}

// Typed from 00501fd0
/// `DoorLock::CanActorIgnoreDoorLock` (Xbox PDB): whether `actor` may go through the door
/// regardless of the lock. False for no actor. True when `allow_unlocked` is set and the door has
/// no lock or a lock without `cFlags` bit 0. For an actor other than the player in an owned cell
/// that `00546ca0` accepts for it, the answer is decided there: true unless the teleport cell is
/// owned and `00546ca0` refuses the actor for it. Otherwise true when, for an actor other than the
/// player, [`fn_005021c0`] accepts it (with true); when vtable slot 0x304 and
/// `Actor::IsAlarmed` both hold; or, for the player, when slot 0x448 holds, the door leads
/// somewhere, has a lock whose base level is not 100, and the teleport cell lacks flag bit 0 or has
/// flag 0x20. The second word is never read.
pub fn door_lock_can_actor_ignore_door_lock(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    actor: u32,
    _unused_1: u32,
    allow_unlocked: bool,
) -> bool {
    if actor == 0 {
        return false;
    }
    let lock = e.get(this, DoorLock::pLockData);
    if lock.is_null() && allow_unlocked {
        return true;
    }
    if !lock.is_null()
        && !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_21a0,
            crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
        )
        && allow_unlocked
    {
        return true;
    }
    let player = e.global::<u32>(PLAYER);
    if actor != player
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
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
        ) != 0
        {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
            );
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6ca0,
                crate::cell_refs::components::tesobjectcell_test_actor_base_get_faction_rank(
                    e,
                    crate::word_as(cell),
                    crate::word_as(actor)
                )
            ) {
                let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
                return teleport_cell == 0
                    || typed_call!(crate::cell_refs::FAMILY, 0x0054_6a40, crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(teleport_cell))) == 0
                    || typed_call!(crate::cell_refs::FAMILY, 0x0054_6ca0, crate::cell_refs::components::tesobjectcell_test_actor_base_get_faction_rank(e, crate::word_as(teleport_cell), crate::word_as(actor)));
            }
        }
    }
    if actor != e.global::<u32>(PLAYER)
        && typed_call!(FAMILY, 0x0050_21c0, fn_005021c0(e, this, actor, true))
    {
        return true;
    }
    if e.vcall(actor, 0x304, &args![]).bool()
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_61b0,
            crate::ai::actor_alert::is_alarmed(e, crate::word_as(actor))
        )
    {
        return true;
    }
    if actor != e.global::<u32>(PLAYER) {
        return false;
    }
    let player = e.global::<u32>(PLAYER);
    if !e.vcall(player, 0x448, &args![]).bool() {
        return false;
    }
    let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
    if teleport_cell == 0 {
        return false;
    }
    let lock = e.get(this, DoorLock::pLockData);
    if lock.is_null() || e.get(lock, RefrLock::cBaseLevel) == 0x64 {
        return false;
    }
    let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(teleport_cell))
    ) {
        return true;
    }
    let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_2180,
        crate::forms::unplaced_a_004::flag_bit_20_at_24(e, crate::word_as(teleport_cell))
    )
}

// Typed from 005021c0
/// Whether the door's owner lets `actor` through. False without an owner or an actor. The actor's
/// base form is vtable slot 0x1A4, or `BGSSaveFormBuffer::GetForm` when that is null; when its form
/// type is 0x2A or 0x2B it is cast to `TESActorBase` (`__RTDynamicCast(form, 0, TESBoundObject,
/// TESActorBase, 0)`). The owner being that form answers true. Otherwise the answer is true unless
/// (the owner is not of form type 8 or `use_faction` is false) and the ownership global is missing
/// or zero, and unless the owner is of type 8, the cast succeeded and the actor's rank in it
/// (`TESActorBaseData::GetFactionRank` on the cast form +0x30, with whether the actor is the
/// player) is below `iOwnershipRank`.
pub fn fn_005021c0(e: &mut Engine, this: Ptr<DoorLock>, actor: u32, use_faction: bool) -> bool {
    if e.get(this, DoorLock::pOwnershipForm) == 0 || actor == 0 {
        return false;
    }
    let mut answer = true;
    let mut base = e.vcall(actor, 0x1a4, &args![]).u32();
    if base == 0 {
        base = typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, actor)
        );
    }
    let mut actor_base = 0;
    let kind = i32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    ));
    if (0x2a..=0x2b).contains(&kind) {
        actor_base = e
            .call(
                RT_DYNAMIC_CAST,
                &args![base, 0u32, TYPE_TES_BOUND_OBJECT, TYPE_TES_ACTOR_BASE, 0u32],
            )
            .u32();
    }
    if e.get(this, DoorLock::pOwnershipForm) == base {
        return answer;
    }
    let faction = owner_faction(e, this);
    if (faction == 0 || !use_faction) && global_refuses(e, this) {
        answer = false;
    }
    if faction != 0 && actor_base != 0 {
        let is_player = actor == e.global::<u32>(PLAYER);
        let rank = e
            .call(
                GET_FACTION_RANK,
                &args![actor_base + 0x30, faction, is_player as u32],
            )
            .i32();
        if rank < e.get(this, DoorLock::iOwnershipRank) {
            answer = false;
        }
    }
    answer
}

// Typed from 00502310
/// Whether the actor described by `data` may go through regardless of the lock. False without
/// data. True when the door has no lock, or (with `allow_keyless`) its lock has no key. When the
/// door's cell is owned by the actor's base (`00546ee0`), true unless the teleport cell is owned
/// and `00546ee0` refuses the base for it. Otherwise true when [`fn_00502550`] accepts (with
/// true), or the base is of form type 0x2A, its class (`00502430`) is a guard (`005f6e60`) and
/// `bIsAlarmed` is set.
pub fn fn_00502310(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    data: Ptr<ActorLockData>,
    allow_keyless: bool,
) -> bool {
    if data.is_null() {
        return false;
    }
    let lock = e.get(this, DoorLock::pLockData);
    if lock.is_null() {
        return true;
    }
    if e.get(lock, RefrLock::pKey) == 0 && allow_keyless {
        return true;
    }
    let door_cell = e.get(this, DoorLock::pDoorCell);
    if door_cell != 0 {
        let base = e.get(data, ActorLockData::pActorBase);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6ee0,
            crate::cell_refs::components::tesobjectcell_test_actor_base_get_faction_rank_3(
                e,
                crate::word_as(door_cell),
                crate::word_as(base)
            )
        ) {
            let teleport_cell = e.get(this, DoorLock::pTeleportDoorCell);
            return teleport_cell == 0
                || typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_6a40,
                    crate::cell_refs::components::tes_object_cell_get_owner(
                        e,
                        crate::word_as(teleport_cell)
                    )
                ) == 0
                || {
                    let base = e.get(data, ActorLockData::pActorBase);
                    typed_call!(crate::cell_refs::FAMILY, 0x0054_6ee0, crate::cell_refs::components::tesobjectcell_test_actor_base_get_faction_rank_3(e, crate::word_as(teleport_cell), crate::word_as(base)))
                };
        }
    }
    if typed_call!(FAMILY, 0x0050_2550, fn_00502550(e, this, data, true)) {
        return true;
    }
    let base = e.get(data, ActorLockData::pActorBase);
    if base == 0
        || u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )) != 0x2a
    {
        return false;
    }
    let base = e.get(data, ActorLockData::pActorBase);
    let class = if base != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0050_2430,
            crate::ai::actor_step::fire_node(e, crate::word_as(base))
        )
    } else {
        0
    };
    class != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x005f_6e60,
            crate::forms::records::tes_class_is_guard(e, crate::word_as(class))
        )
        && e.get(data, ActorLockData::bIsAlarmed) != 0
}

// Typed from 00502450
/// `DoorLock::CanActorUnlockDoorLock` (Xbox PDB): clears `*used_item`; false without data. True
/// when [`fn_00502310`] lets the actor through (keyless not allowed) or the lock lacks `cFlags`
/// bit 0. True when the lock has a key, the actor an inventory and the inventory holds the key
/// (`InventoryChanges::ContainerHasObjects` with the key, 0, 1, the address of a stack word
/// starting 0, 0, 0). Otherwise, when the lock level (`REFR_LOCK::GetLockLevel` with
/// `level_argument`) is not 5 and the inventory holds the form at `011ca268` (same call), true
/// with `*used_item` set to 1.
pub fn door_lock_can_actor_unlock_door_lock(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    data: Ptr<ActorLockData>,
    level_argument: u32,
    used_item: Ptr,
) -> bool {
    e.mem.set_u8(used_item.addr(), 0);
    if data.is_null() {
        return false;
    }
    if typed_call!(FAMILY, 0x0050_2310, fn_00502310(e, this, data, false)) {
        return true;
    }
    let lock = e.get(this, DoorLock::pLockData);
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_21a0,
        crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
    ) {
        return true;
    }
    e.with_stack(4, |e, count| {
        let lock = e.get(this, DoorLock::pLockData);
        let key = e.get(lock, RefrLock::pKey);
        if key != 0 && e.get(data, ActorLockData::pInventory) != 0 {
            let inventory = e.get(data, ActorLockData::pInventory);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_ffe0,
                crate::forms::inventorychanges::inventory_changes_container_has_objects(
                    e,
                    crate::word_as(inventory),
                    crate::word_as(key),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(count.addr()),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            ) {
                return true;
            }
        }
        let lock = e.get(this, DoorLock::pLockData);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0043_09e0,
            crate::extra_data::objects::lock_level(
                e,
                crate::word_as(lock),
                crate::word_as(level_argument)
            )
        ) == 5
            || e.get(data, ActorLockData::pInventory) == 0
        {
            return false;
        }
        let item = e.global::<u32>(UNLOCK_ITEM);
        let inventory = e.get(data, ActorLockData::pInventory);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_ffe0,
            crate::forms::inventorychanges::inventory_changes_container_has_objects(
                e,
                crate::word_as(inventory),
                crate::word_as(item),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(count.addr()),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ) {
            e.mem.set_u8(used_item.addr(), 1);
            return true;
        }
        false
    })
}

// Typed from 00502550
/// The owner check of [`fn_00502310`], on an `ActorLockData`: false without an owner or data;
/// true when the owner is the actor's base. Otherwise true unless (the owner is not of form type 8
/// or `use_faction` is false) and the ownership global is missing or zero, and unless the owner is
/// of type 8, the data has a base and the base's rank in it (`TESActorBaseData::GetFactionRank` on
/// base +0x30, with 0) is below `iOwnershipRank`.
pub fn fn_00502550(
    e: &mut Engine,
    this: Ptr<DoorLock>,
    data: Ptr<ActorLockData>,
    use_faction: bool,
) -> bool {
    if e.get(this, DoorLock::pOwnershipForm) == 0 || data.is_null() {
        return false;
    }
    let mut answer = true;
    if e.get(this, DoorLock::pOwnershipForm) == e.get(data, ActorLockData::pActorBase) {
        return answer;
    }
    let faction = owner_faction(e, this);
    if (faction == 0 || !use_faction) && global_refuses(e, this) {
        answer = false;
    }
    let base = e.get(data, ActorLockData::pActorBase);
    if faction != 0 && base != 0 {
        let rank = e
            .call(GET_FACTION_RANK, &args![base + 0x30, faction, 0u32])
            .i32();
        if rank < e.get(this, DoorLock::iOwnershipRank) {
            answer = false;
        }
    }
    answer
}

// Typed from 00502630
pub fn fn_00502630(
    e: &mut Engine,
    this: Ptr<ActorLockData>,
    source: Ptr<ActorLockData>,
) -> Ptr<ActorLockData> {
    let base = e.get(source, ActorLockData::pActorBase);
    e.set(this, ActorLockData::pActorBase, base);
    let inventory = e.get(source, ActorLockData::pInventory);
    e.set(this, ActorLockData::pInventory, inventory);
    let alarmed = e.get(source, ActorLockData::bIsAlarmed);
    e.set(this, ActorLockData::bIsAlarmed, alarmed);
    this
}

// Typed from 00502670
/// `ActorLockData::ActorLockData` (Xbox PDB): from an actor, its base object (`004181e0`), the
/// container changes of its extra data list (`005d43c0`, then `ExtraDataList::GetContainerChanges`
/// at `00418520`) and `Actor::IsAlarmed`. Returns `this`.
pub fn actor_lock_data_actor_lock_data(
    e: &mut Engine,
    this: Ptr<ActorLockData>,
    actor: u32,
) -> Ptr<ActorLockData> {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    e.set(this, ActorLockData::pActorBase, base);
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let inventory = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(extra))
    );
    e.set(this, ActorLockData::pInventory, inventory);
    let alarmed = u8::from(typed_call!(
        crate::ai::FAMILY,
        0x008a_61b0,
        crate::ai::actor_alert::is_alarmed(e, crate::word_as(actor))
    ));
    e.set(this, ActorLockData::bIsAlarmed, alarmed);
    this
}

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_1d20, door_lock_door_lock(Ptr<DoorLock>, Ptr) -> Ptr<DoorLock>),
        entry!(0x0050_1e50, door_lock_destructor(Ptr<DoorLock>)),
        entry!(0x0050_1e80, door_lock_set_from_door_ref(Ptr<DoorLock>, Ptr)),
        entry!(0x0050_1fd0, door_lock_can_actor_ignore_door_lock(Ptr<DoorLock>, u32, u32, bool) -> bool),
        entry!(0x0050_21c0, fn_005021c0(Ptr<DoorLock>, u32, bool) -> bool),
        entry!(0x0050_2310, fn_00502310(Ptr<DoorLock>, Ptr<ActorLockData>, bool) -> bool),
        entry!(0x0050_2450, door_lock_can_actor_unlock_door_lock(Ptr<DoorLock>, Ptr<ActorLockData>, u32, Ptr) -> bool),
        entry!(0x0050_2550, fn_00502550(Ptr<DoorLock>, Ptr<ActorLockData>, bool) -> bool),
        entry!(0x0050_2630, fn_00502630(Ptr<ActorLockData>, Ptr<ActorLockData>) -> Ptr<ActorLockData>),
        entry!(0x0050_2670, actor_lock_data_actor_lock_data(Ptr<ActorLockData>, u32) -> Ptr<ActorLockData>),
    ]
}
