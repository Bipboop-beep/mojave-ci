use super::query_support::{
    alloc_cstr, alloc_floats, alloc_stream, alloc_viewer_strings, map_collision_globals,
    register_alloc_stubs, register_unitize_stubs, register_viewer_stubs,
    BOUNDING_VOLUME_SAVE_BINARY, NI_ALLOC, POINTS_EQUAL, ROUNDING_BY_THREAD, STRINGS_SET_AT,
    UNITIZE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::collision::{sphere_bv, COLLISION};
use engine_typed::crt::CRT;
use engine_typed::culling::CULLING;
use engine_typed::nimain::NIMAIN;
use engine_typed::pathing::PATHING;
use engine_typed::scene::SCENE;

const FAKE_TYPE_0: u32 = 0x00fa_2000;
const FAKE_TYPE_5: u32 = 0x00fa_2004;
const POINT3_VIEWER_STRING: u32 = 0x00a5_9af0;
const SQR_DIST_PT: u32 = 0x00eb_5450;
const SQR_DIST_SEG: u32 = 0x00eb_1d20;
const INTERSECTOR_CTOR: u32 = 0x00eb_5e30;
const INTERSECTOR_TYPE: u32 = 0x00be_0aa0;
const INTERSECTOR_DTOR: u32 = 0x00ea_e6d0;
const FAKE_PSEUDO: u32 = 0x00fa_2010;
const FAKE_CONTACT: u32 = 0x00fa_2014;

fn make_sphere_bv(e: &mut Engine, type_fn: u32, center: [f32; 3], radius: f32) -> u32 {
    let vt = e.mem.alloc(0x18);
    e.mem.set_u32(vt + 0x0c, type_fn);
    let bv = e.mem.alloc(0x14);
    e.mem.set_u32(bv, vt);
    e.mem.set_f32(bv + 4, center[0]);
    e.mem.set_f32(bv + 8, center[1]);
    e.mem.set_f32(bv + 0x0c, center[2]);
    e.mem.set_f32(bv + 0x10, radius);
    bv
}

#[test]
fn sphere_bv_lifecycle_serialization_and_viewer_strings() {
    Diff::new(entry!(0x00ea_b820, sphere_bv::equals(Ptr, Ptr) -> bool))
        .family(&COLLISION)
        .family(&CULLING)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(FAKE_TYPE_0, |_, _| 0u32.into_ret());
            e.register(FAKE_TYPE_5, |_, _| 5u32.into_ret());
            let a = make_sphere_bv(e, FAKE_TYPE_0, [1.0, 2.0, 3.0], 4.0);
            let b = match c.word(0) {
                0 => make_sphere_bv(e, FAKE_TYPE_0, [1.0, 2.0, 3.0], 4.0),
                1 => make_sphere_bv(e, FAKE_TYPE_0, [1.0, 2.0, 3.0], 5.0),
                _ => make_sphere_bv(e, FAKE_TYPE_5, [1.0, 2.0, 3.0], 4.0),
            };
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ea_b860, sphere_bv::load_binary(Ptr, Ptr)))
        .family(&COLLISION)
        .family(&SCENE)
        .family(&NIMAIN)
        .setup(|e, _| {
            let bv = make_sphere_bv(e, FAKE_TYPE_0, [0.0; 3], 0.0);
            let stream = alloc_stream(e);
            vec![bv, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ea_b880, sphere_bv::save_binary(Ptr, Ptr)))
        .family(&COLLISION)
        .family(&NIMAIN)
        .setup(|e, _| {
            e.register(BOUNDING_VOLUME_SAVE_BINARY, |_, _| Ret::default());
            let bv = make_sphere_bv(e, FAKE_TYPE_0, [1.0, 2.0, 3.0], 4.5);
            let stream = alloc_stream(e);
            vec![bv, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ea_b8a0,
        sphere_bv::construct(Ptr, f32, Ptr) -> Ptr
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0x4020_0000, 0x7f80_0001])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x14);
        let center = alloc_floats(e, &[1.5, -2.5, 3.5]);
        vec![this, c.word(0), center]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00ea_b8d0, sphere_bv::copy(Ptr, Ptr)))
        .family(&COLLISION)
        .setup(|e, _| {
            let dst = e.mem.alloc(0x14);
            let src = make_sphere_bv(e, FAKE_TYPE_0, [3.0, -1.0, 2.0], 5.5);
            vec![dst, src]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ea_b900,
        sphere_bv::update_world_data(Ptr, Ptr, Ptr)
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        let dst = e.mem.alloc(0x14);
        let model = make_sphere_bv(e, FAKE_TYPE_0, [1.3, -2.1, 0.7], 2.3);
        let xform = alloc_floats(
            e,
            &[
                0.7, -0.3, 0.6, 0.2, 0.9, -0.4, -0.5, 0.1, 0.8, 10.2, -3.4, 5.6, 1.7,
            ],
        );
        vec![dst, model, xform]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00ea_c200, sphere_bv::create() -> Ptr))
        .family(&COLLISION)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            map_collision_globals(e);
            register_alloc_stubs(e, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ea_cac0, sphere_bv::clone(Ptr) -> Ptr))
        .family(&COLLISION)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            register_alloc_stubs(e, c.word(0) != 0);
            let src = make_sphere_bv(e, FAKE_TYPE_0, [2.0, 3.0, 4.0], 1.25);
            vec![src]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ea_cb00,
        sphere_bv::load_legacy_from_stream(Ptr) -> Ptr
    ))
    .family(&COLLISION)
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_alloc_stubs(e, c.word(0) != 0);
        let stream = alloc_stream(e);
        vec![stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_cbe0,
        sphere_bv::add_viewer_strings(Ptr, Ptr, Ptr)
    ))
    .family(&COLLISION)
    .family(&CRT)
    .goes_by_address(&[NI_ALLOC, STRINGS_SET_AT, POINT3_VIEWER_STRING])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        map_collision_globals(e);
        register_alloc_stubs(e, true);
        register_viewer_stubs(e);
        e.register(POINT3_VIEWER_STRING, |e, _| e.mem.alloc(16).into_ret());
        let bv = make_sphere_bv(e, FAKE_TYPE_0, [1.0, 2.0, 3.0], 3.456);
        let name = alloc_cstr(e, b"sphere");
        let strings = alloc_viewer_strings(e, if c.word(0) == 0 { 0 } else { 8 });
        vec![bv, name, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn sphere_bv_tri_test_and_find_intersect() {
    Diff::new(entry!(
        0x00ea_c240,
        sphere_bv::sphere_tri_test_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        map_collision_globals(e);
        let case = c.word(0);
        let d = if case & 1 == 0 { 1.0f64 } else { 9.0f64 };
        e.register_double(SQR_DIST_PT, move |_, _| Ret {
            st0: d,
            ..Ret::default()
        });
        e.register_double(SQR_DIST_SEG, move |_, _| Ret {
            st0: d,
            ..Ret::default()
        });
        let sphere = make_sphere_bv(e, FAKE_TYPE_0, [1.0, 2.0, 3.0], 2.0);
        let sv = alloc_floats(e, &[1.0, 0.0, 0.0]);
        let tv = if case < 2 {
            alloc_floats(e, &[1.0, 0.0, 0.0])
        } else {
            alloc_floats(e, &[0.0, 1.0, 0.0])
        };
        let v0 = alloc_floats(e, &[0.0, 0.0, 0.0]);
        let v1 = alloc_floats(e, &[2.0, 0.0, 0.0]);
        let v2 = alloc_floats(e, &[0.0, 2.0, 0.0]);
        vec![1.5f32.to_bits(), sphere, sv, v0, v1, v2, tv]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_c3f0,
        sphere_bv::sphere_tri_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr
        ) -> bool
    ))
    .family(&COLLISION)
    .family(&PATHING)
    .family(&LEAVES)
    .goes_by_address(&[UNITIZE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        map_collision_globals(e);
        register_unitize_stubs(e);
        e.register(POINTS_EQUAL, |e, a| {
            (0..3)
                .all(|i| e.mem.u32(a[0] + 4 * i) == e.mem.u32(a[1] + 4 * i))
                .into_ret()
        });
        e.register(FAKE_CONTACT, |_, _| Ret::default());
        e.register(INTERSECTOR_DTOR, |_, _| Ret::default());
        let case = c.word(0);
        let init_dist = if case <= 1 { 0.5f64 } else { 25.0f64 };
        e.register_double(SQR_DIST_PT, move |e, a| {
            e.mem.set_f32(a[2], 0.25);
            e.mem.set_f32(a[3], 0.5);
            Ret {
                st0: init_dist,
                ..Ret::default()
            }
        });
        let kind_ans = if case == 7 { 1u32 } else { 2u32 };
        e.register_double(INTERSECTOR_TYPE, move |_, _| kind_ans.into_ret());
        e.register_double(FAKE_PSEUDO, move |_, a| {
            let t = f32::from_bits(a[3]);
            Ret {
                st0: f64::from(1.0 - 2.0 * t),
                ..Ret::default()
            }
        });
        e.register(INTERSECTOR_CTOR, |e, a| {
            let vt = e.mem.alloc(0x18);
            e.mem.set_u32(vt + 0x0c, FAKE_PSEUDO);
            e.mem.set_u32(vt + 0x10, FAKE_CONTACT);
            let obj = a[0];
            e.mem.set_u32(obj, vt);
            e.mem.set_u32(obj + 4, a[5]);
            e.mem.set_u32(obj + 8, a[6]);
            e.mem.set_f32(obj + 0x0c, 1.0 / f32::from_bits(a[6]));
            e.mem.set_u32(obj + 0x10, a[7]);
            e.mem.set_u32(obj + 0x14, a[8]);
            e.mem.set_f32(obj + 0x20, 1.0);
            e.mem.set_f32(obj + 0x24, 2.0);
            e.mem.set_f32(obj + 0x28, 3.0);
            e.mem.set_f32(obj + 0x2c, 0.0);
            e.mem.set_f32(obj + 0x30, 0.0);
            e.mem.set_f32(obj + 0x34, 1.0);
            obj.into_ret()
        });
        // Triangle in z=0 plane with normal (0,0,1), u = (0,0,-1)
        let v0 = alloc_floats(e, &[0.0, 0.0, 0.0]);
        let v1 = alloc_floats(e, &[2.0, 0.0, 0.0]);
        let v2 = alloc_floats(e, &[0.0, 2.0, 0.0]);
        let (center, sv, tv, want_n) = match case {
            0 => ([0.5, 0.5, 0.2], [0.0, 0.0, -1.0], [0.0; 3], false),
            1 => ([0.5, 0.5, 0.2], [0.0, 0.0, -1.0], [0.0; 3], true),
            2 => ([0.5, 0.5, 5.0], [0.0, 0.0, 0.0], [0.0; 3], false), // low motion -> false
            3 => ([0.5, 0.5, 5.0], [0.0, 0.0, -1.0], [0.0; 3], false), // against=false, speed<=0 -> false
            4 => ([0.5, 0.5, -5.0], [0.0, 0.0, -1.0], [0.0; 3], false), // against=true, speed>=0 -> false
            5 => ([0.5, 0.5, -5.0], [0.0, 0.0, 0.5], [0.0; 3], false), // clear of plane, fails to reach
            6 => ([0.5, 0.5, 0.5], [0.0, 0.0, -2.0], [0.0; 3], true), // general test -> hit with normals
            7 => ([0.5, 0.5, 0.5], [0.0, 0.0, -2.0], [0.0; 3], false), // general test -> miss (kind=1)
            _ => ([0.5, 0.5, 0.5], [0.0, 0.0, -2.0], [0.0; 3], false), // general test -> hit no normals
        };
        let sphere = make_sphere_bv(e, FAKE_TYPE_0, center, 1.0);
        let sv = alloc_floats(e, &sv);
        let tv = alloc_floats(e, &tv);
        let out_t = e.mem.alloc(4);
        let out_p = e.mem.alloc(12);
        let out_n1 = e.mem.alloc(12);
        let out_n2 = e.mem.alloc(12);
        vec![
            1.0f32.to_bits(),
            sphere,
            sv,
            v0,
            v1,
            v2,
            tv,
            out_t,
            out_p,
            u32::from(want_n),
            out_n1,
            out_n2,
        ]
    })
    .run()
    .assert_same();
}
