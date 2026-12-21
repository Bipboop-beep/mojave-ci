//! The frame's script pass and the walks that reach every running object script: see the family's
//! documentation ([`super`]) for what is done in place and what stays by address.

use super::tes_helpers::{current_interior, setting_word};
use super::{
    form_type, node_is_end, node_item, node_next, ref_3d, CELL_LOADED_DATA, CELL_REFERENCES,
    FAMILY, REFERENCE_EXTRA_LIST,
};
use crate::{ai_queries, cell_refs, dispatch, extra_data, process, scripts};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The three flag bytes the frame's pass clears first, and the `TES` object it runs the pass on.
const FRAME_FLAGS: [u32; 3] = [0x0126_82f8, 0x011d_f678, 0x011d_ea2a];
const TES_OBJECT: u32 = 0x011d_ea10;
/// The pass (`thiscall(tes)`): overridable, so the frame calls it by address.
const RUN_SCRIPTS_PASS: u32 = 0x0045_5490;
/// The fifteen words of the condition functions' caches (the reference / form pairs and their
/// float results), `011caae8` to `011cab20`.
const CONDITION_CACHE: u32 = 0x011c_aae8;
const CONDITION_CACHE_WORDS: u32 = 15;
/// A quest's script component (+0x18: the script is its second word) and its locals (+0x5c).
const QUEST_SCRIPTABLE: u32 = 0x18;
const QUEST_LOCALS: u32 = 0x5c;
/// `Script::Run` (`thiscall(script, reference, locals, container, unused)`): overridable.
const SCRIPT_RUN: u32 = 0x005a_c1e0;
/// The loaded data's reference list (+0x4c) and child-activate list (+0x54).
const LOADED_REFERENCES: u32 = 0x4c;
const LOADED_CHILD_ACTIVATES: u32 = 0x54;
/// `Interface::IsInMenuMode`.
const INTERFACE_IS_IN_MENU_MODE: u32 = 0x0070_2360;
/// A form's flags (+8): deleted (0x20, `00440d80`) and 0x800 (`00440da0`); a reference's base form
/// (+0x20, `007af430`); an inventory entry's form (+8, `0044ddc0`); a process's level (+0x28,
/// `0045cd60`).
const FORM_FLAGS: u32 = 8;
const FORM_FLAG_DELETED: u32 = 0x20;
const FORM_FLAG_800: u32 = 0x800;
const REFERENCE_BASE: u32 = 0x20;
const ENTRY_FORM: u32 = 8;
const PROCESS_LEVEL: u32 = 0x28;
/// The reference's process (+0x68) and the base form types this run treats as actors (`TESNPC`
/// 0x2a, `TESCreature` 0x2b) and as a container (`TESObjectCONT` 0x1b).
const REFERENCE_PROCESS: u32 = 0x68;
const FORM_TYPE_CONTAINER: u32 = 0x1b;
const FORM_TYPE_NPC: u32 = 0x2a;
const FORM_TYPE_CREATURE: u32 = 0x2b;
/// A reference's slots: its locals' changed mark (0x48), its actor-like test (0xfc), the "say to"
/// call (0x140) and its changed mark (0x4c).
const SLOT_LOCALS_CHANGED: u32 = 0x48;
const SLOT_ACTOR_LIKE: u32 = 0xfc;
const SLOT_SAY_TO: u32 = 0x140;
const SLOT_MARK_CHANGED: u32 = 0x4c;
/// What the locals' changed mark and the activating changed mark are told.
const LOCALS_CHANGED_FLAG: u32 = 0x8000_0000;
const ACTIVATING_CHANGED_FLAG: u32 = 0x0400_0000;
/// The frame timer whose float at +0xc is the frame time (`0084d030`, the scripts family's).
const FRAME_TIMER: u32 = 0x011f_6394;
/// `TESObjectREFR::Activate` (`thiscall(reference, activator, item, count, flag)`).
const ACTIVATE: u32 = 0x0057_3170;
/// The inventory's run: its lock, the scratch reference, the memory context's entry
/// (`thiscall(scope, context 0x15, 1, the inventory unit's source name, line 0x264b)`) and exit,
/// the scratch reference's cell, owner word, extra list and form setters, and the script object's
/// test.
const INVENTORY_LOCK: u32 = 0x011c_64e0;
const SCRATCH_REFERENCE: u32 = 0x011c_6444;
const SCOPE_BEGIN: u32 = 0x0040_4eb0;
const SCOPE_END: u32 = 0x0040_4ee0;
const CONTEXT_SCRIPT: u32 = 0x15;
const INVENTORY_SOURCE: u32 = 0x0102_0778;
const LINE_RUN_SCRIPTS: u32 = 0x264b;
/// The inventory's dirty count byte (+0x10) and the script form type.
const INVENTORY_COUNT_DIRTY: u32 = 0x10;
const FORM_TYPE_SCRIPT: u32 = 0x11;
/// The process lists' actor array (+4) and its level 0.
const PROCESS_ARRAY: u32 = 4;

