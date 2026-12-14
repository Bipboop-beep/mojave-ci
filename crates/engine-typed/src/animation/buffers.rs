//! The animation in a `BGSSaveGameBuffer` and its read back from a `BGSLoadGameBuffer`: the
//! fields, the replay delays (a form and a delay each), the idle with its state, the used group
//! slots with their selector bytes and sequences, and on load the actor's process taking the
//! animation back (its biped, its notifications and the held sequence's slot) before the groups
//! are started again. These run while a save or load runs, on the thread that runs it, and call
//! the leaf, crt, scene, game update and this family's natives directly where those are native.

use super::helpers::{
    action_at, bip_update_all_but_bip, current_sequence_at, form_by_id, group_at, idle_in,
    idle_state, loop_count_at, low_8, manager_of, next_group_at, next_loops_at, ni_allocate,
    operator_new, pointer_get, rt_dyn_cast, sequence_map_get, to_float,
    update_scene_graph_no_controller, word_at_2c, AnimIdle, Animation,
};
use super::save_game::slot_in_use;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The replay delay list's push (`005ae3d0`), the `TESIdleForm` type descriptors
/// (`01183028`, `01186a18`), the float at +0x48 of a sequence (`00639aa0`) and its setter
/// (`0098adb0`).
const REPLAY_LIST_PUSH: u32 = 0x005a_e3d0;
const TYPE_DESCRIPTOR_FORM: u32 = 0x0118_3028;
const TYPE_DESCRIPTOR_IDLE_FORM: u32 = 0x0118_6a18;
/// The process slots: reload (0x4dc), byte (0x454), set biped (0x1cc), notify (0x1d8),
/// refresh (0x61c), set held (0x3ec) and held phase (0x3e4); the actor's flag slots 0x22c and
/// 0x2e8, its biped (0x1e8), the held object (0x3e8) and the buffer owners (slots 0x8 and 0xc).
const SLOT_PROCESS_RELOAD: u32 = 0x4dc;
const SLOT_PROCESS_BYTE: u32 = 0x454;
const SLOT_PROCESS_SET_BIPED: u32 = 0x1cc;
const SLOT_PROCESS_NOTIFY: u32 = 0x1d8;
const SLOT_PROCESS_REFRESH: u32 = 0x61c;
const SLOT_PROCESS_SET_HELD: u32 = 0x3ec;
const SLOT_PROCESS_HELD_PHASE: u32 = 0x3e4;
const SLOT_ACTOR_FLAG_22C: u32 = 0x22c;
const SLOT_ACTOR_FLAG_2E8: u32 = 0x2e8;
const SLOT_ACTOR_BIPED: u32 = 0x1e8;
const SLOT_PROCESS_HELD_OBJECT: u32 = 0x3e8;
const SLOT_SAVE_BUFFER_OWNER: u32 = 0x8;
const SLOT_LOAD_BUFFER_OWNER: u32 = 0xc;
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
/// The scene's next collision object (`00c802d0`), its flagged byte (`0047b470`) and the
/// collision object's use-velocity set (`00c80330`).

