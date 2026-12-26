//! Objective transitions and player target lists, checked against the GOG 1.4.0.525 executable.
use engine_core::prelude::*;
use engine_typed::{forms::FORMS, scripts::SCRIPTS};

const ADD_CHANGE: u32 = 0x7400_0048;
const SELECT: u32 = 0x0095_29d0;
const BUILD_PATH: u32 = 0x0095_2d60;
const CURRENT_TARGETS: u32 = 0x0095_2ba0;
const UPDATE: u32 = 0x0095_2a20;
const SHOW_OBJECTIVE: u32 = 0x0077_a5b0;
const SHOW_QUEST: u32 = 0x0077_a480;

#[test]
fn objective_notifications_follow_visibility_and_quest_state() {
    for typed in [false, true] {
        for (flags, other_active) in [(0, false), (0, true), (2, false), (0x20, false)] {
            let mut e = Engine::new_untyped_for_test();
            if typed {
                e.typed_apply_for_test(&[&FORMS, &SCRIPTS], "forms,scripts");
            }
            let quest = e.mem.alloc(0x6c);
            let table = e.mem.alloc(0x4c);
            e.mem.set_u32(quest, table);
            e.mem.set_u32(table + 0x48, ADD_CHANGE);
            e.mem.set_u8(quest + 0x3c, flags);
            let objective = e.mem.alloc(0x24);
            let text = e.mem.alloc(8);
            e.mem.set_u32(objective + 8, text);
            e.mem.set_u32(objective + 0x10, quest);
            let player = e.mem.alloc(0x700);
            e.map(0x011d_ea3c, 4);
            e.set_global(0x011d_ea3c, player);
            let active = if other_active { e.mem.alloc(0x6c) } else { 0 };
            e.mem.set_u32(player + 0x6b8, active);
            e.register_double(SELECT, |e, a| {
                e.mem.set_u32(a[0] + 0x6b8, a[1]);
                Ret::default()
            });
            for at in [ADD_CHANGE, UPDATE, SHOW_OBJECTIVE, SHOW_QUEST] {
                e.register_double(at, |_, _| Ret::default());
            }

            let changed = (ADD_CHANGE, vec![quest, 0x2000_0000]);
            let enabled = (ADD_CHANGE, vec![quest, 2]);
            let selected = (SELECT, vec![player, quest]);
            let shown = (SHOW_OBJECTIVE, vec![text, 0, 0]);
            let name = (SHOW_QUEST, vec![quest]);
            let update = (UPDATE, vec![player, objective]);
            let completed = (SHOW_OBJECTIVE, vec![text, 1, 0]);
            let mut transition = |state, expected: &[&(u32, Vec<u32>)]| {
                e.call_log = Some(Vec::new());
                e.call(0x005e_c5d0, &[objective, state]);
                let log = e.call_log.take().unwrap();
                let events: Vec<_> = log
                    .iter()
                    .filter(|(at, _)| {
                        matches!(
                            *at,
                            ADD_CHANGE | SELECT | UPDATE | SHOW_OBJECTIVE | SHOW_QUEST
                        )
                    })
                    .collect();
                assert_eq!(
                    events, expected,
                    "typed {typed}, flags {flags}, state {state}"
                );
                assert_eq!(e.mem.u32(objective + 0x20), state);
            };

            // Display twice, complete twice, then hide and complete while hidden.
            match (flags, other_active) {
                (0, false) => {
                    transition(1, &[&changed, &enabled, &selected, &shown, &name, &update])
                }
                (0, true) => transition(1, &[&changed, &enabled, &shown, &name, &update]),
                (2, _) => transition(1, &[&changed, &shown, &name, &update]),
                _ => transition(1, &[&changed, &enabled, &selected, &shown, &update]),
            }
            if flags == 2 {
                transition(1, &[&changed, &shown, &update]);
                transition(3, &[&changed]);
            } else {
                transition(1, &[&changed, &enabled, &shown, &update]);
                transition(3, &[&changed, &completed]);
            }
            transition(3, &[&changed]);
            transition(0, &[&changed]);
            transition(3, &[&changed, &update]);
            assert_eq!(e.mem.u8(quest + 0x3c), if flags == 2 { 0x22 } else { 0x21 });
            assert_eq!(
                e.mem.u32(player + 0x6b8),
                if flags != 2 && !other_active {
                    quest
                } else {
                    active
                }
            );
        }
    }
}

fn check_list(e: &Engine, mut node: u32, expected: &[u32]) {
    for &item in expected {
        assert_eq!(e.mem.u32(node), item);
        node = e.mem.u32(node + 4);
    }
    if expected.is_empty() {
        assert_eq!(e.mem.u64(node), 0);
    } else {
        assert_eq!(node, 0);
    }
}