/// The pass's lock taken and given back (`0040fbf0`, `0040fba0`, the dispatch family's).
#[inline]
pub(super) fn lock(e: &mut Engine, lock: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, Ptr::new(lock), 0)
    );
}

#[inline]
pub(super) fn unlock(e: &mut Engine, lock: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, Ptr::new(lock))
    );
}

// Typed from 0086f670
/// The frame's start of the script pass: clears three flag bytes, the condition functions' caches
/// ([`clear_condition_caches`]), then runs the pass (`00455490`, by address: overridable) on the
/// `TES` object.
pub fn frame_scripts(e: &mut Engine, _this: u32) {
    for flag in FRAME_FLAGS {
        e.set_global(flag, 0u8);
    }
    typed_call!(FAMILY, 0x005a_38e0, clear_condition_caches(e));
    let tes: u32 = e.global(TES_OBJECT);
    e.call(RUN_SCRIPTS_PASS, &args![tes]);
}

// Typed from 005a38e0
/// Clears the fifteen words of the condition functions' caches.
pub fn clear_condition_caches(e: &mut Engine) {
    for i in 0..CONDITION_CACHE_WORDS {
        e.mem.set_u32(CONDITION_CACHE + 4 * i, 0);
    }
}

// Typed from 0060d4d0
/// A quest's script run: with a script (its script component's second word), `Script::Run` with no
/// reference and the quest's locals.
pub fn quest_run_script(e: &mut Engine, this: u32) {
    let component = this.wrapping_add(QUEST_SCRIPTABLE);
    let script = e.mem.u32(component.wrapping_add(4));
    if script == 0 {
        return;
    }
    let locals = e.mem.u32(this.wrapping_add(QUEST_LOCALS));
    e.call(SCRIPT_RUN, &args![script, 0u32, locals, 0u32, 0u32]);
}

