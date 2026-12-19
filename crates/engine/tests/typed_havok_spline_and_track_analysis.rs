//! Differential fixtures for Havok spline and track analysis.
use engine as _;
mod hkawaveletcompressedanimationclass_box_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkawaveletcompressedanimationclass_box_query;
    #[test]
    fn hka_animation_sample_partial_tracks() {
        Diff::new(entry!(
            0x00df_b610,
            hkawaveletcompressedanimationclass_box_query::hka_animation_sample_partial_tracks(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(vt + 12, 0x0900_000c);
            let sink = e.mem.alloc(4);
            e.mem.set_u32(sink, vt);
            e.mem.set_u32(0x0126_8360, sink);
            e.register_double(0x00cb_1600, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cc_01c0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cc_00e0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0900_000c, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x8000u32, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0])
        .run()
        .assert_same();
    }

    #[test]
    fn hka_animation_get_data_chunks() {
        Diff::new(entry!(
            0x00df_b670,
            hkawaveletcompressedanimationclass_box_query::hka_animation_get_data_chunks(
                Ptr, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(vt + 12, 0x0900_000c);
            let sink = e.mem.alloc(4);
            e.mem.set_u32(sink, vt);
            e.mem.set_u32(0x0126_8360, sink);
            e.register_double(0x00cb_1600, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cc_01c0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cc_00e0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0900_000c, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![0x8000u32, 1u32, 2u32, 3u32, 4u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0])
        .run()
        .assert_same();
    }
}
mod hkatrackanalysis_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkatrackanalysis_dispatch;
    use engine_typed::havok::HAVOK;
    const IDENTITY_ROTATION: u32 = 0x010c_71b0;

    const ONE_F32: u32 = 0x0101_2068;

    const TWO_F32: u32 = 0x010e_c620;

    const X87_SQRT: u32 = 0x00ec_6040;

    fn filled_transforms(e: &mut Engine, tracks: u32) -> u32 {
        let out = e.mem.alloc(tracks * 0x30);
        for i in 0..tracks * 12 {
            e.mem.set_u32(out + 4 * i, 0xdddd_dddd);
        }
        out
    }

    fn recompose_analysis(
        e: &mut Engine,
        masks: &[u16],
        float_masks: &[u16],
        streams: [&[f32]; 4],
    ) -> u32 {
        let track_count = masks.len() as u32;
        let masks = word_array(e, masks);
        let float_masks_at = word_array(e, float_masks);
        let analysis = e.mem.alloc(0x20);
        e.mem.set_u32(analysis, track_count);
        e.mem.set_u32(analysis + 8, masks);
        e.mem.set_u32(analysis + 0xc, float_masks_at);
        e.mem.set_u32(analysis + 4, float_masks.len() as u32);

        for (at, values) in [
            (0x10, streams[0]),
            (0x14, streams[1]),
            (0x18, streams[2]),
            (0x1c, streams[3]),
        ] {
            let stream = float_array(e, values);
            e.mem.set_u32(analysis + at, stream);
        }
        analysis
    }

    fn float_array(e: &mut Engine, values: &[f32]) -> u32 {
        let at = e.mem.alloc(values.len() as u32 * 4 + 4);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *value);
        }
        at
    }

    fn word_array(e: &mut Engine, values: &[u16]) -> u32 {
        let at = e.mem.alloc(values.len() as u32 * 2 + 2);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_u16(at + 2 * i as u32, *value);
        }
        at
    }

    #[test]
    fn track_analysis_recompose() {
        Diff::new(entry!(
            0x00e4_f640,
            hkatrackanalysis_dispatch::track_analysis_recompose(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(TWO_F32, 2.0);
            e.mem.set_f32(ONE_F32, 1.0);
            for (lane, value) in [0.0f32, 0.0, 0.0, 1.0].into_iter().enumerate() {
                e.mem.set_f32(IDENTITY_ROTATION + 4 * lane as u32, value);
            }
            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });

            let analysis = recompose_analysis(
                e,
                &[0xb002, 0x01a8],
                &[0, 1, 0],
                [
                    &[0.5, 0.5, 2.0, 4.0, 6.0],
                    &[11.0],
                    &[0.5, 3.0, 5.0, 8.0, 9.0],
                    &[21.0 + case.word(0) as f32, 22.0],
                ],
            );
            let transforms = filled_transforms(e, 2);
            let floats = e.mem.alloc(12);
            args![analysis, transforms, floats].to_vec()
        })
        .goes_by_address(&[0x00ec_6040])
        .run()
        .assert_same();
    }
}
mod hkatwojointsiksolver_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkatwojointsiksolver_dispatch;
    type Vec4 = [f32; 4];

    const HALF_F64: u32 = 0x0101_1588;

    const IDENTITY_ROTATION: u32 = 0x010c_71b0;

    const LOWER_BOUND: u32 = 0x010c_b650;

    const OPPOSITE_DIRECTIONS: u32 = 0x00cb_2700;

    const UPPER_BOUND: u32 = 0x0109_deb0;

    const X87_SQRT: u32 = 0x00ec_6040;

    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        store_vec(e, at, lanes);
        at
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn opposite_directions_are_left_to_the_other_function() {
        Diff::new(entry!(
            0x00cd_b910,
            hkatwojointsiksolver_dispatch::opposite_directions_are_left_to_the_other_function(
                Ptr, f32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(HALF_F64, 0.5);
            e.mem.set_f64(LOWER_BOUND, -0.999999);
            e.mem.set_f64(UPPER_BOUND, 0.999999);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            for (lane, value) in [0.0f32, 0.0, 0.0, 1.0].into_iter().enumerate() {
                e.mem.set_f32(IDENTITY_ROTATION + 4 * lane as u32, value);
            }

            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            e.register_double(OPPOSITE_DIRECTIONS, |_, _| Ret::default());

            let a = vector(e, [1.0, 0.0, 0.0, 0.0]);
            let b = vector(e, [-1.0, 0.0, 0.0, 0.0]);
            let out = vector(e, [9.0; 4]);
            args![out, 0.5f32 + 0.25 * case.word(0) as f32, a, b].to_vec()
        })
        .goes_by_address(&[0x00cb_2700])
        .run()
        .assert_same();
    }
}
mod hkatwojointsiksolver_joint_chain {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkatwojointsiksolver_joint_chain;
    const ACCESS_BONE_MODEL_SPACE: u32 = 0x00cd_ad80;

