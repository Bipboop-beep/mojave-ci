//! A function of the family that a mod replaces is reached from each place the original calls it:
//! stand-ins over the callees answer what the real functions would not, and each caller has to make
//! the original's calls to them, with its words and in its order.

use super::reached::{Reached, LOCAL};
use super::*;

/// A `bool` or `u16` answer with other bits set in the rest of EAX, which the callers ignore.
fn low(answer: u32) -> Ret {
    ret(0x5a5a_0000 | answer)
}

const BUILD_IN_SPACE: u32 = 0x006c_e8b0;

/// Four spaces and three doors: the first door and the last space are reached by the calls around
/// the loop, the two spaces between by its one call.
#[test]
fn teleport_door_path_reaches_a_replaced_build_in_space() {
    const DOOR_SEARCH: u32 = 0x006f_34e0;
    const LINKED_POSITION: u32 = 0x0056_8fa0;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x006c_9b20,
        builder_build::build_teleport_door_path(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006c_9b20)
    .translation_calls_plainly(&tds_plain(0x006f_3460))
    .inputs(&[Input::Of(&[4, 1, 2, 3])]) // the first call that answers false
    .setup(move |e, case| {
        let (this, _, _) = pb26_builder(e, &[0, 0], 0, 1);
        pb26_search(e, 1);
        pb_teleport_search(e, 1);
        let spaces = e.mem.alloc(4 * 0xc);
        let links = e.mem.alloc(3 * 0x10);
        let doors = [0, 1, 2].map(|i| {
            let door = e.mem.alloc(0x20);
            point_at(e, door + 0x10, [ONE, TWO, i]);
            e.mem.set_u32(links + 0x10 * i, door);
            point_at(e, links + 0x10 * i + 4, [HALF, i, TEN]);
            door
        });
        e.register_double(DOOR_SEARCH, move |e, a| {
            for (array, data, size) in [(a[3], spaces, 4), (a[3] + 0x10, links, 3)] {
                e.mem.set_u32(array + 4, data);
                e.mem.set_u32(array + 8, size);
                e.mem.set_u32(array + 0xc, size);
            }
            ret(1)
        });
        e.register(LINKED_POSITION, |_, a| ret(a[0] + 0x10));
        let all = [doors[0], doors[1], doors[2], 0]
            .into_iter()
            .zip(0..)
            .map(|(door, i)| {
                let words = vec![this, LOCAL, LOCAL, spaces + 0xc * i, door];
                (BUILD_IN_SPACE, words)
            });
        let fails = case.word(0);
        seen.expect(e, all.take(fails as usize + 1).collect());
        let mut call = 0;
        seen.stand_in(e, BUILD_IN_SPACE, move |_, _| {
            call += 1;
            low(u32::from(call != fails + 1))
        });
        vec![this]
    })
    .run();
    reached.check();
    report.assert_same();
}

const VERTEX_POINT: u32 = 0x0068_f0a0;
const EDGE: u32 = 0x0068_efd0;
const EDGE_FLAG: u32 = 0x0068_f1d0;
const HAS_LINK: u32 = 0x0068_f200;
const LINK: u32 = 0x0068_f2c0;
const EDGE_INFO: u32 = 0x0068_f230;
const MESH_INFO: u32 = 0x0068_efb0;
const MATCHING_EDGE: u32 = 0x0068_f460;
const TRIANGLE_AT: u32 = 0x0055_8dd0;

/// The triangle's address in `mesh`.
fn triangle_of(e: &Engine, mesh: u32, index: u32) -> u32 {
    e.mem.u32(mesh + 0x3c) + 0x10 * index
}

