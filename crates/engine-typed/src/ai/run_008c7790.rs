//! `fallout/ai/run_008c7790` (the Xbox PDB's source unit): the destructors of the two companion classes and of their shared base, the event table's reset, stop, signal, wait and stage word, the thread-gate test, and the three fixed step sequences that drive the worker threads (with the JIP H12 seam of the animated lights step). Runs on main and on the AI threads like the rest of the family; the sequences pass floats along (a zero, and the one `00453850` reads) and compute none.

use super::FAMILY;
use engine_core::extend::jip_patches;
use engine_core::{args, typed_call, Engine};

/// The global that holds the object `0044edb0` is called on (its `+0x10` is the current
/// procedure index).
const PROCESS_REFERENCE: u32 = 0x011d_ea0c;

/// Import slot of `ResetEvent` (named by Ghidra): handle.
const RESET_EVENT: u32 = 0x00fd_f1cc;
/// Import slot of `SetEvent` (named by Ghidra): handle.
const SET_EVENT: u32 = 0x00fd_f0d0;
/// Import slot of `WaitForSingleObject` (named by Ghidra): handle, timeout.
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
/// `0052d240` (a thiscall method): destroys a member (its body calls `00483710`).
/// `00aa63c0` (a thiscall method): the destructor of the object's base part.
/// The byte `00713d90` returns (set by `008c78c0`, cleared by `008c7990`).
const WORKERS_RUNNING: u32 = 0x011d_fa19;
/// The byte `008c7bc0` returns and `008c80e0` sets.
const SECOND_FLAG_BYTE: u32 = 0x011d_fa18;
/// The object `004424e0` (wait) and `00442550` (release) are called on.
const SEMAPHORE_OBJECT: u32 = 0x011d_fafc;
/// `004424e0` (a fastcall): waits on the handle at `+4` of the object.
const SEMAPHORE_WAIT: u32 = 0x0044_24e0;
/// `00442550` (a fastcall): releases the semaphore whose handle is at `+4` of the object.
const SEMAPHORE_RELEASE: u32 = 0x0044_2550;
/// The destructor of one 12-byte member (`008c7270`).
const MEMBER_DESTRUCTOR: u32 = 0x008c_7270;

// The callees of the stage sequences.
/// `0087a6b0`, called on `CURRENT_OBJECT`'s result.
const STEP_OBJECT_A6B0: u32 = 0x0087_a6b0;
/// `0087a6d0`, called on `CURRENT_OBJECT`'s result.
const STEP_OBJECT_A6D0: u32 = 0x0087_a6d0;
/// The global word `011f1958`.
const OBJECT_A: u32 = 0x011f_1958;
/// The object at `011f11a0`.
const OBJECT_B: u32 = 0x011f_11a0;
/// The object at `011e0e80`, the one the `ProcessLists` and `0096..` steps are called on.
const OBJECT_C: u32 = 0x011e_0e80;
/// The global word `011dea10`.
const OBJECT_D: u32 = 0x011d_ea10;
/// The object at `011d73e4`.
const OBJECT_E: u32 = 0x011d_73e4;

/// `base + index * 4 + offset` with `index` read as a signed word, as the code indexes.
fn indexed(base: u32, index: i32, offset: u32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(4))
        .wrapping_add(offset)
}

/// The object `00713d80` returns.
fn table(e: &mut Engine) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0071_3d80,
        super::actor_update::thread_table(e)
    )
}

/// `008c79e0(table, slot, stage)`.
fn signal(e: &mut Engine, slot: i32, stage: i32) {
    let this = table(e);
    typed_call!(
        super::FAMILY,
        0x008c_79e0,
        signal_stage(
            e,
            crate::word_as(this),
            crate::word_as(slot as u32),
            crate::word_as(stage as u32)
        )
    );
}

/// `008c7a70(table, slot, stage)`.
fn wait(e: &mut Engine, slot: i32, stage: i32) {
    let this = table(e);
    typed_call!(
        super::FAMILY,
        0x008c_7a70,
        wait_stage(
            e,
            crate::word_as(this),
            crate::word_as(slot as u32),
            crate::word_as(stage as u32)
        )
    );
}