// 00952a20 prepends new objectives, but 005ec500 appends eligible targets
// even when their objective was already in the player's list.
#[test]
fn repeated_objectives_keep_their_position_but_append_targets_again() {
    for typed in [false, true] {
        let mut e = Engine::new_untyped_for_test();
        if typed {
            e.typed_apply_for_test(
                &[&FORMS, &SCRIPTS, &engine_typed::ai::AI],
                "forms,scripts,ai",
            );
        }
        let player = e.mem.alloc(0x700);
        e.map(0x011d_ea3c, 4);
        e.set_global(0x011d_ea3c, player);
        let quest = e.mem.alloc(0x6c);
        let other = e.mem.alloc(0x6c);
        e.mem.set_u32(player + 0x6b8, quest);
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        let reference = e.mem.alloc(0x80);
        let mut objective = |owner, state, flag| {
            let item = e.mem.alloc(0x24);
            let target = e.mem.alloc(0x50);
            e.mem.set_u32(item + 0x10, owner);
            e.mem.set_u32(item + 0x14, target);
            e.mem.set_u32(item + 0x20, state);
            e.mem.set_u8(target, flag);
            e.mem.set_u32(target + 0xc, reference);
            (item, target)
        };
        let (a, first) = objective(quest, 1, 0);
        let (b, second) = objective(quest, 1, 1);
        let (inactive, third) = objective(other, 1, 0);
        let (completed, _) = objective(quest, 3, 1);
        e.mem.set_u32(other + 0x4c, inactive);
        e.register_double(BUILD_PATH, |_, _| Ret::default());
        e.call_log = Some(Vec::new());

        // With an empty quest list only the target is added.
        e.call(UPDATE, &[player, a]);
        check_list(&e, player + 0x6bc, &[]);
        check_list(&e, player + 0x6c4, &[first]);

        let tail = e.mem.alloc(16);
        e.mem.set_u32(quest + 0x4c, a);
        e.mem.set_u32(quest + 0x50, tail);
        e.mem.set_u32(tail, b);
        e.mem.set_u32(tail + 4, tail + 8);
        e.mem.set_u32(tail + 8, completed);
        for item in [a, b, inactive, a, inactive, completed] {
            e.call(UPDATE, &[player, item]);
        }
        check_list(&e, player + 0x6bc, &[completed, inactive, b, a]);
        check_list(&e, player + 0x6c4, &[first, first, second, first]);
        let paths: Vec<_> = e
            .call_log
            .take()
            .unwrap()
            .into_iter()
            .filter_map(|(at, args)| (at == BUILD_PATH).then_some(args))
            .collect();
        let path = |target, flag| vec![player, reference, target + 0x10, flag];
        assert_eq!(
            paths,
            [
                path(first, 0),
                path(first, 0),
                path(second, 1),
                path(first, 0)
            ]
        );

        // The setter itself only clears targets on deselection.
        e.register_double(0x0040_1030, |_, _| Ret::default());
        for selected in [quest, other] {
            e.call(SELECT, &[player, selected]);
            assert_eq!(e.mem.u32(player + 0x6b8), selected);
            check_list(&e, player + 0x6c4, &[first, first, second, first]);
        }
        e.call(SELECT, &[player, 0]);
        assert_eq!(e.mem.u32(player + 0x6b8), 0);
        check_list(&e, player + 0x6c4, &[]);
        check_list(&e, player + 0x6bc, &[completed, inactive, b, a]);

        // An update can append duplicates again. Reading the list rebuilds
        // it in quest order once, then reuses it until forced to refresh.
        e.call(SELECT, &[player, quest]);
        for item in [a, a, b, a] {
            e.call(UPDATE, &[player, item]);
        }
        check_list(&e, player + 0x6c4, &[first, first, second, first]);
        check_targets(&mut e, player, &[first, second], 2);
        check_targets(&mut e, player, &[first, second], 0);
        e.mem.set_u8(player + 0x206, 1);
        check_targets(&mut e, player, &[first, second], 2);

        // Switching changes the expected targets. Finishing the new quest
        // leaves its matching list intact until the dirty flag is set.
        e.call(SELECT, &[player, other]);
        check_targets(&mut e, player, &[third], 1);
        e.mem.set_u8(other + 0x3c, 2);
        check_targets(&mut e, player, &[third], 0);
        e.mem.set_u8(player + 0x206, 1);
        check_targets(&mut e, player, &[], 0);

        e.call(SELECT, &[player, 0]);
        e.mem.set_u8(player + 0x206, 1);
        assert_eq!(e.call(CURRENT_TARGETS, &[player]).u32(), 0);
        assert_eq!(e.mem.u8(player + 0x206), 1);
    }
}

fn check_targets(e: &mut Engine, player: u32, expected: &[u32], paths: usize) {
    e.call_log = Some(Vec::new());
    let list = e.call(CURRENT_TARGETS, &[player]).u32();
    assert_eq!(list, player + 0x6c4);
    check_list(e, list, expected);
    assert_eq!(e.mem.u8(player + 0x206), 0);
    let log = e.call_log.take().unwrap();
    assert_eq!(
        log.iter().filter(|(at, _)| *at == BUILD_PATH).count(),
        paths
    );
}
