//! Differential tests for `NiCamera` and `NiRect<float>` (`gamebryo-024`, 18 functions),
//! including `ROUNDING_BY_THREAD` and 24-bit vs 53-bit precision checks.

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_viewer_doubles,
    object_world, register_stream_doubles, with_cw, ROUNDING_BY_THREAD, WORKER_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{camera, NIMAIN};
use engine_typed::scene::SCENE;

const RENDERER_OBJECT: u32 = 0x011f_4748;
const UNSIGNED_BIAS: u32 = 0x0109_9378;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MIN_AXIS_LENGTH_SQUARED: u32 = 0x0101_6248;
const MIN_DISTANCE_SQUARED: u32 = 0x0109_cc78;

const NI_NEW: u32 = 0x00aa_13e0;
const MEMCPY: u32 = 0x00ec_44d0;
const POINT_NORMALIZE: u32 = 0x004a_0c10;
const UNIT_CROSS: u32 = 0x0053_d1a0;
const CAMERA_CONSTRUCT: u32 = 0x00a7_12f0;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const INT_MAP_SET_AT: u32 = 0x00b5_7ea0;

const FAKE_DEFAULT_GROUP: u32 = 0x00ff_65c0;
const FAKE_GROUP_WIDTH: u32 = 0x00ff_65c4;
const FAKE_GROUP_HEIGHT: u32 = 0x00ff_65c8;
const FAKE_UPDATE_WORLD: u32 = 0x00ff_65cc;
const FAKE_UPDATE_BOUND: u32 = 0x00ff_65d0;
const FAKE_GET_RTTI: u32 = 0x00ff_65d4;
const FAKE_READ: u32 = 0x00ff_65d8;
const FAKE_WRITE: u32 = 0x00ff_65dc;
const FAKE_SAVE_LINK: u32 = 0x00ff_65e0;
const FAKE_DELETE_THIS: u32 = 0x00ff_65e4;

fn setup_camera_constants(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.map(0x0101_1000, 0x2000);
    e.map(0x0101_6000, 0x1000);
    e.map(0x0109_9000, 0x1000);
    e.map(0x0109_c000, 0x1000);
    e.mem.set_f32(UNSIGNED_BIAS, 4_294_967_296.0);
    e.mem.set_f64(HALF_DOUBLE, 0.5);
    e.mem.set_f32(MINUS_ONE_FLOAT, -1.0);
    e.mem.set_f32(MIN_AXIS_LENGTH_SQUARED, 0.5);
    e.mem.set_f64(MIN_DISTANCE_SQUARED, 1e-10);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(CAMERA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(INT_MAP_SET_AT, |_, _| Ret::default());
    e.register(MEMCPY, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        a[0].into_ret()
    });
    e.register(POINT_NORMALIZE, |e, a| {
        let p = a[0];
        let x = e.mem.f32(p);
        let y = e.mem.f32(p + 4);
        let z = e.mem.f32(p + 8);
        let len = (x * x + y * y + z * z).sqrt();
        if len > 0.0 {
            e.mem.set_f32(p, x / len);
            e.mem.set_f32(p + 4, y / len);
            e.mem.set_f32(p + 8, z / len);
        }
        Ret::default()
    });
    e.register(UNIT_CROSS, |e, a| {
        let (u, out, v) = (a[0], a[1], a[2]);
        let ux = e.mem.f32(u);
        let uy = e.mem.f32(u + 4);
        let uz = e.mem.f32(u + 8);
        let vx = e.mem.f32(v);
        let vy = e.mem.f32(v + 4);
        let vz = e.mem.f32(v + 8);
        let cx = uy * vz - uz * vy;
        let cy = uz * vx - ux * vz;
        let cz = ux * vy - uy * vx;
        let len = (cx * cx + cy * cy + cz * cz).sqrt();
        if len > 0.0 {
            e.mem.set_f32(out, cx / len);
            e.mem.set_f32(out + 4, cy / len);
            e.mem.set_f32(out + 8, cz / len);
        } else {
            e.mem.set_f32(out, 0.0);
            e.mem.set_f32(out + 4, 0.0);
            e.mem.set_f32(out + 8, 0.0);
        }
        out.into_ret()
    });
    e.register(FAKE_UPDATE_WORLD, |_, _| Ret::default());
    e.register(FAKE_UPDATE_BOUND, |_, _| Ret::default());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
}