/// `008c7d80(table, slot, stage)`.
fn set_stage(e: &mut Engine, slot: i32, stage: i32) {
    let this = table(e);
    typed_call!(
        super::FAMILY,
        0x008c_7d80,
        set_stage_word(
            e,
            crate::word_as(this),
            crate::word_as(slot as u32),
            crate::word_as(stage as u32)
        )
    );
}

/// `00408d60` on its object, then `006c0720` / `006c3640` when the byte it locates is non-zero.
fn optional_step(e: &mut Engine) {
    let byte = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(OBJECT_E))
    );
    if e.mem.u8(byte) != 0 {
        let object = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_3640,
            crate::pathing::obstacle_update::update(e, crate::word_as(object))
        );
    }
}

/// `0086fd70` on the word the process reference global holds.
fn step_process_reference(e: &mut Engine) {
    let reference = e.mem.u32(PROCESS_REFERENCE);
    typed_call!(
        crate::game_update::FAMILY,
        0x0086_fd70,
        crate::game_update::frame::menu_updates(e, crate::word_as(reference))
    );
}

/// `step` (`0087a6b0` or `0087a6d0`) on the current object.
fn step_current_object(e: &mut Engine, step: u32) {
    let object = typed_call!(
        super::FAMILY,
        0x0045_37b0,
        super::actor_update::current_object(e)
    );
    e.call(step, &args![object]);
}

/// `00453850` (a float in `ST0`) passed to `00453550` on `OBJECT_D`'s word.
fn step_float(e: &mut Engine) {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3850,
        crate::game_update::tes_helpers::scaled_frame_seconds(e)
    );
    let object = e.mem.u32(OBJECT_D);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_3550,
        crate::cell_refs::tes::fn_00453550(e, crate::word_as(object), crate::word_as(value))
    );
}

// Typed from 008c7790
/// Scalar deleting destructor of the object: [`destroy`], then `operator delete` when bit 0 of
/// `flags` is set. Returns `this`.
pub fn delete_this(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x008c_77c0, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008c77c0
pub fn destroy(e: &mut Engine, this: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(e, crate::word_as(this.wrapping_add(0x3c)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(e, crate::word_as(this.wrapping_add(0x30)))
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_63c0,
        crate::bs_core::bsthread_xenon::fn_00aa63c0(e, crate::word_as(this))
    );
}

// Typed from 008c7830
/// Scalar deleting destructor of the second class: [`destroy_second`], then `operator delete`
/// when bit 0 of `flags` is set. Returns `this`.
pub fn delete_second(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x008c_7860, destroy_second(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008c7860
/// Destructor body: destroys the member at +0x50 (`0052d240`), then runs [`destroy`].
pub fn destroy_second(e: &mut Engine, this: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0052_d240,
        crate::forms::lifecycle::tesimagespacemodifier_invoke_tes_form_empty(
            e,
            crate::word_as(this.wrapping_add(0x50))
        )
    );
    typed_call!(FAMILY, 0x008c_77c0, destroy(e, this));
}

// Typed from 008c78c0
/// Resets every event (12 at +0x3c, 8 at +0x6c), zeroes both slots' stage words (+0x0c), sets
/// the running byte and calls `008c9fb0` on every slot that has a worker (+0, +4).
pub fn reset(e: &mut Engine, this: u32) {
    for i in 0..0xc {
        let handle = e.mem.u32(this + 0x3c + i * 4);
        e.call(RESET_EVENT, &args![handle]);
    }
    for i in 0..8 {
        let handle = e.mem.u32(this + 0x6c + i * 4);
        e.call(RESET_EVENT, &args![handle]);
    }
    for i in 0..2 {
        e.mem.set_u32(this + 0x0c + i * 4, 0);
    }
    e.set_global::<u8>(WORKERS_RUNNING, 1);
    for i in 0..2 {
        let worker = e.mem.u32(this + i * 4);
        if worker != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x008c_9fb0,
                crate::dispatch::forward::ai_task_thread_release_semaphore(
                    e,
                    crate::word_as(worker)
                )
            );
        }
    }
}

// Typed from 008c7990
/// Calls `008c7490` on every slot that has a worker, then clears the running byte.
pub fn stop(e: &mut Engine, this: u32) {
    for i in 0..2 {
        let worker = e.mem.u32(this + i * 4);
        if worker != 0 {
            typed_call!(crate::dispatch::FAMILY, 0x008c_7490, crate::dispatch::forward::ailineartaskthreadmanager_forward_to_member_semaphore_wait(e, crate::word_as(worker)));
        }
    }
    e.set_global::<u8>(WORKERS_RUNNING, 0);
}

// Typed from 008c79e0
pub fn signal_stage(e: &mut Engine, this: u32, slot: i32, stage: i32) {
    if slot < 2 && e.mem.u32(indexed(this, slot, 0)) != 0 {
        let events = e.mem.u32(indexed(this, slot, 0x8c));
        let handle = e.mem.u32(indexed(events, stage, 0));
        e.call(SET_EVENT, &args![handle]);
        e.mem.set_i32(indexed(this, slot, 0x0c), stage);
    }
}

// Typed from 008c7a70
/// Waits without timeout on the event of `stage` in `slot`'s event array.
pub fn wait_stage(e: &mut Engine, this: u32, slot: i32, stage: i32) {
    let events = e.mem.u32(indexed(this, slot, 0x8c));
    let handle = e.mem.u32(indexed(events, stage, 0));
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, 0xffff_ffffu32]);
}

