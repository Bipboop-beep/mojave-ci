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

#[test]
fn doors_to_the_same_destination_share_a_node_and_keep_the_cheaper_arrival() {
    for typed in [false, true] {
        for order in [[0, 1], [1, 0]] {
            check_doors(typed, order, POSITIONS[0], 0, 0.0);
            check_doors(typed, order, POSITIONS[1], 1, 0.0);
            // Equal distances keep the first door in the cell's list.
            check_doors(typed, order, [3., 4., 0.], order[0], 5.0);
        }
    }
}

const POSITIONS: [[f32; 3]; 2] = [[0., 0., 0.], [6., 8., 0.]];
const ARRIVALS: [[f32; 3]; 2] = [[10., 20., 30.], [40., 50., 60.]];

fn check_doors(typed: bool, order: [usize; 2], start: [f32; 3], winner: usize, cost: f32) {
    let mut e = Engine::new_untyped_for_test();
    if typed {
        e.typed_apply_for_test(&[&PATHING], "pathing");
    }
    tds_stand_ins(&mut e);
    let search = tds_search(&mut e, 100.);
    let node = tds_node(&mut e, 0., 0.);
    // Use the node position rather than the search origin.
    e.register_double(0x0059_bb30, |e, a| ret(e.mem.u32(a[0] + 0x24)));
    let source = e.mem.alloc(0xc4);
    let destination = e.mem.alloc(0xc4);
    e.mem.set_u32(node + 0x10, source);
    let parent = tds_node(&mut e, 0., 0.);
    e.mem.set_u32(node + 0x24, parent);
    super::point_at(&mut e, node + 0x18, start.map(f32::to_bits));
    e.mem.set_u32(search + 0x20b4, 1);
    let vt = e.mem.alloc(0x200);
    e.mem.set_u32(vt + 0x1f4, 0x0300_0160);
    e.register_double(0x0300_0160, |_, a| ret(a[0] + 0x30));
    e.register_double(0x0056_8e50, |_, a| ret(a[0] + 0x50));
    e.register_double(0x0043_a320, |_, _| ret(0));
    e.register_double(0x0043_a2b0, move |_, _| ret(destination));
    e.register_double(0x0071_7e50, |_, a| ret(a[0] + 4));
    e.register_double(0x0050_2450, |e, a| {
        e.mem.set_u8(a[3], 0);
        ret(1)
    });
    let doors = [0, 1].map(|i| {
        let d = e.mem.alloc(0x60);
        e.mem.set_u32(d, vt);
        super::point_at(&mut e, d + 0x30, POSITIONS[i].map(f32::to_bits));
        super::point_at(&mut e, d + 0x54, ARRIVALS[i].map(f32::to_bits));
        d
    });
    let data = e.mem.alloc(8);
    e.mem.set_u32(data, doors[order[0]]);
    e.mem.set_u32(data + 4, doors[order[1]]);
    e.register_double(0x0054_db50, move |e, a| {
        super::embed_array(e, a[1], data, 2, 2);
        ret(0)
    });
    let buffer = e.mem.alloc(8);
    e.register_double(0x007c_b2e0, super::b28_push);
    let out = super::array(&mut e, buffer, 0, 2);
    assert!(e.call(0x006f_36d0, &[search, node, out]).bool());
    assert_eq!(e.mem.u32(out + 8), 1 + u32::from(order[0] != winner));
    let found = e.mem.u32(buffer);
    // A cheaper door enqueues the same updated node a second time.
    if order[0] != winner {
        assert_eq!(e.mem.u32(buffer + 4), found);
    }
    assert_eq!(e.mem.u32(found + 0x10), destination);
    assert_eq!(e.mem.u32(found + 0x14), doors[winner]);
    assert_eq!(e.mem.u32(found), cost.to_bits());
    for (i, v) in ARRIVALS[winner].iter().enumerate() {
        assert_eq!(e.mem.u32(found + 0x18 + i as u32 * 4), v.to_bits());
    }
}
