//! A function of the family that a mod replaces is reached from each place the original calls it:
//! stand-ins over the callees answer what the real functions would not, and each caller has to make
//! the original's calls to them, with its words and in its order.

use super::reached::Reached;
use super::*;
use std::cell::RefCell;

trait ReplacedCase {
    fn replaced_case(self) -> Diff;
}

impl ReplacedCase for Diff {
    /// The points and shape draws' families with stand-ins allowed over the draw and shader
    /// families' members.
    fn replaced_case(self) -> Diff {
        self.family_with_doubles(&draw::DRAW)
            .family_with_doubles(&shader::SHADER)
            .family(&dispatch::DISPATCH)
            .family(&render::RENDER)
            .family(&leaf::LEAVES)
            .family(&pathing::PATHING)
            .family(&culling::CULLING)
            .family(&crt::CRT)
            .max_calls(MAX_CALLS)
    }
}

const DECLARATION: u32 = 0x00e6_96a0;
const DECLARATION_WITH_BYTE: u32 = 0x00e6_9790;
const BUILD_QUADS: u32 = 0x00e6_9ea0;
const BUILD_QUADS_WITH_BYTE: u32 = 0x00e6_ab40;
const SET_DECLARATION: u32 = 0x00e8_f040;
const REMAKE_CHIP: u32 = 0x00e8_bfa0;
const LOCK_VERTICES: u32 = 0x00e8_bff0;
const UNLOCK_VERTICES: u32 = 0x00e8_c0d0;

/// With and without the byte array: the declaration's answer goes to the buffer data before its
/// stream is made, and the quads are built only into a block the lock gave. The declaration takes
/// the data's arrays away, so the builder's are those the draw read before it.
#[test]
fn draw_points_reaches_the_replaced_declarations_and_quad_builders() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(0x00e7_0140, packed::draw_points(Ptr<_>, Ptr<_>)))
        .replaced_case()
        .inputs(&[
            Input::Of(&[
                0,
                POINTS_BYTES,
                POINTS_COLORS | POINTS_ANGLES,
                POINTS_COLORS | POINTS_ANGLES | POINTS_BYTES,
                POINTS_REAL_SLOT | POINTS_BYTES,
            ]),
            // The lock gives a block or none; the points.
            Input::Of(&[1, 0]),
            Input::Of(&[2, 1]),
        ])
        .setup(move |e, c| {
            const MADE: u32 = 0x0dec_1a7e;
            let (switches, count) = (c.word(0), c.word(2));
            let (renderer, geometry) = points_world(e, switches, count, ONE, ONE);
            // The count is the low half of the answer.
            set(e, RETS + 0x90, 0x5a5a_0000 | count);
            let data = e.mem.u32(geometry + 0xb8);
            let buffer = e.mem.u32(data + 0x34);
            let chip = e.mem.u32(e.mem.u32(buffer + 0x28));
            let vertex_buffer = e.mem.u32(chip + 8);
            let streams = e.mem.u32(renderer + 0x8bc);
            let bytes = e.mem.u32(data + 0x64);
            let block = e.mem.alloc(4 * 0x28 * count);
            let base = if c.word(1) != 0 { block } else { 0 };
            let [positions, colors, sizes, scales, angles] =
                [0x20, 0x28, 0x4c, 0x54, 0x5c].map(|at| e.mem.u32(data + at));
            let mut quads = vec![renderer, base, positions, colors, sizes, scales, angles];
            let (declaration, build, stride) = if bytes != 0 {
                quads.push(bytes);
                (DECLARATION_WITH_BYTE, BUILD_QUADS_WITH_BYTE, 0x28)
            } else {
                (DECLARATION, BUILD_QUADS, 0x24)
            };
            quads.push(count);
            let mut calls = vec![
                (declaration, vec![renderer]),
                (SET_DECLARATION, vec![buffer, MADE]),
                (REMAKE_CHIP, vec![streams, buffer, 0]),
                (
                    LOCK_VERTICES,
                    vec![streams, vertex_buffer, 0x40, 4 * count * stride, 0x2000],
                ),
            ];
            if base != 0 {
                calls.push((build, quads));
                calls.push((UNLOCK_VERTICES, vec![streams, vertex_buffer]));
            }
            seen.expect(e, calls);
            for addr in [DECLARATION, DECLARATION_WITH_BYTE] {
                seen.stand_in(e, addr, move |e, _| {
                    for at in [0x20, 0x28, 0x4c, 0x54, 0x5c, 0x64] {
                        set(e, data + at, 0);
                    }
                    ret(MADE)
                });
            }
            seen.stand_in(e, LOCK_VERTICES, move |_, _| ret(base));
            for addr in [
                SET_DECLARATION,
                REMAKE_CHIP,
                BUILD_QUADS,
                BUILD_QUADS_WITH_BYTE,
                UNLOCK_VERTICES,
            ] {
                seen.stand_in(e, addr, |_, _| ret(0x5a5a_5a01));
            }
            vec![renderer, geometry]
        })
        .run();
    reached.check();
    report.assert_same();
}

