//! Differential tests for `engine_typed::collision::box_bv` (21 functions) and `box_tri_find` (1).

use super::bv_harness::{
    alloc_box_bv, alloc_capsule_bv, alloc_pt, alloc_sphere_bv, alloc_stream, alloc_transform,
    alloc_viewer_strings, setup_bv, write_cstr, BvDiffExt, OOM_FLAG,
};
use super::{object, set_answers};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::bv_common::NiBoxBV;
use engine_typed::collision::{box_bv, box_tri_find};

const ID_AXES: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const ROT_AXES: [[f32; 3]; 3] = [[0.6, 0.8, 0.0], [-0.48, 0.36, 0.8], [0.64, -0.48, 0.6]];

#[test]
fn box_world_data_nan_operands() {
    use engine_core::typed::diff::{MAIN_THREAD, OTHER_THREADS};
    use engine_core::x87::{control_word, set_control_word};

    // GOG 00ea08c0. With a signalling transform the first axis's y
    // component and the extents read it only through FMUL dword.
    let q = 0x7fc0_0000;
    let s = 0x7f80_0123;
    let loaded = 0x7fc0_0123;
    let mut mixed = [loaded; 15];
    mixed[4] = q;
    mixed[12..].fill(q);
    let mut cases = vec![
        ([q; 15], [s; 13], mixed),
        ([s; 15], [q; 13], [loaded; 15]),
        ([0xffff_ffff; 15], [0x7fff_ffff; 13], [0x7fff_ffff; 15]),
        ([0x7fff_ffff; 15], [0xffff_ffff; 13], [0x7fff_ffff; 15]),
    ];
    // Signal one coordinate at a time in the model's centre and axes or
    // the transform's rotation. Only an FLD before FMUL quiets s in time
    // for its larger payload to win. Outputs are centre, axes and extents.
    let x = loaded;
    #[rustfmt::skip]
    let lanes = [
        (true, 0, [x,q,x, x,x,x, q,q,x, q,q,x, q,q,q]),
        (true, 1, [x,x,q, x,x,x, x,x,q, q,q,q, q,q,q]),
        (true, 2, [x,x,x, q,x,q, q,x,q, x,x,x, q,q,q]),
        (false, 0, [q,x,q, q,q,q, x,x,q, x,x,q, q,q,q]),
        (false, 1, [q,q,x, q,q,q, q,q,x, x,x,x, q,q,q]),
        (false, 2, [q,q,q, x,q,x, x,q,x, q,q,q, q,q,q]),
    ];
    for (in_model, lane, expected) in lanes {
        let mut model = [q; 15];
        let mut transform = [q; 13];
        let triples = if in_model {
            &mut model[..12]
        } else {
            &mut transform[..9]
        };
        for triple in triples.chunks_exact_mut(3) {
            triple[lane] = s;
        }
        cases.push((model, transform, expected));
    }
    for (model_words, transform_words, expected) in cases {
        for word in [MAIN_THREAD, OTHER_THREADS] {
            let mut e = Engine::new_untyped_for_test();
            let out = e.mem.alloc(0x40);
            let model = e.mem.alloc(0x40);
            let transform = e.mem.alloc(0x34);
            for (i, bits) in model_words.into_iter().enumerate() {
                e.mem.set_u32(model + 4 + 4 * i as u32, bits);
            }
            for (i, bits) in transform_words.into_iter().enumerate() {
                e.mem.set_u32(transform + 4 * i as u32, bits);
            }
            let saved = control_word();
            set_control_word(word);
            box_bv::update_world_data(&mut e, Ptr::new(out), Ptr::new(model), Ptr::new(transform));
            set_control_word(saved);
            let actual = std::array::from_fn(|i| e.mem.u32(out + 4 + 4 * i as u32));
            assert_eq!(
                actual, expected,
                "{word:#06x} {model_words:08x?} {transform_words:08x?}"
            );
        }
    }
}

