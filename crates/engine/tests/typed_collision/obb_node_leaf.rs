use super::query_support::{
    alloc_floats, map_collision_globals, register_alloc_stubs, register_unitize_stubs,
    ROUNDING_BY_THREAD, UNITIZE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::collision::{obb_leaf, obb_node, COLLISION};
use engine_typed::dispatch::DISPATCH;
use engine_typed::forms::FORMS;
use engine_typed::pathing::PATHING;

const FAKE_IS_LEAF: u32 = 0x00fa_5000;
const FAKE_IS_NODE: u32 = 0x00fa_5004;
const FAKE_TEST_SLOT: u32 = 0x00fa_5008;
const FAKE_FIND_SLOT: u32 = 0x00fa_500c;
const FAKE_RAY_SLOT: u32 = 0x00fa_5010;
const FAKE_DTOR_SLOT: u32 = 0x00fa_5014;
const FAKE_CB_A: u32 = 0x00fa_5020;
const FAKE_CB_B: u32 = 0x00fa_5024;
const MATRIX_EIGEN: u32 = 0x00a5_9980;
const RAY_HITS_TRIANGLE: u32 = 0x00ea_db90;

fn make_owner(e: &mut Engine) -> u32 {
    let owner = e.mem.alloc(0xa0);
    // Identity world transform at +0x68.
    let xf = [
        1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0,
    ];
    for (i, v) in xf.iter().enumerate() {
        e.mem.set_f32(owner + 0x68 + 4 * i as u32, *v);
    }
    owner
}

fn make_node(e: &mut Engine, leaf_fn: u32, center: [f32; 3], vel: [f32; 3]) -> u32 {
    let vt = e.mem.alloc(0x18);
    e.mem.set_u32(vt, FAKE_DTOR_SLOT);
    e.mem.set_u32(vt + 4, leaf_fn);
    e.mem.set_u32(vt + 8, FAKE_TEST_SLOT);
    e.mem.set_u32(vt + 0x0c, FAKE_FIND_SLOT);
    e.mem.set_u32(vt + 0x10, FAKE_RAY_SLOT);
    let n = e.mem.alloc(0x98);
    e.mem.set_u32(n, vt);
    let axes = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    for i in 0..3u32 {
        e.mem.set_f32(n + 4 + 4 * i, center[i as usize]);
        e.mem.set_f32(n + 0x40 + 4 * i, center[i as usize]);
        e.mem.set_f32(n + 0x34 + 4 * i, 1.0);
        e.mem.set_f32(n + 0x70 + 4 * i, 1.0);
    }
    for (i, v) in axes.iter().enumerate() {
        e.mem.set_f32(n + 0x10 + 4 * i as u32, *v);
        e.mem.set_f32(n + 0x4c + 4 * i as u32, *v);
    }
    let root = e.mem.alloc(0x54);
    e.mem.set_f32(root + 4, 1.0);
    for i in 0..3u32 {
        e.mem.set_f32(root + 0x10 + 4 * i, vel[i as usize]);
    }
    e.mem.set_u32(n + 0x7c, root);
    n
}

fn attach_triangle(e: &mut Engine, leaf: u32, pts: [[f32; 3]; 3]) {
    for (i, pt) in pts.iter().enumerate() {
        let p = alloc_floats(e, pt);
        e.mem.set_u32(leaf + 0x8c + 4 * i as u32, p);
    }
}

#[test]
fn obb_node_covariance_fit_and_report() {
    Diff::new(entry!(
        0x00eb_8ae0,
        obb_node::compute_covariance(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32, Ptr)
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        map_collision_globals(e);
        let node = e.mem.alloc(0x8c);
        let out = e.mem.alloc(0x24);
        let tris = e.mem.alloc(12);
        for (i, idx) in [0u16, 1, 2, 1, 2, 3].iter().enumerate() {
            e.mem.set_u16(tris + 2 * i as u32, *idx);
        }
        let verts = alloc_floats(
            e,
            &[0.0, 0.0, 0.0, 2.0, 0.5, 0.0, 0.3, 1.8, 0.4, 1.5, 2.0, 1.2],
        );
        let areas = alloc_floats(e, &[1.5, 2.25]);
        let cents = alloc_floats(e, &[0.7, 0.7, 0.1, 1.2, 1.4, 0.5]);
        let order = e.mem.alloc(8);
        e.mem.set_u32(order, 0);
        e.mem.set_u32(order + 4, 1);
        let (first, last) = if c.word(0) == 0 { (0, 1) } else { (1, 1) };
        vec![node, out, tris, verts, areas, cents, first, last, order]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_94e0,
        obb_node::fit_box(Ptr, u32, Ptr, Ptr, Ptr, Ptr, u32, u32, Ptr)
    ))
    .family(&COLLISION)
    .family(&DISPATCH)
    .goes_by_address(&[MATRIX_EIGEN])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        map_collision_globals(e);
        e.register(MATRIX_EIGEN, |e, a| {
            let axes = a[2];
            for (i, v) in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
                .iter()
                .enumerate()
            {
                e.mem.set_f32(axes + 4 * i as u32, *v);
            }
            Ret::default()
        });
        let node = e.mem.alloc(0x8c);
        let tris = e.mem.alloc(6);
        e.mem.set_u16(tris, 0);
        e.mem.set_u16(tris + 2, 1);
        e.mem.set_u16(tris + 4, 2);
        let verts = alloc_floats(e, &[0.0, 0.0, 0.0, 2.0, 0.5, 0.0, 0.3, 1.8, 0.4]);
        let areas = alloc_floats(e, &[1.5]);
        let cents = alloc_floats(e, &[0.7, 0.7, 0.1]);
        let order = e.mem.alloc(4);
        e.mem.set_u32(order, 0);
        vec![node, 0x7777, tris, verts, areas, cents, 0, 0, order]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_9a50,
        obb_node::report_collision(Ptr, Ptr) -> u32
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let case = c.word(0);
        e.register_double(FAKE_CB_A, move |_, _| {
            (if case == 1 {
                2u32
            } else if case == 2 {
                1
            } else {
                0
            })
            .into_ret()
        });
        e.register_double(FAKE_CB_B, move |_, _| {
            (if case == 3 { 2u32 } else { 0 }).into_ret()
        });
        let make_obj = |e: &mut Engine, cb: u32, on_owner: bool| {
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(data + 0x38, cb);
            let obj = e.mem.alloc(0x20);
            let own = e.mem.alloc(0x20);
            if on_owner {
                e.mem.set_u32(own + 0x1c, data);
            } else {
                e.mem.set_u32(obj + 0x1c, data);
            }
            (obj, own)
        };
        let (o1, w1) = make_obj(e, FAKE_CB_A, case == 2);
        let (o2, w2) = make_obj(e, FAKE_CB_B, case == 3);
        let rec = e.mem.alloc(0x40);
        if case != 0 {
            e.mem.set_u32(rec, o1);
            e.mem.set_u32(rec + 4, o2);
            e.mem.set_u32(rec + 8, w1);
            e.mem.set_u32(rec + 0x0c, w2);
        }
        e.mem.set_u32(rec + 0x20, 0x1111);
        e.mem.set_u32(rec + 0x2c, 0x2222);
        vec![e.mem.alloc(0x8c), rec]
    })
    .run()
    .assert_same();
}

