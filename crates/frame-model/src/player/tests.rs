//! Tests for `player`.

use super::*;

/// `research/engine-map/frame.tsv`, the committed call tree.
const FRAME_TSV: &str = include_str!("../../../../research/engine-map/frame.tsv");

fn names(indices: &[usize]) -> Vec<u32> {
    indices
        .iter()
        .map(|&i| UPDATE_PLAYER[i].callee.address())
        .collect()
}

/// The direct calls are `frame.tsv`'s depth-2 rows under
/// `Main::OnIdle_UpdatePlayer`, address and name, in order.
#[test]
fn direct_calls_are_frame_tsv_depth_2() {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in FRAME_TSV.lines() {
        if line.starts_with('#') || line.starts_with("seq\t") {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        match f[1] {
            "1" => inside = f[3] == "0086f940",
            "2" if inside => {
                let address = u32::from_str_radix(f[3], 16).unwrap();
                rows.push((address, Some(f[4]).filter(|n| !n.is_empty())));
            }
            _ => {}
        }
    }
    let direct: Vec<(u32, Option<&str>)> = UPDATE_PLAYER
        .iter()
        .filter_map(|c| match c.callee {
            Callee::Direct(a) => Some((a, c.name)),
            Callee::Player(_) => None,
        })
        .collect();
    assert_eq!(rows.len(), 27);
    assert_eq!(direct, rows);
}

#[test]
fn sites_are_in_order() {
    assert!(UPDATE_PLAYER.windows(2).all(|w| w[0].site < w[1].site));
    assert!(UPDATE_PLAYER
        .iter()
        .all(|c| (0x0086_f940..0x0086_fb93).contains(&c.site)));
    let sites: Vec<u32> = UPDATE
        .iter()
        .flat_map(|s| s.sites.iter().copied())
        .collect();
    assert!(sites.windows(2).all(|w| w[0] < w[1]));
    assert!(sites.iter().all(|a| (0x0093_e860..0x0094_4210).contains(a)));
}

#[test]
fn every_gate_names_its_branches() {
    for c in &UPDATE_PLAYER {
        let b = c.gate.branches();
        assert_eq!(b.is_empty(), c.gate == CallGate::Always, "{:08x}", c.site);
        assert!(b.iter().all(|a| (0x0086_f940..0x0086_fb93).contains(a)));
    }
    for s in &UPDATE {
        let b = s.gate.branches();
        assert_eq!(
            b.is_empty(),
            s.gate == UpdateGate::Always,
            "{:08x}",
            s.sites[0]
        );
        assert!(b
            .iter()
            .chain(s.own_tests)
            .all(|a| (0x0093_e860..0x0094_4210).contains(a)));
        // Each own test comes before the step's (last) call.
        assert!(s.own_tests.iter().all(|t| t < s.sites.last().unwrap()));
    }
}

#[test]
fn the_update_is_slot_0x2f8() {
    assert_eq!(player_slot(UPDATE_SLOT), UPDATE_ADDRESS);
    assert_eq!(UPDATE_PLAYER[update_call()].site, 0x0086_fa2f);
    assert_eq!(call_of(UPDATE_ADDRESS), Some(update_call()));
    assert_eq!(call_of(0x0094_66d0), Some(5));
    assert_eq!(step_at(0x0094_280b), Some(37));
    assert_eq!(step_at(0x1234_5678), None);
    assert_eq!(super::super::step_of(UPDATE_PLAYER_ADDRESS), Some(13));
}

// `0086f959`: a position request ends the update after its call.
#[test]
fn position_request() {
    let s = PlayerState {
        position_request: true,
        ..PlayerState::default()
    };
    assert_eq!(calls_run(&s), [0]);
    assert!(steps_run(&s).is_empty());
}

// `0086f968`, `0086f974`: in menu mode only the grenade hold, unless the
// Pip-Boy is opening.
#[test]
fn menu_mode() {
    let menu = PlayerState {
        menu_flag: true,
        ..PlayerState::default()
    };
    assert_eq!(
        names(&calls_run(&menu)),
        [0x0093_bea0, 0x0070_9bc0, 0x0094_81d0]
    );
    assert!(steps_run(&menu).is_empty());
    let opening = PlayerState {
        pipboy_opening: true,
        ..menu
    };
    assert!(opening.updates());
    assert!(!calls_run(&opening).contains(&2));
    // The Pip-Boy's opening alone isn't asked for outside menu mode.
    assert!(!call_runs(&PlayerState::default(), 1));
}

// `0086f98f`, `0086f9a9`: the fly camera instead of the update, and no
// cell check.
#[test]
fn fly_camera() {
    let fly = PlayerState {
        fly_camera: true,
        ..PlayerState::default()
    };
    assert_eq!(
        names(&calls_run(&fly)),
        [0x0093_bea0, 0x0095_0b60, 0x0084_d030, 0x0094_66d0]
    );
    assert!(!fly.updates() && steps_run(&fly).is_empty());
    let no_3d = PlayerState {
        has_3d: false,
        ..fly
    };
    assert_eq!(names(&calls_run(&no_3d)), [0x0093_bea0, 0x0095_0b60]);
}

// `0086f9e9`: without its 3D the player isn't updated; its cell is still
// checked.
#[test]
fn no_3d() {
    let s = PlayerState {
        has_3d: false,
        ..PlayerState::default()
    };
    assert!(!s.updates());
    assert_eq!(
        names(&calls_run(&s)),
        [
            0x0093_bea0,
            0x0095_0b60,
            0x008d_6f30,
            0x0043_6aa0,
            0x0042_5fd0,
            0x0055_0200
        ]
    );
}

// `0086fa72`-`0086fb81`: crossing into another exterior cell.
#[test]
fn crossing_cells() {
    let game = PlayerState::default();
    let update = [
        0x0093_bea0,
        0x0095_0b60,
        0x0084_d030,
        0x009c_8cc0,
        UPDATE_ADDRESS,
    ];
    let ask = [0x008d_6f30, 0x0043_6aa0];
    assert_eq!(
        names(&calls_run(&game)),
        [&update[..], &ask[..], &[0x0042_5fd0, 0x0055_0200]].concat()
    );
    let interior = PlayerState {
        interior: true,
        left_cell: true,
        ..game
    };
    assert_eq!(
        names(&calls_run(&interior)),
        [&update[..], &ask[..], &[0x0042_5fd0]].concat()
    );
    let nowhere = PlayerState {
        in_cell: false,
        ..game
    };
    assert_eq!(
        names(&calls_run(&nowhere)),
        [&update[..], &ask[..]].concat()
    );
    let left = PlayerState {
        left_cell: true,
        ..game
    };
    let attach = [
        0x0086_fba0,
        0x0086_fbc0,
        0x0054_8230,
        0x0054_7590,
        0x0086_fbb0,
        0x0086_fbc0,
        0x0086_fba0,
        0x00b4_f5c0,
        0x00b6_55b0,
    ];
    let found = [
        0x0042_5fd0,
        0x0055_0200,
        0x0054_ddd0,
        0x0046_1bc0,
        0x0045_0fb0,
        0x0045_0ff0,
    ];
    assert_eq!(
        names(&calls_run(&left)),
        [
            &update[..],
            &ask[..],
            &found[..],
            &[0x0045_2580, 0x0045_1530],
            &attach[..]
        ]
        .concat()
    );
    let loading = PlayerState {
        cell_tests: true,
        ..left
    };
    assert!(names(&calls_run(&loading)).contains(&0x0045_7d70));
    let state_3 = PlayerState {
        grid_cell_state: 3,
        ..left
    };
    assert_eq!(
        names(&calls_run(&state_3)),
        [&update[..], &ask[..], &found[..5], &attach[..]].concat()
    );
    let state_6 = PlayerState {
        grid_cell_state: 6,
        ..left
    };
    assert_eq!(
        names(&calls_run(&state_6)),
        [&update[..], &ask[..], &found[..], &attach[..]].concat()
    );
    let not_found = PlayerState {
        grid_cell_found: false,
        ..left
    };
    assert_eq!(
        names(&calls_run(&not_found)),
        [&update[..], &ask[..], &found[..4]].concat()
    );
    let no_accumulator = PlayerState {
        accumulator: false,
        ..left
    };
    assert!(!names(&calls_run(&no_accumulator)).contains(&0x00b6_55b0));
}

fn reached(s: &PlayerState) -> Vec<u32> {
    steps_run(s).iter().map(|&i| UPDATE[i].sites[0]).collect()
}

// `0093f639`: a forced activation ends the update after the bookkeeping.
#[test]
fn forced_activation() {
    let s = PlayerState {
        forced_activation: true,
        ..PlayerState::default()
    };
    assert_eq!(
        reached(&s),
        [
            0x0093_edba,
            0x0093_f374,
            0x0093_f5dc,
            0x0093_f62a,
            0x0093_f64f,
            0x0093_f659
        ]
    );
}

// `0093e8ca`: the view V.A.T.S. left.
#[test]
fn vats_ended() {
    let s = PlayerState {
        vats_ended: true,
        ..PlayerState::default()
    };
    assert_eq!(reached(&s)[0], 0x0093_e8df);
    assert_ne!(reached(&PlayerState::default())[0], 0x0093_e8df);
}

// `0093f8f2`-`0093f931`: the fade.
#[test]
fn fading() {
    let s = PlayerState {
        fading: true,
        ..PlayerState::default()
    };
    let r = reached(&s);
    assert_eq!(
        &r[r.len() - 7..],
        [
            0x0093_f927,
            0x0093_f954,
            0x0093_f97d,
            0x0093_f9a8,
            0x0093_f9d1,
            0x0093_f9fc,
            0x0093_fa08
        ]
    );
    let skipped = PlayerState {
        fade_test_skipped: true,
        ..s
    };
    let r = reached(&skipped);
    assert!(!r.contains(&0x0093_f927) && r.contains(&0x0094_0c78));
}

// `0093fb85`, `0093fb9c`, `0093fbcc`: knocked down or paralysed.
#[test]
fn knocked_down() {
    let s = PlayerState {
        knocked_or_paralysed: true,
        ..PlayerState::default()
    };
    assert!(reached(&s).contains(&0x0093_fba7) && reached(&s).contains(&0x0093_fbd3));
    let third = PlayerState {
        third_person: true,
        ..s
    };
    assert!(reached(&third).contains(&0x0093_fba7) && !reached(&third).contains(&0x0093_fbd3));
}

// `0093fbe5`, `0093fbfe`, `0093fc6a`-`0093fc97`, `009403d9`, `009403f4`:
// the controlled branch, the dead player, the time-out.
#[test]
fn controlled_and_dead() {
    let ai = PlayerState {
        ai_controlled: true,
        ..PlayerState::default()
    };
    let r = reached(&ai);
    assert!(r.contains(&0x0094_0401) && r.contains(&0x0094_0706));
    assert!(!r.contains(&0x0094_0c78) && !r.contains(&0x0093_fd3f));
    let dead = PlayerState {
        dead: true,
        ..PlayerState::default()
    };
    let r = reached(&dead);
    assert!(r.contains(&0x0094_0185) && !r.contains(&0x0094_0401));
    assert!(!r.contains(&0x0094_0c78));
    let out = PlayerState {
        control_time_out: true,
        ..ai
    };
    assert_eq!(*reached(&out).last().unwrap(), 0x0093_fd3f);
    // The time-out means nothing on the free branch.
    assert_eq!(
        reached(&PlayerState {
            control_time_out: true,
            ..PlayerState::default()
        }),
        reached(&PlayerState::default())
    );
}

// `00943752`, `0094381c`, `0094387d`: dialogue, V.A.T.S. ending, the
// muzzle flash.
#[test]
fn free_branch_tests() {
    let game = reached(&PlayerState::default());
    assert!(game.contains(&0x0094_375e) && game.contains(&0x0094_3825));
    assert!(!game.contains(&0x0094_38a2));
    let talking = reached(&PlayerState {
        in_dialogue: true,
        ..PlayerState::default()
    });
    assert!(!talking.contains(&0x0094_375e));
    let ending = reached(&PlayerState {
        vats_ending: true,
        ..PlayerState::default()
    });
    assert!(!ending.contains(&0x0094_3825));
    let flash = reached(&PlayerState {
        muzzle_flash: true,
        ..PlayerState::default()
    });
    assert!(flash.contains(&0x0094_38a2));
}

#[test]
fn wiring() {
    let open = |w: Wiring| w.is_open();
    assert!(UPDATE_PLAYER.iter().all(|c| open(c.wiring)));
    assert!(UPDATE.iter().all(|s| open(s.wiring)));
    let partial: Vec<u32> = UPDATE
        .iter()
        .filter(|s| matches!(s.wiring, Wiring::Partial(_)))
        .map(|s| s.sites[0])
        .collect();
    assert_eq!(
        partial,
        [0x0093_f8d9, 0x0094_20fc, 0x0094_280b, 0x0094_3806]
    );
}