// Typed from 008c7d80
/// Records `stage` as the slot's current stage (+0x0c), without any check.
pub fn set_stage_word(e: &mut Engine, this: u32, slot: i32, stage: i32) {
    e.mem.set_i32(indexed(this, slot, 0x0c), stage);
}

/// The step `00455640` on the word at `OBJECT_D`, at `site`. JIP's H12 (its own; group GL's row
/// and handler, `UpdateAnimatedLightsHook`) replaces the call: the seam is asked with [the word]
/// and any answer skips it. One load while JIP is not installed.
fn animated_lights(e: &mut Engine, site: u32) {
    let object = e.mem.u32(OBJECT_D);
    let jip = if e.jip_patches() & jip_patches::INSTALLED != 0 {
        e.site(site, &[object])
    } else {
        None
    };
    if jip.is_none() {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_5640,
            crate::game_update::cells::run_animations(e, crate::word_as(object))
        );
    }
}

// Typed from 008c7bd0
/// One fixed sequence of steps: signals slots and stages of the table between calls into the
/// game's subsystems, then records stages 6, 0xb and 7 and runs the semaphore wait.
pub fn sequence_1(e: &mut Engine) {
    signal(e, 0, 0);
    step_process_reference(e);
    signal(e, 0, 1);
    step_current_object(e, STEP_OBJECT_A6B0);
    let byte = typed_call!(
        crate::scripts::FAMILY,
        0x005c_42d0,
        crate::scripts::fields::tesscriptfunctions_read_global_u8_2(e)
    );
    let object = e.mem.u32(OBJECT_A);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_1500,
        crate::ai::combat_behavior::invoke_scope_guard_construct(
            e,
            crate::word_as(object),
            crate::word_as(byte as u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(OBJECT_B), 0u32)
    );
    typed_call!(
        super::FAMILY,
        0x0096_cca0,
        super::process_lists::animation_step(e, crate::word_as(OBJECT_C))
    );
    typed_call!(
        super::FAMILY,
        0x0096_cda0,
        super::process_lists::update_slot_350(e, crate::word_as(OBJECT_C))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(OBJECT_B))
    );
    animated_lights(e, 0x008c_7c4e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(OBJECT_B), 0u32)
    );
    typed_call!(
        super::FAMILY,
        0x0097_84c0,
        super::process_lists::update_magic(e, crate::word_as(OBJECT_C))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(OBJECT_B))
    );
    let object = e.mem.u32(OBJECT_A);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_1dc0,
        crate::ai::combat_behavior::invoke_member_at(e, crate::word_as(object))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(OBJECT_B), 0u32)
    );
    typed_call!(
        super::FAMILY,
        0x0096_bcd0,
        super::process_lists::update_high(e, crate::word_as(OBJECT_C), 0.0f32, 0u32)
    );
    typed_call!(
        super::FAMILY,
        0x0096_d520,
        super::process_lists::check_player_followers(e)
    );
    typed_call!(
        super::FAMILY,
        0x0096_c330,
        super::process_lists::detection_pass(e, crate::word_as(OBJECT_C))
    );
    typed_call!(
        super::FAMILY,
        0x0096_db30,
        super::process_lists::movement_pass(e, crate::word_as(OBJECT_C), 0.0f32, 0u8, 0u32)
    );
    typed_call!(
        super::FAMILY,
        0x008d_0600,
        super::process_lists::print_lists(
            e,
            crate::word_as(OBJECT_C),
            crate::word_as(0.0f32),
            0u32
        )
    );
    typed_call!(
        super::FAMILY,
        0x0096_c7c0,
        super::process_lists::update_actors(e, crate::word_as(OBJECT_C))
    );
    typed_call!(
        super::FAMILY,
        0x0096_cb50,
        super::process_lists::ragdoll_pass(e, crate::word_as(OBJECT_C))
    );
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_72f0, crate::forms::impact_records::damage_related_references(e); registers )
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(OBJECT_B))
    );
    step_float(e);
    set_stage(e, 1, 6);
    typed_call!(FAMILY, 0x008c_80d0, wait_semaphore(e));
    optional_step(e);
    step_current_object(e, STEP_OBJECT_A6D0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_e270,
        crate::forms::unplaced_a_005::creature_notes_misc::reset_tls_words(e)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_9d60,
        crate::scripts::tesscript::fn_005a9d60(e)
    );
    set_stage(e, 0, 0xb);
    set_stage(e, 1, 7);
}