/// Each lookup of the triangle answers another one, so each of the three calls shows by its own
/// receiver. The edge's real flag is clear.
#[test]
fn edge_info_reaches_its_replaced_reads() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f230,
        navmesh::edge_info(Ptr<_>, u16, i32) -> u32
    ))
    .common()
    .plain(0x0068_f230)
    // The calls made: all three, up to a link of none, or the flag's alone.
    .inputs(&[Input::Of(&[3, 2, 1])])
    .setup(move |e, case| {
        let w = world(e);
        let calls = case.word(0);
        let found = e.mem.alloc(0x100);
        let all = [
            (TRIANGLE_AT, vec![w.mesh + 0x38, 1]),
            (EDGE_FLAG, vec![found, 2]),
            (TRIANGLE_AT, vec![w.mesh + 0x38, 1]),
            (LINK, vec![found + 0x10, 2]),
            (TRIANGLE_AT, vec![w.mesh + 0x38, 1]),
            (LINK, vec![found + 0x20, 2]),
        ];
        seen.expect(e, all.into_iter().take(2 * calls as usize).collect());
        let mut lookups = 0;
        seen.stand_in(e, TRIANGLE_AT, move |_, _| {
            lookups += 1;
            ret(found + 0x10 * (lookups - 1))
        });
        seen.stand_in(e, EDGE_FLAG, move |_, _| low(u32::from(calls > 1)));
        let mut links = 0;
        seen.stand_in(e, LINK, move |_, _| {
            links += 1;
            low(if calls == 2 { 0xffff } else { 5 * links })
        });
        vec![w.mesh, 1, 2]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// Both answers are the same buffer, filled anew by each call: the first point has to be copied
/// before the second call.
#[test]
fn edge_points_reach_a_replaced_vertex_lookup() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f0c0,
        navmesh::edge_points(Ptr<_>, u16, i32, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .plain(0x0068_f0c0)
    // Triangle 1 is (1, 3, 2).
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, case| {
        let w = world(e);
        let edge = case.word(0);
        let vertices = [1, 3, 2, 1];
        let expected = [0, 1].map(|i| (VERTEX_POINT, vec![w.mesh, vertices[(edge + i) as usize]]));
        seen.expect(e, expected.to_vec());
        let buffer = e.mem.alloc(0xc);
        let mut call = 0;
        seen.stand_in(e, VERTEX_POINT, move |e, a| {
            call += 1;
            point_at(e, buffer, [call, a[1], TEN]);
            ret(buffer)
        });
        let (a, b) = (e.mem.alloc(0xc), e.mem.alloc(0xc));
        vec![w.mesh, 1, edge, a, b]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// The first vertex lookup changes the pair's second index, which the original reads after that
/// call. The pair's replacement returns another address than the pair's, which nobody reads.
#[test]
fn edge_vertices_reach_the_replaced_pair_and_vertex_lookup() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f040,
        navmesh::edge_vertices(Ptr<_>, Ptr, u16, i32) -> Ptr
    ))
    .common()
    .plain(0x0068_f040)
    .inputs(&[Input::Of(TRIANGLES), Input::Of(&[0, 1, 2])])
    .setup(move |e, case| {
        let w = world(e);
        let expected = vec![
            (EDGE, vec![w.mesh, LOCAL, case.word(0), case.word(1)]),
            (VERTEX_POINT, vec![w.mesh, 0x8007]),
            (VERTEX_POINT, vec![w.mesh, 11]),
        ];
        seen.expect(e, expected);
        let pair = std::rc::Rc::new(Cell::new(0));
        let place = pair.clone();
        seen.stand_in(e, EDGE, move |e, a| {
            place.set(a[1]);
            e.mem.set_u32(a[1], 0x0009_8007);
            ret(0xdead_0000)
        });
        seen.stand_in(e, VERTEX_POINT, move |e, a| {
            if a[1] == 0x8007 {
                e.mem.set_u16(pair.get() + 2, 11);
            }
            ret(0x0301_0000 + 0xc * a[1])
        });
        vec![w.mesh, e.mem.alloc(8), case.word(0), case.word(1)]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// The matching edge of triangle 0's edge 1, real link 1 and real flag clear, with all five of its
/// replaceable reads replaced.
#[test]
fn matching_edge_reaches_its_replaced_reads() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f460,
        navmesh::matching_edge(Ptr<_>, u16, i32, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(MATCHING_EDGE)
    // No link; within the mesh, found and not; across meshes, found and not.
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, case| {
        let w = world(e);
        let (linked, across) = (case.word(0) != 0, case.word(0) > 2);
        let found = case.word(0) % 2 == 1;
        let source = triangle_of(e, w.mesh, 0);
        // The replaced reads name triangle 2 of the mesh, or the other mesh's only one.
        let other = if across {
            triangle_of(e, w.other, 0)
        } else {
            triangle_of(e, w.mesh, 2)
        };
        let own_info = 0x0bad_f00d;
        let change_mesh = case.word(0) == 5;
        let reverse_mesh = if change_mesh { e.mem.alloc(4) } else { w.other };
        let slot = std::rc::Rc::new(Cell::new(0));
        let saved = slot.clone();
        if change_mesh {
            e.register_double(0x0068_f2e0, move |e, a| {
                saved.set(a[1]);
                e.mem.set_u32(a[1], w.other);
                low(1)
            });
        }
        let infos = e.mem.alloc(0x18);
        for (at, info) in [(infos, w.other_info), (infos + 0xc, own_info)] {
            e.mem.set_u32(at + 4, info);
            e.mem.set_u16(at + 8, 0);
        }
        let mut expected = vec![(HAS_LINK, vec![source, 1])];
        if linked {
            expected.push((EDGE_FLAG, vec![source, 1]));
        }
        if across {
            expected.extend([
                (EDGE_INFO, vec![w.mesh, 0, 1]),
                (EDGE_FLAG, vec![other, 0]),
                (EDGE_FLAG, vec![other, 1]),
                (EDGE_INFO, vec![reverse_mesh, 0, 1]),
                (EDGE_FLAG, vec![other, 2]),
                (EDGE_INFO, vec![reverse_mesh, 0, 2]),
                (MESH_INFO, vec![w.mesh]),
            ]);
        } else if linked {
            expected.extend([
                (LINK, vec![source, 1]),
                (EDGE_FLAG, vec![other, 0]),
                (EDGE_FLAG, vec![other, 1]),
                (LINK, vec![other, 1]),
                (EDGE_FLAG, vec![other, 2]),
                (LINK, vec![other, 2]),
            ]);
        }
        seen.expect(e, expected);
        seen.stand_in(e, HAS_LINK, move |_, _| low(u32::from(linked)));
        // The other triangle's edge 0 is of the wrong kind, 1 and 2 of the right one.
        seen.stand_in(e, EDGE_FLAG, move |e, a| {
            if change_mesh && a[0] == other {
                e.mem.set_u32(slot.get(), reverse_mesh);
            }
            low(u32::from(if a[0] == source || a[1] != 0 {
                across
            } else {
                !across
            }))
        });
        seen.stand_in(e, LINK, move |_, a| {
            low(match (a[0] == source, a[1]) {
                (true, _) => 2,
                (false, 2) if found => 0,
                _ => 7,
            })
        });
        seen.stand_in(e, EDGE_INFO, move |_, a| {
            ret(match (a[0] == w.mesh, a[2]) {
                (true, _) => infos,
                (false, 2) => infos + 0xc,
                _ => 0,
            })
        });
        seen.stand_in(e, MESH_INFO, move |_, _| {
            ret(if found { own_info } else { 0 })
        });
        let o = outs(e);
        vec![w.mesh, 0, 1, o, o + 4, o + 8]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// The other mesh's triangle count puts another mesh into the slot. The original reads the slot
/// again for the triangle (0068f529), after the count's call at 0068f514.
#[test]
fn matching_edge_reads_the_mesh_again_after_the_count() {
    const COUNT: u32 = 0x0055_8200;
    const TRIANGLE: u32 = 0x0055_82f0;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f460,
        navmesh::matching_edge(Ptr<_>, u16, i32, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(MATCHING_EDGE)
    .inputs(&[Input::Of(&[0])])
    .setup(move |e, _| {
        let w = world(e);
        let source = triangle_of(e, w.mesh, 0);
        let other = triangle_of(e, w.other, 0);
        let later_mesh = e.mem.alloc(4);
        let info = e.mem.alloc(0xc);
        e.mem.set_u32(info + 4, w.other_info);
        let slot = std::rc::Rc::new(Cell::new(0));
        let saved = slot.clone();
        e.register_double(0x0068_f2e0, move |e, a| {
            saved.set(a[1]);
            e.mem.set_u32(a[1], w.other);
            low(1)
        });
        seen.expect(
            e,
            vec![
                (COUNT, vec![w.mesh]),
                (TRIANGLE, vec![w.mesh, 0]),
                (HAS_LINK, vec![source, 1]),
                (EDGE_FLAG, vec![source, 1]),
                (EDGE_INFO, vec![w.mesh, 0, 1]),
                (COUNT, vec![w.other]),
                (TRIANGLE, vec![later_mesh, 0]),
                (EDGE_FLAG, vec![other, 0]),
                (EDGE_FLAG, vec![other, 1]),
                (EDGE_FLAG, vec![other, 2]),
            ],
        );
        seen.stand_in(e, COUNT, move |e, a| {
            if a[0] == w.other {
                e.mem.set_u32(slot.get(), later_mesh);
            }
            ret(1)
        });
        seen.stand_in(e, TRIANGLE, move |_, a| {
            ret(if a[0] == w.mesh { source } else { other })
        });
        seen.stand_in(e, HAS_LINK, |_, _| low(1));
        seen.stand_in(e, EDGE_FLAG, move |_, a| low(u32::from(a[0] == source)));
        seen.stand_in(e, EDGE_INFO, move |_, _| ret(info));
        let o = outs(e);
        vec![w.mesh, 0, 1, o, o + 4, o + 8]
    })
    .run();
    reached.check();
    report.assert_same();
}

#[test]
fn matching_edge_ref_passes_the_original_output_slots() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f340,
        navmesh::matching_edge_ref(Ptr<_>, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x0068_f340)
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let w = world(e);
        let edge = e.mem.alloc(12);
        e.mem.set_u32(edge + 4, 0x7777_8002);
        e.mem.set_u32(edge + 8, 2);
        let found = case.word(0);
        let mut calls = vec![(MATCHING_EDGE, vec![w.mesh, 0x8002, 2, LOCAL, LOCAL, LOCAL])];
        if found != 0 {
            calls.push((MESH_INFO, vec![w.other]));
        }
        seen.expect(e, calls);
        seen.stand_in(e, MATCHING_EDGE, move |e, a| {
            assert_eq!((a[4], a[5]), (a[3] + 8, a[3] + 4));
            assert_eq!((e.mem.u32(a[3]), e.mem.u32(a[5])), (0, u32::MAX));
            search(e, a, w.other, found)
        });
        seen.stand_in(e, MESH_INFO, |_, _| ret(0x0bad_f00d));
        vec![w.mesh, edge, outs(e)]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// A search that finds another mesh, triangle and edge than the real one.
fn search(e: &mut Engine, a: &[u32], mesh: u32, found: u32) -> Ret {
    e.mem.set_u32(a[3], mesh);
    e.mem.set_u16(a[4], 0x8003);
    e.mem.set_u32(a[5], 9);
    low(found)
}

/// The form that holds the mesh found hands the search a slot of its own.
#[test]
fn matching_edge_held_reaches_the_replaced_search() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f3b0,
        navmesh::matching_edge_held(Ptr<_>, u16, i32, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(0x0068_f3b0)
    // The mesh the search leaves in the slot starts at null.
    .local_at(MATCHING_EDGE, 3, 4)
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let w = world(e);
        let o = outs(e);
        e.mem.set_u32(o, 0);
        let expected = vec![w.mesh, 3, 0xffff_fffe, LOCAL, o + 4, o + 8];
        seen.expect(e, vec![(MATCHING_EDGE, expected)]);
        let found = case.word(0);
        seen.stand_in(e, MATCHING_EDGE, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 0, "the slot starts at null");
            search(e, a, w.other, found)
        });
        vec![w.mesh, 3, 0xffff_fffe, o, o + 4, o + 8]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// The edge record's form, which takes the triangle's low half of its word.
#[test]
fn matching_edge_of_reaches_the_replaced_search() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f670,
        navmesh::matching_edge_of(Ptr<_>, Ptr<_>, Ptr) -> bool
    ))
    .common()
    .plain(0x0068_f670)
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let w = world(e);
        let edge = e.mem.alloc(0xc);
        e.mem.set_u32(edge + 4, 0x7777_8002);
        e.mem.set_u32(edge + 8, 0xffff_fffe);
        let o = outs(e);
        let expected = vec![w.mesh, 0x8002, 0xffff_fffe, o, o + 4, o + 8];
        seen.expect(e, vec![(MATCHING_EDGE, expected)]);
        let found = case.word(0);
        seen.stand_in(e, MATCHING_EDGE, move |e, a| search(e, a, w.other, found));
        vec![w.mesh, edge, o]
    })
    .run();
    reached.check();
    report.assert_same();
}

const MAP_BASE_DESTROY: u32 = 0x0069_b730;

/// The map's destructor hands on to the base's after the buckets are cleared.
#[test]
fn map_destroy_reaches_a_replaced_base_destructor() {
    const CLEAR_BUCKETS: u32 = 0x0043_8af0;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(0x0069_b6d0, vertex_map::map_destroy(Ptr)))
        .common()
        .plain(0x0069_b6d0)
        .inputs(&[Input::Flag])
        .setup(move |e, _| {
            stand_ins(e);
            let map = e.mem.alloc(0x10);
            seen.expect(
                e,
                vec![(CLEAR_BUCKETS, vec![map]), (MAP_BASE_DESTROY, vec![map])],
            );
            for addr in [CLEAR_BUCKETS, MAP_BASE_DESTROY] {
                seen.stand_in(e, addr, |_, _| ret(0));
            }
            vec![map]
        })
        .run();
    reached.check();
    report.assert_same();
}

