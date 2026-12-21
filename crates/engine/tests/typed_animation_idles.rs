//! The differential tests of the animation family's idle functions (`engine_typed::animation`'s
//! `sequence_map`, `idle`, `idle_save`, `special`, `clear`, `save_game`, `bs_group` and `buffers`)
//! against their translations.
//!
//! The idles share one world: the `BSSimpleList` node pool their lists draw nodes from (the free
//! list at `011c5f58` behind the spin lock `011c5f80`, its import calls stood in and its free
//! nodes prefilled, so a test that stays within them never grows the pool), the bucket arrays'
//! allocator (`00aa1070`, which runs, through the Gamebryo allocator's slot, and `00aa10f0`, stood
//! in with fresh dirty blocks) and the memory
//! manager's free (`00aa4060`, a no-op; its getter `00401020` the typed `operator delete` does in
//! place). The maps' vtables are copied from the executable's (`0101ded0`, `0101def0`), so the
//! hash (`0049c4c0`, the key mod the bucket count), the key compare (`00691e50`), the no-op clear
//! (`004534f0`), the node allocator (`00486a90`, the pool's `AddHead`) and the node free
//! (`00666050`, back to the pool) run as themselves on both sides — and the map functions the
//! family owns (`0049c4e0`'s `SetValue`) run translated on one side and native on the other.
//!
//! What stands in beyond the world: the work the functions hand on, listed by each module below.
//! Floats compare bit for bit.

#[path = "typed_lifecycle/allocator.rs"]
mod allocator;
use engine as _;
#[path = "typed_anim_group/sequence.rs"]
mod group_data;

#[path = "typed_animation/containers.rs"]
mod containers;
#[path = "typed_dispatch/ni_allocator.rs"]
mod ni_allocator;

use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::leaf;
use engine_typed::ai::AI;
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::animation;
use engine_typed::draw::DRAW;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::FORMS;
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::multibound::MULTIBOUND;
use engine_typed::scene::SCENE;
use engine_typed::scene_node::SCENE_NODE;
use engine_typed::{crt, dispatch, distant_terrain, draw_f};

// The list node pool: the free list's head and the spin lock's word, and the imports the lock
// makes.
pub const POOL_FREE: u32 = 0x011c_5f58;
pub const POOL_LOCK: u32 = 0x011c_5f80;
pub const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
pub const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
/// The dirty word the stand-ins fill fresh blocks with.
pub const DIRTY: u32 = 0x5a5a_5a5a;
/// The memory manager's allocate and free (`operator new` and `operator delete` free through
/// them; the getter `00401020` runs as itself, and the typed side does it in place).
pub const ALLOCATE: u32 = 0x00aa_3e40;
pub const DEALLOCATE: u32 = 0x00aa_4060;
pub const MEMORY_MANAGER_GETTER: u32 = 0x0040_1020;
/// The log the stand-ins write (a count, then `(tag, word)` pairs), for the saves' output.
pub const LOG: u32 = 0x0300_0000;
const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x047f, 0x087f, 0x0c7f, 0x027f];

pub fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

pub fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

pub fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// A block of `size` bytes filled with the dirty word.
pub fn dirty(e: &mut Engine, size: u32) -> u32 {
    let a = e.mem.alloc(size.max(4));
    for at in (0..size.max(4)).step_by(4) {
        e.mem.set_u32(a + at, DIRTY);
    }
    a
}

/// A string in guest memory.
pub fn text(e: &mut Engine, s: &str) -> u32 {
    let a = e.mem.alloc(s.len() as u32 + 4);
    for (i, b) in (0u32..).zip(s.bytes()) {
        e.mem.set_u8(a + i, b);
    }
    e.mem.set_u8(a + s.len() as u32, 0);
    a
}

pub fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// The pool's free nodes (`count` of them, each the next one's address and two dirty words) and
/// the lock's imports.
pub fn pool(e: &mut Engine, count: u32) {
    let mut free = 0;
    for _ in 0..count {
        free = block(e, 0xc, &[free, DIRTY, DIRTY]);
    }
    e.mem.set_u32(POOL_FREE, free);
    e.register(GET_CURRENT_THREAD_ID, |_, _| ret(0x11));
    e.register(INTERLOCKED_COMPARE_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
}

/// The pages and stand-ins the idle functions' world has: the log, the pool's page, the bucket
/// arrays' allocator and the memory manager's free.
pub fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    e.map(0x011c_5000, 0x1000);
    pool(e, 12);
    allocator::install(e, |e, a| {
        let size = allocator::size(e, a);
        ret(dirty(e, size))
    });
    ni_allocator::install(e);
    e.register(ni_allocator::FREE, |_, _| ret(0));
    e.register(ALLOCATE, |e, a| ret(dirty(e, a[1].clamp(4, 0x400))));
    e.register(DEALLOCATE, |_, _| ret(0));
}

