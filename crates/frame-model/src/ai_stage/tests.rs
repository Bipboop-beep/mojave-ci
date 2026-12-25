//! Tests for `ai_stage`.

use super::*;
use crate::{step_of, FrameState, Gate, Stage, STEPS};

/// `research/engine-map/frame.tsv`, the committed call tree.
const FRAME_TSV: &str = include_str!("../../../../research/engine-map/frame.tsv");

/// The rows of `frame.tsv` as (depth, address).
fn rows() -> Vec<(u32, u32)> {
    FRAME_TSV
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("seq\t"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (
                f[1].parse().unwrap(),
                u32::from_str_radix(f[3], 16).unwrap(),
            )
        })
        .collect()
}

/// The direct calls `frame.tsv` lists under `0086fc60` (depth 1) or
/// under one of its depth-2 rows.
fn tsv_callees(address: u32) -> Vec<u32> {
    let rows = rows();
    let top = rows
        .iter()
        .position(|&(d, a)| d == 1 && a == UPDATE_ANIMATIONS_AND_EFFECTS)
        .expect("the step's row");
    let (depth, start) = if address == UPDATE_ANIMATIONS_AND_EFFECTS {
        (1, top)
    } else {
        let i = top
            + rows[top..]
                .iter()
                .position(|&(d, a)| d == 2 && a == address)
                .expect("a depth-2 row");
        (2, i)
    };
    rows[start + 1..]
        .iter()
        .take_while(|&&(d, _)| d > depth)
        .filter(|&&(d, _)| d == depth + 1)
        .map(|&(_, a)| a)
        .collect()
}

/// `0086fc60`'s, `00453550`'s and `004537c0`'s direct calls appear in
/// `frame.tsv` under them, in the same order.
#[test]
fn direct_calls_are_in_frame_tsv_in_order() {
    for address in [
        UPDATE_ANIMATIONS_AND_EFFECTS,
        UPDATE_CELL_ANIMATIONS,
        UPDATE_CELL_MAIN_THREAD,
    ] {
        let f = function(address).unwrap();
        let listed = tsv_callees(address);
        let mut at = 0;
        for st in f.steps {
            if let Callee::Direct(a) = st.callee {
                for _ in st.sites {
                    let p = listed[at..]
                        .iter()
                        .position(|&x| x == a)
                        .unwrap_or_else(|| panic!("{address:08x}: {a:08x} not in order"));
                    at += p + 1;
                }
            }
        }
    }
}

#[test]
fn thread_steps_are_inside_their_functions_in_order() {
    for t in [&COMBINED, &THREAD_1, &THREAD_2] {
        assert!(t.steps.windows(2).all(|w| w[0].site < w[1].site));
        assert!(
            t.steps.iter().all(|s| t.contains(s.site)),
            "{:08x}",
            t.address
        );
        // Every work call is named; the obstacle manager is the only gated
        // pair.
        for s in t.steps {
            if let ThreadOp::Call {
                name, gate, callee, ..
            } = s.op
            {
                assert!(name.is_some());
                assert_eq!(
                    gate == ThreadGate::ObstacleAvoidance,
                    matches!(callee, 0x006c_0720 | 0x006c_3640)
                );
            }
        }
    }
    // The work of the pair is the combined function's, apart from the
    // per-thread input and the scripts' optimizations, which each thread
    // does for itself.
    let per_thread = [0x0087_a6b0, 0x0087_a6d0, 0x005a_e270, 0x005a_9d60];
    let mut combined: Vec<u32> = calls(&COMBINED);
    let mut pair: Vec<u32> = [calls(&THREAD_1), calls(&THREAD_2)].concat();
    combined.retain(|c| !per_thread.contains(c));
    pair.retain(|c| !per_thread.contains(c));
    combined.sort_unstable();
    pair.sort_unstable();
    assert_eq!(combined, pair);
    let own = calls(&THREAD_2);
    assert_eq!(own.iter().filter(|c| per_thread.contains(c)).count(), 4);
}