#[test]
fn box_bv_lifecycle_stream_normal_and_viewer_strings() {
    // 00ea07a0: equal & 00e9e840: not_equal
    let setup_eq = |e: &mut Engine, case: &engine_core::typed::diff::Case| {
        setup_bv(e);
        let a = alloc_box_bv(e, [1.0, 2.0, 3.0], ID_AXES, [1.0, 2.0, 3.0]);
        let b = object(e, 0x40);
        for i in 1..16u32 {
            let w = e.mem.u32(a + 4 * i);
            e.mem.set_u32(b + 4 * i, w);
        }
        match case.word(0) {
            0 => set_answers(e, b, 1, [0; 4]),
            1 => set_answers(e, b, 2, [0; 4]),
            2 => {
                set_answers(e, b, 1, [0; 4]);
                e.mem.set_u32(b + 0x34, 9.0f32.to_bits());
            }
            _ => {
                set_answers(e, b, 1, [0; 4]);
                e.mem.set_u32(b + 0x04, 9.0f32.to_bits());
            }
        }
        vec![a, b]
    };
    Diff::new(entry!(
        0x00ea_07a0,
        box_bv::equal(Ptr<NiBoxBV>, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(setup_eq)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_e840,
        box_bv::not_equal(Ptr<NiBoxBV>, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(setup_eq)
    .run()
    .assert_same();

    // 00ea0820: construct, 00ea08a0: copy, 00ea74f0: create, 00ea7d10: clone, 00eac1d0: dtor
    Diff::new(entry!(
        0x00ea_0820,
        box_bv::construct(Ptr<NiBoxBV>, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr<NiBoxBV>
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            e.mem.alloc(0x40),
            alloc_pt(e, [1.0, 2.0, 3.0]),
            alloc_pt(e, [0.5, -0.5, 1.5]),
            alloc_pt(e, ROT_AXES[0]),
            alloc_pt(e, ROT_AXES[1]),
            alloc_pt(e, ROT_AXES[2]),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_08a0,
        box_bv::copy(Ptr<NiBoxBV>, Ptr<NiBoxBV>)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            e.mem.alloc(0x40),
            alloc_box_bv(e, [1.0, 2.0, 3.0], ROT_AXES, [1.0, 2.0, 3.0]),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00ea_74f0, box_bv::create() -> Ptr<NiBoxBV>))
        .bv()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_bv(e);
            e.mem.set_u32(OOM_FLAG, case.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ea_7d10,
        box_bv::clone(Ptr<NiBoxBV>) -> Ptr<NiBoxBV>
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        e.mem.set_u32(OOM_FLAG, case.word(0));
        vec![alloc_box_bv(e, [1.0, 2.0, 3.0], ROT_AXES, [1.0, 2.0, 3.0])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_c1d0,
        box_bv::scalar_deleting_destructor(Ptr<NiBoxBV>, u32) -> Ptr<NiBoxBV>
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        vec![
            alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]),
            case.word(0),
        ]
    })
    .run()
    .assert_same();

    // 00ea07e0: load_binary, 00ea0800: save_binary, 00ea7490: load_from_stream, 00eab7b0: viewer
    Diff::new(entry!(0x00ea_07e0, box_bv::load_binary(Ptr<NiBoxBV>, Ptr)))
        .bv()
        .setup(|e, _| {
            setup_bv(e);
            let mut bytes = Vec::new();
            for i in 0..15u32 {
                bytes.extend_from_slice(&(i as f32).to_bits().to_le_bytes());
            }
            vec![
                alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]),
                alloc_stream(e, 0x0a00_0106, &bytes),
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ea_0800, box_bv::save_binary(Ptr<NiBoxBV>, Ptr)))
        .bv()
        .setup(|e, _| {
            setup_bv(e);
            vec![
                alloc_box_bv(e, [1.0, 2.0, 3.0], ROT_AXES, [1.0, 2.0, 3.0]),
                alloc_stream(e, 0x0a00_0106, &[]),
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ea_7490, box_bv::load_from_stream(Ptr) -> Ptr<NiBoxBV>))
        .bv()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_bv(e);
            e.mem.set_u32(OOM_FLAG, case.word(0));
            let mut bytes = Vec::new();
            for i in 0..15u32 {
                bytes.extend_from_slice(&(i as f32 + 0.5).to_bits().to_le_bytes());
            }
            vec![alloc_stream(e, 0x0a00_0106, &bytes)]
        })
        .expect_stops(|case| case.word(0) != 0)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ea_b7b0,
        box_bv::add_viewer_strings(Ptr<NiBoxBV>, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let name = e.mem.alloc(16);
        write_cstr(e, name, b"box");
        let arr = alloc_viewer_strings(e, case.word(0) as u16, case.word(0) as u16, 4);
        vec![
            alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]),
            name,
            arr,
        ]
    })
    .run()
    .assert_same();

    // 00ea08c0: update_world_data (with ROUNDING_BY_THREAD)
    Diff::new(entry!(
        0x00ea_08c0,
        box_bv::update_world_data(Ptr<NiBoxBV>, Ptr<NiBoxBV>, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let dst = e.mem.alloc(0x40);
        let model = alloc_box_bv(e, [0.3, -0.7, 1.1], ROT_AXES, [1.3, 0.7, 2.1]);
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

    // 00ea3a60: get_normal (single axis, multi axis, zero vel, orthogonal vel)
    let gn_cases: &[([i32; 3], [f32; 3])] = &[
        ([1, 0, 0], [0.0, 0.0, 0.0]),
        ([-1, 1, 0], [0.0, 0.0, 0.0]),
        ([1, -1, 1], [1.0, 0.0, 0.0]),
        ([0, 0, 0], [0.5, -0.5, 0.25]),
    ];
    Diff::new(entry!(
        0x00ea_3a60,
        box_bv::get_normal(Ptr<NiBoxBV>, Ptr, i32, i32, i32, f32, f32, f32) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let (s, v) = gn_cases[case.word(0) as usize];
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ROT_AXES, [1.0, 1.0, 1.0]);
        vec![
            bx,
            e.mem.alloc(12),
            s[0] as u32,
            s[1] as u32,
            s[2] as u32,
            v[0].to_bits(),
            v[1].to_bits(),
            v[2].to_bits(),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
}

#[test]
fn box_bv_sphere_capsule_and_clamp() {
    // 00ea7530: box_sphere_test_intersect & 00ea3950: box_sphere_find_intersect
    let bs_cases: &[([f32; 3], [f32; 3], [f32; 3])] = &[
        ([0.2, -0.3, 0.1], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Center inside box
        ([1.4, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),  // Still overlapping outside center
        ([3.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),  // Still separated
        ([3.0, 0.0, 0.0], [1.0, 0.0, 0.0], [-2.0, 0.0, 0.0]), // Moving hit
        ([5.0, 0.0, 0.0], [0.0, 0.0, 0.0], [-0.5, 0.0, 0.0]), // Moving miss
    ];
    Diff::new(entry!(
        0x00ea_7530,
        box_bv::box_sphere_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_bv(e);
        let (sp_pos, bv, sv) = bs_cases[case.word(0) as usize];
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let sp = alloc_sphere_bv(e, sp_pos, 0.5);
        vec![1.0f32.to_bits(), bx, alloc_pt(e, bv), sp, alloc_pt(e, sv)]
    })
    .both_threads()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_3950,
        box_bv::box_sphere_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 2, 3, 4]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let (sp_pos, bv, sv) = bs_cases[case.word(0) as usize];
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let sp = alloc_sphere_bv(e, sp_pos, 0.5);
        vec![
            1.0f32.to_bits(),
            bx,
            alloc_pt(e, bv),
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

    // 00ea2030: box_capsule_test_intersect & 00ea3c50: box_capsule_find_intersect
    Diff::new(entry!(
        0x00ea_2030,
        box_bv::box_capsule_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_bv(e);
        let (cpos, bv, cv) = bs_cases[case.word(0) as usize];
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let cap = alloc_capsule_bv(e, cpos, [0.0, 1.0, 0.0], 0.5, 0.5);
        vec![1.0f32.to_bits(), bx, alloc_pt(e, bv), cap, alloc_pt(e, cv)]
    })
    .both_threads()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_3c50,
        box_bv::box_capsule_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 2, 3, 4]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let (cpos, bv, cv) = bs_cases[case.word(0) as usize];
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let cap = alloc_capsule_bv(e, cpos, [0.0, 1.0, 0.0], 0.5, 0.5);
        vec![
            1.0f32.to_bits(),
            bx,
            alloc_pt(e, bv),
            cap,
            alloc_pt(e, cv),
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

    // 00ea7730: clamp_contact_point (inside both, outside A, outside B, outside both + neg clamp)
    let clamp_pts: &[[f32; 3]] = &[[0.0, 0.0, 0.0], [3.0, -3.0, 0.5], [-3.0, 3.0, -3.0]];
    Diff::new(entry!(
        0x00ea_7730,
        box_bv::clamp_contact_point(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let a = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let b = alloc_box_bv(e, [0.5, 0.0, 0.0], ROT_AXES, [1.0, 1.0, 1.0]);
        let ct = e.mem.alloc(4);
        e.mem.set_u32(ct, 0.25f32.to_bits());
        vec![
            1.0f32.to_bits(),
            a,
            alloc_pt(e, [0.2, -0.1, 0.3]),
            b,
            alloc_pt(e, [-0.1, 0.2, -0.2]),
            ct,
            alloc_pt(e, clamp_pts[case.word(0) as usize]),
        ]
    })
    .both_threads()
    .run()
    .assert_same();
}

#[test]
fn box_bv_box_box_test_and_find() {
    // 00ea0ad0: box_box_test_intersect & 00ea7d40: box_box_find_intersect
    // Covers overlap, face-of-A (pos/neg), face-of-B (pos/neg), rotated edge-edge, moving miss.
    type BoxBoxCase = ([f32; 3], [[f32; 3]; 3], [f32; 3], [f32; 3]);
    let bb_cases: &[BoxBoxCase] = &[
        ([0.5, 0.1, -0.2], ID_AXES, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), // Overlap
        ([3.0, 0.0, 0.0], ID_AXES, [0.0, 0.0, 0.0], [-2.0, 0.0, 0.0]), // Face A0 +
        ([-3.0, 0.0, 0.0], ID_AXES, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]), // Face A0 -
        ([0.0, 3.0, 0.0], ID_AXES, [0.0, 1.0, 0.0], [0.0, -2.0, 0.0]), // Face A1 +
        ([0.0, 0.0, -3.0], ID_AXES, [0.0, 0.0, 0.0], [0.0, 0.0, 2.0]), // Face A2 -
        ([3.0, 0.2, 0.1], ROT_AXES, [0.0, 0.0, 0.0], [-2.5, 0.0, 0.0]), // Rotated hit
        (
            [2.2, 2.2, 0.0],
            ROT_AXES,
            [0.0, 0.0, 0.0],
            [-1.5, -1.5, 0.0],
        ), // Edge-edge hit
        ([4.0, 4.0, 4.0], ROT_AXES, [0.0, 0.0, 0.0], [-0.5, 0.0, 0.0]), // Separated
        ([3.0, 2.0, 0.0], ID_AXES, [0.0, 0.0, 0.0], [-4.0, 0.0, 0.0]), // Pass-by miss (V x T)
    ];
    Diff::new(entry!(
        0x00ea_0ad0,
        box_bv::box_box_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, case| {
        setup_bv(e);
        let (pos_b, axes_b, va, vb) = bb_cases[case.word(0) as usize];
        let a = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let b = alloc_box_bv(e, pos_b, axes_b, [1.0, 1.0, 1.0]);
        vec![1.0f32.to_bits(), a, alloc_pt(e, va), b, alloc_pt(e, vb)]
    })
    .both_threads()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_7d40,
        box_bv::box_box_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr
        ) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let (pos_b, axes_b, va, vb) = bb_cases[case.word(0) as usize];
        let a = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        let b = alloc_box_bv(e, pos_b, axes_b, [1.0, 1.0, 1.0]);
        vec![
            1.0f32.to_bits(),
            a,
            alloc_pt(e, va),
            b,
            alloc_pt(e, vb),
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
        0x00ea_7d40,
        box_bv::box_box_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr
        ) -> bool
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let a = alloc_box_bv(e, [0.1, -0.2, 0.3], ID_AXES, [1.1, 0.9, 1.3]);
        let b = alloc_box_bv(e, [2.7, 1.9, -0.4], ROT_AXES, [0.9, 1.2, 0.8]);
        vec![
            0.83f32.to_bits(),
            a,
            alloc_pt(e, [0.3, 0.1, -0.2]),
            b,
            alloc_pt(e, [-2.3, -1.7, 0.5]),
            e.mem.alloc(4),
            e.mem.alloc(12),
            1,
            e.mem.alloc(12),
            e.mem.alloc(12),
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}

#[test]
fn box_bv_box_tri_test_and_find() {
    // 00ea2190: box_tri_test_intersect & 00ea3d60: box_tri_find_intersect
    // Covers overlap (case 0), triangle normal (case 1, +/-), box faces (cases 2..4, v0/v1/v2),
    // edge-edge axes (cases 5..13, E0/E1/E2), and separated misses.
    type BoxTriCase = ([f32; 3], [f32; 3], [f32; 3], [f32; 3], [f32; 3]);
    let bt_cases: &[BoxTriCase] = &[
        // 0: Overlap at t=0
        (
            [-0.5, -0.5, 0.0],
            [1.0, -0.5, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ),
        // 1: Triangle normal (+), approaching from +Z
        (
            [-2.0, -2.0, 2.5],
            [3.0, -2.0, 2.5],
            [0.0, 3.0, 2.5],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, -3.0],
        ),
        // 2: Triangle normal (-), approaching from -Z
        (
            [-2.0, -2.0, -2.5],
            [3.0, -2.0, -2.5],
            [0.0, 3.0, -2.5],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 3.0],
        ),
        // 3: Box face +X, v0 hits first (subcase 0)
        (
            [2.5, 0.0, 0.0],
            [4.0, 1.0, 0.0],
            [4.0, -1.0, 0.5],
            [0.0, 0.0, 0.0],
            [-3.0, 0.0, 0.0],
        ),
        // 4: Box face +X, v1 hits first (subcase 1)
        (
            [4.0, 1.0, 0.0],
            [2.5, 0.0, 0.0],
            [4.0, -1.0, 0.5],
            [0.0, 0.0, 0.0],
            [-3.0, 0.0, 0.0],
        ),
        // 5: Box face +X, v2 hits first (subcase 2)
        (
            [4.0, 1.0, 0.0],
            [4.0, -1.0, 0.5],
            [2.5, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [-3.0, 0.0, 0.0],
        ),
        // 6: Box face -Y, v2 hits first
        (
            [0.0, -4.0, 0.0],
            [1.0, -4.0, 0.5],
            [0.0, -2.5, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 3.0, 0.0],
        ),
        // 7: Edge-edge (E0 hits box edge)
        (
            [2.2, 0.5, -1.0],
            [0.5, 2.2, 1.0],
            [3.0, 3.0, 0.0],
            [0.0, 0.0, 0.0],
            [-2.0, -2.0, 0.0],
        ),
        // 8: Edge-edge (E1 hits box edge)
        (
            [2.2, 0.5, -1.0],
            [3.0, 3.0, 0.0],
            [0.5, 2.2, 1.0],
            [0.0, 0.0, 0.0],
            [-2.0, -2.0, 0.0],
        ),
        // 9: Edge-edge (E2 = v2 - v1 hits box edge)
        (
            [3.0, 3.0, 0.0],
            [2.2, 0.5, -1.0],
            [0.5, 2.2, 1.0],
            [0.0, 0.0, 0.0],
            [-2.0, -2.0, 0.0],
        ),
        // 10: Edge-edge on Y/Z axes (E2 hits box edge)
        (
            [0.0, 3.0, 3.0],
            [-1.0, 2.2, 0.5],
            [1.0, 0.5, 2.2],
            [0.0, 0.0, 0.0],
            [0.0, -2.0, -2.0],
        ),
        // 11: Separated (no collision)
        (
            [5.0, 5.0, 5.0],
            [6.0, 5.0, 5.0],
            [5.0, 6.0, 5.0],
            [0.0, 0.0, 0.0],
            [-0.5, 0.0, 0.0],
        ),
        // 12: Edge-edge E0 on positive side (r < d, k >= 0 -> side = +1, subcase 0)
        (
            [0.5, 2.2, 1.0],
            [2.2, 0.5, -1.0],
            [3.0, 3.0, 0.0],
            [0.0, 0.0, 0.0],
            [-2.0, -2.0, 0.0],
        ),
        // 13: Edge-edge E1 on positive side (r < d, k >= 0 -> side = +1, subcase 0)
        (
            [0.5, 2.2, 1.0],
            [3.0, 3.0, 0.0],
            [2.2, 0.5, -1.0],
            [0.0, 0.0, 0.0],
            [-2.0, -2.0, 0.0],
        ),
        // 14: Edge-edge E2 on positive side (r < d, k >= 0 -> side = +1, subcase 0)
        (
            [3.0, 3.0, 0.0],
            [0.5, 2.2, 1.0],
            [2.2, 0.5, -1.0],
            [0.0, 0.0, 0.0],
            [-2.0, -2.0, 0.0],
        ),
        // 15: Edge-edge E0 on positive side with k < 0 (r < d, k < 0 -> side = +1, subcase 1)
        (
            [0.5, 2.2, 1.0],
            [2.2, 0.5, -1.0],
            [1.2, 1.2, 0.0],
            [0.0, 0.0, 0.0],
            [-2.0, -2.0, 0.0],
        ),
    ];
    Diff::new(entry!(
        0x00ea_2190,
        box_bv::box_tri_test_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .setup(|e, case| {
        setup_bv(e);
        let (v0, v1, v2, bv, tv) = bt_cases[case.word(0) as usize];
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        vec![
            1.0f32.to_bits(),
            bx,
            alloc_pt(e, bv),
            alloc_pt(e, v0),
            alloc_pt(e, v1),
            alloc_pt(e, v2),
            alloc_pt(e, tv),
        ]
    })
    .both_threads()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_3d60,
        box_tri_find::box_tri_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr
        ) -> bool
    ))
    .bv()
    .local_at(0x0041_6870, 0, 0)
    .local_at(0x0043_9e90, 0, 12)
    .local_at(0x0043_9e90, 1, 0)
    .local_at(0x0043_9e90, 2, 12)
    .local_at(0x004a_3760, 0, 0)
    .local_at(0x004a_3760, 2, 12)
    .local_at(0x004b_3800, 0, 12)
    .local_at(0x004b_3800, 1, 0)
    .local_at(0x004b_3800, 2, 12)
    .local_at(0x0063_c8a0, 0, 12)
    .local_at(0x0063_c8a0, 1, 12)
    .local_at(0x004b_6190, 0, 12)
    .local_at(0x004b_6190, 1, 12)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
        Input::Flag,
    ])
    .setup(|e, case| {
        setup_bv(e);
        let (v0, v1, v2, bv, tv) = bt_cases[case.word(0) as usize];
        let bx = alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]);
        vec![
            1.0f32.to_bits(),
            bx,
            alloc_pt(e, bv),
            alloc_pt(e, v0),
            alloc_pt(e, v1),
            alloc_pt(e, v2),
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
        0x00ea_3d60,
        box_tri_find::box_tri_find_intersect(
            f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr
        ) -> bool
    ))
    .bv()
    .local_at(0x0041_6870, 0, 0)
    .local_at(0x0043_9e90, 0, 12)
    .local_at(0x0043_9e90, 1, 0)
    .local_at(0x0043_9e90, 2, 12)
    .local_at(0x004a_3760, 0, 0)
    .local_at(0x004a_3760, 2, 12)
    .local_at(0x004b_3800, 0, 12)
    .local_at(0x004b_3800, 1, 0)
    .local_at(0x004b_3800, 2, 12)
    .local_at(0x0063_c8a0, 0, 12)
    .local_at(0x0063_c8a0, 1, 12)
    .local_at(0x004b_6190, 0, 12)
    .local_at(0x004b_6190, 1, 12)
    .setup(|e, _| {
        setup_bv(e);
        let bx = alloc_box_bv(e, [0.1, -0.2, 0.3], ROT_AXES, [1.1, 0.9, 1.3]);
        vec![
            0.91f32.to_bits(),
            bx,
            alloc_pt(e, [0.2, -0.1, 0.1]),
            alloc_pt(e, [3.1, 2.9, 0.2]),
            alloc_pt(e, [2.3, 0.6, -0.9]),
            alloc_pt(e, [0.6, 2.3, 1.1]),
            alloc_pt(e, [-2.1, -1.9, -0.2]),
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
