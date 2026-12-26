//! Branching teleport-door searches at 006f3fb0 in FalloutNV.exe 1.4.0.525.
use super::{ret, tds_bucket0, tds_node, tds_search, tds_search_vtable, tds_stand_ins};
use engine_core::prelude::*;
use engine_typed::pathing::PATHING;

const GATHER: u32 = 0x0300_0130;
const IS_GOAL: u32 = 0x006f_3b00;

// Both branches start with cost + estimate = 5. Their ends have equal
// estimates but different costs. Only the neighbours are supplied by the graph.
#[test]
fn door_search_breaks_ties_by_insertion_order_and_keeps_the_first_best_estimate() {
    for typed in [false, true] {
        for reverse in [false, true] {
            for reachable in [false, true] {
                check_route(typed, reverse, reachable);
            }
        }
    }
}

fn check_route(typed: bool, reverse: bool, reachable: bool) {
    let mut e = Engine::new_untyped_for_test();
    if typed {
        e.typed_apply_for_test(&[&PATHING], "pathing");
    }
    tds_stand_ins(&mut e);
    let search = tds_search(&mut e, 100.0);
    let start = tds_node(&mut e, 0.0, 10.0);
    let left = tds_node(&mut e, 2.0, 3.0);
    let right = tds_node(&mut e, 4.0, 1.0);
    let end_left = tds_node(&mut e, 3.0, 0.0);
    let end_right = tds_node(&mut e, 8.0, 0.0);
    tds_bucket0(&mut e, search + 0x1ff4, start);
    tds_search_vtable(&mut e, search, GATHER, IS_GOAL);
    for node in [start, left, right, end_left, end_right] {
        let cell = e.mem.alloc(4);
        e.mem.set_u32(node + 0x10, cell);
    }
    let goal_cell = if reachable {
        e.mem.u32(end_left + 0x10)
    } else {
        e.mem.alloc(4)
    };
    e.mem.set_u32(search + 0x2094, goal_cell);
    let data = e.mem.alloc(8);
    e.register_double(GATHER, move |e, a| {
        let count = if a[1] == start {
            e.mem.set_u32(data, if reverse { right } else { left });
            e.mem.set_u32(data + 4, if reverse { left } else { right });
            2
        } else if a[1] == left || a[1] == right {
            e.mem
                .set_u32(data, if a[1] == left { end_left } else { end_right });
            1
        } else {
            0
        };
        e.mem.set_u32(a[2] + 4, data);
        e.mem.set_u32(a[2] + 8, count);
        e.mem.set_u32(a[2] + 12, 2);
        ret(0)
    });
    e.call_log = Some(Vec::new());
    let result = e.call(0x006f_3fb0, &[search]).u32();
    let visited: Vec<_> = e
        .call_log
        .take()
        .unwrap()
        .into_iter()
        .filter(|(at, _)| *at == IS_GOAL)
        .map(|(_, args)| args[1])
        .collect();
    let expected = match (reverse, reachable) {
        (false, false) => vec![start, right, left, end_left, end_right],
        (false, true) => vec![start, right, left, end_left],
        (true, false) => vec![start, left, end_left, right, end_right],
        (true, true) => vec![start, left, end_left],
    };
    assert_eq!(visited, expected);
    assert_eq!(result, if reachable { end_left } else { 0 });
    let best = if reachable || reverse {
        end_left
    } else {
        end_right
    };
    assert_eq!(e.mem.u32(search + 0x2048), best);
    let parent = e.mem.u32(best + 0x24);
    assert_eq!(parent, if best == end_left { left } else { right });
    assert_eq!(e.mem.u32(parent + 0x24), start);
}
