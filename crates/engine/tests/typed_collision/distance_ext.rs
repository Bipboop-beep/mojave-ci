//! Differential tests for `engine_typed::collision::distance_ext` (10 functions).

use super::bv_harness::{alloc_pt, alloc_segment, alloc_trigon, setup_bv, write_pt, BvDiffExt};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::distance_ext;

fn alloc_raw_box(e: &mut Engine, center: [f32; 3], axes: [[f32; 3]; 3], ext: [f32; 3]) -> u32 {
    let b = e.mem.alloc(0x3c);
    write_pt(e, b, center);
    write_pt(e, b + 0x0c, axes[0]);
    write_pt(e, b + 0x18, axes[1]);
    write_pt(e, b + 0x24, axes[2]);
    write_pt(e, b + 0x30, ext);
    b
}

const ID_AXES: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const ROT_AXES: [[f32; 3]; 3] = [[0.6, 0.8, 0.0], [-0.48, 0.36, 0.8], [0.64, -0.48, 0.6]];

#[test]
fn distance_ext_point_parallelogram() {
    // Vary the slope and relative edge lengths for the nested corner clamps.
    const OFFSETS: &[u32] = &[0, 1, 2, 3, 4, 5, 6];
    const VALUES: [f32; 7] = [-3.0, -1.5, -0.5, 0.25, 0.5, 1.5, 3.0];
    Diff::new(entry!(
        0x00eb_6150,
        distance_ext::point_parallelogram(Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[
        Input::Of(OFFSETS),
        Input::Of(OFFSETS),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        setup_bv(e);
        let x = VALUES[case.word(0) as usize];
        let y = VALUES[case.word(1) as usize];
        let dx = if case.word(2) == 0 { -1.0 } else { 1.0 };
        let dy = if case.word(3) == 0 { 0.5 } else { 2.0 };
        vec![
            alloc_pt(e, [x, y, 0.3]),
            alloc_trigon(e, [0.0; 3], [1.0, 0.0, 0.0], [dx, dy, 0.0]),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    // 00eb6150: all 9 regions + parallel/degenerate edges (e0 longer & e1 longer)
    let points: &[[f32; 3]] = &[
        [0.4, 0.6, 1.2],   // 0: interior
        [-0.5, -0.5, 0.3], // 1: s<0, t<0 (b0>=0, b1>=0)
        [-0.5, 0.4, 0.3],  // 2: s<0, 0<=t<=1
        [-0.5, 1.5, 0.3],  // 3: s<0, t>1
        [0.4, -0.5, 0.3],  // 4: 0<=s<=1, t<0
        [0.4, 1.5, 0.3],   // 5: 0<=s<=1, t>1
        [1.5, -0.5, 0.3],  // 6: s>1, t<0
        [1.5, 0.4, 0.3],   // 7: s>1, 0<=t<=1
        [1.5, 1.5, 0.3],   // 8: s>1, t>1
        [0.8, -0.2, 0.0],  // 9: oblique corner check
        [-0.2, 1.8, 0.0],  // 10: oblique far-t
        [1.8, 1.8, 0.0],   // 11: oblique far-corner
    ];
    Diff::new(entry!(
        0x00eb_6150,
        distance_ext::point_parallelogram(Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        setup_bv(e);
        let p = alloc_pt(e, points[case.word(0) as usize]);
        let sh = match case.word(1) {
            0 => alloc_trigon(e, [0.0, 0.0, 0.0], [1.0, 0.3, 0.0], [0.4, 1.0, 0.0]),
            1 => alloc_trigon(e, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // parallel e0 > e1
            _ => alloc_trigon(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]), // parallel e1 > e0
        };
        vec![p, sh, e.mem.alloc(4), e.mem.alloc(4)]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_6150,
        distance_ext::point_parallelogram(Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            alloc_pt(e, [0.37, 0.61, 1.13]),
            alloc_trigon(e, [0.1, -0.2, 0.3], [1.1, 0.3, -0.2], [0.2, 1.3, 0.4]),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}

#[test]
fn distance_ext_segment_parallelogram_and_triangle_moving_segment() {
    // 00eaff20: parallel, interior (rr 0/1/2), and exterior (sr,tr) x (rr 0/1/2)
    type SegParCase = ([f32; 3], [f32; 3]);
    let cases: &[SegParCase] = &[
        ([0.4, 0.4, -1.0], [0.0, 0.0, 2.0]), // 0: crosses interior (rr=1, sr=1, tr=1)
        ([0.4, 0.4, 1.0], [0.0, 0.0, 2.0]),  // 1: above interior (rr=0, sr=1, tr=1)
        ([0.4, 0.4, -3.0], [0.0, 0.0, 1.0]), // 2: below interior (rr=2, sr=1, tr=1)
        ([0.5, 0.5, 1.0], [1.0, 0.0, 0.0]),  // 3: parallel to parallelogram
        ([-1.0, -1.0, -1.0], [0.0, 0.0, 2.0]), // 4: sr=0, tr=0, rr=1
        ([-1.0, 0.5, -3.0], [0.0, 0.0, 1.0]), // 5: sr=0, tr=1, rr=2 (dropped start check)
        ([-1.0, 2.0, 1.0], [0.0, 0.0, 2.0]), // 6: sr=0, tr=2, rr=0
        ([0.5, -1.0, -1.0], [0.0, 0.0, 2.0]), // 7: sr=1, tr=0, rr=1
        ([0.5, 2.0, -1.0], [0.0, 0.0, 2.0]), // 8: sr=1, tr=2, rr=1
        ([2.0, -1.0, 1.0], [0.0, 0.0, 2.0]), // 9: sr=2, tr=0, rr=0
        ([2.0, 0.5, -1.0], [0.0, 0.0, 2.0]), // 10: sr=2, tr=1, rr=1
        ([2.0, 2.0, -3.0], [0.0, 0.0, 1.0]), // 11: sr=2, tr=2, rr=2
    ];
    Diff::new(entry!(
        0x00ea_ff20,
        distance_ext::segment_parallelogram(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        setup_bv(e);
        let (o, d) = cases[case.word(0) as usize];
        vec![
            alloc_segment(e, o, d),
            alloc_trigon(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ea_ff20,
        distance_ext::segment_parallelogram(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            alloc_segment(e, [0.3, 0.4, -1.1], [0.1, -0.2, 2.3]),
            alloc_trigon(e, [0.1, -0.2, 0.3], [1.1, 0.2, -0.1], [-0.1, 1.2, 0.3]),
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00eb3230: triangle_moving_segment (all 6 candidates can win)
    type TriMoveCase = ([f32; 3], [f32; 3], [f32; 3]);
    let tcases: &[TriMoveCase] = &[
        ([0.5, -0.5, 0.2], [0.0, 0.2, 0.0], [0.0, 0.0, 1.0]), // 0: edge 0 wins
        ([-0.5, 0.5, 0.2], [0.2, 0.0, 0.0], [0.0, 0.0, 1.0]), // 1: edge 1 wins
        ([0.9, 0.9, 0.2], [0.2, 0.2, 0.0], [0.0, 0.0, 1.0]),  // 2: edge 2 wins
        ([0.3, 0.3, 0.1], [0.0, 0.0, 1.0], [0.0, 0.0, 2.0]),  // 3: start wins
        ([0.3, 0.3, 2.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.9]), // 4: end wins
        ([0.3, 0.3, 2.0], [0.0, 0.0, -1.5], [0.0, 0.0, -0.4]), // 5: far end path wins
    ];
    Diff::new(entry!(
        0x00eb_3230,
        distance_ext::triangle_moving_segment(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_bv(e);
        let (o, d, disp) = tcases[case.word(0) as usize];
        let tri = alloc_trigon(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let moving = e.mem.alloc(36);
        write_pt(e, moving, o);
        write_pt(e, moving + 12, d);
        write_pt(e, moving + 24, disp);
        vec![
            tri,
            moving,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_3230,
        distance_ext::triangle_moving_segment(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let tri = alloc_trigon(e, [0.1, -0.2, 0.3], [1.1, 0.2, -0.1], [-0.1, 1.2, 0.2]);
        let moving = e.mem.alloc(36);
        write_pt(e, moving, [0.3, 0.4, 1.7]);
        write_pt(e, moving + 12, [0.2, -0.3, -0.9]);
        write_pt(e, moving + 24, [-0.1, 0.2, -0.7]);
        vec![
            tri,
            moving,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}

#[test]
fn distance_ext_point_and_segment_box() {
    // 00eb42e0: point_box
    let pts: &[[f32; 3]] = &[
        [0.2, -0.3, 0.4],
        [-3.0, 0.0, 0.0],
        [3.0, -4.0, 5.0],
        [-2.0, -3.0, -4.0],
    ];
    Diff::new(entry!(
        0x00eb_42e0,
        distance_ext::point_box(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let b = alloc_raw_box(e, [0.1, -0.2, 0.3], ROT_AXES, [1.0, 1.5, 2.0]);
        vec![
            alloc_pt(e, pts[case.word(0) as usize]),
            b,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_42e0,
        distance_ext::point_box(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let b = alloc_raw_box(e, [0.1, -0.2, 0.3], ROT_AXES, [1.1, 1.3, 1.7]);
        vec![
            alloc_pt(e, [2.7, -3.1, 1.9]),
            b,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00eb50f0: segment_box covering all 8 direction octants, reflections, parameter < 0 / [0,1] / > 1
    type SegBoxCase = ([f32; 3], [f32; 3]);
    let scases: &[SegBoxCase] = &[
        ([2.0, 2.0, 2.0], [1.0, 1.0, 1.0]), // 0: +++ (t < 0 -> point_box start)
        ([-3.0, -2.5, -2.0], [4.0, 3.0, 2.0]), // 1: +++ crosses box (0 <= t <= 1)
        ([-5.0, -5.0, -5.0], [1.0, 1.0, 1.0]), // 2: +++ (t > 1 -> point_box end)
        ([2.0, 2.0, 0.5], [-3.0, -2.0, 0.0]), // 3: ++0 reflected -> case_one_zero (2)
        ([2.0, 0.5, 2.0], [-3.0, 0.0, -2.0]), // 4: +0+ reflected -> case_one_zero (1)
        ([0.5, 2.0, 2.0], [0.0, -3.0, -2.0]), // 5: 0++ reflected -> case_one_zero (0)
        ([2.0, 2.0, 0.5], [-3.0, 0.0, 0.0]), // 6: +00 -> case_two_zeros (0)
        ([2.0, 2.0, 0.5], [0.0, -3.0, 0.0]), // 7: 0+0 -> case_two_zeros (1)
        ([2.0, 0.5, 2.0], [0.0, 0.0, -3.0]), // 8: 00+ -> case_two_zeros (2)
        ([2.0, -2.0, 3.0], [0.0, 0.0, 0.0]), // 9: 000 -> case_all_zeros
        ([3.0, 1.5, -3.0], [-1.0, -2.0, 0.5]), // 10: face edge/corner in 00eb4590
        ([2.5, -3.0, -2.5], [1.0, 3.0, 2.0]), // 11: face edge 2 / corner in 00eb4590
    ];
    Diff::new(entry!(
        0x00eb_50f0,
        distance_ext::segment_box(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        setup_bv(e);
        let (o, d) = scases[case.word(0) as usize];
        let b = alloc_raw_box(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        vec![
            alloc_segment(e, o, d),
            b,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_50f0,
        distance_ext::segment_box(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let b = alloc_raw_box(e, [0.1, -0.2, 0.3], ROT_AXES, [1.1, 0.9, 1.3]);
        vec![
            alloc_segment(e, [2.7, -1.9, 2.3], [-1.7, 2.1, -1.3]),
            b,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // Direct differential tests of the 5 register-convention helpers (00eb4490, 00eb4590, 00eb4cd0, 00eb4de0, 00eb5010)
    // using non-dyadic inputs and ROUNDING_BY_THREAD coverage.
    Diff::new(entry!(
        0x00eb_4490,
        distance_ext::seg_box_case_all_zeros(Ptr, Ptr, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            alloc_pt(e, [-2.37, 0.43, 3.19]),
            alloc_raw_box(e, [0.0, 0.0, 0.0], ID_AXES, [1.13, 0.87, 1.29]),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_4590,
        distance_ext::seg_box_face(Ptr, u32, u32, Ptr, Ptr, u32, Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_bv(e);
        let (pt, dir) = match case.word(0) {
            0 => ([2.17, 0.13, -0.09], [1.13, 0.91, 1.27]), // crosses face (first && second)
            1 => ([2.17, -3.11, 0.19], [1.13, 0.91, 1.27]), // first && !second -> edge 1 (t<=limit)
            2 => ([2.17, 0.19, -3.11], [1.13, 0.91, 1.27]), // !first && second -> edge 2
            3 => ([2.17, -4.13, -4.29], [1.13, 0.91, 1.27]), // !first && !second -> corner
            4 => ([2.17, -10.1, 0.13], [0.13, 5.17, 1.07]), // edge 1 > limit
            _ => ([2.17, -3.13, -10.1], [0.13, 1.07, 5.17]), // edge 2 > limit
        };
        let ext = [1.13f32, 0.91, 1.27];
        let offsets = [pt[0] - ext[0], pt[1] - ext[1], pt[2] - ext[2]];
        let b = alloc_raw_box(e, [0.0, 0.0, 0.0], ID_AXES, ext);
        vec![
            alloc_pt(e, pt),
            1,
            2,
            alloc_pt(e, dir),
            b,
            0,
            alloc_pt(e, offsets),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_4cd0,
        distance_ext::seg_box_case_no_zeros(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let pt = match case.word(0) {
            0 => [3.17, 0.19, -0.23],
            1 => [-0.17, 3.19, 0.23],
            _ => [0.23, -0.17, 3.19],
        };
        vec![
            alloc_raw_box(e, [0.0, 0.0, 0.0], ID_AXES, [1.13, 0.91, 1.27]),
            e.mem.alloc(4),
            e.mem.alloc(4),
            alloc_pt(e, pt),
            alloc_pt(e, [1.13, 0.87, 1.29]),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_4de0,
        distance_ext::seg_box_case_one_zero(u32, u32, Ptr, Ptr, Ptr, u32, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let (pt, dir) = match case.word(0) {
            0 => ([3.17, 0.13, 2.29], [1.13, 0.91, 0.0]),
            1 => ([3.17, -5.13, -2.29], [1.13, 0.91, 0.0]),
            2 => ([0.13, 3.17, 0.47], [1.13, 0.91, 0.0]),
            _ => ([-5.13, 3.17, 2.29], [1.13, 0.91, 0.0]),
        };
        vec![
            0,
            1,
            alloc_pt(e, pt),
            alloc_pt(e, dir),
            alloc_raw_box(e, [0.0, 0.0, 0.0], ID_AXES, [1.13, 0.91, 1.27]),
            2,
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_5010,
        distance_ext::seg_box_case_two_zeros(Ptr, u32, u32, Ptr, Ptr, u32, Ptr, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            alloc_pt(e, [3.17, -2.29, 4.13]),
            1,
            2,
            e.mem.alloc(4),
            alloc_raw_box(e, [0.0, 0.0, 0.0], ID_AXES, [1.13, 0.91, 1.27]),
            0,
            alloc_pt(e, [2.17, 0.0, 0.0]),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}