// Typed from 0054c740
/// `TESObjectCELL::RunScripts` (`thiscall(cell, all, unused)`, `ret 8`): under the cell's lock, the
/// references of the loaded data's list (+0x4c) or, with no loaded data and `all` set, of the
/// cell's list run their scripts ([`reference_run_script`]). Without `all` only references with a
/// 3D (`TESObjectREFR::Get3D`, called directly) or form flag 0x800 run, and the walk stops at the
/// first whose script ran (answer 1). If nothing ran, there is loaded data and no menu is open, the
/// loaded data's child-activate list (+0x54) drops every reference whose update
/// ([`update_child_activates`]) says nothing is pending.
pub fn cell_run_scripts(e: &mut Engine, this: u32, all: u8, _unused: u32) -> u8 {
    let mut ran = 0u8;
    typed_call!(FAMILY, 0x0054_1ac0, super::cells::cell_lock_enter(e, this));
    let loaded = e.mem.u32(this.wrapping_add(CELL_LOADED_DATA));
    let mut cursor = if loaded != 0 {
        loaded.wrapping_add(LOADED_REFERENCES)
    } else if all != 0 {
        this.wrapping_add(CELL_REFERENCES)
    } else {
        0
    };
    while cursor != 0 {
        let item = node_item(e, cursor);
        cursor = node_next(e, cursor);
        if item == 0 {
            continue;
        }
        // The exe calls `TESObjectREFR::Get3D` (`0043fcd0`) directly here, not through the
        // reference's slot 0x1d0: a class that overrides the slot (the player's) does not decide.
        if all == 0
            && typed_call!(
                dispatch::FAMILY,
                0x0043_fcd0,
                dispatch::scene::reference_3d(e, Ptr::new(item))
            )
            .addr()
                == 0
            && e.mem.u32(item.wrapping_add(FORM_FLAGS)) & FORM_FLAG_800 == 0
        {
            continue;
        }
        if typed_call!(FAMILY, 0x0056_5870, reference_run_script(e, item)) && all == 0 {
            ran = 1;
            break;
        }
    }
    let loaded = e.mem.u32(this.wrapping_add(CELL_LOADED_DATA));
    if loaded != 0 && ran == 0 && !e.call(INTERFACE_IS_IN_MENU_MODE, &args![]).bool() {
        let mut node = loaded.wrapping_add(LOADED_CHILD_ACTIVATES);
        let mut previous = 0u32;
        while node != 0 && !node_is_end(e, node) {
            let item = node_item(e, node);
            if typed_call!(FAMILY, 0x0056_a380, update_child_activates(e, item)) {
                previous = node;
                node = node_next(e, node);
            } else if previous == 0 {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            } else {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), item);
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(previous),
                            crate::word_as(slot)
                        )
                    );
                });
                node = node_next(e, previous);
            }
        }
    }
    typed_call!(FAMILY, 0x0054_1ae0, super::cells::cell_lock_leave(e, this));
    ran
}

// Typed from 00565870
/// `TESObjectREFR::RunScript`: runs the reference's scripts and answers whether any ran. Nothing for
/// a deleted reference (form flag 0x20) or one with no base form. An actor (base type 0x2a or 0x2b)
/// with a process whose type is 0 and whose 3D is missing is skipped (false). A container or actor
/// with a container runs its inventory changes' scripts ([`inventory_run_scripts`]). Then its own
/// script, with its locals, through `Script::Run`; when that did not run and there are locals, its
/// slot 0x48 is told `0x80000000`. A "say to" extra on a reference whose slot 0xfc answers false
/// calls its slot 0x140.
pub fn reference_run_script(e: &mut Engine, this: u32) -> bool {
    if e.mem.u32(this.wrapping_add(FORM_FLAGS)) & FORM_FLAG_DELETED != 0 {
        return false;
    }
    let base = e.mem.u32(this.wrapping_add(REFERENCE_BASE));
    if base == 0 {
        return false;
    }
    let kind = form_type(e, base);
    let actor_like = kind == FORM_TYPE_NPC || kind == FORM_TYPE_CREATURE;
    if actor_like && skips_its_script(e, this) {
        return false;
    }
    let mut ran = false;
    if (kind == FORM_TYPE_CONTAINER || actor_like)
        && typed_call!(
            cell_refs::FAMILY,
            0x0055_d310,
            cell_refs::script::has_container(e, this)
        ) != 0
    {
        let changes = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        );
        if changes != 0 && typed_call!(FAMILY, 0x004d_2480, inventory_run_scripts(e, changes, this))
        {
            ran = true;
        }
    }
    let list = this.wrapping_add(REFERENCE_EXTRA_LIST);
    let script = typed_call!(
        extra_data::FAMILY,
        0x0041_8800,
        extra_data::access::script(e, list)
    );
    if script != 0 {
        let locals = typed_call!(
            extra_data::FAMILY,
            0x0041_8830,
            extra_data::access::script_locals(e, list)
        );
        if e.call(SCRIPT_RUN, &args![script, this, locals, 0u32, 0u32])
            .bool()
        {
            ran = true;
        } else if locals != 0 {
            e.vcall(this, SLOT_LOCALS_CHANGED, &args![LOCALS_CHANGED_FLAG]);
        }
        let say_to = typed_call!(
            extra_data::FAMILY,
            0x0042_ede0,
            extra_data::more_setters::say_to_extra(e, list)
        );
        if say_to != 0 && !e.vcall(this, SLOT_ACTOR_LIKE, &args![]).bool() {
            e.vcall(this, SLOT_SAY_TO, &args![]);
        }
    }
    ran
}