// Typed from 0049ab40
/// Writes the animation into a `BGSSaveGameBuffer` (the map has no name for it), `thiscall
/// (buffer)`: the speeds, `movementDelta`, `m_fLooking`, `cSkipUpdate`, `time`,
/// `sQueuedReloadGroup`, the replay delay list as a variable-sized value (a form ID and a 4-byte
/// delay each), the queued idle's (or the current one's) form ID and, for an idle form, its
/// state as a variable-sized value (`00497bc0`), a mask of the group slots to save (all used
/// slots except the one that holds the idle's sequence when an idle is queued), and for each of
/// those slots its group, action, next group, loop count, next loops, the selector byte (as in
/// `animation_save_game`, 0xfe for a null sequence, without the log) and the sequence
/// (`004efc90`). Ends with `cSkipNextBlend`, the 16-bit value of the actor's process (virtual
/// slot 0x3e4) and the slot numbers of the sequence its process holds and of the idle's
/// sequence (0xff for none).
pub fn fn_0049ab40(e: &mut Engine, this: Ptr<Animation>, buffer: Ptr) {
    let a = this.addr();
    let owner = e
        .vcall(buffer.addr(), SLOT_SAVE_BUFFER_OWNER, &args![])
        .u32();
    for (offset, size) in [
        (0x10cu32, 4u32),
        (0x110, 4),
        (0x10, 0xc),
        (0x48, 4),
        (0xcc, 1),
        (0xd4, 4),
        (0x122, 2),
    ] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(a + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    let mut count = 0u32;
    let start = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = a + Animation::replayDelayList.off;
    while node != 0 {
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(cell);
        if item != 0 {
            let form = e.mem.u32(item);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(e, buffer, Ptr::new(form), 0u32)
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item + 4),
                    4u32,
                    0u32
                )
            );
            count += 1;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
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
    let queued = a + Animation::spAnimIdleQueued.off;
    let idle_ref = if pointer_get(e, queued) != 0 {
        queued
    } else {
        a + Animation::spAnimIdle.off
    };
    let idle = pointer_get(e, idle_ref);
    let form = if idle != 0 { word_at_2c(e, idle) } else { 0 };
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, buffer, Ptr::new(form), 0u32)
    );
    if idle != 0 && word_at_2c(e, idle) != 0 {
        let start = typed_call!(
            crate::save::FAMILY,
            0x0086_5f20,
            crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
        );
        let before = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
        typed_call!(
            FAMILY,
            0x0049_7bc0,
            super::idle_save::idle_save_buffer(e, Ptr::new(idle), buffer, a)
        );
        let after = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
        typed_call!(
            crate::save::FAMILY,
            0x0086_5ff0,
            crate::save::savegame_buffer::finish_variable_value(
                e,
                crate::word_as(buffer),
                crate::word_as(after.wrapping_sub(before)),
                crate::word_as(start)
            )
        );
    }
    let mut idle_sequence = 0u32;
    if pointer_get(e, queued) != 0 && pointer_get(e, a + Animation::spAnimIdle.off) != 0 {
        let current = pointer_get(e, a + Animation::spAnimIdle.off);
        idle_sequence = typed_call!(
            crate::animation::FAMILY,
            0x0049_0e40,
            crate::animation::anim_object::idle_sequence(e, crate::word_as(current))
        )
        .addr();
    }
    let included = |e: &Engine, index: u32| {
        !(idle_sequence != 0 && e.mem.u32(current_sequence_at(this, index)) == idle_sequence)
            && slot_in_use(e, this, index)
    };
    e.with_stack(0x10, |e, cells| {
        let mask = cells.addr();
        let selector = cells.addr() + 1;
        let held_slot = cells.addr() + 2;
        let idle_slot = cells.addr() + 3;
        let phase = cells.addr() + 4;
        e.mem.set_u8(mask, 0);
        for index in 0..8u32 {
            if included(e, index) {
                let bits = e.mem.u8(mask) | (1u8 << index);
                e.mem.set_u8(mask, bits);
            }
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(mask),
                1u32,
                0u32
            )
        );
        e.mem.set_u8(held_slot, 0xff);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner));
        let word = e.vcall(process, SLOT_PROCESS_HELD_PHASE, &args![]).u16();
        e.mem.set_u16(phase, word);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner));
        let held = e.vcall(process, SLOT_PROCESS_HELD_OBJECT, &args![]).u32();
        e.mem.set_u8(idle_slot, 0xff);
        let own_sequence = if idle != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x0049_0e40,
                crate::animation::anim_object::idle_sequence(e, crate::word_as(idle))
            )
            .addr()
        } else {
            0
        };
        for index in 0..8u32 {
            if !included(e, index) {
                continue;
            }
            for (address, size) in [
                (group_at(this, index), 2u32),
                (action_at(this, index), 4),
                (next_group_at(this, index), 2),
                (loop_count_at(this, index), 4),
                (next_loops_at(this, index), 4),
            ] {
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_5e50,
                    crate::save::savegame_buffer::save_bytes(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(address),
                        crate::word_as(size),
                        0u32
                    )
                );
            }
            e.mem.set_u8(selector, 0xff);
            let key = e.mem.u16(group_at(this, index));
            if let Some(entry) = sequence_map_get(e, this, key) {
                let sequence = e.mem.u32(current_sequence_at(this, index));
                let chosen = e.vcall(entry, 0x18, &args![sequence]).u8();
                e.mem.set_u8(selector, chosen);
            }
            let sequence = e.mem.u32(current_sequence_at(this, index));
            if sequence == 0 {
                e.mem.set_u8(selector, 0xfe);
            }
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(selector),
                    1u32,
                    0u32
                )
            );
            if sequence != 0 {
                let time = e.get(this, Animation::time);
                typed_call!(
                    crate::animation::FAMILY,
                    0x004e_fc90,
                    crate::animation::anim_group_sequence::save_game(
                        e,
                        crate::word_as(sequence),
                        crate::word_as(buffer),
                        crate::word_as(time)
                    )
                );
            }
            if sequence == held {
                e.mem.set_u8(held_slot, low_8(index));
            }
            if sequence == own_sequence {
                e.mem.set_u8(idle_slot, low_8(index));
            }
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(a + Animation::cSkipNextBlend.off),
                1u32,
                0u32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(phase),
                2u32,
                0u32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(held_slot),
                1u32,
                0u32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(idle_slot),
                1u32,
                0u32
            )
        );
    });
}