fn calls(t: &Thread) -> Vec<u32> {
    t.steps
        .iter()
        .filter_map(|s| match s.op {
            ThreadOp::Call { callee, .. } => Some(callee),
            _ => None,
        })
        .collect()
}

// `0086b117` (no threads with 1), `008c7307` (one combined thread up to 2).
#[test]
fn create_threads_by_count() {
    assert!(threads_for(1).is_empty());
    assert_eq!(threads_for(2), [COMBINED]);
    assert_eq!(threads_for(3), [THREAD_1, THREAD_2]);
    assert_eq!(threads_for(16), [THREAD_1, THREAD_2]);
    assert!(schedule(1).is_empty());
}

/// With two threads the order is the combined function's, with the
/// render before its render wait (`008c7d18`).
#[test]
fn two_threads_run_the_combined_order() {
    let s = schedule(2);
    let mut want: Vec<Slot> = (0..COMBINED.steps.len())
        .map(|i| Slot::Step(COMBINED.address, i))
        .collect();
    let render = COMBINED
        .steps
        .iter()
        .position(|s| s.op == ThreadOp::WaitRender)
        .unwrap();
    assert_eq!(COMBINED.steps[render].site, 0x008c_7d18);
    want.insert(render, Slot::Render);
    assert_eq!(s, want);
}

fn sites(calls: &[(u32, usize, bool)]) -> Vec<u32> {
    calls
        .iter()
        .map(|&(t, i, _)| thread(t).unwrap().steps[i].site)
        .collect()
}

/// With more, every wait comes after its signal, each thread keeps its
/// order, the render comes once before both render waits are passed,
/// and every step is there once.
#[test]
fn the_pair_keeps_its_handshakes() {
    let s = schedule(4);
    let mut signalled = Vec::new();
    let mut rendered = false;
    let mut next = [0usize; 2];
    for slot in &s {
        match *slot {
            Slot::Render => {
                assert!(!rendered);
                rendered = true;
            }
            Slot::Step(t, i) => {
                let k = usize::from(t == THREAD_2.address);
                assert_eq!(i, next[k]);
                next[k] += 1;
                let th = thread(t).unwrap();
                match th.steps[i].op {
                    ThreadOp::Signal { thread, stage } => signalled.push((thread, stage)),
                    ThreadOp::Wait { thread, stage } => assert!(
                        signalled.contains(&(thread, stage)),
                        "{:08x}",
                        th.steps[i].site
                    ),
                    ThreadOp::WaitRender => assert!(rendered),
                    _ => {}
                }
            }
        }
    }
    assert_eq!(next, [THREAD_1.steps.len(), THREAD_2.steps.len()]);
    // In this order thread 2's Havok step (`008c803d`) comes before
    // thread 1's actor updates (`008c7ebe`), which wait for its movement
    // (`008c7fc8`, signalled at stage 3).
    let order = sites(&scheduled_calls(4));
    let at = |site: u32| order.iter().position(|&s| s == site).unwrap();
    assert!(at(0x008c_7fc8) < at(0x008c_7ebe));
    assert!(at(0x008c_803d) < at(0x008c_7ebe));
    // The movement waits for thread 1's animations (stage 2); the Havok
    // step for its combat update (stage 4).
    assert!(at(0x008c_7dfd) < at(0x008c_7fc8));
    assert!(at(0x008c_7e33) < at(0x008c_803d));
    // After the render: thread 1's obstacle manager and optimizations.
    let after: Vec<(u32, usize, bool)> = scheduled_calls(4).into_iter().filter(|c| c.2).collect();
    assert_eq!(
        sites(&after),
        [0x008c_7f25, 0x008c_7f2c, 0x008c_7f31, 0x008c_7f36]
    );
    let after: Vec<(u32, usize, bool)> = scheduled_calls(2).into_iter().filter(|c| c.2).collect();
    assert_eq!(
        sites(&after),
        [
            0x008c_7d2e,
            0x008c_7d35,
            0x008c_7d41,
            0x008c_7d46,
            0x008c_7d4b
        ]
    );
}

