//! Differential tests for `engine_typed::collision::intersectors` (10 functions).

use super::bv_harness::{
    alloc_box_bv, alloc_capsule_bv, alloc_pt, alloc_sphere_bv, setup_bv, write_pt, BvDiffExt,
};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::intersectors;

const ID_AXES: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[test]
fn intersectors_box_capsule() {
    // 00eb38f0: Pseudodistance
    Diff::new(entry!(
        0x00eb_38f0,
        intersectors::box_capsule_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let it = e.mem.alloc(0x50);
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let cx = match case.word(0) {
            0 => 4.0,
            1 => 1.5,
            _ => 0.2,
        };
        let cap = alloc_capsule_bv(e, [cx, 0.2, -0.1], [0.0, 1.0, 0.0], 0.5, 0.5);
        e.mem.set_u32(it + 0x38, bx);
        e.mem.set_u32(it + 0x3c, cap);
        e.mem.set_u32(it + 0x40, 0.25f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.3, -0.1, 0.2]),
            alloc_pt(e, [-1.5, 0.2, 0.1]),
            0.5f32.to_bits(),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_38f0,
        intersectors::box_capsule_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let it = e.mem.alloc(0x50);
        let bx = alloc_box_bv(e, [0.1, -0.2, 0.3], ID_AXES, [1.1, 0.9, 1.3]);
        let cap = alloc_capsule_bv(e, [2.7, 0.4, -0.3], [0.0, 0.6, 0.8], 0.7, 0.4);
        e.mem.set_u32(it + 0x38, bx);
        e.mem.set_u32(it + 0x3c, cap);
        e.mem.set_u32(it + 0x40, 0.16f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.3, -0.7, 0.1]),
            alloc_pt(e, [-1.3, 0.2, 0.9]),
            0.37f32.to_bits(),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00eb3a00: ComputeContactInformation (face, edge, corner, interior, negative sides)
    let param_cases: &[([f32; 3], [f32; 3], [f32; 3])] = &[
        ([1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [-1.0, 0.0, 0.0]), // +X face
        ([-1.0, 1.0, 0.0], [0.5, -0.2, 0.0], [-0.5, 0.1, 0.0]), // Edge
        ([1.0, 1.0, -1.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Corner, zero rel vel
        ([0.1, -0.2, 0.3], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Interior, nonzero vel
    ];
    Diff::new(entry!(
        0x00eb_3a00,
        intersectors::box_capsule_compute_contact(Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let (params, bv, cv) = param_cases[case.word(0) as usize];
        let it = e.mem.alloc(0x50);
        let bx = alloc_box_bv(e, [0.1, 0.2, 0.3], ID_AXES, [1.0, 1.0, 1.0]);
        let cap = alloc_capsule_bv(e, [2.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.5, 0.5);
        e.mem.set_u32(it + 0x1c, 0.25f32.to_bits());
        e.mem.set_u32(it + 0x38, bx);
        e.mem.set_u32(it + 0x3c, cap);
        write_pt(e, it + 0x44, params);
        vec![it, alloc_pt(e, bv), alloc_pt(e, cv)]
    })
    .both_threads()
    .run()
    .assert_same();
}

#[test]
fn intersectors_box_sphere() {
    // 00eb3ca0: Pseudodistance
    Diff::new(entry!(
        0x00eb_3ca0,
        intersectors::box_sphere_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let it = e.mem.alloc(0x50);
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let sx = match case.word(0) {
            0 => 3.5,
            1 => 1.5,
            _ => 0.1,
        };
        let sp = alloc_sphere_bv(e, [sx, 0.2, 0.1], 0.5);
        e.mem.set_u32(it + 0x38, bx);
        e.mem.set_u32(it + 0x3c, sp);
        e.mem.set_u32(it + 0x40, 0.25f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.2, 0.1, -0.1]),
            alloc_pt(e, [-1.2, 0.0, 0.3]),
            0.5f32.to_bits(),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    // 00eb3d90: ComputeContactInformation (type 2 moving, type 3 box faster, sphere faster, equal)
    let cases: &[(u32, [f32; 3], [f32; 3])] = &[
        (2, [0.5, 0.1, 0.0], [-1.0, 0.2, 0.3]), // Contact type 2
        (3, [3.0, 1.0, 0.0], [0.1, 0.0, 0.0]),  // Overlap, box faster (diff < -1e-5)
        (3, [0.1, 0.0, 0.0], [3.0, 1.0, 0.0]),  // Overlap, sphere faster (diff > 1e-5)
        (3, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),  // Overlap, equal speeds
    ];
    Diff::new(entry!(
        0x00eb_3d90,
        intersectors::box_sphere_compute_contact(Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let (kind, bv, sv) = cases[case.word(0) as usize];
        let it = e.mem.alloc(0x50);
        let bx = alloc_box_bv(e, [0.1, -0.2, 0.3], ID_AXES, [1.0, 1.0, 1.0]);
        let sp = alloc_sphere_bv(e, [1.2, 0.3, -0.1], 0.5);
        e.mem.set_u32(it + 0x18, kind);
        e.mem.set_u32(it + 0x1c, 0.4f32.to_bits());
        e.mem.set_u32(it + 0x38, bx);
        e.mem.set_u32(it + 0x3c, sp);
        write_pt(e, it + 0x44, [1.0, 0.2, -0.3]);
        vec![it, alloc_pt(e, bv), alloc_pt(e, sv)]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_3d90,
        intersectors::box_sphere_compute_contact(Ptr, Ptr, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let it = e.mem.alloc(0x50);
        let bx = alloc_box_bv(e, [0.1, -0.2, 0.3], ID_AXES, [1.1, 0.9, 1.3]);
        let sp = alloc_sphere_bv(e, [1.7, 0.3, -0.4], 0.5);
        e.mem.set_u32(it + 0x18, 2);
        e.mem.set_u32(it + 0x1c, 0.37f32.to_bits());
        e.mem.set_u32(it + 0x38, bx);
        e.mem.set_u32(it + 0x3c, sp);
        write_pt(e, it + 0x44, [0.7, -0.3, 0.9]);
        vec![
            it,
            alloc_pt(e, [0.3, -0.1, 0.7]),
            alloc_pt(e, [-1.1, 0.4, 0.2]),
        ]
    })
    .rounding_by_thread_nearest()
    .run()
    .assert_same();
}

#[test]
fn intersectors_capsule_capsule_and_sphere() {
    // 00eaee50 & 00eaef80: NiCapsuleCapsuleIntersector
    Diff::new(entry!(
        0x00ea_ee50,
        intersectors::capsule_capsule_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let it = e.mem.alloc(0x50);
        let c0 = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.4);
        let c1 = alloc_capsule_bv(
            e,
            [0.5, if case.word(0) == 0 { 2.5 } else { 0.3 }, 0.1],
            [0.0, 0.0, 1.0],
            1.0,
            0.4,
        );
        e.mem.set_u32(it + 0x38, c0);
        e.mem.set_u32(it + 0x3c, c1);
        e.mem.set_u32(it + 0x40, 0.64f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.1, 0.2, -0.3]),
            alloc_pt(e, [-0.2, -1.0, 0.1]),
            0.5f32.to_bits(),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_ef80,
        intersectors::capsule_capsule_compute_contact(Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let it = e.mem.alloc(0x50);
        let c0 = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.4);
        let (kind, pos1) = match case.word(0) {
            0 => (2, [0.5, 1.0, 0.0]),
            1 => (3, [0.5, 0.2, 0.0]),
            _ => (3, [0.0, 0.0, 0.0]), // Coincident closest points -> fallback Z axis
        };
        let c1 = alloc_capsule_bv(e, pos1, [0.0, 1.0, 0.0], 1.0, 0.4);
        e.mem.set_u32(it + 0x18, kind);
        e.mem.set_u32(it + 0x1c, 0.3f32.to_bits());
        e.mem.set_u32(it + 0x38, c0);
        e.mem.set_u32(it + 0x3c, c1);
        e.mem.set_u32(it + 0x44, 0.5f32.to_bits());
        e.mem.set_u32(it + 0x48, 0.5f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.2, 0.0, 0.0]),
            alloc_pt(e, [-0.1, -0.5, 0.0]),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    // 00eaea50 & 00eaeb50: NiCapsuleSphereIntersector
    Diff::new(entry!(
        0x00ea_ea50,
        intersectors::capsule_sphere_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let it = e.mem.alloc(0x50);
        let cap = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.5);
        let sp = alloc_sphere_bv(
            e,
            [0.2, if case.word(0) == 0 { 2.0 } else { 0.3 }, 0.1],
            0.5,
        );
        e.mem.set_u32(it + 0x38, cap);
        e.mem.set_u32(it + 0x3c, sp);
        e.mem.set_u32(it + 0x40, 1.0f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.3, -0.1, 0.2]),
            alloc_pt(e, [-0.4, -0.8, 0.1]),
            0.5f32.to_bits(),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_eb50,
        intersectors::capsule_sphere_compute_contact(Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let it = e.mem.alloc(0x50);
        let cap = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.5);
        let (kind, sp_pos) = match case.word(0) {
            0 => (2, [0.0, 1.0, 0.0]),
            1 => (3, [0.0, 0.4, 0.0]),
            _ => (3, [0.0, 0.0, 0.0]),
        };
        let sp = alloc_sphere_bv(e, sp_pos, 0.5);
        e.mem.set_u32(it + 0x18, kind);
        e.mem.set_u32(it + 0x1c, 0.25f32.to_bits());
        e.mem.set_u32(it + 0x38, cap);
        e.mem.set_u32(it + 0x3c, sp);
        e.mem.set_u32(it + 0x44, 0.5f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.1, 0.2, 0.0]),
            alloc_pt(e, [0.0, -0.5, 0.1]),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
}

#[test]
fn intersectors_capsule_tri() {
    // 00eb3640: Pseudodistance
    Diff::new(entry!(
        0x00eb_3640,
        intersectors::capsule_tri_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        let it = e.mem.alloc(0x70);
        let cap = alloc_capsule_bv(
            e,
            [0.2, 0.2, if case.word(0) == 0 { 2.0 } else { 0.1 }],
            [1.0, 0.0, 0.0],
            0.5,
            0.4,
        );
        e.mem.set_u32(it + 0x38, cap);
        write_pt(e, it + 0x3c, [0.0, 0.0, 0.0]);
        write_pt(e, it + 0x48, [1.5, 0.0, 0.0]);
        write_pt(e, it + 0x54, [0.0, 1.5, 0.0]);
        e.mem.set_u32(it + 0x60, 0.16f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.1, 0.0, -0.5]),
            alloc_pt(e, [0.0, 0.1, 0.2]),
            0.5f32.to_bits(),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    // 00eb5ce0: ComputeContactInformation (type 2 vs type 3)
    Diff::new(entry!(
        0x00eb_5ce0,
        intersectors::capsule_tri_compute_contact(Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let it = e.mem.alloc(0x70);
        e.mem.set_u32(it + 0x18, case.word(0));
        e.mem.set_u32(it + 0x1c, 0.4f32.to_bits());
        write_pt(e, it + 0x3c, [0.1, -0.2, 0.3]);
        write_pt(e, it + 0x48, [1.2, 0.1, -0.1]);
        write_pt(e, it + 0x54, [-0.1, 1.3, 0.2]);
        e.mem.set_u32(it + 0x64, 0.3f32.to_bits());
        e.mem.set_u32(it + 0x68, 0.4f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.1, 0.2, 0.3]),
            alloc_pt(e, [0.3, -0.7, 0.5]),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_5ce0,
        intersectors::capsule_tri_compute_contact(Ptr, Ptr, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let it = e.mem.alloc(0x70);
        e.mem.set_u32(it + 0x18, 2);
        e.mem.set_u32(it + 0x1c, 0.37f32.to_bits());
        write_pt(e, it + 0x3c, [0.1, -0.2, 0.3]);
        write_pt(e, it + 0x48, [1.3, 0.1, -0.2]);
        write_pt(e, it + 0x54, [-0.1, 1.1, 0.4]);
        e.mem.set_u32(it + 0x64, 0.33f32.to_bits());
        e.mem.set_u32(it + 0x68, 0.41f32.to_bits());
        vec![
            it,
            alloc_pt(e, [0.1, 0.2, 0.3]),
            alloc_pt(e, [0.3, -0.7, 0.5]),
        ]
    })
    .rounding_by_thread_nearest()
    .run()
    .assert_same();
}
