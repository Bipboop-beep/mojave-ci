//! Tests for `world_time`.

use super::*;
use crate::{step_of, Gate, Stage, STEPS};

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

/// The direct calls `frame.tsv` lists under the row of `f` inside the
/// frame (under its caller for a depth-2 function).
fn tsv_callees(f: &Function) -> Vec<u32> {
    let rows = rows();
    let (depth, start) = if f.caller == ON_IDLE {
        let i = rows
            .iter()
            .position(|&(d, a)| d == 1 && a == f.address)
            .expect("a depth-1 row");
        (1, i)
    } else {
        let parent = rows
            .iter()
            .position(|&(d, a)| d == 1 && a == f.caller)
            .expect("the caller's row");
        let i = parent
            + rows[parent..]
                .iter()
                .position(|&(d, a)| d == 2 && a == f.address)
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

/// Each function's direct calls appear in `frame.tsv`'s call list under
/// it, in the same order (the model leaves queries out).
#[test]
fn direct_calls_are_in_frame_tsv_in_order() {
    for f in &FUNCTIONS {
        let listed = tsv_callees(f);
        assert!(!listed.is_empty(), "{:08x}", f.address);
        let mut at = 0;
        for st in f.steps {
            if let Callee::Direct(a) = st.callee {
                for _ in st.sites {
                    let p = listed[at..]
                        .iter()
                        .position(|&x| x == a)
                        .unwrap_or_else(|| panic!("{:08x}: {a:08x} not in order", f.address));
                    at += p + 1;
                }
            }
        }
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
            assert!(
                b.iter().chain(st.own_tests).all(|&a| f.contains(a)),
                "{:08x}",
                st.sites[0]
            );
            assert!(
                b.iter().all(|t| t < st.sites.last().unwrap()),
                "{:08x}",
                st.sites[0]
            );
            assert!(
                st.own_tests.iter().all(|t| t < st.sites.last().unwrap()),
                "{:08x}",
                st.sites[0]
            );
        }
        // Each function is called from its caller's steps or sub-steps.
        if f.caller == ON_IDLE {
            let i = step_of(f.address).expect("a step");
            assert_eq!(STEPS[i].stage, Stage::WorldAndTime);
        } else {
            let caller = function(f.caller).expect("a modelled caller");
            for &site in f.call_sites {
                let i = step_at(caller, site).expect("a sub-step");
                assert_eq!(caller.steps[i].callee, Callee::Direct(f.address));
            }
        }
    }
}

// `0086e9b5`: the scene graph's slot +0x104 comes after the frame
// time's read (step 54) and before the second (step 55).
#[test]
fn the_scene_graph_update_sits_between_the_frame_time_reads() {
    let u = SCENE_GRAPH_UPDATE;
    assert_eq!(STEPS[u.after_step].address, 0x0084_d030);
    assert_eq!(STEPS[u.after_step + 1].address, 0x0084_d030);
    assert_eq!(STEPS[u.after_step - 1].address, 0x0055_9450);
    assert_eq!(STEPS[u.after_step].gate, Gate::WorldRuns);
}

fn reached(f: &Function, s: &WorldState) -> Vec<u32> {
    steps_run(s, f)
        .iter()
        .map(|&i| f.steps[i].sites[0])
        .collect()
}

// `004559a7`-`0045649f`: a cell test's turn.
#[test]
fn test_all_cells_turn() {
    let f = function(0x0045_56d0).unwrap();
    let idle = WorldState::default();
    // Not entering, no world space node: the interior walk, nothing found.
    assert_eq!(reached(f, &idle), [0x0045_5a11, 0x0045_5caa, 0x0045_5cbf]);
    let enter = WorldState {
        test_enter_world_space: true,
        ..idle
    };
    assert_eq!(reached(f, &enter), [0x0045_5a11, 0x0045_5ac1, 0x0045_5b77]);
    let interior = WorldState {
        test_cell_found: true,
        test_cell_interior: true,
        test_logging: true,
        test_callback: true,
        test_done: true,
        ..idle
    };
    let r = reached(f, &interior);
    assert!(r.contains(&0x0045_5ed3) && r.contains(&0x0045_6280) && r.contains(&0x0045_646a));
    assert!(!r.contains(&0x0045_5f3f) && !r.contains(&0x0045_63a0));
    assert_eq!(*r.last().unwrap(), 0x0045_64b7);
    let outdoors = WorldState {
        test_exterior_walk: true,
        test_cell_found: true,
        test_save_mode: true,
        ..idle
    };
    let r = reached(f, &outdoors);
    assert!(r.contains(&0x0045_5bdc) && r.contains(&0x0045_5f3f) && r.contains(&0x0045_648e));
    let indoors_now = WorldState {
        interior_loaded: true,
        ..outdoors
    };
    assert!(reached(f, &indoors_now).contains(&0x0045_5ef6));
}

// `00867a9b`-`00867bb1`: the calendar's carries.
#[test]
fn calendar_carries() {
    let f = function(0x0086_7a40).unwrap();
    assert_eq!(
        reached(f, &WorldState::default()),
        [0x0086_7c35, 0x0086_7c50]
    );
    let s = WorldState {
        calendar_rewrite: true,
        midnight: true,
        month_ends: true,
        year_ends: true,
        ..WorldState::default()
    };
    assert_eq!(steps_run(&s, f).len(), 7);
    let day = WorldState {
        midnight: true,
        month_ends: false,
        year_ends: true,
        ..WorldState::default()
    };
    assert_eq!(
        reached(f, &day),
        [0x0086_7b3b, 0x0086_7bfb, 0x0086_7c35, 0x0086_7c50]
    );
}

// `00455656`: the interior's animations or the grid's.
#[test]
fn run_animations() {
    let f = function(0x0045_5640).unwrap();
    assert_eq!(
        reached(f, &WorldState::default()),
        [0x0045_5647, 0x0045_566f]
    );
    let inside = WorldState {
        interior_loaded: true,
        ..WorldState::default()
    };
    assert_eq!(reached(f, &inside), [0x0045_5647, 0x0045_5662]);
}

// `009777cb`-`00977b99`: radiation.
#[test]
fn radiation() {
    let f = function(0x0097_77a0).unwrap();
    assert!(reached(f, &WorldState::default()).is_empty());
    let on = WorldState {
        radiation_sources: true,
        ..WorldState::default()
    };
    assert_eq!(reached(f, &on).len(), 7);
    let ended = WorldState {
        radiation_ended: true,
        ..WorldState::default()
    };
    assert_eq!(reached(f, &ended), [0x0097_7c32, 0x0097_7c61]);
}

// `0096eb5c`: nothing moves while the player sleeps or rests.
#[test]
fn process_levels_wait_for_rest() {
    let f = function(0x0096_eb40).unwrap();
    let resting = WorldState {
        resting: true,
        ..WorldState::default()
    };
    assert_eq!(reached(f, &resting), [0x0096_eb52]);
    assert_eq!(steps_run(&WorldState::default(), f).len(), f.steps.len());
}

// `008688bf`-`00868ca5`: one queue a frame.
#[test]
fn garbage_queues() {
    let f = function(0x0086_8850).unwrap();
    assert_eq!(
        reached(f, &WorldState::default()),
        [0x0086_887c, 0x0086_8cc7]
    );
    for (garbage, sites) in [
        (Garbage::Animations, &[0x0086_8947, 0x0086_8960][..]),
        (Garbage::BipedsSet, &[0x0086_89fe, 0x0086_8a17]),
        (Garbage::BipedsClear, &[0x0086_8a39, 0x0086_8a46]),
        (Garbage::Objects3dSet, &[0x0086_8abf]),
        (Garbage::Objects3dClear, &[0x0086_8af2, 0x0086_8aff]),
        (Garbage::ReferencesSet, &[0x0086_8bdd, 0x0086_8bf6]),
        (Garbage::ReferencesClear, &[0x0086_8c18, 0x0086_8c25]),
        (Garbage::NavMeshesSet, &[0x0086_8c82]),
        (Garbage::NavMeshesClear, &[0x0086_8cb1, 0x0086_8cc0]),
    ] {
        let s = WorldState {
            garbage,
            ..WorldState::default()
        };
        assert_eq!(
            reached(f, &s),
            [&[0x0086_887c][..], sites, &[0x0086_8cc7]].concat()
        );
    }
    // The destroying queues wait for the model loader's lock.
    let busy = WorldState {
        garbage: Garbage::Animations,
        model_loader_free: false,
        ..WorldState::default()
    };
    assert_eq!(reached(f, &busy), [0x0086_887c, 0x0086_8cc7]);
    let t = function(0x0086_8d10).unwrap();
    assert!(reached(t, &WorldState::default()).is_empty());
    let effects = WorldState {
        temp_effects: true,
        ..WorldState::default()
    };
    assert_eq!(reached(t, &effects).len(), 4);
}

// `006652f4`-`006653dc`: the trees in menu mode only get the camera and
// the canopy settings.
#[test]
fn trees() {
    let f = function(0x0066_52e0).unwrap();
    assert_eq!(steps_run(&WorldState::default(), f).len(), 7);
    let menu = from_frame(&crate::FrameState {
        in_menu_mode: true,
        ..crate::FrameState::default()
    });
    assert_eq!(reached(f, &menu), [0x0066_539b, 0x0066_54ef, 0x0066_5507]);
    let inside = WorldState {
        interior_loaded: true,
        ..WorldState::default()
    };
    assert!(!reached(f, &inside).contains(&0x0066_53fc));
}

// `0086fbf1`-`0086fc41`, `00452624`-`00452d75`: the grid.
#[test]
fn grid() {
    let m = function(0x0086_fbe0).unwrap();
    assert_eq!(
        reached(m, &WorldState::default()),
        [0x0086_fc11, 0x0086_fc1d, 0x0086_fc28]
    );
    for blocked in [
        WorldState {
            menu_flag: true,
            ..WorldState::default()
        },
        WorldState {
            new_game_loading: true,
            ..WorldState::default()
        },
        WorldState {
            world_frozen: true,
            ..WorldState::default()
        },
    ] {
        assert!(reached(m, &blocked).is_empty());
    }
    let tests = WorldState {
        cell_tests: true,
        ..WorldState::default()
    };
    assert_eq!(reached(m, &tests).len(), 6);
    let g = function(0x0045_2580).unwrap();
    let always = [
        0x0045_2593,
        0x0045_259b,
        0x0045_25cc,
        0x0045_25f3,
        0x0045_2618,
    ];
    assert_eq!(
        reached(g, &WorldState::default()),
        [&always[..], &[0x0045_2845, 0x0045_28ba]].concat()
    );
    let first = WorldState {
        grid: GridMove::First,
        ..WorldState::default()
    };
    assert_eq!(
        reached(g, &first),
        [&always[..], &[0x0045_26ad, 0x0045_26bb]].concat()
    );
    let no_data = WorldState {
        data_handler: false,
        ..first
    };
    assert_eq!(reached(g, &no_data), always);
    let crossed = WorldState {
        grid: GridMove::Crossed,
        ..WorldState::default()
    };
    let r = reached(g, &crossed);
    assert!(r.contains(&0x0045_2c40) && r.contains(&0x0045_2d9f));
    assert!(!r.contains(&0x0045_28ba));
    let indoors = WorldState {
        interior_loaded: true,
        ..crossed
    };
    let r = reached(g, &indoors);
    assert!(!r.contains(&0x0045_2c40) && !r.contains(&0x0045_2d9f) && r.contains(&0x0045_2d61));
    let scripted = WorldState {
        script_running: true,
        ..indoors
    };
    assert!(reached(g, &scripted).contains(&0x0045_2c40));
}

#[test]
fn follows_checks_order_and_unreached_calls() {
    let f = function(0x0045_5640).unwrap();
    let s = WorldState::default();
    let ok = [
        Callee::Direct(0x0045_5680),
        Callee::Direct(0x0005_0000),
        Callee::Direct(0x004b_aba0),
    ];
    assert!(follows(f, &s, &ok, &[]).is_ok());
    let wrong = [Callee::Direct(0x004b_aba0), Callee::Direct(0x0045_5680)];
    assert!(follows(f, &s, &wrong, &[]).is_err());
    let unreached = [
        Callee::Direct(0x0045_5680),
        Callee::Direct(0x0055_3820),
        Callee::Direct(0x004b_aba0),
    ];
    assert!(follows(f, &s, &unreached, &[]).is_err());
    assert!(follows(f, &s, &unreached, &[Callee::Direct(0x0055_3820)]).is_ok());
}

#[test]
fn wiring() {
    let partial: Vec<u32> = FUNCTIONS
        .iter()
        .flat_map(|f| f.steps.iter())
        .filter(|s| matches!(s.wiring, Wiring::Partial(_)))
        .map(|s| s.sites[0])
        .collect();
    assert!(FUNCTIONS
        .iter()
        .flat_map(|f| f.steps.iter())
        .all(|s| s.wiring.is_open()));
    assert_eq!(
        partial,
        [
            0x0086_7ae6,
            0x0086_7bd7,
            0x0086_7be9,
            0x0086_7bfb,
            0x0086_7c35,
            0x0086_7c50,
            0x0097_85bf,
            0x0066_539b,
            0x0066_54dd,
            0x0086_fc1d,
            0x0045_28ba,
            0x0045_2c40,
            0x0045_2d9f
        ]
    );
}