/// The frame starts the threads in stage 6 and joins them in stage 8
/// under the same test, with `Main::Swap` (whose last call lets the
/// render wait pass) between.
#[test]
fn the_frame_starts_and_joins_the_threads() {
    let start = step_of(START_THREADS).unwrap();
    let join = step_of(WAIT_FOR_THREADS).unwrap();
    let swap = step_of(0x0086_ff70).unwrap();
    assert!(start < swap && swap < join);
    assert_eq!(STEPS[start].gate, Gate::AiThreadsStart);
    assert_eq!(STEPS[join].gate, Gate::AiThreadsJoin);
    assert_eq!(STEPS[start].stage, Stage::AiStart);
    assert_eq!(STEPS[join].stage, Stage::AiJoin);
    assert_eq!(step_of(UPDATE_ANIMATIONS_AND_EFFECTS), Some(start + 2));
    for threads in [2, 4] {
        let menu = FrameState {
            in_menu_mode: true,
            threads,
            ..FrameState::default()
        };
        assert!(!Gate::AiThreadsStart.holds(&menu));
        let game = FrameState {
            threads,
            ..FrameState::default()
        };
        assert!(Gate::AiThreadsStart.holds(&game) && Gate::AiThreadsJoin.holds(&game));
    }
}

#[test]
fn sites_and_tests_are_inside_their_functions_in_order() {
    for f in &FUNCTIONS {
        let sites: Vec<u32> = f
            .steps
            .iter()
            .flat_map(|s| s.sites.iter().copied())
            .collect();
        assert!(sites.windows(2).all(|w| w[0] < w[1]), "{:08x}", f.address);
        assert!(sites.iter().all(|&a| f.contains(a)), "{:08x}", f.address);
        for st in f.steps {
            let b = st.gate.branches();
            assert_eq!(
                b.is_empty(),
                st.gate == SubGate::Always,
                "{:08x}",
                st.sites[0]
            );
            let last = *st.sites.last().unwrap();
            assert!(
                b.iter()
                    .chain(st.own_tests)
                    .all(|&a| f.contains(a) && a < last),
                "{:08x}",
                st.sites[0]
            );
        }
        // Each caller calls it there.
        for c in f.callers {
            if c.function == ON_IDLE {
                let i = step_of(f.address).expect("a frame step");
                assert_eq!(STEPS[i].stage, Stage::AiStart);
            } else if let Some(t) = thread(c.function) {
                let i = t.steps.iter().position(|s| s.site == c.site).unwrap();
                assert!(matches!(
                    t.steps[i].op,
                    ThreadOp::Call { callee, .. } if callee == f.address
                ));
            } else {
                let caller = function(c.function).expect("a modelled caller");
                let k = step_at(caller, c.site).expect("a sub-step");
                // Directly, or through a vtable (`Actor::Update`, below).
                let callee = caller.steps[k].callee;
                assert!(
                    callee == Callee::Direct(f.address) || matches!(callee, Callee::Virtual(_)),
                    "{:08x}",
                    c.site
                );
            }
        }
    }
    // `RunActorUpdates`' slot +0x2f8 is `Actor::Update`'s call.
    let r = function(RUN_ACTOR_UPDATES).unwrap();
    assert_eq!(r.steps[0].callee, Callee::Virtual(0x2f8));
    assert_eq!(
        function(ACTOR_UPDATE).unwrap().callers[0].site,
        r.steps[0].sites[0]
    );
}

fn reached(f: &Function, s: &AiState) -> Vec<u32> {
    steps_run(s, f)
        .iter()
        .map(|&i| f.steps[i].sites[0])
        .collect()
}

