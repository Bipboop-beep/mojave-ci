//! A function of the family that a mod replaces is reached from each place the original calls it:
//! stand-ins over the callees answer what the real functions would not, and each caller has to make
//! the original's calls to them, with its words and in its order.

use super::reached::{Call, Reached};
use super::*;
use engine_typed::lights::queue as object_queue;
use std::cell::RefCell;

/// A `bool` or `u8` answer with other bits set in the rest of EAX, which the callers ignore.
fn low(answer: u32) -> Ret {
    ret(0x5a5a_5a00 | answer)
}

trait ReplacedCase {
    fn replaced_case(self) -> Diff;
}

impl ReplacedCase for Diff {
    /// The lights family's comparison with stand-ins allowed over its members.
    fn replaced_case(self) -> Diff {
        self.family_with_doubles(&lights::LIGHTS)
            .family(&leaf::LEAVES)
            .max_calls(MAX_CALLS)
    }
}

const UPDATE_GEOMETRY: u32 = 0x00b5_b260;
const UPDATE_GEOMETRY_LIST: u32 = 0x00b5_b410;
const UPDATE_TREE: u32 = 0x00b5_c490;
const UPDATE_TREE_LIST: u32 = 0x00b5_c5c0;

/// A geometry and a node, each with the parent's candidates or none, and an object whose lights
/// are collected first: its list goes to the walk before the array is freed.
#[test]
fn update_start_reaches_the_replaced_updates() {
    const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;
    const SCRAP_FREE: u32 = 0x00aa_5610;
    const HEAP: u32 = 0x0e77_0000;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x00b5_dac0,
        object_queue::update_start(u32, u32, u32, u32) -> u8
    ))
    .replaced_case()
    // A geometry, a node, one collected; the parent's kind.
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(move |e, case| {
        queue::queue_stand_ins(e);
        let (kind, parent_kind) = (case.word(0), case.word(1));
        let node = queue::scene_node(e, &[]);
        let object = if kind == 0 {
            geometry(e, true, 1, true)
        } else {
            object(e, 0xb0, 0, 0, OTHER_RTTI)
        };
        let parent = queue::parent(e, parent_kind, &[]);
        e.mem.set_u32(object + 0x18, parent);
        let array = e.mem.alloc(0x10);
        let (skip, collect) = (0x5a5a_5a00, u32::from(kind == 2));
        let rooms = if parent_kind == 1 { parent } else { 0 };
        let others = if parent_kind == 2 { parent } else { 0 };
        let update = vec![object, node, skip, rooms, others];
        seen.expect(
            e,
            match kind {
                0 => vec![(UPDATE_GEOMETRY, update)],
                1 => vec![(UPDATE_TREE, update)],
                _ => vec![
                    (UPDATE_TREE_LIST, vec![object, node, array, skip]),
                    (SCRAP_FREE, vec![HEAP, array]),
                ],
            },
        );
        e.register_double(SCRAP_ALLOCATE, move |_, _| ret(array));
        for addr in [UPDATE_GEOMETRY, UPDATE_TREE, UPDATE_TREE_LIST, SCRAP_FREE] {
            seen.stand_in(e, addr, |_, _| low(0));
        }
        vec![object, node, skip, collect]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// A node with five children, one of them a node with two: every geometry of the walk, in order.
fn walk_of(e: &mut Engine, case: &Case) -> (u32, [u32; 5]) {
    let root = tree(e, case, 0, 1);
    let child = |e: &Engine, node: u32, i: u32| e.mem.u32(e.mem.u32(node + 0xa0) + 4 * i);
    let inner = child(e, root, 3);
    let geometries = [
        child(e, root, 0),
        child(e, root, 1),
        child(e, inner, 0),
        child(e, inner, 1),
        child(e, root, 4),
    ];
    (root, geometries)
}

/// The answer 0 of one geometry of [`walk_of`] or of none, and that function's own words.
fn walk_inputs() -> [Input; 3] {
    [
        Input::Of(&[5, 0, 2, 4]),
        Input::F32Swept(ONE),
        Input::F32Swept(ONE),
    ]
}

/// The geometries' answers are and-ed: one that answers 0 makes the walk's 0, whichever it is.
#[test]
fn object_walk_reaches_the_replaced_geometry_update() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x00b5_c490,
        object_queue::update_tree(u32, u32, u32, u32, u32) -> u8
    ))
    .replaced_case()
    .inputs(&walk_inputs())
    .setup(move |e, case| {
        queue::queue_stand_ins(e);
        let (root, geometries) = walk_of(e, case);
        let given = [0x1111_0000, 0x2222_0000, 0x3333_0000, 0x4444_0000];
        let update = |&g: &u32| {
            let mut words = vec![g];
            words.extend(given);
            (UPDATE_GEOMETRY, words)
        };
        seen.expect(e, geometries.iter().map(update).collect());
        let zero = geometries.get(case.word(0) as usize).copied();
        seen.stand_in(e, UPDATE_GEOMETRY, move |_, a| {
            low(if Some(a[0]) == zero { 2 } else { 3 })
        });
        let mut words = vec![root];
        words.extend(given);
        words
    })
    .run();
    reached.check();
    report.assert_same();
}