    const ACOS: u32 = 0x00c7_4a70;

    const CALCULATE_BONE_MODEL_SPACE: u32 = 0x00cd_a180;

    const COPY_TRANSFORM: u32 = 0x00c6_cd30;

    const HALF_F64: u32 = 0x0101_1588;

    const IDENTITY_ROTATION: u32 = 0x010c_71b0;

    const LOWER_BOUND: u32 = 0x010c_b650;

    const MASK_XYZ: u32 = 0x010c_4c10;

    const MINUS_HALF_LANES: u32 = 0x010c_71e0;

    const MINUS_TWO_F64: u32 = 0x0106_d4c8;

    const ONE_F32: u32 = 0x0101_2068;

    const ONE_LANES: u32 = 0x010c_7170;

    const OPPOSITE_DIRECTIONS: u32 = 0x00cb_2700;

    const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const SCALE_QUATERNION: u32 = 0x0056_11c0;

    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    const SET_SLERP: u32 = 0x00cb_2850;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f7a0;

    const SIGN_BITS: u32 = 0x010c_44d0;

    const SIGN_BITS_XYZ: u32 = 0x010c_4c00;

    const UPPER_BOUND: u32 = 0x0109_deb0;

    const X87_SQRT: u32 = 0x00ec_6040;

    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }

    pub(crate) fn copy_vec(e: &mut Engine, from: u32, to: u32) {
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, word);
        }
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    fn hamilton(a: Vec4, b: Vec4) -> Vec4 {
        [
            a[3] * b[0] + b[3] * a[0] + (a[1] * b[2] - a[2] * b[1]),
            a[3] * b[1] + b[3] * a[1] + (a[2] * b[0] - a[0] * b[2]),
            a[3] * b[2] + b[3] * a[2] + (a[0] * b[1] - a[1] * b[0]),
            a[3] * b[3] - (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]),
        ]
    }

    #[test]
    fn hka_two_joints_ik_solver_solve() {
        Diff::new(entry!(0x00cd_bae0, hkatwojointsiksolver_joint_chain::hka_two_joints_ik_solver_solve(u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(HALF_F64, 0.5);
                e.mem.set_f64(LOWER_BOUND, -0.999999);
                e.mem.set_f64(UPPER_BOUND, 0.999999);
                e.mem.set_f32(ZERO_F32, 0.0);
                e.mem.set_f32(THREE_F32, 3.0);
                e.mem.set_f32(HALF_F32, 0.5);
                for (lane, value) in [0.0f32, 0.0, 0.0, 1.0].into_iter().enumerate() {
                    e.mem.set_f32(IDENTITY_ROTATION + 4 * lane as u32, value);
                }
                e.register_double(X87_SQRT, |_, a| {
                    let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                    Ret {
                        st0: value.sqrt(),
                        ..Ret::default()
                    }
                });
                e.register_double(OPPOSITE_DIRECTIONS, |_, _| Ret::default());
                const CHAIN: [Vec4; 6] = [
                    [0.0; 4],
                    [0.0; 4],
                    [1.0, 0.0, 0.0, 0.0],
                    [2.0, 0.0, 0.0, 0.0],
                    [3.0, 0.0, 0.0, 0.0],
                    [0.0, 5.0, 0.0, 0.0],
                ];
                let positions = CHAIN;
                store_vec(e, MINUS_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
                store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(ONE_F32, 1.0);
                e.mem.set_f64(MINUS_TWO_F64, -2.0);
                let skeleton = e.mem.alloc(0x20);
                let parents = e.mem.alloc(12);
                for (bone, parent) in [-1i16, 0, 1, 2, 3, 0].into_iter().enumerate() {
                    e.mem.set_i16(parents + 2 * bone as u32, parent);
                }
                e.mem.set_u32(skeleton + 0xc, parents);
                e.mem.set_u32(skeleton + 0x1c, 6);
                let local = e.mem.alloc(6 * 0x30);
                let models = e.mem.alloc(6 * 0x30);
                let flags = e.mem.alloc(6 * 4);
                for (bone, position) in positions.into_iter().enumerate() {
                    let at = models + 0x30 * bone as u32;
                    store_vec(e, at, position);
                    store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
                    store_vec(e, at + 0x20, [1.0; 4]);
                }
                let pose = e.mem.alloc(0x38);
                e.mem.set_u32(pose, skeleton);
                e.mem.set_u32(pose + 4, local);
                e.mem.set_u32(pose + 0x10, models);
                e.mem.set_u32(pose + 0x1c, flags);
                e.mem.set_u8(pose + 0x28, 1);
                e.mem.set_u8(pose + 0x29, 1);
                let setup = e.mem.alloc(0x90);
                for (offset, bone) in [(0, 1i16), (2, 2), (4, 3), (6, -1), (8, -1)] {
                    e.mem.set_i16(setup + offset, bone);
                }
                store_vec(e, setup + 0x10, [0.0, 0.0, 1.0, 0.0]);
                for (offset, value) in [
                    (0x20, -1.0f32),
                    (0x24, 1.0),
                    (0x28, 1.0),
                    (0x2c, 1.0),
                    (0x30, 0.25),
                ] {
                    e.mem.set_f32(setup + offset, value);
                }
                store_vec(e, setup + 0x40, [1.0, 1.0, 0.0, 0.0]);
                store_vec(e, setup + 0x50, [0.0, 0.0, 0.0, 1.0]);
                store_vec(e, setup + 0x70, [0.0, 0.0, 0.0, 1.0]);
                let stream = e.mem.alloc(0x10);
                let records = e.mem.alloc(0x100);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.set_global(PROFILE_SLOT, 7u32);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });

                for address in [CALCULATE_BONE_MODEL_SPACE, ACCESS_BONE_MODEL_SPACE] {
                    e.register_double(address, |e, a| Ret {
                        eax: e.mem.u32(a[0] + 0x10) + a[1] * 0x30,
                        ..Ret::default()
                    });
                }
                e.register_double(QUATERNION_SET_MUL, |e, a| {
                    let product = hamilton(load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], product);
                    Ret::default()
                });

                e.register_double(SET_TRANSFORMED_POS, |e, a| {
                    let moved = add4(load_vec(e, a[1]), load_vec(e, a[2]));
                    store_vec(e, a[0], moved);
                    Ret::default()
                });
                e.register_double(SCALE_QUATERNION, |_, _| Ret::default());
                e.register_double(ACOS, |_, a| Ret {
                    st0: f64::from(f32::from_bits(a[0]).acos()),
                    ..Ret::default()
                });
                e.register_double(SET_AXIS_ANGLE, |e, a| {
                    let half = f64::from(f32::from_bits(a[2])) / 2.0;
                    let axis = load_vec(e, a[1]);
                    let sine = half.sin() as f32;
                    let turn = [
                        axis[0] * sine,
                        axis[1] * sine,
                        axis[2] * sine,
                        half.cos() as f32,
                    ];
                    store_vec(e, a[0], turn);
                    Ret::default()
                });
                e.register_double(SET_SLERP, |e, a| {
                    copy_vec(e, a[2], a[0]);
                    Ret::default()
                });
                e.register_double(QUATERNION_PRODUCT, |e, a| {
                    store_vec(e, a[0], [0.0, 0.0, 0.6, 0.8]);
                    Ret::default()
                });
                e.register_double(COPY_TRANSFORM, |_, _| Ret::default());
                let result = e.mem.alloc(4);
                e.mem.set_u8(setup + 0x80, 1);
                e.mem.set_f32(setup + 0x24, -0.5+case.word(0) as f32);
                args![result, setup, pose].to_vec()
            })
            .goes_by_address(&[0x00c7_f7a0,0x0056_11c0,0x00cd_ad80,0x00c7_4a70,0x00cb_2450,0x00c6_6320,0x00cd_b910]).goes_by_address(&[0x00ec_6040])
            .run()
            .assert_same();
    }
}
mod hkatrackanalysis_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkatrackanalysis_link;
    use engine_typed::havok::HAVOK;
    fn dirty_stats(e: &mut Engine) -> u32 {
        let stats = e.mem.alloc(0x38);
        for at in (0..0x38).step_by(4) {
            e.mem.set_u32(stats + at, 0xaaaa_aaaa);
        }
        stats
    }

    fn word_array(e: &mut Engine, values: &[u16]) -> u32 {
        let at = e.mem.alloc(values.len() as u32 * 2 + 2);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_u16(at + 2 * i as u32, *value);
        }
        at
    }

    #[test]
    fn calc_dynamic_stats_qs_transform() {
        Diff::new(entry!(
            0x00e4_e570,
            hkatrackanalysis_link::calc_dynamic_stats_qs_transform(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let words = word_array(e, &[0x01c2, 0x3e28, 0, 0xffff]);
            let stats = dirty_stats(e);
            args![words, 4u32 - case.word(0), stats].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn transform_statistics_derive_the_static_dofs() {
        Diff::new(entry!(
            0x00e4_ead0,
            hkatrackanalysis_link::transform_statistics_derive_the_static_dofs(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let words = word_array(e, &[0x01c2, 0x3e28, 0]);
            let stats = dirty_stats(e);
            args![words, 3u32 - case.word(0), stats].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn statistics_with_float_tracks() {
        Diff::new(entry!(
            0x00e4_ebb0,
            hkatrackanalysis_link::statistics_with_float_tracks(u32, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let words = word_array(e, &[0x01c2, 0x3e28, 0]);
            let float_words = word_array(e, &[0, 1, 0]);
            let stats = dirty_stats(e);
            args![words, float_words, 3u32 - case.word(0), 3u32, stats].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkawaveletcompressedanimationclass_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkawaveletcompressedanimationclass_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn install_allocator(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, ALLOCATOR_FREE_OBJECT);
        e.mem.set_u32(vtable + 0x10, ALLOCATOR_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        record(e, log, MEMORY_ROUTER, router);
        record(e, log, ALLOCATOR_FREE, 0);
        record(e, log, ALLOCATOR_FREE_OBJECT, 0);
        allocator
    }

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn track(e: &mut Engine, count: u32, capacity_word: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, count);
        e.mem.set_u32(this + 0xc, capacity_word);
        (this, data)
    }

    const ALLOCATOR_FREE: u32 = 0x0900_0110;

    const ALLOCATOR_FREE_OBJECT: u32 = 0x0900_0108;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn animation(e: &mut Engine, tracks: u32, capacity_word: u32, reference: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x80);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x1c, data);
        e.mem.set_u32(this + 0x20, tracks);
        e.mem.set_u32(this + 0x24, capacity_word);
        e.mem.set_u32(this + 0x18, reference);
        (this, data)
    }

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    #[test]
    fn hka_annotation_track_destructor() {
        Diff::new(entry!(0x00df_b5a0, hkawaveletcompressedanimationclass_query::hka_annotation_track_destructor(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00cb_0c00]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let log = Rc::new(RefCell::new(Vec::new()));
        let _allocator = install_allocator(e, &log);
        record(e, &log, STRING_PTR_DESTRUCT, 0x77);
        let (this, _data) = track(e, 2-case.word(0), 5);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_animation_destructor() {
        Diff::new(entry!(
            0x00df_b720,
            hkawaveletcompressedanimationclass_query::hka_animation_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00df_b5a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let _allocator = install_allocator(e, &log);
            record(e, &log, STRING_PTR_DESTRUCT, 0);
            record(e, &log, REMOVE_REFERENCE, 0);
            let (this, data) = animation(e, 2, 3, 0x5555);

            e.mem.set_u32(data + 0xc, 0x8000_0000 + case.word(0));
            e.mem.set_u32(data + 0x1c, 0x8000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkasplinecompressedanimationctor_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkasplinecompressedanimationctor_sdk;
    use engine_typed::havok::HAVOK;
    const HALF_F32: u32 = 0x0101_6248;

    const THREE_F32: u32 = 0x0101_7718;

    const ZERO_F32: u32 = 0x0101_1d78;

    const HALF_F64: u32 = 0x0101_1588;

    const ONE_F32: u32 = 0x0101_2068;

    const TWO_POW_32_F32: u32 = 0x0109_9378;

    #[test]
    fn fills_the_ramp_between_start_and_end() {
        Diff::new(entry!(
            0x00e3_1650,
            hkasplinecompressedanimationctor_sdk::fills_the_ramp_between_start_and_end(
                i32, u32, f32, f32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(ONE_F32, 1.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.mem.set_f64(HALF_F64, 0.5);
            e.set_global(TWO_POW_32_F32, 4294967296.0f32);

            let data = e.mem.alloc(4 * 12);
            let array = e.mem.alloc(4);
            e.mem.set_u32(array, data);
            args![9i32, array, 1.0f32, 3.0f32 + case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkatrackanalysis_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkatrackanalysis_sdk;
    use engine_typed::havok::HAVOK;
    const LOGGER: u32 = 0x0126_8360;

    const STREAM_DROP: u32 = 0x00cc_00e0;

    const STREAM_FLOAT: u32 = 0x00cc_0320;

    const STREAM_INIT: u32 = 0x00cb_1600;

    const STREAM_TEXT: u32 = 0x00cc_01c0;

    const STREAM_UNSIGNED: u32 = 0x00cc_02d0;

    const LOG_CATEGORY_DOUBLE: u32 = 0x0900_0201;

    const LOG_FLUSH_DOUBLE: u32 = 0x0900_0203;

    const LOG_MESSAGE_DOUBLE: u32 = 0x0900_0202;

    fn float_array(e: &mut Engine, values: &[f32]) -> u32 {
        let at = e.mem.alloc(values.len() as u32 * 4 + 4);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *value);
        }
        at
    }

    #[allow(clippy::too_many_arguments)]
    fn pack_analysis(
        e: &mut Engine,
        samples: u32,
        tracks: u32,
        float_samples: u32,
        float_tracks: u32,
        frames: u32,
        second_count: u32,
        masks: u32,
    ) -> u32 {
        let analysis = e.mem.alloc(0x20);
        for (at, value) in [
            (0, samples),
            (4, tracks),
            (8, float_samples),
            (0xc, float_tracks),
            (0x10, frames),
            (0x14, second_count),
            (0x18, masks),
        ] {
            e.mem.set_u32(analysis + at, value);
        }
        analysis
    }

    fn word_array(e: &mut Engine, values: &[u16]) -> u32 {
        let at = e.mem.alloc(values.len() as u32 * 2 + 2);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_u16(at + 2 * i as u32, *value);
        }
        at
    }

    #[test]
    fn analysis_stats_display_report() {
        Diff::new(entry!(
            0x00e4_e660,
            hkatrackanalysis_sdk::analysis_stats_display_report(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let logger_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(logger_vtable + 0x1c, LOG_CATEGORY_DOUBLE);
            e.mem.set_u32(logger_vtable + 0xc, LOG_MESSAGE_DOUBLE);
            e.mem.set_u32(logger_vtable + 0x20, LOG_FLUSH_DOUBLE);
            for address in [LOG_CATEGORY_DOUBLE, LOG_MESSAGE_DOUBLE, LOG_FLUSH_DOUBLE] {
                e.register_double(address, |_, _| Ret::default());
            }
            let logger = e.mem.alloc(8);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER, logger);
            for address in [STREAM_INIT, STREAM_DROP] {
                e.register_double(address, |_, _| Ret::default());
            }
            for address in [STREAM_TEXT, STREAM_UNSIGNED, STREAM_FLOAT] {
                e.register_double(address, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
            }
            let stats = e.mem.alloc(0x38);
            for i in 0..13u32 {
                e.mem.set_u32(stats + 4 * i, 100 + i);
            }
            e.mem.set_f32(stats + 0x34, 2.5 + case.word(0) as f32);
            args![stats].to_vec()
        })
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_02d0, 0x00cc_00e0, 0x00cc_0320])
        .run()
        .assert_same();
    }

    #[test]
    fn dynamic_channels_become_padded_rows() {
        Diff::new(entry!(
            0x00e4_ecb0,
            hkatrackanalysis_sdk::dynamic_channels_become_padded_rows(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let samples = e.mem.alloc(48 * 4);
            for i in 0..48u32 {
                e.mem.set_f32(samples + 4 * i, 100.0 + i as f32);
            }
            e.mem.set_u32(samples + 24 * 4, 0x7f80_0001);
            let float_samples = float_array(e, &[7.0, 9.0]);

            let masks = word_array(e, &[0x5340, 0x00a8, 0]);
            let analysis = pack_analysis(e, samples, 2, float_samples, 1, 2, 3, masks);
            let out = e.mem.alloc(7 * 3 * 4 + 4);
            for i in 0..22u32 {
                e.mem.set_u32(out + 4 * i, 0xdddd_dddd + case.word(0));
            }
            args![analysis, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkasplinecompressedanimation_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spline_and_track_analysis::hkasplinecompressedanimation_vector;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ALIGNMENTS: u32 = 0x010e_b3b8;

    const BYTES_PER_COMPONENT: u32 = 0x010e_b4d4;

    const COMPONENT_COUNTS: u32 = 0x010e_b73c;

    const DEGREE_FUNCTIONS: u32 = 0x011b_e4d0;

    const ELEMENT_SIZES: u32 = 0x010e_b3d0;

    const IDENTITY_SCALE: u32 = 0x0126_8720;

    const IDENTITY_TRANSFORM: u32 = 0x0126_8700;

    fn put_bytes(e: &mut Engine, at: u32, bytes: &[u8]) {
        for (i, byte) in bytes.iter().enumerate() {
            e.mem.set_u8(at + i as u32, *byte);
        }
    }

    fn put_words(e: &mut Engine, at: u32, words: &[u32]) {
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *word);
        }
    }

    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const DECODERS: u32 = 0x011b_e4b8;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 0x10) + 0xf) & !0xf
    }

    const DEGREE_DOUBLE: u32 = 0x0900_0002;

    #[test]
    fn reads_an_animated_curve_a_static_element_or_the_identity() {
        Diff::new(entry!(0x00e3_3960, hkasplinecompressedanimation_vector::reads_an_animated_curve_a_static_element_or_the_identity(u32, u32, f32, f32, u8, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
                put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
                put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
                put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
                put_words(
                    e,
                    DEGREE_FUNCTIONS,
                    &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
                );
                store_vec(e, IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
                store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);

                put_words(e, DEGREE_FUNCTIONS + 4, &[DEGREE_DOUBLE]);
                e.register_double(0x0900_0001, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });
                e.register_double(0x0900_0003, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    e.mem.set_u32(a[1] + 4, 0xabcd);
                    Ret::default()
                });
                put_words(e, DECODERS, &[0x0900_0001, 0, 0x0900_0003]);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&seen);
                e.register_double(DEGREE_DOUBLE, move |e, a| {
                    let knots = (e.mem.f32(a[2]), e.mem.f32(a[2] + 4));
                    let points = (e.mem.u32(a[3]), e.mem.u32(a[3] + 16));
                    sink.borrow_mut().push((a.to_vec(), knots, points));
                    Ret::default()
                });
                let stream = aligned(e, 0x40);
                put_bytes(e, stream, &[1, 0, 1, 0, 0, 5, 5]);
                let cursor = e.mem.alloc(4);
                let out = aligned(e, 0x10);
                e.mem.set_u32(cursor, stream);
                args![cursor, 7u32, 0.5f32, 0.75f32-0.25*case.word(0) as f32, 0x10u32, 0u32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
