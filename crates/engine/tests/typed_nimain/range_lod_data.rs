//! Differential tests for `NiRangeLODData` (`gamebryo-031`, 15 functions).

use super::math_world::{
    all_viewer_doubles, make_stream, make_viewer_strings, object_world, register_stream_doubles,
    ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{range_lod_data, NIMAIN};

const RANGE_LOD_RTTI: u32 = 0x011f_5ef8;
const RANGE_LOD_SIZE: u32 = 0x28;
const CENTER_DEFAULT: u32 = 0x011f_426c;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const HIGHEST_FLOAT: u32 = 0x010a_0730;
const LOD_DATA_CTOR: u32 = 0x00aa_09a0;
const LOD_DATA_DTOR: u32 = 0x00aa_09c0;
const BASE_SAVE: u32 = 0x00a7_24d0;
const BASE_LOAD: u32 = 0x00a8_8a40;

const ARRAY_SET_AT: u32 = 0x0096_ae90;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MEMCPY: u32 = 0x00ec_44d0;

const FAKE_READ: u32 = 0x0354_1000;
const FAKE_WRITE: u32 = 0x0354_1004;
const FAKE_SAVE_LINK: u32 = 0x0354_1008;
const STREAM_BUF: u32 = 0x0354_8000;

fn setup_range_world(e: &mut Engine, alloc_ok: bool) {
    object_world(e);
    all_viewer_doubles(e);
    register_stream_doubles(e);
    e.map(0x010a_0000, 0x1000);
    e.map(STREAM_BUF, 0x1000);
    e.mem.set_cstr(0x5151_0330, b"NiRangeLODData");
    e.mem.set_u32(RANGE_LOD_RTTI, 0x5151_0330);
    e.mem.set_cstr(0x010a_07fc, b"m_kCenter");
    e.mem.set_cstr(0x010a_07ec, b"m_kWorldCenter");
    e.mem.set_cstr(0x010a_07d8, b"range[%d] = %g   %g");
    e.mem.set_f32(CENTER_DEFAULT, 1.5);
    e.mem.set_f32(CENTER_DEFAULT + 4, -2.5);
    e.mem.set_f32(CENTER_DEFAULT + 8, 3.5);
    e.mem.set_u32(LOWEST_FLOAT, 0xff7f_ffff);
    e.mem.set_u32(HIGHEST_FLOAT, 0x7f7f_ffff);
    e.register(LOD_DATA_CTOR, |_, a| a[0].into_ret());
    e.register(LOD_DATA_DTOR, |_, _| Ret::default());
    e.register(BASE_SAVE, |_, _| Ret::default());
    e.register(BASE_LOAD, |_, _| Ret::default());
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
    e.register(FAKE_READ, |e, a| {
        let pos = e.mem.u32(a[0] + 4);
        let bytes = e.mem.bytes(STREAM_BUF + pos, a[2]);
        e.mem.write(a[1], &bytes);
        a[2].into_ret()
    });
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
}

fn fill_ranges(e: &mut Engine, obj: u32, pairs: &[(f32, f32)]) {
    let n = u32::try_from(pairs.len()).unwrap_or(0);
    e.mem.set_u32(obj + 0x20, n);
    if n == 0 {
        e.mem.set_u32(obj + 0x24, 0);
        return;
    }
    let arr = e.mem.alloc(n * 0x10);
    for (i, (near, far)) in pairs.iter().enumerate() {
        let base = arr + u32::try_from(i).unwrap_or(0) * 0x10;
        e.mem.set_f32(base, *near);
        e.mem.set_f32(base + 4, *far);
        e.mem.set_f32(base + 8, *near);
        e.mem.set_f32(base + 0x0c, *far);
    }
    e.mem.set_u32(obj + 0x24, arr);
}

#[test]
fn range_lod_data_lifecycle_clone_and_resize() {
    Diff::new(entry!(0x00a9_76f0, range_lod_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_7700, range_lod_data::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_range_world(e, true);
            let obj = e.mem.alloc(RANGE_LOD_SIZE);
            vec![obj]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_7740,
        range_lod_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_range_world(e, true);
        let obj = e.mem.alloc(RANGE_LOD_SIZE);
        fill_ranges(e, obj, &[(0.0, 10.0)]);
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_78a0,
        range_lod_data::set_num_ranges(Ptr, i32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, MEMCPY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 2, 4])])
    .setup(|e, c| {
        setup_range_world(e, true);
        let obj = e.mem.alloc(RANGE_LOD_SIZE);
        if c.word(0) != 0 {
            fill_ranges(e, obj, &[(1.0, 5.0), (5.0, 20.0)]);
        }
        vec![obj, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_7c00, range_lod_data::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_range_world(e, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_7ba0,
        range_lod_data::copy_members(Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, MEMCPY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_range_world(e, true);
        let src = e.mem.alloc(RANGE_LOD_SIZE);
        let dst = e.mem.alloc(RANGE_LOD_SIZE);
        for i in 0..6u32 {
            e.mem.set_f32(src + 8 + 4 * i, 1.25 * (i as f32 + 1.0));
        }
        if c.word(0) != 0 {
            fill_ranges(e, src, &[(0.0, 15.0), (15.0, 50.0)]);
        }
        vec![src, dst, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_7c50, range_lod_data::duplicate(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, NI_ALLOC, NI_FREE, MEMCPY])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_range_world(e, true);
            let src = e.mem.alloc(RANGE_LOD_SIZE);
            e.mem.set_f32(src + 8, 2.0);
            e.mem.set_f32(src + 0x0c, -3.0);
            e.mem.set_f32(src + 0x10, 4.0);
            if c.word(0) != 0 {
                fill_ranges(e, src, &[(0.0, 10.0), (10.0, 40.0)]);
            }
            vec![src]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_7ce0,
        range_lod_data::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, NI_FREE, MEMCPY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_range_world(e, true);
        let src = e.mem.alloc(RANGE_LOD_SIZE);
        if c.word(0) != 0 {
            fill_ranges(e, src, &[(2.0, 9.0)]);
        }
        vec![src, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn range_lod_data_math_queries_and_io() {
    Diff::new(entry!(0x00a9_7690, range_lod_data::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            setup_range_world(e, true);
            let a = e.mem.alloc(RANGE_LOD_SIZE);
            let b = e.mem.alloc(RANGE_LOD_SIZE);
            fill_ranges(e, a, &[(0.0, 10.0), (10.0, 25.0)]);
            match c.word(0) {
                0 => fill_ranges(e, b, &[(0.0, 10.0), (10.0, 25.0)]),
                1 => fill_ranges(e, b, &[(0.0, 10.0)]),
                2 => fill_ranges(e, b, &[(1.0, 10.0), (10.0, 25.0)]),
                3 => fill_ranges(e, b, &[(0.0, 10.0), (10.0, 26.0)]),
                _ => fill_ranges(e, b, &[(f32::NAN, 10.0), (10.0, 25.0)]),
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_7780,
        range_lod_data::update_world_data(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_range_world(e, true);
        let obj = e.mem.alloc(RANGE_LOD_SIZE);
        e.mem.set_f32(obj + 8, 1.3333334);
        e.mem.set_f32(obj + 0x0c, -2.7182817);
        e.mem.set_f32(obj + 0x10, 3.1415927);
        if c.word(0) != 0 {
            fill_ranges(e, obj, &[(0.5, 12.333333), (12.333333, 88.75)]);
        }
        let node = e.mem.alloc(0xa0);
        let rot = [0.7f32, -0.3, 0.2, 0.3, 0.8, -0.4, -0.2, 0.4, 0.9];
        for (i, v) in rot.iter().enumerate() {
            e.mem
                .set_f32(node + 0x68 + 4 * u32::try_from(i).unwrap_or(0), *v);
        }
        e.mem.set_f32(node + 0x8c, 10.25);
        e.mem.set_f32(node + 0x90, -4.5);
        e.mem.set_f32(node + 0x94, 7.125);
        e.mem.set_f32(node + 0x98, 1.7320508);
        vec![obj, node]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_7910,
        range_lod_data::get_lod_level(Ptr, Ptr, u32) -> i32
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_range_world(e, true);
        let obj = e.mem.alloc(RANGE_LOD_SIZE);
        e.mem.set_f32(obj + 0x14, 15.3);
        e.mem.set_f32(obj + 0x18, -4.2);
        e.mem.set_f32(obj + 0x1c, 8.7);
        let cam = e.mem.alloc(0x100);
        e.mem.set_f32(cam + 0x68, 0.6);
        e.mem.set_f32(cam + 0x74, 0.8);
        e.mem.set_f32(cam + 0x80, -0.1);
        e.mem.set_f32(cam + 0x8c, 1.0);
        e.mem.set_f32(cam + 0x90, 2.0);
        e.mem.set_f32(cam + 0x94, 3.0);
        let adjust = match c.word(0) {
            0 => 1.0f32,
            1 => 2.5f32,
            2 => 20.0f32,
            3 => f32::NAN,
            _ => 1.0f32,
        };
        e.mem.set_f32(cam + 0xf4, adjust);
        if c.word(0) != 4 {
            fill_ranges(e, obj, &[(0.0, 5.0), (5.0, 20.0), (20.0, 100.0)]);
        }
        vec![obj, cam, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_79e0,
        range_lod_data::get_lod_index(Ptr, i32) -> i32
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0xffff_ffff, 0, 1, 2, 5])])
    .setup(|e, c| {
        setup_range_world(e, true);
        let obj = e.mem.alloc(RANGE_LOD_SIZE);
        match c.word(0) {
            0 => {}
            1 => fill_ranges(e, obj, &[(30.0, 60.0), (5.0, 15.0), (15.0, 30.0)]),
            _ => fill_ranges(
                e,
                obj,
                &[(10.0, 20.0), (f32::NAN, 30.0), (2.0, 10.0), (25.0, 50.0)],
            ),
        }
        vec![obj, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_7d60, range_lod_data::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_range_world(e, true);
            let obj = e.mem.alloc(RANGE_LOD_SIZE);
            if c.word(0) != 0 {
                fill_ranges(e, obj, &[(0.0, 10.0), (10.0, 50.0)]);
            }
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![obj, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_7e20, range_lod_data::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[BASE_LOAD, NI_ALLOC, NI_FREE, MEMCPY])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_range_world(e, true);
            let obj = e.mem.alloc(RANGE_LOD_SIZE);
            let count = c.word(0);
            e.mem.set_f32(STREAM_BUF, 1.0);
            e.mem.set_f32(STREAM_BUF + 4, 2.0);
            e.mem.set_f32(STREAM_BUF + 8, 3.0);
            e.mem.set_u32(STREAM_BUF + 0x0c, count);
            for i in 0..count {
                e.mem.set_f32(STREAM_BUF + 0x10 + 8 * i, 5.0 * i as f32);
                e.mem
                    .set_f32(STREAM_BUF + 0x14 + 8 * i, 5.0 * (i + 1) as f32);
            }
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![obj, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_7ef0,
        range_lod_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 2]), Input::Flag])
    .setup(|e, c| {
        setup_range_world(e, true);
        let obj = e.mem.alloc(RANGE_LOD_SIZE);
        if c.word(0) != 0 {
            fill_ranges(e, obj, &[(0.0, 12.5), (12.5, 45.25)]);
        }
        let strings = make_viewer_strings(e, if c.word(1) != 0 { 0 } else { 8 }, 8);
        vec![obj, strings]
    })
    .run()
    .assert_same();
}