/// The actor's skip test of [`reference_run_script`]: a process (+0x68) whose type is 0
/// (`MobileObject::GetCurrentProcessType`, `00931850`: the process's level, `0045cd60`) and no 3D.
#[inline]
fn skips_its_script(e: &mut Engine, this: u32) -> bool {
    let process = e.mem.u32(this.wrapping_add(REFERENCE_PROCESS));
    process != 0 && e.mem.u32(process.wrapping_add(PROCESS_LEVEL)) == 0 && ref_3d(e, this) == 0
}

// Typed from 004d2480
/// `InventoryChanges::RunScripts` (`thiscall(changes, owner)`): runs the script of every extra data
/// list of the changes on the scratch reference, set up with the list, the entry's form and the
/// owner's cell; answers whether any run said so. The dirty count byte is cleared first and, when a
/// script sets it again, the walk of that entry's lists stops and the walk of the entries starts
/// over after the head (the game's behaviour). Nothing without an owner or an owner's cell.
pub fn inventory_run_scripts(e: &mut Engine, this: u32, owner: u32) -> bool {
    e.mem.set_u8(this.wrapping_add(INVENTORY_COUNT_DIRTY), 0);
    if owner == 0 {
        return false;
    }
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, owner)
    );
    if cell == 0 {
        return false;
    }
    lock(e, INVENTORY_LOCK);
    let mut node = e.mem.u32(this);
    let mut ran = false;
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_BEGIN,
            &args![
                guard,
                CONTEXT_SCRIPT,
                1u32,
                INVENTORY_SOURCE,
                LINE_RUN_SCRIPTS
            ],
        );
        let scratch: u32 = e.global(SCRATCH_REFERENCE);
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_ce80,
            crate::task_queue::interface::fn_0087ce80(
                e,
                crate::word_as(scratch),
                crate::word_as(cell)
            )
        );
        let stored = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, Ptr::new(owner))
        )
        .addr();
        let scratch: u32 = e.global(SCRATCH_REFERENCE);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_eea0,
            crate::cell_refs::reference_lifecycle::bgsautowater_initialize_offset(
                e,
                crate::word_as(scratch),
                crate::word_as(stored)
            )
        );
        while node != 0 {
            let entry = node_item(e, node);
            if entry == 0 {
                break;
            }
            let mut inner = e.mem.u32(entry);
            while inner != 0 {
                let extra = node_item(e, inner);
                if extra == 0 {
                    break;
                }
                if run_entry_script(e, this, entry, extra, owner, &mut ran) {
                    break;
                }
                inner = node_next(e, inner);
            }
            if e.mem.u8(this.wrapping_add(INVENTORY_COUNT_DIRTY)) != 0 {
                node = e.mem.u32(this);
                e.mem.set_u8(this.wrapping_add(INVENTORY_COUNT_DIRTY), 0);
            }
            node = node_next(e, node);
        }
        let scratch: u32 = e.global(SCRATCH_REFERENCE);
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_ce80,
            crate::task_queue::interface::fn_0087ce80(e, crate::word_as(scratch), 0u32)
        );
        let scratch: u32 = e.global(SCRATCH_REFERENCE);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5690,
            crate::cell_refs::operations::tes_object_refr_set_object_reference(
                e,
                crate::word_as(scratch),
                0u32
            )
        );
        e.call(SCOPE_END, &args![guard]);
    });
    unlock(e, INVENTORY_LOCK);
    ran
}