/// The base's own deleting destructor calls it before the block is freed.
#[test]
fn map_base_delete_reaches_a_replaced_base_destructor() {
    const FREE: u32 = 0x0040_1030;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0069_b870,
        vertex_map::vertex_map_base_delete(Ptr, u32) -> Ptr
    ))
    .common()
    .plain(0x0069_b870)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, case| {
        stand_ins(e);
        let map = e.mem.alloc(0x10);
        let mut expected = vec![(MAP_BASE_DESTROY, vec![map])];
        if case.word(0) & 1 != 0 {
            expected.push((FREE, vec![map]));
        }
        seen.expect(e, expected);
        for addr in [MAP_BASE_DESTROY, FREE] {
            seen.stand_in(e, addr, |_, _| ret(0));
        }
        vec![map, case.word(0)]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// The hash is another than the real one, with a high word the division has to leave out.
#[test]
fn hash_index_reaches_a_replaced_key_hash() {
    const KEY_HASH: u32 = 0x0069_b640;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0069_b620,
        vertex_map::vertex_key_hash_index(Ptr, u32, u32) -> u32
    ))
    .common()
    .plain(0x0069_b620)
    .local_at(KEY_HASH, 0, 8)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[7, 1, 0x25])])
    .setup(move |e, case| {
        stand_ins(e);
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map + 4, case.word(2));
        seen.expect(e, vec![(KEY_HASH, vec![LOCAL])]);
        let key = [case.word(0), case.word(1)];
        seen.stand_in(e, KEY_HASH, move |e, a| {
            assert_eq!([e.mem.u32(a[0]), e.mem.u32(a[0] + 4)], key);
            Ret {
                eax: key[0].wrapping_mul(3) ^ key[1],
                edx: 0x5a5a_5a5a,
                ..Ret::default()
            }
        });
        vec![map, case.word(0), case.word(1)]
    })
    .run();
    reached.check();
    report.assert_same();
}