// Typed from 008c7da0
/// The first companion sequence: the same steps as [`sequence_1`] in another order, signalling
/// slot 0 after each stage and waiting on slot 1's events (stages 1, 3 and 7) instead of
/// recording them.
pub fn sequence_2(e: &mut Engine) {
    signal(e, 0, 0);
    step_process_reference(e);
    signal(e, 0, 1);
    step_current_object(e, STEP_OBJECT_A6B0);
    let byte = typed_call!(
        crate::scripts::FAMILY,
        0x005c_42d0,
        crate::scripts::fields::tesscriptfunctions_read_global_u8_2(e)
    );
    let object = e.mem.u32(OBJECT_A);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_1500,
        crate::ai::combat_behavior::invoke_scope_guard_construct(
            e,
            crate::word_as(object),
            crate::word_as(byte as u32)
        )
    );
    typed_call!(
        super::FAMILY,
        0x0096_cca0,
        super::process_lists::animation_step(e, crate::word_as(OBJECT_C))
    );
    typed_call!(
        super::FAMILY,
        0x0096_cda0,
        super::process_lists::update_slot_350(e, crate::word_as(OBJECT_C))
    );
    signal(e, 0, 2);
    animated_lights(e, 0x008c_7e18);
    signal(e, 0, 3);
    let object = e.mem.u32(OBJECT_A);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_1dc0,
        crate::ai::combat_behavior::invoke_member_at(e, crate::word_as(object))
    );
    signal(e, 0, 4);
    typed_call!(
        super::FAMILY,
        0x0097_84c0,
        super::process_lists::update_magic(e, crate::word_as(OBJECT_C))
    );
    signal(e, 0, 5);
    typed_call!(
        super::FAMILY,
        0x0096_bcd0,
        super::process_lists::update_high(e, crate::word_as(OBJECT_C), 0.0f32, 0u32)
    );
    signal(e, 0, 6);
    typed_call!(
        super::FAMILY,
        0x0096_d520,
        super::process_lists::check_player_followers(e)
    );
    signal(e, 0, 0xa);
    wait(e, 1, 1);
    wait(e, 1, 3);
    typed_call!(
        super::FAMILY,
        0x0096_c7c0,
        super::process_lists::update_actors(e, crate::word_as(OBJECT_C))
    );
    signal(e, 0, 7);
    step_current_object(e, STEP_OBJECT_A6D0);
    signal(e, 0, 8);
    wait(e, 1, 7);
    typed_call!(FAMILY, 0x008c_80d0, wait_semaphore(e));
    signal(e, 0, 9);
    optional_step(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_e270,
        crate::forms::unplaced_a_005::creature_notes_misc::reset_tls_words(e)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_9d60,
        crate::scripts::tesscript::fn_005a9d60(e)
    );
    signal(e, 0, 0xb);
}