/// The merge gets the shape alone, before the triangle shape's draw gets the shape and the renderer.
#[test]
fn segmented_draw_reaches_the_replaced_merge() {
    const MERGE: u32 = 0x00a8_7040;
    const TRI_SHAPE_DRAW: u32 = 0x00a7_4600;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x00a8_7130,
        shapes::segmented_render_immediate(Ptr<_>, Ptr<_>)
    ))
    .replaced_case()
    // The segments changed or not: the merge is asked either way.
    .inputs(&[Input::Of(TWO_WAYS)])
    .setup(move |e, c| {
        const RENDERER: u32 = 0x1234_5678;
        stand_ins(e);
        let vt = vtable(e, &[]);
        let shape = segmented(e, vt, 3, 0b101, 0b111, c.word(0));
        seen.expect(
            e,
            vec![
                (MERGE, vec![shape]),
                (TRI_SHAPE_DRAW, vec![shape, RENDERER]),
            ],
        );
        for addr in [MERGE, TRI_SHAPE_DRAW] {
            seen.stand_in(e, addr, |_, _| ret(0x5a5a_5a5a));
        }
        vec![shape, RENDERER]
    })
    .run();
    reached.check();
    report.assert_same();
}

const CLEAR_LIST: u32 = 0x00b6_4ec0;
const MEMORY_FREE: u32 = 0x00aa_4060;

/// What the clear does, seen from its hook and the free: the list or node, its next word then, the
/// first list's next word then; for a free also the node's item.
#[derive(Debug, PartialEq, Clone, Copy)]
enum Step {
    Clear(u32, u32, u32),
    Free(u32, u32, u32, u16),
}

#[derive(Default)]
struct Hooked {
    original: Option<AbiFn>,
    /// The first list, and the node that the hook gives the list at the second word.
    list: u32,
    given: Option<(u32, u32)>,
    steps: Vec<Step>,
}

thread_local! {
    static HOOKED: RefCell<Hooked> = RefCell::new(Hooked::default());
}

/// A mod's hook over the clear: notes the call, gives one node a list of its own and hands on.
fn hook(e: &mut Engine, a: &[u32]) -> Ret {
    let original = HOOKED.with(|h| {
        let mut h = h.borrow_mut();
        let step = Step::Clear(a[0], e.mem.u32(a[0] + 4), e.mem.u32(h.list + 4));
        h.steps.push(step);
        if let Some((_, nodes)) = h.given.filter(|g| g.0 == a[0]) {
            e.mem.set_u32(a[0] + 4, nodes);
        }
        h.original.expect("the function under the hook")
    });
    original(e, a)
}

/// The nodes after a list's head.
fn nodes_of(e: &Engine, list: u32) -> Vec<u32> {
    let next = |at: u32| Some(e.mem.u32(at + 4)).filter(|n| *n != 0);
    std::iter::successors(next(list), |n| next(*n)).collect()
}

/// Clears a list of `count` nodes under [`hook`], which gives the third a list of three: the steps,
/// the ones the original takes, and what is left of the head.
fn hooked_clear(e: &mut Engine, original: AbiFn, count: u32) -> (Vec<Step>, Vec<Step>, [u32; 2]) {
    let list = simple_list(e, count);
    let nodes = nodes_of(e, list);
    let given = simple_list(e, 3);
    let nested = nodes_of(e, given);
    let mut expected = vec![Step::Clear(list, nodes[0], nodes[0])];
    for (i, &node) in nodes.iter().enumerate() {
        // The successor is off the node, and the list still names the node.
        expected.push(Step::Clear(node, 0, node));
        if i == 2 {
            for &inner in &nested {
                expected.push(Step::Clear(inner, 0, node));
                expected.push(Step::Free(inner, 0, node, 0));
            }
        }
        expected.push(Step::Free(node, 0, node, 0));
    }
    HOOKED.set(Hooked {
        original: Some(original),
        list,
        given: Some((nodes[2], nested[0])),
        steps: Vec::new(),
    });
    e.register(CLEAR_LIST, hook);
    e.register(MEMORY_FREE, |e, a| {
        HOOKED.with(|h| {
            let mut h = h.borrow_mut();
            let (next, first) = (e.mem.u32(a[1] + 4), e.mem.u32(h.list + 4));
            h.steps.push(Step::Free(a[1], next, first, e.mem.u16(a[1])));
        });
        ret(0)
    });
    e.call(CLEAR_LIST, &[list]);
    let left = [e.mem.u32(list), e.mem.u32(list + 4)];
    (HOOKED.take().steps, expected, left)
}

/// Every node of a long list goes back through the clear's own address, and so do the nodes of a
/// node's list. The comparison can't put a stand-in over the function it compares, so both sides
/// run under a hook that hands on to the function itself.
#[test]
fn list_clear_reaches_its_own_replacement_for_each_node() {
    let mut translations = Vec::new();
    engine::units::funcs(&mut translations);
    let typed = (draw::DRAW.funcs)();
    let find = |all: &[(u32, AbiFn)]| all.iter().find(|f| f.0 == CLEAR_LIST).expect("known").1;
    let (translation, typed) = (find(&translations), find(&typed));
    let mut wrong = Vec::new();
    for count in [3, 40] {
        for (side, original) in [("translation", translation), ("typed", typed)] {
            let mut e = Engine::new_untyped_for_test();
            if side == "typed" {
                e.typed_apply_for_test(&[&draw::DRAW], "");
            }
            let (steps, expected, left) = hooked_clear(&mut e, original, count);
            if steps != expected || left != [0xaaaa_0000, 0] {
                wrong.push(format!(
                    "{side}, {count} nodes: {steps:x?}\n  instead of {expected:x?}\n  left {left:x?}"
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of 4 runs reached the hook by other calls:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