#[test]
fn teleport_path_reloads_request_and_solution() {
    const FIELD: u32 = 0x006c_9900;
    const DEST: u32 = 0x006a_9540;
    const ORIGIN: u32 = 0x0048_d150;
    const INCOMPLETE: u32 = 0x006c_9fa0;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x006c_9b20,
        builder_build::build_teleport_door_path(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006c_9b20)
    .translation_calls_plainly(&tds_plain(0x006f_3460))
    // A single space, then a failure building the middle or last of three.
    .inputs(&[Input::Of(&[0, 2, 3])])
    .setup(move |e, case| {
        let (this, request, _) = pb26_builder(e, &[0, 0], 0, 1);
        pb26_search(e, 1);
        pb_teleport_search(e, 1);
        let fail = case.word(0);
        let n = if fail == 0 { 1 } else { 3 };
        let spaces = e.mem.alloc(3 * 0xc);
        let links = e.mem.alloc(2 * 0x10);
        for i in 0..2 {
            let door = e.mem.alloc(0x20);
            e.mem.set_u32(links + i * 0x10, door);
        }
        e.register_double(0x006f_34e0, move |e, a| {
            for (array, data, size) in [(a[3], spaces, n), (a[3] + 0x10, links, n - 1)] {
                e.mem.set_u32(array + 4, data);
                e.mem.set_u32(array + 8, size);
                e.mem.set_u32(array + 0xc, size);
            }
            ret(1)
        });
        e.register(0x0056_8fa0, |_, a| ret(a[0] + 0x10));
        let next = e.mem.alloc(5 * 0xb0);
        let solution = e.mem.alloc(0x44);
        let mut getters = vec![FIELD, DEST, ORIGIN];
        match fail {
            0 => getters.extend([DEST, ORIGIN]),
            2 => getters.push(ORIGIN),
            _ => getters.extend([ORIGIN, DEST]),
        }
        let mut expected: Vec<_> = getters
            .into_iter()
            .zip(0..)
            .map(|(addr, i)| (addr, vec![next + i * 0xb0]))
            .collect();
        if fail != 0 {
            expected.push((INCOMPLETE, vec![solution, 1]));
        }
        seen.expect(e, expected);
        e.register_double(0x0073_cb80, move |e, _| {
            e.mem.set_u32(this, next);
            ret(0)
        });
        for (addr, answer) in [(FIELD, 7), (DEST, request + 0x34), (ORIGIN, request + 0xc)] {
            seen.stand_in(e, addr, move |e, _| {
                let current = e.mem.u32(this);
                e.mem.set_u32(this, current + 0xb0);
                ret(answer)
            });
        }
        let mut call = 0;
        e.register_double(BUILD_IN_SPACE, move |e, _| {
            call += 1;
            if call == fail {
                e.mem.set_u32(this + 4, solution);
            }
            low(u32::from(call != fail))
        });
        seen.stand_in(e, INCOMPLETE, |_, _| ret(7));
        vec![this]
    })
    .run();
    reached.check();
    report.assert_same();
}

