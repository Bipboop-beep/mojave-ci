//! Differential tests for `engine_typed::collision::capsule_bv` (17 functions).

use super::bv_harness::{
    alloc_capsule_bv, alloc_pt, alloc_sphere_bv, alloc_stream, alloc_transform,
    alloc_viewer_strings, setup_bv, write_cstr, BvDiffExt, OOM_FLAG,
};
use super::{object, set_answers};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::bv_common::NiCapsuleBV;
use engine_typed::collision::capsule_bv;

#[test]
fn capsule_bv_lifecycle_stream_and_viewer_strings() {
    // 00e9f170: equal
    Diff::new(entry!(
        0x00e9_f170,
        capsule_bv::equal(Ptr<NiCapsuleBV>, Ptr<NiCapsuleBV>) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let a = alloc_capsule_bv(e, [1.0, 2.0, 3.0], [0.0, 1.0, 0.0], 1.5, 0.5);
        let b = object(e, 0x3c);
        for i in 1..15u32 {
            let w = e.mem.u32(a + 4 * i);
            e.mem.set_u32(b + 4 * i, w);
        }
        match case.word(0) {
            0 => set_answers(e, b, 2, [0; 4]),
            1 => set_answers(e, b, 1, [0; 4]),
            2 => {
                set_answers(e, b, 2, [0; 4]);
                e.mem.set_u32(b + 0x38, 9.0f32.to_bits());
            }
            _ => {
                set_answers(e, b, 2, [0; 4]);
                e.mem.set_u32(b + 0x04, 9.0f32.to_bits());
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    // 00e9f1b0: rebuild_capsule
    Diff::new(entry!(
        0x00e9_f1b0,
        capsule_bv::rebuild_capsule(Ptr<NiCapsuleBV>)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let c = alloc_capsule_bv(e, [0.3, -0.7, 1.1], [0.267, 0.534, 0.802], 1.7, 0.4);
        vec![c]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00e9f280: copy, 00ea0640: copy_construct, 00ea0700: clone
    Diff::new(entry!(
        0x00e9_f280,
        capsule_bv::copy(Ptr<NiCapsuleBV>, Ptr<NiCapsuleBV>)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let dst = e.mem.alloc(0x3c);
        let src = alloc_capsule_bv(e, [1.0, -2.0, 3.0], [0.0, 0.6, 0.8], 2.0, 0.75);
        vec![dst, src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_0640,
        capsule_bv::copy_construct(Ptr<NiCapsuleBV>, Ptr<NiCapsuleBV>) -> Ptr<NiCapsuleBV>
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let dst = e.mem.alloc(0x3c);
        let src = alloc_capsule_bv(e, [1.0, -2.0, 3.0], [0.0, 0.6, 0.8], 2.0, 0.75);
        vec![dst, src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_0700,
        capsule_bv::clone(Ptr<NiCapsuleBV>) -> Ptr<NiCapsuleBV>
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        e.mem.set_u32(OOM_FLAG, case.word(0));
        vec![alloc_capsule_bv(
            e,
            [1.0, 2.0, 3.0],
            [1.0, 0.0, 0.0],
            1.5,
            0.5,
        )]
    })
    .run()
    .assert_same();

    // 00ea0690: create (success + OOM)
    Diff::new(entry!(0x00ea_0690, capsule_bv::create() -> Ptr<NiCapsuleBV>))
        .bv()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_bv(e);
            e.mem.set_u32(OOM_FLAG, case.word(0));
            vec![]
        })
        .run()
        .assert_same();

    // 00ea04b0: load_from_stream, 00ea0540: load_binary, 00ea05c0: save_binary
    Diff::new(entry!(
        0x00ea_0540,
        capsule_bv::load_binary(Ptr<NiCapsuleBV>, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let c = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 1.0);
        let mut bytes = Vec::new();
        for f in [1.0f32, 2.0, 3.0, 0.0, 1.0, 0.0, 2.5, 0.75] {
            bytes.extend_from_slice(&f.to_bits().to_le_bytes());
        }
        let stream = alloc_stream(e, 0x0a00_0106, &bytes);
        vec![c, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_04b0,
        capsule_bv::load_from_stream(Ptr) -> Ptr<NiCapsuleBV>
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        e.mem.set_u32(OOM_FLAG, case.word(0));
        let mut bytes = Vec::new();
        for f in [1.0f32, 2.0, 3.0, 0.0, 1.0, 0.0, 2.5, 0.75] {
            bytes.extend_from_slice(&f.to_bits().to_le_bytes());
        }
        let stream = alloc_stream(e, 0x0a00_0106, &bytes);
        vec![stream]
    })
    .expect_stops(|case| case.word(0) != 0)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_05c0,
        capsule_bv::save_binary(Ptr<NiCapsuleBV>, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let c = alloc_capsule_bv(e, [1.0, -2.0, 3.0], [0.0, 1.0, 0.0], 2.5, 0.75);
        let stream = alloc_stream(e, 0x0a00_0106, &[]);
        vec![c, stream]
    })
    .run()
    .assert_same();

    // 00ea0730: add_viewer_strings
    Diff::new(entry!(
        0x00ea_0730,
        capsule_bv::add_viewer_strings(Ptr<NiCapsuleBV>, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let c = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 1.0);
        let name = e.mem.alloc(16);
        write_cstr(e, name, b"cap");
        let arr = alloc_viewer_strings(e, case.word(0) as u16, case.word(0) as u16, 4);
        vec![c, name, arr]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    // 00e9f2c0: update_world_data (with ROUNDING_BY_THREAD)
    Diff::new(entry!(
        0x00e9_f2c0,
        capsule_bv::update_world_data(Ptr<NiCapsuleBV>, Ptr<NiCapsuleBV>, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let dst = e.mem.alloc(0x3c);
        let model = alloc_capsule_bv(e, [0.3, -0.7, 1.1], [0.6, 0.8, 0.0], 1.3, 0.7);
        let tf = alloc_transform(
            e,
            [0.6, -0.8, 0.0, 0.8, 0.6, 0.0, 0.0, 0.0, 1.0],
            [1.3, -2.7, 0.9],
            1.7,
        );
        vec![dst, model, tf]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}

#[test]
fn capsule_bv_sphere_and_capsule_intersections() {
    // 00e9f620: capsule_sphere_test_intersect (still/moving, separated/touching/overlapping)
    let cs_cases: &[([f32; 3], [f32; 3], [f32; 3])] = &[
        ([0.0, 0.4, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Still overlapping
        ([0.0, 1.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Still touching
        ([0.0, 3.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Still separated
        ([0.0, 2.5, 0.0], [0.0, 2.0, 0.0], [0.0, -1.0, 0.0]), // Moving hit
        ([0.0, 5.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 0.0]), // Moving miss
    ];
    Diff::new(entry!(
        0x00e9_f620,
        capsule_bv::capsule_sphere_test_intersect(f32, Ptr<NiCapsuleBV>, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_bv(e);
        let (sp_pos, cv, sv) = cs_cases[case.word(0) as usize];
        let cap = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.5);
        let sp = alloc_sphere_bv(e, sp_pos, 0.5);
        vec![1.0f32.to_bits(), cap, alloc_pt(e, cv), sp, alloc_pt(e, sv)]
    })
    .both_threads()
    .run()
    .assert_same();

    // 00e9f400: capsule_sphere_find_intersect
    Diff::new(entry!(
        0x00e9_f400,
        capsule_bv::capsule_sphere_find_intersect(
            f32,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            bool,
            Ptr,
            Ptr
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 2, 3, 4]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let (sp_pos, cv, sv) = cs_cases[case.word(0) as usize];
        let cap = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.5);
        let sp = alloc_sphere_bv(e, sp_pos, 0.5);
        vec![
            1.0f32.to_bits(),
            cap,
            alloc_pt(e, cv),
            sp,
            alloc_pt(e, sv),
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

    // 00e9f760: capsule_capsule_test_intersect & 00e9f510: capsule_capsule_find_intersect
    let cc_cases: &[([f32; 3], [f32; 3], [f32; 3])] = &[
        ([0.0, 0.3, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Still overlapping
        ([0.0, 3.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Still separated
        ([0.0, 2.0, 0.0], [0.0, 1.5, 0.0], [0.0, -1.0, 0.0]), // Moving hit
        ([0.0, 6.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 0.0]), // Moving miss
    ];
    Diff::new(entry!(
        0x00e9_f760,
        capsule_bv::capsule_capsule_test_intersect(
            f32,
            Ptr<NiCapsuleBV>,
            Ptr,
            Ptr<NiCapsuleBV>,
            Ptr,
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let (p1, v0, v1) = cc_cases[case.word(0) as usize];
        let c0 = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.5);
        let c1 = alloc_capsule_bv(e, p1, [0.0, 0.0, 1.0], 1.0, 0.5);
        vec![1.0f32.to_bits(), c0, alloc_pt(e, v0), c1, alloc_pt(e, v1)]
    })
    .both_threads()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_f510,
        capsule_bv::capsule_capsule_find_intersect(
            f32,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            bool,
            Ptr,
            Ptr
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let (p1, v0, v1) = cc_cases[case.word(0) as usize];
        let c0 = alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.5);
        let c1 = alloc_capsule_bv(e, p1, [0.0, 0.0, 1.0], 1.0, 0.5);
        vec![
            1.0f32.to_bits(),
            c0,
            alloc_pt(e, v0),
            c1,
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
}

#[test]
fn capsule_bv_triangle_intersections() {
    // 00e9f8c0: capsule_tri_test_intersect & 00e9fe80: capsule_tri_find_intersect
    let ct_cases: &[([f32; 3], [f32; 3], [f32; 3])] = &[
        ([0.3, 0.3, 0.2], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Initially overlapping
        ([0.3, 0.3, 2.5], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Still separated (above)
        ([0.3, 0.3, 2.5], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]), // Moving away (above)
        ([0.3, 0.3, -2.5], [0.0, 0.0, -1.0], [0.0, 0.0, 0.0]), // Moving away (below)
        ([0.3, 0.3, 2.5], [0.0, 0.0, -0.2], [0.0, 0.0, 0.0]), // Approaching, too slow to reach
        ([0.3, 0.3, 2.0], [0.0, 0.0, -3.0], [0.0, 0.0, 0.0]), // Moving hit from above
        ([0.3, 0.3, -2.0], [0.0, 0.0, 3.0], [0.0, 0.0, 0.0]), // Moving hit from below
        ([4.0, 4.0, 0.1], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Near plane, outside tri, still
        ([4.0, 4.0, 0.1], [-1.0, -1.0, 0.0], [0.0, 0.0, 0.0]), // Near plane, moving toward tri
    ];
    Diff::new(entry!(
        0x00e9_f8c0,
        capsule_bv::capsule_tri_test_intersect(
            f32,
            Ptr<NiCapsuleBV>,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, case| {
        setup_bv(e);
        let (cpos, cv, tv) = ct_cases[case.word(0) as usize];
        let cap = alloc_capsule_bv(e, cpos, [1.0, 0.0, 0.0], 0.4, 0.5);
        vec![
            1.0f32.to_bits(),
            cap,
            alloc_pt(e, cv),
            alloc_pt(e, [0.0, 0.0, 0.0]),
            alloc_pt(e, [2.0, 0.0, 0.0]),
            alloc_pt(e, [0.0, 2.0, 0.0]),
            alloc_pt(e, tv),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_fdc0,
        capsule_bv::capsule_tri_find_intersect(
            f32,
            Ptr<NiCapsuleBV>,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            bool,
            Ptr,
            Ptr,
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 8]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let (cpos, cv, tv) = ct_cases[case.word(0) as usize];
        let cap = alloc_capsule_bv(e, cpos, [1.0, 0.0, 0.0], 0.4, 0.5);
        vec![
            1.0f32.to_bits(),
            cap,
            alloc_pt(e, cv),
            alloc_pt(e, [0.0, 0.0, 0.0]),
            alloc_pt(e, [2.0, 0.0, 0.0]),
            alloc_pt(e, [0.0, 2.0, 0.0]),
            alloc_pt(e, tv),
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
        0x00e9_f8c0,
        capsule_bv::capsule_tri_test_intersect(
            f32,
            Ptr<NiCapsuleBV>,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
        ) -> bool
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let cap = alloc_capsule_bv(e, [0.3, 0.4, 1.9], [0.6, 0.8, 0.0], 0.4, 0.5);
        vec![
            0.73f32.to_bits(),
            cap,
            alloc_pt(e, [0.1, -0.2, -2.7]),
            alloc_pt(e, [0.1, -0.1, 0.0]),
            alloc_pt(e, [2.1, 0.2, -0.1]),
            alloc_pt(e, [-0.1, 1.9, 0.2]),
            alloc_pt(e, [0.0, 0.1, 0.2]),
        ]
    })
    .rounding_by_thread_nearest()
    .run()
    .assert_same();
}
