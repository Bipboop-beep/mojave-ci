use super::query_support::{
    alloc_floats, map_collision_globals, register_alloc_stubs, register_unitize_stubs,
    ROUNDING_BY_THREAD, UNITIZE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::collision::{obb_box, COLLISION};
use engine_typed::forms::FORMS;
use engine_typed::pathing::PATHING;

const FAKE_TREE_DTOR: u32 = 0x00fa_4000;
const FAKE_TREE_TEST: u32 = 0x00fa_4008;
const FAKE_TREE_FIND: u32 = 0x00fa_400c;

fn make_root(e: &mut Engine, stamp: u32, delta_time: f32, vel: [f32; 3]) -> u32 {
    let vt = e.mem.alloc(0x14);
    e.mem.set_u32(vt, FAKE_TREE_DTOR);
    e.mem.set_u32(vt + 8, FAKE_TREE_TEST);
    e.mem.set_u32(vt + 0x0c, FAKE_TREE_FIND);
    let tree = e.mem.alloc(0x8c);
    e.mem.set_u32(tree, vt);
    let root = e.mem.alloc(0x54);
    e.mem.set_f32(root + 4, delta_time);
    e.mem.set_u32(root + 8, tree);
    e.mem.set_f32(root + 0x10, vel[0]);
    e.mem.set_f32(root + 0x14, vel[1]);
    e.mem.set_f32(root + 0x18, vel[2]);
    e.mem.set_u32(root + 0x50, stamp);
    root
}

fn make_box(e: &mut Engine, center: [f32; 3], axes: [f32; 9], extents: [f32; 3], root: u32) -> u32 {
    let b = e.mem.alloc(0x7c);
    for i in 0..3u32 {
        e.mem.set_f32(b + 4 * i, center[i as usize]);
        e.mem.set_f32(b + 0x3c + 4 * i, center[i as usize]);
        e.mem.set_f32(b + 0x30 + 4 * i, extents[i as usize]);
        e.mem.set_f32(b + 0x6c + 4 * i, extents[i as usize]);
    }
    for (i, v) in axes.iter().enumerate() {
        e.mem.set_f32(b + 0x0c + 4 * i as u32, *v);
        e.mem.set_f32(b + 0x48 + 4 * i as u32, *v);
    }
    e.mem.set_u32(b + 0x78, root);
    b
}

const IDENTITY_AXES: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
const ROTATED_AXES: [f32; 9] = [0.8, 0.6, 0.0, -0.6, 0.8, 0.0, 0.0, 0.0, 1.0];

#[test]
fn obb_root_methods() {
    Diff::new(entry!(
        0x00eb_5fc0,
        obb_box::root_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_alloc_stubs(e, true);
        e.register(FAKE_TREE_DTOR, |_, _| Ret::default());
        let root = make_root(e, 1, 1.0, [0.0; 3]);
        if c.word(0) == 2 {
            e.mem.set_u32(root + 8, 0);
        }
        vec![root, c.word(0) & 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_5ff0,
        obb_box::root_test_collision(Ptr, Ptr, u32, u32, u32, u32) -> u8
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(FAKE_TREE_TEST, |_, _| 1u32.into_ret());
        let a = make_root(e, 11, 1.0, [0.0; 3]);
        let b = if c.word(0) == 0 {
            a
        } else {
            make_root(e, 22, 1.0, [0.0; 3])
        };
        vec![a, b, 1, 2, 3, 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_6030,
        obb_box::root_find_collisions(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(FAKE_TREE_FIND, |_, _| 5u32.into_ret());
        let a = make_root(e, 11, 1.0, [0.0; 3]);
        let b = if c.word(0) == 0 {
            a
        } else {
            make_root(e, 22, 1.0, [0.0; 3])
        };
        vec![a, b, 1, 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn obb_box_transform_normal_and_ray() {
    Diff::new(entry!(0x00eb_a480, obb_box::transform(Ptr, Ptr)))
        .family(&COLLISION)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| {
            let root = make_root(e, 1, 1.0, [0.0; 3]);
            let bx = make_box(e, [1.2, -0.7, 2.3], ROTATED_AXES, [1.5, 2.5, 0.5], root);
            let xform = alloc_floats(
                e,
                &[
                    0.7, -0.3, 0.6, 0.2, 0.9, -0.4, -0.5, 0.1, 0.8, 5.0, -2.0, 1.0, 1.5,
                ],
            );
            vec![bx, xform]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00eb_f4a0, obb_box::normal_at(Ptr, Ptr, Ptr)))
        .family(&COLLISION)
        .goes_by_address(&[UNITIZE])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            map_collision_globals(e);
            register_unitize_stubs(e);
            let root = make_root(e, 1, 1.0, [0.0; 3]);
            let extents = match c.word(0) {
                0 => [1.0, 2.0, 3.0],
                1 => [0.0, 2.0, 3.0],
                2 => [2.0, 0.0, 3.0],
                _ => [2.0, 3.0, 0.0],
            };
            let bx = make_box(e, [1.0, 2.0, 3.0], ROTATED_AXES, extents, root);
            let pt = alloc_floats(e, &[2.5, 1.2, 4.7]);
            let out = e.mem.alloc(12);
            vec![bx, pt, out]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00eb_f610,
        obb_box::test_intersection_ray(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        map_collision_globals(e);
        let root = make_root(e, 1, 1.0, [0.0; 3]);
        let bx = make_box(e, [0.0, 0.0, 0.0], IDENTITY_AXES, [1.0, 1.0, 1.0], root);
        let (orig, dir) = match c.word(0) {
            0 => ([-3.0, 0.2, -0.3], [1.0, 0.1, 0.1]), // hits
            1 => ([-3.0, 5.0, 0.0], [1.0, 0.0, 0.0]),  // parallel miss
            2 => ([3.0, 0.0, 0.0], [1.0, 0.0, 0.0]),   // behind origin
            3 => ([-3.0, 0.0, 0.0], [1.0, 2.0, 0.0]),  // slab miss
            5 => ([-3.0, 0.0, 0.0], [1e-7, 0.0, 0.0]),
            6 => ([-3.0, 0.0, 0.0], [f32::from_bits(0x33d6_bf96), 0.0, 0.0]),
            _ => ([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]), // starts inside, reversed far<near
        };
        let o = alloc_floats(e, &orig);
        let d = alloc_floats(e, &dir);
        vec![bx, o, d]
    })
    .run()
    .assert_same();
}

#[test]
fn obb_box_test_and_find_contact() {
    Diff::new(entry!(
        0x00eb_a680,
        obb_box::test_intersection(Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .family(&FORMS)
    .family(&LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let (ca, cb, ax_b, vb) = match c.word(0) {
            0 => ([0.0, 0.0, 0.0], [0.5, 0.5, 0.5], IDENTITY_AXES, [0.0; 3]), // overlapping
            1 => ([0.0, 0.0, 0.0], [5.0, 0.0, 0.0], IDENTITY_AXES, [0.0; 3]), // separated on A face
            2 => ([0.0, 0.0, 0.0], [0.0, 5.0, 0.0], ROTATED_AXES, [0.0; 3]),  // separated on B face
            3 => ([0.0, 0.0, 0.0], [2.2, 2.2, 0.0], ROTATED_AXES, [0.0; 3]), // edge pair separation
            4 => (
                [0.0, 0.0, 0.0],
                [4.0, 4.0, 0.0],
                IDENTITY_AXES,
                [-3.0, 3.0, 0.0],
            ), // swept miss
            _ => (
                [0.0, 0.0, 0.0],
                [4.0, 0.0, 0.0],
                ROTATED_AXES,
                [-4.0, 0.5, 0.2],
            ), // swept hit
        };
        let ra = make_root(e, 1, 1.0, [0.0; 3]);
        let rb = make_root(e, 2, 1.0, vb);
        let a = make_box(e, ca, IDENTITY_AXES, [1.0, 1.0, 1.0], ra);
        let b = make_box(e, cb, ax_b, [1.0, 1.0, 1.0], rb);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_c2a0,
        obb_box::find_contact(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .family(&PATHING)
    .family(&LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        map_collision_globals(e);
        let (cb, ax_b, vb) = match c.word(0) {
            0 => ([5.0, 0.0, 0.0], IDENTITY_AXES, [0.0; 3]), // separated
            1 => ([0.5, 0.0, 0.0], IDENTITY_AXES, [0.0; 3]), // already overlapping (axis 0)
            2 => ([4.0, 0.0, 0.0], IDENTITY_AXES, [-4.0, 0.0, 0.0]), // face axis 1..3 hit
            3 => ([0.0, 4.0, 0.0], IDENTITY_AXES, [0.0, -4.0, 0.0]), // face axis 4..6 hit
            4 => ([2.5, 2.5, 0.0], ROTATED_AXES, [-2.5, -2.5, 0.0]), // edge pair hit
            _ => ([-4.0, 0.0, 0.0], ROTATED_AXES, [4.0, 0.5, -0.5]), // negative side hit
        };
        let ra = make_root(e, 1, 1.0, [0.0; 3]);
        let rb = make_root(e, 2, 1.0, vb);
        let a = make_box(e, [0.0; 3], IDENTITY_AXES, [1.0, 1.0, 1.0], ra);
        let b = make_box(e, cb, ax_b, [1.0, 1.0, 1.0], rb);
        let ot = e.mem.alloc(4);
        let op = e.mem.alloc(12);
        vec![a, b, ot, op]
    })
    .run()
    .assert_same();
}
