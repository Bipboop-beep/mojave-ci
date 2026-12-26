//! Objective transitions at 005ec5d0, checked against the GOG 1.4.0.525 executable.
use engine_core::prelude::*;
use engine_typed::{forms::FORMS, scripts::SCRIPTS};

const ADD_CHANGE: u32 = 0x7400_0048;
const SELECT: u32 = 0x0095_29d0;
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