// Typed from 0049b050
/// Reads the animation back from a `BGSLoadGameBuffer` (the mirror of `fn_0049ab40`; the map has
/// no name for it), `thiscall(buffer)`. Without an animation root it does nothing. Adds the
/// queued models, then has the actor's process (virtual slot 0x4dc) take the animation, plays
/// the idle-start group 0xe0 in section 0x14 for the actors whose virtual slots 0x22c or 0x2e8
/// say so, hands the player's or the actor's biped to the process (slot 0x1cc), notifies it
/// (slots 0x1d8 and 0x61c), and updates the root. Clears the groups, reads the fields, the
/// replay delays (each a form cast to `TESIdleForm` and a 4-byte delay), the idle (a new idle in
/// section 7 whose state is read by `00497c10`; unknown forms are skipped), then the used slots
/// (a slot that does not come back is loaded into a throw-away `BSAnimGroupSequence` and
/// cleared), `cSkipNextBlend`, the phase and the slot numbers of the held sequence and of the
/// idle's sequence. Finally updates the bip nodes.
pub fn fn_0049b050(e: &mut Engine, this: Ptr<Animation>, buffer: Ptr) {
    let a = this.addr();
    if pointer_get(e, a + Animation::pAnimRoot.off) == 0 {
        return;
    }
    let actor = e
        .vcall(buffer.addr(), SLOT_LOAD_BUFFER_OWNER, &args![])
        .u32();
    let list = a + Animation::kfModelList.off;
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let model = e.mem.u32(cell);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_0500,
            crate::animation::anim_object::add_animation(
                e,
                crate::word_as(this),
                crate::word_as(model),
                false
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_bac0,
            crate::cell_refs::methods::modelloader_call_member_interlocked_decrement_2(
                e,
                crate::word_as(model)
            )
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, SLOT_PROCESS_RELOAD, &args![actor, this]);
    if e.vcall(actor, SLOT_ACTOR_FLAG_22C, &args![0u32]).bool()
        || e.vcall(actor, SLOT_ACTOR_FLAG_2E8, &args![]).bool()
    {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_55c0,
            crate::animation::anim_object::force_section(
                e,
                crate::word_as(this),
                crate::word_as(0x14i32),
                crate::word_as(0xe0u16),
                crate::word_as(-1i32),
                0.0f32,
                crate::word_as(0xffu8)
            )
        );
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let byte = e.vcall(process, SLOT_PROCESS_BYTE, &args![]).u8();
    typed_call!(
        FAMILY,
        0x0049_74a0,
        super::idle_save::skip_next_blend(e, this)
    );
    let player: u32 = e.global(PLAYER_SINGLETON);
    if actor == player {
        if typed_call!(
            crate::game_update::FAMILY,
            0x0095_0a60,
            crate::game_update::player_steps::animation(e, player, 1u8)
        ) == a
        {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let biped = typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 1u8); words player, 1u32);
            // 0049b1e4: `this` and the player pushed before `00950b00` (RET 4) are
            // the last two words of slot 0x1cc (RET 0x10).
            e.vcall(
                process,
                SLOT_PROCESS_SET_BIPED,
                &args![byte, biped, this, player],
            );
        } else {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            let biped = typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 0u8); words player, 0u32);
            e.vcall(
                process,
                SLOT_PROCESS_SET_BIPED,
                &args![byte, biped, this, player],
            );
        }
    } else {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        // 0049b271: slot 0x1e8 takes no stack words; `this` and the actor are
        // the last two words of slot 0x1cc.
        let biped = e.vcall(actor, SLOT_ACTOR_BIPED, &args![]).u32();
        e.vcall(
            process,
            SLOT_PROCESS_SET_BIPED,
            &args![byte, biped, this, actor],
        );
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, SLOT_PROCESS_NOTIFY, &args![actor]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, SLOT_PROCESS_REFRESH, &args![]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, SLOT_PROCESS_SET_HELD, &args![0xffff_ffffu32, 0u32]);
    for index in 0..8u32 {
        let sequence = e.mem.u32(current_sequence_at(this, index));
        if sequence != 0 {
            let begin = typed_call!(
                crate::sky::FAMILY,
                0x0063_9aa0,
                crate::sky::precipitation::float_at_48(e, crate::word_as(sequence))
            );
            let end = f64::from(typed_call!(
                crate::forms::FAMILY,
                0x0050_8100,
                crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
            ));
            let total = to_float(end + begin as f64);
            typed_call!(
                crate::ai::FAMILY,
                0x0098_adb0,
                crate::ai::fields::combatgroup_write_f32_at_48(
                    e,
                    crate::word_as(sequence),
                    crate::word_as(total)
                )
            );
        }
    }
    let time = e.get(this, Animation::time);
    typed_call!(
        FAMILY,
        0x0049_bca0,
        super::bs_group::animation_update_bip_only(e, this, time, Ptr::new(a + 0x1c), 1)
    );
    let root = pointer_get(e, a + Animation::pAnimRoot.off);
    let time = e.get(this, Animation::time);
    bip_update_all_but_bip(e, root, time);
    let root = pointer_get(e, a + Animation::pAnimRoot.off);
    let collision = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_02d0,
        crate::havok::world_queries::bhk_util_functions_find_next_collision_object(
            e,
            crate::word_as(root)
        )
    ))
    .u32();
    let flagged = if collision != 0 {
        typed_call!(crate::forms::FAMILY, 0x0047_b470, crate::forms::operations::test_step(e, crate::word_as(collision)); registers collision).u8()
    } else {
        0
    };
    if flagged != 0 {
        let root = pointer_get(e, a + Animation::pAnimRoot.off);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_0330,
            crate::havok::world_queries::bhk_util_functions_set_c_o_use_vel(
                e,
                crate::word_as(0u32),
                crate::word_as(root)
            )
        );
    }
    update_scene_graph_no_controller(e, this.addr());
    if flagged != 0 {
        let root = pointer_get(e, a + Animation::pAnimRoot.off);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_0330,
            crate::havok::world_queries::bhk_util_functions_set_c_o_use_vel(
                e,
                crate::word_as(flagged as u32),
                crate::word_as(root)
            )
        );
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6080,
        crate::animation::anim_object::clear_group(
            e,
            crate::word_as(this),
            crate::word_as(0x14i32),
            0.0f32
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6280,
        crate::animation::anim_object::reset_accum_root(e, crate::word_as(this))
    );
    if typed_call!(FAMILY, 0x0049_6940, manager_of(e, this)) != 0 {
        let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
        typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(e, crate::word_as(manager), 0.0f32)
        );
    }
    for (offset, size) in [
        (0x10cu32, 4u32),
        (0x110, 4),
        (0x10, 0xc),
        (0x48, 4),
        (0xcc, 1),
        (0xd4, 4),
        (0x122, 2),
    ] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(a + offset),
                crate::word_as(size)
            )
        );
    }
    let count = typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    for _ in 0..count {
        let item = operator_new(e, 8);
        let id = typed_call!(
            crate::save::FAMILY,
            0x0086_48a0,
            crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
        );
        let form = form_by_id(e, id);
        let idle_form = rt_dyn_cast(e, form, TYPE_DESCRIPTOR_FORM, TYPE_DESCRIPTOR_IDLE_FORM);
        e.mem.set_u32(item, idle_form);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(item + 4),
                4u32
            )
        );
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), item);
            e.call(
                REPLAY_LIST_PUSH,
                &args![a + Animation::replayDelayList.off, cell],
            );
        });
    }
    // The idle: a form ID, then its state.
    let mut id = 0u32;
    let found = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        let found = u8::from(typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(cell)
            )
        ));
        id = e.mem.u32(cell.addr());
        found
    });
    if found != 0 {
        let length = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        typed_call!(
            FAMILY,
            0x0049_bb50,
            super::bs_group::fn_0049bb50(e, buffer, length)
        );
    } else if id != 0 {
        let form = form_by_id(e, id);
        let idle_form = rt_dyn_cast(e, form, TYPE_DESCRIPTOR_FORM, TYPE_DESCRIPTOR_IDLE_FORM);
        if idle_form == 0 {
            let length = typed_call!(
                crate::save::FAMILY,
                0x0086_4a60,
                crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
            );
            typed_call!(
                FAMILY,
                0x0049_bb50,
                super::bs_group::fn_0049bb50(e, buffer, length)
            );
        } else {
            typed_call!(
                crate::save::FAMILY,
                0x0086_4a60,
                crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
            );
            let block = ni_allocate(e, 0x38);
            let mut idle = Ptr::<AnimIdle>::NULL;
            if block != 0 {
                idle = typed_call!(
                    FAMILY,
                    0x0049_65d0,
                    super::idle::anim_idle_constructor(
                        e,
                        Ptr::new(block),
                        Ptr::new(idle_form),
                        7u32,
                        1u32,
                        Ptr::new(actor),
                        1u8,
                        Ptr::NULL
                    )
                );
            }
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    Ptr::new(a + Animation::spAnimIdle.off),
                    Ptr::new(idle.addr())
                )
            );
            let idle = idle_in(e, this, Animation::spAnimIdle.off);
            typed_call!(
                FAMILY,
                0x0049_7c10,
                super::idle_save::idle_load_buffer(e, idle, buffer, this)
            );
        }
    }
    e.with_stack(0x10, |e, cells| {
        let mask = cells.addr();
        let selector = cells.addr() + 1;
        let phase = cells.addr() + 2;
        let held_slot = cells.addr() + 4;
        let idle_slot = cells.addr() + 5;
        e.mem.set_u8(mask, 0);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(mask),
                1u32
            )
        );
        for index in 0..8u32 {
            if (e.mem.u8(mask) as i8 as i32) & (1 << index) == 0 {
                continue;
            }
            for (address, size) in [
                (group_at(this, index), 2u32),
                (action_at(this, index), 4),
                (next_group_at(this, index), 2),
                (loop_count_at(this, index), 4),
                (next_loops_at(this, index), 4),
            ] {
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(address),
                        crate::word_as(size)
                    )
                );
            }
            e.mem.set_u32(current_sequence_at(this, index), 0);
            e.mem.set_u8(selector, 0xff);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(selector),
                    1u32
                )
            );
            if e.mem.u8(selector) as i8 != -2 {
                typed_call!(
                    FAMILY,
                    0x0049_74a0,
                    super::idle_save::skip_next_blend(e, this)
                );
                let group = e.mem.u16(group_at(this, index));
                let action = e.mem.i32(action_at(this, index));
                let time = e.get(this, Animation::time);
                let chosen = e.mem.u8(selector);
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_55c0,
                    crate::animation::anim_object::force_section(
                        e,
                        crate::word_as(this),
                        crate::word_as(index as i32),
                        crate::word_as(group),
                        crate::word_as(action),
                        crate::word_as(time),
                        crate::word_as(chosen)
                    )
                );
                let sequence = e.mem.u32(current_sequence_at(this, index));
                let time = e.get(this, Animation::time);
                if sequence != 0 {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x004e_fd10,
                        crate::animation::anim_group_sequence::load_from_buffer(
                            e,
                            crate::word_as(sequence),
                            crate::word_as(buffer),
                            crate::word_as(time)
                        )
                    );
                } else {
                    e.with_stack(0x78, |e, temporary| {
                        typed_call!(
                            FAMILY,
                            0x0049_baa0,
                            super::bs_group::fn_0049baa0(e, temporary)
                        );
                        typed_call!(
                            crate::animation::FAMILY,
                            0x004e_fd10,
                            crate::animation::anim_group_sequence::load_from_buffer(
                                e,
                                crate::word_as(temporary),
                                crate::word_as(buffer),
                                crate::word_as(time)
                            )
                        );
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0049_6080,
                            crate::animation::anim_object::clear_group(
                                e,
                                crate::word_as(this),
                                crate::word_as(index as i32),
                                0.0f32
                            )
                        );
                        typed_call!(
                            crate::animation::FAMILY,
                            0x004e_eb00,
                            crate::animation::anim_group_sequence::destructor(
                                e,
                                crate::word_as(temporary)
                            )
                        );
                    });
                }
            }
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(a + Animation::cSkipNextBlend.off),
                1u32
            )
        );
        e.mem.set_u16(phase, 0xffff);
        e.mem.set_u8(held_slot, 0xff);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(phase),
                2u32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(held_slot),
                1u32
            )
        );
        let held_index = e.mem.u8(held_slot) as i8;
        if held_index != -1 {
            let held = e.mem.u32(current_sequence_at(this, held_index as u32));
            if held != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let phase_value = e.mem.u16(phase) as i16 as i32;
                e.vcall(process, SLOT_PROCESS_SET_HELD, &args![phase_value, held]);
            }
        }
        e.mem.set_u8(idle_slot, 0xff);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(idle_slot),
                1u32
            )
        );
        if pointer_get(e, a + Animation::spAnimIdle.off) != 0 {
            let idle_index = e.mem.u8(idle_slot) as i8;
            if idle_index != -1 {
                let sequence = e.mem.u32(current_sequence_at(this, idle_index as u32));
                let idle = idle_in(e, this, Animation::spAnimIdle.off);
                typed_call!(
                    FAMILY,
                    0x0049_70e0,
                    super::idle::idle_set_sequence(e, idle, Ptr::new(sequence))
                );
            }
            let idle = idle_in(e, this, Animation::spAnimIdle.off);
            if idle_state(e, idle) == 1 {
                typed_call!(
                    FAMILY,
                    0x0049_74a0,
                    super::idle_save::skip_next_blend(e, this)
                );
                typed_call!(FAMILY, 0x0049_8290, super::special::idle_start(e, this));
            }
        }
    });
    let time = e.get(this, Animation::time);
    typed_call!(
        FAMILY,
        0x0049_bca0,
        super::bs_group::animation_update_bip_only(e, this, time, Ptr::new(a + 0x1c), 1)
    );
    let root = pointer_get(e, a + Animation::pAnimRoot.off);
    let time = e.get(this, Animation::time);
    bip_update_all_but_bip(e, root, time);
}