/// One extra data list of an inventory entry in [`inventory_run_scripts`]: with a script object
/// whose form is a script, the scratch reference takes the list and the entry's form, the script
/// runs with the list's locals and the owner, and the list's events and copyable extra data are
/// cleared after. Answers whether the walk of the entry's lists stops (the dirty count byte was set).
fn run_entry_script(
    e: &mut Engine,
    this: u32,
    entry: u32,
    extra: u32,
    owner: u32,
    ran: &mut bool,
) -> bool {
    let script = typed_call!(
        extra_data::FAMILY,
        0x0041_8800,
        extra_data::access::script(e, extra)
    );
    if script == 0
        || !typed_call!(
            crate::dispatch::FAMILY,
            0x0040_13e0,
            crate::dispatch::form_words::flag_8(e, Ptr::new(script))
        )
    {
        return false;
    }
    if form_type(e, script) == FORM_TYPE_SCRIPT {
        let scratch: u32 = e.global(SCRATCH_REFERENCE);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8bb0,
            crate::cell_refs::reference_streams::tes_object_refr_set_extra(
                e,
                crate::word_as(scratch),
                crate::word_as(extra)
            )
        );
        let form = e.mem.u32(entry.wrapping_add(ENTRY_FORM));
        let scratch: u32 = e.global(SCRATCH_REFERENCE);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5690,
            crate::cell_refs::operations::tes_object_refr_set_object_reference(
                e,
                crate::word_as(scratch),
                crate::word_as(form)
            )
        );
        let locals = typed_call!(
            extra_data::FAMILY,
            0x0041_8830,
            extra_data::access::script_locals(e, extra)
        );
        let scratch: u32 = e.global(SCRATCH_REFERENCE);
        if e.call(SCRIPT_RUN, &args![script, scratch, locals, owner, 0u32])
            .u8()
            != 0
        {
            *ran = true;
        }
        let list = e
            .global::<u32>(SCRATCH_REFERENCE)
            .wrapping_add(REFERENCE_EXTRA_LIST);
        typed_call!(
            extra_data::FAMILY,
            0x0041_9f80,
            extra_data::access::set_script_locals(e, list, 0)
        );
        let list = e
            .global::<u32>(SCRATCH_REFERENCE)
            .wrapping_add(REFERENCE_EXTRA_LIST);
        typed_call!(
            extra_data::FAMILY,
            0x0041_1fd0,
            extra_data::copy::remove_all_copyable_extra(e, list, true)
        );
    }
    e.mem.u8(this.wrapping_add(INVENTORY_COUNT_DIRTY)) != 0
}

// Typed from 0056a380
/// `TESObjectREFR::UpdateChildActivates`: advances the activate children's timer by the frame time.
/// Each child record whose time (+4) is after the old timer is activated
/// (`Activate(child, this, 0, 0, 1)`) when it is not after the new timer, else stays pending. When
/// nothing is pending the reference is told (its slot 0x4c, `0x4000000`) and the timer starts over
/// from 0.0; the timer is stored. Answers whether children are still pending.
pub fn update_child_activates(e: &mut Engine, this: u32) -> bool {
    let mut pending = false;
    #[allow(clippy::cast_possible_truncation)] // The frame time as the float the exe reads.
    let frame_time = typed_call!(
        scripts::FAMILY,
        0x0084_d030,
        scripts::run::float_at_c(e, Ptr::new(FRAME_TIMER))
    ) as f32;
    let list = this.wrapping_add(REFERENCE_EXTRA_LIST);
    let mut node = typed_call!(
        extra_data::FAMILY,
        0x0041_eda0,
        extra_data::links::activate_children(e, list)
    );
    let timer = typed_call!(
        extra_data::FAMILY,
        0x0041_f020,
        extra_data::links::activate_children_timer(e, list)
    );
    #[allow(clippy::cast_possible_truncation)] // The sum stored as a float, as the exe stores it.
    let mut new_timer = (f64::from(timer) + f64::from(frame_time)) as f32;
    while node != 0 && !node_is_end(e, node) {
        let record = node_item(e, node);
        let due = e.mem.f32(record.wrapping_add(4));
        if timer < due {
            if new_timer >= due {
                let child = e.mem.u32(record);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3170,
                    crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                        e,
                        crate::word_as(child),
                        crate::word_as(this),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
            } else {
                pending = true;
            }
        }
        node = node_next(e, node);
    }
    if !pending {
        e.vcall(this, SLOT_MARK_CHANGED, &args![ACTIVATING_CHANGED_FLAG]);
        new_timer = 0.0;
    }
    typed_call!(
        extra_data::FAMILY,
        0x0041_eff0,
        extra_data::links::set_activate_children_timer(e, list, new_timer)
    );
    pending
}

