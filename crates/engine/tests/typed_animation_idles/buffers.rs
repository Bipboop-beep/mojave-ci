//! Diff tests for the animation in a save and load game buffer
//! (`engine_typed::animation::buffers`): the write of the whole animation into a
//! `BGSSaveGameBuffer` (the fields, the replay delays, the idle's form and state, the used
//! group slots with their selector bytes and sequences, and the held and idle slot numbers) and
//! its read back from a `BGSLoadGameBuffer` (the actor's process taking the animation back,
//! then the fields, the delays, the idle and the slots).
//!
//! The buffer forms' field write and read stand in as in `idle_save`, and so do the reads list
//! and the save's stream position. The variable values (a replay delay count, the idle's state
//! length) travel in the game's 1-to-3-byte encoding (the value shifted left 2, the low two
//! bits the byte count): the end-of-variable stand-in writes it at the recorded position, the
//! variable read takes it apart again. The form ids travel as the game's three-byte index,
//! highest byte first; the save test uses a created id (`0xff000001`), which the index step
//! answers directly, so the form id map stays untouched. The buffer's owner slot and the
//! process's reload, byte, biped, notify, refresh and set-held slots are logged stand-ins; the
//! process's held phase and object answer the root world's cells.

use super::idle_save;
use super::{dirty, idle_at, log_call, ret, vtable, Runtime, CTRL, SAVE_STREAM, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{buffers, helpers::Animation};

/// The buffer's variable start (`00865f20`) and end (`00865ff0`), the load buffer's variable
/// count (`00864a60`), form id (`008648a0`) and its found test (`008648e0`), the form index's
/// append (`00865570`) and the sequence's save into a buffer (`004efc90`): none of them native.
const SEQUENCE_SAVE_TO_BUFFER: u32 = 0x004e_fc90;
/// The scene's next collision object (`00c802d0`), whose stand-in finds none.
const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;
/// The vtable slots the buffer's owner test (0x8), the load buffer's owner test (0xc), the
/// process's reload (0x4dc), byte (0x454), set biped (0x1cc), notify (0x1d8), refresh (0x61c)
/// and set held (0x3ec) and the actor's approval flags (0x22c, 0x2e8) and biped (0x1e8) answer.
const BUF: u32 = VT_FN + 0x2000;

/// The cells past the idle save's: the actor's two approval flags, the process's byte, the
/// biped, the buffer's owner and the scratch cells of the variable and append stand-ins.
const FLAG_22C_ANSWER: u32 = CTRL + 0x80;
const FLAG_2E8_ANSWER: u32 = CTRL + 0x84;
const PROCESS_BYTE_ANSWER: u32 = CTRL + 0x88;
const BIPED_ANSWER: u32 = CTRL + 0x8c;
const BUFFER_OWNER: u32 = CTRL + 0x94;

/// The world for the buffer tests: the idle save's world plus the buffer's and process's
/// answers, the variable and form index stand-ins, and the sequence's buffer save.
fn world_for(e: &mut Engine) {
    idle_save::world_with_buffers(e);
    // The save/load game object the form index's map hangs off (its map stays nil, so a
    // created form id is answered before the map is touched), and the page holding the
    // interface manager's singleton (the group clear asks for the menu mode; with the
    // singleton nil the answer is no).
    let game = e.mem.alloc(0x10);
    const SAVE_LOAD_MODE: u32 = 0x011d_e134;
    e.mem.set_u32(SAVE_LOAD_MODE, game);
    e.mem.set_u32(0x011d_df38, game);
    e.map(0x011d_8000, 0x2000);
    e.register(BUF + 0x8, |e, a| {
        log_call(e, BUF + 0x8, a);
        ret(e.mem.u32(BUFFER_OWNER))
    });
    e.register(BUF + 0xc, |e, a| {
        log_call(e, BUF + 0xc, a);
        ret(e.mem.u32(BUFFER_OWNER))
    });
    e.register(VT_FN + 0x4dc, |e, a| {
        log_call(e, VT_FN + 0x4dc, a);
        ret(0)
    });
    e.register(VT_FN + 0x454, |e, a| {
        log_call(e, VT_FN + 0x454, a);
        ret(e.mem.u32(PROCESS_BYTE_ANSWER))
    });
    e.register(VT_FN + 0x1cc, |e, a| {
        log_call(e, VT_FN + 0x1cc, a);
        ret(0)
    });
    e.register(VT_FN + 0x1d8, |e, a| {
        log_call(e, VT_FN + 0x1d8, a);
        ret(0)
    });
    e.register(VT_FN + 0x61c, |e, a| {
        log_call(e, VT_FN + 0x61c, a);
        ret(0)
    });
    e.register(VT_FN + 0x3ec, |e, a| {
        log_call(e, VT_FN + 0x3ec, a);
        ret(0)
    });
    e.register(VT_FN + 0x22c, |e, a| {
        log_call(e, VT_FN + 0x22c, a);
        ret(e.mem.u8(FLAG_22C_ANSWER) as u32)
    });
    e.register(VT_FN + 0x2e8, |e, a| {
        log_call(e, VT_FN + 0x2e8, a);
        ret(e.mem.u8(FLAG_2E8_ANSWER) as u32)
    });
    e.register(VT_FN + 0x1e8, |e, a| {
        log_call(e, VT_FN + 0x1e8, a);
        ret(e.mem.u32(BIPED_ANSWER))
    });
    e.register(SEQUENCE_SAVE_TO_BUFFER, |e, a| {
        log_call(e, SEQUENCE_SAVE_TO_BUFFER, a);
        ret(0)
    });
    e.register(FIND_NEXT_COLLISION_OBJECT, |e, a| {
        log_call(e, FIND_NEXT_COLLISION_OBJECT, a);
        ret(0)
    });
}

const STREAM: u32 = SAVE_STREAM + 0x100;
fn buffer_at(e: &mut Engine) -> u32 {
    const CAPACITY: u32 = 0x800;
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 0x8, BUF + 0x8);
    e.mem.set_u32(vt + 0xc, BUF + 0xc);
    super::block(e, 0x20, &[vt, STREAM, CAPACITY, 0, 0])
}