/// The idle runtime's control cells (the answers the stand-ins give the branching calls read
/// them) and the save stream's buffer.
pub const CTRL: u32 = 0x011e_0000;
pub const SAVE_STREAM: u32 = 0x011e_2000;
/// The answer cells, one per branching stand-in.
pub const QUEUE_TEST: u32 = CTRL; // 0x87a730: the global object's test
pub const SECOND_FLAG: u32 = CTRL + 4; // 0x8c7bc0: the thread's second flag
pub const OTHER_THREAD_WORD: u32 = CTRL + 8; // 0x44edb0's answer
pub const ANIM_ACTION: u32 = CTRL + 0x10; // the actor's anim action
pub const ADD_ON_ANSWER: u32 = CTRL + 0x14; // LoadAndAttachAddOn's
pub const LOAD_KF_ANSWER: u32 = CTRL + 0x20; // ModelLoader::LoadKF's
pub const LOAD_IDLE_KF_ANSWER: u32 = CTRL + 0x24; // the idle path's
pub const IDLE_SEQUENCE_ANSWER: u32 = CTRL + 0x30; // Animation::IdleSequence's
pub const USES_BLOCKS_ANSWER: u32 = CTRL + 0x34; // the save's block test
pub const FORM_ID_FOUND: u32 = CTRL + 0x38; // the load form id's found byte
pub const HELD_ANSWER: u32 = CTRL + 0x58; // the process's held object
/// The globals the idle runtime reads: the data handler, the model loader, the save and load
/// game, the diagnostics setting, the player, the pipboy query, the vat's object, the time
/// scale, the saved sequence's keys and the form type descriptors.
pub const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The data handler's list of animation objects and a list node's size.
const HANDLER_ANIM_OBJECTS: u32 = 0x1a0;
const NODE_SIZE: u32 = 8;
pub const MODEL_LOADER: u32 = 0x011c_3b3c;
pub const GATE_OBJECT: u32 = 0x011c_3ea4;
pub const SAVE_GAME_OBJECT: u32 = 0x011d_e45c;
pub const DIAGNOSTICS_OBJECT: u32 = 0x011d_e4e8;
pub const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
pub const CURRENT_OBJECT: u32 = 0x011d_f1a8;
pub const ENABLED_FLAG: u32 = 0x011d_fa19;
pub const FLAG_OBJECT_GLOBAL: u32 = 0x011e_07a8;
pub const REF_COUNT: u32 = 0x011f_4400;
pub const SHADOW_SCENE_ARRAY: u32 = 0x011f_91c8;
pub const TIME_SCALE_OBJECT: u32 = 0x011f_6394;
pub const VATS_OBJECT: u32 = 0x011f_2250;
pub const SAVED_SEQUENCE_KEY: u32 = 0x011c_61bc;
pub const SAVED_SEQUENCE_LOOKUP: u32 = 0x011c_61c0;
/// The vtables the idle runtime's objects carry, at their true addresses: the `AnimIdle`'s
/// (`0101dcd8`: the scalar deleting destructor this batch owns, then the destructor), the
/// `NiRefObject`'s (`0101dce4`), the `AnimSequenceBase`'s and the palette's, read from the
/// executable.
pub const VTABLE_ANIM_IDLE: u32 = 0x0101_dcd8;
pub const VTABLE_REF_OBJECT: u32 = 0x0101_dce4;
/// The page holding the vtables, the source file name and the path format strings.
pub const RDATA_D000: u32 = 0x0101_d000;
/// The stand-in vtables' base: past `.text`, one function per slot.
pub const VT_FN: u32 = 0x00ff_2000;
/// The `NiRefObject`'s destructor slot (the release's last vcall when the count reaches 0).
pub const REF_OBJECT_DESTRUCTOR: u32 = 0x00cf_cc20;
/// The imports the reference counts go through.
pub const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
pub const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The zero vector the accumulators reset to (the executable's `011f426c`).
pub const ZERO_VECTOR: u32 = 0x011f_426c;

/// What every test adds: the families the idle functions reach and the stand-ins' addresses.
pub trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&animation::ANIMATION)
            .family(&crt::CRT)
            .family(&dispatch::DISPATCH)
            .family(&draw_f::DRAW_F)
            .family(&leaf::LEAVES)
            .goes_by_address(&[0x0040_37b0, 0x0040_37d0])
            // The getter `operator delete` frees through, which the typed one does in place, and
            // the list step `0057cbe0`, which the dispatch family's find walks in place.
            .ignore_calls(&[MEMORY_MANAGER_GETTER, 0x0057_cbe0])
    }
}