// `0086fc72`-`0086fd3d`.
#[test]
fn animations_and_effects() {
    let f = function(UPDATE_ANIMATIONS_AND_EFFECTS).unwrap();
    let game = AiState::default();
    assert_eq!(reached(f, &game), [0x0086_fcbf, 0x0086_fd15, 0x0086_fd4a]);
    let one = AiState { threads: 1, ..game };
    assert_eq!(reached(f, &one), [0x0086_fcd9, 0x0086_fd08, 0x0086_fd5c]);
    let menu = AiState {
        menu_flag: true,
        in_menu_mode: true,
        ..game
    };
    assert!(reached(f, &menu).is_empty());
    // Dialogue (and the fader) let it run in menu mode; with one thread
    // the main thread then takes the sky's part.
    for open in [
        AiState {
            in_dialog: true,
            ..menu
        },
        AiState {
            fader_visible: true,
            ..menu
        },
    ] {
        assert_eq!(reached(f, &open), [0x0086_fcbf, 0x0086_fd15, 0x0086_fd4a]);
        let one = AiState { threads: 1, ..open };
        assert_eq!(reached(f, &one), [0x0086_fcd9, 0x0086_fd15, 0x0086_fd5c]);
    }
    let frozen = AiState {
        world_frozen: true,
        ..game
    };
    assert!(reached(f, &frozen).is_empty());
}

// `00453568`-`004536c0`.
#[test]
fn cell_animations() {
    let f = function(UPDATE_CELL_ANIMATIONS).unwrap();
    let game = AiState::default();
    assert_eq!(
        reached(f, &game),
        [
            0x0045_35bd,
            0x0045_35d2,
            0x0045_35ee,
            0x0045_361f,
            0x0045_3629,
            0x0045_3648,
            0x0045_3654,
            0x0045_36cf
        ]
    );
    let inside = AiState {
        interior_loaded: true,
        threads: 1,
        ..game
    };
    assert_eq!(
        reached(f, &inside),
        [
            0x0045_3576,
            0x0045_3589,
            0x0045_35ee,
            0x0045_3608,
            0x0045_3629,
            0x0045_3654,
            0x0045_36ae,
            0x0045_36c5,
            0x0045_36cf
        ]
    );
    let m = function(UPDATE_CELL_MAIN_THREAD).unwrap();
    assert_eq!(steps_run(&game, m).len(), 2);
}

// `00888c5e`-`008898c7`.
#[test]
fn actor_update() {
    let f = function(ACTOR_UPDATE).unwrap();
    let npc = AiState::default();
    let r = reached(f, &npc);
    assert!(r.contains(&0x0088_8ebc) && r.contains(&0x0088_9839));
    assert!(r.contains(&0x0088_990c));
    assert!(!r.contains(&0x0088_8ca0) && !r.contains(&0x0088_9821));
    assert_eq!(*r.last().unwrap(), 0x0088_afe4);
    let not_ready = AiState {
        actor_ready: false,
        ..npc
    };
    assert_eq!(reached(f, &not_ready), [0x0088_8b9a]);
    let long = AiState {
        actor_long_step: true,
        ..npc
    };
    assert_eq!(reached(f, &long), [0x0088_8b9a, 0x0088_8ca0]);
    let player = AiState {
        actor_is_player: true,
        ..npc
    };
    let r = reached(f, &player);
    assert!(r.contains(&0x0088_9821) && r.contains(&0x0088_982c));
    assert!(!r.contains(&0x0088_8ebc) && !r.contains(&0x0088_9839));
    assert!(!r.contains(&0x0088_990c));
    // In third person the player is placed as anyone else.
    let third = AiState {
        third_person: true,
        ..player
    };
    let r = reached(f, &third);
    assert!(r.contains(&0x0088_9839) && r.contains(&0x0088_990c));
    assert!(!r.contains(&0x0088_9821));
    let menu = AiState {
        in_menu_mode: true,
        ..npc
    };
    assert!(!reached(f, &menu).contains(&0x0088_990c));
    let no_controller = AiState {
        actor_controller: false,
        ..npc
    };
    let r = reached(f, &no_controller);
    assert!(!r.contains(&0x0088_8ebc) && !r.contains(&0x0088_8f87));
    assert!(!r.contains(&0x0088_990c));
}