// Typed from 00978550
/// `ProcessLists::RunActorScripts`: every actor of process level 0 runs its script
/// ([`reference_run_script`]); the level's end is read at each step.
pub fn run_actor_scripts(e: &mut Engine, this: u32) {
    let array = Ptr::new(this.wrapping_add(PROCESS_ARRAY));
    let mut index = typed_call!(
        process::FAMILY,
        0x005d_e0f0,
        process::array::level_head(e, array, 0)
    );
    while index
        < typed_call!(
            process::FAMILY,
            0x005b_e5c0,
            process::array::level_tail(e, array, 0)
        )
    {
        let object = typed_call!(
            dispatch::FAMILY,
            0x0096_8670,
            dispatch::refs::array_item(e, array, index)
        );
        if object != 0 && cell_refs::is_actor(e, object) {
            typed_call!(FAMILY, 0x0056_5870, reference_run_script(e, object));
        }
        index = index.wrapping_add(1);
    }
}

const PASS_RUNNING: u32 = 0x011c_3ed1;
const PASS_LOCK: u32 = 0x011f_11a0;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const QUESTS: u32 = 0x118;
const RUNNING: u8 = 1;
const PLAYER: u32 = 0x011d_ea3c;

// Typed from 00455600
pub fn quest_list(_e: &mut Engine, handler: u32) -> u32 {
    handler.wrapping_add(QUESTS)
}

// Typed from 00455620
pub fn quest_running(e: &mut Engine, quest: u32) -> bool {
    let flags = typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, Ptr::new(quest))
    );
    e.mem.u8(flags) & RUNNING != 0
}

fn run_quests(e: &mut Engine) {
    let handler = e.global::<u32>(DATA_HANDLER);
    let mut node = typed_call!(FAMILY, 0x0045_5600, quest_list(e, handler));
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let quest = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if quest != 0 && typed_call!(FAMILY, 0x0045_5620, quest_running(e, quest)) {
            typed_call!(FAMILY, 0x0060_d4d0, quest_run_script(e, quest));
        }
    }
}

fn run_loaded_scripts(e: &mut Engine, tes: u32) {
    if current_interior(e, tes) != 0 {
        let cell = current_interior(e, tes);
        typed_call!(FAMILY, 0x0054_c740, cell_run_scripts(e, cell, 0, 0));
        return;
    }
    let mut x = 0;
    while x < setting_word(e, super::GRIDS_TO_LOAD) {
        let mut y = 0;
        while y < setting_word(e, super::GRIDS_TO_LOAD) {
            let grid = e.mem.u32(tes.wrapping_add(super::TES_GRID));
            let slot = super::grid_slot(e, grid, x, y);
            let cell = e.mem.u32(slot);
            if cell != 0
                && typed_call!(FAMILY, 0x0045_0ff0, super::cells::cell_is_loaded(e, cell))
                && typed_call!(FAMILY, 0x0054_c740, cell_run_scripts(e, cell, 0, 0)) != 0
            {
                return;
            }
            y += 1;
        }
        x += 1;
    }
}

// Typed from 00455490
pub fn run_scripts_pass(e: &mut Engine, tes: u32) {
    if e.global::<u8>(PASS_RUNNING) != 0
        || !(typed_call!(
            crate::scripts::FAMILY,
            0x005a_c740,
            crate::scripts::tesscript::script_get_process_scripts(e)
        ) != 0)
    {
        return;
    }
    e.set_global(PASS_RUNNING, 1u8);
    lock(e, PASS_LOCK);
    run_quests(e);
    run_loaded_scripts(e, tes);
    let player = e.global::<u32>(PLAYER);
    typed_call!(FAMILY, 0x0056_5870, reference_run_script(e, player));
    unlock(e, PASS_LOCK);
    e.set_global(PASS_RUNNING, 0u8);
}