/// The cell_refs family's members the idle runtime's modules call with `typed_call!`: the world
/// stands in for the model loader's loads (`004471c0`, `00445200`), members of that family, so its
/// callees go by address.
const CELL_REFS_CALLEES: &[u32] = &[
    0x0040_3550,
    0x0043_b1d0,
    0x0043_bac0,
    0x0043_be10,
    0x0043_c490,
    0x0044_71c0,
    0x0044_afe0,
    0x0044_b030,
    0x0044_b070,
    0x0044_f560,
    0x0045_a5e0,
    0x0053_7bd0,
];

/// The forms family's members the idle runtime's modules call with `typed_call!`.
const FORMS_CALLEES: &[u32] = &[
    0x0044_a670,
    0x0045_6610,
    0x0046_fd50,
    0x0047_aab0,
    0x0047_b470,
    0x0047_d3b0,
    0x0048_39c0,
    0x0048_7f50,
    0x0048_ef40,
    0x0049_37a0,
    0x0049_37c0,
    0x0049_37e0,
    0x0049_3830,
    0x0049_38c0,
    0x0049_c5d0,
    0x004b_07b0,
    0x004b_07e0,
    0x004b_c280,
    0x004d_8a00,
    0x004e_e9f0,
    0x004f_5d90,
    0x004f_d3c0,
    0x0050_7b00,
    0x0050_8100,
    0x0050_8d90,
    0x0052_ce40,
    0x0059_8040,
    0x005e_39b0,
    0x005f_4d60,
    0x005f_5f80,
    0x005f_f770,
    0x0085_79b0,
    0x0085_79e0,
    0x0085_7a10,
    0x0085_7bd0,
    0x0085_f010,
    0x0086_2110,
];

/// The families the idle runtime's modules name in their `typed_call!`s, beyond
/// [`Common::common`]'s.
pub trait Runtime {
    fn runtime(self) -> Diff;
    /// [`Runtime::runtime`] for the save tests, whose world stands in for the save game's
    /// forms members (`00857a10`, `00857aa0`, `00862110`): the forms family's callees go by
    /// address instead.
    fn save_runtime(self) -> Diff;
}

fn runtime_beside_forms(diff: Diff) -> Diff {
    diff.common()
        .family(&AI)
        .family(&AI_QUERIES)
        .goes_by_address(CELL_REFS_CALLEES)
        .family(&distant_terrain::DISTANT_TERRAIN)
        .family(&DRAW)
        .family(&EXTRA_DATA)
        .family(&GAME_UPDATE)
        .family(&engine_typed::interface::INTERFACE)
        .family(&MULTIBOUND)
        .family_with_doubles(&SCENE)
        .family(&SCENE_NODE)
}

impl Runtime for Diff {
    fn runtime(self) -> Diff {
        runtime_beside_forms(self).family(&FORMS)
    }

    fn save_runtime(self) -> Diff {
        runtime_beside_forms(self).goes_by_address(FORMS_CALLEES)
    }
}

/// Logs one stand-in call: the address's low word, the argument count, then each word.
pub fn log_call(e: &mut Engine, addr: u32, a: &[u32]) {
    log(e, addr & 0xffff, a.len() as u32);
    for (i, w) in (0u32..).zip(a) {
        log(e, (addr & 0xffff) + 0x10 + i, *w);
    }
}

