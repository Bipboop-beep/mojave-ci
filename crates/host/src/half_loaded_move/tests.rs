//! Tests for `half_loaded_move`.

use super::*;
use engine::units::fallout_ai::actorpackage::actor_package_move_to;
use engine::units::fallout_ai::highprocess_p4::high_process_set_last_seen_location;
use engine::units::fallout_ai::lowprocess::{fn_00907510, low_process_init_load_game_ov2};
use engine::units::fallout_ai::middlehighprocess::middle_high_process_set_target;
use engine::units::fallout_shared::tesobjectrefr_p2::tes_object_refr_set_targeted;
use std::cell::RefCell;
use std::rc::Rc;

/// The saved id in the maintainer's stop (`0x00154145 - 8`), a package target's id and a
/// created package's id.
const SAVED_ID: u32 = 0x0015_413d;
const PACKAGE_TARGET_ID: u32 = 0x0010_2030;
const CREATED_PACKAGE_ID: u32 = 0xff00_0801;
/// The test vtables (every slot an address nothing is registered at, which answers 0,
/// except the slots set below) and the test functions.
const LOW_VTABLE: u32 = 0x00d0_0000;
const HIGH_VTABLE: u32 = 0x00d1_0000;
const ACTOR_VTABLE: u32 = 0x00d2_0000;
const TARGET_VTABLE: u32 = 0x00d3_0000;
const OPEN_SLOTS: u32 = 0x00e0_0000;
const TEST_COPY: u32 = 0x00d8_0004;
const TEST_GET_TARGET: u32 = 0x00d8_0128;
const TEST_IS_A_FOLLOWER: u32 = 0x00d8_0360;
const TEST_RUNNING_PACKAGE: u32 = 0x00d8_0278;
const TEST_CURRENT_PACKAGE: u32 = 0x00d8_022c;
const TEST_LOCATION: u32 = 0x00d8_01f4;
/// The exe's functions on the path, run as translated (or as the exe's own one-liners).
const MOVE_TO_HIGH: u32 = 0x0088_1d30;
const LOW_COPY: u32 = 0x0090_7510;
const MIDDLE_HIGH_SET_TARGET: u32 = 0x0091_ea40;
const SET_TARGETED: u32 = 0x0056_4db0;
const SET_MARKER_RESERVED: u32 = 0x0056_8150;
const GET_FIRST_FREE_MARKER_INDEX: u32 = 0x0056_82c0;
const SET_LAST_SEEN_LOCATION: u32 = 0x008f_6ea0;
const LOW_INIT_LOAD_GAME: u32 = 0x0091_0820;
const PACKAGE_MOVE_TO: u32 = 0x008c_6130;
const STORE_AT_8: u32 = 0x0040_3550;
const OPERATOR_NEW: u32 = 0x0040_1000;
const HIGH_PROCESS_CONSTRUCTOR: u32 = 0x008d_7510;
const ACTOR_PROCESS_GETTER: u32 = 0x008d_8520;
const PROCESS_LEVEL_GETTER: u32 = 0x0045_cd60;
const FLAGS_GETTER: u32 = 0x0044_ddc0;
const REFERENCE_FLOAT_POINTER: u32 = 0x0043_0830;
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RESERVES_TARGET: u32 = 0x0067_8d00;
/// `TESObjectREFR::SetTargeted`'s flag, and the form flag `LoadForm` sets for the whole
/// load (wider than the gap: module documentation).
const TARGETED: u32 = 0x4_0000;
const LOADING_FLAG: u32 = 0x0020_0000;

type Log = Rc<RefCell<Vec<u32>>>;

struct World {
    e: Box<Engine>,
    _log: Log,
    actor: u32,
    old: u32,
    target: u32,
    package: u32,
}