#[test]
fn matching_edge_reloads_mesh_after_count() {
    const TRIANGLE: u32 = 0x0055_82f0;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f460,
        navmesh::matching_edge(Ptr<_>, u16, i32, Ptr, Ptr, Ptr) -> bool
    ))
    .common()
    .plain(MATCHING_EDGE)
    .setup(move |e, _| {
        let w = world(e);
        let slot = std::rc::Rc::new(Cell::new(0));
        let saved = slot.clone();
        e.register_double(0x0068_f2e0, move |e, a| {
            saved.set(a[1]);
            e.mem.set_u32(a[1], w.other);
            low(1)
        });
        e.register_double(0x0055_8200, move |e, _| {
            if slot.get() != 0 {
                e.mem.set_u32(slot.get(), w.mesh);
            }
            ret(5)
        });
        seen.expect(
            e,
            vec![(TRIANGLE, vec![w.mesh, 3]), (TRIANGLE, vec![w.mesh, 0])],
        );
        seen.stand_in(e, TRIANGLE, move |e, a| {
            ret(triangle_of(e, w.mesh, if a[1] == 3 { 3 } else { 1 }))
        });
        let o = outs(e);
        vec![w.mesh, 3, 0, o, o + 4, o + 8]
    })
    .run();
    reached.check();
    report.assert_same();
}

