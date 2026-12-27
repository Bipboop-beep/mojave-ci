//! A function of the family that a mod replaces is reached from each place the original calls it:
//! stand-ins over the callees answer what the real functions would not, and each caller has to make
//! the original's calls to them, with its words and in its order.

use super::reached::Reached;
use super::*;
use engine_typed::lights::queue as object_queue;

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