fn make_camera(e: &mut Engine, ortho: bool) -> u32 {
    let vt = e.mem.alloc(0xc4);
    e.mem.set_u32(vt + 0x84, FAKE_DELETE_THIS);
    e.mem.set_u32(vt + 0xb8, FAKE_UPDATE_WORLD);
    e.mem.set_u32(vt + 0xbc, FAKE_UPDATE_BOUND);
    let cam = e.mem.alloc(0x114);
    e.mem.set_u32(cam, vt);
    let rot: [f32; 9] = [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    for (i, &v) in rot.iter().enumerate() {
        e.mem.set_f32(cam + 0x68 + 4 * i as u32, v);
    }
    e.mem.set_f32(cam + 0x8c, 1.5);
    e.mem.set_f32(cam + 0x90, -2.25);
    e.mem.set_f32(cam + 0x94, 3.0);
    let wtc: [f32; 16] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 2.0,
    ];
    for (i, &v) in wtc.iter().enumerate() {
        e.mem.set_f32(cam + 0x9c + 4 * i as u32, v);
    }
    e.mem.set_f32(cam + 0xdc, -0.5);
    e.mem.set_f32(cam + 0xe0, 0.5);
    e.mem.set_f32(cam + 0xe4, 0.5);
    e.mem.set_f32(cam + 0xe8, -0.5);
    e.mem.set_f32(cam + 0xec, 1.0);
    e.mem.set_f32(cam + 0xf0, 100.0);
    e.mem.set_u8(cam + 0xf4, u8::from(ortho));
    e.mem.set_f32(cam + 0xf8, 0.1);
    e.mem.set_f32(cam + 0xfc, 1000.0);
    e.mem.set_f32(cam + 0x100, 0.0);
    e.mem.set_f32(cam + 0x104, 1.0);
    e.mem.set_f32(cam + 0x108, 1.0);
    e.mem.set_f32(cam + 0x10c, 0.0);
    e.mem.set_f32(cam + 0x110, 1.0);
    cam
}

#[test]
fn vats_part_visibility_through_camera() {
    // GOG 007f06d0 ignores the return of 00a6fc50 and tests the two stored
    // coordinates strictly inside (0, 1). Keep the real camera and world lookup.
    let epsilon = f32::from_bits(0x3727_c5ac);
    let near_edge = f32::from_bits(0x3f7f_ffff);
    for typed in [false, true] {
        let mut e = Engine::new_untyped_for_test();
        if typed {
            e.typed_apply_for_test(&engine_core::typed::all_families(), "all");
        }
        setup_camera_constants(&mut e);
        e.map(0x0107_1000, 0x1000);
        e.map(0x011d_e000, 0x1000);
        e.mem.set_f32(0x0107_18c0, epsilon);
        e.mem.set_f64(0x0101_2060, 0.0);
        e.mem.set_f64(0x0101_2070, 1.0);
        let holder = e.mem.alloc(0xb0);
        let camera = make_camera(&mut e, false);
        e.mem.set_u32(0x011d_eb7c, holder);
        e.mem.set_u32(holder + 0xac, camera);
        e.mem.set_f32(camera + 0xd8, 0.0); // w = z
        let menu = e.mem.alloc(4);
        let part = e.mem.alloc(0x30);
        let check = |e: &mut Engine, point: [f32; 3], expected: [bool; 2]| {
            for (offset, value) in [0x14, 0x18, 0x1c].into_iter().zip(point) {
                e.mem.set_f32(part + offset, value);
            }
            for (word, visible) in [MAIN_THREAD, WORKER_THREAD].into_iter().zip(expected) {
                e.mem.set_u8(part + 0x2c, 0xcd);
                let result = with_cw(word, || e.call(0x007f_06d0, &args![menu, part]).bool());
                assert_eq!(result, visible, "typed={typed} {word:#06x} {point:?}");
                assert_eq!(e.mem.u8(part + 0x2c), u8::from(visible));
            }
        };
        for (point, visible) in [
            ([0.0, 0.0, 1.0], true),
            ([-1.0, 0.0, 1.0], false),
            ([1.0, 0.0, 1.0], false),
            ([0.0, -1.0, 1.0], false),
            ([0.0, 1.0, 1.0], false),
            ([0.0, 0.0, -1.0], false),
            ([0.0, 0.0, epsilon], false),
            ([0.0, 0.0, f32::from_bits(epsilon.to_bits() + 1)], true),
            // Mapping to the unit port rounds the right coordinate to 1.
            ([-near_edge, 0.0, 1.0], true),
            ([near_edge, 0.0, 1.0], false),
            ([f32::from_bits(0x3f7f_fffe), 0.0, 1.0], true),
        ] {
            check(&mut e, point, [visible; 2]);
        }

        // (2^24 + 1) - 2^24 is zero on the main thread and one on the worker.
        e.mem.set_f32(camera + 0xa0, 1.0);
        e.mem.set_f32(camera + 0xa8, -16_777_216.0);
        e.mem.set_f32(camera + 0xb0, 0.25);
        check(&mut e, [16_777_216.0, 1.0, 1.0], [true, false]);
    }
}