/// The pages and globals the idle runtime reads: the log and control cells, the pool's page and
/// the settings beside it, the reference counts, the queue and thread globals, the shadow
/// scene's array, the type descriptors, the executable's zero vector, float and double
/// constants, the vtables and the import table.
pub fn idle_world(e: &mut Engine) {
    world(e);
    for (page, size) in [
        (RDATA_D000, 0x1000),
        (0x0101_2000, 0x1000),
        (0x0101_5000, 0x1000),
        (0x0101_1000, 0x1000),
        (0x0101_6000, 0x1000),
        (0x0101_7000, 0x1000),
        (0x0101_a000, 0x1000),
        (0x0117_f000, 0x1000),
        (0x0118_3000, 0x1000),
        (0x0118_6000, 0x1000),
        (0x011a_9000, 0x1000),
        (0x011c_3000, 0x1000),
        (0x011c_6000, 0x1000),
        (0x011c_7000, 0x1000),
        (0x011d_8000, 0x1000),
        (0x0119_7000, 0x3000),
        (0x011d_d000, 0x3000),
        (0x011e_0000, 0x4000),
        (0x011f_2000, 0x1000),
        (0x011f_3000, 0x2000),
        (0x011f_6000, 0x1000),
        (0x011f_9000, 0x1000),
        (0x0120_2000, 0x1000),
        (0x0123_4000, 0x1000),
        (0x0102_3000, 0x2000),
        (0x0109_b000, 0x1000),
        (0x00fd_f000, 0x1000),
    ] {
        e.map(page, size);
    }
    // The executable's data the typed code reads: the vtables (the `AnimIdle`'s two slots and
    // the `NiRefObject`'s), the zero vector, the float and double constants: the unset float
    // (`01015f5c`), the negative FLT_MAX double (`010241b0`) the sequence update's unset tests
    // read, and the 1000.0 the time scales' milliseconds divide by (`01017b70`).
    words(e, VTABLE_ANIM_IDLE, &[0x0049_6980, REF_OBJECT_DESTRUCTOR]);
    words(e, VTABLE_REF_OBJECT, &[0x0049_68e0, REF_OBJECT_DESTRUCTOR]);
    words(e, ZERO_VECTOR, &[0, 0, 0]);
    e.mem.set_u32(0x0101_5f5c, 0xff7f_ffff);
    e.mem.set_f32(0x0102_3850, f32::MAX);
    e.mem.set_u32(0x0109_b220, 0);
    e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
    e.mem.set_f64(0x0101_7b70, 1000.0);
    // The import table: each slot its own address, so the indirect calls land on the
    // registered stand-ins below.
    for slot in (0x00fd_f000..0x00fd_f200).step_by(4) {
        e.mem.set_u32(slot, slot);
    }
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
    // The Gamebryo heap the sized frees go through (`011f6080`): a word to an allocator whose
    // vtable's +4 and +8 answer the allocate and the free, each logged.
    let vtable = e.mem.alloc(0xc);
    e.mem.set_u32(vtable + 4, 0x00ff_e100);
    e.mem.set_u32(vtable + 8, 0x00ff_e104);
    let allocator = e.mem.alloc(4);
    e.mem.set_u32(allocator, vtable);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(0x011f_6080, holder);
    e.register(0x00ff_e100, |e, a| {
        log(e, 0xe100, e.mem.u32(a[1]));
        ret(e.mem.alloc(e.mem.u32(a[1])))
    });
    e.register(0x00ff_e104, |e, a| {
        log(e, 0xe104, a[1]);
        log(e, 0xe105, a[3]);
        ret(0)
    });
    // The globals the typed code names: the data handler, the model loader, the save and load
    // game, the diagnostics setting, the player, the thread gate's object and word, the queue,
    // the reference count, the shadow scene's node, the type descriptors' pointers.
    let data_handler = e.mem.alloc(HANDLER_ANIM_OBJECTS + NODE_SIZE);
    e.mem.set_u32(DATA_HANDLER, data_handler);
    e.mem.set_u32(MODEL_LOADER, 0x0123_4570);
    e.mem.set_u32(SAVE_GAME_OBJECT, 0x0123_4580);
    e.mem.set_u32(DIAGNOSTICS_OBJECT, 0x0123_4590);
    e.mem.set_u32(PLAYER_SINGLETON, 0x0123_45a0);
    e.mem.set_u32(GATE_OBJECT, 0x0123_45b0);
    e.mem.set_u32(TIME_SCALE_OBJECT, 0x0123_45c0);
    e.mem.set_u32(VATS_OBJECT, 0x0123_45d0);
    e.mem.set_u32(SAVED_SEQUENCE_KEY, 0x0123_45e0);
    e.mem.set_u32(SAVED_SEQUENCE_LOOKUP, 0x0123_45f0);
    e.mem.set_u32(CURRENT_OBJECT, 0x0123_4600);
    e.mem.set_u32(0x011d_ea0c, 0x0123_4610);
    e.mem.set_u32(0x0123_4610 + 0x10, 0x22);
    // The `AnimIdle` vtable page's format strings and the source file name: addresses only,
    // nothing reads their bytes.
}