// The callers a thread count reaches first.
#[test]
fn first_callers() {
    let cells = function(UPDATE_CELL_ANIMATIONS).unwrap();
    assert_eq!(first_caller(cells, 1).unwrap().site, 0x0086_fd08);
    assert_eq!(first_caller(cells, 2).unwrap().site, 0x008c_7d03);
    assert_eq!(first_caller(cells, 8).unwrap().site, 0x008c_803d);
    let main = function(UPDATE_CELL_MAIN_THREAD).unwrap();
    assert_eq!(first_caller(main, 2).unwrap().site, 0x0086_fd15);
    assert_eq!(first_caller(main, 1).unwrap().site, 0x0045_36c5);
    let updates = function(RUN_ACTOR_UPDATES).unwrap();
    assert_eq!(first_caller(updates, 2).unwrap().site, 0x008c_7cd6);
    assert_eq!(first_caller(updates, 3).unwrap().site, 0x008c_7ebe);
    assert!(first_caller(updates, 1).is_none());
    let grid = function(GRID_MANAGED_NODES).unwrap();
    assert_eq!(first_caller(grid, 4).unwrap().site, 0x0045_361f);
}

#[test]
fn from_the_frame() {
    let menu = FrameState {
        in_menu_mode: true,
        threads: 6,
        obstacle_avoidance: false,
        ..FrameState::default()
    };
    let s = from_frame(&menu, true, true);
    assert!(s.menu_flag && s.in_menu_mode && s.in_dialog && s.interior_loaded);
    assert_eq!(s.threads, 6);
    assert!(!s.obstacle_avoidance);
    assert!(s.animations_run());
    let obstacle = COMBINED.call_of(0x006c_3640).unwrap();
    assert!(!thread_call_runs(&s, &COMBINED, obstacle));
    let updates = COMBINED.call_of(RUN_ACTOR_UPDATES).unwrap();
    assert!(thread_call_runs(&s, &COMBINED, updates));
}

#[test]
fn follows_checks_order_and_unreached_calls() {
    let f = function(UPDATE_CELL_MAIN_THREAD).unwrap();
    let s = AiState::default();
    let ok = [Callee::Direct(0x0063_ac70), Callee::Direct(0x00a5_9c60)];
    assert!(follows(f, &s, &ok, &[]).is_ok());
    let wrong = [Callee::Direct(0x00a5_9c60), Callee::Direct(0x0063_ac70)];
    assert!(follows(f, &s, &wrong, &[]).is_err());
    let g = function(UPDATE_ANIMATIONS_AND_EFFECTS).unwrap();
    let unreached = [Callee::Direct(0x0097_4420)];
    assert!(follows(g, &s, &unreached, &[]).is_err());
}

#[test]
fn wiring() {
    let partial: Vec<u32> = FUNCTIONS
        .iter()
        .flat_map(|f| f.steps.iter())
        .filter(|s| matches!(s.wiring, Wiring::Partial(_)))
        .map(|s| s.sites[0])
        .collect();
    assert_eq!(
        partial,
        [
            0x0045_35d2,
            0x0045_3811,
            0x0055_47ad,
            0x0055_18e5,
            0x0088_9839
        ]
    );
    let threads: Vec<u32> = COMBINED
        .steps
        .iter()
        .filter(|s| {
            matches!(
                s.op,
                ThreadOp::Call {
                    wiring: Wiring::Partial(_),
                    ..
                }
            )
        })
        .map(|s| s.site)
        .collect();
    assert_eq!(
        threads,
        [
            0x008c_7be9,
            0x008c_7c2f,
            0x008c_7c4e,
            0x008c_7cba,
            0x008c_7ce0
        ]
    );
    assert!(FUNCTIONS
        .iter()
        .flat_map(|f| f.steps.iter())
        .all(|s| s.wiring.is_open()));
}