#[test]
fn obb_node_tree_queries_and_box_box() {
    Diff::new(entry!(
        0x00eb_9180,
        obb_node::test_collision(Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&COLLISION)
    .family(&FORMS)
    .family(&LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        e.register(FAKE_IS_LEAF, |_, _| 1u32.into_ret());
        e.register(FAKE_IS_NODE, |_, _| 0u32.into_ret());
        e.register(FAKE_TEST_SLOT, |_, _| 0u32.into_ret());
        let own_a = make_owner(e);
        let own_b = make_owner(e);
        let case = c.word(0);
        let a = make_node(
            e,
            if case == 3 {
                FAKE_IS_LEAF
            } else {
                FAKE_IS_NODE
            },
            [0.0; 3],
            [0.0; 3],
        );
        let b = if case == 0 {
            0
        } else {
            let pos = if case == 1 {
                [10.0, 0.0, 0.0]
            } else {
                [0.2, 0.0, 0.0]
            };
            make_node(
                e,
                if case == 4 {
                    FAKE_IS_LEAF
                } else {
                    FAKE_IS_NODE
                },
                pos,
                [0.0; 3],
            )
        };
        if b != 0 && case >= 3 {
            let l1 = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            let r1 = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            let l2 = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            let r2 = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            e.mem.set_u32(a + 0x80, l1);
            e.mem.set_u32(a + 0x84, r1);
            e.mem.set_u32(b + 0x80, l2);
            e.mem.set_u32(b + 0x84, r2);
        }
        let d = if case == 2 { 0 } else { 2 };
        vec![a, b, own_a, own_b, d, 2, 1, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_9430,
        obb_node::find_intersections(Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32) -> u32
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        map_collision_globals(e);
        let ans = if c.word(0) == 2 { 1u32 } else { 0u32 };
        e.register_double(FAKE_RAY_SLOT, move |_, _| ans.into_ret());
        let own = make_owner(e);
        let n = make_node(e, FAKE_IS_NODE, [0.0; 3], [0.0; 3]);
        let l = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
        let r = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
        e.mem.set_u32(n + 0x80, l);
        e.mem.set_u32(n + 0x84, r);
        let orig = alloc_floats(
            e,
            if c.word(0) == 0 {
                &[10.0, 10.0, 10.0]
            } else {
                &[-3.0, 0.0, 0.0]
            },
        );
        let dir = alloc_floats(e, &[1.0, 0.0, 0.0]);
        vec![n, orig, dir, 0, 0, own, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_9b00,
        obb_node::box_box_collision(Ptr, Ptr, u32, u32, u32, u32, Ptr) -> u32
    ))
    .family(&COLLISION)
    .family(&PATHING)
    .family(&LEAVES)
    .goes_by_address(&[UNITIZE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        map_collision_globals(e);
        register_unitize_stubs(e);
        let (cb, vb) = match c.word(0) {
            0 => ([0.5, 0.0, 0.0], [0.0; 3]),         // resting
            1 => ([4.0, 0.0, 0.0], [-4.0, 0.0, 0.0]), // moving contact
            _ => ([10.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // moving miss
        };
        let a = make_node(e, FAKE_IS_NODE, [0.0; 3], [0.0; 3]);
        let b = make_node(e, FAKE_IS_NODE, cb, vb);
        let hit = e.mem.alloc(4);
        vec![a, b, 0, 0, 0, 0, hit]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_9cc0,
        obb_node::find_collisions(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, Ptr) -> u32
    ))
    .family(&COLLISION)
    .family(&FORMS)
    .family(&PATHING)
    .family(&LEAVES)
    .goes_by_address(&[UNITIZE])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        map_collision_globals(e);
        register_unitize_stubs(e);
        e.register(FAKE_IS_LEAF, |_, _| 1u32.into_ret());
        e.register(FAKE_IS_NODE, |_, _| 0u32.into_ret());
        e.register(FAKE_FIND_SLOT, |_, _| 0u32.into_ret());
        let own_a = make_owner(e);
        let own_b = make_owner(e);
        let case = c.word(0);
        let a = make_node(
            e,
            if case == 3 {
                FAKE_IS_LEAF
            } else {
                FAKE_IS_NODE
            },
            [0.0; 3],
            [0.0; 3],
        );
        let b = if case == 0 {
            0
        } else {
            make_node(e, FAKE_IS_NODE, [0.2, 0.0, 0.0], [0.0; 3])
        };
        if b != 0 && case >= 3 {
            let l1 = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            let r1 = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            e.mem.set_u32(a + 0x80, l1);
            e.mem.set_u32(a + 0x84, r1);
            e.mem.set_u32(b + 0x80, l1);
            e.mem.set_u32(b + 0x84, r1);
        }
        let hit = e.mem.alloc(4);
        let d = if case == 1 { 0 } else { 2 };
        vec![a, b, 0, 0, own_a, own_b, d, 2, 1, 1, hit]
    })
    .run()
    .assert_same();
}

#[test]
fn obb_leaf_lifecycle_and_triangle_math() {
    Diff::new(entry!(
        0x00eb_6b50,
        obb_leaf::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_alloc_stubs(e, true);
        e.register(FAKE_DTOR_SLOT, |_, _| Ret::default());
        let n = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
        if c.word(0) != 0 {
            let l = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            let r = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            e.mem.set_u32(n + 0x80, l);
            e.mem.set_u32(n + 0x84, r);
        }
        vec![n, c.word(0) & 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00eb_8ab0, obb_leaf::node_destruct(Ptr)))
        .family(&COLLISION)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(FAKE_DTOR_SLOT, |_, _| Ret::default());
            let n = make_node(e, FAKE_IS_NODE, [0.0; 3], [0.0; 3]);
            let l = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            let r = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            if c.word(0) >= 1 {
                e.mem.set_u32(n + 0x80, l);
            }
            if c.word(0) == 2 {
                e.mem.set_u32(n + 0x84, r);
            }
            vec![n]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00eb_6b70, obb_leaf::has_children(Ptr) -> u32))
        .family(&COLLISION)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let n = e.mem.alloc(0x8c);
            match c.word(0) {
                1 => e.mem.set_u32(n + 0x80, 0x1000),
                2 => e.mem.set_u32(n + 0x84, 0x2000),
                _ => {}
            }
            vec![n]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00eb_6b90,
        obb_leaf::construct(Ptr, u32, Ptr, Ptr, Ptr, u32) -> Ptr
    ))
    .family(&COLLISION)
    .family(&DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x0045_7990, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
    .setup(|e, _| {
        map_collision_globals(e);
        let leaf = e.mem.alloc(0x98);
        let tris = e.mem.alloc(12);
        for (i, idx) in [0u16, 1, 2].iter().enumerate() {
            e.mem.set_u16(tris + 2 * i as u32, *idx);
        }
        let verts = alloc_floats(e, &[0.0, 0.0, 0.0, 2.3, 0.4, -0.2, 0.5, 1.9, 0.7]);
        let kept = e.mem.alloc(36);
        vec![leaf, 0x7777, tris, verts, kept, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_72b0,
        obb_leaf::barycentric_weights(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        let a = alloc_floats(e, &[2.0, 0.0, 0.0]);
        let b = alloc_floats(e, &[0.0, 2.0, 0.0]);
        let c = alloc_floats(e, &[0.0, 0.0, 0.0]);
        let pt = alloc_floats(e, &[0.5, 0.7, 0.0]);
        let out = e.mem.alloc(12);
        vec![a, b, c, pt, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_7440,
        obb_leaf::edge_plane_crossing(f32, Ptr, f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| {
        let normal = if c.word(0) == 6 {
            alloc_floats(e, &[0.13, -0.21, 0.93])
        } else {
            alloc_floats(e, &[0.0, 0.0, 1.0])
        };
        let (p0, p1, vel) = match c.word(0) {
            0 => ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), // start edge on plane
            1 => ([0.0, 0.0, -1.0], [1.0, 0.0, 1.0], [0.0, 0.0, 0.5]), // start crosses + path
            2 => ([0.0, 0.0, -1.0], [1.0, 0.0, -1.0], [0.0, 0.0, 2.0]), // both paths cross
            3 => ([0.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 0.0]), // p0 path stays on plane
            4 => ([0.0, 0.0, -2.0], [1.0, 0.0, -2.0], [0.0, 0.0, 2.0]), // end edge on plane
            6 => ([0.3, 0.7, -1.7], [1.2, -0.4, -0.6], [-0.3, 0.2, 2.3]), // p1 crosses first
            7 => ([0.1, 0.7, -0.4], [1.3, 0.2, -1.8], [0.7, -0.1, 1.1]), // path then end edge
            8 => ([0.2, 0.6, 1.1], [1.7, 0.3, 0.0], [-0.5, 0.4, 0.0]), // p1 stays on plane
            9 => ([0.2, 0.6, 1.1], [1.7, 0.3, -0.4], [-0.5, 0.4, 0.7]), // start then p1
            _ => ([0.0, 0.0, 2.0], [1.0, 0.0, 3.0], [0.0, 0.0, 1.0]), // no crossing
        };
        let (p0, p1, vel) = (
            alloc_floats(e, &p0),
            alloc_floats(e, &p1),
            alloc_floats(e, &vel),
        );
        let (ta, pa, tb, pb) = (
            e.mem.alloc(4),
            e.mem.alloc(12),
            e.mem.alloc(4),
            e.mem.alloc(12),
        );
        vec![
            1.0f32.to_bits(),
            normal,
            0.0f32.to_bits(),
            vel,
            p0,
            p1,
            ta,
            pa,
            tb,
            pb,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn obb_leaf_triangle_contacts_and_queries() {
    Diff::new(entry!(
        0x00eb_7dc0,
        obb_leaf::edge_triangle_contact(Ptr, Ptr, Ptr, Ptr, f32, Ptr, f32, Ptr, Ptr) -> u32
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let v0 = alloc_floats(e, &[0.0, 0.0, 0.0]);
        let v1 = alloc_floats(e, &[2.0, 0.0, 0.0]);
        let v2 = alloc_floats(e, &[0.0, 2.0, 0.0]);
        let tri = e.mem.alloc(12);
        e.mem.set_u32(tri, v0);
        e.mem.set_u32(tri + 4, v1);
        e.mem.set_u32(tri + 8, v2);
        let normal = alloc_floats(e, &[0.0, 0.0, 1.0]);
        let (p0, p1, vel) = match c.word(0) {
            0 => ([0.5, 0.5, -1.0], [0.5, 0.5, 1.0], [0.0, 0.0, 0.0]), // inside at t=0
            1 => ([-1.0, 0.5, -1.0], [1.0, 0.5, 1.0], [1.0, 0.0, 1.0]), // a[0] < 0 cut
            2 => ([0.5, -1.0, -1.0], [0.5, 1.0, 1.0], [0.0, 1.0, 1.0]), // a[1] < 0 cut
            3 => ([2.0, 2.0, -1.0], [0.2, 0.2, 1.0], [-1.0, -1.0, 1.0]), // a[2] < 0 cut
            _ => ([5.0, 5.0, 5.0], [6.0, 5.0, 5.0], [0.0, 0.0, 1.0]),  // miss
        };
        let (p0, p1, vel) = (
            alloc_floats(e, &p0),
            alloc_floats(e, &p1),
            alloc_floats(e, &vel),
        );
        let bt = alloc_floats(e, &[100.0]);
        let bp = e.mem.alloc(12);
        vec![
            p0,
            p1,
            tri,
            normal,
            0.0f32.to_bits(),
            vel,
            1.0f32.to_bits(),
            bt,
            bp,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_8250,
        obb_leaf::triangle_edges_contact(Ptr, Ptr, Ptr, f32, Ptr, Ptr) -> u32
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        let make_tri = |e: &mut Engine, pts: [[f32; 3]; 3]| {
            let t = e.mem.alloc(12);
            for (i, pt) in pts.iter().enumerate() {
                let value = alloc_floats(e, pt);
                e.mem.set_u32(t + 4 * i as u32, value);
            }
            t
        };
        let a = make_tri(e, [[0.5, 0.5, -1.0], [0.5, 0.5, 1.0], [1.0, 0.5, -1.0]]);
        let b = make_tri(e, [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]]);
        let vel = alloc_floats(e, &[0.0, 0.0, 1.0]);
        let bt = alloc_floats(e, &[100.0]);
        let bp = e.mem.alloc(12);
        vec![a, b, vel, 1.0f32.to_bits(), bt, bp]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_83b0,
        obb_leaf::leaves_triangle_contact(Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        map_collision_globals(e);
        let a = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0, 0.0, 1.0]);
        let b = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
        attach_triangle(e, a, [[0.5, 0.5, -1.0], [0.5, 0.5, 1.0], [1.0, 0.5, -1.0]]);
        let z = if c.word(0) == 0 { 0.0 } else { 10.0 };
        attach_triangle(e, b, [[0.0, 0.0, z], [2.0, 0.0, z], [0.0, 2.0, z]]);
        let ot = e.mem.alloc(4);
        let op = e.mem.alloc(12);
        vec![a, b, ot, op]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_85d0,
        obb_leaf::triangle_collision(Ptr, Ptr, u32, u32, u32, u32, Ptr) -> u32
    ))
    .family(&COLLISION)
    .goes_by_address(&[UNITIZE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        map_collision_globals(e);
        register_unitize_stubs(e);
        let a = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0, 0.0, 1.0]);
        let b = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
        attach_triangle(e, a, [[0.5, 0.5, -1.0], [0.5, 0.5, 1.0], [1.0, 0.5, -1.0]]);
        let z = if c.word(0) == 0 { 0.0 } else { 10.0 };
        attach_triangle(e, b, [[0.0, 0.0, z], [2.0, 0.0, z], [0.0, 2.0, z]]);
        let hit = e.mem.alloc(4);
        vec![a, b, 0, 0, 0, 0, hit]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_8680,
        obb_leaf::test_collision(Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&COLLISION)
    .family(&FORMS)
    .family(&LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(FAKE_IS_LEAF, |_, _| 1u32.into_ret());
        e.register(FAKE_IS_NODE, |_, _| 0u32.into_ret());
        e.register(FAKE_TEST_SLOT, |_, _| 0u32.into_ret());
        let own_a = make_owner(e);
        let own_b = make_owner(e);
        let a = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
        let pos = if c.word(0) == 0 {
            [10.0, 0.0, 0.0]
        } else {
            [0.2, 0.0, 0.0]
        };
        let b = make_node(
            e,
            if c.word(0) == 1 {
                FAKE_IS_LEAF
            } else {
                FAKE_IS_NODE
            },
            pos,
            [0.0; 3],
        );
        if c.word(0) == 3 {
            let l = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            let r = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            e.mem.set_u32(b + 0x80, l);
            e.mem.set_u32(b + 0x84, r);
        }
        vec![a, b, own_a, own_b, 0, 2, 1, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_8790,
        obb_leaf::find_collisions(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, Ptr) -> u32
    ))
    .family(&COLLISION)
    .family(&FORMS)
    .family(&PATHING)
    .family(&LEAVES)
    .goes_by_address(&[UNITIZE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        map_collision_globals(e);
        register_unitize_stubs(e);
        e.register(FAKE_IS_LEAF, |_, _| 1u32.into_ret());
        e.register(FAKE_IS_NODE, |_, _| 0u32.into_ret());
        e.register(FAKE_FIND_SLOT, |_, _| 0u32.into_ret());
        let own_a = make_owner(e);
        let own_b = make_owner(e);
        let a = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
        attach_triangle(e, a, [[0.5, 0.5, -1.0], [0.5, 0.5, 1.0], [1.0, 0.5, -1.0]]);
        let b = make_node(
            e,
            if c.word(0) <= 1 {
                FAKE_IS_LEAF
            } else {
                FAKE_IS_NODE
            },
            [0.2, 0.0, 0.0],
            [0.0; 3],
        );
        attach_triangle(e, b, [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]]);
        if c.word(0) == 3 {
            let l = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            let r = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
            e.mem.set_u32(b + 0x80, l);
            e.mem.set_u32(b + 0x84, r);
        }
        let hit = e.mem.alloc(4);
        let (limit, depth) = if c.word(0) == 0 {
            (0xffff_ffff, 0xffff_ffff)
        } else {
            (1, 2)
        };
        vec![a, b, 0, 0, own_a, own_b, limit, depth, 1, 1, hit]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_8930,
        obb_leaf::find_intersections(Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32) -> u32
    ))
    .family(&COLLISION)
    .goes_by_address(&[RAY_HITS_TRIANGLE, UNITIZE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_unitize_stubs(e);
        let case = c.word(0);
        e.register_double(RAY_HITS_TRIANGLE, move |e, a| {
            if case == 0 {
                return 0u32.into_ret();
            }
            e.mem.set_f32(a[6], 0.5);
            e.mem.set_f32(a[6] + 4, 0.25);
            e.mem.set_f32(a[6] + 8, 0.0);
            e.mem.set_f32(a[7], 3.5);
            1u32.into_ret()
        });
        let record = e.mem.alloc(0x44);
        e.register(0x00fd_f1c0, |e, a| {
            let v = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
        e.register(0x00fd_f1c4, |e, a| {
            let v = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
        let own = make_owner(e);
        let leaf = make_node(e, FAKE_IS_LEAF, [0.0; 3], [0.0; 3]);
        attach_triangle(e, leaf, [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]]);
        let pick = e.mem.alloc(0x40);
        let pool = e.mem.alloc(4);
        e.mem.set_u32(pool, record);
        e.mem.set_u32(pick + 0x1c, pool);
        e.mem.set_u16(pick + 0x22, 1);
        e.mem.set_u8(pick + 0x10, 1);
        e.mem.set_u8(pick + 0x31, if case == 2 { 1 } else { 0 });
        let orig = alloc_floats(e, &[0.5, 0.25, -3.5]);
        let dir = alloc_floats(e, &[0.0, 0.0, 1.0]);
        let hit = e.mem.alloc(4);
        vec![leaf, orig, dir, pick, hit, own, 1]
    })
    .run()
    .assert_same();
}