// Typed from 008c7f50
/// The second companion sequence: signals slot 1 and waits on slot 0's events between steps.
pub fn sequence_3(e: &mut Engine) {
    signal(e, 1, 0);
    wait(e, 0, 1);
    step_current_object(e, STEP_OBJECT_A6B0);
    typed_call!(
        super::FAMILY,
        0x0096_c330,
        super::process_lists::detection_pass(e, crate::word_as(OBJECT_C))
    );
    signal(e, 1, 1);
    signal(e, 1, 2);
    wait(e, 0, 2);
    typed_call!(
        super::FAMILY,
        0x0096_db30,
        super::process_lists::movement_pass(e, crate::word_as(OBJECT_C), 0.0f32, 0u8, 0u32)
    );
    signal(e, 1, 3);
    typed_call!(
        super::FAMILY,
        0x008d_0600,
        super::process_lists::print_lists(
            e,
            crate::word_as(OBJECT_C),
            crate::word_as(0.0f32),
            0u32
        )
    );
    typed_call!(
        super::FAMILY,
        0x0096_cb50,
        super::process_lists::ragdoll_pass(e, crate::word_as(OBJECT_C))
    );
    signal(e, 1, 4);
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_72f0, crate::forms::impact_records::damage_related_references(e); registers )
    };
    signal(e, 1, 5);
    wait(e, 0, 4);
    step_float(e);
    signal(e, 1, 6);
    step_current_object(e, STEP_OBJECT_A6D0);
    wait(e, 0, 8);
    signal(e, 1, 7);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_e270,
        crate::forms::unplaced_a_005::creature_notes_misc::reset_tls_words(e)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_9d60,
        crate::scripts::tesscript::fn_005a9d60(e)
    );
    wait(e, 0, 9);
    wait(e, 0, 0xb);
}

// Typed from 008c80b0
/// Waits on the semaphore object (`004424e0`).
pub fn semaphore_wait(e: &mut Engine) {
    e.call(SEMAPHORE_WAIT, &args![SEMAPHORE_OBJECT]);
}

// Typed from 008c80c0
/// Releases the semaphore object (`00442550`).
pub fn semaphore_release(e: &mut Engine) {
    e.call(SEMAPHORE_RELEASE, &args![SEMAPHORE_OBJECT]);
}

// Typed from 008c80d0
/// Calls `008c80b0` (the semaphore wait).
pub fn wait_semaphore(e: &mut Engine) {
    typed_call!(super::FAMILY, 0x008c_80b0, semaphore_wait(e));
}

// Typed from 008c80e0
pub fn set_second_flag(e: &mut Engine, value: u8) {
    if e.global::<u8>(SECOND_FLAG_BYTE) != 0 && value == 0 {
        e.set_global::<u8>(SECOND_FLAG_BYTE, value);
        typed_call!(super::FAMILY, 0x008c_80c0, semaphore_release(e));
    }
    e.set_global::<u8>(SECOND_FLAG_BYTE, value);
}

// Typed from 008c8110
/// Destroys the three 12-byte members at +0x18 with `008c7270` (`__ehvec_dtor`).
pub fn destroy_members(e: &mut Engine, this: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.wrapping_add(0x18)),
            0xcu32,
            crate::word_as(3u32),
            crate::word_as(MEMBER_DESTRUCTOR)
        )
    );
}
