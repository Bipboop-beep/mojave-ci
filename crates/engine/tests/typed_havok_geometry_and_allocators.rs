//! Differential fixtures for Havok geometry and allocators.
use engine as _;
mod convex_pair_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::convex_pair_havok;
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
    fn convex_pair_closest() {
        Diff::new(entry!(0x00e4_c730,convex_pair_havok::closest(u32, u32, u32, u32) ->u32))
            .goes_by_address(&[0x004b_4ab0, 0x00c7_f700])
            .stack_bytes(16)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let [a, b, c, d, u, v, _, _] = buffers(e);
                values(e, 0x010c_7170, &[1.; 4]);
                e.mem.set_f32(0x0101_2068, 1.);
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.);
                for k in 0..3 {
                    e.mem.set_f32(b + k * 20, 1.);
                }
                e.mem.set_f32(b + 80, 0.25 + 0.125 * case.word(0) as f32);
                e.mem.set_u32(b + 64, d);
                e.mem.set_u32(b + 68, u);
                e.mem.set_u32(d, v);
                e.mem.set_u32(u, v);
                e.mem.set_u32(v + 4, 0x0200_0010);
                e.register_double(0x0200_0010, move |e, a| {
                    e.mem.set_f32(a[2], if a[0] == d { 3. } else { 1. });
                    Ret::default()
                });
                args![a, b, 0u32, c].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkfreelistallocator_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkfreelistallocator_dispatch;
    fn allocator_object(e: &mut Engine) -> u32 {
        let object = e.mem.alloc(SIZE + 0x20);
        e.mem.write(object, &vec![0xcd; SIZE as usize]);
        object
    }

    const SIZE: u32 = 0xaa0;

    const FREE_LIST_CLEAR: u32 = 0x00dd_7200;

    const FREE_LIST_CONSTRUCTOR: u32 = 0x00dd_7650;

    fn free_list_double(e: &mut Engine) {
        e.register(FREE_LIST_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0] + 4, (a[1] + 15) & !15);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FREE_LIST_CLEAR, |_, _| Ret::default());
    }

    #[test]
    fn a_new_size_appends_a_list_and_a_known_size_gives_it_back() {
        Diff::new(entry!(0x00d6_0020, hkfreelistallocator_dispatch::a_new_size_appends_a_list_and_a_known_size_gives_it_back(Ptr, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                free_list_double(e);
                let object = allocator_object(e);
                e.mem.set_u32(object + 0x234, 0);
                e.mem.set_u32(object + 0x238, object + 0x240);
                e.mem.set_u32(object + 0x23c, object + 0x240 + 0x34 * 4);

                args![object, 0x40u32, 0x10u32, 0x800u32+0x100*case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00dd_7650])
            .run()
            .assert_same();
    }
}
mod hkfreelistmemorysystem_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkfreelistmemorysystem_dispatch;
    const BASE_ALLOCATOR_DESTRUCTOR: u32 = 0x00cb_f1a0;

    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

    const FREE_LIST_ALLOCATOR_DESTRUCTOR: u32 = 0x00d5_ffd0;

    const MEMORY_SYSTEM_BASE_DESTRUCTOR: u32 = 0x00cb_bfe0;

    const SOLVER_ALLOCATOR_DESTRUCTOR: u32 = 0x00d5_e940;

    const SYSTEM_ALLOCATOR_GLOBAL: u32 = 0x0126_86cc;

    const THREAD_MEMORY_RELEASE_CACHED: u32 = 0x00d2_c7a0;

    fn destructor_doubles(e: &mut Engine) {
        e.map(SYSTEM_ALLOCATOR_GLOBAL & !0xfff, 0x1000);
        e.register(DELETE_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(THREAD_MEMORY_RELEASE_CACHED, |_, _| Ret::default());
        e.register(BASE_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(SOLVER_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(FREE_LIST_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());
        e.register(MEMORY_SYSTEM_BASE_DESTRUCTOR, |_, _| Ret::default());
    }

    fn zeroed_system(e: &mut Engine) -> u32 {
        e.mem.alloc(0x3400)
    }

    const ROUTER_GETTER: u32 = 0x00c8_5750;

    fn router_engine(e: &mut Engine) -> u32 {
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        vtable_with(e, ALLOCATOR_VTABLE, &[(0x10, TARGET_A)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x14, allocator);
        e.register_double(ROUTER_GETTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(TARGET_A, |_, _| Ret::default());
        allocator
    }

    const ALLOCATOR_VTABLE: u32 = 0x4400_1100;

    const TARGET_A: u32 = 0x4400_0101;

    fn vtable_with(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }

    #[test]
    fn hk_free_list_memory_system_destructor() {
        Diff::new(entry!(
            0x00cd_09d0,
            hkfreelistmemorysystem_dispatch::hk_free_list_memory_system_destructor(Ptr)
        ))
        .goes_by_address(&[0x00cb_f1a0, 0x00cb_bfe0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            destructor_doubles(e);
            let system = zeroed_system(e);
            e.set_global(SYSTEM_ALLOCATOR_GLOBAL, 0x1234u32 + case.word(0));

            args![system].to_vec()
        })
        .goes_by_address(&[0x00d2_c7a0, 0x00d5_e940, 0x00d5_ffd0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_memory_system_print_statistics_input_destructor() {
        Diff::new(entry!(
            0x00cd_0c80,
            hkfreelistmemorysystem_dispatch::hk_memory_system_print_statistics_input_destructor(
                Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let _allocator = router_engine(e);
            let input = e.mem.alloc(0x24);

            for (offset, value) in [
                (4, 0x7000),
                (8, 3 - case.word(0)),
                (0xc, 5),
                (0x10, 0x8000),
                (0x14, 2),
                (0x18, 0x8000_0004),
            ] {
                e.mem.set_u32(input + offset, value);
            }

            args![input].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkgeometryprocessing_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgeometryprocessing_dispatch;
    const MEMORY_ROUTER_GETTER: u32 = 0x00c8_5750;

    const RANDOM_VECTOR: u32 = 0x00d5_d660;

    const SHAPE_BOUNDS: u32 = 0x00e1_1530;

    const SHAPE_POINT_QUERY: u32 = 0x00e1_3660;

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    fn router_for_arrays(e: &mut Engine) {
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER_GETTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.map(0x0126_7000, 0x1000);
    }

    #[test]
    fn sampling_keeps_points_the_shape_accepts() {
        Diff::new(entry!(0x00de_dbb0, hkgeometryprocessing_dispatch::sampling_keeps_points_the_shape_accepts(u32, u32, u32, u32) -> bool))

            .goes_by_address(&[0x00e1_1530,0x00d5_d660,0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                use std::cell::RefCell;
                use std::collections::VecDeque;
                use std::rc::Rc;

                router_for_arrays(e);
                e.register(SHAPE_BOUNDS, |e, a| {
                    store_vec4(e, a[1], [0.0; 4]);
                    store_vec4(e, a[1] + 0x10, [2.0, 2.0, 2.0, 0.0]);
                    Ret::default()
                });
                let script = Rc::new(RefCell::new(VecDeque::from([
                    [0.8f32, 0.0, 0.0, 0.0],
                    [0.25, 0.5, 0.5, 9.0],
                    [0.1, 0.0, 0.0, 0.0],
                ])));
                let source = Rc::clone(&script);
                let draws = Rc::new(RefCell::new(0u32));
                let counter = Rc::clone(&draws);
                e.register_double(RANDOM_VECTOR, move |e, a| {
                    *counter.borrow_mut() += 1;
                    let next = source
                        .borrow_mut()
                        .pop_front()
                        .unwrap_or([0.9, 0.0, 0.0, 0.0]);
                    store_vec4(e, a[1], next);
                    Ret::default()
                });
                let queries = Rc::new(RefCell::new(0u32));
                let counter = Rc::clone(&queries);
                e.register_double(SHAPE_POINT_QUERY, move |e, a| {
                    *counter.borrow_mut() += 1;

                    e.mem.set_u8(a[3], u8::from(e.mem.f32(a[1]) < 1.0));
                    Ret {
                        st0: 0.5,
                        ..Ret::default()
                    }
                });
                let points = e.mem.alloc(0xc);
                let data = e.mem.alloc(0x40);
                e.mem.set_u32(points, data);
                e.mem.set_u32(points + 8, 4);
                args![0x7000u32, 2u32-case.word(0), points, 0x8000u32].to_vec()
            })
            .goes_by_address(&[0x00e1_3660])
            .run()
            .assert_same();
    }
}
mod hkgsk_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgsk_dispatch;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const ABS_MASK: u32 = 0x0101_7d10;

    const LARGEST_FLOAT: u32 = 0x0104_da48;

    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;

    const NEAR_ZERO: u32 = 0x010c_6090;

    const ONES: u32 = 0x010e_c7f0;

    const PENETRATION_FLOAT: u32 = 0x010d_bb58;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const SMALL_EPSILON: u32 = 0x0101_41cc;

    const TIE_FACTOR: u32 = 0x0102_90f8;

    const TRIANGLE: [Vec4; 3] = [
        [0.0, 0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0, 0.0],
        [0.0, 2.0, 0.0, 0.0],
    ];

    fn vectors(e: &mut Engine, lanes: &[Vec4], extra: u32) -> u32 {
        let at = e.mem.alloc(0x10 * lanes.len() as u32 + extra);
        for (i, v) in lanes.iter().enumerate() {
            store_vec4(e, at + 0x10 * i as u32, *v);
        }
        at
    }

    pub(crate) use super::hkgeometryprocessing_dispatch::store_vec4;

    #[test]
    fn hk_gsk_check_triangle_boundaries_1() {
        Diff::new(entry!(0x00e4_da90, hkgsk_dispatch::hk_gsk_check_triangle_boundaries_1(u32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                for page in [
                    0x0101_1000,
                    0x0101_2000,
                    0x0101_4000,
                    0x0101_7000,
                    0x0102_9000,
                    0x0104_d000,
                    0x010c_4000,
                    0x010c_6000,
                    0x010d_b000,
                    0x010e_c000,
                ] {
                    e.map(page, 0x1000);
                }
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                }
                e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
                e.mem.set_f32(NEAR_ZERO, 0.000001);
                e.mem.set_f64(TIE_FACTOR, f64::from(1.1f32));
                e.mem.set_f32(MINUS_ONE_FLOAT, -1.0);
                e.mem.set_f32(SMALL_EPSILON, 0.0001);
                e.mem.set_f32(PENETRATION_FLOAT, 0.75);

                let this = e.mem.alloc(0x140);
                let point = vectors(e, &[[0.5, 0.5, 0.0, 0.0]], 0);
                let triangle = vectors(
                    e,
                    &[
                        TRIANGLE[0],
                        TRIANGLE[1],
                        TRIANGLE[2],
                        [0.0; 4],
                        [7.0; 4],
                        [8.0; 4],
                    ],
                    0,
                );
                let normal = e.mem.alloc(16);

                store_vec4(e, this + 0x20, [0.0, 0.0, -1.0-case.word(0) as f32, 0.0]);
                store_vec4(e, this + 0xa0, [0.0, 0.0, 1.0, 0.0]);
                args![this, point, triangle, normal].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkgeometryutility_extent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgeometryutility_extent;
    use engine_typed::havok::HAVOK;
    #[test]
    fn near_unit_coordinate() {
        Diff::new(
            entry!(0x00d5_ad90, hkgeometryutility_extent::near_unit_coordinate(u32, f32) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x100000);
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_f64(0x0101_1588, 0.5);
            let v = e.mem.alloc(16);
            e.mem.set_f32(v, 0.5);
            e.mem.set_f32(v + 4, -1.0);
            e.mem.set_f32(v + 8, 0.25);
            args![v, 0.001f32 + 0.001 * case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn oriented_half_volume() {
        Diff::new(entry!(0x00d5_b0c0, hkgeometryutility_extent::oriented_half_volume(u32, u32, u32, u32) -> f32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x100000);
                e.mem.set_f64(0x0101_2070, 1.0);
                e.mem.set_f64(0x0101_1588, 0.5);
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_2054, -1.0);
                let rows = e.mem.alloc(32);
                e.mem.set_f32(rows, 0.8);
                e.mem.set_f32(rows + 4, 0.6);
                e.mem.set_f32(rows + 16, -0.6);
                e.mem.set_f32(rows + 20, 0.8);
                let points = e.mem.alloc(64);
                e.mem.set_f32(points + 16, 2.0);
                e.mem.set_f32(points + 36, 3.0);
                e.mem.set_f32(points + 56, 4.0);
                e.register_double(0x00d5_ae60, |e, a| {
                    let v = e.mem.f32(a[1]);
                    e.mem.set_f32(a[4], 1.0 + v);
                    e.mem.set_f32(a[4] + 4, 2.0);
                    e.mem.set_f32(a[4] + 8, 3.0);
                    Ret::default()
                });
                args![rows, 16u32, points, 4u32-case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00d5_ae60]).run()
            .assert_same();
    }
}
mod hkgeometryprocessing_face_selection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgeometryprocessing_face_selection;
    use engine_typed::havok::HAVOK;
    /// Exact coordinates, then ones whose every step rounds, in each half of the square.
    const COORDINATES: [f32; 10] = [
        0.125,
        0.375,
        0.5,
        0.625,
        0.875,
        0.112_345_67,
        0.387_654_3,
        0.499_999_9,
        0.612_345_7,
        0.923_456_8,
    ];

    #[test]
    fn square_to_direction() {
        Diff::new(entry!(
            0x00de_9650,
            hkgeometryprocessing_face_selection::square_to_direction(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        ])
        .control_words(&engine_core::typed::diff::ROUNDING_BY_THREAD)
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let input = e.mem.alloc(8);
            let out = e.mem.alloc(16);
            e.mem.set_f64(0x0101_1590, 2.0);
            e.mem.set_f64(0x0102_1928, 3.0);
            e.mem
                .set_f64(0x0103_0f38, f64::from_bits(0x3ff9_21fb_6000_0000));
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_f32(input, COORDINATES[case.word(0) as usize]);
            e.mem.set_f32(input + 4, COORDINATES[case.word(1) as usize]);
            for (address, function) in [
                (0x00ec_6040, f64::sqrt as fn(f64) -> f64),
                (0x00ec_9f70, f64::cos),
                (0x00ec_a0a0, f64::sin),
            ] {
                e.register_double(address, move |_, a| Ret {
                    st0: function(f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32))),
                    ..Ret::default()
                });
            }
            args![input, out].to_vec()
        })
        .goes_by_address(&[0x00ec_6040, 0x00ec_9f70, 0x00ec_a0a0])
        .run()
        .assert_same();
    }

    #[test]
    fn direction_to_square() {
        Diff::new(entry!(
            0x00de_98c0,
            hkgeometryprocessing_face_selection::direction_to_square(u32, u32)
        ))
        .goes_by_address(&[0x00cb_ff80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4]),
            engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        ])
        .control_words(&engine_core::typed::diff::ROUNDING_BY_THREAD)
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let input = e.mem.alloc(16);
            let out = e.mem.alloc(16);
            let divisor = f64::from_bits(0x4009_21fb_6000_0000);
            e.mem.set_f64(0x0101_ff40, divisor);
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_1590, 2.0);
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_f32(input, 0.3);
            e.mem.set_f32(input + 4, 0.4);
            e.mem.set_f32(
                input + 8,
                [-0.75, 0.36, -0.123_456_79, 0.876_543_2, 0.0][case.word(0) as usize],
            );
            // `a` is twice the fraction: each region with an exact and an inexact value, and 0.
            let fraction = [
                0.25, 0.75, -0.25, -0.75, 0.0, 0.234_567, 0.812_345, -0.312_345, -0.923_456,
            ][case.word(1) as usize];
            e.register_double(0x00cb_ff80, move |_, _| Ret {
                st0: f64::from((fraction * divisor) as f32),
                ..Ret::default()
            });
            e.register_double(0x00ec_6040, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
                ..Ret::default()
            });
            args![input, out].to_vec()
        })
        .goes_by_address(&[0x00ec_6040])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_geometry_processing_squared_distance_from_point_to_triangle() {
        Diff::new(entry!(0x00de_9f10, hkgeometryprocessing_face_selection::hk_geometry_processing_squared_distance_from_point_to_triangle(u32, u32, u32, u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_2068, 1.0);
                e.mem.set_f32(0x0101_2054, -1.0);
                e.mem.set_f32(0x0104_da4c, 1e-6);
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let c = e.mem.alloc(16);
                let point = e.mem.alloc(16);
                let out = e.mem.alloc(16);
                let bary = e.mem.alloc(16);
                e.mem.set_f32(b, 4.0);
                e.mem.set_f32(c + 4, 4.0);
                e.mem.set_f32(point, 1.0);
                e.mem.set_f32(point + 4, 1.0);
                e.mem.set_f32(point + 8, [-3.0,3.0][case.word(0) as usize]);
                args![point, a, b, c, out, bary].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn segment_distance() {
        Diff::new(entry!(0x00de_a450, hkgeometryprocessing_face_selection::segment_distance(u32, u32, u32, u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2]),engine_core::typed::diff::Input::Of(&[0,1,2])]).setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0104_da4c, 1e-6);
                e.mem.set_f32(0x0104_da48, 1e30);
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let c = e.mem.alloc(16);
                let d = e.mem.alloc(16);
                let along_ab = e.mem.alloc(4);
                let along_cd = e.mem.alloc(4);
                e.mem.set_f32(b, 2.0);
                for v in [c, d] {
                    e.mem.set_f32(v, [-3.0,1.0,5.0][case.word(0) as usize]);
                    e.mem.set_f32(v + 4, 1.0);
                }
                e.mem.set_f32(c + 8, [-3.0,-1.0,1.0][case.word(1) as usize]);
                e.mem.set_f32(d + 8, [-1.0,1.0,3.0][case.word(1) as usize]);
                args![a, b, c, d, along_ab, along_cd].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkgsk_face_selection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgsk_face_selection;
    use engine_typed::havok::HAVOK;
    #[test]
    fn find_closest_triangle_ov2() {
        Diff::new(entry!(0x00e4_b810, hkgsk_face_selection::find_closest_triangle_ov2(u32, u32, f32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2]),engine_core::typed::diff::Input::Of(&[0,1,2])]).setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
                }
                e.mem.set_f32(0x0104_da48, f32::MAX);
                e.mem.set_f32(0x010c_6090, 0.000001);
                e.mem.set_f64(0x0102_90f8, f64::from(1.1f32));
                e.mem.set_f32(0x0101_2054, -1.0);
                let t = e.mem.alloc(64);
                for i in 0..3 {
                    e.mem.set_f32(t + 16 + 20 * i, 1.0);
                }
                let point = e.mem.alloc(16);
                e.mem.set_f32(point, [-1.0,0.0,1.0][case.word(0) as usize]);
                e.mem.set_f32(point + 4, [-1.0,0.0,1.0][case.word(1) as usize]);
                e.mem.set_f32(point + 8, 1.0);
                args![point, t, 1.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkfreelistallocator_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkfreelistallocator_link;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const FREE_LIST_GET_STATISTICS: u32 = 0x00dd_7430;

    const LARGE_BLOCK_GET_STATISTICS: u32 = 0x00dd_8d70;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const PARENT_VTABLE: u32 = 0x0900_2100;

    const SLOT_TARGET_A: u32 = 0x0900_0101;

    fn list_at(e: &mut Engine, allocator: u32, index: u32, list: u32) {
        e.mem.set_u32(allocator + 0x190 + 4 * index, list);
    }

    fn list_block(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }

    fn vtable_at(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }

    fn zeroed_allocator(e: &mut Engine) -> u32 {
        e.mem.alloc(0xaa8)
    }

    const FREE_LIST_FIND_GARBAGE: u32 = 0x00dd_7680;

    const FREE_LIST_FREE_ALL_FREE_BLOCKS: u32 = 0x00dd_7360;

    const LARGE_BLOCK_GARBAGE_COLLECT: u32 = 0x00dd_8790;

    const FREE_LIST_INCREMENTAL_COLLECT: u32 = 0x00dd_7c40;

    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

    const FREE_LIST_CLEAR: u32 = 0x00dd_7200;

    const LARGE_BLOCK_DESTRUCTOR: u32 = 0x00dd_7ec0;

    const LARGE_BLOCK_QUIT: u32 = 0x00dd_7fc0;

    const MEMORY_ALLOCATOR_DESTRUCTOR: u32 = 0x00cb_f1a0;

    #[test]
    fn hk_free_list_allocator_get_memory_statistics() {
        Diff::new(entry!(
            0x00d5_f750,
            hkfreelistallocator_link::hk_free_list_allocator_get_memory_statistics(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00dd_8d70, 0x00dd_7430])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            fn copy_statistics(e: &mut Engine, a: &[u32]) -> Ret {
                for i in 0..6 {
                    let word = e.mem.u32(a[0] + 0x34 + 4 * i);
                    e.mem.set_u32(a[1] + 4 * i, word);
                }
                Ret::default()
            }

            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_GET_STATISTICS, copy_statistics);
            e.register(LARGE_BLOCK_GET_STATISTICS, |_, _| Ret::default());
            let allocator = zeroed_allocator(e);
            let (first, second) = (list_block(e), list_block(e));
            for (list, size, chain, space, words) in [
                (first, 0x40, 0, (1, 2), [10, 100, 0, 7, 0, 0]),
                (second, 0x20, 0x5000, (5, 5), [1, 50, 0, 3, 0, 0]),
            ] {
                e.mem.set_u32(list + 4, size);
                e.mem.set_u32(list, chain);
                e.mem.set_u32(list + 0x20, space.0);
                e.mem.set_u32(list + 0x24, space.1);
                for (i, word) in words.iter().enumerate() {
                    e.mem.set_u32(list + 0x34 + 4 * i as u32, *word);
                }
            }
            e.mem.set_u32(allocator + 0x234, 2);
            list_at(e, allocator, 0, first);
            list_at(e, allocator, 1, second);
            e.mem.set_u32(allocator + 0x20, 0x1234);
            let parent = e.mem.alloc(8);
            e.mem.set_u32(parent, PARENT_VTABLE);
            e.mem.set_u32(allocator + 0x24, parent);
            vtable_at(e, PARENT_VTABLE, &[(0x18, SLOT_TARGET_A)]);
            e.register(SLOT_TARGET_A, |_, _| Ret {
                eax: 0x777,
                ..Ret::default()
            });
            let stats = e.mem.alloc(0x18);
            e.mem.set_u32(stats + 0xc, 1000);
            e.mem.set_u32(stats + 4, 500);
            e.mem.set_u32(stats + 0x14, 0x30 + case.word(0));

            args![allocator, stats].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_garbage_collect() {
        Diff::new(entry!(
            0x00d5_fac0,
            hkfreelistallocator_link::hk_free_list_allocator_garbage_collect(Ptr)
        ))
        .goes_by_address(&[0x00dd_7680, 0x00dd_7360, 0x00dd_8790])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            fn find_garbage(e: &mut Engine, a: &[u32]) -> Ret {
                Ret {
                    eax: e.mem.u32(a[0] + 0x34),
                    ..Ret::default()
                }
            }
            fn free_all(e: &mut Engine, a: &[u32]) -> Ret {
                let budget = e.mem.u32(a[0] + 0x38);
                e.mem.set_u32(a[0] + 0x38, budget.wrapping_sub(1));
                e.mem
                    .set_u32(a[0] + 0x10, if budget > 1 { 0x1000 } else { 0 });
                let count = e.mem.u32(a[0] + 0x28);
                e.mem.set_u32(a[0] + 0x28, count - 1);
                Ret::default()
            }

            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_FIND_GARBAGE, find_garbage);
            e.register(FREE_LIST_FREE_ALL_FREE_BLOCKS, free_all);
            e.register(LARGE_BLOCK_GARBAGE_COLLECT, |_, _| Ret::default());
            let allocator = zeroed_allocator(e);
            let list = list_block(e);
            e.mem.set_u32(list + 4, 0x10);
            e.mem.set_u32(list + 0x28, 10);
            e.mem.set_u32(list + 0x34, u32::MAX);
            e.mem.set_u32(list + 0x38, 2);
            e.mem.set_u32(list + 0x10, 0x1000);
            list_at(e, allocator, 0, list);
            e.mem.set_u32(allocator + 0x234, 1 - case.word(0));

            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_incremental_garbage_collect() {
        Diff::new(entry!(
            0x00d5_feb0,
            hkfreelistallocator_link::hk_free_list_allocator_incremental_garbage_collect(Ptr, i32)
        ))
        .goes_by_address(&[0x00dd_7c40, 0x00dd_7360])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            fn collect(e: &mut Engine, a: &[u32]) -> Ret {
                let step = e.mem.u32(a[0] + 0x34);
                e.mem.set_u8(a[1], e.mem.u8(a[0] + 0x38));
                e.mem.set_u32(a[3], step);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            }

            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_INCREMENTAL_COLLECT, collect);
            e.register(FREE_LIST_FREE_ALL_FREE_BLOCKS, |_, _| Ret::default());
            let allocator = zeroed_allocator(e);
            let lists = [list_block(e), list_block(e), list_block(e)];
            for (i, (list, collected)) in lists.iter().zip([2u32, 3, 4]).enumerate() {
                e.mem.set_u32(list + 4, 0x10);
                e.mem.set_u32(list + 0x34, collected);
                e.mem.set_u8(list + 0x38, 1);
                list_at(e, allocator, i as u32, *list);
            }
            e.mem.set_u32(allocator + 0x234, 3);

            args![allocator, 5u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_destructor() {
        Diff::new(entry!(
            0x00d5_ffd0,
            hkfreelistallocator_link::hk_free_list_allocator_destructor(Ptr)
        ))
        .goes_by_address(&[0x00d5_ff50, 0x00dd_7200, 0x00dd_7ec0, 0x00cb_f1a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_CLEAR, |_, _| Ret::default());
            e.register(LARGE_BLOCK_QUIT, |_, _| Ret::default());
            e.register(LARGE_BLOCK_DESTRUCTOR, |_, _| Ret::default());
            e.register(DELETE_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(MEMORY_ALLOCATOR_DESTRUCTOR, |_, _| Ret::default());

            let allocator = zeroed_allocator(e);

            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkgeometryprocessing_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgeometryprocessing_link;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const BLEND_SCALAR: u32 = 0x0101_6248;

    const FTOL: u32 = 0x00ec_62c0;

    const HALVES: u32 = 0x010c_71d0;

    const LANE_NUMBERS: u32 = 0x010d_9fe0;

    const LANE_STEP: u32 = 0x010d_0fa0;

    const LOWEST_FLOAT: u32 = 0x0104_e148;

    pub(crate) const ONES: u32 = 0x010e_c7f0;

    const QUARTER_SCALAR: u32 = 0x0101_622c;

    const THIRD_SCALAR: u32 = 0x0106_c2e0;

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) use super::hkgeometryprocessing_dispatch::store_vec4;

    fn block(e: &mut Engine, at: u32, x: Vec4, y: Vec4, z: Vec4) {
        store_vec4(e, at, x);
        store_vec4(e, at + 0x10, y);
        store_vec4(e, at + 0x20, z);
    }

    fn support_setup(e: &mut Engine) {
        constants(e);
        for page in [0x0104_e000, 0x010d_9000, 0x010d_0000] {
            e.map(page, 0x1000);
        }
        e.mem.set_u32(LOWEST_FLOAT, 0xff7f_ffee);
        store_vec4(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec4(e, LANE_STEP, [4.0; 4]);
        e.register(FTOL, |_, a| Ret {
            eax: f64_argument(a) as i32 as u32,
            ..Ret::default()
        });
    }

    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }

    fn constants(e: &mut Engine) {
        for page in [
            0x010c_7000,
            0x0101_7000,
            0x0101_1000,
            0x0101_6000,
            0x010e_c000,
            0x0106_c000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.write(HALVES, &[0, 0, 0, 0x3f].repeat(4));
        e.mem.write(ABS_MASK, &[0xff, 0xff, 0xff, 0x7f].repeat(4));
        e.mem.write(ONES, &[0, 0, 0x80, 0x3f].repeat(4));
        e.mem.set_f32(BLEND_SCALAR, 0.25);
        e.mem.set_f32(THIRD_SCALAR, 0.5);
        e.mem.set_f32(QUARTER_SCALAR, 0.25);
    }

    fn f64_argument(a: &[u32]) -> f64 {
        f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
    }

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER_GETTER: u32 = 0x00c8_5750;

    fn router_for_arrays(e: &mut Engine) {
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER_GETTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.map(0x0126_7000, 0x1000);
    }

    #[test]
    fn the_support_search_finds_the_vertex_with_the_largest_dot_product() {
        Diff::new(entry!(0x00de_a810, hkgeometryprocessing_link::the_support_search_finds_the_vertex_with_the_largest_dot_product(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        support_setup(e);
        let vertices = e.mem.alloc(0x60);
        block(
            e,
            vertices,
            [1.0, 2.0, 3.0, 4.0],
            [0.5; 4],
            [0.25, 0.5, 0.75, 1.0],
        );
        block(
            e,
            vertices + 0x30,
            [9.0, 8.0, 7.0, 6.0],
            [1.5, 2.5, 3.5, 4.5],
            [10.0, 11.0, 12.0, 13.0],
        );
        let record = e.mem.alloc(8);
        e.mem.set_u32(record, vertices);
        e.mem.set_u32(record + 4, 2-case.word(0));
        let direction = vector(e, [1.0, 0.0, 0.0, 0.0]);
        let out = e.mem.alloc(16);
args![record, direction, out].to_vec()
}).goes_by_address(&[0x00ec_62c0])
.run().assert_same();
    }

    #[test]
    fn vectors_are_transposed_four_to_a_block() {
        Diff::new(entry!(
            0x00de_dcf0,
            hkgeometryprocessing_link::vectors_are_transposed_four_to_a_block(u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            router_for_arrays(e);
            let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let sink = std::rc::Rc::clone(&asked);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push(a[2..].to_vec());
                let data = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let vectors = e.mem.alloc(0xc);
            let data = e.mem.alloc(5 * 16);
            for index in 0..5u32 {
                let scale = (index + 1) as f32;
                store_vec4(
                    e,
                    data + 16 * index,
                    [scale, 10.0 * scale, 100.0 * scale, 7.0],
                );
            }
            e.mem.set_u32(vectors, data);
            e.mem.set_u32(vectors + 4, 5 - case.word(0));
            let blocks = e.mem.alloc(0xc);
            e.mem.set_u32(blocks + 8, 0x8000_0000);
            args![vectors, blocks].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkgeometryutils_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgeometryutils_link;
    type Vec4 = [f32; 4];

    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const AXIS_REFERENCE: u32 = 0x010c_71a0;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MINUS_ONE_F32: u32 = 0x0101_2054;

    const ONE_F32: u32 = 0x0101_2068;

    const PARALLEL_LIMIT: u32 = 0x010c_bf70;

    const PI_DOUBLE: u32 = 0x0101_ff40;

    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    const TRANSFORM_POINT: u32 = 0x00c7_f640;

    const ALLOCATOR: u32 = 0x4c00_0000;

    const ROTATION_BIAS: u32 = 0x010c_71e0;

    const THREE: u32 = 0x0101_7718;

    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }

    fn identity_transform(e: &mut Engine, translation: [f32; 3]) -> u32 {
        let at = aligned(e, 0x40);
        let rows = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [translation[0], translation[1], translation[2], 1.0],
        ];
        for (row, value) in rows.into_iter().enumerate() {
            store_vec(e, at + 0x10 * row as u32, value);
        }
        at
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_geometry_utils_create_capsule_geometry() {
        Diff::new(entry!(
            0x00da_16d0,
            hkgeometryutils_link::hk_geometry_utils_create_capsule_geometry(
                u32, u32, f32, i32, i32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00c7_f640,
            0x00cb_2450,
            0x00c9_0940,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let reserve: bool = true;

            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_F32, 1.0f32);
            e.set_global(MINUS_ONE_F32, -1.0f32);
            e.set_global(PARALLEL_LIMIT, 0.99999f64);
            e.set_global(PI_DOUBLE, std::f64::consts::PI);
            e.set_global(HALF_DOUBLE, 0.5f64);
            for lane in 0..4 {
                e.set_global(ROTATION_BIAS + 4 * lane, -0.5f32);
            }
            store_vec(e, AXIS_REFERENCE, [0.0, 0.0, 1.0, 0.0]);
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, ALLOCATOR + slot);
            }
            e.register(ALLOCATOR + 4, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATOR + 0xc, |e, a| {
                let bytes = e.mem.u32(a[1]);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(ALLOCATOR + 0x10, |_, _| Ret::default());
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            fn make_room(e: &mut Engine, array: u32, capacity: u32) {
                let old = e.mem.u32(array);
                let size = e.mem.u32(array + 4);
                let block = e.mem.alloc(capacity * 0x10);
                for word in 0..size * 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(block + 4 * word, value);
                }
                e.mem.set_u32(array, block);
                e.mem.set_u32(array + 8, capacity);
            }
            e.register_double(ARRAY_RESERVE, move |e, a| {
                if reserve {
                    make_room(e, a[1], a[2]);
                }
                Ret::default()
            });
            e.register_double(ARRAY_GROW_BY_ONE, |e, a| {
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                make_room(e, a[1], capacity);
                Ret::default()
            });

            e.register(SET_AXIS_ANGLE, |e, a| {
                let axis = load_vec(e, a[1]);
                let half = f32::from_bits(a[2]) * 0.5;
                let (sine, cosine) = half.sin_cos();
                store_vec(
                    e,
                    a[0],
                    [axis[0] * sine, axis[1] * sine, axis[2] * sine, cosine],
                );
                Ret::default()
            });

            e.register(TRANSFORM_POINT, |e, a| {
                let point = load_vec(e, a[2]);
                let rows: [Vec4; 4] = std::array::from_fn(|r| load_vec(e, a[1] + 0x10 * r as u32));
                let moved: Vec4 = std::array::from_fn(|lane| {
                    point[0] * rows[0][lane]
                        + point[1] * rows[1][lane]
                        + point[2] * rows[2][lane]
                        + rows[3][lane]
                });
                store_vec(e, a[0], moved);
                Ret::default()
            });

            let bottom = aligned(e, 0x10);
            let top = aligned(e, 0x10);
            store_vec(e, top, [0.0, 0.0, 1.0, 0.0]);
            let transform = identity_transform(e, [0.0; 3]);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x1234);
            args![
                bottom,
                top,
                0.5f32 + 0.25 * case.word(0) as f32,
                1,
                4,
                transform,
                out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkfreelistallocator_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkfreelistallocator_object;
    use engine_typed::havok::HAVOK;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const FREE_LIST_IS_OK: u32 = 0x00dd_7140;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    fn list_at(e: &mut Engine, allocator: u32, index: u32, list: u32) {
        e.mem.set_u32(allocator + 0x190 + 4 * index, list);
    }

    fn list_block(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }

    fn zeroed_allocator(e: &mut Engine) -> u32 {
        e.mem.alloc(0xaa8)
    }

    const LARGE_VTABLE: u32 = 0x0900_2000;

    const SLOT_TARGET_A: u32 = 0x0900_0101;

    fn vtable_at(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }

    const FREE_LIST_CALL_00DD7380: u32 = 0x00dd_7380;

    const FREE_LIST_FIND_GARBAGE: u32 = 0x00dd_7680;

    const FREE_LIST_ADD_SPACE: u32 = 0x00dd_7540;

    const SET_OUT_OF_MEMORY_STATE: u32 = 0x00d8_8040;

    fn buf_alloc_setup(e: &mut Engine) -> (u32, u32, u32) {
        let allocator = zeroed_allocator(e);
        let list = list_block(e);
        e.mem.set_u32(list + 4, 0x40);
        e.mem.set_u32(list + 0x28, 3);
        e.mem.set_u32(allocator + 0xec + 4 * 4, list);
        e.mem.set_u32(allocator + 0xa94, 0xffff_0000);
        let size = e.mem.alloc(4);
        e.mem.set_u32(size, 0x3c);
        (allocator, list, size)
    }

    const PARENT_VTABLE: u32 = 0x0900_2100;

    const SLOT_TARGET_C: u32 = 0x0900_0103;

    #[test]
    fn hk_free_list_allocator_is_ok() {
        Diff::new(entry!(0x00d5_f890, hkfreelistallocator_object::hk_free_list_allocator_is_ok(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00dd_7140])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

                e.register(FREE_LIST_IS_OK, |e, a| {
                    let answer = e.mem.u8(a[0] + 0x34);
                    e.mem.set_u8(a[1], answer);
                    Ret::default()
                });
                let allocator = zeroed_allocator(e);
                let lists = [list_block(e), list_block(e), list_block(e)];
                for (i, list) in lists.iter().enumerate() {
                    list_at(e, allocator, i as u32, *list);
                    e.mem.set_u8(list + 0x34, 1);
                }
                e.mem.set_u32(allocator + 0x234, 3);
                let out = e.mem.alloc(4);
                e.mem.set_u8(out, 0x77+case.word(0) as u8);

                args![allocator, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_block_free_batch() {
        Diff::new(entry!(
            0x00d5_f9f0,
            hkfreelistallocator_object::hk_free_list_allocator_block_free_batch(Ptr, u32, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            let allocator = zeroed_allocator(e);
            e.mem.set_u32(allocator + 0x28, LARGE_VTABLE);
            vtable_at(e, LARGE_VTABLE, &[(8, SLOT_TARGET_A)]);
            e.register(SLOT_TARGET_A, |_, _| Ret::default());
            let list = list_block(e);
            e.mem.set_u32(list + 4, 0x20);
            e.mem.set_u32(list, 0x7777);
            e.mem.set_u32(list + 0x28, 5);
            e.mem.set_u32(allocator + 0xec + 2 * 4, list);
            let first = e.mem.alloc(0x20);
            let third = e.mem.alloc(0x20);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array, first);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, third);
            args![allocator, array, 3u32 - case.word(0), 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_optimize() {
        Diff::new(entry!(
            0x00d5_fbb0,
            hkfreelistallocator_object::hk_free_list_allocator_optimize(Ptr)
        ))
        .goes_by_address(&[0x00dd_7680, 0x00dd_7380])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_FIND_GARBAGE, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x34),
                ..Ret::default()
            });
            e.register(FREE_LIST_CALL_00DD7380, |e, a| {
                let count = e.mem.u32(a[0] + 0x28);
                e.mem.set_u32(a[0] + 0x28, count - 1);
                Ret::default()
            });
            let allocator = zeroed_allocator(e);
            let (first, second) = (list_block(e), list_block(e));
            for (list, garbage) in [(first, 5u32), (second, 0)] {
                e.mem.set_u32(list + 4, 0x20);
                e.mem.set_u32(list + 0x28, 8);
                e.mem.set_u32(list + 0x14, 100);
                e.mem.set_u32(list + 0x34, garbage);
            }
            list_at(e, allocator, 0, first);
            list_at(e, allocator, 1, second);
            e.mem.set_u32(allocator + 0x234, 2 - case.word(0));

            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_block_alloc_batch() {
        Diff::new(entry!(
            0x00d5_fd70,
            hkfreelistallocator_object::hk_free_list_allocator_block_alloc_batch(
                Ptr, u32, i32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_ADD_SPACE, |_, _| Ret {
                eax: 0x2000,
                ..Ret::default()
            });
            e.register(SET_OUT_OF_MEMORY_STATE, |_, _| Ret::default());
            let (allocator, list, _) = buf_alloc_setup(e);
            e.mem.set_u32(list + 4, 0x10);
            e.mem.set_u32(list + 0x28, 10);
            e.mem.set_u32(allocator + 0xec + 4 * 4, list);
            let (second, first) = (e.mem.alloc(8), e.mem.alloc(8));
            e.mem.set_u32(first, second);
            e.mem.set_u32(second, 0);
            e.mem.set_u32(list, first);
            e.mem.set_u32(list + 0x20, 0x1000);
            e.mem.set_u32(list + 0x24, 0x1020);
            let array = e.mem.alloc(0x20);
            args![allocator, array, 5u32 - case.word(0), 0x3cu32].to_vec()
        })
        .goes_by_address(&[0x00dd_7540])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_walk_memory() {
        Diff::new(entry!(0x00d6_00c0, hkfreelistallocator_object::hk_free_list_allocator_walk_memory(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
                e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

                let allocator = zeroed_allocator(e);
                let parent = e.mem.alloc(8);
                e.mem.set_u32(parent, PARENT_VTABLE);
                e.mem.set_u32(allocator + 0x24, parent);
                vtable_at(e, PARENT_VTABLE, &[(0x24, SLOT_TARGET_C)]);
                e.register(SLOT_TARGET_C, |_, _| Ret::default());

                args![allocator, 0x7000u32+0x10*case.word(0), 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkfreelistmemorysystem_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkfreelistmemorysystem_object;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const SOLVER_ALLOCATOR_SET_BUFFER: u32 = 0x00d5_e960;

    const THREAD_MEMORY_SETTER: u32 = 0x00d2_c3a0;

    const SIZE: u32 = 0x3400;

    #[test]
    fn hk_free_list_memory_system_thread_init() {
        Diff::new(entry!(
            0x00cd_0830,
            hkfreelistmemorysystem_object::hk_free_list_memory_system_thread_init(
                Ptr, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(THREAD_MEMORY_SETTER, |_, _| Ret::default());
            e.register(SOLVER_ALLOCATOR_SET_BUFFER, |_, _| Ret::default());

            e.put_vtable(0x4400_0000, &[0, 0, 0, 0x00cd_0830]);
            let system = e.mem.alloc(0x3400);
            e.mem.write(system, &vec![0; 0x3400]);
            e.mem.set_u32(system, 0x4400_0000);
            e.put_vtable(0x4420_0000, &[0, 0x4500_0001]);
            e.register(0x4500_0001, |_, _| Ret {
                eax: 0x9000,
                ..Ret::default()
            });
            e.mem.set_u32(system + 0x1c, 0x4420_0000);
            e.mem.set_u32(system + 0xb00, 0x100);
            let router = e.mem.alloc(0x24);
            args![system, router, 0x55u32 + case.word(0), 3u32].to_vec()
        })
        .goes_by_address(&[0x00d2_c3a0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_memory_system_hk_free_list_memory_system() {
        Diff::new(entry!(0x00cd_0a60, hkfreelistmemorysystem_object::hk_free_list_memory_system_hk_free_list_memory_system(Ptr) -> Ptr))

            .goes_by_address(&[0x00d6_0500,0x00c8_5770,0x00d5_e900]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0126_8000, 0x1000);
                for address in [
                    0x00d6_0500,
                    0x00d6_0270,
                    0x00cf_6da0,
                    0x00cb_bfa0,
                    0x00c8_5770,
                    0x00d5_e900,
                    0x00d2_c720,
                ] {
                    e.register(address, |_, _| Ret::default());
                }

                let system = e.mem.alloc(SIZE);
                e.mem.write(system, &vec![0xcd+case.word(0) as u8; SIZE as usize]);

                args![system].to_vec()
            })
            .goes_by_address(&[0x00d6_0270, 0x00cf_6da0, 0x00cb_bfa0, 0x00d2_c720])
            .run()
            .assert_same();
    }
}
mod hkiarchive_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkiarchive_record;
    use engine_typed::havok::geometry_and_allocators::HkIArchive;
    use engine_typed::havok::HAVOK;
    fn archive(e: &mut Engine, swap: bool) -> u32 {
        e.put_vtable(0x7100_0000, &[0, 0, 0, IS_OK_DOUBLE, READ_DOUBLE]);
        e.register(READ_DOUBLE, |_, _| Ret {
            eax: 7,
            ..Ret::default()
        });
        e.register(IS_OK_DOUBLE, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret::default()
        });
        let reader = e.mem.alloc(8);
        e.mem.set_u32(reader, 0x7100_0000);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, reader);
        e.mem.set_u8(this + 0xc, u8::from(swap));
        e.call_log = Some(vec![]);
        this
    }

    const IS_OK_DOUBLE: u32 = 0x7100_000c;

    const READ_DOUBLE: u32 = 0x7100_0010;

    #[test]
    fn hk_i_archive_read_array_generic() {
        Diff::new(entry!(
            0x00dd_8fe0,
            hkiarchive_record::hk_i_archive_read_array_generic(Ptr<HkIArchive>, u32, u32, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = archive(e, true);
            let buffer = e.mem.alloc(0x40);
            e.mem.write(buffer, &[1, 2, 3, 4, 5, 6, 7, 8]);
            args![this, buffer, 3u32 - case.word(0), 2u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkfreelistmemorysystem_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkfreelistmemorysystem_sdk;
    const THREAD_MEMORY_CACHED_SIZE: u32 = 0x00d2_c350;

    fn zeroed_system(e: &mut Engine) -> u32 {
        e.mem.alloc(0x3400)
    }

    #[test]
    fn hk_free_list_memory_system_get_memory_statistics() {
        Diff::new(entry!(
            0x00cd_06f0,
            hkfreelistmemorysystem_sdk::hk_free_list_memory_system_get_memory_statistics(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(THREAD_MEMORY_CACHED_SIZE, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x100),
                ..Ret::default()
            });
            let system = zeroed_system(e);
            for (index, cached, held) in [(0u32, 7u32, 100u32), (5, 9, 40), (6, 1000, 1000)] {
                let record = system + 0xc6c + index * 0x138;
                e.mem.set_u32(record + 0x100, cached);
                e.mem.set_u32(record + 0x130, held);

                e.mem.set_u8(record + 0x12c, u8::from(index != 6));
            }
            let stats = e.mem.alloc(0x10);
            e.mem.set_u32(stats, 1);
            e.mem.set_u32(stats + 4, 2);
            e.mem.set_u32(stats + 8, 0x55 + case.word(0));
            args![system, stats].to_vec()
        })
        .goes_by_address(&[0x00d2_c350])
        .run()
        .assert_same();
    }
}
mod hkfreelistallocator_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkfreelistallocator_service;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const FREE_LIST_CLEAR: u32 = 0x00dd_7200;

    const LARGE_BLOCK_QUIT: u32 = 0x00dd_7fc0;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    fn list_at(e: &mut Engine, allocator: u32, index: u32, list: u32) {
        e.mem.set_u32(allocator + 0x190 + 4 * index, list);
    }

    fn list_block(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }

    fn zeroed_allocator(e: &mut Engine) -> u32 {
        e.mem.alloc(0xaa8)
    }

    const CRITICAL_SECTION_CONSTRUCTOR: u32 = 0x00cf_6da0;

    const FREE_LIST_CONSTRUCTOR: u32 = 0x00dd_7650;

    const FREE_LIST_DEFAULT_CONSTRUCTOR: u32 = 0x00dd_7110;

    const LARGE_BLOCK_ALLOCATOR_CONSTRUCTOR: u32 = 0x00dd_8d40;

    fn allocator_object(e: &mut Engine) -> u32 {
        let object = e.mem.alloc(SIZE + 0x20);
        e.mem.write(object, &vec![0xcd; SIZE as usize]);
        object
    }

    const SIZE: u32 = 0xaa0;

    #[test]
    fn hk_free_list_allocator_quit() {
        Diff::new(entry!(
            0x00d5_ff50,
            hkfreelistallocator_service::hk_free_list_allocator_quit(Ptr)
        ))
        .goes_by_address(&[0x00d5_fc70, 0x00dd_7fc0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());

            e.register(FREE_LIST_CLEAR, |_, _| Ret::default());
            e.register(LARGE_BLOCK_QUIT, |_, _| Ret::default());
            let allocator = zeroed_allocator(e);
            let (first, second) = (list_block(e), list_block(e));
            for (i, list) in [first, second, first, 0, second].into_iter().enumerate() {
                list_at(e, allocator, i as u32, list);
            }
            e.mem.set_u32(allocator + 0x234, 5 - case.word(0));

            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_allocator_hk_free_list_allocator() {
        Diff::new(entry!(0x00d6_0270, hkfreelistallocator_service::hk_free_list_allocator_hk_free_list_allocator(Ptr, u32) -> Ptr)).goes_by_address(&[0x00cf_6da0,0x00dd_8d40,0x00dd_7110,0x00d5_fb70,0x00d6_0020]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.register(CRITICAL_SECTION_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(LARGE_BLOCK_ALLOCATOR_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(FREE_LIST_DEFAULT_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());


        e.register(FREE_LIST_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0] + 4, a[0]);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FREE_LIST_CLEAR, |_, _| Ret::default());

        let object = allocator_object(e);

args![object, 0x7000u32+4*case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkfreelistmemorysystem_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkfreelistmemorysystem_service;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_SYSTEM_PRINT: u32 = 0x00cb_c220;

    const ROUTER_GETTER: u32 = 0x00c8_5750;

    const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;

    const LIST_VTABLE: u32 = 0x4400_1200;

    const TARGET_B: u32 = 0x4400_0102;

    fn router_engine(e: &mut Engine) -> u32 {
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        vtable_with(e, ALLOCATOR_VTABLE, &[(0x10, TARGET_A)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x14, allocator);
        e.register_double(ROUTER_GETTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(TARGET_A, |_, _| Ret::default());
        allocator
    }

    fn vtable_with(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        e.map(address, 0x80);
        for (offset, target) in slots {
            e.mem.set_u32(address + offset, *target);
        }
    }

    fn zeroed_system(e: &mut Engine) -> u32 {
        e.mem.alloc(0x3400)
    }

    const ALLOCATOR_VTABLE: u32 = 0x4400_1100;

    const TARGET_A: u32 = 0x4400_0101;

    #[test]
    fn hk_free_list_memory_system_print_statistics() {
        Diff::new(entry!(
            0x00cd_0b30,
            hkfreelistmemorysystem_service::hk_free_list_memory_system_print_statistics(Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_01c0, 0x00c8_5750, 0x00c9_0940, 0x00cd_0c80])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let _allocator = router_engine(e);
            e.register(STREAM_WRITE_TEXT, |_, _| Ret::default());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let data = e.mem.alloc(16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            let system = zeroed_system(e);
            let stream = 0x7000u32 + 4 * case.word(0);
            e.register_double(MEMORY_SYSTEM_PRINT, move |e, a| {
                assert_eq!((a.len(), a[0]), (2, stream));
                assert_eq!(e.mem.u32(a[1]), 0x5555);
                assert_eq!(e.mem.u32(a[1] + 8), 2);
                assert_eq!(e.mem.u32(a[1] + 0x14), 2);
                assert_eq!(e.mem.u32(a[1] + 0x20), 0x3333);
                let first = e.mem.u32(a[1] + 4);
                assert_eq!(e.mem.u32(first), system + 0xc6c);
                assert_eq!(e.mem.u32(first + 4), system + 0xc6c + 3 * 0x138);
                let second = e.mem.u32(a[1] + 0x10);
                assert_eq!(e.mem.u32(second), 0xaaaa);
                assert_eq!(e.mem.u32(second + 4), 0xbbbb);
                Ret::default()
            });
            e.mem.set_u32(system + 0xb08, 0x5555);
            e.mem.set_u32(system + 0x1c, LIST_VTABLE);
            vtable_with(e, LIST_VTABLE, &[(0x50, TARGET_B)]);
            e.register(TARGET_B, |_, _| Ret {
                eax: 0x3333,
                ..Ret::default()
            });
            for (index, router_word) in [(0u32, 0xaaaau32), (3, 0xbbbb)] {
                let record = system + 0xc6c + index * 0x138;
                e.mem.set_u8(record + 0x12c, 1);
                e.mem.set_u32(record + 0x134, router_word);
            }

            args![system, 0x7000u32 + 4 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00cb_c220])
        .run()
        .assert_same();
    }
}
mod hkgeometryprocessing_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgeometryprocessing_service;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const BOX_TREE_CONSTRUCTOR: u32 = 0x00d9_c110;

    const BOX_TREE_DESTRUCTOR: u32 = 0x00d9_be30;

    const BOX_TREE_MEMBER_DESTRUCTOR: u32 = 0x00d9_c010;

    const BOX_TREE_UPDATE: u32 = 0x00d9_be50;

    const LARGEST_DISTANCE: u32 = 0x0104_da48;

    const MEMORY_ROUTER_GETTER: u32 = 0x00c8_5750;

    const RANDOM_VECTOR: u32 = 0x00d5_d660;

    const REGISTER_AT_EXIT: u32 = 0x00ec_658f;

    const SHAPE_BOUNDS: u32 = 0x00e1_1530;

    const SHAPE_CONSTRUCTOR: u32 = 0x00e1_b750;

    const SHAPE_DESTRUCTOR: u32 = 0x00e1_8a50;

    const SHAPE_FINISH: u32 = 0x00e1_5e50;

    const SHAPE_POINT_QUERY: u32 = 0x00e1_3660;

    const SHAPE_PREPARE: u32 = 0x00e1_1e10;

    const SHAPE_SET_UP: u32 = 0x00e1_ce10;

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) use super::hkgeometryprocessing_dispatch::store_vec4;

    fn point_array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(16 * capacity);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    fn relaxation_doubles(e: &mut Engine) -> CallLog {
        use std::rc::Rc;
        let log = CallLog::default();
        for page in [0x0101_1000, 0x0126_7000, 0x0126_a000, 0x0104_d000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_DISTANCE, f32::MAX);
        for address in [
            REGISTER_AT_EXIT,
            SHAPE_CONSTRUCTOR,
            SHAPE_SET_UP,
            SHAPE_PREPARE,
            SHAPE_FINISH,
            SHAPE_DESTRUCTOR,
            BOX_TREE_CONSTRUCTOR,
            BOX_TREE_UPDATE,
            BOX_TREE_DESTRUCTOR,
            BOX_TREE_MEMBER_DESTRUCTOR,
            ALLOCATOR_FREE,
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.put_vtable(0x4400_8100, &[0, 0, 0, 0, ALLOCATOR_FREE]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_8100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER_GETTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2;
            grow_array(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        log
    }

    fn sampling_doubles(
        e: &mut Engine,
        script: &[Vec4],
        accept: bool,
    ) -> std::rc::Rc<std::cell::RefCell<Vec<(u32, u32)>>> {
        let mut script: std::collections::VecDeque<Vec4> = script.iter().copied().collect();
        let seeds = std::rc::Rc::<std::cell::RefCell<Vec<(u32, u32)>>>::default();
        let sink = std::rc::Rc::clone(&seeds);
        e.register(SHAPE_BOUNDS, |e, a| {
            store_vec4(e, a[1], [0.0; 4]);
            store_vec4(e, a[1] + 0x10, [2.0, 2.0, 2.0, 0.0]);
            Ret::default()
        });
        e.register_double(RANDOM_VECTOR, move |e, a| {
            sink.borrow_mut()
                .push((e.mem.u32(a[0]), e.mem.u32(a[0] + 4)));
            let next = script.pop_front().unwrap_or([0.5, 0.5, 0.5, 0.0]);
            store_vec4(e, a[1], next);
            Ret::default()
        });
        e.register_double(SHAPE_POINT_QUERY, move |e, a| {
            e.mem.set_u8(a[3], u8::from(accept));
            Ret::default()
        });
        seeds
    }

    const ALLOCATOR_FREE: u32 = 0x4400_8102;

    type CallLog = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;

    fn grow_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let data = e.mem.alloc(capacity * element);
        let old = e.mem.u32(array);
        for i in 0..e.mem.u32(array + 4) * element {
            let byte = e.mem.u8(old + i);
            e.mem.set_u8(data + i, byte);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn the_relaxation_without_iterations_only_samples_the_shape() {
        Diff::new(entry!(0x00de_df10, hkgeometryprocessing_service::the_relaxation_without_iterations_only_samples_the_shape(u32, i32, u32, i32, u32, u32) -> bool)).goes_by_address(&[0x00de_dbb0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let _log = relaxation_doubles(e);
        let _seeds = sampling_doubles(
            e,
            &[[0.25, 0.5, 0.5, 0.0], [0.75, 0.25, 0.25, 0.0]],
            true,
        );
        let points = point_array(e, 8);
args![0x7000u32, 2u32, points, 0u32, 0x1234u32+case.word(0), 0u32].to_vec()
}).goes_by_address(&[0x00ec_658f, 0x00e1_b750, 0x00e1_ce10, 0x00e1_1e10, 0x00e1_5e50, 0x00e1_8a50])
.run().assert_same();
    }
}
mod hkgsk_simplex_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgsk_simplex_contacts;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_gsk_process_edge_triangle() {
        Diff::new(entry!(0x00e4_bbe0, hkgsk_simplex_contacts::hk_gsk_process_edge_triangle(u32, u32, u32, u32, u32, u8, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let object = e.mem.alloc(0x140);
                e.mem.set_f32(0x0101_41cc, 0.0001);
                let a = e.mem.alloc(128);
                let b = e.mem.alloc(128);
                let out_a = e.mem.alloc(4);
                let out_b = e.mem.alloc(4);
                for offset in [0, 16] {
                    e.mem.set_f32(a + offset, 0.5);
                    e.mem.set_f32(a + offset + 4, 0.5);
                }
                e.mem.set_f32(a + 8, 1.0);
                e.mem.set_f32(a + 24, -1.0);
                e.mem.set_f32(b + 16, 2.0);
                e.mem.set_f32(b + 36, 2.0);
                e.mem.set_f32(object + 0x128, 1.0);
                args![object, a, b, out_a, out_b, 0u8, 0x99u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_gsk_handle_penetration() {
        Diff::new(entry!(0x00e4_c230, hkgsk_simplex_contacts::hk_gsk_handle_penetration(u32, u32, u32, u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let object = e.mem.alloc(0x140);
                e.mem.set_f32(0x0101_41cc, 0.0001);
                let matrix = e.mem.alloc(64);
                let count_a = e.mem.alloc(4);
                let count_b = e.mem.alloc(4);
                let direction = e.mem.alloc(16);
                e.mem.set_f32(direction, 1.0);
                e.mem.set_u32(count_a, 2);
                e.mem.set_u32(count_b, 3);
                for i in 0..4 {
                    e.mem.set_f32(matrix + i * 20, 1.0);
                }
                e.register_double(0x00e6_3770, |_, _| Ret {
                    eax: 5,
                    ..Ret::default()
                });
                e.register_double(0x00e6_2740, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![object, 0x1111u32+case.word(0), 0x2222u32, matrix, count_a, count_b, direction].to_vec()
            })
            .goes_by_address(&[0x00e6_2740]).goes_by_address(&[0x00e6_3770])
            .run()
            .assert_same();
    }
}
mod hkgeometryprocessing_triangle {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_and_allocators::hkgeometryprocessing_triangle;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const BLEND_SCALAR: u32 = 0x0101_6248;

    const EDGE_SUM_THRESHOLD: u32 = 0x0104_da4c;

    const HALF_PI_DOUBLE: u32 = 0x0103_0f38;

    const HALVES: u32 = 0x010c_71d0;

    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;

    pub(crate) const ONES: u32 = 0x010e_c7f0;

    const QUARTER_SCALAR: u32 = 0x0101_622c;

    const THIRD_SCALAR: u32 = 0x0106_c2e0;

    const THREE_DOUBLE: u32 = 0x0102_1928;

    const TWO_DOUBLE: u32 = 0x0101_1590;

    pub(crate) type Vec4 = [f32; 4];

    const X87_COS: u32 = 0x00ec_9f70;

    const X87_SIN: u32 = 0x00ec_a0a0;

    pub(crate) const X87_SQRT: u32 = 0x00ec_6040;

    pub(crate) use super::hkgeometryprocessing_dispatch::store_vec4;

    fn float_setup(e: &mut Engine) {
        constants(e);
        x87_function_doubles(e);
    }

    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }

    fn constants(e: &mut Engine) {
        for page in [
            0x010c_7000,
            0x0101_7000,
            0x0101_1000,
            0x0101_6000,
            0x010e_c000,
            0x0106_c000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.write(HALVES, &[0, 0, 0, 0x3f].repeat(4));
        e.mem.write(ABS_MASK, &[0xff, 0xff, 0xff, 0x7f].repeat(4));
        e.mem.write(ONES, &[0, 0, 0x80, 0x3f].repeat(4));
        e.mem.set_f32(BLEND_SCALAR, 0.25);
        e.mem.set_f32(THIRD_SCALAR, 0.5);
        e.mem.set_f32(QUARTER_SCALAR, 0.25);
    }

    fn x87_function_doubles(e: &mut Engine) {
        for page in [0x0102_1000, 0x0103_0000, 0x0101_2000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f64(TWO_DOUBLE, 2.0);
        e.mem.set_f64(THREE_DOUBLE, 3.0);
        e.mem
            .set_f64(HALF_PI_DOUBLE, f64::from_bits(0x3ff9_21fb_6000_0000));
        e.mem.set_f32(MINUS_ONE_FLOAT, -1.0);
        for (address, function) in [
            (X87_SQRT, f64::sqrt as fn(f64) -> f64),
            (X87_COS, f64::cos),
            (X87_SIN, f64::sin),
        ] {
            e.register_double(address, move |_, a| Ret {
                st0: function(f64_argument(a)),
                ..Ret::default()
            });
        }
    }

    fn f64_argument(a: &[u32]) -> f64 {
        f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
    }

    fn triangle(e: &mut Engine, corners: [[f32; 3]; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (i, p) in corners.iter().enumerate() {
            store_vec4(e, at + 0x10 * i as u32, [p[0], p[1], p[2], 0.0]);
        }
        at
    }

    #[test]
    fn triangle_quality() {
        Diff::new(entry!(0x00de_a980, hkgeometryprocessing_triangle::triangle_quality(u32, u32, u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                float_setup(e);
                e.map(0x0104_d000, 0x1000);
                e.mem.set_f32(EDGE_SUM_THRESHOLD, 0.0);
                let a = vector(e, [0.0; 4]);
                let b = vector(e, [3.0, 0.0, 0.0, 0.0]);
                let c = vector(e, [0.0, 4.0+case.word(0) as f32, 0.0, 0.0]);

                args![a, b, c].to_vec()
            })
            .goes_by_address(&[0x00ec_6040])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_geometry_processing_check_triangles_intersection() {
        Diff::new(entry!(0x00de_ab10, hkgeometryprocessing_triangle::hk_geometry_processing_check_triangles_intersection(u32, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let a = triangle(e, [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]]);
                let b = triangle(e, [[0.5, 0.5, -1.0], [0.5, 0.5, 1.0], [1.0+case.word(0) as f32, 1.0, 0.0]]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