#[test]
fn camera_projection_rays_and_bounds() {
    let pixel_setup = |e: &mut Engine, c: &engine_core::typed::diff::Case| {
        setup_camera_constants(e);
        let w = if c.word(0) == 0 { 0u32 } else { 1280u32 };
        let h = 720u32;
        e.register_double(FAKE_GROUP_WIDTH, move |_, _| w.into_ret());
        e.register_double(FAKE_GROUP_HEIGHT, move |_, _| h.into_ret());
        let gvt = e.mem.alloc(0x98);
        e.mem.set_u32(gvt + 0x8c, FAKE_GROUP_WIDTH);
        e.mem.set_u32(gvt + 0x90, FAKE_GROUP_HEIGHT);
        let group = e.mem.alloc(0x10);
        e.mem.set_u32(group, gvt);
        e.register_double(FAKE_DEFAULT_GROUP, move |_, _| group.into_ret());
        let rvt = e.mem.alloc(0xd0);
        e.mem.set_u32(rvt + 0xc8, FAKE_DEFAULT_GROUP);
        let renderer = e.mem.alloc(0x10);
        e.mem.set_u32(renderer, rvt);
        vec![
            renderer,
            320,
            180,
            e.mem.alloc(4),
            e.mem.alloc(4),
            if c.word(0) == 2 { group } else { 0 },
        ]
    };
    Diff::new(entry!(
        0x00a6_fa30,
        camera::pixel_to_unit(Ptr, u32, u32, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(pixel_setup)
    .control_words(&[WORKER_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a6_fa30,
        camera::pixel_to_unit(Ptr, u32, u32, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(pixel_setup)
    .control_words(&[MAIN_THREAD])
    .float_ulps(4)
    .float_abs(2f32.powi(-12))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_fc50,
        camera::world_pt_to_screen_pt(Ptr, Ptr, Ptr, Ptr, f32) -> bool
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_camera_constants(e);
        let cam = make_camera(e, false);
        let pt = e.mem.alloc(0x0c);
        match c.word(0) {
            0 => {
                e.mem.set_f32(pt, 0.25);
                e.mem.set_f32(pt + 4, -0.5);
                e.mem.set_f32(pt + 8, 1.0);
            }
            1 => {
                e.mem.set_f32(pt, 5.0);
                e.mem.set_f32(pt + 4, 0.0);
                e.mem.set_f32(pt + 8, 1.0);
            }
            2 => {
                e.mem.set_f32(pt, 0.0);
                e.mem.set_f32(pt + 4, 5.0);
                e.mem.set_f32(pt + 8, 1.0);
            }
            _ => {
                e.mem.set_f32(pt, 0.0);
                e.mem.set_f32(pt + 4, 0.0);
                e.mem.set_f32(pt + 8, -5.0);
            }
        }
        vec![cam, pt, e.mem.alloc(4), e.mem.alloc(4), 0.1f32.to_bits()]
    })
    .run()
    .assert_same();

    let fit_setup = |e: &mut Engine, c: &engine_core::typed::diff::Case| {
        setup_camera_constants(e);
        let cam = make_camera(e, false);
        let sphere = e.mem.alloc(0x10);
        match c.word(0) {
            0 => {
                e.mem.set_f32(sphere, 1.5);
                e.mem.set_f32(sphere + 4, -20.0);
                e.mem.set_f32(sphere + 8, 3.0);
                e.mem.set_f32(sphere + 0x0c, 1.0);
            }
            1 => {
                e.mem.set_f32(sphere, 1.5);
                e.mem.set_f32(sphere + 4, 15.0);
                e.mem.set_f32(sphere + 8, 3.0);
                e.mem.set_f32(sphere + 0x0c, 2.0);
            }
            _ => {
                e.mem.set_f32(sphere, 1.5);
                e.mem.set_f32(sphere + 4, 0.0);
                e.mem.set_f32(sphere + 8, 3.0);
                e.mem.set_f32(sphere + 0x0c, 5.0);
            }
        }
        vec![cam, sphere]
    };
    Diff::new(entry!(
        0x00a7_0080,
        camera::fit_near_far_to_bound(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(fit_setup)
    .control_words(&[WORKER_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_0080,
        camera::fit_near_far_to_bound(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(fit_setup)
    .control_words(&[MAIN_THREAD])
    .float_ulps(4)
    .float_abs(2f32.powi(-12))
    .run()
    .assert_same();

    let run_mode = |cw: u16| -> u32 {
        let mut e = Engine::new();
        setup_camera_constants(&mut e);
        let cam = make_camera(&mut e, false);
        let two_m24 = f32::from_bits(0x3380_0000);
        e.mem.set_f32(cam + 0x68, 1.0);
        e.mem.set_f32(cam + 0x74, 1.0);
        e.mem.set_f32(cam + 0x80, 1.0);
        e.mem.set_f32(cam + 0x8c, 0.0);
        e.mem.set_f32(cam + 0x90, 0.0);
        e.mem.set_f32(cam + 0x94, 0.0);
        let sphere = e.mem.alloc(0x10);
        e.mem.set_f32(sphere, 1.0);
        e.mem.set_f32(sphere + 4, two_m24);
        e.mem.set_f32(sphere + 8, two_m24);
        e.mem.set_f32(sphere + 0x0c, 0.0);
        with_cw(cw, || {
            camera::fit_near_far_to_bound(&mut e, Ptr::new(cam), Ptr::new(sphere))
        });
        e.mem.u32(cam + 0xf0)
    };
    assert_ne!(run_mode(MAIN_THREAD), run_mode(WORKER_THREAD));

    let look_setup = |e: &mut Engine, c: &engine_core::typed::diff::Case| {
        setup_camera_constants(e);
        let cam = make_camera(e, false);
        if c.word(0) == 2 {
            let parent = e.mem.alloc(0x9c);
            e.mem.set_f32(parent + 0x68, 1.0);
            e.mem.set_f32(parent + 0x78, 1.0);
            e.mem.set_f32(parent + 0x88, 1.0);
            e.mem.set_u32(cam + 0x18, parent);
        }
        let target = e.mem.alloc(0x0c);
        let up = e.mem.alloc(0x0c);
        e.mem.set_f32(up + 8, 1.0);
        if c.word(0) == 0 {
            e.mem.set_f32(target, 1.5);
            e.mem.set_f32(target + 4, -2.25);
            e.mem.set_f32(target + 8, 3.0);
        } else {
            e.mem.set_f32(target, 10.0);
            e.mem.set_f32(target + 4, 2.0);
            e.mem.set_f32(target + 8, 3.0);
        }
        vec![cam, target, up]
    };
    Diff::new(entry!(
        0x00a7_01b0,
        camera::look_at_world_point(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(look_setup)
    .control_words(&[WORKER_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_01b0,
        camera::look_at_world_point(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(look_setup)
    .control_words(&[MAIN_THREAD])
    .float_ulps(4)
    .float_abs(2f32.powi(-12))
    .run()
    .assert_same();

    let ray_setup = |e: &mut Engine, c: &engine_core::typed::diff::Case| {
        setup_camera_constants(e);
        let cam = make_camera(e, c.word(0) != 0);
        vec![
            cam,
            0.25f32.to_bits(),
            (-0.125f32).to_bits(),
            e.mem.alloc(0x0c),
            e.mem.alloc(0x0c),
        ]
    };
    Diff::new(entry!(
        0x00a7_03a0,
        camera::view_point_to_ray(Ptr, f32, f32, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(ray_setup)
    .control_words(&[WORKER_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_03a0,
        camera::view_point_to_ray(Ptr, f32, f32, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(ray_setup)
    .control_words(&[MAIN_THREAD])
    .float_ulps(4)
    .float_abs(2f32.powi(-12))
    .run()
    .assert_same();

    let ssb_setup = |e: &mut Engine, c: &engine_core::typed::diff::Case| {
        setup_camera_constants(e);
        let cam = make_camera(e, c.word(0) == 2);
        let sphere = e.mem.alloc(0x10);
        e.mem.set_f32(sphere, 0.5);
        e.mem.set_f32(sphere + 4, 0.25);
        e.mem
            .set_f32(sphere + 8, if c.word(0) == 0 { -10.0 } else { 10.0 });
        e.mem.set_f32(sphere + 0x0c, 1.0);
        vec![
            cam,
            sphere,
            e.mem.alloc(0x0c),
            e.mem.alloc(0x0c),
            0.1f32.to_bits(),
        ]
    };
    Diff::new(entry!(
        0x00a7_05f0,
        camera::screen_space_bound_bound(Ptr, Ptr, Ptr, Ptr, f32)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(ssb_setup)
    .control_words(&[WORKER_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_05f0,
        camera::screen_space_bound_bound(Ptr, Ptr, Ptr, Ptr, f32)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(ssb_setup)
    .control_words(&[MAIN_THREAD])
    .float_ulps(4)
    .float_abs(2f32.powi(-12))
    .run()
    .assert_same();

    let win_setup = |e: &mut Engine, c: &engine_core::typed::diff::Case| {
        setup_camera_constants(e);
        let cam = make_camera(e, false);
        if c.word(0) != 0 {
            e.register(FAKE_GROUP_WIDTH, |_, _| 1000u32.into_ret());
            e.register(FAKE_GROUP_HEIGHT, |_, _| 500u32.into_ret());
            let gvt = e.mem.alloc(0x98);
            e.mem.set_u32(gvt + 0x8c, FAKE_GROUP_WIDTH);
            e.mem.set_u32(gvt + 0x90, FAKE_GROUP_HEIGHT);
            let group = e.mem.alloc(0x10);
            e.mem.set_u32(group, gvt);
            e.register_double(FAKE_DEFAULT_GROUP, move |_, _| group.into_ret());
            let rvt = e.mem.alloc(0xd0);
            e.mem.set_u32(rvt + 0xc8, FAKE_DEFAULT_GROUP);
            let renderer = e.mem.alloc(0x10);
            e.mem.set_u32(renderer, rvt);
            e.mem.set_u32(RENDERER_OBJECT, renderer);
        }
        let px = if c.word(0) == 2 { 1500u32 } else { 250u32 };
        vec![cam, px, 125, e.mem.alloc(0x0c), e.mem.alloc(0x0c), 0]
    };
    Diff::new(entry!(
        0x00a7_1080,
        camera::window_point_to_ray(Ptr, u32, u32, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(win_setup)
    .control_words(&[WORKER_THREAD])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_1080,
        camera::window_point_to_ray(Ptr, u32, u32, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(win_setup)
    .control_words(&[MAIN_THREAD])
    .float_ulps(4)
    .float_abs(2f32.powi(-12))
    .run()
    .assert_same();
}

#[test]
fn camera_projection_memory_operands() {
    let q = 0x7fc0_0003;
    let s = 0x7f80_0123;
    for cw in [MAIN_THREAD, WORKER_THREAD] {
        for (fields, visible, expected) in [
            (
                vec![(0xac, 0x7fc0_0000), (0xb0, 0x7f80_0000)],
                false,
                [0x3f00_0000, 0x7fc0_0000],
            ),
            (vec![(0x9c, q), (0xa8, s)], false, [q, 0x3e80_0000]),
            (
                vec![(0x100, s), (0x104, q), (0x108, s), (0x10c, q)],
                true,
                [q, 0x7fc0_0123],
            ),
        ] {
            let mut e = Engine::new_untyped_for_test();
            setup_camera_constants(&mut e);
            let cam = e.mem.alloc(0x114);
            for offset in (0..0x114).step_by(4) {
                e.mem.set_u32(cam + offset, 0);
            }
            e.mem.set_f32(cam + 0x9c, 2.0);
            for offset in [0xac, 0xc4, 0xd8, 0x104, 0x108] {
                e.mem.set_f32(cam + offset, 1.0);
            }
            for (offset, bits) in fields {
                e.mem.set_u32(cam + offset, bits);
            }
            let point = e.mem.alloc(12);
            e.mem.set_f32(point, 0.25);
            e.mem.set_u32(point + 4, 0);
            e.mem.set_u32(point + 8, 0);
            let x = e.mem.alloc(8);
            let result = with_cw(cw, || {
                camera::world_pt_to_screen_pt(
                    &mut e,
                    Ptr::new(cam),
                    Ptr::new(point),
                    Ptr::new(x),
                    Ptr::new(x + 4),
                    0.00001,
                )
            });
            assert_eq!(result, visible);
            assert_eq!([e.mem.u32(x), e.mem.u32(x + 4)], expected);
        }
    }
}

#[test]
fn camera_projection_rereads_overlapping_inputs() {
    // GOG 00a6fc50. The first store changes the Y transform if X overlaps
    // the point, and the scaled X changes the centre if it overlaps port.left.
    for cw in [MAIN_THREAD, WORKER_THREAD] {
        for (alias, expected) in [
            (0, [0.75, 0.625]),
            (1, [0.75, 0.75]),
            (2, [0.6875, 0.625]),
            (3, [1.0625, 1.0625]),
            (4, [0.69921875, 0.373046875]),
        ] {
            let mut e = Engine::new_untyped_for_test();
            setup_camera_constants(&mut e);
            let cam = e.mem.alloc(0x114);
            for offset in (0..0x114).step_by(4) {
                e.mem.set_u32(cam + offset, 0);
            }
            e.mem.set_f32(cam + 0x9c, 2.0);
            for offset in [0xac, 0xc4, 0xd8, 0x104, 0x108] {
                e.mem.set_f32(cam + offset, 1.0);
            }
            let point = e.mem.alloc(12);
            e.mem.set_f32(point, 0.25);
            e.mem.set_f32(point + 4, 0.0);
            e.mem.set_f32(point + 8, 0.0);
            let x = [
                e.mem.alloc(4),
                point,
                cam + 0x100,
                e.mem.alloc(4),
                cam + 0x108,
            ][alias];
            let y = match alias {
                3 => x,
                4 => cam + 0x100,
                _ => e.mem.alloc(4),
            };
            with_cw(cw, || {
                assert!(camera::world_pt_to_screen_pt(
                    &mut e,
                    Ptr::new(cam),
                    Ptr::new(point),
                    Ptr::new(x),
                    Ptr::new(y),
                    0.00001
                ));
            });
            assert_eq!(
                [e.mem.f32(x), e.mem.f32(y)],
                expected,
                "{cw:#x} alias {alias}"
            );
        }
    }
}

#[test]
fn camera_lifecycle_streaming_equality_and_viewer_strings() {
    Diff::new(entry!(0x00a7_0040, camera::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_ff10,
        camera::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        setup_camera_constants(e);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![make_camera(e, false), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_ff20, camera::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_camera_constants(e);
            e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
            e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
            let rtti = make_rtti(e, b"NiCamera", 0);
            e.register_double(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 8, FAKE_GET_RTTI);
            let a = make_camera(e, false);
            let b = make_camera(e, false);
            e.mem.set_u32(a, vt);
            e.mem.set_u32(b, vt);
            if c.word(0) == 1 {
                e.mem.set_f32(b + 0x110, 2.0);
            } else if c.word(0) == 2 {
                e.mem.set_f32(b + 0xdc, f32::NAN);
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_0f60, camera::copy_members(Ptr, Ptr, u32)))
        .family(&NIMAIN)
        .setup(|e, _| {
            setup_camera_constants(e);
            let src = make_camera(e, false);
            e.mem.set_u32(src + 0x10c, 0x7f80_0001);
            e.mem.set_u32(src + 0x110, 0xff80_1234);
            e.mem.set_u32(src + 0xf8, 0x7fa0_0002);
            e.mem.set_u32(src + 0xfc, 0x7f80_0003);
            let dst = e.mem.alloc(0x114);
            let cloning = e.mem.alloc(0x20);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(cloning, block);
            vec![src, dst, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_13e0, camera::create_clone(Ptr, u32) -> Ptr))
        .family(&NIMAIN)
        .setup(|e, _| {
            setup_camera_constants(e);
            let src = make_camera(e, false);
            let cloning = e.mem.alloc(0x20);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(cloning, block);
            vec![src, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_1430, camera::create_object() -> Ptr))
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_camera_constants(e);
            if c.word(0) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_11d0, camera::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .inputs(&[Input::Of(&[0x0400_0000, 0x0a00_0107, 0x1402_0007])])
        .setup(|e, c| {
            setup_camera_constants(e);
            let vt = e.mem.alloc(0xa0);
            e.mem.set_u32(vt + 0x9c, FAKE_DELETE_THIS);
            e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
            let obj = e.mem.alloc(0x10);
            e.mem.set_u32(obj, vt);
            e.mem.set_u32(obj + 4, 1);
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            super::math_world::stream_links(e, stream, &[0, 0], 1, &[], obj);
            vec![make_camera(e, false), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_1450, camera::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&engine_typed::animation::ANIMATION)
        .family(&SCENE)
        .inputs(&[Input::Of(&[0x0400_0000, 0x0a00_0107, 0x1402_0007])])
        .setup(|e, c| {
            setup_camera_constants(e);
            super::math_world::empty_loader_map(e);
            e.register(0x0043_9090, |_, _| false.into_ret());
            e.register(FAKE_READ, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, 0);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            super::math_world::absorb_net_reads(e, stream);
            vec![make_camera(e, false), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_16c0, camera::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .setup(|e, _| {
            setup_camera_constants(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![make_camera(e, true), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_1020,
        camera::rect_get_viewer_string(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        object_viewer_doubles(e);
        let rect = e.mem.alloc(0x10);
        e.mem.set_f32(rect, 0.0);
        e.mem.set_f32(rect + 4, 1.0);
        e.mem.set_f32(rect + 8, 1.0);
        e.mem.set_f32(rect + 0x0c, 0.0);
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"m_kPort");
        vec![rect, name]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_1920, camera::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .setup(|e, _| {
            setup_camera_constants(e);
            all_viewer_doubles(e);
            let rtti_name = e.mem.alloc(16);
            e.mem.set_cstr(rtti_name, b"NiCamera");
            e.mem.set_u32(0x011f_4a18, rtti_name);
            let cam = make_camera(e, false);
            let strings = make_viewer_strings(e, 4, 4);
            vec![cam, strings]
        })
        .run()
        .assert_same();
}
