//! Differential tests for `engine_typed::collision::distance` (4 functions).

use super::bv_harness::{alloc_pt, alloc_segment, alloc_trigon, setup_bv, BvDiffExt};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::distance;

#[test]
fn distance_point_segment() {
    let cases: &[([f32; 3], [f32; 3], [f32; 3])] = &[
        // Before start (t = 0)
        ([-2.0, 1.0, 0.5], [0.0, 0.0, 0.0], [3.0, 0.0, 0.0]),
        // Interior (0 < t < 1)
        ([1.25, 2.0, -0.5], [0.0, 0.0, 0.0], [3.0, 0.0, 0.0]),
        // Past end (t = 1)
        ([5.0, -1.0, 0.5], [0.0, 0.0, 0.0], [3.0, 0.0, 0.0]),
        // Degenerate zero-length segment
        ([1.0, 2.0, 3.0], [1.0, 1.0, 1.0], [0.0, 0.0, 0.0]),
        // Touching segment
        ([1.5, 0.0, 0.0], [0.0, 0.0, 0.0], [3.0, 0.0, 0.0]),
        // Rounding-sensitive non-power-of-two values
        ([0.3, 0.7, 1.1], [-0.1, 0.2, 0.3], [1.3, 0.9, -0.7]),
    ];
    Diff::new(entry!(
        0x00ea_f1f0,
        distance::point_segment(Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_bv(e);
        let (p, o, d) = cases[case.word(0) as usize];
        vec![alloc_pt(e, p), alloc_segment(e, o, d), e.mem.alloc(4)]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ea_f1f0,
        distance::point_segment(Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            alloc_pt(e, [0.3, 0.7, 1.1]),
            alloc_segment(e, [-0.1, 0.2, 0.3], [1.3, 0.9, -0.7]),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}

#[test]
fn distance_point_triangle() {
    // Hits all 7 Voronoi regions (0..6) of Eberly's point-triangle distance + rounding case.
    let points: &[[f32; 3]] = &[
        [0.25, 0.25, 1.5],   // Region 0 (interior)
        [1.5, 1.5, 0.5],     // Region 1 (hypotenuse)
        [-0.5, 2.0, -1.0],   // Region 2 (top vertex / edge)
        [-1.0, 0.4, 0.2],    // Region 3 (left edge)
        [-1.0, -1.0, 0.5],   // Region 4 (origin vertex)
        [0.4, -1.0, -0.3],   // Region 5 (bottom edge)
        [2.0, -0.5, 0.7],    // Region 6 (right vertex / edge)
        [0.0, 0.0, 0.0],     // Touching vertex
        [0.33, 0.33, 0.0],   // On triangle plane
        [0.13, 0.71, -0.37], // Rounding-sensitive
    ];
    Diff::new(entry!(
        0x00eb_5450,
        distance::point_triangle(Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, case| {
        setup_bv(e);
        let p = points[case.word(0) as usize];
        let tri = alloc_trigon(e, [0.0, 0.0, 0.0], [1.3, 0.1, 0.2], [0.1, 1.1, -0.3]);
        vec![alloc_pt(e, p), tri, e.mem.alloc(4), e.mem.alloc(4)]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_5450,
        distance::point_triangle(Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let tri = alloc_trigon(e, [0.1, -0.2, 0.3], [1.3, 0.1, 0.2], [0.1, 1.1, -0.3]);
        vec![
            alloc_pt(e, [0.33, 0.71, -0.37]),
            tri,
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}

#[test]
fn distance_segment_segment() {
    // Oblique edges let the closest point move off a corner onto either edge.
    const OFFSETS: &[u32] = &[0, 1, 2, 3, 4, 5, 6];
    const VALUES: [f32; 7] = [-3.0, -1.5, -0.5, 0.25, 0.5, 1.5, 3.0];
    Diff::new(entry!(
        0x00ea_f310,
        distance::segment_segment(Ptr, Ptr, Ptr, Ptr) -> f64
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
        let dy = if case.word(3) == 0 { 0.0 } else { 0.5 };
        vec![
            alloc_segment(e, [0.0; 3], [1.0, 0.0, 0.0]),
            alloc_segment(e, [x, y, 1.0], [dx, dy, 0.0]),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    // Hits all 9 regions of non-parallel segments + parallel + anti-parallel + degenerate segments.
    type SegPair = ([f32; 3], [f32; 3], [f32; 3], [f32; 3]);
    let pairs: &[SegPair] = &[
        // Skew interior
        (
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [1.0, -1.0, 1.0],
            [0.0, 2.0, 0.0],
        ),
        // Region 1..8 endpoint combinations
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [3.0, 2.0, 1.0],
            [0.0, 1.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [-2.0, 2.0, 1.0],
            [0.0, 1.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [-2.0, -3.0, 1.0],
            [0.0, 1.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [3.0, -3.0, 1.0],
            [0.0, 1.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.5, 2.0, 1.0],
            [0.0, 1.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.5, -3.0, 1.0],
            [0.0, 1.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [3.0, 0.0, 1.0],
            [0.0, 2.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [-2.0, 0.0, 1.0],
            [0.0, 2.0, 0.0],
        ),
        // Parallel separated, overlapping, and anti-parallel
        (
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.5, 1.0, 0.0],
            [2.0, 0.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [5.0, 1.0, 0.0],
            [2.0, 0.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [-4.0, 1.0, 0.0],
            [2.0, 0.0, 0.0],
        ),
        (
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [1.5, 1.0, 0.0],
            [-2.0, 0.0, 0.0],
        ),
        // Intersecting segments (distance 0)
        (
            [0.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
            [2.0, -2.0, 0.0],
        ),
        // Degenerate zero-length segment
        (
            [1.0, 2.0, 3.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
        ),
    ];
    Diff::new(entry!(
        0x00ea_f310,
        distance::segment_segment(Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .setup(|e, case| {
        setup_bv(e);
        let (o0, d0, o1, d1) = pairs[case.word(0) as usize];
        vec![
            alloc_segment(e, o0, d0),
            alloc_segment(e, o1, d1),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ea_f310,
        distance::segment_segment(Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            alloc_segment(e, [0.1, -0.3, 0.7], [1.3, 0.7, -0.9]),
            alloc_segment(e, [0.4, 0.2, -0.1], [-0.5, 1.1, 0.6]),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}

#[test]
fn distance_segment_triangle() {
    // Crossing interior, separated near each edge/vertex, parallel to plane, degenerate segment.
    let segs: &[([f32; 3], [f32; 3])] = &[
        ([0.25, 0.25, -1.0], [0.0, 0.0, 2.0]), // Pierces interior (dist = 0)
        ([0.25, 0.25, 1.0], [0.0, 0.0, 2.0]),  // Above interior (separated)
        ([0.25, 0.25, -3.0], [0.0, 0.0, 2.0]), // Below interior (endpoint r = 1)
        ([0.25, 0.25, 0.5], [1.0, 0.0, 0.0]),  // Parallel to triangle plane
        ([-1.0, 0.5, 0.3], [0.2, 0.8, 0.1]),   // Closest to edge 1
        ([0.5, -1.0, 0.3], [0.8, 0.2, -0.1]),  // Closest to edge 0
        ([1.2, 1.2, 0.3], [-0.3, 0.4, 0.2]),   // Closest to hypotenuse
        ([0.2, 0.2, 0.0], [0.5, 0.3, 0.0]),    // Coplanar touching
        ([0.5, 0.5, 1.0], [0.0, 0.0, 0.0]),    // Degenerate zero-length segment
        ([0.8, 0.4, -1.0], [0.0, 0.0, 2.0]),   // Asymmetric hypotenuse crossing (r in [0,1])
        ([0.9, 0.3, 0.5], [0.1, 0.1, 1.0]),    // Asymmetric hypotenuse (r < 0)
        ([0.9, 0.3, -1.5], [0.0, 0.0, 1.0]),   // Asymmetric hypotenuse (r > 1)
    ];
    Diff::new(entry!(
        0x00eb_1d20,
        distance::segment_triangle(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        setup_bv(e);
        let (o, d) = segs[case.word(0) as usize];
        let tri = alloc_trigon(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        vec![
            alloc_segment(e, o, d),
            tri,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_1d20,
        distance::segment_triangle(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let tri = alloc_trigon(e, [0.1, -0.2, 0.3], [1.3, 0.2, -0.1], [-0.1, 1.1, 0.4]);
        vec![
            alloc_segment(e, [0.3, 0.4, 0.9], [0.7, -0.5, -0.4]),
            tri,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}