/// The same walk with the lights given.
#[test]
fn object_list_walk_reaches_the_replaced_geometry_update() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x00b5_c5c0,
        object_queue::update_tree_list(u32, u32, u32, u32) -> u8
    ))
    .replaced_case()
    .inputs(&walk_inputs())
    .setup(move |e, case| {
        queue::queue_stand_ins(e);
        let (root, geometries) = walk_of(e, case);
        let given = [0x1111_0000, 0x2222_0000, 0x3333_0000];
        let update = |&g: &u32| {
            let mut words = vec![g];
            words.extend(given);
            (UPDATE_GEOMETRY_LIST, words)
        };
        seen.expect(e, geometries.iter().map(update).collect());
        let zero = geometries.get(case.word(0) as usize).copied();
        seen.stand_in(e, UPDATE_GEOMETRY_LIST, move |_, a| {
            low(if Some(a[0]) == zero { 2 } else { 3 })
        });
        let mut words = vec![root];
        words.extend(given);
        words
    })
    .run();
    reached.check();
    report.assert_same();
}

const ADD_TRI_GEOM: u32 = 0x00b9_f480;
const PARSE_FRUSTUM: u32 = 0x00b9_f5b0;
const PARSE_RADIUS: u32 = 0x00b9_f6a0;
const WITHIN_FRUSTUM: u32 = 0x00b9_bbb0;
const WITHIN_RADIUS: u32 = 0x00b9_dae0;

/// A light with planes `mask` active.
fn plain_light(e: &mut Engine, mask: u32, cast: u8) -> u32 {
    let ni = object(e, 0x100, 0, 0, OTHER_RTTI);
    light(e, &[[0; 4]; 6], mask, ni, 0, cast)
}

/// The walks are given what the object's `IsNode` answers, the add the object itself and not what
/// its `IsTriBasedGeom` answers.
#[test]
fn add_object_reaches_the_replaced_walks_and_add() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(0x00ba_0110, walk::add_object(Ptr<_>, u32)))
        .replaced_case()
        // A geometry, a node; the light casts shadows.
        .inputs(&[Input::Flag, Input::Flag])
        .setup(move |e, case| {
            stand_ins(e);
            let bound = block(e, 0x10, &[ONE, TWO, HALF, ONE]);
            let cast_result = block(e, 0xb0, &[]);
            e.mem.set_u32(cast_result + 0x20, bound);
            let l = plain_light(e, 0, case.word(1) as u8);
            let (given, call): (u32, Call) = if case.word(0) == 0 {
                let g = object(e, 0xd0, 0, cast_result, OTHER_RTTI);
                (g, (ADD_TRI_GEOM, vec![l, g]))
            } else {
                let walk = if case.word(1) == 0 {
                    PARSE_RADIUS
                } else {
                    PARSE_FRUSTUM
                };
                let n = object(e, 0xb0, cast_result, 0, OTHER_RTTI);
                (n, (walk, vec![l, cast_result]))
            };
            seen.expect(e, vec![call]);
            for addr in [ADD_TRI_GEOM, PARSE_FRUSTUM, PARSE_RADIUS] {
                seen.stand_in(e, addr, |_, _| ret(0));
            }
            vec![l, given]
        })
        .run();
    reached.check();
    report.assert_same();
}