#[test]
fn check_mesh_reaches_link_and_portal_reads() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0068_f6d0,
        navmesh::check_mesh(Ptr<_>, u32) -> bool
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .common()
    .cell_refs()
    .plain(0x0068_f6d0)
    .setup(move |e, _| {
        let w = world(e);
        let vt = e.mem.alloc(0xa0);
        e.mem.set_u32(vt + 0x90, VT_FN + 0x90);
        e.register(VT_FN + 0x90, |_, _| Ret::default());
        let cell = e.mem.alloc(CELL_SIZE);
        e.mem.set_u32(cell, vt);
        e.mem.set_u32(cell + CELL_WORLD_SPACE, 0x0400_0000);
        e.mem.set_u32(w.mesh + 0x24, cell);
        check_mesh_stubs(e, cell);
        let mut expected = Vec::new();
        for t in 0..4 {
            for edge in 0..3 {
                if (t, edge) != (3, 0) {
                    expected.push((HAS_LINK, vec![triangle_of(e, w.mesh, t), edge]));
                }
            }
        }
        expected.push((EDGE_INFO, vec![w.mesh, 3, 0]));
        seen.expect(e, expected);
        seen.stand_in(e, HAS_LINK, |_, _| low(0));
        let portal = e.mem.alloc(0xc);
        e.mem.set_u32(portal + 4, w.other_info);
        e.mem.set_u16(portal + 8, 1);
        seen.stand_in(e, EDGE_INFO, move |_, _| ret(portal));
        vec![w.mesh, 0]
    })
    .run();
    reached.check();
    report.assert_same();
}

