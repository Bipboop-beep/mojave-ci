//! Differential tests for `engine_typed::collision::bv_dispatch` (10 functions).

use super::bv_harness::{
    alloc_pt, alloc_sphere_bv, alloc_stream, setup_bv, write_pt, BvDiffExt, OOM_FLAG,
};
use super::{logged, object, set_answers, set_logged_answer};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::bv_dispatch;

#[test]
fn bv_dispatch_conversions_and_tables() {
    // 00e9c7d0: ConvertToSphereBV_Fast, 00e9c800: ConvertToSphereBV_Safe, 00e9c850: ConvertToBoxBV
    Diff::new(entry!(
        0x00e9_c7d0,
        bv_dispatch::convert_to_sphere_bv_fast(f32, Ptr) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![2.5f32.to_bits(), alloc_pt(e, [1.0, -2.0, 3.0])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_c800,
        bv_dispatch::convert_to_sphere_bv_safe(f32, Ptr) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        e.mem.set_u32(OOM_FLAG, case.word(0));
        vec![2.5f32.to_bits(), alloc_pt(e, [1.0, -2.0, 3.0])]
    })
    .expect_stops(|case| case.word(0) != 0)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_c850,
        bv_dispatch::convert_to_box_bv(u32, Ptr) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_bv(e);
        match case.word(0) {
            0 => vec![0, alloc_pt(e, [0.0, 0.0, 0.0])],
            1 => vec![3, 0],
            2 => {
                // flat points
                let pts = e.mem.alloc(36);
                write_pt(e, pts, [0.0, 0.0, 0.0]);
                write_pt(e, pts + 12, [2.0, 0.0, 0.0]);
                write_pt(e, pts + 24, [1.0, 3.0, 0.0]);
                vec![3, pts]
            }
            3 => {
                // 3D points -> eigen fit
                let pts = e.mem.alloc(48);
                write_pt(e, pts, [0.0, 0.0, 0.0]);
                write_pt(e, pts + 12, [2.0, 0.0, 0.0]);
                write_pt(e, pts + 24, [0.0, 3.0, 0.0]);
                write_pt(e, pts + 36, [0.0, 0.0, 4.0]);
                vec![4, pts]
            }
            _ => {
                // OOM after box fit
                e.mem.set_u32(OOM_FLAG, 1);
                let pts = e.mem.alloc(36);
                write_pt(e, pts, [0.0, 0.0, 0.0]);
                write_pt(e, pts + 12, [2.0, 0.0, 0.0]);
                write_pt(e, pts + 24, [1.0, 3.0, 0.0]);
                vec![3, pts]
            }
        }
    })
    .expect_stops(|case| case.word(0) == 4)
    .run()
    .assert_same();

    // 00e9c8c0, 00e9c950: direct and swapped pair dispatch
    Diff::new(entry!(
        0x00e9_c8c0,
        bv_dispatch::test_volume_pair(f32, Ptr, Ptr, Ptr, Ptr) -> u8
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let tbl = e.mem.alloc(0x90);
        e.mem.set_u32(0x0126_fa94, tbl);
        e.register(0x00ff_5220, logged::<0x31>);
        set_logged_answer(e, 0x31, 1);
        if case.word(0) == 0 {
            e.mem.set_u32(tbl + 4 * (6 + 2), 0x00ff_5220);
        } else {
            e.mem.set_u32(tbl + 4 * (2 * 6 + 1), 0x00ff_5220);
        }
        let v0 = object(e, 0x10);
        let v1 = object(e, 0x10);
        set_answers(e, v0, 1, [0; 4]);
        set_answers(e, v1, 2, [0; 4]);
        vec![0.5f32.to_bits(), v0, e.mem.alloc(12), v1, e.mem.alloc(12)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_c950,
        bv_dispatch::find_volume_pair(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr) -> u8
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let tbl = e.mem.alloc(0x90);
        e.mem.set_u32(0x0126_fa98, tbl);
        e.register(0x00ff_5224, logged::<0x32>);
        set_logged_answer(e, 0x32, 1);
        if case.word(0) == 0 {
            e.mem.set_u32(tbl + 4 * (6 + 2), 0x00ff_5224);
        } else {
            e.mem.set_u32(tbl + 4 * (2 * 6 + 1), 0x00ff_5224);
        }
        let v0 = object(e, 0x10);
        let v1 = object(e, 0x10);
        set_answers(e, v0, 1, [0; 4]);
        set_answers(e, v1, 2, [0; 4]);
        vec![
            0.5f32.to_bits(),
            v0,
            e.mem.alloc(12),
            v1,
            e.mem.alloc(12),
            e.mem.alloc(4),
            e.mem.alloc(12),
            1,
            e.mem.alloc(12),
            e.mem.alloc(12),
        ]
    })
    .run()
    .assert_same();

    // 00e9ca10 & 00e9ca50: triangle dispatch
    Diff::new(entry!(
        0x00e9_ca10,
        bv_dispatch::test_volume_triangle(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u8
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let tbl = e.mem.alloc(0x18);
        e.mem.set_u32(0x0126_fa9c, tbl);
        e.register(0x00ff_5228, logged::<0x33>);
        set_logged_answer(e, 0x33, 1);
        e.mem.set_u32(tbl + 8, 0x00ff_5228);
        let v = object(e, 0x10);
        set_answers(e, v, 2, [0; 4]);
        vec![0.5f32.to_bits(), v, 1, 2, 3, 4, 5]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_ca50,
        bv_dispatch::find_volume_triangle(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr
        ) -> u8
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let tbl = e.mem.alloc(0x18);
        e.mem.set_u32(0x0126_faa0, tbl);
        e.register(0x00ff_522c, logged::<0x34>);
        set_logged_answer(e, 0x34, 1);
        e.mem.set_u32(tbl + 8, 0x00ff_522c);
        let v = object(e, 0x10);
        set_answers(e, v, 2, [0; 4]);
        let mut a = vec![0.5f32.to_bits(), v];
        a.extend(1..=10u32);
        a
    })
    .run()
    .assert_same();

    // 00eac170: sphere_load_from_stream (including OOM)
    Diff::new(entry!(
        0x00ea_c170,
        bv_dispatch::sphere_load_from_stream(Ptr) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        e.mem.set_u32(OOM_FLAG, case.word(0));
        e.register(0x00ff_5230, logged::<0x35>);
        e.mem.set_u32(0x010f_1854, 0x00ff_5230);
        vec![alloc_stream(e, 0x0a00_0106, &[])]
    })
    .expect_stops(|case| case.word(0) != 0)
    .run()
    .assert_same();
}

#[test]
fn bv_dispatch_sphere_sphere_intersections() {
    type SphereCase = ([f32; 3], [f32; 3], [f32; 3], [f32; 3], f32);
    let cases: &[SphereCase] = &[
        // 0: approaching, hit within time
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [-2.0, 0.0, 0.0],
            1.0,
        ),
        // 1: approaching, misses past time
        (
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [5.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            1.0,
        ),
        // 2: approaching, closest approach misses (disc < 0)
        (
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [4.0, 3.0, 0.0],
            [-4.0, 0.0, 0.0],
            1.0,
        ),
        // 3: approaching, already overlapping (q <= 0, c > small)
        (
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.5, 0.2, 0.0],
            [-1.0, 0.0, 0.0],
            1.0,
        ),
        // 4: approaching, coincident centers (c <= small -> default normal)
        (
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            1.0,
        ),
        // 5: separating, already touching (w0 < w1)
        (
            [0.0, 0.0, 0.0],
            [0.1, 0.0, 0.0],
            [1.0, 0.2, 0.0],
            [2.0, 0.0, 0.0],
            1.0,
        ),
        // 6: separating, already touching (w0 >= w1)
        (
            [0.0, 0.0, 0.0],
            [-2.0, 0.0, 0.0],
            [1.0, 0.2, 0.0],
            [0.1, 0.0, 0.0],
            1.0,
        ),
        // 7: stationary, separated
        (
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [5.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            1.0,
        ),
        // 8: grazing end-of-time within tolerance
        (
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            1.0,
        ),
    ];

    Diff::new(entry!(
        0x00ea_b9d0,
        bv_dispatch::sphere_sphere_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, case| {
        setup_bv(e);
        let (c0, v0, c1, v1, t) = cases[case.word(0) as usize];
        vec![
            t.to_bits(),
            alloc_sphere_bv(e, c0, 1.0),
            alloc_pt(e, v0),
            alloc_sphere_bv(e, c1, 1.0),
            alloc_pt(e, v1),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ea_b9d0,
        bv_dispatch::sphere_sphere_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            0.73f32.to_bits(),
            alloc_sphere_bv(e, [0.1, -0.2, 0.3], 0.9),
            alloc_pt(e, [0.7, -0.3, 0.2]),
            alloc_sphere_bv(e, [2.7, 0.4, -0.5], 1.1),
            alloc_pt(e, [-1.9, 0.2, 0.8]),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_bb20,
        bv_dispatch::sphere_sphere_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u8, Ptr, Ptr
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let (c0, v0, c1, v1, t) = cases[case.word(0) as usize];
        vec![
            t.to_bits(),
            alloc_sphere_bv(e, c0, 1.0),
            alloc_pt(e, v0),
            alloc_sphere_bv(e, c1, 1.0),
            alloc_pt(e, v1),
            e.mem.alloc(4),
            e.mem.alloc(12),
            case.word(1),
            e.mem.alloc(12),
            e.mem.alloc(12),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ea_bb20,
        bv_dispatch::sphere_sphere_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u8, Ptr, Ptr
        ) -> bool
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            0.91f32.to_bits(),
            alloc_sphere_bv(e, [0.1, -0.2, 0.3], 0.9),
            alloc_pt(e, [0.7, -0.3, 0.2]),
            alloc_sphere_bv(e, [2.7, 0.4, -0.5], 1.1),
            alloc_pt(e, [-1.9, 0.2, 0.8]),
            e.mem.alloc(4),
            e.mem.alloc(12),
            1,
            e.mem.alloc(12),
            e.mem.alloc(12),
        ]
    })
    .rounding_by_thread_nearest()
    .run()
    .assert_same();
}
