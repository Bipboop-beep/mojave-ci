use super::query_support::{
    alloc_cstr, alloc_floats, alloc_stream, alloc_viewer_strings, map_collision_globals,
    register_alloc_stubs, register_unitize_stubs, register_viewer_stubs, NI_ALLOC,
    ROUNDING_BY_THREAD, STRINGS_SET_AT, UNITIZE_GET_LENGTH,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::collision::{half_space_bv, COLLISION};
use engine_typed::culling::CULLING;
use engine_typed::dispatch::DISPATCH;
use engine_typed::nimain::NIMAIN;
use engine_typed::pathing::PATHING;
use engine_typed::scene::SCENE;

const FAKE_TYPE_5: u32 = 0x00fa_3000;
const FAKE_TYPE_0: u32 = 0x00fa_3004;
const FAKE_LOAD_BIN: u32 = 0x00fa_3008;

fn make_half_space(e: &mut Engine, type_fn: u32, normal: [f32; 3], constant: f32) -> u32 {
    let vt = e.mem.alloc(0x18);
    e.mem.set_u32(vt, FAKE_LOAD_BIN);
    e.mem.set_u32(vt + 0x0c, type_fn);
    let hs = e.mem.alloc(0x20);
    e.mem.set_u32(hs, vt);
    e.mem.set_f32(hs + 4, normal[0]);
    e.mem.set_f32(hs + 8, normal[1]);
    e.mem.set_f32(hs + 0x0c, normal[2]);
    e.mem.set_f32(hs + 0x10, constant);
    e.mem.set_f32(hs + 0x14, 1.0);
    e.mem.set_f32(hs + 0x18, 2.0);
    e.mem.set_f32(hs + 0x1c, 3.0);
    hs
}

fn make_box_bv(e: &mut Engine, center: [f32; 3], extents: [f32; 3]) -> u32 {
    let b = e.mem.alloc(0x40);
    for (i, v) in center.iter().enumerate() {
        e.mem.set_f32(b + 4 + 4 * i as u32, *v);
    }
    let axes = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    for (i, v) in axes.iter().enumerate() {
        e.mem.set_f32(b + 0x10 + 4 * i as u32, *v);
    }
    for (i, v) in extents.iter().enumerate() {
        e.mem.set_f32(b + 0x34 + 4 * i as u32, *v);
    }
    b
}

fn make_capsule_bv(e: &mut Engine, origin: [f32; 3], dir: [f32; 3], radius: f32) -> u32 {
    let c = e.mem.alloc(0x40);
    for i in 0..3usize {
        e.mem
            .set_f32(c + 4 + 4 * i as u32, origin[i] + 0.5 * dir[i]);
        e.mem.set_f32(c + 0x20 + 4 * i as u32, origin[i]);
        e.mem.set_f32(c + 0x2c + 4 * i as u32, dir[i]);
    }
    e.mem.set_f32(c + 0x38, radius);
    c
}

#[test]
fn half_space_lifecycle_serialization_and_viewer() {
    Diff::new(entry!(0x00e9_e670, half_space_bv::type_id(Ptr) -> u32))
        .family(&COLLISION)
        .setup(|e, _| vec![e.mem.alloc(0x20)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_cb50, half_space_bv::load_binary(Ptr, Ptr)))
        .family(&COLLISION)
        .family(&SCENE)
        .family(&NIMAIN)
        .setup(|e, _| {
            let hs = make_half_space(e, FAKE_TYPE_5, [0.0; 3], 0.0);
            let stream = alloc_stream(e);
            vec![hs, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_cb80, half_space_bv::save_binary(Ptr, Ptr)))
        .family(&COLLISION)
        .family(&NIMAIN)
        .setup(|e, _| {
            e.register(FAKE_TYPE_5, |_, _| 5u32.into_ret());
            let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 2.0);
            let stream = alloc_stream(e);
            vec![hs, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_cbb0, half_space_bv::set_plane(Ptr, Ptr)))
        .family(&COLLISION)
        .goes_by_address(&[UNITIZE_GET_LENGTH])
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| {
            register_unitize_stubs(e);
            let hs = make_half_space(e, FAKE_TYPE_5, [0.0; 3], 0.0);
            let plane = alloc_floats(e, &[3.0, 4.0, 0.0, 10.0]);
            vec![hs, plane]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_cc10, half_space_bv::copy(Ptr, Ptr)))
        .family(&COLLISION)
        .goes_by_address(&[UNITIZE_GET_LENGTH])
        .setup(|e, _| {
            register_unitize_stubs(e);
            let dst = make_half_space(e, FAKE_TYPE_5, [0.0; 3], 0.0);
            let src = make_half_space(e, FAKE_TYPE_5, [0.0, 2.0, 0.0], 6.0);
            vec![dst, src]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_cc20, half_space_bv::equals(Ptr, Ptr) -> bool))
        .family(&COLLISION)
        .family(&CULLING)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(FAKE_TYPE_5, |_, _| 5u32.into_ret());
            e.register(FAKE_TYPE_0, |_, _| 0u32.into_ret());
            let a = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 2.0);
            let b = match c.word(0) {
                0 => make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 2.0),
                1 => make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 3.0),
                _ => make_half_space(e, FAKE_TYPE_0, [0.0, 0.0, 1.0], 2.0),
            };
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_cc60,
        half_space_bv::update_world_data(Ptr, Ptr, Ptr)
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        let dst = e.mem.alloc(0x20);
        let model = make_half_space(e, FAKE_TYPE_5, [0.6, 0.8, 0.0], 1.5);
        let xform = alloc_floats(
            e,
            &[
                0.7, -0.3, 0.6, 0.2, 0.9, -0.4, -0.5, 0.1, 0.8, 3.0, -2.0, 4.0, 2.5,
            ],
        );
        vec![dst, model, xform]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_e680,
        half_space_bv::construct(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&COLLISION)
    .family(&CULLING)
    .goes_by_address(&[UNITIZE_GET_LENGTH])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        e.map(0x011f_4000, 0x1000);
        register_unitize_stubs(e);
        let this = e.mem.alloc(0x20);
        let pt = alloc_floats(e, &[1.0, 2.0, 3.0]);
        let normal = alloc_floats(e, &[0.0, 3.0, 4.0]);
        vec![this, pt, normal]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_e700, half_space_bv::create() -> Ptr))
        .family(&COLLISION)
        .family(&CULLING)
        .goes_by_address(&[UNITIZE_GET_LENGTH])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            map_collision_globals(e);
            register_alloc_stubs(e, c.word(0) != 0);
            register_unitize_stubs(e);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_e730, half_space_bv::clone(Ptr) -> Ptr))
        .family(&COLLISION)
        .family(&CULLING)
        .goes_by_address(&[UNITIZE_GET_LENGTH])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            register_alloc_stubs(e, c.word(0) != 0);
            e.map(0x011f_4000, 0x1000);
            register_unitize_stubs(e);
            let src = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 2.0], 4.0);
            vec![src]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_e780,
        half_space_bv::create_from_stream(Ptr) -> Ptr
    ))
    .family(&COLLISION)
    .family(&CULLING)
    .goes_by_address(&[UNITIZE_GET_LENGTH])
    .setup(|e, _| {
        map_collision_globals(e);
        register_alloc_stubs(e, true);
        register_unitize_stubs(e);
        // Patch the vtable at 0x010f_1728 so slot 0 calls FAKE_LOAD_BIN.
        e.mem.set_u32(0x010f_1728, FAKE_LOAD_BIN);
        e.register(FAKE_LOAD_BIN, |_, _| Ret::default());
        let stream = alloc_stream(e);
        vec![stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_e7d0,
        half_space_bv::add_viewer_strings(Ptr, Ptr, Ptr)
    ))
    .family(&COLLISION)
    .goes_by_address(&[NI_ALLOC, STRINGS_SET_AT])
    .setup(|e, _| {
        register_alloc_stubs(e, true);
        register_viewer_stubs(e);
        let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 0.0);
        let name = alloc_cstr(e, b"hs");
        let strings = alloc_viewer_strings(e, 0);
        vec![hs, name, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn half_space_test_queries() {
    Diff::new(entry!(
        0x00e9_cd10,
        half_space_bv::test_sphere(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 0.0);
        let v_hs = alloc_floats(e, &[0.0, 0.0, 0.0]);
        let (z, vz) = match c.word(0) {
            0 => (0.5, 0.0),
            1 => (-3.0, -1.0),
            2 => (-3.0, 3.0),
            _ => (-5.0, 1.0),
        };
        let sp = alloc_floats(e, &[0.0, 0.0, 0.0, z, 1.0]);
        let v_sp = alloc_floats(e, &[0.0, 0.0, vz]);
        vec![1.0f32.to_bits(), hs, v_hs, sp, v_sp]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_cde0,
        half_space_bv::test_box(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 0.0);
        let v_hs = alloc_floats(e, &[0.0; 3]);
        let (z, vz) = match c.word(0) {
            0 => (0.0, 0.0),
            1 => (-4.0, -1.0),
            2 => (-4.0, 5.0),
            _ => (-4.0, 1.0),
        };
        let bx = make_box_bv(e, [0.0, 0.0, z], [1.0, 1.0, 1.0]);
        let v_bx = alloc_floats(e, &[0.0, 0.0, vz]);
        vec![1.0f32.to_bits(), hs, v_hs, bx, v_bx]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_cf50,
        half_space_bv::test_capsule(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 0.0);
        let v_hs = alloc_floats(e, &[0.0; 3]);
        let (oz, dz, vz) = match c.word(0) {
            0 => (-0.5, -2.0, 0.0),
            1 => (-3.0, 2.5, 0.0),
            2 => (-5.0, 1.0, -1.0),
            3 => (-5.0, 1.0, 4.0),
            _ => (-5.0, 1.0, 1.0),
        };
        let cap = make_capsule_bv(e, [0.0, 0.0, oz], [0.0, 0.0, dz], 1.0);
        let v_cap = alloc_floats(e, &[0.0, 0.0, vz]);
        vec![1.0f32.to_bits(), hs, v_hs, cap, v_cap]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_d070,
        half_space_bv::test_half_space(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        map_collision_globals(e);
        let a = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 2.0);
        let va = alloc_floats(e, &[0.0; 3]);
        let (nb, cb, vb) = match c.word(0) {
            0 => ([1.0, 0.0, 0.0], 1.0, 0.0),
            1 => ([0.0, 0.0, -1.0], -3.0, 0.0),
            2 => ([0.0, 0.0, -1.0], 1.0, -1.0),
            3 => ([0.0, 0.0, -1.0], 1.0, 4.0),
            _ => ([0.0, 0.0, -1.0], 1.0, 1.0),
        };
        let b = make_half_space(e, FAKE_TYPE_5, nb, cb);
        let vb = alloc_floats(e, &[0.0, 0.0, vb]);
        vec![1.0f32.to_bits(), a, va, b, vb]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_d150,
        half_space_bv::test_triangle(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 0.0);
        let vh = alloc_floats(e, &[0.0; 3]);
        let (z0, z1, z2, vt) = match c.word(0) {
            0 => (1.0, -1.0, -1.0, 0.0),
            1 => (-1.0, 1.0, -1.0, 0.0),
            2 => (-1.0, -1.0, 1.0, 0.0),
            3 => (-3.0, -4.0, -5.0, -1.0),
            4 => (-3.0, -4.0, -5.0, 4.0),
            _ => (-3.0, -4.0, -5.0, 1.0),
        };
        let v0 = alloc_floats(e, &[0.0, 0.0, z0]);
        let v1 = alloc_floats(e, &[1.0, 0.0, z1]);
        let v2 = alloc_floats(e, &[0.0, 1.0, z2]);
        let tv = alloc_floats(e, &[0.0, 0.0, vt]);
        vec![1.0f32.to_bits(), hs, vh, v0, v1, v2, tv]
    })
    .run()
    .assert_same();
}

#[test]
fn half_space_find_queries() {
    Diff::new(entry!(
        0x00e9_d2c0,
        half_space_bv::find_sphere(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 0.0);
        let vh = alloc_floats(e, &[0.0; 3]);
        let (z, vz, calc) = match c.word(0) {
            0 => (0.5, 0.0, true),
            1 => (-3.0, -1.0, true),
            2 => (-5.0, 1.0, true),
            3 => (-3.0, 4.0, true),
            _ => (-3.0, 4.0, false),
        };
        let sp = alloc_floats(e, &[0.0, 1.0, 2.0, z, 1.0]);
        let vs = alloc_floats(e, &[0.0, 0.0, vz]);
        let (ot, op, n1, n2) = (
            e.mem.alloc(4),
            e.mem.alloc(12),
            e.mem.alloc(12),
            e.mem.alloc(12),
        );
        vec![
            1.0f32.to_bits(),
            hs,
            vh,
            sp,
            vs,
            ot,
            op,
            u32::from(calc),
            n1,
            n2,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_d540,
        half_space_bv::find_box(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        map_collision_globals(e);
        let hs = make_half_space(e, FAKE_TYPE_5, [0.577_35, -0.577_35, 0.577_35], 0.0);
        let vh = alloc_floats(e, &[0.0; 3]);
        let (z, vz, calc) = match c.word(0) {
            0 => (0.0, 0.0, true),
            1 => (-6.0, -1.0, true),
            2 => (-8.0, 1.0, true),
            3 => (-4.0, 8.0, true),
            _ => (-4.0, 8.0, false),
        };
        let bx = make_box_bv(e, [0.0, 0.0, z], [1.0, 1.0, 1.0]);
        let vb = alloc_floats(e, &[0.0, 0.0, vz]);
        let (ot, op, n1, n2) = (
            e.mem.alloc(4),
            e.mem.alloc(12),
            e.mem.alloc(12),
            e.mem.alloc(12),
        );
        vec![
            1.0f32.to_bits(),
            hs,
            vh,
            bx,
            vb,
            ot,
            op,
            u32::from(calc),
            n1,
            n2,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_da30,
        half_space_bv::find_capsule(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .family(&DISPATCH)
    .family(&PATHING)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        map_collision_globals(e);
        let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 0.0);
        let vh = alloc_floats(e, &[0.0; 3]);
        let (oz, dz, vz) = match c.word(0) {
            0 => (-1.0, 2.0, 0.0),  // crosses plane
            1 => (-0.5, -2.0, 0.0), // touching start only
            2 => (-0.5, 0.2, 0.0),  // touching both ends
            3 => (-3.0, 2.5, 0.0),  // touching end only
            4 => (-5.0, 1.0, -1.0), // moving away
            5 => (-4.0, -1.0, 5.0), // moving toward: start closer
            6 => (-5.0, 1.0, 5.0),  // moving toward: finish closer
            _ => (-4.0, 0.0, 5.0),  // moving toward: equal ends
        };
        let cap = make_capsule_bv(e, [0.0, 0.0, oz], [0.0, 0.0, dz], 1.0);
        let vc = alloc_floats(e, &[0.0, 0.0, vz]);
        let (ot, op, n1, n2) = (
            e.mem.alloc(4),
            e.mem.alloc(12),
            e.mem.alloc(12),
            e.mem.alloc(12),
        );
        vec![1.0f32.to_bits(), hs, vh, cap, vc, ot, op, 1, n1, n2]
    })
    .goes_by_address(&[0x0041_6870])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_dfa0,
        half_space_bv::find_half_space(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        map_collision_globals(e);
        let a = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 2.0);
        let va = alloc_floats(e, &[0.5, 0.0, 0.0]);
        let (nb, cb, vb) = match c.word(0) {
            0 => ([1.0, 0.0, 0.0], 1.0, 0.0),
            1 => ([0.0, 0.0, -1.0], -3.0, 0.0),
            2 => ([0.0, 0.0, -1.0], 1.0, -1.0),
            3 => ([0.0, 0.0, -1.0], 1.0, 1.0),
            _ => ([0.0, 0.0, -1.0], 1.0, 5.0),
        };
        let b = make_half_space(e, FAKE_TYPE_5, nb, cb);
        let vb = alloc_floats(e, &[0.0, 0.0, vb]);
        let (ot, op, n1, n2) = (
            e.mem.alloc(4),
            e.mem.alloc(12),
            e.mem.alloc(12),
            e.mem.alloc(12),
        );
        vec![1.0f32.to_bits(), a, va, b, vb, ot, op, 1, n1, n2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_e2c0,
        half_space_bv::find_triangle(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr
        ) -> bool
    ))
    .family(&COLLISION)
    .family(&PATHING)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let hs = make_half_space(e, FAKE_TYPE_5, [0.0, 0.0, 1.0], 0.0);
        let vh = alloc_floats(e, &[0.0; 3]);
        let (z0, z1, z2, vz) = match c.word(0) {
            0 => (0.5, -1.0, -2.0, 0.0),
            1 => (-3.0, -4.0, -5.0, -1.0),
            2 => (-3.0, -4.0, -5.0, 1.0),
            3 => (-2.0, -4.0, -5.0, 4.0),
            4 => (-4.0, -2.0, -5.0, 4.0),
            5 => (-4.0, -5.0, -2.0, 4.0),
            _ => (-3.0, -3.0, -3.0, 5.0),
        };
        let v0 = alloc_floats(e, &[0.0, 0.0, z0]);
        let v1 = alloc_floats(e, &[1.0, 0.0, z1]);
        let v2 = alloc_floats(e, &[0.0, 1.0, z2]);
        let vt = alloc_floats(e, &[0.0, 0.0, vz]);
        let (ot, op, n1, n2) = (
            e.mem.alloc(4),
            e.mem.alloc(12),
            e.mem.alloc(12),
            e.mem.alloc(12),
        );
        vec![1.0f32.to_bits(), hs, vh, v0, v1, v2, vt, ot, op, 1, n1, n2]
    })
    .goes_by_address(&[0x0041_6870])
    .run()
    .assert_same();
}