#[test]
fn cells_touching_triangle_reaches_replaced_vertices() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0069_1350,
        navmesh::cells_touching_triangle(Ptr<_>, u16, Ptr<_>) -> u32
    ))
    .common()
    .plain(0x0069_1350)
    .setup(move |e, _| {
        let w = world(e);
        navmesh_grid_stubs(e);
        e.register(0x0084_54f0, |_, _| ret(0));
        e.register_double(0x0069_14e0, |_, _| low(0));
        let data = e.mem.alloc(0x40);
        let out = array(e, data, 0, 4);
        let point = e.mem.alloc(12);
        point_at(e, point, [ONE, TWO, HALF]);
        seen.expect(e, (0..3).map(|i| (VERTEX_POINT, vec![w.mesh, i])).collect());
        seen.stand_in(e, VERTEX_POINT, move |_, _| ret(point));
        vec![w.mesh, 0, out]
    })
    .run();
    reached.check();
    report.assert_same();
}

#[test]
fn side_povs_reloads_the_triangle_array() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(0x006a_f500, smoother_pov::side_povs(Ptr)))
        .common()
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .plain(0x006a_f500)
        .inputs(&inputs(&[
            &[Input::F32, Input::F32, Input::Word],
            &P3,
            &P3,
            &[Input::Word, Input::Word],
        ]))
        .max_cases(1)
        .setup(move |e, case| {
            let args = pov29_setup(2, 2)(e, case);
            let slot = args[0] + 0x207c;
            let triangles = e.mem.u32(slot);
            let data = e.mem.u32(triangles + 4);
            let replacement = e.mem.alloc(0x10);
            let ends = [0x006b_3180, 0x006b_31a0];
            seen.expect(
                e,
                ends.into_iter()
                    .flat_map(|addr| [(addr, vec![triangles]), (addr, vec![replacement])])
                    .collect(),
            );
            for (addr, element) in ends.into_iter().zip([data + 0x14, data]) {
                let mut first = true;
                seen.stand_in(e, addr, move |e, _| {
                    e.mem
                        .set_u32(slot, if first { replacement } else { triangles });
                    first = false;
                    ret(element)
                });
            }
            args
        })
        .run();
    reached.check();
    report.assert_same();
}