/// An actor whose old low process holds `target_word` at `+0x40` and its current package
/// `package_words` at `+0`, `+8`, `+0x14`; a target reference with flags; the move to high
/// with the low level's copy, `SetTarget`, `SetLastSeenLocation`, the follower check (the
/// actor is a follower) and the second pass's low `InitLoadGame` translated; every other
/// call answers 0. `fix` installs the row (else the move to high is the translation's).
fn world(fix: bool, target_word: u32, package_words: [u32; 3]) -> World {
    let mut e = Box::new(Engine::new());
    e.call_log = Some(Vec::new());
    let log: Log = Rc::default();
    let open = log.clone();
    e.on_open = Some(Rc::new(RefCell::new(
        move |_: &mut Engine, addr: u32, _: &[u32]| {
            open.borrow_mut().push(addr);
            Some(Ret::default())
        },
    )));
    // Every translated callee answers 0, as an untranslated one does, except the path's functions
    // registered below (they replace these).
    let mut translated = Vec::new();
    engine::units::funcs(&mut translated);
    // The one-word list and field readers the path walks with stay translated.
    const KEPT: [u32; 6] = [
        0x0082_56d0,
        0x0068_15c0,
        0x0072_6070,
        0x0044_ddc0,
        0x008d_6f30,
        0x007a_f430,
    ];
    for (addr, function) in translated {
        if KEPT.contains(&addr) {
            e.register(addr, function);
        } else {
            e.register(addr, |_, _| Ret::default());
        }
    }
    e.map(0x0100_0000, 0x4_0000);
    e.map(0x011c_0000, 0x6_0000);
    // The save/load game, the save/load record, the player and the data handler: blank
    // objects (their flags read as clear).
    for global in [0x011d_df38u32, 0x011d_e45c, 0x011d_ea3c, 0x011c_3f2c] {
        let object = e.mem.alloc(0x1000);
        e.mem.set_u32(object, ACTOR_VTABLE);
        e.mem.set_u32(global, object);
    }
    for vtable in [LOW_VTABLE, HIGH_VTABLE, ACTOR_VTABLE, TARGET_VTABLE] {
        e.map(vtable, 0x1000);
        for slot in (0..0x1000).step_by(4) {
            e.mem.set_u32(vtable + slot, OPEN_SLOTS + slot);
        }
    }
    if fix {
        install(&mut e);
    } else {
        e.register(MOVE_TO_HIGH, |e, a| {
            fn_00881d30(e, Ptr::new(a[0])).into_ret()
        });
    }
    e.register(LOW_COPY, |e, a| {
        fn_00907510(e, Ptr::new(a[0]), Ptr::new(a[1]));
        Ret::default()
    });
    // `BaseProcess::Copy` of a low process into a high one: only the low level copies.
    e.register(TEST_COPY, |e, a| e.call(LOW_COPY, &args![a[0], a[1]]));
    e.register(MIDDLE_HIGH_SET_TARGET, |e, a| {
        middle_high_process_set_target(e, Ptr::new(a[0]), a[1]);
        Ret::default()
    });
    let marks = log.clone();
    e.register_double(SET_TARGETED, move |e, a| {
        marks.borrow_mut().push(SET_TARGETED);
        tes_object_refr_set_targeted(e, Ptr::new(a[0]), a[1] as u8);
        Ret::default()
    });
    e.register(SET_LAST_SEEN_LOCATION, |e, a| {
        high_process_set_last_seen_location(e, Ptr::new(a[0]));
        Ret::default()
    });
    e.register(LOW_INIT_LOAD_GAME, |e, a| {
        low_process_init_load_game_ov2(e, Ptr::new(a[0]), a[1]);
        Ret::default()
    });
    e.register(PACKAGE_MOVE_TO, |e, a| {
        actor_package_move_to(e, Ptr::new(a[0]), Ptr::new(a[1]));
        Ret::default()
    });
    e.register(STORE_AT_8, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register(FLAGS_GETTER, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(HIGH_PROCESS_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], HIGH_VTABLE);
        e.mem.set_u32(a[0] + 0x1a8, u32::MAX);
        a[0].into_ret()
    });
    e.register(ACTOR_PROCESS_GETTER, |e, a| {
        e.mem.u32(a[0] + ACTOR_PROCESS).into_ret()
    });
    e.register(PROCESS_LEVEL_GETTER, |e, a| {
        e.mem.u32(a[0] + PROCESS_LEVEL).into_ret()
    });
    let one = e.mem.alloc(4);
    e.mem.set_f32(one, 1.0);
    e.register_double(REFERENCE_FLOAT_POINTER, move |_, _| one.into_ret());
    e.register(DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register(RESERVES_TARGET, |_, _| 1u32.into_ret());
    for (slot, function) in [
        (4, TEST_COPY),
        (0x48, SET_LAST_SEEN_LOCATION),
        (0x12c, MIDDLE_HIGH_SET_TARGET),
        (0x128, TEST_GET_TARGET),
        (0x360, TEST_IS_A_FOLLOWER),
        (0x278, TEST_RUNNING_PACKAGE),
        (0x22c, TEST_CURRENT_PACKAGE),
        (0x55c, LOW_INIT_LOAD_GAME),
    ] {
        e.mem.set_u32(HIGH_VTABLE + slot, function);
    }
    e.register(TEST_GET_TARGET, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register(TEST_IS_A_FOLLOWER, |_, _| 1u32.into_ret());
    e.register(TEST_RUNNING_PACKAGE, |_, a| (a[0] + 4).into_ret());
    let reserving = e.mem.alloc(0x20);
    e.mem.set_u32(reserving, ACTOR_VTABLE);
    e.register_double(TEST_CURRENT_PACKAGE, move |_, _| reserving.into_ret());
    let target = e.mem.alloc(0x40);
    e.mem.set_u32(target, TARGET_VTABLE);
    e.mem.set_u32(target + 8, 0x10);
    e.mem.set_u32(TARGET_VTABLE + 0x1f4, TEST_LOCATION);
    // The actor's position too (the move asks for it on the way).
    e.mem.set_u32(ACTOR_VTABLE + 0x1f4, TEST_LOCATION);
    let location = e.mem.alloc(12);
    e.register_double(TEST_LOCATION, move |_, _| location.into_ret());
    e.register_double(LOOKUP_FORM_BY_ID, move |_, a| {
        (if a[0] == SAVED_ID { target } else { 0 }).into_ret()
    });
    let actor = e.mem.alloc(0x200);
    e.mem.set_u32(actor, ACTOR_VTABLE);
    e.mem.set_u32(actor + 8, LOADING_FLAG);
    // Its base form, a blank object of the open vtable.
    let form = e.mem.alloc(0x100);
    e.mem.set_u32(form, ACTOR_VTABLE);
    e.mem.set_u32(actor + 0x20, form);
    // Its parent cell, a blank object (an interior: no worldspace).
    let cell = e.mem.alloc(0x200);
    e.mem.set_u32(cell, ACTOR_VTABLE);
    e.mem.set_u32(actor + 0x40, cell);
    let old = e.mem.alloc(0x400);
    e.mem.set_u32(old, LOW_VTABLE);
    e.mem.set_u32(old + PROCESS_LEVEL, 3);
    e.mem.set_u32(old + 0x40, target_word);
    let package = old + 4;
    e.mem.set_u32(package, package_words[0]);
    e.mem.set_u32(package + PACKAGE_TARGET, package_words[1]);
    e.mem.set_u32(package + PACKAGE_FLAGS, package_words[2]);
    e.mem.set_u32(actor + ACTOR_PROCESS, old);
    World {
        e,
        _log: log,
        actor,
        old,
        target,
        package,
    }
}

impl World {
    fn process(&self) -> u32 {
        self.e.mem.u32(self.actor + ACTOR_PROCESS)
    }
    fn count(&self, addr: u32) -> usize {
        let log = self.e.call_log.as_ref().expect("the call log");
        log.iter().filter(|c| c.0 == addr).count()
    }
    /// The move to high as the loading thread's `SetAnimation` makes it.
    fn move_to_high(&mut self) {
        let actor = self.actor;
        let e = &mut self.e;
        if let Err(stop) = catch_unwind(AssertUnwindSafe(|| e.call(MOVE_TO_HIGH, &args![actor]))) {
            // Where it stopped, for a reader of a failing test.
            let stack: Vec<String> = e.call_stack.iter().map(|a| format!("{a:08x}")).collect();
            let last: Vec<String> = e
                .call_log
                .as_ref()
                .map(|log| {
                    log.iter()
                        .rev()
                        .take(10)
                        .map(|c| format!("{:08x}", c.0))
                        .collect()
                })
                .unwrap_or_default();
            eprintln!(
                "the move stopped in {}, after {}",
                stack.join(" < "),
                last.join(" < ")
            );
            e.call_stack.clear();
            resume_unwind(stop);
        }
    }
    /// The second pass on the actor: the gap closes, then the low level's `InitLoadGame` on the
    /// process (the game runs the high and middle-high steps around it: see the test below).
    fn second_pass(&mut self) {
        let actor = self.actor;
        initialising(&mut self.e, actor);
        let process = self.process();
        self.e.vcall(process, 0x55c, &args![0u32]);
    }
}

fn stop_text(stop: Box<dyn std::any::Any + Send>) -> String {
    stop.downcast_ref::<String>()
        .cloned()
        .or_else(|| stop.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

#[test]
fn vanilla_the_move_in_the_gap_follows_the_saved_target_and_stops() {
    let mut w = world(false, SAVED_ID, [0, 0, 0]);
    let actor = w.actor;
    loaded(&w.e, actor);
    let stop = catch_unwind(AssertUnwindSafe(|| w.move_to_high())).unwrap_err();
    let text = stop_text(stop);
    assert!(text.contains("00154145"), "{text}");
    gaps().remove(&(w.e.kernel.id(), actor));
}

#[test]
fn the_move_in_the_gap_leaves_the_target_to_the_second_pass() {
    let mut w = world(true, SAVED_ID, [0, 0, 0]);
    let actor = w.actor;
    loaded(&w.e, actor);
    w.move_to_high();
    let new = w.process();
    assert_ne!(new, w.old);
    // The move saw no target: nothing marked, located or reserved through the id; the old
    // process keeps nothing; the new one holds the id for the second pass.
    assert_eq!(w.count(SET_TARGETED), 0);
    assert_eq!(w.count(SET_MARKER_RESERVED), 0);
    assert_eq!(w.e.mem.u32(w.old + 0x40), 0);
    assert_eq!(w.e.mem.u32(new + 0x40), SAVED_ID);
    w.second_pass();
    // Resolved, marked once, its marker reserved once: in this world, whose second pass is the
    // low level's step alone. The game's chain for a high process runs the high, then the
    // middle-high, then the low step, and the middle-high one reserves the marker again (the
    // same reservation: harmless), so "once" is this world's count, not the game's.
    assert_eq!(w.e.mem.u32(new + 0x40), w.target);
    assert_eq!(w.count(SET_TARGETED), 1);
    assert_eq!(w.e.mem.u32(w.target + 8), 0x10 | TARGETED);
    assert_eq!(w.count(GET_FIRST_FREE_MARKER_INDEX), 1);
    assert_eq!(w.count(SET_MARKER_RESERVED), 1);
    assert!(!gaps().contains_key(&(w.e.kernel.id(), actor)));
}

#[test]
fn a_move_before_the_ids_are_written_is_the_translations() {
    // `LoadGame`'s own level change: the flag set, the gap not open, a real target.
    for fix in [false, true] {
        let mut w = world(fix, 0, [0, 0, 0]);
        let (target, old) = (w.target, w.old);
        w.e.mem.set_u32(old + 0x40, target);
        w.move_to_high();
        let new = w.process();
        assert_eq!(w.e.mem.u32(new + 0x40), target, "fix {fix}");
        assert_eq!(w.count(SET_TARGETED), 1, "fix {fix}");
        assert_eq!(w.e.mem.u32(target + 8), 0x10 | TARGETED, "fix {fix}");
        assert_eq!(w.count(SET_MARKER_RESERVED), 1, "fix {fix}");
    }
}

#[test]
fn a_created_package_and_its_target_go_with_the_package() {
    let mut w = world(
        true,
        0,
        [CREATED_PACKAGE_ID, PACKAGE_TARGET_ID, PACKAGE_STILL_AN_ID],
    );
    let actor = w.actor;
    loaded(&w.e, actor);
    w.move_to_high();
    let package = w.process() + 4;
    assert_eq!(w.e.mem.u32(package), CREATED_PACKAGE_ID);
    assert_eq!(w.e.mem.u32(package + PACKAGE_TARGET), PACKAGE_TARGET_ID);
    assert_eq!(
        w.e.mem.u32(package + PACKAGE_FLAGS) & PACKAGE_STILL_AN_ID,
        PACKAGE_STILL_AN_ID
    );
    assert_eq!(w.e.mem.u32(w.package), 0);
    assert_eq!(w.e.mem.u32(w.package + PACKAGE_TARGET), 0);
    initialising(&mut w.e, actor);
}

#[test]
fn fields_the_copy_drops_are_dropped_and_a_move_that_keeps_the_process_keeps_them() {
    let mut w = world(true, SAVED_ID, [0, 0, 0]);
    let (actor, old) = (w.actor, w.old);
    w.e.mem.set_u32(old + 0x44, 0x0012_0001);
    loaded(&w.e, actor);
    // A level change that keeps the process (the actor already at that level).
    level_change(&mut w.e, actor, |e| {
        assert_eq!(e.mem.u32(old + 0x40), 0);
        assert_eq!(e.mem.u32(old + 0x44), 0);
    });
    assert_eq!(w.e.mem.u32(old + 0x40), SAVED_ID);
    assert_eq!(w.e.mem.u32(old + 0x44), 0x0012_0001);
    // The move to high: the low copy takes the target, not +0x44.
    w.move_to_high();
    let new = w.process();
    assert_eq!(w.e.mem.u32(new + 0x40), SAVED_ID);
    assert_eq!(w.e.mem.u32(new + 0x44), 0);
    initialising(&mut w.e, actor);
}

#[test]
fn a_stop_inside_the_move_puts_the_ids_back() {
    let mut w = world(true, SAVED_ID, [0, 0, 0]);
    let (actor, old) = (w.actor, w.old);
    loaded(&w.e, actor);
    let stop = catch_unwind(AssertUnwindSafe(|| {
        level_change(&mut w.e, actor, |_| panic!("a guest exception"))
    }));
    assert!(stop.is_err());
    assert_eq!(w.e.mem.u32(old + 0x40), SAVED_ID);
    // The gap is still open: the next move takes them out again.
    level_change(&mut w.e, actor, |e| assert_eq!(e.mem.u32(old + 0x40), 0));
    initialising(&mut w.e, actor);
}

#[test]
fn the_second_pass_during_the_move_takes_the_ids_back_first() {
    let mut w = world(true, SAVED_ID, [0, 0, 0]);
    let (actor, old) = (w.actor, w.old);
    loaded(&w.e, actor);
    level_change(&mut w.e, actor, |e| {
        initialising(e, actor);
        assert_eq!(e.mem.u32(old + 0x40), SAVED_ID);
        // The pass resolves it here; the move puts nothing back over it.
        e.mem.set_u32(old + 0x40, 0x0000_7000);
    });
    assert_eq!(w.e.mem.u32(old + 0x40), 0x0000_7000);
    assert!(!gaps().contains_key(&(w.e.kernel.id(), actor)));
}

#[test]
fn the_load_and_init_entries_open_and_close_the_gap() {
    let mut w = world(true, 0, [0, 0, 0]);
    let actor = w.actor;
    let key = (w.e.kernel.id(), actor);
    assert!(!gaps().contains_key(&key));
    loaded(&w.e, actor);
    assert!(matches!(gaps().get(&key), Some(Gap::Open)));
    initialising(&mut w.e, actor);
    assert!(!gaps().contains_key(&key));
}

#[test]
fn a_gap_the_second_pass_never_reaches_closes_when_the_pass_ends() {
    let mut w = world(true, 0, [0, 0, 0]);
    let (actor, old, target) = (w.actor, w.old, w.target);
    let key = (w.e.kernel.id(), actor);
    loaded(&w.e, actor);
    // The pass passes over the actor's buffer (its form gone).
    second_pass(&mut w.e, |_| {});
    assert!(!gaps().contains_key(&key));
    // The address is another actor's now, fully loaded, with a real target: nothing parked.
    w.e.mem.set_u32(old + 0x40, target);
    level_change(&mut w.e, actor, |e| {
        assert_eq!(e.mem.u32(old + 0x40), target)
    });
    assert_eq!(w.e.mem.u32(old + 0x40), target);
}

#[test]
fn a_pass_inside_a_pass_closes_only_its_own_gaps() {
    let mut w = world(true, 0, [0, 0, 0]);
    let outer = w.actor;
    let inner = w.e.mem.alloc(0x200);
    let run = w.e.kernel.id();
    loaded(&w.e, outer);
    second_pass(&mut w.e, |e| {
        loaded(e, inner);
        second_pass(e, |_| {});
        assert!(!gaps().contains_key(&(run, inner)));
        // The outer pass has not reached its actor yet.
        assert!(matches!(gaps().get(&(run, outer)), Some(Gap::Open)));
    });
    assert!(!gaps().contains_key(&(run, outer)));
}

#[test]
fn another_threads_gap_stays_open_when_this_threads_pass_ends() {
    let mut w = world(true, 0, [0, 0, 0]);
    let key = (w.e.kernel.id(), w.actor);
    gaps().insert(key, Gap::Open);
    openers().insert(key, (u64::MAX, 0));
    second_pass(&mut w.e, |_| {});
    assert!(matches!(gaps().get(&key), Some(Gap::Open)));
    gaps().remove(&key);
    openers().remove(&key);
}

#[test]
fn a_pass_ending_during_a_move_closes_the_gap_when_the_move_ends() {
    let mut w = world(true, SAVED_ID, [0, 0, 0]);
    let (actor, old) = (w.actor, w.old);
    let key = (w.e.kernel.id(), actor);
    loaded(&w.e, actor);
    level_change(&mut w.e, actor, |e| {
        // The pass that was to close the gap ends while the move runs: the move keeps it.
        second_pass(e, |_| {});
        assert!(matches!(gaps().get(&key), Some(Gap::Moving(_))));
    });
    // The move put the ids back, then the gap closed.
    assert_eq!(w.e.mem.u32(old + 0x40), SAVED_ID);
    assert!(!gaps().contains_key(&key));
}

/// A thread tag no thread has (tags start at 1).
const OTHER_THREAD: u64 = 0;
/// The low process's own load (`+0x554` of the test's low vtable: an open slot).
const LOW_PROCESS_LOAD: u32 = OPEN_SLOTS + PROCESS_LOAD_GAME_SLOT;

fn forget(e: &Engine, actor: u32) {
    let key = (e.kernel.id(), actor);
    gaps().remove(&key);
    openers().remove(&key);
    guards().remove(&key);
}

/// A load buffer whose every one-byte read answers `byte` and whose version (its slot 0)
/// answers `version`.
fn buffer(w: &mut World, byte: u8, version: u32) -> u32 {
    const VERSION: u32 = 0x00d9_0000;
    w.e.register_double(BUFFER_LOAD_DATA, move |e, a| {
        if a[2] == 1 {
            e.mem.set_u8(a[1], byte);
        }
        Ret::default()
    });
    w.e.register_double(VERSION, move |_, _| version.into_ret());
    let vtable = w.e.mem.alloc(0x10);
    w.e.mem.set_u32(vtable, VERSION);
    let buffer = w.e.mem.alloc(0x40);
    w.e.mem.set_u32(buffer, vtable);
    buffer
}

/// The test's scratch processes: the low constructor (`00906dc0`) makes a low process of the
/// test's low vtable.
fn scratch_ready(w: &mut World) {
    w.e.register_double(0x0090_6dc0, |e, a| {
        e.mem.set_u32(a[0], LOW_VTABLE);
        e.mem.set_u32(a[0] + PROCESS_LEVEL, 3);
        a[0].into_ret()
    });
}

/// The `this` of each process load (`+0x554` of the test's vtables) in the call log.
fn process_loads_on(w: &World) -> Vec<u32> {
    let log = w.e.call_log.as_ref().expect("the call log");
    log.iter()
        .filter(|c| c.0 == LOW_PROCESS_LOAD)
        .map(|c| c.1[0])
        .collect()
}

/// The maintainer's crash of 2026-12-01 (walking east of Goodsprings): during the load of a low
/// actor's saved data the actor is moved to high (here by the loading thread itself, inside
/// the reference's load, as `AddReference` does; in the crash by the model loader's thread).
/// The saved low bytes go into a scratch low process, not into the high one: run on the high
/// process, `MiddleHighProcess::LoadGame` took a later byte as its id list's count and added
/// list nodes without end.
#[test]
fn a_move_during_the_load_reads_the_saved_bytes_into_a_scratch_process() {
    let mut w = world(true, 0, [0, 0, 0]);
    let actor = w.actor;
    scratch_ready(&mut w);
    let buffer = buffer(&mut w, 3, 8);
    w.e.register_double(REFERENCE_LOAD_GAME, move |e, _| {
        e.call(MOVE_TO_HIGH, &args![actor]);
        Ret::default()
    });
    mobile_load_game(&mut w.e, actor, buffer);
    let process = w.process();
    assert_eq!(w.e.mem.u32(process), HIGH_VTABLE);
    let loads = process_loads_on(&w);
    assert_eq!(loads.len(), 1, "one process load, on a scratch low process");
    assert_ne!(loads[0], process);
    assert_ne!(loads[0], w.old);
    let key = (w.e.kernel.id(), actor);
    assert!(matches!(gaps().get(&key), Some(Gap::Open)));
    assert!(
        !guards().contains_key(&key),
        "the entry is gone after the load"
    );
    forget(&w.e, actor);
}

/// With no move, the process's own load runs on the saved level's process and the actor's
/// entry is gone after it; a move under way on another thread when the load reaches that step
/// sends the saved bytes to a scratch process instead.
#[test]
fn the_process_load_runs_at_the_saved_level_and_not_during_a_move() {
    let mut w = world(true, 0, [0, 0, 0]);
    let (actor, old) = (w.actor, w.old);
    scratch_ready(&mut w);
    let buffer = buffer(&mut w, 3, 8);
    let key = (w.e.kernel.id(), actor);
    mobile_load_game(&mut w.e, actor, buffer);
    assert_eq!(process_loads_on(&w), [old]);
    assert!(
        !guards().contains_key(&key),
        "the entry is gone after the load"
    );
    forget(&w.e, actor);
    with_guard(key, |g| g.moving = 1);
    mobile_load_game(&mut w.e, actor, buffer);
    let loads = process_loads_on(&w);
    assert_eq!(loads.len(), 2);
    assert_ne!(
        loads[1], old,
        "not the actor's process while a move is under way"
    );
    assert_eq!(w.process(), old);
    forget(&w.e, actor);
}

/// A level change asked for while another thread runs the actor's process load waits for it
/// (the game's `Sleep(0)`) and then runs, so the load's process is not swapped under it.
#[test]
fn a_move_waits_for_another_threads_process_load() {
    let mut w = world(true, 0, [0, 0, 0]);
    let (actor, old) = (w.actor, w.old);
    let key = (w.e.kernel.id(), actor);
    with_guard(key, |g| {
        g.process_loads
            .push((OTHER_THREAD, "the loading thread".to_string()))
    });
    let sleeps = Rc::new(RefCell::new(Vec::new()));
    let s = sleeps.clone();
    w.e.register_double(SLEEP, move |e, a| {
        assert_eq!(a[0], 0, "Sleep(0), as the game's own waits");
        // The process the load works on, at each look.
        s.borrow_mut().push(e.mem.u32(actor + ACTOR_PROCESS));
        if s.borrow().len() == 2 {
            with_guard(key, |g| g.process_loads.clear());
        }
        Ret::default()
    });
    w.move_to_high();
    assert_eq!(*sleeps.borrow(), [old, old]);
    assert_eq!(w.e.mem.u32(w.process()), HIGH_VTABLE);
    let counts = run_counts();
    assert!(counts.get(&key.0).is_some_and(|c| c.waits >= 1));
    drop(counts);
    assert!(
        !guards().contains_key(&key),
        "the entry is gone after the move"
    );
    forget(&w.e, actor);
}

/// At the wait's limit the move goes ahead (said in the log).
#[test]
fn a_move_goes_ahead_at_the_waits_limit() {
    let mut w = world(true, 0, [0, 0, 0]);
    let actor = w.actor;
    let key = (w.e.kernel.id(), actor);
    with_guard(key, |g| {
        g.process_loads
            .push((OTHER_THREAD, "a load that never ends".to_string()))
    });
    guarded_level_change_within(&mut w.e, 0, actor, Duration::from_millis(5));
    assert_eq!(w.e.mem.u32(w.process()), HIGH_VTABLE);
    assert!(w.count(SLEEP) > 0);
    forget(&w.e, actor);
}

/// A load buffer that hands out `data` in order (its read position at +0xc, the bytes'
/// address at +4), version 0.
fn stream(w: &mut World, data: &[u8]) -> u32 {
    const VERSION_0: u32 = 0x00d9_0100;
    let bytes = w.e.mem.alloc(data.len() as u32);
    for (i, b) in data.iter().enumerate() {
        w.e.mem.set_u8(bytes + i as u32, *b);
    }
    w.e.register_double(VERSION_0, |_, _| 0u32.into_ret());
    let vtable = w.e.mem.alloc(0x10);
    w.e.mem.set_u32(vtable, VERSION_0);
    let buffer = w.e.mem.alloc(0x40);
    w.e.mem.set_u32(buffer, vtable);
    w.e.mem.set_u32(buffer + 4, bytes);
    w.e.register_double(BUFFER_LOAD_DATA, |e, a| {
        let (buffer, to, size) = (a[0], a[1], a[2]);
        let at = e.mem.u32(buffer + 0xc);
        let bytes = e.mem.u32(buffer + 4);
        for i in 0..size {
            let b = e.mem.u8(bytes + at + i);
            e.mem.set_u8(to + i, b);
        }
        e.mem.set_u32(buffer + 0xc, at + size);
        Ret::default()
    });
    buffer
}

/// Each level's test class in the next-read test (high, middle-high, middle-low, low): its
/// vtable and its `+0x554` load, which reads a count of bytes no other class's load reads.
const CLASS_VTABLES: [u32; 4] = [HIGH_VTABLE, 0x00d4_0000, 0x00d5_0000, LOW_VTABLE];
const CLASS_LOADS: [u32; 4] = [0x00d9_0400, 0x00d9_0500, 0x00d9_0600, 0x00d9_0700];
const CLASS_READS: [u32; 4] = [7, 5, 2, 3];
/// Each level's size and constructor in FalloutNV.exe (`009320e0`'s cases: high, middle-high,
/// middle-low, low), written out here and not read from [`PROCESS_MAKERS`], so a table entry
/// at the wrong level makes the wrong class or a block of the wrong size.
const CLASS_MAKERS: [(u32, u32); 4] = [
    (0x46c, 0x008d_7510),
    (0x25c, 0x0091_3fe0),
    (200, 0x0092_c950),
    (0xb4, 0x0090_6dc0),
];

/// How the next-read test's actor is moved during its load: not at all, its process swapped
/// for one of another level inside the reference's load (what any move leaves), or moved to
/// high there by its own thread (the row's guarded level change, as `AddReference` does).
#[derive(Clone, Copy, Debug)]
enum Moved {
    No,
    Swapped,
    ToHigh,
}

/// What the next-read test saw: the next byte read after the load, the `this` of each process
/// load with its vtable, each block `operator new` gave with its size, the actor's process
/// before and after the load, and whether the actor's entry was gone after it.
struct NextRead {
    next: u8,
    loads: Vec<(u32, u32)>,
    blocks: Vec<(u32, u32)>,
    old: u32,
    now: u32,
    gone: bool,
}

/// The next byte a caller reads after the row's `LoadGame` (as `Actor::LoadGame` does right
/// after `00932a00`) for an actor saved at level `saved` whose process is at that level when
/// the load starts, moved during it as `moved` says. Each level's maker (`009320e0`'s
/// constructor, [`CLASS_MAKERS`]) is a stub that makes that level's test class, and each
/// class's load a stub reading its own count; each block `operator new` gives is kept with its
/// size. That each real class's load reads as many bytes
/// into a fresh scratch as into the actor's own process is by reading: their reads depend only
/// on the buffer's version and change flags ([`scratch_process_load`]).
fn next_read(saved: usize, moved: Moved) -> NextRead {
    let mut w = world(true, 0, [0, 0, 0]);
    let (actor, old) = (w.actor, w.old);
    let loads: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
    for level in 0..4 {
        let (vtable, load) = (CLASS_VTABLES[level], CLASS_LOADS[level]);
        let reads = CLASS_READS[level];
        if ![HIGH_VTABLE, LOW_VTABLE].contains(&vtable) {
            w.e.map(vtable, 0x1000);
            for slot in (0..0x1000).step_by(4) {
                w.e.mem.set_u32(vtable + slot, OPEN_SLOTS + slot);
            }
        }
        w.e.mem.set_u32(vtable + PROCESS_LOAD_GAME_SLOT, load);
        let seen = loads.clone();
        w.e.register_double(load, move |e, a| {
            seen.borrow_mut().push((a[0], e.mem.u32(a[0])));
            let into = e.mem.alloc(16);
            e.call(BUFFER_LOAD_DATA, &args![a[1], into, reads]);
            Ret::default()
        });
        let level_word = level as u32;
        w.e.register_double(CLASS_MAKERS[level].1, move |e, a| {
            e.mem.set_u32(a[0], vtable);
            e.mem.set_u32(a[0] + PROCESS_LEVEL, level_word);
            if level_word == 0 {
                // As the world's high constructor.
                e.mem.set_u32(a[0] + 0x1a8, u32::MAX);
            }
            a[0].into_ret()
        });
    }
    let blocks: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
    let made = blocks.clone();
    w.e.register_double(OPERATOR_NEW, move |e, a| {
        let block = e.mem.alloc(a[0]);
        made.borrow_mut().push((block, a[0]));
        block.into_ret()
    });
    w.e.mem.set_u32(old, CLASS_VTABLES[saved]);
    w.e.mem.set_u32(old + PROCESS_LEVEL, saved as u32);
    let data: Vec<u8> = std::iter::once(saved as u8).chain(10..90).collect();
    let buffer = stream(&mut w, &data);
    match moved {
        Moved::No => {}
        Moved::Swapped => {
            let other = (saved + 2) % 4;
            let new = w.e.mem.alloc(0x400);
            w.e.mem.set_u32(new, CLASS_VTABLES[other]);
            w.e.mem.set_u32(new + PROCESS_LEVEL, other as u32);
            w.e.register_double(REFERENCE_LOAD_GAME, move |e, _| {
                e.mem.set_u32(actor + ACTOR_PROCESS, new);
                Ret::default()
            });
        }
        Moved::ToHigh => {
            w.e.register_double(REFERENCE_LOAD_GAME, move |e, _| {
                e.call(MOVE_TO_HIGH, &args![actor]);
                Ret::default()
            });
        }
    }
    mobile_load_game(&mut w.e, actor, buffer);
    let gone = !guards().contains_key(&(w.e.kernel.id(), actor));
    let cell = w.e.mem.alloc(4);
    w.e.call(BUFFER_LOAD_DATA, &args![buffer, cell, 1u32]);
    let next = w.e.mem.u8(cell);
    let now = w.process();
    forget(&w.e, actor);
    let loads = loads.borrow().clone();
    let blocks = blocks.borrow().clone();
    NextRead {
        next,
        loads,
        blocks,
        old,
        now,
        gone,
    }
}

/// The main proof of the scratch load, for an actor saved at each of the four levels: after a
/// move during the load the saved bytes go to one process load, on a scratch of the saved class
/// (neither the actor's old process nor its new one), and the next read of the actor's record
/// gets the same byte as after an unmoved load. The classes' loads read different counts, so a
/// scratch of another class (a maker at the wrong level) leaves the next read elsewhere.
#[test]
fn after_a_move_during_the_load_the_next_read_is_where_an_unmoved_load_leaves_it() {
    let mut starts = Vec::new();
    for saved in 0..4 {
        let unmoved = next_read(saved, Moved::No);
        assert!(unmoved.gone, "the entry is gone after an ordinary load");
        assert_eq!(unmoved.now, unmoved.old, "level {saved}");
        assert_eq!(
            unmoved.loads,
            [(unmoved.old, CLASS_VTABLES[saved])],
            "level {saved}: the actor's own process loads"
        );
        // Where the process load began: the same for every class.
        starts.push(u32::from(unmoved.next) - CLASS_READS[saved]);
        let ways: &[Moved] = if saved == 3 {
            &[Moved::Swapped, Moved::ToHigh]
        } else {
            &[Moved::Swapped]
        };
        for &how in ways {
            let moved = next_read(saved, how);
            assert!(moved.gone, "level {saved}, {how:?}");
            assert_ne!(moved.now, moved.old, "level {saved}, {how:?}: moved");
            assert_eq!(moved.loads.len(), 1, "level {saved}, {how:?}: one load");
            let (scratch, vtable) = moved.loads[0];
            assert_eq!(
                vtable, CLASS_VTABLES[saved],
                "level {saved}, {how:?}: a scratch of the saved class"
            );
            assert!(
                scratch != moved.old && scratch != moved.now,
                "level {saved}, {how:?}: not the actor's process"
            );
            assert!(
                moved.blocks.contains(&(scratch, CLASS_MAKERS[saved].0)),
                "level {saved}, {how:?}: a block of the saved class's size {:x?}",
                moved.blocks
            );
            assert_eq!(moved.next, unmoved.next, "level {saved}, {how:?}");
        }
    }
    assert!(starts.windows(2).all(|p| p[0] == p[1]), "{starts:?}");
}

/// A new load of an actor closes the gap its last load left open: the moves inside it are no
/// gap's (they follow nothing parked).
#[test]
fn a_new_load_closes_the_gap_an_earlier_one_left_open() {
    let mut w = world(true, 0, [0, 0, 0]);
    let actor = w.actor;
    let key = (w.e.kernel.id(), actor);
    loaded(&w.e, actor);
    let buffer = buffer(&mut w, 3, 0);
    w.e.register_double(REFERENCE_LOAD_GAME, move |_, _| {
        assert!(!gaps().contains_key(&key));
        assert!(!openers().contains_key(&key));
        Ret::default()
    });
    mobile_load_game(&mut w.e, actor, buffer);
    // Its own gap, opened when it returned.
    assert!(matches!(gaps().get(&key), Some(Gap::Open)));
    forget(&w.e, actor);
}

/// The row's `LoadGame` makes the translation's calls with the same arguments in the same
/// order, for a buffer older than version 8 and for one from version 8 on (+0x83 read).
#[test]
fn the_rows_load_game_makes_the_translations_calls() {
    for version in [0u32, 8] {
        let run = |row: bool| -> Vec<(u32, Vec<u32>)> {
            let mut w = world(false, 0, [0, 0, 0]);
            let actor = w.actor;
            let buffer = buffer(&mut w, 3, version);
            w.e.call_log = Some(Vec::new());
            if row {
                mobile_load_game(&mut w.e, actor, buffer);
            } else {
                engine::units::fallout_ai::mobileobject::mobile_object_load_game_ov2(
                    &mut w.e,
                    Ptr::new(actor),
                    Ptr::new(buffer),
                );
            }
            forget(&w.e, actor);
            w.e.call_log.take().expect("the call log")
        };
        let translated = run(false);
        assert!(translated.iter().any(|c| c.0 == REFERENCE_LOAD_GAME));
        assert!(translated.iter().any(|c| c.0 == LOW_PROCESS_LOAD));
        let reads_83 = translated
            .iter()
            .filter(|c| c.0 == BUFFER_LOAD_DATA && c.1.get(2) == Some(&1))
            .count();
        assert_eq!(
            reads_83,
            if version >= 8 { 11 } else { 10 },
            "version {version}"
        );
        assert_eq!(run(true), translated, "version {version}");
    }
}
