//! Differential tests for `NiBSPNode` (`gamebryo-024`, 11 functions), including
//! `ROUNDING_BY_THREAD` and 24-bit vs 53-bit precision checks.

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    register_stream_doubles, with_cw, ROUNDING_BY_THREAD, WORKER_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{bsp_node, NIMAIN};
use engine_typed::scene::SCENE;

const PLANE_CONSTRUCT: u32 = 0x00a6_9940;
const PLANE_LOAD: u32 = 0x00a6_9ac0;
const PLANE_SAVE: u32 = 0x00eb_5410;
const PLANE_COMPARE: u32 = 0x00a9_26b0;
const PLANE_SIDE: u32 = 0x0049_da80;
const AV_UPDATE_WORLD: u32 = 0x00a6_8c60;
const AV_CULL: u32 = 0x00a5_9e00;
const ARRAY_SIZE_TO: u32 = 0x0060_bef0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const INT_MAP_SET_AT: u32 = 0x00b5_7ea0;

const FAKE_READ: u32 = 0x00ff_6560;
const FAKE_WRITE: u32 = 0x00ff_6564;
const FAKE_SAVE_LINK: u32 = 0x00ff_6568;
const FAKE_APPLY: u32 = 0x00ff_656c;
const FAKE_GET_RTTI: u32 = 0x00ff_6570;

