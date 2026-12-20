//! Differential fixtures for Havok constraint tools.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
mod hkpcontinuousgsk_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpcontinuousgsk_callback;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_1588;

    const LOWER_FRACTION: u32 = 0x0101_ffa0;

    const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;

    const QUARTER: u32 = 0x0102_90b0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TWO: u32 = 0x0101_1590;

    const UPPER_FRACTION: u32 = 0x0106_b9e8;

    const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    const VELOCITY_DIVISOR: u32 = 0x0102_90f0;

    fn motion(e: &mut Engine, start: [f32; 4], end: [f32; 4]) -> u32 {
        let record = e.mem.alloc(0x60);
        put(e, record + 0x40, start);
        put(e, record + 0x50, end);
        record
    }

    fn put(e: &mut Engine, at: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    fn vector(e: &mut Engine, values: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        put(e, at, values);
        at
    }

    const GET_CLOSEST_FEATURE: u32 = 0x00da_ad40;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    fn write_feature(e: &mut Engine, a: &[u32]) -> Ret {
        put(e, a[4], [0.1, 1.3, -0.2, 2.3]);
        Ret::default()
    }

    fn write_relative(e: &mut Engine, a: &[u32]) -> Ret {
        put(e, a[0], [1.1, 2.3, 3.7, 4.1]);
        put(e, a[0] + 0x10, [5.3, 6.1, 7.9, 8.3]);
        put(e, a[0] + 0x20, [9.1, 10.7, 11.3, 12.1]);
        put(e, a[0] + 0x30, [0.3, 1.1, 1.7, 2.3]);
        Ret::default()
    }

    #[test]
    fn calc_point_velocity_assuming_angular_velocity_error() {
        Diff::new(entry!(
            0x00db_49b0,
            hkpcontinuousgsk_callback::calc_point_velocity_assuming_angular_velocity_error(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32
            ) -> f32
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let direction: [f32; 4] = [1.3, 2.7, 3.1, 0.0];
            let time: u32 = 1.7f32.to_bits();

            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_f64(VELOCITY_DIVISOR, f64::from(1.2f32));
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(TWO, 2.0);
            e.mem.set_f64(LOWER_FRACTION, f64::from(0.1f32));
            e.mem.set_f64(UPPER_FRACTION, f64::from(0.9f32));
            e.mem.set_f32(LOWER_FRACTION_FLOAT, 0.1);
            e.mem.set_f32(UPPER_FRACTION_FLOAT, 0.9);

            let first = motion(e, [0.3, -0.1, 0.2, 0.7], [4.1, 0.5, -0.3, 0.6]);
            let second = motion(e, [-0.2, 0.4, 0.1, 0.2], [0.3, 3.7, 0.8, 0.3]);
            let axes = e.mem.alloc(0x20);
            put(e, axes, [0.1, 1.3, -0.2, 0.0]);
            put(e, axes + 0x10, [1.1, -0.4, 0.3, 0.0]);
            let point = vector(e, [case.word(0) as f32 + 1.3, 1.7, 0.9, 0.0]);
            let direction = vector(e, direction);
            let angular = vector(e, [0.7, 1.1, 1.9, 0.0]);
            args![axes, second, first, point, direction, angular, time].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_separating_normal() {
        Diff::new(entry!(
            0x00db_52c0,
            hkpcontinuousgsk_callback::calc_separating_normal(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_22f0, GET_CLOSEST_FEATURE])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let first: u32 = 1;
            let second: u32 = 0;
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_f64(VELOCITY_DIVISOR, f64::from(1.2f32));
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(TWO, 2.0);
            e.mem.set_f64(LOWER_FRACTION, f64::from(0.1f32));
            e.mem.set_f64(UPPER_FRACTION, f64::from(0.9f32));
            e.mem.set_f32(LOWER_FRACTION_FLOAT, 0.1);
            e.mem.set_f32(UPPER_FRACTION_FLOAT, 0.9);

            e.register(SET_MUL_INVERSE_MUL, write_relative);
            e.register(GET_CLOSEST_FEATURE, write_feature);
            let gsk = e.mem.alloc(0x140);
            e.mem.set_u32(gsk, first);
            e.mem.set_u32(gsk + 4, second);
            put(e, gsk + 0x20, [4.1, 5.3, 6.7, 7.9]);
            put(e, gsk + 0xa0, [1.1, 1.3, 1.7, 1.9]);
            put(e, gsk + 0x130, [2.1, 2.3, 2.7, 2.9]);
            let transform_a = e.mem.alloc(0x40);
            put(e, transform_a, [1.3, 0.1, -0.2, 0.0]);
            put(e, transform_a + 0x10, [-0.1, 1.7, 0.3, 0.0]);
            put(e, transform_a + 0x20, [0.2, -0.3, 2.3, 0.0]);
            let transform_b = e.mem.alloc(0x40);
            let shape_a = e.mem.alloc(0x20);
            let shape_b = e.mem.alloc(0x20);
            e.mem.set_f32(shape_a + 0x10, 0.3);
            e.mem
                .set_f32(shape_b + 0x10, (case.word(0) as f32 + 1.0) * 0.13);
            let normal = e.mem.alloc(0x10);
            let second_out = e.mem.alloc(0x10);
            for i in 0..4 {
                e.mem.set_u32(normal + 4 * i, 0x6b6b_6b6b);
                e.mem.set_u32(second_out + 4 * i, 0x6b6b_6b6b);
            }
            args![
                gsk,
                transform_a,
                transform_b,
                shape_a,
                shape_b,
                normal,
                second_out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintinstance_constraint_frames {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintinstance_constraint_frames;
    #[test]
    fn transform_instance() {
        Diff::new(entry!(
            0x00cf_30f0,
            hkpconstraintinstance_constraint_frames::transform_instance(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let chain = e.mem.alloc(128);
            let data = e.mem.alloc(256);
            let vt = e.mem.alloc(64);
            e.mem.set_u32(chain + 12, data);
            e.mem.set_u32(data, vt);
            e.mem.set_u32(vt + 32, 0x0200_0100);
            let transform = e.mem.alloc(64);
            e.mem.set_f32(transform + 48, case.word(0) as f32 + 1.0);
            e.register_double(0x00cf_2fb0, |e, a| {
                e.mem.set_u8(a[1], 1);
                a[1].into_ret()
            });
            e.register_double(0x0200_0100, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c7_f640, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d5_41b0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![chain, transform].to_vec()
        })
        .goes_by_address(&[0x00cf_2fb0, 0x00c7_f640, 0x00d5_41b0])
        .run()
        .assert_same();
    }
}
mod hkpconstraintsolversetup_constraint_frames {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintsolversetup_constraint_frames;
    #[test]
    fn hkp_constraint_solver_setup_solve() {
        Diff::new(entry!(0x00d8_8b50, hkpconstraintsolversetup_constraint_frames::hkp_constraint_solver_setup_solve(u32, u32, Ptr, Ptr, u32, u32, Ptr, i32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let context = e.mem.alloc(512);
                let info = e.mem.alloc(128);
                let buffer = e.mem.alloc(0x4000);
                let entities = e.mem.alloc(4);
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entities, entity);
                let step = e.mem.alloc(256);
                e.mem.set_u32(info + 12, 0x300);
                e.register_double(0x00d2_9830, move |_, _| (buffer + 0x100).into_ret());
                e.register_double(0x00d8_d030, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0u32, step, context, info, buffer, 0x3000u32+case.word(0)*0x1000, entities, 1i32].to_vec()
            })
            .goes_by_address(&[0x00d2_9830,0x00c8_5750,0x00d8_d030]).run()
            .assert_same();
    }

    #[test]
    fn hkp_constraint_solver_setup_solve_chains_stream() {
        const CHAIN_EPSILON: u32 = 0x010c_9300;
        Diff::new(entry!(
            0x00d8_8b50,
            hkpconstraintsolversetup_constraint_frames::hkp_constraint_solver_setup_solve(
                u32, u32, Ptr, Ptr, u32, u32, Ptr, i32
            ) -> u32
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem
                .set_f64(CHAIN_EPSILON, f64::from_bits(0x3e80_0000_0000_0000));
            let stream = e.mem.alloc(32);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            let router = e.mem.alloc(32);
            let alloc = e.mem.alloc(16);
            let vtable = e.mem.alloc(32);
            e.mem.set_u32(alloc, vtable);
            e.mem.set_u32(vtable + 4, 0x0200_0100);
            e.mem.set_u32(vtable + 8, 0x0200_0110);
            e.mem.set_u32(router + 0xc, alloc);
            let extra = e.mem.alloc(0x200);
            e.register_double(0x0200_0100, move |_, _| extra.into_ret());
            e.register_double(0x0200_0110, |_, _| Ret::default());
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            let context = e.mem.alloc(512);
            let info = e.mem.alloc(128);
            let buffer = e.mem.alloc(0x4000);
            let entities = e.mem.alloc(4);
            let entity = e.mem.alloc(0x200);
            let records = e.mem.alloc(0x60);
            let constraint = e.mem.alloc(0x40);
            let atoms = e.mem.alloc(0x20);
            e.mem.set_u32(atoms, 5);
            for i in 0..2u32 {
                let record = records + 0x30 * i;
                e.mem.set_u32(record, constraint);
                e.mem.set_u32(record + 4, entity);
                e.mem.set_u32(record + 8, entity);
                e.mem.set_u32(record + 0xc, atoms);
                e.mem.set_u16(record + 0x10, 0x10);
                e.mem.set_u8(record + 0x12, 0);
                e.mem.set_u8(record + 0x13, 0);
                e.mem.set_u32(record + 0x1c, 0x1234);
            }
            e.mem.set_u32(entity + 0xa4, 0x80);
            e.mem.set_u32(entity + 0xac, records);
            e.mem.set_u16(entity + 0xb0, 2);
            e.mem.set_u32(entities, entity);
            let step = e.mem.alloc(256);
            e.mem.set_u32(info + 8, 0x20);
            e.mem.set_u32(info + 0xc, 0x100);
            e.mem.set_u32(info + 0x14, 0x10);
            e.register_double(0x00d2_9830, move |_, _| (buffer + 0x100).into_ret());
            e.register_double(0x00d8_d030, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let header = 0x4000_00ffu32 + case.word(0) * 0x100;
            let limit_ptr = buffer + 0x1d0;
            let calls = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let count = std::rc::Rc::clone(&calls);
            e.register_double(0x00d6_f460, move |e, a| {
                let slot = *a.last().unwrap();
                let n = count.get();
                count.set(n + 1);
                if n == 0 {
                    e.mem.set_u32(limit_ptr, header);
                    e.mem.set_u32(slot, limit_ptr);
                } else {
                    e.mem.set_u32(slot, e.mem.u32(slot) + 0x10);
                }
                Ret::default()
            });
            args![0u32, step, context, info, buffer, 0x200u32, entities, 1i32].to_vec()
        })
        .goes_by_address(&[0x00d2_9830, 0x00c8_5750, 0x00d8_d030, 0x00d6_f460])
        .run()
        .assert_same();
    }
}
mod continuous_impact_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::continuous_impact_havok;
    use engine_typed::havok::HAVOK;
    fn buffers(e: &mut Engine) -> [u32; 8] {
        e.map(0x0100_0000, 0x0030_0000);
        for (p, n) in [
            (0x0101_2068, 1.),
            (0x0101_6248, 0.5),
            (0x0101_7718, 3.),
            (0x0104_da48, f32::MAX),
            (0x0104_e148, -f32::MAX),
            (0x0104_da4c, f32::EPSILON),
            (0x0107_18c0, 0.00001),
            (0x0104_f498, 1.4),
        ] {
            e.mem.set_f32(p, n);
        }
        for i in 0..4 {
            e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
        }
        e.mem.set_f32(0x0109_59f4, 1e-6);
        e.mem.set_f64(0x0102_17d0, 65535.);
        e.mem.set_f32(0x010c_d644, f32::from_bits(0x5a0e_1bca));
        e.mem.set_f32(0x010d_4080, f32::from_bits(0x3780_0080));
        for i in 0..4 {
            e.mem.set_f32(0x010c_7170 + 4 * i, 1.);
            e.mem
                .set_f32(0x011b_6de0 + 4 * i, f32::from_bits(0x3780_0080));
            e.mem.set_f32(0x010c_71c0 + 4 * i, 3.);
            e.mem.set_f32(0x010c_71d0 + 4 * i, 0.5);
            e.mem
                .set_u32(0x010c_4c10 + 4 * i, if i < 3 { u32::MAX } else { 0 });
        }
        let stream = e.mem.alloc(64);
        e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
        std::array::from_fn(|_| e.mem.alloc(0x1800))
    }

    fn values(e: &mut Engine, p: u32, data: &[f32]) {
        for (k, v) in data.iter().enumerate() {
            e.mem.set_f32(p + 4 * u32::try_from(k).unwrap(), *v);
        }
    }

    #[test]
    fn continuous_impact_sweep_points() {
        Diff::new(entry!(
            0x00db_4e40,
            continuous_impact_havok::sweep_points(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let [a, b, c, _, _, _, _, _] = buffers(e);
            e.mem.set_f32(a + 128, case.word(0) as f32 + 1.0);
            args![a, b, c].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn continuous_impact_find_impact() {
        Diff::new(entry!(
            0x00db_60c0,
            continuous_impact_havok::find_impact(Ptr, u32, u32, u32, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[0, 1]),
            engine_core::typed::diff::Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            e.mem.set_u32(a, b);
            e.mem.set_u32(a + 4, c);
            let shapes = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
            let table = e.mem.alloc(0x50);
            e.mem.set_u32(table + 0x3c, 0x0200_0090);
            e.mem.set_u32(table + 0x40, 0x0200_0094);
            for (i, body) in [b, c].into_iter().enumerate() {
                e.mem.set_u32(body, shapes[i]);
                e.mem.set_u32(shapes[i], table);
                if case.word(1) == i as u32 + 1 {
                    e.mem.set_u32(shapes[i] + 12, 3);
                }
            }
            e.register_double(0x0200_0094, move |e, args| {
                assert_ne!(args[0], args[5]);
                assert!(shapes.contains(&args[0]) && shapes.contains(&args[5]));
                values(e, args[7], &[0.25, 0.5, -0.75, 0.]);
                2u32.into_ret()
            });
            e.register_double(0x0200_0090, |_, _| Ret::default());
            e.mem.set_u32(b + 8, d);
            e.mem.set_u32(c + 8, d);
            e.mem.set_u32(a + 12, u);
            e.mem.set_u32(u + 96, v);
            e.mem.set_f32(a + 112, -100.);
            values(e, w, &[1., 0., 0., 9.]);
            let result = e.mem.alloc(0x4000);
            if case.word(1) != 0 {
                // A contact already within tolerance at the start of an open interval.
                e.mem.set_f32(w + 12, 3.);
                e.mem.set_f32(v + 0x30, 0.25);
                e.mem.set_f32(u + 0x54, 2.);
                e.mem.set_f32(u + 0x58, 1.);
                e.mem.set_f32(u + 0x5c, 1.);
                e.mem.set_f32(result + 0x3030, 1.);
                e.mem.set_u8(x + 8, 1);
                e.mem.set_u8(x + 9, 1);
                let callbacks = e.mem.alloc(4);
                let slots = e.mem.alloc(0x24);
                e.mem.set_u32(a + 0x10, callbacks);
                e.mem.set_u32(callbacks, slots);
                e.mem.set_u32(slots + 0x1c, 0x0200_0098);
                e.register_double(0x0200_0098, |e, a| {
                    // Capture the normal returned by the feature callback.
                    for i in 0..3 {
                        e.mem.set_u32(a[4] + 4 * i, e.mem.u32(a[6] + 16 + 4 * i));
                    }
                    1u32.into_ret()
                });
            }
            args![a, case.word(0) as f32 + 1.0, 0f32, 3f32, x, w, result].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn continuous_impact_refine_impact() {
        Diff::new(entry!(
            0x00db_54b0,
            continuous_impact_havok::refine_impact(
                Ptr, Ptr, Ptr, u32, Ptr, Ptr, u32, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            e.mem.set_u32(a, b);
            e.mem.set_u32(a + 4, c);
            e.mem.set_u32(b, d);
            e.mem.set_u32(c, d);
            e.mem.set_u32(d, d + 128);
            e.mem.set_u32(d + 188, 0x0200_0090);
            e.register_double(0x0200_0090, |_, _| Ret::default());
            e.mem.set_u32(b + 8, d);
            e.mem.set_u32(c + 8, d);
            e.mem.set_u32(a + 12, u);
            e.mem.set_u32(u + 96, v);
            e.mem.set_f32(a + 112, -100.);
            values(e, w, &[1., 0., 0., 9.]);
            let result = e.mem.alloc(0x4000);
            e.mem.set_f32(v, 1.);
            e.mem.set_f32(v + 16, (case.word(0) as f32 + 1.0) * 0.1);
            if case.word(0) >= 2 {
                e.mem.set_f64(0x0101_ffa0, f64::from(0.1f32));
                e.mem.set_f64(0x0106_b9e8, f64::from(0.9f32));
                e.mem.set_f32(0x0101_e2bc, 0.1);
                e.mem.set_f32(0x0101_77e8, 0.9);
                e.mem.set_f64(0x0102_90f0, f64::from(1.2f32));
                e.mem.set_u64(0x0104_e138, 0x47ef_fffd_c000_0000);
                e.mem.set_u32(0x010d_5384, 0x43a0_8000);
                let callbacks = e.mem.alloc(4);
                let table = e.mem.alloc(0x24);
                e.mem.set_u32(a + 0x10, callbacks);
                e.mem.set_u32(callbacks, table);
                e.mem.set_u32(table + 0x1c, 0x0200_0094);
                e.mem.set_u32(table + 0x20, 0x0200_0098);
                e.register_double(0x0200_0094, |_, _| Ret::default());
                e.register_double(0x0200_0098, |_, _| Ret::default());
                e.mem.set_f32(result + 0x3030, 10.0);
                e.mem.set_f32(u + 0x54, 8.0);
                e.mem.set_f32(u + 0x58, 1.3);
                e.mem
                    .set_f32(v + 0xc, if case.word(0) == 2 { 1.7 } else { 0.1 });
            }
            let upper = if case.word(0) == 3 { 0.3f32 } else { 1.0 };
            args![a, v, x, 0u32, w, u, 0f32, 1f32, 3f32, upper, result].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintchainutil_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintchainutil_conversion;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_CONSTRAINT_INFO: u32 = 0x00e3_b850;

    const CHAIN_ADD_ENTITY: u32 = 0x00dd_04d0;

    const CHAIN_INSTANCE_CONSTRUCT: u32 = 0x00dd_0530;

    const GET_CONSTRAINT_MOTORS: u32 = 0x00e5_ae60;

    const GET_CONSTRAINT_PIVOTS: u32 = 0x00e5_ad40;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const POWERED_CHAIN_DATA_CONSTRUCT: u32 = 0x00e3_b8f0;

    const QUATERNION_PRODUCT: u32 = 0x00c7_4b70;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;

    type Calls = crate::Observations<(u32, Vec<u32>)>;

    struct Rig {
        constraints: u32,
        entities: [u32; 3],
    }

    #[test]
    fn build_powered_chain() {
        Diff::new(
            entry!(0x00e5_b510, hkpconstraintchainutil_conversion::build_powered_chain(Ptr, u8) -> Ptr),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let pairs = [(0usize, 1usize), (1, 2)];
                let motors = [[0x71u32+case.word(0), 0x72, 0x73], [0x74, 0, 0]];
                e.map(0x0100_0000, 0x0030_0000);
                let log: Calls = Rc::new(RefCell::new(Vec::new()));
                let data_block = e.mem.alloc(0x40);
                let chain_block = e.mem.alloc(0x48);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, 0x0900_0004);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let blocks = Rc::new(RefCell::new(std::collections::VecDeque::from([data_block, chain_block])));
                let sink = Rc::clone(&log);
                e.register_double(0x0900_0004, move |_, a| {
                    sink.borrow_mut().push((4, a[1..].to_vec()));
                    Ret {
                        eax: blocks.borrow_mut().pop_front().unwrap(),
                        ..Ret::default()
                    }
                });
                for address in [POWERED_CHAIN_DATA_CONSTRUCT, CHAIN_INSTANCE_CONSTRUCT] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret {
                            eax: a[0],
                            ..Ret::default()
                        }
                    });
                }
                let list = e.mem.alloc(0x20);
                e.mem.set_u32(chain_block + 0x38, list);
                let sink = Rc::clone(&log);
                e.register_double(CHAIN_ADD_ENTITY, move |e, a| {
                    sink.borrow_mut().push((CHAIN_ADD_ENTITY, a.to_vec()));
                    let count = e.mem.u32(a[0] + 0x3c);
                    e.mem.set_u32(list + 4 * count, a[1]);
                    e.mem.set_u32(a[0] + 0x3c, count + 1);
                    Ret::default()
                });
                for address in [
                    REMOVE_REFERENCE,
                    QUATERNION_PRODUCT,
                    REPORT_BUILDER_CONSTRUCT,
                    REPORT_BUILDER_TEXT,
                    REPORT_BUILDER_DESTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ADD_CONSTRAINT_INFO, move |e, a| {
                    sink.borrow_mut().push((
                        ADD_CONSTRAINT_INFO,
                        vec![
                            a[0],
                            e.mem.u32(a[1]),
                            e.mem.u32(a[2]),
                            a[3],
                            a[4],
                            a[5],
                            a[6],
                        ],
                    ));
                    Ret::default()
                });
                let infos = e.mem.alloc(0x200);
                e.mem.set_u32(data_block + 0x18, infos);
                e.mem.set_u32(data_block + 0x1c, 2);
                let entities = [e.mem.alloc(0x200), e.mem.alloc(0x200), e.mem.alloc(0x200)];
                let array = e.mem.alloc(8);
                for (slot, (a, b)) in pairs.into_iter().enumerate() {
                    let constraint = e.mem.alloc(0x40);
                    e.mem.set_u32(constraint + 0x14, entities[a]);
                    e.mem.set_u32(constraint + 0x18, entities[b]);
                    e.mem.set_u32(constraint + 0xc, 0xda70 + slot as u32);
                    e.mem.set_u32(array + 4 * slot as u32, constraint);
                }
                let constraints = e.mem.alloc(8);
                e.mem.set_u32(constraints, array);
                e.mem.set_u32(constraints + 4, 2);
                let sink = Rc::clone(&log);
                e.register_double(GET_CONSTRAINT_PIVOTS, move |e, a| {
                    sink.borrow_mut().push((GET_CONSTRAINT_PIVOTS, vec![a[0]]));
                    let data_word = e.mem.u32(a[0] + 0xc);
                    e.mem.set_u32(a[1], data_word);
                    e.mem.set_u32(a[2], data_word + 0x10);
                    Ret::default()
                });
                let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(motors)));
                let sink = Rc::clone(&log);
                e.register_double(GET_CONSTRAINT_MOTORS, move |e, a| {
                    sink.borrow_mut().push((GET_CONSTRAINT_MOTORS, vec![a[0]]));
                    let [twist, cone, plane] = queue.borrow_mut().pop_front().unwrap();
                    e.mem.set_u32(a[1], twist);
                    e.mem.set_u32(a[2], cone);
                    e.mem.set_u32(a[3], plane);
                    Ret::default()
                });
                let rig = Rig {
                    constraints,
                    entities,
                };
                let [_e1, _e2, _e3] = rig.entities;
                args![rig.constraints, 0u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00e3_b8f0,0x00dd_0530,0x00dd_04d0,0x00e5_ad40,0x00c7_4b70,0x00e5_ae60,0x00e3_b850]).run()
            .assert_same();
    }
}
mod hkpconstraintsolversetup_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintsolversetup_conversion;
    use engine_typed::havok::HAVOK;
    fn sized_constraint(e: &mut Engine, kind: u8, uses: u16, size: u16) -> u32 {
        let constraint = e.mem.alloc(0x40);
        let info = e.mem.alloc(0x40);
        e.mem.set_u8(constraint + 0x1c, kind);
        e.mem.set_u32(constraint + 0x30, info);
        e.mem.set_u16(info + 0x14, uses);
        e.mem.set_u16(info + 0x18, size);
        constraint
    }

    #[test]
    fn constraints_fit_buffers() {
        Diff::new(
            entry!(0x00d8_8470, hkpconstraintsolversetup_conversion::constraints_fit_buffers(Ptr, Ptr, Ptr, u32) -> Ptr),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let state = e.mem.alloc(0x60);
                e.mem.set_u32(state + 0x28, 1);
                e.mem.set_u32(state + 0x38, 2);
                e.mem.set_u32(state + 0x48, 4);
                let list = [
                    sized_constraint(e, 0, 3, 5),
                    sized_constraint(e, 5, 7, 2),
                    sized_constraint(e, 4, 1, 1),
                ];
                let array = e.mem.alloc(0x20);
                for (index, constraint) in list.iter().enumerate() {
                    e.mem.set_u32(array + 4 * index as u32, *constraint);
                }
                let out = e.mem.alloc(4);
                e.mem.set_u8(out, 0xee);
                args![out, state, array, 2u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintchaininstance_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintchaininstance_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn install(e: &mut Engine, addresses: &[u32]) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_SLOT, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        for slot in [FREE_SLOT, BUFFER_FREE_SLOT] {
            let sink = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                sink.borrow_mut().push((slot, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    fn make_chain(e: &mut Engine, size: u32, capacity_flags: u32) -> u32 {
        let chain = e.mem.alloc(0x50);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(chain + 0x38, data);
        e.mem.set_u32(chain + 0x3c, size);
        e.mem.set_u32(chain + 0x40, capacity_flags);
        chain
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0001;

    const BUFFER_FREE_SLOT: u32 = 0x0900_0003;

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const FREE_SLOT: u32 = 0x0900_0002;

    #[test]
    fn hkp_constraint_chain_instance_destructor() {
        Diff::new(entry!(
            0x00dd_05c0,
            hkpconstraintchaininstance_dispatch::hkp_constraint_chain_instance_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cf_40b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e, &[REMOVE_REFERENCE, 0x00cf_40b0]);
            let chain = make_chain(e, 2, 5);
            let data = e.mem.u32(chain + 0x38);
            e.mem.set_u32(data, 0xa1);
            e.mem.set_u32(data + 4, 0xa2);
            e.mem.set_u32(chain + 0x44, 0xac + case.word(0));
            args![chain].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintinstance_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintinstance_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    #[test]
    fn attaching_fills_a_missing_entity_with_the_fixed_body_of_the_other_world() {
        Diff::new(entry!(0x00cf_3e60, hkpconstraintinstance_dispatch::attaching_fills_a_missing_entity_with_the_fixed_body_of_the_other_world(Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = Rc::new(RefCell::new(Vec::new()));
                for address in [ADD_REFERENCE, REMOVE_REFERENCE] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a[0]));
                        Ret::default()
                    });
                }
                let world = e.mem.alloc(0x40);
                let fixed = e.mem.alloc(0x10);
                e.mem.set_u32(world + 0x24, fixed);
                let entity = e.mem.alloc(0x10);
                e.mem.set_u32(entity + 8, world);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x18-4*case.word(0), entity);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintsolversetup_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintsolversetup_dispatch;
    use engine_typed::havok::HAVOK;
    fn fill_words(e: &mut Engine, at: u32, count: u32, base: u32) {
        for word in 0..count {
            e.mem.set_u32(at + 4 * word, base + word);
        }
    }

    fn offsets_state(e: &mut Engine, divided: i32, count: u32) -> u32 {
        let state = e.mem.alloc(0x60);
        e.mem.set_u32(state + 0x4c, count);
        e.mem.set_i32(state + 0x1c, divided);
        e.mem.set_u32(state + 0x14, 10);
        e.mem.set_u32(state + 0xc, 0x20);
        state
    }

    #[test]
    fn calc_buffer_offsets_for_solve() {
        Diff::new(entry!(0x00d8_83c0, hkpconstraintsolversetup_dispatch::calc_buffer_offsets_for_solve(Ptr, u32, u32, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let state = offsets_state(e, (4+case.word(0) as i32) * 0x90 + 0x8f, 2);
                let base = e.mem.alloc(0x200);
                fill_words(e, base, 0x80, 0xdead_0000);
                let out = e.mem.alloc(0x50);
                args![state, base, 0u32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintutils_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintutils_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;

    const PIVOT_TOLERANCE: u32 = 0x0109_59f4;

    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;

    const REPORT_SINK: u32 = 0x0126_8360;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    fn constraint(e: &mut Engine, data: u32) -> (u32, u32, u32) {
        let body_a = e.mem.alloc(0x1d0);
        let body_b = e.mem.alloc(0x1d0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x14, body_a);
        e.mem.set_u32(this + 0x18, body_b);
        e.mem.set_u8(this + 0x1c, 5);
        (this, body_a, body_b)
    }

    fn data_object(e: &mut Engine, kind: u32, slot: u32, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_u32(block + 4 * word, 0x1000 + word);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, slot);
        e.mem.set_u32(block, vtable);
        e.register_double(slot, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        block
    }

    fn install_report(e: &mut Engine) -> Calls {
        let log = log_calls(
            e,
            &[
                REPORT_BUILDER_CONSTRUCT,
                REPORT_BUILDER_TEXT,
                REPORT_BUILDER_DESTRUCT,
            ],
        );
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_00c0);
        let sink = e.mem.alloc(0x10);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
        let seen = Rc::clone(&log);
        e.register_double(0x0900_00c0, move |_, a| {
            seen.borrow_mut().push((0x0900_00c0, a[1..].to_vec()));
            Ret::default()
        });
        log
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    #[test]
    fn get_constraint_pivots() {
        Diff::new(entry!(0x00e5_ad40, hkpconstraintutils_dispatch::get_constraint_pivots(Ptr, Ptr, Ptr) -> u32))

            .goes_by_address(&[0x00cb_1600,0x00cc_00e0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00cc_01c0])
            .setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(FLOAT_EPSILON, 1.192_092_9e-7);
                e.mem.set_f32(PIVOT_TOLERANCE, 1e-6);
                for lane in 0..4 {
                    e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                }

                let _log = install_report(e);
                let data = data_object(e, 3, 0x0900_0100, 0xa0);
                e.mem.set_f32(data+0x40,case.word(0) as f32 + 1.0);let (this, _, _) = constraint(e, data);
                let out_a = e.mem.alloc(0x10);
                let out_b = e.mem.alloc(0x10);
                args![this, out_a, out_b].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintviewer_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintviewer_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_LISTENER: u32 = 0x00c9_3920;

    const DRAWER_SCALE: u32 = 0x011b_6168;

    const PROCESS_ID: u32 = 0x0126_901c;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    fn viewer_rig(e: &mut Engine, listeners: u32) -> (u32, u32, Vec<u32>) {
        let world = e.mem.alloc(0x80);
        let array = e.mem.alloc(4 * listeners.max(1));
        let targets: Vec<u32> = (0..listeners).map(|_| e.mem.alloc(0x10)).collect();
        for (index, target) in targets.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *target);
        }
        e.mem.set_u32(world + 0x6c, array);
        e.mem.set_u32(world + 0x70, listeners);
        let viewer = e.mem.alloc(0x80);
        (viewer, world, targets)
    }

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    fn router(e: &mut Engine) -> (u32, crate::Observations<(u32, u32)>) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: object,
            ..Ret::default()
        });
        let freed = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&freed);
        e.register_double(0x0900_0010, move |_, a| {
            assert_eq!(a[0], allocator);
            sink.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        (allocator, freed)
    }

    #[test]
    fn construct_viewer() {
        Diff::new(
            entry!(0x00d6_98b0, hkpconstraintviewer_dispatch::construct_viewer(Ptr, Ptr) -> Ptr),
        )
        .goes_by_address(&[0x00dd_ccb0, 0x00c9_3920])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROFILE_SLOT, 5u32);
            let stream = e.mem.alloc(0x10);
            let records = e.mem.alloc(12 * 16);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records + 12 * 16);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a[0], 5);
                Ret {
                    eax: stream,
                    ..Ret::default()
                }
            });
            e.mem
                .set_f32(DRAWER_SCALE, (case.word(0) as f32 + 1.0) * 0.75);
            e.set_global(PROCESS_ID, 0x1234u32);
            let _ = stream;
            let (viewer, world, _targets) = viewer_rig(e, 2);
            e.register_double(WORLD_VIEWER_CONSTRUCT, move |e, a| {
                e.mem.set_u32(a[0] + 0x24, world);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(ADD_LISTENER, |_, _| Ret::default());
            let contexts = e.mem.alloc(0x10);
            args![viewer, contexts].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destruct_viewer() {
        Diff::new(entry!(0x00d6_9920, hkpconstraintviewer_dispatch::destruct_viewer(Ptr) -> u32))
            .goes_by_address(&[0x00c9_18e0, 0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .goes_by_address(&[0x00dd_cc60])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.set_global(PROFILE_SLOT, 5u32);
                let stream = e.mem.alloc(0x10);
                let records = e.mem.alloc(12 * 16);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records + 12 * 16);
                e.register_double(TLS_GET_VALUE, move |_, a| {
                    assert_eq!(a[0], 5);
                    Ret {
                        eax: stream,
                        ..Ret::default()
                    }
                });
                e.mem.set_f32(DRAWER_SCALE, 0.75);
                e.set_global(PROCESS_ID, 0x1234u32);
                let _ = stream;
                let (viewer, world, _targets) = viewer_rig(e, 2);
                let (_, _freed) = router(e);
                e.register(REMOVE_LISTENER, |_, _| Ret::default());
                e.register(WORLD_VIEWER_DESTRUCT, |_, _| Ret {
                    eax: 0xbeef,
                    ..Ret::default()
                });
                e.mem.set_u32(viewer + 0x24, world);
                e.mem.set_u32(viewer + 0x2c, 0xda7a);
                e.mem.set_u32(viewer + 0x30, 3);
                e.mem
                    .set_u32(viewer + 0x34, 0x0000_0010 + (case.word(0) << 31));
                args![viewer].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintdatacloningutil_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintdatacloningutil_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_ATOMS_BASE: u32 = 0x00d8_5300;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn install(e: &mut Engine) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_SLOT, a.to_vec()));
            let block = e.mem.alloc(a[1]);
            for offset in 0..a[1] {
                e.mem.set_u8(block + offset, 0xcc);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        for address in CONSTRUCTORS.into_iter().chain([0x00d4_df30, 0x00cd_f710]) {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                e.mem.set_u32(a[0], address);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let sink = Rc::clone(&log);
        e.register_double(MEM_COPY, move |e, a| {
            sink.borrow_mut().push((MEM_COPY, a.to_vec()));
            for offset in 0..a[2] {
                let byte = e.mem.u8(a[1] + offset);
                e.mem.set_u8(a[0] + offset, byte);
            }
            Ret::default()
        });
        for address in [REMOVE_REFERENCE, 0x00de_e6f0, COPY_ATOMS_BASE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x30),
            ..Ret::default()
        });
        e.register_double(PATH_SLOT, |_, _| Ret {
            eax: PATH_ANSWER,
            ..Ret::default()
        });
        e.register_double(MOTOR_CLONE_SLOT, |_, _| Ret {
            eax: MOTOR_CLONE,
            ..Ret::default()
        });
        e.register_double(0x00cd_f6d0, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x38),
            ..Ret::default()
        });
        log
    }

    fn make_data(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT);
        e.mem.set_u32(vtable + 0x34, PATH_SLOT);
        e.mem.set_u32(vtable + 0xc, MOTOR_CLONE_SLOT);
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, vtable);
        e.mem.set_u32(data + 0x30, kind);
        for offset in (0x40..0x1f0).step_by(4) {
            e.mem.set_u32(data + offset, 0x1000_0000 + offset);
        }
        for offset in (4..0x30).step_by(4) {
            e.mem.set_u32(data + offset, 0x2000_0000 + offset);
        }
        data
    }

    fn make_motor(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, MOTOR_CLONE_SLOT);
        let motor = e.mem.alloc(8);
        e.mem.set_u32(motor, vtable);
        motor
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0004;

    const CONSTRUCTORS: [u32; 11] = [
        0x00d5_4290,
        0x00cb_e7b0,
        0x00cb_9090,
        0x00de_e750,
        0x00d4_fe80,
        0x00cd_f2f0,
        0x00d4_f0f0,
        0x00d4_edc0,
        0x00de_efd0,
        0x00d5_2fc0,
        0x00d4_f2a0,
    ];

    type CallLog = crate::Observations<(u32, Vec<u32>)>;

    const MOTOR_CLONE: u32 = 0xc10e_0001;

    const MOTOR_CLONE_SLOT: u32 = 0x0900_000c;

    const PATH_ANSWER: u32 = 0x7a7a_0001;

    const PATH_SLOT: u32 = 0x0900_0034;

    const TYPE_SLOT: u32 = 0x0900_0020;

    #[test]
    fn hkp_constraint_data_cloning_util_clone_if_can_have_motors() {
        Diff::new(entry!(0x00d8_58f0, hkpconstraintdatacloningutil_geometry::hkp_constraint_data_cloning_util_clone_if_can_have_motors(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2])]).goes_by_address(&[0x00d8_5a20, 0x00d8_5af0, 0x00d8_5ba0])
            .setup(|e,case|{

        let cases: [(u32, u32, u32, &[u32]); 3] = [
            (2, 0xe0, 0x00cb_9090, &[0xb0][..]),
            (6, 0xd0, 0x00d4_fe80, &[0xac][..]),
            (7, 0x140, 0x00cd_f2f0, &[0xe0, 0xe4, 0xe8][..]),
        ];
        let (kind, _size, _constructor, motors) = cases[case.word(0) as usize];

        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let data = make_data(e, kind);
            let motor = make_motor(e);

            for (index, offset) in motors.iter().enumerate() {
                let value = if index + 1 == motors.len() && motors.len() > 1 {
                    0
                } else {
                    motor
                };
                e.mem.set_u32(data + offset, value);
            }
args![data].to_vec()
}).goes_by_address(&[0x00c8_5750]).run().assert_same();
    }
}
mod hkpconstraintdatacloningutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintdatacloningutil_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_ATOMS_BASE: u32 = 0x00d8_5300;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn install(e: &mut Engine) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_SLOT, a.to_vec()));
            let block = e.mem.alloc(a[1]);
            for offset in 0..a[1] {
                e.mem.set_u8(block + offset, 0xcc);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        for address in CONSTRUCTORS.into_iter().chain([0x00d4_df30, 0x00cd_f710]) {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                e.mem.set_u32(a[0], address);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let sink = Rc::clone(&log);
        e.register_double(MEM_COPY, move |e, a| {
            sink.borrow_mut().push((MEM_COPY, a.to_vec()));
            for offset in 0..a[2] {
                let byte = e.mem.u8(a[1] + offset);
                e.mem.set_u8(a[0] + offset, byte);
            }
            Ret::default()
        });
        for address in [REMOVE_REFERENCE, 0x00de_e6f0, COPY_ATOMS_BASE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x30),
            ..Ret::default()
        });
        e.register_double(PATH_SLOT, |_, _| Ret {
            eax: PATH_ANSWER,
            ..Ret::default()
        });
        e.register_double(MOTOR_CLONE_SLOT, |_, _| Ret {
            eax: MOTOR_CLONE,
            ..Ret::default()
        });
        e.register_double(0x00cd_f6d0, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x38),
            ..Ret::default()
        });
        log
    }

    fn make_data(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT);
        e.mem.set_u32(vtable + 0x34, PATH_SLOT);
        e.mem.set_u32(vtable + 0xc, MOTOR_CLONE_SLOT);
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, vtable);
        e.mem.set_u32(data + 0x30, kind);
        for offset in (0x40..0x1f0).step_by(4) {
            e.mem.set_u32(data + offset, 0x1000_0000 + offset);
        }
        for offset in (4..0x30).step_by(4) {
            e.mem.set_u32(data + offset, 0x2000_0000 + offset);
        }
        data
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0004;

    const CONSTRUCTORS: [u32; 11] = [
        0x00d5_4290,
        0x00cb_e7b0,
        0x00cb_9090,
        0x00de_e750,
        0x00d4_fe80,
        0x00cd_f2f0,
        0x00d4_f0f0,
        0x00d4_edc0,
        0x00de_efd0,
        0x00d5_2fc0,
        0x00d4_f2a0,
    ];

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const MOTOR_CLONE: u32 = 0xc10e_0001;

    const MOTOR_CLONE_SLOT: u32 = 0x0900_000c;

    const PATH_ANSWER: u32 = 0x7a7a_0001;

    const PATH_SLOT: u32 = 0x0900_0034;

    const TYPE_SLOT: u32 = 0x0900_0020;

    #[test]
    fn a_point_to_path_copy_takes_the_original_path_and_releases_the_answer() {
        Diff::new(entry!(0x00d8_5700, hkpconstraintdatacloningutil_link::a_point_to_path_copy_takes_the_original_path_and_releases_the_answer(Ptr) -> Ptr)).goes_by_address(&[0x00de_e6f0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00d8_5440])
            .setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = install(e);
        let data = make_data(e, 3);
        let path = make_data(e, case.word(0));
        e.mem.set_u32(data + 0x18, path);
args![data].to_vec()
}).run().assert_same();
    }
}
mod hkpconstraintdrawer_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintdrawer_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARROW_FACTOR: u32 = 0x0101_8a90;

    const DISPLAY_ARROW: u32 = 0x00e1_0d50;

    const ORANGE_GREEN: u32 = 0x0101_6248;

    const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;

    fn drawer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x100);
        for word in 8..0x30 {
            e.mem.set_u32(this + 4 * word, 0x100 + word);
        }
        e.mem.set_f32(this + 0x1c, 3.7);
        e.mem.set_f32(this + 8, 0.5);
        e.mem.set_f32(this + 0xc, 0.3);
        this
    }

    #[test]
    fn draw_body_frames() {
        Diff::new(entry!(
            0x00de_4530,
            hkpconstraintdrawer_link::draw_body_frames(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00ca_bb30, 0x00e1_0d50])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(ORANGE_GREEN, 0.5f32.to_bits());
            e.mem.set_f64(ARROW_FACTOR, f64::from(0.2f32));

            let this = drawer(e);
            let colours = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&colours);
            e.register_double(RGB_FROM_FLOATS, move |_, a| {
                let mut calls = sink.borrow_mut();
                calls.push(a.to_vec());
                Ret {
                    eax: 0xc000_0000 + calls.len() as u32,
                    ..Ret::default()
                }
            });
            let arrows = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&arrows);
            e.register_double(DISPLAY_ARROW, move |e, a| {
                sink.borrow_mut().push((
                    a[0],
                    a[1],
                    e.mem.u32(a[2]),
                    e.mem.u32(a[3]),
                    a[4],
                    a[5],
                    a[6],
                    a[7],
                ));
                Ret::default()
            });
            args![this, 0xaaaau32 + case.word(0), 0xbbbbu32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintutils_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintutils_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;

    const MATRIX_CHANGE_BASIS: u32 = 0x00cd_5880;

    const MATRIX_TRANSPOSE: u32 = 0x00cd_4b60;

    const PIVOT_TOLERANCE: u32 = 0x0109_59f4;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    fn constraint(e: &mut Engine, data: u32) -> (u32, u32, u32) {
        let body_a = e.mem.alloc(0x1d0);
        let body_b = e.mem.alloc(0x1d0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x14, body_a);
        e.mem.set_u32(this + 0x18, body_b);
        e.mem.set_u8(this + 0x1c, 5);
        (this, body_a, body_b)
    }

    fn data_object(e: &mut Engine, kind: u32, slot: u32, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_u32(block + 4 * word, 0x1000 + word);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, slot);
        e.mem.set_u32(block, vtable);
        e.register_double(slot, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        block
    }

    fn install_inertia(e: &mut Engine, body: u32, slot: u32, elements: [f32; 4]) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x24, slot);
        e.mem.set_u32(body + 0xe0, vtable);
        e.register_double(slot, move |e, a| {
            assert_eq!(a[0], body + 0xe0);
            let matrix = a[1];
            for (offset, value) in [0x14, 0x18, 0x24, 0x28].into_iter().zip(elements) {
                e.mem.set_f32(matrix + offset, value);
            }
            Ret::default()
        });
    }

    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    fn set_vector(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn set_hinge_pivot_to_optimal_position() {
        Diff::new(entry!(
            0x00e5_a800,
            hkpconstraintutils_link::set_hinge_pivot_to_optimal_position(Ptr)
        ))
        .goes_by_address(&[0x00cd_4b60, 0x00cd_5880])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(FLOAT_EPSILON, 1.192_092_9e-7);
            e.mem.set_f32(PIVOT_TOLERANCE, 1e-6);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
            }

            let data = data_object(e, 1, 0x0900_0100, 0xa0);
            let (this, body_a, body_b) = constraint(e, data);
            let _log = log_calls(e, &[MATRIX_TRANSPOSE, MATRIX_CHANGE_BASIS]);
            install_inertia(e, body_a, 0x0900_0101, [1.3, 0.7, 1.9, 1.4]);
            install_inertia(e, body_b, 0x0900_0102, [2.1, 0.9, 1.1, 0.6]);
            set_vector(e, body_a + 0x170, [1.3, -0.7, 0.9, 0.0]);
            set_vector(e, body_b + 0x170, [-0.4, 0.8, 0.2, 0.0]);
            set_vector(e, data + 0x20, [0.6, 0.8, 0.0, 0.0]);
            set_vector(e, data + 0x60, [0.0, 0.6, 0.8, 0.0]);
            set_vector(e, data + 0x50, [3.1, 5.3, 7.7, 0.0]);
            set_vector(e, data + 0x90, [case.word(0) as f32 + 1.3, 2.1, 3.7, 0.0]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintviewer_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintviewer_link;
    enum Flavour {
        Plain,
        OneGeometry,
        Ragdoll,
    }

    const DRAWER_CONSTRUCT: u32 = 0x00de_4470;

    const DRAWER_SCALE: u32 = 0x011b_6168;

    const DRAWER_SET_SCALE: u32 = 0x00de_47d0;

    const GEOMETRY_CONSTRUCT_LAST: u32 = 0x00de_4ff0;

    const GEOMETRY_CONSTRUCT_LIMIT: u32 = 0x00de_5450;

    const GEOMETRY_CONSTRUCT_ONE: u32 = 0x00de_4a80;

    const GEOMETRY_DESTRUCT: u32 = 0x00da_2560;

    const INSTANCE_DESTRUCT: u32 = 0x00cf_40b0;

    const LOCK_ENTER: u32 = 0x00c9_0490;

    const LOCK_LEAVE: u32 = 0x00c9_04e0;

    const PROCESS_ID: u32 = 0x0126_901c;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn drawing_for(kind: u32) -> Option<(Flavour, u32)> {
        Some(match kind {
            0 => (Flavour::Plain, 0x00de_8090),
            1 => (Flavour::Plain, 0x00de_7f20),
            2 => (Flavour::OneGeometry, 0x00de_7a70),
            3 => (Flavour::Plain, 0x00de_7020),
            6 => (Flavour::Plain, 0x00de_7730),
            7 => (Flavour::Ragdoll, 0x00de_6730),
            8 => (Flavour::Plain, 0x00de_7580),
            9 => (Flavour::Plain, 0x00de_71d0),
            14 => (Flavour::Plain, 0x00de_6d80),
            15 => (Flavour::Plain, 0x00de_6550),
            18 => (Flavour::OneGeometry, 0x00de_5fe0),
            19 => (Flavour::Ragdoll, 0x00de_59f0),
            100..=102 => (Flavour::Plain, 0x00de_6390),
            _ => return None,
        })
    }

    fn constraint_of(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, 0x0900_1000 + kind);
        e.register_double(0x0900_1000 + kind, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0xc, data);
        constraint
    }

    fn draw_callees(e: &mut Engine) -> Vec<u32> {
        let mut addresses = vec![
            LOCK_ENTER,
            LOCK_LEAVE,
            DRAWER_CONSTRUCT,
            DRAWER_SET_SCALE,
            GEOMETRY_CONSTRUCT_ONE,
            GEOMETRY_CONSTRUCT_LIMIT,
            GEOMETRY_CONSTRUCT_LAST,
            GEOMETRY_DESTRUCT,
            INSTANCE_DESTRUCT,
        ];
        for kind in 0..0x70 {
            if let Some((_, address)) = drawing_for(kind) {
                if !addresses.contains(&address) {
                    addresses.push(address);
                }
            }
        }
        for address in &addresses {
            e.register(*address, |_, _| Ret::default());
        }
        addresses
    }

    #[test]
    fn post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_9730,
            hkpconstraintviewer_link::post_simulation_callback(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d6_9260])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROFILE_SLOT, 5u32);
            let stream = e.mem.alloc(0x10);
            let records = e.mem.alloc(12 * 16);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a[0], 5);
                Ret {
                    eax: stream,
                    ..Ret::default()
                }
            });
            e.mem.set_f32(DRAWER_SCALE, 0.75);
            e.set_global(PROCESS_ID, 0x1234u32);

            let _ = draw_callees(e);
            let constraints: Vec<u32> = (0..4).map(|_| constraint_of(e, 0)).collect();

            let entity_with = |e: &mut Engine, own: &[u32]| {
                let entity = e.mem.alloc(0x100);
                let records = e.mem.alloc(0x30 * own.len().max(1) as u32);
                for (index, constraint) in own.iter().enumerate() {
                    e.mem.set_u32(records + 0x30 * index as u32, *constraint);
                }
                e.mem.set_u32(entity + 0xac, records);
                e.mem.set_u16(entity + 0xb0, own.len() as u16);
                entity
            };
            let entities = [
                entity_with(e, &[constraints[0], constraints[1]]),
                entity_with(e, &[]),
                entity_with(e, &[constraints[2]]),
                entity_with(e, &[constraints[3]]),
            ];

            let island_of = |e: &mut Engine, members: &[u32]| {
                let island = e.mem.alloc(0x80);
                let array = e.mem.alloc(4 * members.len() as u32);
                for (index, member) in members.iter().enumerate() {
                    e.mem.set_u32(array + 4 * index as u32, *member);
                }
                e.mem.set_u32(island + 0x48, array);
                e.mem.set_u32(island + 0x4c, members.len() as u32);
                island
            };
            let islands_one = [island_of(e, &entities[..2]), island_of(e, &entities[2..3])];
            let island_two = island_of(e, &entities[3..]);
            let world = e.mem.alloc(0x80);
            let list_one = e.mem.alloc(8);
            e.mem.set_u32(list_one, islands_one[0]);
            e.mem.set_u32(list_one + 4, islands_one[1]);
            let list_two = e.mem.alloc(4);
            e.mem.set_u32(list_two, island_two);
            e.mem.set_u32(world + 0x28, list_one);
            e.mem.set_u32(world + 0x2c, 2);
            e.mem.set_u32(world + 0x34, list_two);
            e.mem.set_u32(world + 0x38, 1);
            let viewer = e.mem.alloc(0x80);
            e.mem.set_u32(viewer + 0x18, 0xd15b + case.word(0));
            let _first = e.mem.u32(stream + 4);
            args![viewer + 0x28, world].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcontactpointviewer_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpcontactpointviewer_link;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_6248;

    const HEAD_MINUS: u32 = 0x010c_69c0;

    const HEAD_PLACE: u32 = 0x0101_9de0;

    const HEAD_PLUS: u32 = 0x010c_69c4;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const THREE: u32 = 0x0101_7718;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    const ZERO: u32 = 0x0101_1d78;

    fn handler(e: &mut Engine) -> (u32, Lines, WordPairs) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x24, 0x0900_0024);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        let lines = Rc::new(RefCell::new(Vec::new()));
        let pointers = Rc::new(RefCell::new(Vec::new()));
        let (line_sink, pointer_sink) = (Rc::clone(&lines), Rc::clone(&pointers));
        e.register_double(0x0900_0024, move |e, a| {
            assert_eq!(a[0], object);
            line_sink
                .borrow_mut()
                .push((floats(e, a[1]), floats(e, a[2]), a[3], a[4], a[5]));
            pointer_sink.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        (object, lines, pointers)
    }

    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x20);
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
        at
    }

    type Lines = Rc<RefCell<Vec<Line>>>;

    type WordPairs = Rc<RefCell<Vec<(u32, u32)>>>;

    fn floats(e: &Engine, at: u32) -> [f32; 4] {
        [0, 1, 2, 3].map(|lane| e.mem.f32(at + 4 * lane))
    }

    type Line = ([f32; 4], [f32; 4], u32, u32, u32);

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn agent(
        e: &mut Engine,
        skip: u32,
        grow: bool,
        points: [u32; 2],
        values: [u32; 2],
    ) -> (u32, AgentLog) {
        let log: AgentLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x40);

        let base = vtable | 0x8000_0000;
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);

        let info = e.mem.alloc(0x40);
        e.mem.set_u8(info + 0x1a, 1);
        e.mem.set_u32(info + 8, 0x5000);
        e.mem.set_u32(object + 0x74, info);
        for (slot, double) in [
            (0x34u32, base + 0x34),
            (0x30, base + 0x30),
            (0x2c, base + 0x2c),
            (0x28, base + 0x28),
        ] {
            e.mem.set_u32(vtable + slot, double);
        }
        let sink = Rc::clone(&log);
        e.register_double(base + 0x34, move |_, a| {
            sink.borrow_mut().push((0x34, a[0]));
            Ret {
                eax: skip,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(base + 0x30, move |e, a| {
            sink.borrow_mut().push((0x30, a[1]));
            let data = e.mem.u32(a[1]);
            e.mem.set_u16(data, 0);
            e.mem.set_u16(data + 2, 1);
            e.mem.set_u32(a[1] + 4, 2);
            if grow {
                e.mem.set_u32(a[1] + 8, 0x100);
            }
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(base + 0x2c, move |_, a| {
            sink.borrow_mut().push((0x2c, a[1]));
            Ret {
                eax: points[a[1] as usize],
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(base + 0x28, move |_, a| {
            sink.borrow_mut().push((0x28, a[1]));
            Ret {
                eax: values[a[1] as usize],
                ..Ret::default()
            }
        });
        (object, log)
    }

    fn router(e: &mut Engine) -> (u32, u32, WordPairs) {
        let block = e.mem.alloc(0x800);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, block);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(object + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: object,
            ..Ret::default()
        });
        let freed = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&freed);
        e.register_double(0x0900_0010, move |_, a| {
            assert_eq!(a[0], allocator);
            sink.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        (object, block, freed)
    }

    fn viewer(e: &mut Engine) -> (u32, u32, Lines) {
        let (object, lines, _) = handler(e);
        let this = e.mem.alloc(0x80);
        e.mem.set_f32(this + 0x2c, 0.5);
        e.mem.set_u32(this + 0x30, 0xc0_ffee);
        e.mem.set_u32(this + 0x18, object);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0900_0104);
        e.mem.set_u32(this + 8, vtable);
        e.register_double(0x0900_0104, move |_, a| {
            assert_eq!(a[0], this + 8);
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
        (this, object, lines)
    }

    type AgentLog = Rc<RefCell<Vec<(u32, u32)>>>;

    #[test]
    fn display_arrow() {
        Diff::new(entry!(
            0x00de_2aa0,
            hkpcontactpointviewer_link::display_arrow(Ptr, Ptr, Ptr, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let room: u32 = 0; // A full stream avoids sampling the host clock.

            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(FLOAT_EPSILON, 1.192_092_9e-7f32.to_bits());
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HEAD_PLACE, 0.85);
            e.mem.set_f32(HEAD_PLUS, 0.15);
            e.mem.set_f32(HEAD_MINUS, -0.15);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
            }
            e.set_global(PROFILE_SLOT, 5u32);
            let stream = e.mem.alloc(0x10);
            let records = e.mem.alloc(12 * room.max(1));
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a[0], 5);
                Ret {
                    eax: stream,
                    ..Ret::default()
                }
            });

            let _first = e.mem.u32(stream + 4);
            let (object, _lines, _) = handler(e);
            let dir = vector(e, [0.0, 0.0, 0.0, 0.0]);
            let from = vector(e, [1.0, 2.0, 3.0, 1.0]);
            args![object, dir, from, 1u32 + case.word(0), 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn draw_all_contact_points_in_island() {
        Diff::new(entry!(
            0x00de_2da0,
            hkpcontactpointviewer_link::draw_all_contact_points_in_island(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00de_2aa0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let room: u32 = 16;

            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(FLOAT_EPSILON, 1.192_092_9e-7f32.to_bits());
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HEAD_PLACE, 0.85);
            e.mem.set_f32(HEAD_PLUS, 0.15);
            e.mem.set_f32(HEAD_MINUS, -0.15);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
            }
            e.set_global(PROFILE_SLOT, 5u32);
            let stream = e.mem.alloc(0x10);
            let records = e.mem.alloc(12 * room.max(1));
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a[0], 5);
                Ret {
                    eax: stream,
                    ..Ret::default()
                }
            });

            let _first = e.mem.u32(stream + 4);
            let (this, _, _lines) = viewer(e);
            let (_router_object, _block, _freed) = router(e);

            let low_point = vector(e, [0.0; 4]);
            let from = vector(e, [1.0, 2.0, 3.0, 1.0]);
            e.mem.set_f32(from + 0x10, 1.0);
            e.mem.set_f32(from + 0x14, 2.0);
            e.mem.set_f32(from + 0x18, 2.0);
            let low = e.mem.alloc(4);
            e.mem.set_f32(low, 0.25);
            let high = e.mem.alloc(4);
            e.mem.set_f32(high, 0.75);
            let (drawing, _drawing_log) = agent(e, 0, true, [low_point, from], [low, high]);
            let (skipped, _skipped_log) = agent(e, 1, false, [0, 0], [0, 0]);

            let chunk = e.mem.alloc(0x100);
            e.mem.set_u8(chunk + 3, 0x20);
            e.mem.set_u32(chunk + 8, drawing);
            e.mem.set_u8(chunk + 0x20 + 3, 0x10);
            e.mem.set_u32(chunk + 0x20 + 8, skipped);
            let chunks = e.mem.alloc(4);
            e.mem.set_u32(chunks, chunk);
            let island = e.mem.alloc(0x80);
            e.mem.set_u32(island + 0x58, 0x30);
            e.mem.set_u32(island + 0x5c, chunks);
            e.mem.set_u32(island + 0x60, case.word(0));
            args![this, island].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcontinuousgsk_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpcontinuousgsk_link;
    const HALF: u32 = 0x0101_1588;

    const INTERPOLATE_TRANSFORM: u32 = 0x00cf_1710;

    const LOWER_FRACTION: u32 = 0x0101_ffa0;

    const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;

    const QUARTER: u32 = 0x0102_90b0;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TRANSFORM_UNNAMED_004B4AB0: u32 = 0x004b_4ab0;

    const TWO: u32 = 0x0101_1590;

    const UPPER_FRACTION: u32 = 0x0106_b9e8;

    const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    const VELOCITY_DIVISOR: u32 = 0x0102_90f0;

    fn collision_state(e: &mut Engine) -> State {
        let state = e.mem.alloc(0x80);
        let first_body = e.mem.alloc(0x90);
        let second_body = e.mem.alloc(0x90);
        let times = e.mem.alloc(0x10);
        e.mem.set_u32(state, first_body);
        e.mem.set_u32(state + 4, second_body);
        e.mem.set_u32(state + 0x40, times);
        put(e, times, [0.25, 0.0, 3.7, 0.0]);
        put(e, state + 0x14, [3.5, 0.0, 0.0, 0.0]);
        put(e, state + 0x60, [1.0, 2.0, 3.0, 0.0]);
        put(e, state + 0x70, [0.0, 1.0, 0.0, 0.0]);
        put(e, first_body + 0x80, [9.0, 8.0, 7.0, 6.0]);
        State { state }
    }

    fn put(e: &mut Engine, at: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    fn vector(e: &mut Engine, values: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        put(e, at, values);
        at
    }

    struct State {
        state: u32,
    }

    #[test]
    fn collide_point_with_plane_final() {
        Diff::new(entry!(
            0x00db_4ca0,
            hkpcontinuousgsk_link::collide_point_with_plane_final(
                Ptr, Ptr, Ptr, u32, u32, u32, u32, u32, Ptr
            ) -> f32
        ))
        .goes_by_address(&[0x00db_4b50])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let squared: bool = false;

            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_f64(VELOCITY_DIVISOR, f64::from(1.2f32));
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(TWO, 2.0);
            e.mem.set_f64(LOWER_FRACTION, f64::from(0.1f32));
            e.mem.set_f64(UPPER_FRACTION, f64::from(0.9f32));
            e.mem.set_f32(LOWER_FRACTION_FLOAT, 0.1);
            e.mem.set_f32(UPPER_FRACTION_FLOAT, 0.9);

            e.register(INTERPOLATE_TRANSFORM, |e, a| {
                e.mem.set_f32(a[3], f32::from_bits(a[2]) / 4.0);
                Ret::default()
            });
            e.register(SET_MUL_INVERSE_MUL, |_, _| Ret::default());
            e.register(SET_ROTATED_DIR, |e, a| {
                put(e, a[0], [1.0, 0.0, 0.0, 0.0]);
                Ret::default()
            });
            if squared {
                e.register(SET_TRANSFORMED_POS, |e, a| {
                    let f = e.mem.f32(a[1] - 0x80);
                    put(e, a[0], [f * f, 0.0, 0.0, 0.0]);
                    Ret::default()
                });
            } else {
                e.register(SET_TRANSFORMED_POS, |e, a| {
                    let f = e.mem.f32(a[1] - 0x80);
                    put(e, a[0], [f, 0.0, 0.0, 0.0]);
                    Ret::default()
                });
            }
            e.register(TRANSFORM_UNNAMED_004B4AB0, |_, _| Ret::default());
            let s = collision_state(e);
            put(e, s.state + 0x14, [0.0, 0.0, 0.0, 0.0]);

            let plane = e.mem.alloc(0x20);
            put(e, plane, [-0.31, 0.0, 0.0, 0.0]);
            e.mem.set_f32(plane + 0x10, 0.037);
            let point = vector(e, [0.0, 0.0, 0.0, 1.0]);
            let result = e.mem.alloc(0x20);
            e.mem.set_f32(result, 10.0);
            args![
                s.state,
                plane,
                point,
                0.13f32.to_bits(),
                (case.word(0) as f32 + 1.3).to_bits(),
                0.17f32.to_bits(),
                (-0.83f32).to_bits(),
                0u32,
                result
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintinstance_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintinstance_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const CLONE_DATA: u32 = 0x00d8_5700;

    const CLONE_IF_CAN_HAVE_MOTORS: u32 = 0x00d8_58f0;

    const ENTER_REFERENCE_SECTION: u32 = 0x00c9_0490;

    const LEAVE_REFERENCE_SECTION: u32 = 0x00c9_04e0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;

    fn install_allocator(e: &mut Engine, block: u32) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(0x0900_0004, move |_, a| {
            sink.borrow_mut().push((4, a[1..].to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(0x0900_0008, move |_, a| {
            sink.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        log
    }

    fn instance_with_data(e: &mut Engine, second_entity: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let first_entity = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x14, first_entity);
        e.mem.set_u32(this + 0x18, second_entity);
        e.mem.set_u32(this + 0xc, 0xda7a);
        e.mem.set_u8(this + 0x1c, 6);
        e.mem.set_u32(this + 0x28, 0x7001);
        this
    }

    type Calls = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn clone_instance() {
        Diff::new(entry!(0x00cf_3fa0, hkpconstraintinstance_query::clone_instance(Ptr, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00cf_2fb0,0x00c8_5750,0x00cf_3ea0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00cb_0c10])
            .setup(|e,case|{


        let block = e.mem.alloc(0x40);
        let log = install_allocator(e, block);
        for address in [
            STRING_PTR_CONSTRUCT,
            ENTER_REFERENCE_SECTION,
            LEAVE_REFERENCE_SECTION,
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            STRING_PTR_ASSIGN,
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        for address in [CLONE_DATA, CLONE_IF_CAN_HAVE_MOTORS] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: 0x0cc0_0000 + address,
                    ..Ret::default()
                }
            });
        }
        let ( _log, _block) = (log, block);

        let world = e.mem.alloc(0x40);
        let this = instance_with_data(e, 0x5ec0);
        let first_entity = e.mem.u32(this + 0x14);
        e.mem.set_u32(first_entity + 8, world);
args![this, 0xa1u32+case.word(0), 0xb1u32, 0u32].to_vec()
}).run().assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::scalar_havok;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    fn linked(e: &mut Engine, word: u32, offset: u32) -> u32 {
        let p = record(e, word);
        let target = record(e, word);
        e.mem.set_u32(p + offset, target);
        p
    }

    #[test]
    fn get_entity_value() {
        Diff::new(entry!(0x00cf_3dd0, scalar_havok::get_entity_value(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|e, c| {
                let v = c.word(0);
                let pair = linked(e, v, 20);
                let first = e.mem.u32(pair + 20);
                if v == 2 {
                    e.mem.set_u8(first + 0xe8, 5);
                }
                let second = record(e, !v);
                e.mem.set_u32(pair + 24, second);
                vec![pair]
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintdata_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintdata_scene;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_constraint_data_get_constraint_info_util() {
        Diff::new(entry!(
            0x00d2_1a60,
            hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(Ptr, u32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let bytes: &[(u32, u8)] = &[(0, 0x16), (4, 1)];
            let size: u32 = 4 + 4 * case.word(0);
            let block = e.mem.alloc(0x400);
            let data = (block + 15) & !15;
            for (offset, byte) in bytes {
                e.mem.set_u8(data + offset, *byte);
            }
            let out = e.mem.alloc(0x20);
            args![Ptr::<()>::new(data), size, Ptr::<()>::new(out)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintchaininstance_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintchaininstance_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    fn install(e: &mut Engine, addresses: &[u32]) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_SLOT, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        for slot in [FREE_SLOT, BUFFER_FREE_SLOT] {
            let sink = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                sink.borrow_mut().push((slot, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0001;

    const BUFFER_FREE_SLOT: u32 = 0x0900_0003;

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const FREE_SLOT: u32 = 0x0900_0002;

    fn make_chain(e: &mut Engine, size: u32, capacity_flags: u32) -> u32 {
        let chain = e.mem.alloc(0x50);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(chain + 0x38, data);
        e.mem.set_u32(chain + 0x3c, size);
        e.mem.set_u32(chain + 0x40, capacity_flags);
        chain
    }

    #[test]
    fn adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short() {
        Diff::new(entry!(0x00dd_04d0, hkpconstraintchaininstance_sdk::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(Ptr, Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = install(e, &[ADD_REFERENCE, 0x00c9_0940]);
        let chain = make_chain(e, 0, 0x8000_0004);
        let first = e.mem.alloc(8);
        let _second = e.mem.alloc(8);
args![chain, if case.word(0)==0 {first}else{_second}].to_vec()
}).run().assert_same();
    }
}
mod hkpconstraintchaininstanceaction_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintchaininstanceaction_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_allocator(e: &mut Engine) -> FreeLog {
        let freed: FreeLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, BUFFER_ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(BUFFER_ALLOCATE_SLOT, |e, a| {
            let wanted = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], wanted + 8);
            Ret {
                eax: e.mem.alloc(wanted + 8),
                ..Ret::default()
            }
        });
        let log = Rc::clone(&freed);
        e.register_double(BUFFER_FREE_SLOT, move |_, a| {
            log.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        freed
    }

    fn make_action(e: &mut Engine, entities: &[u32]) -> u32 {
        let chain = e.mem.alloc(0x50);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (index, entity) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entity);
        }
        e.mem.set_u32(chain + 0x38, data);
        e.mem.set_u32(chain + 0x3c, entities.len() as u32);
        let action = e.mem.alloc(0x20);
        e.mem.set_u32(action + 0x18, chain);
        action
    }

    fn make_output(e: &mut Engine, capacity_word: u32) -> u32 {
        let out = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(out, data);
        e.mem.set_u32(out + 8, capacity_word);
        out
    }

    const BUFFER_ALLOCATE_SLOT: u32 = 0x0900_000c;

    const BUFFER_FREE_SLOT: u32 = 0x0900_0010;

    type FreeLog = Rc<RefCell<Vec<(u32, u32)>>>;

    #[test]
    fn hkp_constraint_chain_instance_action_get_entities() {
        Diff::new(entry!(
            0x00e0_63f0,
            hkpconstraintchaininstanceaction_sdk::hkp_constraint_chain_instance_action_get_entities(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let _freed = install_allocator(e);
            let action = make_action(e, &[11, 22, 33][..2 + case.word(0) as usize]);
            let out = make_output(e, 5);
            let _data = e.mem.u32(out);
            args![action, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintdrawer_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintdrawer_sdk;
    use engine_typed::havok::HAVOK;
    const ARROW_FACTOR: u32 = 0x0101_8a90;

    const ORANGE_GREEN: u32 = 0x0101_6248;

    #[test]
    fn update_common_parameters() {
        Diff::new(entry!(
            0x00de_47e0,
            hkpconstraintdrawer_sdk::update_common_parameters(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(ORANGE_GREEN, 0.5f32.to_bits());
            e.mem.set_f64(ARROW_FACTOR, 0.2);

            let this = e.mem.alloc(0x100);
            let first_body = e.mem.alloc(0x140);
            let second_body = e.mem.alloc(0x140);
            for word in 0..16 {
                e.mem
                    .set_u32(first_body + 0xf0 + 4 * word, 0xa00 + word + case.word(0));
                e.mem.set_u32(second_body + 0xf0 + 4 * word, 0xb00 + word);
            }
            let constraint = e.mem.alloc(0x40);
            e.mem.set_u32(constraint + 0x14, first_body);
            e.mem.set_u32(constraint + 0x18, second_body);
            let first_out = e.mem.alloc(0x40);
            let second_out = e.mem.alloc(0x40);
            args![this, constraint, first_out, second_out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintinstance_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintinstance_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_MODIFIER: u32 = 0x00d2_7960;

    const FIND_MODIFIER: u32 = 0x00d2_77c0;

    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn set_modifier_vectors() {
        Diff::new(entry!(
            0x00cf_3d00,
            hkpconstraintinstance_sdk::set_modifier_vectors(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d2_77c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let log = log_calls(e, &[ADD_MODIFIER]);
            let record = e.mem.alloc(0x60);
            let sink = Rc::clone(&log);
            e.register_double(FIND_MODIFIER, move |_, a| {
                sink.borrow_mut().push((FIND_MODIFIER, a.to_vec()));
                Ret {
                    eax: record,
                    ..Ret::default()
                }
            });
            let first = e.mem.alloc(0x10);
            let second = e.mem.alloc(0x10);
            for word in 0..4 {
                e.mem.set_u32(first + 4 * word, 0x10 + word);
                e.mem.set_u32(second + 4 * word, 0x20 + word + case.word(0));
            }
            let this = e.mem.alloc(0x20);
            args![this, first, second].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintsolversetup_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintsolversetup_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_ACCUMULATORS: u32 = 0x00d2_9bf0;

    const BATCH_RECALC_AABB: u32 = 0x00d1_a330;

    const APPLY_FORCES_AND_BUILD: u32 = 0x00d2_9830;

    const BUILD_ATOM_JACOBIAN: u32 = 0x00d6_f460;

    const FIRE_CALLBACKS: u32 = 0x00d9_2900;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn fill_words(e: &mut Engine, at: u32, count: u32, base: u32) {
        for word in 0..count {
            e.mem.set_u32(at + 4 * word, base + word);
        }
    }

    type IntegrateSeen = (Vec<u32>, u8, u32, u32, Vec<u32>, u8, u32);

    fn integrate_entity(e: &mut Engine, offset: u32, old: u8, manager: u32) -> u32 {
        let entity = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x100);
        e.mem.set_u32(owner + 0x78, manager);
        e.mem.set_u32(entity + 8, owner);
        e.mem.set_u32(entity + 0xa4, offset);
        e.mem.set_u8(entity + 0xe9, old);
        entity
    }

    fn accumulator_rig(e: &mut Engine, cursor: u32) -> (u32, u32, u32, u32, [u32; 2], u32) {
        let region = e.mem.alloc(0x400);
        fill_words(e, region, 0x100, 0xaaaa_0000);
        let lanes = e.mem.alloc(0x100);
        fill_words(e, lanes, 0x40, 0xbbbb_0000);
        let state = e.mem.alloc(0x40);
        e.mem.set_u32(state, 0x500);
        e.mem.set_u32(state + 0xc, region);
        e.mem.set_u32(state + 0x14, region + cursor);
        e.mem.set_u32(state + 0x18, lanes);
        let entities = [e.mem.alloc(0xc0), e.mem.alloc(0xc0)];
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, entities[0]);
        e.mem.set_u32(array + 4, entities[1]);
        (state, region, lanes, array, entities, region + 0x300)
    }

    fn register_builder(e: &mut Engine, address: u32, rig: &SchemaRig, seen: &BuilderSeen) {
        let accumulators = rig.accumulators;
        let sink = Rc::clone(seen);

        e.register_double(address, move |e, a| {
            let slot = *a.last().unwrap();
            let stream = e.mem.u32(slot);
            sink.borrow_mut().push((
                words(e, accumulators[0] + 0x40, 8),
                words(e, accumulators[1] + 0x40, 8),
                stream,
            ));
            e.mem.set_u32(slot, stream + 0x10);
            Ret::default()
        });
    }

    fn schema_rig(
        e: &mut Engine,
        kind: u8,
        flags: u8,
        data_type: u32,
        atoms_type: u16,
        masses: [u32; 2],
    ) -> SchemaRig {
        let base = e.mem.alloc(0x400);
        let lanes = e.mem.alloc(0x100);
        fill_words(e, lanes + 0x20, 8, 0xa000);
        fill_words(e, lanes + 0x40, 8, 0xb000);
        let state = e.mem.alloc(0x60);
        let context = e.mem.alloc(0x80);
        let streams = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
        for stream in streams {
            fill_words(e, stream, 16, 0xffff_0000);
        }
        e.mem.set_u32(state + 8, context);
        e.mem.set_u32(state + 0xc, base);
        e.mem.set_u32(state + 0x18, lanes);
        e.mem.set_u32(state + 0x28, streams[0]);
        e.mem.set_u32(state + 0x38, streams[1]);
        e.mem.set_u32(state + 0x48, 100);
        let entities = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
        e.mem.set_u32(entities[0] + 0xa4, 0x80);
        e.mem.set_u32(entities[1] + 0xa4, 0x100);
        e.mem.set_u32(entities[0] + 0x5c, masses[0]);
        e.mem.set_u32(entities[1] + 0x5c, masses[1]);
        let vtable = e.mem.alloc(0x60);
        e.mem.set_u32(vtable + 0x20, 0x0900_0020);
        e.mem.set_u32(vtable + 0x38, 0x0900_0038);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data, vtable);
        e.mem.set_u32(data + 0x28, 0x9999);
        e.register_double(0x0900_0020, move |_, _| Ret {
            eax: data_type,
            ..Ret::default()
        });
        e.register(0x0900_0038, |_, _| Ret::default());
        let atoms = e.mem.alloc(0x20);
        e.mem.set_u16(atoms, atoms_type);
        let info = e.mem.alloc(0x40);
        e.mem.set_u32(info + 4, entities[0]);
        e.mem.set_u32(info + 8, entities[1]);
        e.mem.set_u32(info + 0xc, atoms);
        e.mem.set_u16(info + 0x10, 0x77);
        e.mem.set_u8(info + 0x12, flags);
        e.mem.set_u32(info + 0x1c, 0x1357);
        e.mem.set_u16(info + 0x18, 3);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u8(constraint + 0x1c, kind);
        e.mem.set_u32(constraint + 0xc, data);
        e.mem.set_u32(constraint + 0x30, info);
        let array = e.mem.alloc(0x40);
        let list = e.mem.alloc(0x10);
        e.mem.set_u32(list, array);
        e.mem.set_u32(list + 8, 4);
        let router_object = e.mem.alloc(0x20);
        e.mem.set_u32(router_object + 0x10, 0xa11c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router_object,
            ..Ret::default()
        });
        SchemaRig {
            state,
            _context: context,
            constraint,
            _entities: entities,
            list,
            _streams: streams,
            accumulators: [base + 0x80, base + 0x100],
            _data: data,
            _atoms: atoms,
        }
    }

    type BuilderSeen = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>, u32)>>>;

    struct SchemaRig {
        state: u32,
        _context: u32,
        constraint: u32,
        _entities: [u32; 2],
        list: u32,
        _streams: [u32; 2],
        accumulators: [u32; 2],
        _data: u32,
        _atoms: u32,
    }

    fn words(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    #[test]
    fn one_step_integrate() {
        Diff::new(entry!(
            0x00d8_8580,
            hkpconstraintsolversetup_sdk::one_step_integrate(u32, u32, u32, Ptr, i32)
        ))
        .goes_by_address(&[0x00d2_9bf0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d1_a330])
        .setup(|e, case| {
            let buffer = e.mem.alloc(0x200);
            fill_words(e, buffer, 0x80, 0x1000);
            e.mem.set_u32(buffer + 0x80 + 8, 0x7f80_0001);
            let entities = [
                integrate_entity(e, 0, 0x11, 0x7001),
                integrate_entity(e, 0x80, 0x22, 0x7002),
            ];
            let array = e.mem.alloc(8);
            e.mem.set_u32(array, entities[0]);
            e.mem.set_u32(array + 4, entities[1]);
            let seen = Rc::new(RefCell::new(Vec::<IntegrateSeen>::new()));
            let sink = Rc::clone(&seen);
            e.register_double(APPLY_ACCUMULATORS, move |e, a| {
                let motion = e.mem.u32(a[3]);
                sink.borrow_mut().push((
                    a.to_vec(),
                    e.mem.u8(a[2]),
                    e.mem.u32(a[2] + 4),
                    e.mem.u32(a[2] + 8),
                    (4..32).map(|word| e.mem.u32(a[2] + 4 * word)).collect(),
                    e.mem.u8(motion + 9),
                    motion,
                ));
                Ret::default()
            });
            let aabb_entities = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&aabb_entities);
            e.register_double(BATCH_RECALC_AABB, move |e, a| {
                sink.borrow_mut().push((a[0], e.mem.u32(a[1]), a[2]));
                Ret::default()
            });
            args![0x51u32, 0x52u32, buffer, array, 1i32 + case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn internal_add_accumulators() {
        Diff::new(entry!(
            0x00d8_8670,
            hkpconstraintsolversetup_sdk::internal_add_accumulators(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00d2_9830])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let (state, _region, _lanes, array, _entities, end) = accumulator_rig(e, 0);

            e.register_double(APPLY_FORCES_AND_BUILD, move |e, a| {
                let saved = a[4];
                for index in 0..2u32 {
                    for word in 0..8 {
                        e.mem.set_u32(
                            saved + 0x40 + 0x80 * index + 4 * word,
                            0xcc00 + 8 * index + word,
                        );
                    }
                }
                Ret {
                    eax: end,
                    ..Ret::default()
                }
            });
            args![state, array, 1u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn internal_add_jacobian_schemas() {
        Diff::new(entry!(
            0x00d8_8760,
            hkpconstraintsolversetup_sdk::internal_add_jacobian_schemas(Ptr, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d6_f460])
        .goes_by_address(&[0x00d9_2900])
        .setup(|e, case| {
            let rig = schema_rig(
                e,
                5,
                4,
                0xb,
                0x30,
                [
                    ((case.word(0) as f32 + 1.0) + 1.0).to_bits(),
                    1.0f32.to_bits(),
                ],
            );
            let seen = Rc::new(RefCell::new(Vec::new()));
            register_builder(e, BUILD_ATOM_JACOBIAN, &rig, &seen);
            e.register(FIRE_CALLBACKS, |_, _| Ret::default());
            let array = e.mem.alloc(4);
            e.mem.set_u32(array, rig.constraint);
            args![rig.state, array, 1u32, rig.list].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintutils_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintutils_sdk;
    use engine_typed::havok::HAVOK;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;

    const PIVOT_TOLERANCE: u32 = 0x0109_59f4;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    fn data_object(e: &mut Engine, kind: u32, slot: u32, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_u32(block + 4 * word, 0x1000 + word);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, slot);
        e.mem.set_u32(block, vtable);
        e.register_double(slot, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        block
    }

    #[test]
    fn get_constraint_motors() {
        Diff::new(entry!(0x00e5_ae60, hkpconstraintutils_sdk::get_constraint_motors(Ptr, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_EPSILON, 1.192_092_9e-7);
        e.mem.set_f32(PIVOT_TOLERANCE, 1e-6);
        for lane in 0..4 {
            e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
        }

        let outputs = [e.mem.alloc(4), e.mem.alloc(4), e.mem.alloc(4)];
        let [twist, cone, plane] = outputs;
        let hinge = data_object(e, 2, 0x0900_0100, 0xc0);
        e.mem.set_u32(hinge + 0xb0, 0x7071+case.word(0));
        e.mem.set_u32(cone, 5);
args![hinge, twist, cone, plane].to_vec()
}).run().assert_same();
    }
}
mod hkpconstraintsolversetup_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintsolversetup_service;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn offsets_state(e: &mut Engine, divided: i32, count: u32) -> u32 {
        let state = e.mem.alloc(0x60);
        e.mem.set_u32(state + 0x4c, count);
        e.mem.set_i32(state + 0x1c, divided);
        e.mem.set_u32(state + 0x14, 10);
        e.mem.set_u32(state + 0xc, 0x20);
        state
    }

    #[test]
    fn calc_buffer_size() {
        Diff::new(
            entry!(0x00d8_89f0, hkpconstraintsolversetup_service::calc_buffer_size(Ptr) -> u32),
        )
        .goes_by_address(&[0x00d8_83c0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let router_object = e.mem.alloc(0x20);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router_object,
                ..Ret::default()
            });
            let state = offsets_state(e, (5 + case.word(0) as i32) * 0x90, 2);
            args![state].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_buffer_size_answers_the_lane_offset_for_base_zero_without_freeing() {
        Diff::new(entry!(0x00d8_8aa0, hkpconstraintsolversetup_service::calc_buffer_size_answers_the_lane_offset_for_base_zero_without_freeing(Ptr) -> u32)).goes_by_address(&[0x00d8_83c0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{




        let router_object = e.mem.alloc(0x20);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router_object,
            ..Ret::default()
        });
        let state = offsets_state(e, 5 * 0x90+case.word(0) as i32, 2);


        assert_eq!(e.call(0x00d8_89f0, &args![state]).u32(), 0x3f0);
args![state].to_vec()
}).run().assert_same();
    }
}
mod hkpconstraintutils_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintutils_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLOAT_EPSILON: u32 = 0x0104_da4c;

    const PIVOT_TOLERANCE: u32 = 0x0109_59f4;

    const SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;

    const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;

    const SET_POSITION: u32 = 0x00ca_8800;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn constraint(e: &mut Engine, data: u32) -> (u32, u32, u32) {
        let body_a = e.mem.alloc(0x1d0);
        let body_b = e.mem.alloc(0x1d0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x14, body_a);
        e.mem.set_u32(this + 0x18, body_b);
        e.mem.set_u8(this + 0x1c, 5);
        (this, body_a, body_b)
    }

    fn data_object(e: &mut Engine, kind: u32, slot: u32, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_u32(block + 4 * word, 0x1000 + word);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, slot);
        e.mem.set_u32(block, vtable);
        e.register_double(slot, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        block
    }

    fn set_vector(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    #[test]
    fn check_and_fix_constraint() {
        Diff::new(entry!(
            0x00e5_af80,
            hkpconstraintutils_service::check_and_fix_constraint(Ptr, Ptr, u32, u32) -> Ptr
        ))
        .goes_by_address(&[
            0x00e5_ad40,
            0x00c7_f640,
            0x0056_16d0,
            0x0056_1800,
            0x00ca_8800,
        ])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(FLOAT_EPSILON, 1.192_092_9e-7);
            e.mem.set_f32(PIVOT_TOLERANCE, 1e-6);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
            }

            let data = data_object(e, 1, 0x0900_0100, 0xa0);
            let (this, body_a, body_b) = constraint(e, data);
            for at in [data + 0x50, data + 0x90] {
                set_vector(e, at, [0.0; 4]);
            }
            set_vector(e, body_a + 0xf0, [0.0; 4]);
            let boundary = f32::from_bits(0x3fc0_0001);
            set_vector(e, body_b + 0xf0, [boundary, 0.0, 0.0, 0.0]);
            set_vector(e, body_b + 0x120, [4.3, 8.1, 12.7, 0.0]);
            e.register_double(SET_TRANSFORMED_POS, |e, a| {
                for lane in 0..3 {
                    let value = e.mem.f32(a[2] + 4 * lane) + e.mem.f32(a[1] + 4 * lane);
                    e.mem.set_f32(a[0] + 4 * lane, value);
                }
                let w = e.mem.u32(a[2] + 12);
                e.mem.set_u32(a[0] + 12, w);
                Ret::default()
            });
            let log: Calls = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(SET_POSITION, move |e, a| {
                let lanes = [0, 1, 2, 3].map(|lane| e.mem.u32(a[1] + 4 * lane));
                sink.borrow_mut().push((
                    SET_POSITION,
                    vec![a[0], lanes[0], lanes[1], lanes[2], lanes[3]],
                ));
                Ret::default()
            });
            for address in [SET_LINEAR_VELOCITY, SET_ANGULAR_VELOCITY] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x6b6b_6b6b);
            let limit = if case.word(0) == 0 {
                0x3fc0_0001u32
            } else {
                3.1f32.to_bits()
            };
            args![out, this, limit, 0.37f32.to_bits()].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintviewer_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintviewer_service;
    enum Flavour {
        Plain,
        OneGeometry,
        Ragdoll,
    }

    const DRAWER_CONSTRUCT: u32 = 0x00de_4470;

    const DRAWER_SCALE: u32 = 0x011b_6168;

    const DRAWER_SET_SCALE: u32 = 0x00de_47d0;

    const GEOMETRY_CONSTRUCT_LAST: u32 = 0x00de_4ff0;

    const GEOMETRY_CONSTRUCT_LIMIT: u32 = 0x00de_5450;

    const GEOMETRY_CONSTRUCT_ONE: u32 = 0x00de_4a80;

    const GEOMETRY_DESTRUCT: u32 = 0x00da_2560;

    const INSTANCE_DESTRUCT: u32 = 0x00cf_40b0;

    const LOCK_ENTER: u32 = 0x00c9_0490;

    const LOCK_LEAVE: u32 = 0x00c9_04e0;

    const PROCESS_ID: u32 = 0x0126_901c;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn drawing_for(kind: u32) -> Option<(Flavour, u32)> {
        Some(match kind {
            0 => (Flavour::Plain, 0x00de_8090),
            1 => (Flavour::Plain, 0x00de_7f20),
            2 => (Flavour::OneGeometry, 0x00de_7a70),
            3 => (Flavour::Plain, 0x00de_7020),
            6 => (Flavour::Plain, 0x00de_7730),
            7 => (Flavour::Ragdoll, 0x00de_6730),
            8 => (Flavour::Plain, 0x00de_7580),
            9 => (Flavour::Plain, 0x00de_71d0),
            14 => (Flavour::Plain, 0x00de_6d80),
            15 => (Flavour::Plain, 0x00de_6550),
            18 => (Flavour::OneGeometry, 0x00de_5fe0),
            19 => (Flavour::Ragdoll, 0x00de_59f0),
            100..=102 => (Flavour::Plain, 0x00de_6390),
            _ => return None,
        })
    }

    fn constraint_of(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, 0x0900_1000 + kind);
        e.register_double(0x0900_1000 + kind, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0xc, data);
        constraint
    }

    fn draw_callees(e: &mut Engine) -> Vec<u32> {
        let mut addresses = vec![
            LOCK_ENTER,
            LOCK_LEAVE,
            DRAWER_CONSTRUCT,
            DRAWER_SET_SCALE,
            GEOMETRY_CONSTRUCT_ONE,
            GEOMETRY_CONSTRUCT_LIMIT,
            GEOMETRY_CONSTRUCT_LAST,
            GEOMETRY_DESTRUCT,
            INSTANCE_DESTRUCT,
        ];
        for kind in 0..0x70 {
            if let Some((_, address)) = drawing_for(kind) {
                if !addresses.contains(&address) {
                    addresses.push(address);
                }
            }
        }
        for address in &addresses {
            e.register(*address, |_, _| Ret::default());
        }
        addresses
    }

    #[test]
    fn draw() {
        Diff::new(entry!(
            0x00d6_9260,
            hkpconstraintviewer_service::draw(Ptr, Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_0490, 0x00de_4470, 0x00de_47d0, 0x00c9_04e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROFILE_SLOT, 5u32);
            let stream = e.mem.alloc(0x10);
            let records = e.mem.alloc(12 * 16);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a[0], 5);
                Ret {
                    eax: stream,
                    ..Ret::default()
                }
            });
            e.mem.set_f32(DRAWER_SCALE, 0.75);
            e.set_global(PROCESS_ID, 0x1234u32);
            let _ = stream;
            let _interesting = draw_callees(e);
            let constraint = constraint_of(e, 0);
            let entity = e.mem.alloc(0x100);
            e.mem.set_u32(
                DRAWER_SCALE,
                if case.word(0) == 0 {
                    0x7f80_0001
                } else {
                    0x3f80_0000
                },
            );
            args![0u32, constraint, entity, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintutils_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpconstraintutils_state;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const CONSTRAINT_INSTANCE_CONSTRUCT: u32 = 0x00cf_3ea0;

    const FLOAT_EPSILON: u32 = 0x0104_da4c;

    const HINGE_LIMITS_CONSTRUCT: u32 = 0x00d5_2fc0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PIVOT_TOLERANCE: u32 = 0x0109_59f4;

    const RAGDOLL_LIMITS_CONSTRUCT: u32 = 0x00d4_f2a0;

    const RAGDOLL_LIMITS_SET_FLAG: u32 = 0x00d4_f270;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    fn constraint(e: &mut Engine, data: u32) -> (u32, u32, u32) {
        let body_a = e.mem.alloc(0x1d0);
        let body_b = e.mem.alloc(0x1d0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x14, body_a);
        e.mem.set_u32(this + 0x18, body_b);
        e.mem.set_u8(this + 0x1c, 5);
        (this, body_a, body_b)
    }

    fn data_object(e: &mut Engine, kind: u32, slot: u32, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_u32(block + 4 * word, 0x1000 + word);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, slot);
        e.mem.set_u32(block, vtable);
        e.register_double(slot, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        block
    }

    fn install_allocator(e: &mut Engine, blocks: Vec<u32>, log: &Calls) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(blocks)));
        let sink = Rc::clone(log);
        e.register_double(0x0900_0004, move |_, a| {
            sink.borrow_mut().push((4, a[1..].to_vec()));
            Ret {
                eax: queue.borrow_mut().pop_front().unwrap(),
                ..Ret::default()
            }
        });
    }

    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn convert_to_limits() {
        Diff::new(entry!(0x00e5_aac0, hkpconstraintutils_state::convert_to_limits(Ptr) -> Ptr))
            .goes_by_address(&[0x00c8_5750, 0x00d5_2fc0])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .goes_by_address(&[0x00cf_3ea0, 0x00d4_f2a0, 0x00d4_f270])
            .setup(|e, case| {
                let kind: u32 = 2 + case.word(0) * 5;

                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(FLOAT_EPSILON, 1.192_092_9e-7);
                e.mem.set_f32(PIVOT_TOLERANCE, 1e-6);
                for lane in 0..4 {
                    e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                }

                let data = data_object(e, kind, 0x0900_0100, 0x140);
                let (this, _, _) = constraint(e, data);
                let blocks = [e.mem.alloc(0xc0), e.mem.alloc(0x38)];
                let log = log_calls(
                    e,
                    &[RAGDOLL_LIMITS_SET_FLAG, REMOVE_REFERENCE, ADD_REFERENCE],
                );
                install_allocator(e, blocks.to_vec(), &log);

                for address in [
                    HINGE_LIMITS_CONSTRUCT,
                    RAGDOLL_LIMITS_CONSTRUCT,
                    CONSTRAINT_INSTANCE_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret {
                            eax: a[0],
                            ..Ret::default()
                        }
                    });
                }
                let (this, _data, _log, _blocks) = (this, data, log, blocks);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpcontinuousgsk_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::constraint_tools::hkpcontinuousgsk_traversal;
    const HALF: u32 = 0x0101_1588;

    const INTERPOLATE_TRANSFORM: u32 = 0x00cf_1710;

    const LOWER_FRACTION: u32 = 0x0101_ffa0;

    const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;

    const QUARTER: u32 = 0x0102_90b0;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TRANSFORM_UNNAMED_004B4AB0: u32 = 0x004b_4ab0;

    const TWO: u32 = 0x0101_1590;

    const UPPER_FRACTION: u32 = 0x0106_b9e8;

    const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    const VELOCITY_DIVISOR: u32 = 0x0102_90f0;

    fn collision_state(e: &mut Engine) -> State {
        let state = e.mem.alloc(0x80);
        let first_body = e.mem.alloc(0x90);
        let second_body = e.mem.alloc(0x90);
        let times = e.mem.alloc(0x10);
        e.mem.set_u32(state, first_body);
        e.mem.set_u32(state + 4, second_body);
        e.mem.set_u32(state + 0x40, times);
        put(e, times, [0.25, 0.0, 3.7, 0.0]);
        put(e, state + 0x14, [3.5, 0.0, 0.0, 0.0]);
        put(e, state + 0x60, [1.0, 2.0, 3.0, 0.0]);
        put(e, state + 0x70, [0.0, 1.0, 0.0, 0.0]);
        put(e, first_body + 0x80, [9.0, 8.0, 7.0, 6.0]);
        State { state }
    }

    fn plain_callees(e: &mut Engine) {
        e.call_log = Some(Vec::new());
        for address in [
            INTERPOLATE_TRANSFORM,
            SET_MUL_INVERSE_MUL,
            SET_ROTATED_DIR,
            SET_TRANSFORMED_POS,
            TRANSFORM_UNNAMED_004B4AB0,
        ] {
            e.register(address, |_, _| Ret::default());
        }
    }

    fn put(e: &mut Engine, at: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    struct State {
        state: u32,
    }

    #[test]
    fn collide_init_matrices() {
        Diff::new(entry!(
            0x00db_4b50,
            hkpcontinuousgsk_traversal::collide_init_matrices(Ptr, u32, Ptr)
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_f64(VELOCITY_DIVISOR, f64::from(1.2f32));
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(TWO, 2.0);
            e.mem.set_f64(LOWER_FRACTION, f64::from(0.1f32));
            e.mem.set_f64(UPPER_FRACTION, f64::from(0.9f32));
            e.mem.set_f32(LOWER_FRACTION_FLOAT, 0.1);
            e.mem.set_f32(UPPER_FRACTION_FLOAT, 0.9);

            plain_callees(e);
            let s = collision_state(e);
            let out = e.mem.alloc(0x130);
            put(e, out, [1.0, 2.0, 3.0, 4.0]);
            put(e, out + 0x10, [5.0, 6.0, 7.0, 8.0]);
            put(e, out + 0x20, [9.0, 10.0, 11.0, 12.0]);
            args![s.state, ((case.word(0) as f32 + 1.0) * 0.37).to_bits(), out].to_vec()
        })
        .goes_by_address(&[
            0x00cb_22f0,
            0x00c7_f700,
            0x00c7_f640,
            0x004b_4ab0,
            0x00cf_1710,
        ])
        .run()
        .assert_same();
    }
}