/// A geometry of a walk's case, whose second `IsTriBasedGeom` answers another word than the first:
/// itself, its bound (its own or the null one), and that second answer.
fn cast_twice(e: &mut Engine, with_bound: bool) -> (u32, u32, u32) {
    const TRI_SLOT_FN: u32 = VT_FN + 0x300;
    let g = object(e, 0xd0, 0, 0, OTHER_RTTI);
    let bound = if with_bound {
        block(e, 0x10, &[ONE, TWO, HALF, ONE])
    } else {
        0
    };
    e.mem.set_u32(g + 0x20, bound);
    let vt = e.mem.u32(g);
    e.mem.set_u32(vt + 0x1c, TRI_SLOT_FN);
    let mut casts = 0;
    e.register_double(TRI_SLOT_FN, move |_, _| {
        casts += 1;
        ret(0x7100_0000 + casts)
    });
    let bound = if with_bound { bound } else { NULL_BOUND };
    (g, bound, 0x7100_0002)
}

/// The bound test's answer; a bound or none.
const PARSE_INPUTS: [Input; 2] = [Input::Of(&[1, 0]), Input::Flag];

/// The frustum walk adds the object, not what a cast answers.
#[test]
fn frustum_walk_reaches_the_replaced_bound_test_and_add() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(0x00b9_f5b0, walk::parse_frustum(Ptr<_>, u32)))
        .replaced_case()
        .inputs(&PARSE_INPUTS)
        .setup(move |e, case| {
            stand_ins(e);
            let (g, bound, _) = cast_twice(e, case.word(1) != 0);
            let l = plain_light(e, 0x3f, 1);
            let within = case.word(0);
            let calls = [(WITHIN_FRUSTUM, vec![l, bound]), (ADD_TRI_GEOM, vec![l, g])];
            seen.expect(e, calls.into_iter().take(1 + within as usize).collect());
            seen.stand_in(e, WITHIN_FRUSTUM, move |_, _| low(within));
            seen.stand_in(e, ADD_TRI_GEOM, |_, _| ret(0));
            vec![l, g]
        })
        .run();
    reached.check();
    report.assert_same();
}

/// The radius walk adds what the second cast answers.
#[test]
fn radius_walk_reaches_the_replaced_bound_test_and_add() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(0x00b9_f6a0, walk::parse_radius(Ptr<_>, u32)))
        .replaced_case()
        .inputs(&PARSE_INPUTS)
        .setup(move |e, case| {
            stand_ins(e);
            let (g, bound, second) = cast_twice(e, case.word(1) != 0);
            let l = plain_light(e, 0x3f, 0);
            let ni = e.mem.u32(l + 0xf8);
            let within = case.word(0);
            let calls = [
                (WITHIN_RADIUS, vec![l, bound, ni, ONE]),
                (ADD_TRI_GEOM, vec![l, second]),
            ];
            seen.expect(e, calls.into_iter().take(1 + within as usize).collect());
            seen.stand_in(e, WITHIN_RADIUS, move |_, _| low(within));
            seen.stand_in(e, ADD_TRI_GEOM, |_, _| ret(0));
            vec![l, g]
        })
        .run();
    reached.check();
    report.assert_same();
}

