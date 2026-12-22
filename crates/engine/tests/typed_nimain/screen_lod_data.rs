//! Differential tests for `NiScreenLODData` (`gamebryo-031`, 15 functions).

use super::math_world::{
    all_viewer_doubles, make_stream, make_viewer_strings, object_world, register_stream_doubles,
    ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{screen_lod_data, NIMAIN};

const SCREEN_LOD_RTTI: u32 = 0x011f_5ee8;
const SCREEN_LOD_SIZE: u32 = 0x30;
const BOUND_CENTER_DEFAULT: u32 = 0x011f_426c;
const DISTANCE_EPSILON: u32 = 0x0109_59f4;
const TWO_DOUBLE: u32 = 0x0101_1590;

const BASE_SAVE: u32 = 0x00a7_24d0;
const BASE_LOAD: u32 = 0x00a8_8a40;
const BOUND_SAVE: u32 = 0x00eb_5410;
const BOUND_LOAD: u32 = 0x00a6_9ac0;

const TRANSFORM_INVERT: u32 = 0x004b_4880;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const BOUND_MERGE: u32 = 0x00a7_f3f0;
const BOUND_UPDATE: u32 = 0x00a7_fdd0;
const BOUND_UNEQUAL: u32 = 0x00a9_26b0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MEMCPY: u32 = 0x00ec_44d0;
const CRT_SQRT: u32 = 0x00ec_6040;

const FAKE_READ: u32 = 0x0355_1000;
const FAKE_WRITE: u32 = 0x0355_1004;
const FAKE_SAVE_LINK: u32 = 0x0355_1008;
const STREAM_BUF: u32 = 0x0355_8000;
const CHILD_UPDATE_SLOT: u32 = 0x0355_1010;

fn setup_screen_lod_world(e: &mut Engine, alloc_ok: bool, bound_unequal: u32) {
    object_world(e);
    all_viewer_doubles(e);
    register_stream_doubles(e);
    e.map(0x0109_5000, 0x1000);
    e.map(0x010a_0000, 0x1000);
    e.map(STREAM_BUF, 0x1000);
    e.mem.set_cstr(0x5151_0340, b"NiScreenLODData");
    e.mem.set_u32(SCREEN_LOD_RTTI, 0x5151_0340);
    e.mem.set_cstr(0x010a_05d8, b"Bound");
    e.mem.set_cstr(0x010a_05cc, b"World Bound");
    e.mem.set_cstr(0x010a_05b8, b"Proportion[%d] = %g");
    e.mem.set_f32(BOUND_CENTER_DEFAULT, 1.25);
    e.mem.set_f32(BOUND_CENTER_DEFAULT + 4, -2.5);
    e.mem.set_f32(BOUND_CENTER_DEFAULT + 8, 3.75);
    e.mem.set_u32(DISTANCE_EPSILON, 0x3586_37bd);
    e.mem.set_f64(TWO_DOUBLE, 2.0);
    e.register(BASE_SAVE, |_, _| Ret::default());
    e.register(BASE_LOAD, |_, _| Ret::default());
    e.register(BOUND_SAVE, |_, _| Ret::default());
    e.register(BOUND_LOAD, |_, _| Ret::default());
    e.register(TRANSFORM_INVERT, |_, _| Ret::default());
    e.register(BOUND_MERGE, |_, _| Ret::default());
    e.register(BOUND_UPDATE, |_, _| Ret::default());
    e.register(CHILD_UPDATE_SLOT, |_, _| Ret::default());
    e.register_double(BOUND_UNEQUAL, move |_, _| bound_unequal.into_ret());
    e.register_double(NI_NEW, move |e, a| {
        if alloc_ok {
            e.mem.alloc(a[0]).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(MEMCPY, |e, a| {
        if a[2] != 0 {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
        }
        a[0].into_ret()
    });
    e.register(CRT_SQRT, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        x.sqrt().into_ret()
    });
    e.register(FAKE_READ, |e, a| {
        let pos = e.mem.u32(a[0] + 4);
        let bytes = e.mem.bytes(STREAM_BUF + pos, a[2]);
        e.mem.write(a[1], &bytes);
        a[2].into_ret()
    });
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
}

fn fill_props(e: &mut Engine, obj: u32, vals: &[f32]) {
    let n = u32::try_from(vals.len()).unwrap_or(0);
    e.mem.set_u32(obj + 0x28, n);
    if n == 0 {
        e.mem.set_u32(obj + 0x2c, 0);
        return;
    }
    let arr = e.mem.alloc(n * 4);
    for (i, v) in vals.iter().enumerate() {
        e.mem.set_f32(arr + 4 * u32::try_from(i).unwrap_or(0), *v);
    }
    e.mem.set_u32(obj + 0x2c, arr);
}

#[test]
fn screen_lod_data_lifecycle_and_cloning() {
    Diff::new(entry!(0x00a9_5cb0, screen_lod_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_5c80,
        screen_lod_data::get_lod_index(Ptr, i32) -> i32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0xffff_fffe, 0, 1, 3, 7])])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, 0);
        let obj = e.mem.alloc(SCREEN_LOD_SIZE);
        e.mem.set_u32(obj + 0x28, 3);
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_5cc0, screen_lod_data::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_screen_lod_world(e, true, 0);
            let obj = e.mem.alloc(SCREEN_LOD_SIZE);
            vec![obj]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_5d20,
        screen_lod_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, 0);
        let obj = e.mem.alloc(SCREEN_LOD_SIZE);
        fill_props(e, obj, &[0.5, 0.1]);
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_5d60,
        screen_lod_data::set_num_proportions(Ptr, i32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, MEMCPY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 2, 4])])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, 0);
        let obj = e.mem.alloc(SCREEN_LOD_SIZE);
        if c.word(0) != 0 {
            fill_props(e, obj, &[0.8, 0.3]);
        }
        vec![obj, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_5f20, screen_lod_data::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_screen_lod_world(e, c.word(0) != 0, 0);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_5f40, screen_lod_data::duplicate(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, NI_ALLOC, NI_FREE, MEMCPY])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_screen_lod_world(e, true, 0);
            let obj = e.mem.alloc(SCREEN_LOD_SIZE);
            e.mem.set_u32(obj + 0x14, 0x7f80_0001);
            if c.word(0) != 0 {
                fill_props(e, obj, &[0.6, 0.2]);
            }
            vec![obj]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_6030,
        screen_lod_data::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, NI_FREE, MEMCPY])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, 0);
        let obj = e.mem.alloc(SCREEN_LOD_SIZE);
        e.mem.set_f32(obj + 0x14, 4.5);
        if c.word(0) != 0 {
            fill_props(e, obj, &[0.75, 0.25]);
        }
        vec![obj, 0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn screen_lod_data_math_bounds_and_io() {
    Diff::new(entry!(
        0x00a9_5de0,
        screen_lod_data::get_lod_level(Ptr, Ptr, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CRT_SQRT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, 0);
        let obj = e.mem.alloc(SCREEN_LOD_SIZE);
        let cam = e.mem.alloc(0x114);
        e.mem.set_f32(cam + 0x8c, 1.0);
        e.mem.set_f32(cam + 0x90, 2.0);
        e.mem.set_f32(cam + 0x94, 3.0);
        e.mem.set_f32(cam + 0xdc, -0.75);
        e.mem.set_f32(cam + 0xe0, 0.75);
        e.mem.set_f32(cam + 0xe4, 0.5);
        e.mem.set_f32(cam + 0xe8, -0.5);
        e.mem.set_u8(cam + 0xf4, u8::from(c.word(1) != 0));
        e.mem.set_f32(cam + 0x110, 1.3333334);
        match c.word(0) {
            0 => {
                e.mem.set_f32(obj + 0x18, 1.0);
                e.mem.set_f32(obj + 0x1c, 2.0);
                e.mem.set_f32(obj + 0x20, 3.0);
                e.mem.set_f32(obj + 0x24, 0.0);
            }
            1 => {
                e.mem.set_f32(obj + 0x18, 2.0);
                e.mem.set_f32(obj + 0x1c, 2.0);
                e.mem.set_f32(obj + 0x20, 3.0);
                e.mem.set_f32(obj + 0x24, 5.0);
            }
            2 => {
                e.mem.set_f32(obj + 0x18, 11.3);
                e.mem.set_f32(obj + 0x1c, 7.1);
                e.mem.set_f32(obj + 0x20, -4.9);
                e.mem.set_f32(obj + 0x24, 2.5);
                fill_props(e, obj, &[0.9, 0.4, 0.1]);
            }
            3 => {
                e.mem.set_f32(obj + 0x18, 50.0);
                e.mem.set_f32(obj + 0x1c, 2.0);
                e.mem.set_f32(obj + 0x20, 3.0);
                e.mem.set_f32(obj + 0x24, 0.25);
                fill_props(e, obj, &[0.9, 0.4, 0.1]);
            }
            4 => {
                e.mem.set_f32(obj + 0x18, f32::NAN);
                e.mem.set_f32(obj + 0x24, 1.0);
                fill_props(e, obj, &[0.5]);
            }
            _ => {
                e.mem.set_f32(obj + 0x18, 15.0);
                e.mem.set_f32(obj + 0x24, 2.0);
            }
        }
        vec![obj, cam, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_5fb0,
        screen_lod_data::auto_set_bound(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUND_MERGE, TRANSFORM_INVERT, BOUND_UPDATE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, 0);
        let obj = e.mem.alloc(SCREEN_LOD_SIZE);
        let node = e.mem.alloc(0xd4);
        let revisions = e.mem.alloc(12);
        e.mem.set_u32(node + 0xc0, revisions);
        e.mem.set_u32(node + 0xb8, 1);
        e.mem.set_u16(node + 0xc4, 3);
        e.mem.set_u16(node + 0xc6, 3);
        let n = c.word(0);
        if n != 0 {
            let children = e.mem.alloc(n * 4);
            let child_vt = e.mem.alloc(0x100);
            e.mem.set_u32(child_vt + 0xa4, CHILD_UPDATE_SLOT);
            let c0 = e.mem.alloc(0x40);
            e.mem.set_u32(c0, child_vt);
            let b0 = e.mem.alloc(0x10);
            e.mem.set_u32(c0 + 0x20, b0);
            let c2 = e.mem.alloc(0x40);
            e.mem.set_u32(c2, child_vt);
            e.mem.set_u32(children, c0);
            e.mem.set_u32(children + 4, 0);
            e.mem.set_u32(children + 8, c2);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa6, u16::try_from(n).unwrap_or(0));
        }
        vec![obj, node]
    })
    .goes_by_address(&[0x0096_ae90])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_61a0,
        screen_lod_data::update_world_data(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUND_MERGE, TRANSFORM_INVERT, BOUND_UPDATE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, 0);
        let obj = e.mem.alloc(SCREEN_LOD_SIZE);
        let rad = match c.word(0) {
            0 => 0.0f32,
            1 => 3.5f32,
            _ => f32::NAN,
        };
        e.mem.set_f32(obj + 0x14, rad);
        let node = e.mem.alloc(0xc0);
        vec![obj, node]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_6130,
        screen_lod_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUND_UNEQUAL])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, if c.word(0) == 1 { 1 } else { 0 });
        let a = e.mem.alloc(SCREEN_LOD_SIZE);
        let b = e.mem.alloc(SCREEN_LOD_SIZE);
        fill_props(e, a, &[0.75, 0.25]);
        match c.word(0) {
            0 | 1 => fill_props(e, b, &[0.75, 0.25]),
            2 => fill_props(e, b, &[0.75]),
            3 => fill_props(e, b, &[0.75, 0.30]),
            _ => fill_props(e, b, &[f32::NAN, 0.25]),
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_60a0, screen_lod_data::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[BASE_SAVE, BOUND_SAVE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_screen_lod_world(e, true, 0);
            let obj = e.mem.alloc(SCREEN_LOD_SIZE);
            if c.word(0) != 0 {
                fill_props(e, obj, &[0.5, 0.2]);
            }
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![obj, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_61d0, screen_lod_data::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[BASE_LOAD, NI_ALLOC, NI_FREE, MEMCPY, BOUND_LOAD])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_screen_lod_world(e, true, 0);
            let obj = e.mem.alloc(SCREEN_LOD_SIZE);
            let n = c.word(0);
            e.mem.set_u32(STREAM_BUF, n);
            for i in 0..n {
                e.mem
                    .set_f32(STREAM_BUF + 4 + 4 * i, 0.5 / (i as f32 + 1.0));
            }
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let reader = e.mem.u32(stream + 0x24c);
            e.mem.set_u32(reader + 4, 0);
            vec![obj, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_6270,
        screen_lod_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 2]), Input::Flag])
    .setup(|e, c| {
        setup_screen_lod_world(e, true, 0);
        let obj = e.mem.alloc(SCREEN_LOD_SIZE);
        if c.word(0) != 0 {
            fill_props(e, obj, &[0.8, 0.35]);
        }
        let strings = make_viewer_strings(e, if c.word(1) != 0 { 0 } else { 8 }, 8);
        vec![obj, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