/// The stand-ins the idle runtime's functions hand their work to, beyond the world's: each logs
/// its call and reads its answer from the control cells. The registered answers: the thread
/// test's pieces, the actor's anim action, the loader's and the form's objects, the animation's
/// adds and starts, the save's blocks.
pub fn runtime_stand_ins(e: &mut Engine) {
    const MANAGER_BLEND_IN: u32 = 0x00a2_f800;
    e.register(MANAGER_BLEND_IN, |e, a| {
        log_call(e, MANAGER_BLEND_IN, a);
        ret(1)
    });
    // The thread test's pieces (`0087a730` the queue's test, `0044edb0` the other thread's
    // word, `008c7bc0`'s byte the executable holds at `011dfa18`).
    e.register(0x0087_a730, |e, a| {
        log_call(e, 0x0087_a730, a);
        ret(e.mem.u8(QUEUE_TEST) as u32)
    });
    e.register(0x0044_edb0, |e, a| {
        log_call(e, 0x0044_edb0, a);
        ret(e.mem.u32(OTHER_THREAD_WORD))
    });
    e.mem.set_u8(0x011d_fa18, 0);
    e.mem.set_u8(ENABLED_FLAG, 1);
    e.register(VT_FN + SLOT_PROCESS_SET_ACTION, |e, a| {
        log_call(e, VT_FN + SLOT_PROCESS_SET_ACTION, a);
        e.mem.set_u32(ANIM_ACTION, a[1]);
        ret(0)
    });
    e.register(VT_FN + SLOT_PROCESS_WEAPON_DRAWN, |e, a| {
        log_call(e, VT_FN + SLOT_PROCESS_WEAPON_DRAWN, a);
        ret(e.mem.u32(a[0] + WEAPON_DRAWN))
    });
    for slot in [
        SLOT_PROCESS_ANIMATION,
        SLOT_PROCESS_GROUP,
        SLOT_PROCESS_GROUP_DONE,
    ] {
        e.register_double(VT_FN + slot, move |e, a| {
            log_call(e, VT_FN + slot, a);
            ret(0)
        });
    }
    // The add-on load (`004aeed0`).
    e.register(0x004a_eed0, |e, a| {
        log_call(e, 0x004a_eed0, a);
        ret(e.mem.u32(ADD_ON_ANSWER))
    });
    // The model loader's loads and drops.
    e.register(0x0044_71c0, |e, a| {
        log_call(e, 0x0044_71c0, a);
        ret(e.mem.u32(LOAD_KF_ANSWER))
    });
    e.register(0x0044_5200, |e, a| {
        log_call(e, 0x0044_5200, a);
        ret(e.mem.u32(LOAD_IDLE_KF_ANSWER))
    });
    // `CancelQueuedAnimIdle` (`004454d0`) and `ReleaseModel` (`00445300`) run on a model loader of
    // their own: its maps of models (+0) and of queued idles (+0x10) log the name and find none
    // (`Find`, slot 8, at 00445327 and 00445522).
    const MODEL_FIND: u32 = 0x00ff_e10c;
    const QUEUED_IDLE_FIND: u32 = 0x00ff_e108;
    const MODELS: u32 = 0;
    const QUEUED_IDLES: u32 = 0x10;
    const FIND_SLOT: u32 = 8;
    let loader = e.mem.alloc(QUEUED_IDLES + 4);
    for (map_at, find) in [(MODELS, MODEL_FIND), (QUEUED_IDLES, QUEUED_IDLE_FIND)] {
        let vtable = e.mem.alloc(FIND_SLOT + 4);
        e.mem.set_u32(vtable + FIND_SLOT, find);
        let map = e.mem.alloc(4);
        e.mem.set_u32(map, vtable);
        e.mem.set_u32(loader + map_at, map);
    }
    e.mem.set_u32(MODEL_LOADER, loader);
    e.register(MODEL_FIND, |e, a| {
        log_call(e, 0x0044_5300, &a[1..2]);
        ret(0)
    });
    e.register(QUEUED_IDLE_FIND, |e, a| {
        log_call(e, 0x0044_54d0, &a[1..2]);
        ret(0)
    });
    // The palette's add and remove and the task queue's attach and detach.
    e.register(0x00a6_e870, |e, a| {
        log_call(e, 0x00a6_e870, a);
        ret(0)
    });
    e.register(0x00a6_e8e0, |e, a| {
        log_call(e, 0x00a6_e8e0, a);
        ret(0)
    });
    e.register(0x0087_ad00, |e, a| {
        log_call(e, 0x0087_ad00, a);
        ret(0)
    });
    e.register(0x0087_ac60, |e, a| {
        log_call(e, 0x0087_ac60, a);
        ret(0)
    });
    // The two-byte strings: the constructor puts the text cell's address in the string, the
    // format names it after the object named, the destructor clears it.
    e.register(0x0040_3970, |e, a| {
        log_call(e, 0x0040_3970, a);
        e.mem.set_u32(a[0], 0x0123_4700);
        ret(0)
    });
    e.register(0x0040_37f0, |e, a| {
        log_call(e, 0x0040_37f0, a);
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x0040_6f60, |e, a| {
        log_call(e, 0x0040_6f60, a);
        e.mem.set_u32(a[0], a[3]);
        ret(0)
    });
    // The log (`005b5e40`): the format, then the arguments.
    e.register(0x005b_5e40, |e, a| {
        for (i, w) in (0u32..).zip(a) {
            log(e, (0x5b5e & 0xff00) | i, *w);
        }
        ret(0)
    });
    // The `NiRefObject`'s destructor slot (the release's last vcall when the count reaches 0).
    e.register(REF_OBJECT_DESTRUCTOR, |e, a| {
        log_call(e, REF_OBJECT_DESTRUCTOR, a);
        ret(0)
    });
}

// The objects the idle runtime's tests build: stand-in vtables, actors with their processes,
// idle forms, animations with their managers and palettes, and the idles themselves.

/// The actor's vtable slot the tests answer: the animation (+0x1e4).
pub const SLOT_ACTOR_ANIMATION: u32 = 0x1e4;
/// The process's slot the anim action getter vcalls (+0x3e4) and the held object's (+0x3e8).
pub const SLOT_PROCESS_ACTION: u32 = 0x3e4;
pub const SLOT_PROCESS_HELD_OBJECT: u32 = 0x3e8;
const SLOT_PROCESS_ANIMATION: u32 = 0x1b8;
const SLOT_PROCESS_SET_ACTION: u32 = 0x3ec;
const SLOT_PROCESS_GROUP: u32 = 0x424;
const SLOT_PROCESS_GROUP_DONE: u32 = 0x428;
const SLOT_PROCESS_WEAPON_DRAWN: u32 = 0x454;
const PROCESS_VTABLE_SIZE: u32 = SLOT_PROCESS_WEAPON_DRAWN + 4;
const WEAPON_DRAWN: u32 = 0x1f0;
/// The name slot of an `NiObjectNET` (+0x14) and a parent's detach child (+0xe8).
pub const SLOT_MODEL_NAME: u32 = 0x14;
pub const SLOT_DETACH_CHILD: u32 = 0xe8;
/// The add-on's kind-of slots (`ShadowSceneNode::RemoveObject` asks).
pub const SLOT_IS_NODE: u32 = 0xc;
pub const SLOT_IS_TRISHAPE: u32 = 0x1c;

/// A stand-in vtable of `slots` bytes at a fresh block, every slot its `VT_FN` answer.
pub fn vtable(e: &mut Engine, slots: u32) -> u32 {
    let vt = e.mem.alloc(slots.max(4));
    for slot in (0..slots).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    vt
}

/// The vtable slots' answers: the actor's animation (the word after its slot at +0x1e8), the
/// process's anim action, a name (the word at +4), a detach, the kind-of tests of an add-on
/// (the node and the tri-shape, both no), and the process's held object, each logged.
pub fn vtable_answers(e: &mut Engine) {
    e.register(VT_FN + SLOT_ACTOR_ANIMATION, |e, a| {
        log_call(e, VT_FN + SLOT_ACTOR_ANIMATION, a);
        ret(e.mem.u32(a[0] + 0x1e8))
    });
    e.register(VT_FN + SLOT_PROCESS_ACTION, |e, a| {
        log_call(e, VT_FN + SLOT_PROCESS_ACTION, a);
        ret(e.mem.u32(ANIM_ACTION))
    });
    e.register(VT_FN + SLOT_MODEL_NAME, |e, a| {
        log_call(e, VT_FN + SLOT_MODEL_NAME, a);
        ret(e.mem.u32(a[0] + 4))
    });
    e.register(VT_FN + SLOT_DETACH_CHILD, |e, a| {
        log_call(e, VT_FN + SLOT_DETACH_CHILD, a);
        ret(0)
    });
    e.register(VT_FN + SLOT_IS_NODE, |e, a| {
        log_call(e, VT_FN + SLOT_IS_NODE, a);
        ret(0)
    });
    e.register(VT_FN + SLOT_IS_TRISHAPE, |e, a| {
        log_call(e, VT_FN + SLOT_IS_TRISHAPE, a);
        ret(0)
    });
    e.register(VT_FN + SLOT_PROCESS_HELD_OBJECT, |e, a| {
        log_call(e, VT_FN + SLOT_PROCESS_HELD_OBJECT, a);
        ret(e.mem.u32(HELD_ANSWER))
    });
}

/// An actor whose vtable answers the animation slot with `animation`, its process at +0x68
/// whose vtable answers the anim action slot.
pub fn actor_at(e: &mut Engine, animation: u32) -> u32 {
    let vt = vtable(e, 0x240);
    let process_vt = vtable(e, PROCESS_VTABLE_SIZE);
    let actor = e.mem.alloc(0x240);
    e.mem.set_u32(actor, vt);
    e.mem.set_u32(actor + 0x1e8, animation);
    let process = e.mem.alloc(0x400);
    e.mem.set_u32(process, process_vt);
    e.mem.set_u32(actor + 0x68, process);
    actor
}

/// The idle form: an embedded name object at +0x18 (its vtable pointer sits at +0x18 itself,
/// the exe's `mov eax,[form+0x18]; mov edx,[eax+0x14]; call edx` with `this = form+0x18`),
/// whose name slot answers with the word at +4.
pub fn idle_form_at(e: &mut Engine, name: u32) -> u32 {
    let vt = vtable(e, 0x20);
    let form = e.mem.alloc(0x40);
    e.mem.set_u32(form + 0x18, vt);
    e.mem.set_u32(form + 0x1c, name);
    form
}

/// A single-sequence entry with the executable's virtual slots.
fn model_sequence(e: &mut Engine, animation: u32, group: u32) -> u32 {
    const SINGLE: u32 = 0x0101_d8c8;
    const SLOTS: &[u32] = &[
        0x0048_efc0,
        0x0048_f010,
        0x0048_f080,
        0x008d_0360,
        0x0048_ef90,
        0x0048_ef90,
        0x0048_efb0,
    ];
    const GROUP: u32 = 0x74;
    const KEY: u32 = 0x10;
    words(e, SINGLE, SLOTS);
    const GROUP_REFS: u32 = 4;
    e.mem.set_u32(group + GROUP_REFS, 2);
    let sequence = block(e, 0x78, &[0, 2]);
    e.mem.set_u32(sequence + GROUP, group);
    let entry = block(e, 8, &[SINGLE, sequence]);
    let key = u32::from(e.mem.u16(group + KEY));
    containers::install_sequence_map(e, animation, &[(key, entry)]);
    sequence
}

fn kf_model_at(e: &mut Engine, group: u32) -> u32 {
    block(e, 0x20, &[0, 0, group, 2, 2])
}

fn installed_model(e: &mut Engine, animation: u32, group: u32) -> u32 {
    const SEQUENCE: u32 = 4;
    let sequence = model_sequence(e, animation, group);
    let kf = kf_model_at(e, group);
    e.mem.set_u32(kf + SEQUENCE, sequence);
    kf
}

/// An `Animation` whose manager at +0xd8 holds the palette at +0x78, for the add-ons' palette
/// adds.
pub fn animation_at(e: &mut Engine) -> u32 {
    let animation = e.mem.alloc(0x13c);
    const ANIM_ROOT: u32 = 8;
    let root = block(e, 0x40, &[]);
    e.mem.set_u32(animation + ANIM_ROOT, root);
    const TES_GLOBAL: u32 = 0x011d_ea10;
    const TES_BYTES: u32 = 0xc0;
    let tes = e.mem.alloc(TES_BYTES);
    e.mem.set_u32(TES_GLOBAL, tes);
    let manager = e.mem.alloc(0x80);
    let palette = e.mem.alloc(0x10);
    e.mem.set_u32(animation + 0xd8, manager);
    e.mem.set_u32(manager + 0x78, palette);
    containers::install_sequence_map(e, animation, &[]);
    animation
}

/// The world the idle tests share: the pages, the stand-ins and the vtable answers, and the
/// constructor's answers left clear (no KF, no animation objects, no add-ons).
pub fn world_for(e: &mut Engine) {
    idle_world(e);
    runtime_stand_ins(e);
    vtable_answers(e);
}

/// The C runtime's exit path, for a test whose flow reaches `atexit`: the lock table's
/// sections (`_lock` and `_unlock` enter and leave one, so `__mtinitlocknum` never runs),
/// the imports the sections go through, the thread's FLS getter (its block's cached
/// `EncodePointer` and `DecodePointer` at +0x1f8 and +0x1fc are nil, so the pointers the
/// exit table stores pass unchanged) and the exit table with the `_msize` its first entry
/// asks.
pub fn exit_path(e: &mut Engine) {
    e.map(0x011c_2000, 0x1000);
    for n in 0..0x24u32 {
        e.mem.set_u32(0x011c_28a8 + 8 * n, 0x0e00_0000 + 0x20 * n);
    }
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
    e.register(0x00fd_f044, |_, _| ret(0x0e7f_0000));
    let block = e.mem.alloc(0x200);
    e.register_double(0x0e7f_0000, move |e, _| {
        log(e, 0x1165, 0);
        ret(block)
    });
    let table = e.mem.alloc(0x80);
    e.mem.set_u32(0x0127_1a8c, table);
    e.mem.set_u32(0x0127_1a88, table);
    e.register(0x00ec_d31f, |e, a| {
        log(e, 0xd31f, a[0]);
        ret(0x80)
    });
}

/// The idle form's and the loader's answers: two animation objects, an add-on and a KF model,
/// each with the counts its releases decrement (above the destructor's slot).
pub fn loaded_world(e: &mut Engine, kf: u32) -> (u32, u32, u32, u32, u32, u32) {
    let vt = vtable(e, 0x20);
    let object_a = e.mem.alloc(0x40);
    let object_b = e.mem.alloc(0x40);
    let add_on = e.mem.alloc(0x20);
    let kf_model = e.mem.alloc(0x20);
    let name = e.mem.alloc(0x10);
    e.mem.set_u32(object_a, vt);
    e.mem.set_u32(object_b, vt);
    e.mem.set_u32(add_on + 4, 2);
    e.mem.set_u32(kf_model + 0xc, 2);
    e.mem.set_u32(kf_model + 0x10, 2);
    e.mem.set_u32(ADD_ON_ANSWER, add_on);
    e.mem.set_u32(LOAD_KF_ANSWER, kf);
    e.mem.set_u32(LOAD_IDLE_KF_ANSWER, kf);
    (object_a, object_b, add_on, kf_model, name, kf)
}

/// The data handler's animation objects, the list `0046fd50` walks: `objects` in order, each of
/// `form` (+0x38, what `0046fdd0` compares).
pub fn hand_out_anim_objects(e: &mut Engine, form: u32, objects: &[u32]) {
    const OBJECT_FORM: u32 = 0x38;
    let mut node = e.mem.u32(DATA_HANDLER) + HANDLER_ANIM_OBJECTS;
    for (index, &object) in objects.iter().enumerate() {
        e.mem.set_u32(object + OBJECT_FORM, form);
        e.mem.set_u32(node, object);
        if index + 1 < objects.len() {
            let next = e.mem.alloc(NODE_SIZE);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

/// An idle whose members are known: the state `flags`, the play type `play`, the sequence
/// `sequence`, the actor `actor`, everything else nil (the unread members stay dirty).
pub fn idle_at(e: &mut Engine, flags: u32, play: u32, sequence: u32, actor: u32) -> u32 {
    let idle = dirty(e, 0x38);
    for at in (0x8..0x38).step_by(4) {
        e.mem.set_u32(idle + at, 0);
    }
    e.mem.set_u32(idle + 0x8, flags);
    e.mem.set_u32(idle + 0xc, play);
    e.mem.set_u32(idle + 0x18, sequence);
    e.mem.set_u32(idle + 0x34, actor);
    idle
}

// The map the animation keeps its sequences in (`pAnimSequenceMap`).
#[path = "typed_animation_idles/sequence_map.rs"]
mod sequence_map;

// The helpers this batch owns: the accumulator reset, the two transform invalidations, the
// map entry's group, the smallest parent value, the manager, the add-on flag and hand-off.
#[path = "typed_animation_idles/helpers.rs"]
mod helpers;

// The clears: the manager's blend interpolators and queued models, the controllers'
// interpolators, the re-aim of the sequences and the blend out of a slot.
#[path = "typed_animation_idles/clear.rs"]
mod clear;

// The idle runtime: `idle`, then `idle_save`, `special`, `clear`, `save_game`, `bs_group` and
// `buffers`, over the world below.
#[path = "typed_animation_idles/idle.rs"]
mod idle;

// The idle's save game and buffer: the size, the state's write and read with the held sequence's
// selector, and the block and buffer forms.
#[path = "typed_animation_idles/idle_save.rs"]
mod idle_save;

#[path = "typed_animation_idles/save_game.rs"]
mod save_game;

#[path = "typed_animation_idles/buffers.rs"]
mod buffers;

// The `BSAnimGroupSequence` wrapper's basics and the animation's small tail.
#[path = "typed_animation_idles/bs_group.rs"]
mod bs_group;

// The special idles: the queue, the replace, the starts, the frees, the sequence
// lookup and the working tests.
#[path = "typed_animation_idles/special.rs"]
mod special;