fn setup_world(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.register(PLANE_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PLANE_LOAD, |_, _| Ret::default());
    e.register(PLANE_SAVE, |_, _| Ret::default());
    e.register(AV_UPDATE_WORLD, |_, _| Ret::default());
    e.register(AV_CULL, |_, _| Ret::default());
    e.register(ARRAY_SIZE_TO, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(INT_MAP_SET_AT, |_, _| Ret::default());
    e.register(FAKE_APPLY, |_, _| Ret::default());
}

#[test]
fn bsp_node_world_plane_nan_operands() {
    // GOG 00a9a760. The first row loads the model x value and reads m00
    // from memory. The other rows load the matrix and read x from memory.
    let q = 0x7fc0_0000;
    let s = 0x7f80_0123;
    let quieted = 0x7fc0_0123;
    let positive = 0x7fff_ffff;
    let mut first_signalling = [q; 9];
    first_signalling[0] = s;
    for (rotation, model, scale, expected) in [
        (first_signalling, [q, s, s, q], s, [q; 4]),
        ([q; 9], [s, s, s, q], s, [quieted, q, q, quieted]),
        ([u32::MAX; 9], [positive; 4], u32::MAX, [positive; 4]),
        ([q; 9], [q, q, q, s], q, [q, q, q, quieted]),
    ] {
        for cw in [MAIN_THREAD, WORKER_THREAD] {
            let mut e = Engine::new();
            let this = e.mem.alloc(0xcc);
            for (i, bits) in rotation.into_iter().enumerate() {
                e.mem.set_u32(this + 0x68 + 4 * i as u32, bits);
            }
            for at in [0x8c, 0x90, 0x94] {
                e.mem.set_u32(this + at, 0);
            }
            e.mem.set_u32(this + 0x98, scale);
            for (i, bits) in model.into_iter().enumerate() {
                e.mem.set_u32(this + 0xac + 4 * i as u32, bits);
            }
            with_cw(cw, || bsp_node::update_world_plane(&mut e, Ptr::new(this)));
            let actual = [0xbc, 0xc0, 0xc4, 0xc8].map(|at| e.mem.u32(this + at));
            assert_eq!(actual, expected, "{cw:#06x} {actual:08x?}");
        }
    }
}

#[test]
fn bsp_node_world_plane_and_apply_transform() {
    Diff::new(entry!(0x00a9_a760, bsp_node::update_world_plane(Ptr)))
        .family(&NIMAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let this = e.mem.alloc(0xcc);
            let rot: [f32; 9] = [
                0.8660254,
                -0.3535534,
                0.3535534,
                0.5,
                0.61237246,
                -0.61237246,
                0.0,
                0.70710677,
                0.70710677,
            ];
            for (i, &v) in rot.iter().enumerate() {
                e.mem.set_f32(this + 0x68 + 4 * i as u32, v);
            }
            e.mem.set_f32(this + 0x8c, 12.34567);
            e.mem.set_f32(this + 0x90, -23.45678);
            e.mem.set_f32(this + 0x94, 7.654321);
            e.mem
                .set_f32(this + 0x98, if c.word(0) == 0 { 1.3333334 } else { 0.7 });
            e.mem.set_f32(this + 0xac, 0.57735026);
            e.mem.set_f32(this + 0xb0, -0.57735026);
            e.mem.set_f32(this + 0xb4, 0.57735026);
            e.mem.set_f32(this + 0xb8, -11.125);
            vec![this]
        })
        .run()
        .assert_same();

    let run_mode = |cw: u16| -> u32 {
        let mut e = Engine::new();
        let this = e.mem.alloc(0xcc);
        let two_m24 = f32::from_bits(0x3380_0000);
        e.mem.set_f32(this + 0x68, 1.0);
        e.mem.set_f32(this + 0x6c, 1.0);
        e.mem.set_f32(this + 0x70, 1.0);
        e.mem.set_f32(this + 0xac, 1.0);
        e.mem.set_f32(this + 0xb0, two_m24);
        e.mem.set_f32(this + 0xb4, two_m24);
        with_cw(cw, || bsp_node::update_world_plane(&mut e, Ptr::new(this)));
        e.mem.u32(this + 0xbc)
    };
    assert_ne!(run_mode(MAIN_THREAD), run_mode(WORKER_THREAD));

    Diff::new(entry!(0x00a9_a840, bsp_node::update_world_data(Ptr, u32)))
        .family(&NIMAIN)
        .setup(|e, _| {
            setup_world(e);
            let this = e.mem.alloc(0xcc);
            e.mem.set_f32(this + 0x68, 1.0);
            e.mem.set_f32(this + 0x78, 1.0);
            e.mem.set_f32(this + 0x88, 1.0);
            e.mem.set_f32(this + 0x98, 1.0);
            e.mem.set_f32(this + 0xac, 1.0);
            vec![this, 0x1000]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_a860,
        bsp_node::apply_transform(Ptr, Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        e.map(0x0101_7000, 0x1000);
        e.set_global(0x0101_7cf8, f64::from(1e-6f32));
        let vt = e.mem.alloc(0x98);
        e.mem.set_u32(vt + 0x90, FAKE_APPLY);
        let child = e.mem.alloc(0x10);
        e.mem.set_u32(child, vt);
        let arr = e.mem.alloc(8);
        e.mem.set_u32(arr, child);
        let this = e.mem.alloc(0xcc);
        e.mem.set_u32(this + 0xa0, arr);
        e.mem.set_u16(this + 0xa6, 2);
        let rot: [f32; 9] = [
            0.9123456, 0.2345678, -0.3456789, -0.1234567, 0.9876543, 0.0987654, 0.3654321,
            -0.0456789, 0.9234567,
        ];
        for (i, &v) in rot.iter().enumerate() {
            e.mem.set_f32(this + 0x34 + 4 * i as u32, v);
        }
        e.mem.set_f32(this + 0x58, 1.25);
        e.mem.set_f32(this + 0x5c, -2.5);
        e.mem.set_f32(this + 0x60, 0.75);
        e.mem.set_f32(this + 0x64, 1.5);
        e.mem.set_f32(this + 0xac, 0.5);
        e.mem.set_f32(this + 0xb0, 0.5);
        e.mem.set_f32(this + 0xb4, 0.70710677);
        e.mem.set_f32(this + 0xb8, -3.25);
        let mat = e.mem.alloc(0x24);
        for (i, &v) in rot.iter().enumerate() {
            e.mem.set_f32(mat + 4 * i as u32, v);
        }
        let tr = e.mem.alloc(0x0c);
        e.mem.set_f32(tr, 4.5);
        e.mem.set_f32(tr + 4, -1.5);
        e.mem.set_f32(tr + 8, 2.25);
        vec![this, mat, tr, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsp_node_visibility_streaming_equality_clone_and_dtor() {
    Diff::new(entry!(0x00a9_adc0, bsp_node::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_add0,
        bsp_node::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        vec![e.mem.alloc(0xcc), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_ac10, bsp_node::on_visible(Ptr, Ptr)))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            let mode = c.word(0);
            let calls = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let cc = calls.clone();
            e.register_double(PLANE_SIDE, move |_, _| {
                let n = cc.get();
                cc.set(n + 1);
                if mode == 0 && n == 0 {
                    0u32
                } else if mode == 2 {
                    2u32
                } else {
                    1u32
                }
                .into_ret()
            });
            let c0 = e.mem.alloc(0x10);
            let c1 = e.mem.alloc(0x10);
            let arr = e.mem.alloc(8);
            e.mem.set_u32(arr, c0);
            e.mem.set_u32(arr + 4, c1);
            let this = e.mem.alloc(0xcc);
            e.mem.set_u32(this + 0xa0, arr);
            let cam = e.mem.alloc(0xa0);
            e.mem.set_u32(cam + 0x68, 0x7f80_0001);
            let culler = e.mem.alloc(0x10);
            e.mem.set_u32(culler + 0x0c, cam);
            vec![this, culler]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_acb0, bsp_node::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            let mode = c.word(0);
            e.register_double(MATRIX_EQ, move |_, _| u32::from(mode != 0).into_ret());
            e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
            e.register_double(PLANE_COMPARE, move |_, _| u32::from(mode == 1).into_ret());
            let rtti = make_rtti(e, b"NiBSPNode", 0);
            e.register_double(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 8, FAKE_GET_RTTI);
            let a = e.mem.alloc(0xcc);
            let b = e.mem.alloc(0xcc);
            e.mem.set_u32(a, vt);
            e.mem.set_u32(b, vt);
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_a710, bsp_node::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .setup(|e, _| {
            setup_world(e);
            e.register(FAKE_READ, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xcc), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_a740, bsp_node::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .setup(|e, _| {
            setup_world(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xcc), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_acf0, bsp_node::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .setup(|e, _| {
            object_world(e);
            all_viewer_doubles(e);
            let rtti_name = e.mem.alloc(16);
            e.mem.set_cstr(rtti_name, b"NiBSPNode");
            e.mem.set_u32(0x011f_5f54, rtti_name);
            let this = e.mem.alloc(0xcc);
            let strings = make_viewer_strings(e, 2, 4);
            vec![this, strings]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_ae00,
        bsp_node::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        setup_world(e);
        let this = e.mem.alloc(0xcc);
        e.mem.set_f32(this + 0xac, 1.0);
        let cloning = super::math_world::cloning_process(e);
        vec![this, cloning]
    })
    .run()
    .assert_same();
}