fn empty_animation(e: &mut Engine) -> u32 {
    let buffer = buffer_at(e);
    let mut at = STREAM;
    let mut field = |bytes: &[u8]| {
        e.mem.write(at, bytes);
        at += u32::try_from(bytes.len()).unwrap();
        e.mem.set_u8(at, b'|');
        at += 1;
    };
    for bytes in [4, 4, 12, 4, 1, 4, 2] {
        field(&[0x11; 12][..bytes]);
    }
    field(&[0]); // No replay delays.
    field(&[0x80, 0, 1]); // A created ID with no loaded form.
    field(&[0]); // No idle bytes to skip.
    field(&[0]); // Empty group mask.
    field(&[0]);
    field(&[0xff, 0xff]);
    field(&[0xff]);
    field(&[0xff]);
    buffer
}

/// The controller process the buffer's owner answers through: a bare vtable whose slots the
/// world answers.
fn process_at(e: &mut Engine) -> u32 {
    let process = dirty(e, 0x20);
    let vt = vtable(e, 0x620);
    e.mem.set_u32(process, vt);
    process
}

/// The animation the buffer functions work on: every group slot unused, the idle pointers nil
/// and the manager nil, as in `save_game`.
fn animation_for(e: &mut Engine) -> u32 {
    let animation = dirty(e, 0x13c);
    for at in (0x4..0x13c).step_by(4) {
        e.mem.set_u32(animation + at, 0);
    }
    for slot in 0..8u32 {
        e.mem.set_u16(animation + 0x4c + 2 * slot, 0xffff);
    }
    animation
}

/// The actor the buffer functions load for, its process at +0x68: the actor's vtable grown to
/// cover the approval flags (slots 0x22c and 0x2e8) and the process's grown to cover the
/// reload slot (0x4dc).
fn actor_for(e: &mut Engine, animation: u32) -> u32 {
    let actor = super::actor_at(e, animation);
    let vt = vtable(e, 0x2f0);
    e.mem.set_u32(actor, vt);
    let process = process_at(e);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u32(BUFFER_OWNER, actor);
    actor
}

// ---- The save buffer ----

/// A used slot with a sequence and a current idle whose form is a created id: the fields, an
/// empty replay delay list, the idle's form index and state, the slot's fields and selector,
/// the sequence's save and the four trailing bytes are written to the buffer.
#[test]
fn save_to_buffer_of_an_animation_with_a_slot_and_an_idle() {
    Diff::new(entry!(
        0x0049_ab40,
        buffers::fn_0049ab40(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        let animation = animation_for(e);
        e.mem.set_u16(animation + 0x4c, 5);
        e.mem.set_u32(animation + 0x5c, 0x1111);
        e.mem.set_u32(animation + 0x7c, 2);
        e.mem.set_u16(animation + 0x9c, 7);
        e.mem.set_u32(animation + 0xac, 3);
        let sequence = dirty(e, 0x78);
        e.mem.set_u32(animation + 0xe0, sequence);
        // The sequence map, without an entry for the slot's group: the selector stays 0xff.
        let entry = idle_save::entry_at(e);
        let map = idle_save::map_at(e, 9, entry);
        e.mem.set_u32(animation + 0xdc, map);
        let form = dirty(e, 0x40);
        e.mem.set_u32(form + 0xc, 0xff00_0001);
        let idle = idle_at(e, 1, 1, 0, 0);
        e.mem.set_u32(idle + 0x2c, form);
        e.mem.set_u32(idle + 0x124, 0);
        e.mem.set_u32(animation + 0x124, idle);
        actor_for(e, animation);
        vec![animation, buffer_at(e)]
    })
    .run()
    .assert_same();
}

// ---- The load buffer ----

/// An animation with a root and no accum root: the actor's process takes the animation back,
/// the biped is set, the notifications run, the fields, an empty replay delay list, an unknown
/// form id, an empty mask and the four trailing bytes are read, and the groups are cleared.
#[test]
fn load_from_buffer_of_an_empty_animation() {
    Diff::new(entry!(
        0x0049_b050,
        buffers::fn_0049b050(Ptr<Animation>, Ptr)
    ))
    .runtime()
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0070_2640])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        world_for(e);
        let animation = animation_for(e);
        let root = e.mem.alloc(0x20);
        e.mem.set_u32(animation + 0x8, root);
        actor_for(e, animation);
        vec![animation, empty_animation(e)]
    })
    .run()
    .assert_same();
}