thread_local! {
    /// The function under the hook, and each call the hook got: the object and the plane mask.
    static HOOKED: RefCell<(Option<AbiFn>, Vec<(u32, u32)>)> = const { RefCell::new((None, Vec::new())) };
}

/// A mod's hook over a walk: notes the call, hands it on and leaves the light's mask changed, which
/// the walk that called it has to put right when it ends.
fn hook(e: &mut Engine, a: &[u32]) -> Ret {
    let mask_at = a[0] + 0x1a4;
    let mask = e.mem.u32(mask_at);
    let original = HOOKED.with(|h| {
        let mut h = h.borrow_mut();
        h.1.push((a[1], mask));
        h.0.expect("the function under the hook")
    });
    let answer = original(e, a);
    e.mem.set_u32(mask_at, e.mem.u32(mask_at) + 0x100);
    answer
}

/// Runs the walk at `addr` under [`hook`] over three levels of children: the names and masks of
/// the calls, and the mask at the end.
fn hooked_walk(e: &mut Engine, addr: u32, original: AbiFn) -> (Vec<(&'static str, u32)>, u32) {
    const FIFTY: u32 = 0x4248_0000;
    const TEN: u32 = 0x4120_0000;
    const HUNDRED: u32 = 0x42c8_0000;
    stand_ins(e);
    let place = |e: &mut Engine, object: u32, [x, y, r]: [u32; 3]| {
        let bound = block(e, 0x10, &[x, y, 0, r]);
        e.mem.set_u32(object + 0x20, bound);
        object
    };
    let node = |e: &mut Engine, children: &[u32], at: [u32; 3]| {
        let n = object(e, 0xb0, 0, 0, OTHER_RTTI);
        let vt = e.mem.u32(n);
        e.mem.set_u32(vt + VT_SLOTS, n);
        let base = block(e, 4 * children.len() as u32, children);
        e.mem.set_u32(n + 0xa0, base);
        e.mem.set_u16(n + 0xa6, children.len() as u16);
        place(e, n, at)
    };
    // Plane 0 keeps x above 0, plane 1 y: `inner` is inside the first, `innermost` inside both.
    let [leaf_c, leaf_d, leaf_e] = [[FIFTY, FIFTY, TEN], [FIFTY, 0, TEN], [0, 0, TEN]].map(|at| {
        let g = geometry(e, false, 0, false);
        place(e, g, at)
    });
    let innermost = node(e, &[leaf_c], [FIFTY, FIFTY, TEN]);
    let inner = node(e, &[innermost, leaf_d], [FIFTY, 0, TEN]);
    let root = node(e, &[inner, leaf_e], [0, 0, HUNDRED]);
    let mut planes = [[0; 4]; 6];
    planes[0] = [ONE, 0, 0, 0];
    planes[1] = [0, ONE, 0, 0];
    let ni = object(e, 0x100, 0, 0, OTHER_RTTI);
    e.mem.set_u32(ni + 0xe0, 0x447a_0000);
    let l = light(e, &planes, 3, ni, 0, 1);
    HOOKED.set((Some(original), Vec::new()));
    e.register(addr, hook);
    e.call(addr, &[l, root]);
    let names = [
        (root, "root"),
        (inner, "inner"),
        (innermost, "innermost"),
        (leaf_c, "leaf c"),
        (leaf_d, "leaf d"),
        (leaf_e, "leaf e"),
    ];
    let name = |object| names.iter().find(|n| n.0 == object).expect("known").1;
    let calls = HOOKED.take().1;
    let calls = calls.into_iter().map(|(o, mask)| (name(o), mask)).collect();
    (calls, e.mem.u32(l + 0x1a4))
}

/// Every child of a walk goes back through the walk's own address, on each level, and each level
/// restores the mask it began with. The comparison can't put a stand-in over the function it
/// compares, so both sides run under a hook that hands on to the function itself.
fn reaches_its_own_replacement(addr: u32, expected: &[(&str, u32)]) {
    let mut translations = Vec::new();
    engine::units::funcs(&mut translations);
    let typed = (lights::LIGHTS.funcs)();
    let find = |all: &[(u32, AbiFn)]| all.iter().find(|f| f.0 == addr).expect("known").1;
    let mut e = Engine::new_untyped_for_test();
    let translation = hooked_walk(&mut e, addr, find(&translations));
    let mut e = Engine::new_untyped_for_test();
    e.typed_apply_for_test(&[&lights::LIGHTS], "");
    let typed = hooked_walk(&mut e, addr, find(&typed));
    let expected = (expected.to_vec(), 0x103);
    assert_eq!(
        [("translation", translation), ("typed", typed)],
        [("translation", expected.clone()), ("typed", expected)]
    );
}

#[test]
fn frustum_walk_reaches_its_own_replacement_for_each_child() {
    reaches_its_own_replacement(
        PARSE_FRUSTUM,
        &[
            ("root", 3),
            ("inner", 3),
            ("innermost", 2),
            ("leaf c", 0),
            ("leaf d", 0x102),
            ("leaf e", 0x103),
        ],
    );
}

#[test]
fn radius_walk_reaches_its_own_replacement_for_each_child() {
    reaches_its_own_replacement(
        PARSE_RADIUS,
        &[
            ("root", 3),
            ("inner", 3),
            ("innermost", 3),
            ("leaf c", 3),
            ("leaf d", 0x103),
            ("leaf e", 0x103),
        ],
    );
}

/// Enter through a test address so the recursive call can be replaced independently.
fn check_recursive_walk((addr, typed): (u32, engine_core::AbiFn)) {
    let mut translations = Vec::new();
    engine_bs::units::funcs(&mut translations);
    let translation = translations.iter().find(|row| row.0 == addr).unwrap().1;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new((0x0ff0_1230, typed))
        .translation(translation)
        .replaced_case()
        .inputs(&[Input::Flag, Input::Of(&[1, 48])])
        .setup(move |e, case| {
            queue::queue_stand_ins(e);
            let bound = block(e, 16, &[0, 0, 0, ONE]);
            let node = |e: &mut Engine, child: u32| {
                let n = object(e, 0xb0, 0, 0, OTHER_RTTI);
                let vt = e.mem.u32(n);
                e.mem.set_u32(vt + VT_SLOTS, n);
                e.mem.set_u32(n + 0x20, bound);
                let children = block(e, 4, &[child]);
                e.mem.set_u32(n + 0xa0, children);
                e.mem.set_u16(n + 0xa6, 1);
                n
            };
            let child = node(e, 0);
            let mut root = child;
            for _ in 0..case.word(1) {
                root = node(e, root);
            }
            let indexed = case.word(0) != 0;
            e.register_double(0x0065_3290, move |_, a| ret(if indexed { a[0] } else { 0 }));
            e.register_double(0x00b5_aa40, |e, a| ret(e.mem.u32(e.mem.u32(a[0] + 0xa0))));
            let mut words = vec![root, 0x1111, 0x2222, 0x3333];
            if addr == UPDATE_TREE {
                words.push(0x4444);
            }
            if case.word(1) == 1 {
                let mut expected = words.clone();
                expected[0] = child;
                seen.expect(e, vec![(addr, expected)]);
                seen.stand_in(e, addr, |_, _| low(2));
            } else {
                seen.expect(e, vec![]);
            }
            words
        })
        .run();
    reached.check();
    report.assert_same();
}

#[test]
fn replaced_recursive_lighting_walk() {
    check_recursive_walk(
        entry!(0x00b5_c490, object_queue::update_tree(u32, u32, u32, u32, u32) -> u8),
    );
}

#[test]
fn replaced_recursive_lighting_list_walk() {
    check_recursive_walk(
        entry!(0x00b5_c5c0, object_queue::update_tree_list(u32, u32, u32, u32) -> u8),
    );
}
