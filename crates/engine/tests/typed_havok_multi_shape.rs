//! Differential fixtures for multi-shape collisions and simulation.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn check_ray_distance(e: &engine_core::Engine, contact: u32) {
    // Hardware x87 results for (0.1f - 1) * 10 + 9.
    let expected = match engine_core::x87::control_word() {
        0x007f => 0,
        0x027f => 0x3280_0000,
        0x047f => 0xb580_0000,
        0x087f | 0x0c7f => 0x3580_0000,
        word => panic!("unexpected control word {word:04x}"),
    };
    assert_eq!(e.mem.u32(contact + 0x1c), expected);
}

mod hkpmultisphereshape_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultisphereshape_callback;
    use engine_typed::havok::HAVOK;
    const BOUND_MAX_START: u32 = 0x0104_e148;

    const BOUND_MIN_START: u32 = 0x0104_da48;

    const FOUR: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_1588;

    const ONES: u32 = 0x010e_c7f0;

    const OUT_HIT_FRACTION: u32 = 0x10;

    const OUT_SHAPE_KEY_INDEX: u32 = 0x40;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn hits(e: &mut Engine, fractions: &[f32], indices: &[u32]) -> (Ptr, Ptr, Ptr) {
        let spheres = e.mem.alloc(0x40);
        store_vec(e, spheres, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, spheres + 0x10, [0.0, 2.0, 0.0, 2.0]);
        let fraction_array = e.mem.alloc(0x20);
        let index_array = e.mem.alloc(0x20);
        for (i, f) in fractions.iter().enumerate() {
            e.mem.set_f32(fraction_array + 4 * i as u32, *f);
        }
        for (i, v) in indices.iter().enumerate() {
            e.mem.set_u32(index_array + 4 * i as u32, *v);
        }
        (
            Ptr::new(spheres),
            Ptr::new(fraction_array),
            Ptr::new(index_array),
        )
    }

    fn ray(e: &mut Engine, from: Vec4, to: Vec4) -> Ptr {
        let input = e.mem.alloc(0x20);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        Ptr::new(input)
    }

    #[test]
    fn best_hit_picks_the_smallest_fraction_below_the_output() {
        Diff::new(entry!(
            0x00d2_a610,
            hkpmultisphereshape_callback::best_hit_picks_the_smallest_fraction_below_the_output(Ptr, Ptr, Ptr, Ptr, i32, Ptr) -> i32
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                store_vec(e, ONES, [1.0; 4]);
                e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
                e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
                e.set_global(FOUR, 4.0f64);
                e.set_global(HALF, 0.5f64);

                let (spheres, fractions, indices) = hits(e, &[0.6, 0.25, 0.25, 0.9], &[1, 0, 1, 0]);
                let input = ray(e, [0.0, 0.0, 0.0, 0.0], [0.0, 4.0, 0.0, 0.0]);
                let output = e.mem.alloc(0x50);
                e.mem.set_f32(
                    output + OUT_HIT_FRACTION,
                    if case.word(0) == 0 { 0.8 } else { 0.1 },
                );
                e.mem.set_u32(output + OUT_SHAPE_KEY_INDEX, 2);
                args![output, spheres, fractions, indices, 4i32, input].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmultithreadedsimulation_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultithreadedsimulation_dispatch;
    const CONTINUOUS_CONSTRUCT: u32 = 0x00d0_d020;

    const CRITICAL_SECTION_CONSTRUCT: u32 = 0x00cf_6da0;

    const ENABLE_MULTITHREADING: u32 = 0x00d9_7070;

    const MULTITHREAD_CONFIG_CONSTRUCT: u32 = 0x00c9_0f30;

    const SIM_IN_STEP: u32 = 0x68;

    const SIM_WORLD: u32 = 0x0c;

    #[test]
    fn hkp_multi_threaded_simulation_construct() {
        Diff::new(entry!(
            0x00d0_2c80,
            hkpmultithreadedsimulation_dispatch::hkp_multi_threaded_simulation_construct(Ptr, u32) -> Ptr
        ))
            .goes_by_address(&[0x00d0_d020, 0x00cf_6da0, 0x00c9_0f30, 0x00d9_7070])
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let world = e.mem.alloc(0x100);
                let table = e.mem.alloc(0x100);
                let broad_phase = e.mem.alloc(0x10);
                e.mem.set_u32(world + 0x64, table);
                e.mem.set_u32(world + 0x58, broad_phase);
                e.register_double(CONTINUOUS_CONSTRUCT, |e, a| {
                    e.mem.set_u32(a[0] + SIM_WORLD, a[1]);
                    Ret::default()
                });
                for address in [
                    CRITICAL_SECTION_CONSTRUCT,
                    MULTITHREAD_CONFIG_CONSTRUCT,
                    ENABLE_MULTITHREADING,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                let sim = e.mem.alloc(0x180);
                e.mem.set_u8(sim + SIM_IN_STEP, case.word(0) as u8);

                args![sim, world].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmultirayconvexagent_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultirayconvexagent_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const DOUBLE_ONE: u32 = 0x0101_2070;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_MASK: u32 = 0x010c_4c00;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, at: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    const BODY_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];

    const CAST: u32 = 0x0900_0010;

    type Hit = (Vec4, f32);

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const RELATIVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];

    struct Rig {
        log: Log,
    }

    fn store_columns(e: &mut Engine, at: u32, columns: [Vec4; 4]) {
        for (i, column) in columns.into_iter().enumerate() {
            store_vec(e, at + 0x10 * i as u32, column);
        }
    }

    #[test]
    fn the_constructor_makes_an_id_per_ray_and_grows_the_array_when_needed() {
        Diff::new(entry!(
            0x00d3_76b0,
            hkpmultirayconvexagent_geometry::the_constructor_makes_an_id_per_ray_and_grows_the_array_when_needed(Ptr, Ptr, u32, u32, u32) -> Ptr
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, case| {
                let cases = [
                    (0u32, None),
                    (3, None),
                    (4, None),
                    (6, Some(8u32)),
                    (8, Some(8)),
                    (9, Some(9)),
                ];
                let (count, _requested) = cases[case.word(0) as usize];

                e.map(0x0100_0000, 0x0030_0000);
                store_vec(e, ONES, [1.0; 4]);
                for (lane, word) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(SIGN_MASK + 4 * lane as u32, word);
                }
                e.mem.set_f64(DOUBLE_ONE, 1.0);
                e.mem.set_u32(NEARLY_FLOAT_MAX, 0x7f7f_ffee);
                let timer = e.mem.alloc(0x20);
                let timer_records = e.mem.alloc(0x60);
                e.mem.set_u32(timer + 4, timer_records);
                e.mem.set_u32(timer + 0xc, timer_records + 0x60);
                e.set_global(MONITOR_SLOT, 7u32);
                e.register_double(TLS_GET_VALUE, move |_, a| {
                    assert_eq!(a, [7]);
                    Ret {
                        eax: timer,
                        ..Ret::default()
                    }
                });
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&log);
                e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
                    sink.borrow_mut()
                        .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
                    store_columns(e, a[0], RELATIVE);
                    Ret::default()
                });
                let seen = std::cell::Cell::new(0usize);
                let script: Rc<RefCell<Vec<Option<Hit>>>> = Rc::new(RefCell::new(Vec::new()));
                let plan = Rc::clone(&script);
                e.register_double(CAST, move |e, a| {
                    let index = seen.get();
                    seen.set(index + 1);
                    match plan.borrow().get(index).copied().flatten() {
                        Some((normal, fraction)) => {
                            e.mem.set_u8(a[1], 1);
                            store_vec(e, a[3], normal);
                            e.mem.set_f32(a[3] + 0x10, fraction);
                        }
                        None => e.mem.set_u8(a[1], 0),
                    }
                    Ret::default()
                });
                let transform_a = e.mem.alloc(0x40);
                let transform_b = e.mem.alloc(0x40);
                store_columns(e, transform_b, BODY_B);
                let r = Rig { log };
                let allocator = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&r.log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    let block = e.mem.alloc(a[2] * a[3]);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let shape = e.mem.alloc(0x40);
                let data = e.mem.alloc(32 * count + 32);
                e.mem.set_u32(shape + 0x10, data);
                e.mem.set_u32(shape + 0x14, count);
                let body = e.mem.alloc(16);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(body + 8, transform_a);

                let this = e.mem.alloc(0x40);
                args![this, body, 1u32, 2u32, 0x1234u32 + case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
            .run()
            .assert_same();
    }
}
mod hkpmultisphereagent_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultisphereagent_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FAKE_CREATE: u32 = 0x7000_0200;

    #[test]
    fn hkp_multi_sphere_agent_construct() {
        Diff::new(entry!(
            0x00d4_4b00,
            hkpmultisphereagent_geometry::hkp_multi_sphere_agent_construct(Ptr, u32, u32, u32, u32) -> Ptr
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                fn store_vec(e: &mut Engine, p: u32, v: [f32; 4]) {
                    for (i, x) in (0..4u32).zip(v) {
                        e.mem.set_f32(p + 4 * i, x);
                    }
                }
                let dispatcher = e.mem.alloc(0x1000);
                e.mem.set_u32(dispatcher + 0x9a0, FAKE_CREATE);
                let router = e.mem.alloc(32);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(0x00cd_8160, |e, a| {
                    e.mem.set_u32(a[0] + 12, 1);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register_double(0x00d4_31b0, |e, a| {
                    let data = e.mem.bytes(a[1], 0x60);
                    e.mem.write(a[0], &data);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let shape = e.mem.alloc(0x60);
                e.mem.set_u32(shape + 0x10, 2);
                store_vec(e, shape + 0x20, [1.0, 2.0, 3.0, 0.5]);
                store_vec(e, shape + 0x30, [4.0, 5.0, 6.0, 0.75]);
                let motion = e.mem.alloc(0xb0);
                store_vec(e, motion, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, motion + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, motion + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, motion + 0x30, [10.0, 20.0, 30.0, 1.0]);
                store_vec(e, motion + 0x40, [11.0, 21.0, 31.0, 1.0]);
                store_vec(
                    e,
                    motion + 0x50,
                    [12.0 + case.word(0) as f32, 22.0, 32.0, 1.0],
                );
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, shape);
                e.mem.set_u32(body_a + 8, motion);
                let shape_b = e.mem.alloc(0x20);
                e.mem.set_u32(shape_b + 0xc, 3);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, shape_b);
                let input = e.mem.alloc(0x20);
                e.mem.set_u32(input, dispatcher);
                let mgr = 0x4321u32;
                let created = Rc::new(RefCell::new(0u32));
                let counter = Rc::clone(&created);
                e.register_double(FAKE_CREATE, move |_, _| {
                    *counter.borrow_mut() += 1;
                    Ret {
                        eax: 0x7100_0000 + *counter.borrow(),
                        ..Ret::default()
                    }
                });
                let me = e.mem.alloc(0x40);
                args![me, body_a, body_b, input, mgr].to_vec()
            })
            .goes_by_address(&[0x00cd_8160, 0x00c8_5750, 0x00d4_31b0])
            .run()
            .assert_same();
    }
}
mod hkpmultisphereshape_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultisphereshape_geometry;
    use engine_typed::havok::records::HkpMultiSphereShape;
    use engine_typed::havok::HAVOK;
    const BOUND_MAX_START: u32 = 0x0104_e148;

    const BOUND_MIN_START: u32 = 0x0104_da48;

    const FOUR: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_1588;

    const ONES: u32 = 0x010e_c7f0;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const SPHERES: u32 = 0x20;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }

    fn ray(e: &mut Engine, from: Vec4, to: Vec4) -> Ptr {
        let input = e.mem.alloc(0x20);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        Ptr::new(input)
    }

    fn shape(e: &mut Engine, spheres: &[Vec4]) -> Ptr<HkpMultiSphereShape> {
        let this = e.new_object::<HkpMultiSphereShape>();
        e.set(
            this,
            HkpMultiSphereShape::m_numSpheres,
            spheres.len() as i32,
        );
        for (i, sphere) in spheres.iter().enumerate() {
            store_vec(e, this.addr() + SPHERES + 0x10 * i as u32, *sphere);
        }
        this
    }

    #[test]
    fn internal_records_the_hit_spheres_with_their_fractions() {
        Diff::new(entry!(
            0x00d2_a960,
            hkpmultisphereshape_geometry::internal_records_the_hit_spheres_with_their_fractions(Ptr, Ptr, Ptr, i32, Ptr) -> i32
        ))
            .family(&HAVOK)
            .goes_by_address(&[0x00ec_6040, 0x00ed_2808, 0x00ed_2795])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                store_vec(e, ONES, [1.0; 4]);
                e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
                e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
                e.set_global(FOUR, 4.0f64);
                e.set_global(HALF, 0.5f64);

                let spheres = [
                    [0.0, 0.0, 0.0, 1.0],
                    [0.0, 3.0, 0.0, 1.0],
                    [5.0 - 5.0 * case.word(0) as f32, 0.0, 0.0, 1.0],
                ];
                let (spheres, from, to) = (&spheres, [0.0, -5.0, 0.0, 0.0], [0.0, 5.0, 0.0, 0.0]);

                let _stream = profile_stream(e);
                let this = shape(e, spheres);
                let input = ray(e, from, to);
                let indices = e.mem.alloc(0x20);
                let fractions = e.mem.alloc(0x20);
                args![
                    indices,
                    input,
                    this.addr() + SPHERES,
                    spheres.len() as i32,
                    fractions
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmultithreadedsimulation_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultithreadedsimulation_geometry;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CONSTRAINT_QUERY_SET: u32 = 0x00cf_a6e0;

    const CONTINUOUS_PROCESS_ENTRIES: u32 = 0x00d0_c9c0;

    const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b90;

    const JOB_QUEUE_PROCESS_ALL: u32 = 0x00d0_51b0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const POST_COLLIDE_JOB: u32 = 0x00d9_31a0;

    const SECTOR_HEADER_ALLOCATE: u32 = 0x00d9_6530;

    const SIM_JOB_QUEUE: u32 = 0xc0;

    const SIM_WORLD: u32 = 0x0c;

    fn island_records(j: &mut Jobs<'_>) -> (u32, [u32; 2]) {
        let e = &mut j.r.e;
        let first = e.mem.alloc(0x40);
        e.mem.set_u16(first + 0x20, 0x5555);
        let third = e.mem.alloc(0x40);
        e.mem.set_u16(third + 0x20, 0x6666);
        let records = e.mem.alloc(0x60);
        for (index, (island, count, start)) in [(first, 3u32, 0u32), (0x22, 4, 3), (third, 0, 7)]
            .into_iter()
            .enumerate()
        {
            let at = records + 0x18 * index as u32;
            e.mem.set_u32(at, island);
            e.mem.set_u32(at + 4, count);
            e.mem.set_u32(at + 8, start);
        }
        e.mem.set_u32(j.r.world + 0x20, 0x22);
        (records, [first, third])
    }

    fn jobs_rig<'a>(e: &'a mut Engine) -> Jobs<'a> {
        let mut r = rig(e);
        let (sim, world) = (r.sim, r.world);
        let queue = r.e.mem.alloc(0x10);
        let integrator = r.e.mem.alloc(0x80);
        let input = r.e.mem.alloc(0x70);
        let owner = r.e.mem.alloc(0x40);
        let query = r.e.mem.alloc(8);
        let e = &mut r.e;
        e.mem.set_u32(sim + SIM_JOB_QUEUE, queue);
        e.mem.set_u32(world + 0xec, 4);
        e.mem.set_u32(world + 0xe8, 8);
        e.mem.set_u32(world + 0x74, 0x4321);
        e.mem.set_u32(world + 0x78, integrator);
        e.mem.set_u32(world + 0x1b8, query);
        e.mem.set_u32(integrator, 0x1357);
        e.mem.set_f32(integrator + 8, 0.25);
        for lane in 0..4 {
            e.mem.set_u32(input + 0x50 + 4 * lane, 1 + lane);
        }
        e.mem.set_u16(owner + 0x20, 0x1234);
        answer(e, SECTOR_HEADER_ALLOCATE, 0xaaaa_0000);
        snapshots(e, JOB_QUEUE_ADD_JOB, 1, 0x44);
        let posts: Snapshots = Rc::default();
        let states: Snapshots = Rc::default();
        let (post_sink, state_sink) = (Rc::clone(&posts), Rc::clone(&states));
        e.register_double(POST_COLLIDE_JOB, move |e, a| {
            state_sink.borrow_mut().push(e.mem.bytes(a[0], 0x120));
            post_sink.borrow_mut().push(e.mem.bytes(a[2], 0x30));
            e.mem.set_u32(a[0] + 0xf4, 0xbbbb_0000);
            Ret::default()
        });
        plain(
            e,
            &[
                JOB_QUEUE_PROCESS_ALL,
                CONSTRAINT_QUERY_SET,
                CONTINUOUS_PROCESS_ENTRIES,
            ],
        );
        Jobs {
            r,
            queue,
            input,
            owner,
        }
    }

    struct Jobs<'a> {
        r: Rig<'a>,
        queue: u32,
        input: u32,
        owner: u32,
    }

    type Snapshots = Rc<RefCell<Vec<Vec<u8>>>>;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn plain(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }

    fn rig<'a>(e: &'a mut Engine) -> Rig<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let stack_top = e.mem.alloc(0x4000);
        let router = e.mem.alloc(0x40);
        e.mem.set_u32(router, stack_top);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        plain(e, &[FREE_BLOCK, FREE_ARRAY]);
        let stream = e.mem.alloc(0x200);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let world = e.mem.alloc(0x400);
        let sim = e.mem.alloc(0x200);
        e.mem.set_u32(sim + SIM_WORLD, world);
        Rig {
            e,
            sim,
            world,

            allocator,
            stack_top,
        }
    }

    fn snapshots(e: &mut Engine, address: u32, arg: usize, len: u32) -> Snapshots {
        let seen: Snapshots = Rc::default();
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            sink.borrow_mut().push(e.mem.bytes(a[arg], len));
            Ret::default()
        });
        seen
    }

    const FREE_ARRAY: u32 = 0x0900_0802;

    const FREE_BLOCK: u32 = 0x0900_0801;

    struct Rig<'a> {
        e: &'a mut Engine,
        sim: u32,
        world: u32,

        allocator: u32,
        stack_top: u32,
    }

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const GET_COLLISION_ENTRIES_SORTED: u32 = 0x00d0_8260;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_CLEAR_UNCONFIRMED: u32 = 0x00cb_1a60;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    fn psi_rig<'a>(e: &'a mut Engine) -> Psi<'a> {
        let mut r = rig(e);
        let world = r.world;
        let e = &mut r.e;
        e.map(0x0400_0000, 0x1000);
        e.map(0x0410_0000, 0x1000);
        e.map(0x0420_0000, 0x1000);
        e.map(0x0430_0000, 0x1000);
        e.mem.set_u32(0x0430_0000 + 0xcc, 0x200);
        let table = e.mem.alloc(0x2000);
        e.mem.set_u32(world + 0x80, table);

        e.mem.set_u32(table + 0x1c30 + 0x40, 1);
        e.mem.set_u8(table + 0x1c34 + 0x40, 1);
        e.mem.set_u32(table + 0x1c30 + 0x80, 1);
        let first = e.mem.alloc(0x200);
        e.mem.set_u32(first + 0xcc, 0x100);
        let second = 0x0400_0000u32;
        e.mem.set_u8(second + 0xe8, 5);
        e.mem.set_u32(second + 0xcc, 0x999);
        let entry = |e: &mut Engine, kind: u8| {
            let entry = e.mem.alloc(0x40);
            e.mem.set_u8(entry + 0xc, kind);
            entry
        };
        let items = [
            entry(e, 0),
            entry(e, 1),
            entry(e, 2),
            entry(e, 0),
            entry(e, 0),
        ];
        e.mem.set_u32(items[4] + 0x14, 0x0410_0000);
        e.mem.set_u32(items[4] + 0x10, 0x0420_0000);
        let blocks = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
        for (index, item) in items[..4].iter().enumerate() {
            e.mem.set_u32(blocks[0] + 8 * index as u32, *item);
        }
        e.mem.set_u32(blocks[1], items[4]);
        let slots = e.mem.alloc(0x40);
        for slot in 0..4 {
            e.mem.set_u32(slots + 8 * slot, 0xffff_ffff);
        }
        e.mem.set_u32(slots + 8, 5);
        e.mem.set_u32(slots + 12, first);
        e.mem.set_u32(slots + 24, 6);
        e.mem.set_u32(slots + 28, second);
        let entities = e.mem.alloc(0x10);
        e.mem.set_u32(entities, slots);
        e.mem.set_u32(entities + 4, 2);
        e.mem.set_u32(entities + 8, 3);
        let used = Rc::new(Cell::new(0usize));
        let fills = [(blocks[0], 4u32), (blocks[1], 1)];
        e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
            let (block, count) = fills[used.get()];
            used.set(used.get() + 1);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 4, count);
            e.mem.set_u32(a[1] + 8, count);
            Ret::default()
        });
        let present = items[3];
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: u32::from(a[1] == present),
            ..Ret::default()
        });
        let grown: Rc<RefCell<Vec<u32>>> = Rc::default();
        let sink = Rc::clone(&grown);
        e.register_double(ARRAY_GROW, move |e, a| {
            let data = e.mem.alloc(a[2] * 4);
            sink.borrow_mut().push(data);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
        plain(
            e,
            &[
                MAP_RESERVE,
                MAP_INSERT,
                MAP_CLEAR_UNCONFIRMED,
                MAP_CLEAR_AND_DEALLOCATE,
                RELEASE_REFERENCE,
                0x00a2_9680,
                CONTINUOUS_PROCESS_ENTRIES,
                0x00c9_1120,
                0x00c9_1140,
            ],
        );
        Psi { r, entities }
    }

    struct Psi<'a> {
        r: Rig<'a>,
        entities: u32,
    }

    #[test]
    fn process_agent_nn_entries_from_multiple_islands() {
        Diff::new(entry!(
            0x00d0_2930,
            hkpmultithreadedsimulation_geometry::process_agent_nn_entries_from_multiple_islands(
                Ptr, u32, i32, u32, i32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let mut j = jobs_rig(e);
            let (sim, world, _queue, input) = (j.r.sim, j.r.world, j.queue, j.input);
            let (records, [_first, _]) = island_records(&mut j);
            j.r.e.mem.set_u32(world + 0xec, 2);
            j.r.e.mem.set_u32(world + 0xe8, 2);
            let _top = j.r.stack_top;
            let base = 0x2000_0000u32;
            args![
                sim,
                base,
                10u32,
                records,
                3u32 - case.word(0),
                input,
                0x1ffu32
            ]
            .to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00d9_6530,
            0x00d0_4b90,
            0x00d0_51b0,
            0x00cf_a7d0,
            0x00cf_a6e0,
            0x00d9_31a0,
            0x00d0_c9c0,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn process_agent_nn_entries() {
        Diff::new(entry!(
            0x00d0_3030,
            hkpmultithreadedsimulation_geometry::process_agent_nn_entries(
                Ptr, u32, i32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let j = jobs_rig(e);
            let (sim, _world, _queue, input, owner) =
                (j.r.sim, j.r.world, j.queue, j.input, j.owner);
            args![
                sim,
                0x1000_0000u32,
                20u32 + case.word(0),
                input,
                owner,
                0x1ffu32
            ]
            .to_vec()
        })
        .goes_by_address(&[
            0x00d9_6530,
            0x00d0_4b90,
            0x00d0_51b0,
            0x00cf_a7d0,
            0x00cf_a6e0,
            0x00d9_31a0,
            0x00c8_5750,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn collide_entities_needing_psi_collision_detection_narrow_phase_toi_only() {
        Diff::new(entry!(
            0x00d0_3c20,
            hkpmultithreadedsimulation_geometry::collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(Ptr, u32, u32)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let p = psi_rig(e);
                let (sim, world, _top, _allocator) =
                    (p.r.sim, p.r.world, p.r.stack_top, p.r.allocator);
                let _first = p.r.e.mem.u32(p.r.e.mem.u32(p.entities) + 12);
                let _second = 0x0400_0000u32;
                let integrator = p.r.e.mem.alloc(0x80);
                p.r.e.mem.set_u32(world + 0x78, integrator);
                p.r.e.mem.set_u32(world + 0x8c, 1);
                p.r.e.mem.set_u32(world + 0xa4, 1);
                p.r.e.mem.set_u32(world + 0x90, case.word(0));
                args![sim, 0u32, p.entities].to_vec()
            })
            .goes_by_address(&[
                0x00a2_9680,
                0x00c8_5750,
                0x00cb_1fe0,
                0x00d0_8260,
                0x00cb_1930,
                0x00c9_0940,
                0x00cb_1a60,
                0x00d0_2930,
                0x00c9_1120,
                0x00c9_1140,
                0x00cb_1a90,
            ])
            .goes_by_address(&[0x00cb_1870])
            .run()
            .assert_same();
    }
}
mod hkpmultisphereshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultisphereshape_object;
    use engine_typed::havok::records::HkpMultiSphereShape;
    use engine_typed::havok::HAVOK;
    const BOUND_MAX_START: u32 = 0x0104_e148;

    const BOUND_MIN_START: u32 = 0x0104_da48;

    const FOUR: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_1588;

    const ONES: u32 = 0x010e_c7f0;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const SPHERES: u32 = 0x20;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }

    fn ray(e: &mut Engine, from: Vec4, to: Vec4) -> Ptr {
        let input = e.mem.alloc(0x20);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        Ptr::new(input)
    }

    fn shape(e: &mut Engine, spheres: &[Vec4]) -> Ptr<HkpMultiSphereShape> {
        let this = e.new_object::<HkpMultiSphereShape>();
        e.set(
            this,
            HkpMultiSphereShape::m_numSpheres,
            spheres.len() as i32,
        );
        for (i, sphere) in spheres.iter().enumerate() {
            store_vec(e, this.addr() + SPHERES + 0x10 * i as u32, *sphere);
        }
        this
    }

    #[test]
    fn hkp_multi_sphere_shape_cast_ray_with_collector_impl() {
        Diff::new(entry!(
            0x00d2_abe0,
            hkpmultisphereshape_object::hkp_multi_sphere_shape_cast_ray_with_collector_impl(
                Ptr<HkpMultiSphereShape>,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            store_vec(e, ONES, [1.0; 4]);
            e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
            e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
            e.set_global(FOUR, 4.0f64);
            e.set_global(HALF, 0.5f64);

            profile_stream(e);
            let this = shape(e, &[[9.0, 0.0, 0.0, 1.0]]);
            let input = ray(
                e,
                [case.word(0) as f32 * 10., -5.0, 0.0, 0.0],
                [0.0, 5.0, 0.0, 0.0],
            );

            args![this, input, 0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkppaircollisionfilter_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkppaircollisionfilter_query;
    const MAP: u32 = 0x30;

    const MAP_FIND_KEY: u32 = 0x00cb_1c60;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ALLOCATOR: u32 = 0x0030_2000;

    const ROUTER: u32 = 0x0030_1000;

    #[test]
    fn looking_up_a_pair_compares_the_index_with_the_highest_one() {
        Diff::new(entry!(
            0x00de_f3d0,
            hkppaircollisionfilter_query::looking_up_a_pair_compares_the_index_with_the_highest_one(Ptr, u32, u32, u32) -> u32
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
            .setup(|e, case| {
                e.map(ROUTER, 0x20);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });

                let filter = e.mem.alloc(0x60);
                let out = e.mem.alloc(4);
                e.mem.set_u32(filter + MAP + 8, 7);
                let (index, a, b) = [
                    (7u32, 10u32, 20u32),
                    (8, 10, 20),
                    (0, 10, 20),
                    (0xffff_ffff, 10, 20),
                    (8, 0, 20),
                    (8, 10, 0),
                    (8, 20, 10),
                    (8, 0x8000_0001, 5),
                ][case.word(0) as usize];
                e.register_double(MAP_FIND_KEY, move |_, _| Ret {
                    eax: index,
                    ..Ret::default()
                });
                e.mem.set_u8(out, 9);

                args![filter, out, a, b].to_vec()
            })
            .goes_by_address(&[0x00cb_1c60])
            .run()
            .assert_same();
    }
}
mod hkpmultirayconvexagent_ray_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultirayconvexagent_ray_contacts;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_multi_ray_convex_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_78e0,
            hkpmultirayconvexagent_ray_contacts::hkp_multi_ray_convex_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .control_words(super::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x0101_2070, 1.0);
            for lane in 0..4 {
                e.mem.set_f32(0x010e_c7f0 + 4 * lane, 1.0);
            }
            let stream = e.mem.alloc(32);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            let agent = e.mem.alloc(0x200);
            let a = e.mem.alloc(32);
            let b = e.mem.alloc(32);
            let input = e.mem.alloc(0x100);
            let output = e.mem.alloc(0x3100);
            let first = e.mem.alloc(0x200);
            let second = e.mem.alloc(0x100);
            let transform = e.mem.alloc(64);
            for i in 0..3 {
                e.mem.set_f32(transform + i * 20, 1.0);
            }
            e.mem.set_u32(a, first);
            e.mem.set_u32(b, second);
            e.mem.set_u32(a + 8, transform);
            e.mem.set_u32(b + 8, transform);
            let rays = e.mem.alloc(32);
            let ids = e.mem.alloc(4);
            let table = e.mem.alloc(48);
            let owner = e.mem.alloc(8);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(agent + 8, owner);
            e.mem.set_u32(agent + 12, ids);
            let hit = case.word(0) >= 2;
            e.mem
                .set_u16(ids, if case.word(0) & 1 == 0 { 7 } else { 0xffff });
            e.mem.set_u32(output, output + 0x10);
            e.mem.set_f32(first + 0x1c, 9.0);
            e.mem.set_f32(rays + 12, 10.0);
            e.mem.set_u32(first + 16, rays);
            e.mem.set_u32(first + 20, 1);
            e.mem.set_f32(rays + 16, 4.0);
            e.mem.set_u32(second, table);
            e.mem.set_u32(table + 32, 0x0300_0010);
            e.mem.set_u32(table + 20, 0x0300_0014);
            e.mem.set_u32(table + 12, 0x0300_0018);
            e.register_double(0x0300_0018, |e, a| {
                super::check_ray_distance(e, a[6]);
                11u32.into_ret()
            });
            e.register_double(0x0300_0010, move |e, a| {
                e.mem.set_u8(a[1], u8::from(hit));
                if hit {
                    e.mem.set_f32(a[3] + 16, 0.1);
                }
                Ret::default()
            });
            e.register_double(0x0300_0014, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![agent, a, b, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_7c10,
            hkpmultirayconvexagent_ray_contacts::hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let agent = e.mem.alloc(0x200);
                let a = e.mem.alloc(32);
                let b = e.mem.alloc(32);
                let input = e.mem.alloc(0x100);
                let output = e.mem.alloc(0x3100);
                let first = e.mem.alloc(0x200);
                let second = e.mem.alloc(0x100);
                let transform = e.mem.alloc(64);
                for i in 0..3 {
                    e.mem.set_f32(transform + i * 20, 1.0);
                }
                e.mem.set_u32(a, first);
                e.mem.set_u32(b, second);
                e.mem.set_u32(a + 8, transform);
                e.mem.set_u32(b + 8, transform);
                let rays = e.mem.alloc(32);
                let ids = e.mem.alloc(4);
                let table = e.mem.alloc(48);
                let owner = e.mem.alloc(8);
                e.mem.set_u32(owner, table);
                e.mem.set_u32(agent + 8, owner);
                e.mem.set_u32(agent + 12, ids);
                e.mem
                    .set_u16(ids, if case.word(0) == 0 { 7 } else { 0xffff });
                e.mem.set_u32(first + 16, rays);
                e.mem.set_u32(first + 20, 1);
                e.mem.set_f32(rays + 16, 4.0);
                e.mem.set_u32(second, table);
                e.mem.set_u32(table + 32, 0x0300_0010);
                e.mem.set_u32(table + 20, 0x0300_0014);
                e.register_double(0x0300_0010, |e, a| {
                    e.mem.set_u8(a[1], 0);
                    Ret::default()
                });
                e.register_double(0x0300_0014, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![agent, b, a, input, output].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmultirayshape_ray_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultirayshape_ray_contacts;
    #[test]
    fn initialize_ray_shape() {
        Diff::new(entry!(
            0x00e3_c680,
            hkpmultirayshape_ray_contacts::initialize_ray_shape(Ptr, Ptr, i32, f32) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let shape = e.mem.alloc(48);
            let rays = e.mem.alloc(32);
            e.mem.set_f32(rays + 16, 4.0);
            let router = e.mem.alloc(32);
            let data = e.mem.alloc(64);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00c9_08c0, move |e, a| {
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 2);
                Ret::default()
            });
            args![shape, rays, 1i32, 0.5f32 + case.word(0) as f32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .run()
        .assert_same();
    }
}
mod hkpmultispheretriangleagent_ray_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_multi_sphere_triangle_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_8b00,
            hkpmultispheretriangleagent_ray_contacts::hkp_multi_sphere_triangle_agent_process_collision(Ptr, u32, u32, u32, u32)
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let agent = e.mem.alloc(0x200);
                let a = e.mem.alloc(32);
                let b = e.mem.alloc(32);
                let input = e.mem.alloc(0x100);
                let output = e.mem.alloc(0x3100);
                let first = e.mem.alloc(0x200);
                let second = e.mem.alloc(0x100);
                let transform = e.mem.alloc(64);
                for i in 0..3 {
                    e.mem.set_f32(transform + i * 20, 1.0 + case.word(0) as f32);
                }
                e.mem.set_u32(a, first);
                e.mem.set_u32(b, second);
                e.mem.set_u32(a + 8, transform);
                e.mem.set_u32(b + 8, transform);
                args![agent, a, b, input, output].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn contacts_are_created_retained_rejected_and_removed() {
        Diff::new(entry!(
            0x00d3_8b00,
            hkpmultispheretriangleagent_ray_contacts::hkp_multi_sphere_triangle_agent_process_collision(Ptr, u32, u32, u32, u32)
        ))
            .goes_by_address(&[0x00cd_7850])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let agent = e.mem.alloc(0x200);
                let a = e.mem.alloc(32);
                let b = e.mem.alloc(32);
                let input = e.mem.alloc(0x100);
                let output = e.mem.alloc(0x3100);
                let first = e.mem.alloc(0x200);
                let second = e.mem.alloc(0x100);
                let transform = e.mem.alloc(64);
                for i in 0..3 {
                    e.mem.set_f32(transform + i * 20, 1.0);
                }
                e.mem.set_u32(a, first);
                e.mem.set_u32(b, second);
                e.mem.set_u32(a + 8, transform);
                e.mem.set_u32(b + 8, transform);
                // Sphere zero is out of range. Its ID is stored last.
                e.mem.set_u32(first + 0x10, 2);
                e.mem.set_f32(first + 0x20, 2.0);
                e.mem.set_f32(first + 0x2c, 0.5);
                e.mem.set_f32(first + 0x30, 0.25);
                e.mem.set_f32(first + 0x3c, 0.5);
                e.mem.set_f32(second + 0x10, 0.25);
                e.mem.set_f32(second + 0x30, 1.0);
                e.mem.set_f32(second + 0x44, 1.0);
                e.mem.set_u16(agent + 0x1e, 7);
                e.mem.set_u16(agent + 0x1c, if case.word(0) == 1 { 4 } else { u16::MAX });
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let manager = e.mem.alloc(4);
                let table = e.mem.alloc(0x18);
                e.mem.set_u32(agent + 8, manager);
                e.mem.set_u32(manager, table);
                e.mem.set_u32(table + 0xc, 0x0900_0004);
                e.mem.set_u32(table + 0x14, 0x0900_0008);
                let id = if case.word(0) == 2 { 0xffffu32 } else { 0x1_0009 };
                e.register_double(0x0900_0004, move |_, args| {
                    assert_eq!(args, &[manager, a, b, input, output, 0, output + 0x100]);
                    id.into_ret()
                });
                e.register_double(0x0900_0008, move |_, args| {
                    assert_eq!(args, &[manager, 7, 0x1234]);
                    Ret::default()
                });
                e.register_double(0x00cd_7850, move |e, args| {
                    let distance = e.mem.f32(args[0]);
                    e.mem.set_f32(args[3], 1.0);
                    e.mem.set_f32(args[3] + 0x10, distance);
                    Ret::default()
                });
                args![agent, a, b, input, output].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmultisphereshape_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultisphereshape_record;
    use engine_typed::havok::records::HkpMultiSphereShape;
    use engine_typed::havok::HAVOK;
    const BOUND_MAX_START: u32 = 0x0104_e148;

    const BOUND_MIN_START: u32 = 0x0104_da48;

    const FOUR: u32 = 0x0101_db80;

    const HALF: u32 = 0x0101_1588;

    const ONES: u32 = 0x010e_c7f0;

    const SPHERES: u32 = 0x20;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn shape(e: &mut Engine, spheres: &[Vec4]) -> Ptr<HkpMultiSphereShape> {
        let this = e.new_object::<HkpMultiSphereShape>();
        e.set(
            this,
            HkpMultiSphereShape::m_numSpheres,
            spheres.len() as i32,
        );
        for (i, sphere) in spheres.iter().enumerate() {
            store_vec(e, this.addr() + SPHERES + 0x10 * i as u32, *sphere);
        }
        this
    }

    fn transform(e: &mut Engine) -> Ptr {
        let address = e.mem.alloc(0x40);
        store_vec(e, address, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, address + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, address + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, address + 0x30, [10.0, 20.0, 30.0, 0.0]);
        Ptr::new(address)
    }

    #[test]
    fn hkp_multi_sphere_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00d2_a7c0,
            hkpmultisphereshape_record::hkp_multi_sphere_shape_get_aabb_impl(
                Ptr<HkpMultiSphereShape>,
                Ptr,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            store_vec(e, ONES, [1.0; 4]);
            e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
            e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
            e.set_global(FOUR, 4.0f64);
            e.set_global(HALF, 0.5f64);

            let this = shape(e, &[[1.0, 2.0, 3.0, 1.0], [-1.0, 0.0, 0.0, 2.0]]);
            let matrix = transform(e);
            let out = e.mem.alloc(0x20);
            args![this, matrix, 0.5f32 + case.word(0) as f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmultirayconvexagent_request {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultirayconvexagent_request;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DOUBLE_ONE: u32 = 0x0101_2070;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_MASK: u32 = 0x010c_4c00;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, at: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    const BODY_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];

    const CAST: u32 = 0x0900_0010;

    type Hit = (Vec4, f32);

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const RELATIVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];

    struct Rig<'a> {
        e: &'a mut Engine,

        script: Rc<RefCell<Vec<Option<Hit>>>>,

        transform_a: u32,
        transform_b: u32,
    }

    const TWO_RAYS: [[f32; 8]; 2] = [
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
        [0.0, 0.0, 0.0, 2.0, 1.0, 1.0, 1.0, 2.0],
    ];

    fn collector_with_snapshot(r: &mut Rig<'_>) -> (u32, Words) {
        let seen: Words = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        r.e.register_double(COLLECT, move |e, a| {
            super::check_ray_distance(e, a[1]);
            let mut words = a.to_vec();
            if a.len() == 2 {
                words.extend((0..10).map(|i| e.mem.u32(a[1] + 4 * i)));
            }
            sink.borrow_mut().push(words);
            Ret::default()
        });
        let collector = r.object_with(4, COLLECT);
        (collector, seen)
    }

    fn store_columns(e: &mut Engine, at: u32, columns: [Vec4; 4]) {
        for (i, column) in columns.into_iter().enumerate() {
            store_vec(e, at + 0x10 * i as u32, column);
        }
    }

    const COLLECT: u32 = 0x0900_0020;

    type Words = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn check_closest_points() {
        Diff::new(entry!(
            0x00d3_7280,
            hkpmultirayconvexagent_request::check_closest_points(Ptr, Ptr, u32, Ptr)
        ))
        .control_words(super::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this: &[u32] = &[];

            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            for (lane, word) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(SIGN_MASK + 4 * lane as u32, word);
            }
            e.mem.set_f64(DOUBLE_ONE, 1.0);
            e.mem.set_u32(NEARLY_FLOAT_MAX, 0x7f7f_ffee);
            let timer = e.mem.alloc(0x20);
            let timer_records = e.mem.alloc(0x60);
            e.mem.set_u32(timer + 4, timer_records);
            e.mem.set_u32(timer + 0xc, timer_records);
            e.set_global(MONITOR_SLOT, 7u32);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a, [7]);
                Ret {
                    eax: timer,
                    ..Ret::default()
                }
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
                sink.borrow_mut()
                    .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
                store_columns(e, a[0], RELATIVE);
                Ret::default()
            });
            let seen = std::cell::Cell::new(0usize);
            let script: Rc<RefCell<Vec<Option<Hit>>>> = Rc::new(RefCell::new(Vec::new()));
            let plan = Rc::clone(&script);
            e.register_double(CAST, move |e, a| {
                let index = seen.get();
                seen.set(index + 1);
                match plan.borrow().get(index).copied().flatten() {
                    Some((normal, fraction)) => {
                        e.mem.set_u8(a[1], 1);
                        store_vec(e, a[3], normal);
                        e.mem.set_f32(a[3] + 0x10, fraction);
                    }
                    None => e.mem.set_u8(a[1], 0),
                }
                Ret::default()
            });
            let transform_a = e.mem.alloc(0x40);
            let transform_b = e.mem.alloc(0x40);
            store_columns(e, transform_b, BODY_B);
            let mut r = Rig {
                e,

                script,

                transform_a,
                transform_b,
            };
            let mut rays = TWO_RAYS;
            rays[0][3] = 10.0;
            let (ray_body, target_body) = r.bodies(&rays[..1 + case.word(0) as usize], 9.0);
            r.set_script(&[Some(([1.0, 2.0, 3.0, 0.5], 0.1)), None]);
            let (collector, _seen) = collector_with_snapshot(&mut r);
            let mut words = this.to_vec();
            words.extend(args![ray_body, target_body, 0u32, collector]);
            words
        })
        .goes_by_address(&[0x00cb_22f0])
        .run()
        .assert_same();
    }

    impl Rig<'_> {
        fn bodies(&mut self, rays: &[[f32; 8]], margin: f32) -> (u32, u32) {
            let data = self.e.mem.alloc(0x20 * rays.len() as u32 + 0x20);
            for (i, ray) in rays.iter().enumerate() {
                for (lane, value) in ray.iter().enumerate() {
                    self.e
                        .mem
                        .set_f32(data + 0x20 * i as u32 + 4 * lane as u32, *value);
                }
            }
            let ray_shape = self.e.mem.alloc(0x40);
            self.e.mem.set_u32(ray_shape + 0x10, data);
            self.e.mem.set_u32(ray_shape + 0x14, rays.len() as u32);
            self.e.mem.set_f32(ray_shape + 0x1c, margin);
            let ray_body = self.e.mem.alloc(0x10);
            self.e.mem.set_u32(ray_body, ray_shape);
            self.e.mem.set_u32(ray_body + 8, self.transform_a);
            let target_shape = self.object_with(0x20, CAST);
            let target_body = self.e.mem.alloc(0x10);
            self.e.mem.set_u32(target_body, target_shape);
            self.e.mem.set_u32(target_body + 8, self.transform_b);
            (ray_body, target_body)
        }
        fn set_script(&mut self, hits: &[Option<Hit>]) {
            *self.script.borrow_mut() = hits.to_vec();
        }
        fn object_with(&mut self, slot: u32, address: u32) -> u32 {
            let table = self.e.mem.alloc(0x80);
            self.e.mem.set_u32(table + slot, address);
            let object = self.e.mem.alloc(0x40);
            self.e.mem.set_u32(object, table);
            object
        }
    }
}

mod hkpmultirayconvexagent_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultirayconvexagent_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DOUBLE_ONE: u32 = 0x0101_2070;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_MASK: u32 = 0x010c_4c00;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, at: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    const BODY_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];

    const CAST: u32 = 0x0900_0010;

    type Hit = (Vec4, f32);

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const RELATIVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];

    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,

        script: Rc<RefCell<Vec<Option<Hit>>>>,

        transform_a: u32,
        transform_b: u32,
    }

    fn store_columns(e: &mut Engine, at: u32, columns: [Vec4; 4]) {
        for (i, column) in columns.into_iter().enumerate() {
            store_vec(e, at + 0x10 * i as u32, column);
        }
    }

    fn collector_with_snapshot(r: &mut Rig) -> (u32, Words) {
        let seen: Words = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        r.e.register_double(COLLECT, move |e, a| {
            let mut words = a.to_vec();
            if a.len() == 2 {
                super::check_ray_distance(e, a[1]);
                words.extend((0..10).map(|i| e.mem.u32(a[1] + 4 * i)));
            }
            sink.borrow_mut().push(words);
            Ret::default()
        });
        let collector = r.object_with(4, COLLECT);
        (collector, seen)
    }

    const COLLECT: u32 = 0x0900_0020;

    type Words = Rc<RefCell<Vec<Vec<u32>>>>;

    const TWO_RAYS: [[f32; 8]; 2] = [
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
        [0.0, 0.0, 0.0, 2.0, 1.0, 1.0, 1.0, 2.0],
    ];

    const REGISTER_AGENT: u32 = 0x00cf_bbe0;

    #[test]
    fn hkp_multi_ray_convex_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d3_7010,
            hkpmultirayconvexagent_scene::hkp_multi_ray_convex_agent_get_closest_points(
                Ptr, Ptr, Ptr, u32, Ptr
            )
        ))
        .control_words(super::ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            for (lane, word) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(SIGN_MASK + 4 * lane as u32, word);
            }
            e.mem.set_f64(DOUBLE_ONE, 1.0);
            e.mem.set_u32(NEARLY_FLOAT_MAX, 0x7f7f_ffee);
            let timer = e.mem.alloc(0x20);
            let timer_records = e.mem.alloc(0x60);
            e.mem.set_u32(timer + 4, timer_records);
            e.mem.set_u32(timer + 0xc, timer_records);
            e.set_global(MONITOR_SLOT, 7u32);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a, [7]);
                Ret {
                    eax: timer,
                    ..Ret::default()
                }
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
                sink.borrow_mut()
                    .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
                store_columns(e, a[0], RELATIVE);
                Ret::default()
            });
            let seen = std::cell::Cell::new(0usize);
            let script: Rc<RefCell<Vec<Option<Hit>>>> = Rc::new(RefCell::new(Vec::new()));
            let plan = Rc::clone(&script);
            e.register_double(CAST, move |e, a| {
                let index = seen.get();
                seen.set(index + 1);
                match plan.borrow().get(index).copied().flatten() {
                    Some((normal, fraction)) => {
                        e.mem.set_u8(a[1], 1);
                        store_vec(e, a[3], normal);
                        e.mem.set_f32(a[3] + 0x10, fraction);
                    }
                    None => e.mem.set_u8(a[1], 0),
                }
                Ret::default()
            });
            let transform_a = e.mem.alloc(0x40);
            let transform_b = e.mem.alloc(0x40);
            store_columns(e, transform_b, BODY_B);
            let mut r = Rig {
                e,
                log,

                script,

                transform_a,
                transform_b,
            };
            let mut rays = TWO_RAYS;
            rays[0][3] = 10.0;
            let (ray_body, target_body) = r.bodies(&rays[..case.word(0) as usize], 9.0);
            r.set_script(&[Some(([1.0, 2.0, 3.0, 0.5], 0.1)), None]);
            let (collector, _seen) = collector_with_snapshot(&mut r);
            args![0x5555u32, ray_body, target_body, 0u32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_multi_ray_convex_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_74f0,
            hkpmultirayconvexagent_scene::hkp_multi_ray_convex_agent_static_get_penetrations(
                Ptr, Ptr, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            for (lane, word) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(SIGN_MASK + 4 * lane as u32, word);
            }
            e.mem.set_f64(DOUBLE_ONE, 1.0);
            e.mem.set_u32(NEARLY_FLOAT_MAX, 0x7f7f_ffee);
            let timer = e.mem.alloc(0x20);
            let timer_records = e.mem.alloc(0x60);
            e.mem.set_u32(timer + 4, timer_records);
            e.mem.set_u32(timer + 0xc, timer_records);
            e.set_global(MONITOR_SLOT, 7u32);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a, [7]);
                Ret {
                    eax: timer,
                    ..Ret::default()
                }
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
                sink.borrow_mut()
                    .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
                store_columns(e, a[0], RELATIVE);
                Ret::default()
            });
            let seen = std::cell::Cell::new(0usize);
            let script: Rc<RefCell<Vec<Option<Hit>>>> = Rc::new(RefCell::new(Vec::new()));
            let plan = Rc::clone(&script);
            e.register_double(CAST, move |e, a| {
                let index = seen.get();
                seen.set(index + 1);
                match plan.borrow().get(index).copied().flatten() {
                    Some((normal, fraction)) => {
                        e.mem.set_u8(a[1], 1);
                        store_vec(e, a[3], normal);
                        e.mem.set_f32(a[3] + 0x10, fraction);
                    }
                    None => e.mem.set_u8(a[1], 0),
                }
                Ret::default()
            });
            let transform_a = e.mem.alloc(0x40);
            let transform_b = e.mem.alloc(0x40);
            store_columns(e, transform_b, BODY_B);
            let mut r = Rig {
                e,
                log,

                script,

                transform_a,
                transform_b,
            };
            let three = [TWO_RAYS[0], TWO_RAYS[1], TWO_RAYS[0]];
            let (ray_body, target_body) = r.bodies(&three, 0.5);
            let hit = Some(([0.0, 0.0, 1.0, 0.0], 0.25));
            r.set_script(&[hit, None, if case.word(0) == 0 { hit } else { None }]);
            let (collector, _seen) = collector_with_snapshot(&mut r);
            args![ray_body, target_body, 0u32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_registration_hands_over_two_records() {
        Diff::new(entry!(
            0x00d3_77d0,
            hkpmultirayconvexagent_scene::the_registration_hands_over_two_records(Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            for (lane, word) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(SIGN_MASK + 4 * lane as u32, word);
            }
            e.mem.set_f64(DOUBLE_ONE, 1.0);
            e.mem.set_u32(NEARLY_FLOAT_MAX, 0x7f7f_ffee);
            let timer = e.mem.alloc(0x20);
            let timer_records = e.mem.alloc(0x60);
            e.mem.set_u32(timer + 4, timer_records);
            e.mem.set_u32(timer + 0xc, timer_records);
            e.set_global(MONITOR_SLOT, 7u32);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a, [7]);
                Ret {
                    eax: timer,
                    ..Ret::default()
                }
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
                sink.borrow_mut()
                    .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
                store_columns(e, a[0], RELATIVE);
                Ret::default()
            });
            let seen = std::cell::Cell::new(0usize);
            let script: Rc<RefCell<Vec<Option<Hit>>>> = Rc::new(RefCell::new(Vec::new()));
            let plan = Rc::clone(&script);
            e.register_double(CAST, move |e, a| {
                let index = seen.get();
                seen.set(index + 1);
                match plan.borrow().get(index).copied().flatten() {
                    Some((normal, fraction)) => {
                        e.mem.set_u8(a[1], 1);
                        store_vec(e, a[3], normal);
                        e.mem.set_f32(a[3] + 0x10, fraction);
                    }
                    None => e.mem.set_u8(a[1], 0),
                }
                Ret::default()
            });
            let transform_a = e.mem.alloc(0x40);
            let transform_b = e.mem.alloc(0x40);
            store_columns(e, transform_b, BODY_B);
            let r = Rig {
                e,
                log,

                script,

                transform_a,
                transform_b,
            };
            let sink = Rc::clone(&r.log);
            r.e.register_double(REGISTER_AGENT, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|i| e.mem.u32(a[1] + 4 * i)));
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                sink.borrow_mut().push((REGISTER_AGENT, words));
                Ret::default()
            });
            let dispatcher = e.mem.alloc(0x20) + 0x10 * case.word(0);
            args![dispatcher].to_vec()
        })
        .goes_by_address(&[0x00cf_bbe0])
        .run()
        .assert_same();
    }

    impl Rig<'_> {
        fn bodies(&mut self, rays: &[[f32; 8]], margin: f32) -> (u32, u32) {
            let data = self.e.mem.alloc(0x20 * rays.len() as u32 + 0x20);
            for (i, ray) in rays.iter().enumerate() {
                for (lane, value) in ray.iter().enumerate() {
                    self.e
                        .mem
                        .set_f32(data + 0x20 * i as u32 + 4 * lane as u32, *value);
                }
            }
            let ray_shape = self.e.mem.alloc(0x40);
            self.e.mem.set_u32(ray_shape + 0x10, data);
            self.e.mem.set_u32(ray_shape + 0x14, rays.len() as u32);
            self.e.mem.set_f32(ray_shape + 0x1c, margin);
            let ray_body = self.e.mem.alloc(0x10);
            self.e.mem.set_u32(ray_body, ray_shape);
            self.e.mem.set_u32(ray_body + 8, self.transform_a);
            let target_shape = self.object_with(0x20, CAST);
            let target_body = self.e.mem.alloc(0x10);
            self.e.mem.set_u32(target_body, target_shape);
            self.e.mem.set_u32(target_body + 8, self.transform_b);
            (ray_body, target_body)
        }
        fn set_script(&mut self, hits: &[Option<Hit>]) {
            *self.script.borrow_mut() = hits.to_vec();
        }
        fn object_with(&mut self, slot: u32, address: u32) -> u32 {
            let table = self.e.mem.alloc(0x80);
            self.e.mem.set_u32(table + slot, address);
            let object = self.e.mem.alloc(0x40);
            self.e.mem.set_u32(object, table);
            object
        }
    }
}

mod hkpmultirayshape_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultirayshape_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const BOX_MAXIMUM_START: u32 = 0x0104_e148;

    const BOX_MINIMUM_START: u32 = 0x0104_da48;

    const HALF: u32 = 0x0101_6248;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const THREE: u32 = 0x0101_7718;

    const ZERO: u32 = 0x0101_1d78;

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    const FREE_DOUBLE: u32 = 0x0900_0010;

    struct Rig {}

    fn transform(e: &mut Engine, columns: [[f32; 4]; 4]) -> u32 {
        floats(e, &columns.concat())
    }

    fn floats(e: &mut Engine, values: &[f32]) -> u32 {
        let at = e.mem.alloc(4 * values.len() as u32 + 0x20);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *v);
        }
        at
    }

    #[test]
    fn hkp_multi_ray_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00e3_c800,
            hkpmultirayshape_scene::hkp_multi_ray_shape_get_aabb_impl(Ptr, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_u32(BOX_MINIMUM_START, 0x7f7f_ffee);
            e.mem.set_u32(BOX_MAXIMUM_START, 0xff7f_ffee);
            let frees: Calls = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&frees);
            e.register_double(FREE_DOUBLE, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let reserves: Calls = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&reserves);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push(a.to_vec());
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let _r = Rig {};

            let matrix = transform(e, [[0.0; 4], [0.0; 4], [0.0; 4], [1.0, 0.0, 0.0, 0.0]]);
            let block = e.mem.alloc(0x40);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x10, block + 0x10);
            let aabb = e.mem.alloc(0x20);
            args![this, matrix, (case.word(0) as f32).to_bits(), aabb].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmultispheretriangleagent_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultispheretriangleagent_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_TRIANGLE_CACHE: u32 = 0x00cd_7160;

    const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;

    const IDS: u32 = 0x1c;

    const IDS_COUNT: u32 = 8;

    const MANAGER: u32 = 0x08;

    const NO_ID: u16 = 0xffff;

    const RESULT_DISTANCE: u32 = 0x10;

    const SPHERES: u32 = 0x20;

    const SPHERE_COUNT: u32 = 0x10;

    const TRIANGLE_RADIUS: u32 = 0x10;

    const TRIANGLE_VERTICES: u32 = 0x20;

    const AGENT_VTABLE: u32 = 0x0030_0100;

    const COLLECTOR: u32 = 0x0030_0400;

    const COLLECTOR_VTABLE: u32 = 0x0030_0500;

    struct Closest {}

    const FAKE_ADD_POINT: u32 = 0x7000_0200;

    const FAKE_COLLECT: u32 = 0x7000_0300;

    const FAKE_DESTRUCTOR: u32 = 0x7000_0100;

    const FAKE_REMOVE_POINT: u32 = 0x7000_0204;

    const MANAGER_OBJECT: u32 = 0x0030_0200;

    const MANAGER_VTABLE: u32 = 0x0030_0300;

    type Shared<T> = Rc<RefCell<Vec<T>>>;

    struct World<'a> {
        e: &'a mut Engine,
        agent: u32,

        triangle: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn collector_log(w: &mut World, addr: u32) -> Shared<Hit> {
        let seen: Shared<Hit> = Rc::default();
        let log = Rc::clone(&seen);
        w.e.register_double(addr, move |e, a| {
            let record = if a.len() == 2 {
                [load_vec(e, a[1]), load_vec(e, a[1] + 16)]
            } else {
                [[0.0; 4]; 2]
            };
            log.borrow_mut().push((a.to_vec(), record));
            Ret::default()
        });
        seen
    }

    type Hit = (Vec<u32>, [Vec4; 2]);

    #[test]
    fn hkp_multi_sphere_triangle_agent_cleanup() {
        Diff::new(entry!(
            0x00d3_7e10,
            hkpmultispheretriangleagent_scene::hkp_multi_sphere_triangle_agent_cleanup(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
            e.put_vtable(
                MANAGER_VTABLE,
                &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
            );
            e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.map(COLLECTOR, 8);
            e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
            e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
            e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
            e.register(FAKE_COLLECT, |_, _| Ret::default());
            e.register(FAKE_ADD_POINT, |_, _| Ret {
                eax: 0xffff,
                ..Ret::default()
            });
            let closest: Shared<Closest> = Rc::default();
            let seen = Rc::clone(&closest);
            e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                let sphere = load_vec(e, a[0]);
                seen.borrow_mut().push(Closest {});
                store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                Ret::default()
            });
            e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                Ret::default()
            });

            let multi = e.mem.alloc(0x60);
            e.mem.set_u32(multi + SPHERE_COUNT, 2);
            store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
            store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
            let transform_a = e.mem.alloc(0x40);
            store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
            store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
            let body_a = e.mem.alloc(0x10);
            e.mem.set_u32(body_a, multi);
            e.mem.set_u32(body_a + 8, transform_a);

            let triangle = e.mem.alloc(0x60);
            e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
            store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
            store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
            store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
            let transform_b = e.mem.alloc(0x40);
            store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
            store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
            let body_b = e.mem.alloc(0x10);
            e.mem.set_u32(body_b, triangle);
            e.mem.set_u32(body_b + 8, transform_b);

            let input = e.mem.alloc(0x20);
            e.mem.set_f32(input + 8, 1.0);
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output, output + 0x100);
            e.mem.set_u32(output + 4, 0x1234);
            let agent = e.mem.alloc(0x40);
            e.mem.set_u32(agent, AGENT_VTABLE);
            e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
            for slot in 0..IDS_COUNT {
                e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
            }
            let w = World {
                e,
                agent,

                triangle,
                body_a,
                body_b,
                input,
            };
            w.e.mem.set_u16(w.agent + IDS, 3 + case.word(0) as u16);
            w.e.mem.set_u16(w.agent + IDS + 2 * 5, 0x1234);
            w.e.mem.set_u16(w.agent + IDS + 2 * 7, 0);
            args![w.agent, 0xabcdu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_multi_sphere_triangle_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d3_7ed0,
            hkpmultispheretriangleagent_scene::hkp_multi_sphere_triangle_agent_get_penetrations(
                Ptr, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
            e.put_vtable(
                MANAGER_VTABLE,
                &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
            );
            e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.map(COLLECTOR, 8);
            e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
            e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
            e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
            e.register(FAKE_COLLECT, |_, _| Ret::default());
            e.register(FAKE_ADD_POINT, |_, _| Ret {
                eax: 0xffff,
                ..Ret::default()
            });
            let closest: Shared<Closest> = Rc::default();
            let seen = Rc::clone(&closest);
            e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                let sphere = load_vec(e, a[0]);
                seen.borrow_mut().push(Closest {});
                store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                Ret::default()
            });
            e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                Ret::default()
            });

            let multi = e.mem.alloc(0x60);
            e.mem.set_u32(multi + SPHERE_COUNT, 2);
            store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
            store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
            let transform_a = e.mem.alloc(0x40);
            store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
            store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
            let body_a = e.mem.alloc(0x10);
            e.mem.set_u32(body_a, multi);
            e.mem.set_u32(body_a + 8, transform_a);

            let triangle = e.mem.alloc(0x60);
            e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
            store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
            store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
            store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
            let transform_b = e.mem.alloc(0x40);
            store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
            store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
            let body_b = e.mem.alloc(0x10);
            e.mem.set_u32(body_b, triangle);
            e.mem.set_u32(body_b + 8, transform_b);

            let input = e.mem.alloc(0x20);
            e.mem.set_f32(input + 8, 1.0);
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output, output + 0x100);
            e.mem.set_u32(output + 4, 0x1234);
            let agent = e.mem.alloc(0x40);
            e.mem.set_u32(agent, AGENT_VTABLE);
            e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
            for slot in 0..IDS_COUNT {
                e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
            }
            let mut w = World {
                e,
                agent,

                triangle,
                body_a,
                body_b,
                input,
            };

            w.e.mem
                .set_f32(w.triangle + TRIANGLE_RADIUS, case.word(0) as f32);
            let _hits = collector_log(&mut w, FAKE_COLLECT);
            args![w.agent, w.body_a, w.body_b, w.input, COLLECTOR].to_vec()
        })
        .goes_by_address(&[0x00cd_7850])
        .run()
        .assert_same();
    }

    #[test]
    fn static_get_penetrations_builds_its_own_cache() {
        Diff::new(entry!(
            0x00d3_8130,
            hkpmultispheretriangleagent_scene::static_get_penetrations_builds_its_own_cache(
                u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
            e.put_vtable(
                MANAGER_VTABLE,
                &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
            );
            e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.map(COLLECTOR, 8);
            e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
            e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
            e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
            e.register(FAKE_COLLECT, |_, _| Ret::default());
            e.register(FAKE_ADD_POINT, |_, _| Ret {
                eax: 0xffff,
                ..Ret::default()
            });
            let closest: Shared<Closest> = Rc::default();
            let seen = Rc::clone(&closest);
            e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                let sphere = load_vec(e, a[0]);
                seen.borrow_mut().push(Closest {});
                store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                Ret::default()
            });
            e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                Ret::default()
            });

            let multi = e.mem.alloc(0x60);
            e.mem.set_u32(multi + SPHERE_COUNT, 2);
            store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
            store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
            let transform_a = e.mem.alloc(0x40);
            store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
            store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
            let body_a = e.mem.alloc(0x10);
            e.mem.set_u32(body_a, multi);
            e.mem.set_u32(body_a + 8, transform_a);

            let triangle = e.mem.alloc(0x60);
            e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
            store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
            store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
            store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
            let transform_b = e.mem.alloc(0x40);
            store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
            store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
            let body_b = e.mem.alloc(0x10);
            e.mem.set_u32(body_b, triangle);
            e.mem.set_u32(body_b + 8, transform_b);

            let input = e.mem.alloc(0x20);
            e.mem.set_f32(input + 8, 1.0);
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output, output + 0x100);
            e.mem.set_u32(output + 4, 0x1234);
            let agent = e.mem.alloc(0x40);
            e.mem.set_u32(agent, AGENT_VTABLE);
            e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
            for slot in 0..IDS_COUNT {
                e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
            }
            let mut w = World {
                e,
                agent,

                triangle,
                body_a,
                body_b,
                input,
            };
            w.e.mem
                .set_f32(w.triangle + TRIANGLE_RADIUS, 2.5 + case.word(0) as f32);
            let _hits = collector_log(&mut w, FAKE_COLLECT);
            args![w.body_a, w.body_b, w.input, COLLECTOR].to_vec()
        })
        .goes_by_address(&[0x00cd_7850, 0x00cd_7160])
        .run()
        .assert_same();
    }
}
mod hkpmultithreadedsimulation_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultithreadedsimulation_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ADD_AGENT: u32 = 0x00cc_0f40;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SIM_IN_STEP: u32 = 0x68;

    const SIM_WORLD: u32 = 0x0c;

    struct ListenerWorld<'a> {
        e: &'a mut Engine,
        listener: u32,

        pair: u32,
    }

    fn make_handle(e: &mut Engine, kind: u8, vtable: u32) -> (u32, u32, u32) {
        let base = e.mem.alloc(0x200);
        let (handle, owner, object) = (base + 0x80, base + 0x40, base + 0x60);
        e.mem.set_u8(handle + 4, kind);
        e.mem.set_i8(handle + 5, -0x40);
        e.mem.set_i8(owner + 0x10, 0x20);
        e.mem.set_u32(object, vtable);
        (handle, owner, object)
    }

    fn memory(e: &mut Engine) {
        e.map(ROUTER, 0x20);
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.map(ALLOCATOR, 8);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FAKE_FREE]);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });
        e.register(FAKE_FREE, |_, _| Ret::default());
    }

    fn pair_of(e: &mut Engine, first: u32, second: u32) -> u32 {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, first);
        e.mem.set_u32(pair + 4, second);
        pair
    }

    const ALLOCATOR: u32 = 0x0031_0000;

    const ALLOCATOR_VTABLE: u32 = 0x0031_0100;

    const FAKE_FREE: u32 = 0x7000_0020;

    const ROUTER: u32 = 0x0031_0200;

    const FIND_AGENT: u32 = 0x00cf_dd70;

    const REMOVE_AGENT: u32 = 0x00cc_10b0;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const SIM_TOI_CAPACITY: u32 = 0x38;

    const SIM_TOI_COUNT: u32 = 0x34;

    const SIM_TOI_EVENTS: u32 = 0x30;

    struct ToiWorld<'a> {
        e: &'a mut Engine,
        simulation: u32,

        result: u32,
        entry: u32,
    }

    const FREE_ARRAY: u32 = 0x0900_0802;

    const FREE_BLOCK: u32 = 0x0900_0801;

    struct Rig<'a> {
        e: &'a mut Engine,
        sim: u32,
    }

    fn plain(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }

    const LESS_00D04200: u32 = 0x0090_5000;

    #[test]
    fn mt_entity_entity_broad_phase_listener_add_collision_pair() {
        Diff::new(entry!(
            0x00d0_26e0,
            hkpmultithreadedsimulation_scene::mt_entity_entity_broad_phase_listener_add_collision_pair(Ptr, u32)
        ))
            .goes_by_address(&[0x00cc_0f40, 0x00c8_5750, 0x00c9_0940])
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                let in_step: bool = case.word(0) == 2;
                let agent_type: u8 = 2;

                memory(e);
                e.register_double(0x00c9_0940, |e, a| {
                    let block = e.mem.alloc(a[2] * 4);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, 4);
                    Ret::default()
                });
                let world = e.mem.alloc(0x100);
                let holder = e.mem.alloc(0x40);
                let table = e.mem.alloc(0x2000);
                e.mem.set_u32(world + 0x78, holder);
                e.mem.set_u32(holder, table);
                let simulation = e.mem.alloc(0x100);
                e.mem.set_u32(simulation + SIM_WORLD, world);
                e.mem.set_u8(simulation + SIM_IN_STEP, u8::from(in_step));
                let listener = e.mem.alloc(0x10);
                e.mem.set_u32(listener + 4, simulation);
                let first = make_handle(e, 0, 0);
                let second = make_handle(e, 0, 0);
                e.mem.set_i8(first.1 + 0x1a, 1);
                e.mem.set_i8(second.1 + 0x1a, 2);
                e.mem.set_u8(table + 0x1bb0 + 10 + 2, agent_type);
                e.mem.set_u32(table + 0x1c30 + 64 * 2, 0xfeed);
                e.mem.set_u32(table + 0x1c30 - 64, 0xbeef);
                e.mem.set_u32(first.2 + 0xcc, 7);
                e.mem.set_u32(second.2 + 0xcc, 8);
                let pair = pair_of(
                    e,
                    if case.word(0) == 1 { second.0 } else { first.0 },
                    if case.word(0) == 1 { first.0 } else { second.0 },
                );
                let w = ListenerWorld { e, listener, pair };
                w.e.register(ADD_AGENT, |_, _| Ret::default());
                args![w.listener, w.pair].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn mt_entity_entity_broad_phase_listener_remove_collision_pair() {
        Diff::new(entry!(
            0x00d0_27c0,
            hkpmultithreadedsimulation_scene::mt_entity_entity_broad_phase_listener_remove_collision_pair(Ptr, u32)
        ))
            .goes_by_address(&[0x00cc_10b0, 0x00c8_5750, 0x00c9_0940])
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                let in_step: bool = case.word(0) == 2;
                let agent_type: u8 = 2;

                memory(e);
                e.register_double(0x00c9_0940, |e, a| {
                    let block = e.mem.alloc(a[2] * 4);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, 4);
                    Ret::default()
                });
                let world = e.mem.alloc(0x100);
                let holder = e.mem.alloc(0x40);
                let table = e.mem.alloc(0x2000);
                e.mem.set_u32(world + 0x78, holder);
                e.mem.set_u32(holder, table);
                let simulation = e.mem.alloc(0x100);
                e.mem.set_u32(simulation + SIM_WORLD, world);
                e.mem.set_u8(simulation + SIM_IN_STEP, u8::from(in_step));
                let listener = e.mem.alloc(0x10);
                e.mem.set_u32(listener + 4, simulation);
                let first = make_handle(e, 0, 0);
                let second = make_handle(e, 0, 0);
                e.mem.set_i8(first.1 + 0x1a, 1);
                e.mem.set_i8(second.1 + 0x1a, 2);
                e.mem.set_u8(table + 0x1bb0 + 10 + 2, agent_type);
                e.mem.set_u32(table + 0x1c30 + 64 * 2, 0xfeed);
                e.mem.set_u32(table + 0x1c30 - 64, 0xbeef);
                e.mem.set_u32(first.2 + 0xcc, 7);
                e.mem.set_u32(second.2 + 0xcc, 8);
                let pair = pair_of(e, first.0, second.0);
                let w = ListenerWorld { e, listener, pair };
                let found = if case.word(0) == 1 { 0x5150 } else { 0 };
                w.e.register_double(FIND_AGENT, move |_, _| Ret {
                    eax: found,
                    ..Ret::default()
                });
                w.e.register(REMOVE_AGENT, |_, _| Ret::default());
                args![w.listener, w.pair].to_vec()
            })
            .goes_by_address(&[0x00cf_dd70])
            .run()
            .assert_same();
    }

    #[test]
    fn add_toi_event_with_critical_section_lock() {
        Diff::new(entry!(
            0x00d0_2e70,
            hkpmultithreadedsimulation_scene::add_toi_event_with_critical_section_lock(
                Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let used: u32 = 1;

            e.map(PROFILE_SLOT & !0xfff, 0x1000);
            let stream = e.mem.alloc(0x40);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.set_global(PROFILE_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
            let world = e.mem.alloc(0x100);
            let table = e.mem.alloc(0x2000);
            e.mem.set_u32(world + 0x80, table);
            e.mem.set_u8(table + 0x1c34 + 3 * 64, 0x5a);
            let simulation = e.mem.alloc(0x100);
            e.mem.set_u32(simulation + SIM_WORLD, world);
            let events = e.mem.alloc(0x70 * 2);
            e.mem.set_u32(simulation + SIM_TOI_EVENTS, events);
            e.mem.set_u32(simulation + SIM_TOI_COUNT, used);
            e.mem.set_u32(simulation + SIM_TOI_CAPACITY, 0x4000_0002);
            let result = e.mem.alloc(0x3100);
            for word in 0..0x3c {
                e.mem.set_u32(result + 0x3010 + 4 * word, 0x1000 + word);
            }
            e.mem.set_u32(result + 0x3030, 0x7f80_0001);
            e.mem.set_u32(result + 0x3034, 0x3f80_0000);
            let first = make_handle(e, 0, 0);
            let second = make_handle(e, 0, 0);
            let entry = e.mem.alloc(0x20);
            e.mem.set_i8(entry + 0xc, 3);
            e.mem.set_u32(entry + 0x10, first.0);
            e.mem.set_u32(entry + 0x14, second.0);
            e.mem.set_u32(entry + 8, 0x7777);
            let w = ToiWorld {
                e,
                simulation,

                result,
                entry,
            };
            let section = 0x00ab_cdefu32;
            let (first, second) = (w.e.mem.u32(w.entry + 0x10), w.e.mem.u32(w.entry + 0x14));
            w.e.mem.set_i8(first + 0x10, -0x10);
            w.e.mem.set_i8(second + 0x10, 0x18 + case.word(0) as i8);
            args![w.simulation, w.result, w.entry, section].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn collide_entities_of_one_island_narrow_phase_continuous_toi_only() {
        Diff::new(entry!(
            0x00d0_3970,
            hkpmultithreadedsimulation_scene::collide_entities_of_one_island_narrow_phase_continuous_toi_only(Ptr, u32, i32, u32, u32)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 8, FREE_BLOCK);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, vtable);
                let stack_top = e.mem.alloc(0x4000);
                let router = e.mem.alloc(0x40);
                e.mem.set_u32(router, stack_top);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                plain(e, &[FREE_BLOCK, FREE_ARRAY]);
                let stream = e.mem.alloc(0x200);
                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x1e0);
                e.set_global(PROFILE_SLOT, 3u32);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let world = e.mem.alloc(0x400);
                let sim = e.mem.alloc(0x200);
                e.mem.set_u32(sim + SIM_WORLD, world);
                let r = Rig { e, sim };
                let sim = r.sim;

                plain(r.e, &[0x00d0_db40]);

                args![sim, 0x1111u32, 3u32 - case.word(0), 0x2222u32, 0x3333u32].to_vec()
            })
            .goes_by_address(&[0x00d0_db40])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair() {
        Diff::new(entry!(
            0x00d0_4200,
            hkpmultithreadedsimulation_scene::hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(Ptr, i32, i32, u32)
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let keys: &[u32] = &[5, 3, 9, 1, 7, 3, 8, 2];

                let calls = Rc::new(RefCell::new(0usize));
                let counter = Rc::clone(&calls);
                e.register_double(LESS_00D04200, move |e, a| {
                    *counter.borrow_mut() += 1;
                    Ret {
                        eax: (e.mem.u32(a[0]) < e.mem.u32(a[1])) as u32,
                        ..Ret::default()
                    }
                });
                let array = e.mem.alloc(8 * keys.len() as u32);
                for (i, key) in keys.iter().enumerate() {
                    e.mem.set_u32(array + 8 * i as u32, *key);
                    e.mem
                        .set_u32(array + 8 * i as u32 + 4, 1000 + case.word(0) + i as u32);
                }
                args![
                    Ptr::<()>::new(array),
                    0i32,
                    keys.len() as i32 - 1,
                    LESS_00D04200
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmultispheretriangleagent_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultispheretriangleagent_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;

    type Shared<T> = Rc<RefCell<Vec<T>>>;

    #[test]
    fn registration_makes_two_records() {
        Diff::new(entry!(
            0x00d3_89f0,
            hkpmultispheretriangleagent_sdk::registration_makes_two_records(u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let seen: Shared<Vec<u32>> = Rc::default();
            let log = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|word| e.mem.u32(a[1] + 4 * word)));
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                log.borrow_mut().push(words);
                Ret::default()
            });
            args![0x5555u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00cf_bbe0])
        .run()
        .assert_same();
    }
}
mod hkppaircollisionfilter_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkppaircollisionfilter_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MAP_ERASE: u32 = 0x00cb_2000;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;

    const MAP_INSERT: u32 = 0x00cb_1bc0;

    const ALLOCATOR: u32 = 0x0030_2000;

    const ROUTER: u32 = 0x0030_1000;

    fn counter_map(e: &mut Engine) -> Counters {
        let counters: Counters = Rc::default();
        let get = Rc::clone(&counters);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
            let key = (u64::from(a[2]) << 32) | u64::from(a[1]);
            let value = get.borrow().get(&key).copied().unwrap_or(0);
            Ret {
                eax: value as u32,
                edx: (value >> 32) as u32,
                ..Ret::default()
            }
        });
        let insert = Rc::clone(&counters);
        e.register_double(MAP_INSERT, move |_, a| {
            let key = (u64::from(a[3]) << 32) | u64::from(a[2]);
            let value = (u64::from(a[5]) << 32) | u64::from(a[4]);
            insert.borrow_mut().insert(key, value);
            Ret::default()
        });
        let erase = Rc::clone(&counters);
        e.register_double(MAP_ERASE, move |_, a| {
            let key = (u64::from(a[2]) << 32) | u64::from(a[1]);
            erase.borrow_mut().remove(&key);
            Ret::default()
        });
        counters
    }

    use std::collections::HashMap;
    type Counters = Rc<RefCell<HashMap<u64, u64>>>;

    #[test]
    fn counters_keep_their_high_half() {
        Diff::new(entry!(
            0x00de_f1e0,
            hkppaircollisionfilter_sdk::counters_keep_their_high_half(Ptr, u32, u32) -> u32
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_2000])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(ROUTER, 0x20);
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: ROUTER,
                ..Ret::default()
            });

            let counters = counter_map(e);
            let filter = e.mem.alloc(0x60);
            match case.word(0) {
                0 => {
                    counters
                        .borrow_mut()
                        .insert(0x0000_0004_0000_0005, 0x1_0000_0000);
                }
                1 => {
                    counters
                        .borrow_mut()
                        .insert(0x0000_0004_0000_0005, 0x1_0000_0001);
                }
                2 => {
                    counters.borrow_mut().insert(0x0000_0004_0000_0005, 1);
                }
                _ => {}
            }
            args![filter, 4u32, 5u32].to_vec()
        })
        .goes_by_address(&[0x00cb_1cb0, 0x00cb_1bc0])
        .run()
        .assert_same();
    }

    #[test]
    fn counting_a_pair_up_and_down_uses_the_symmetric_key() {
        Diff::new(entry!(
            0x00de_f2b0,
            hkppaircollisionfilter_sdk::counting_a_pair_up_and_down_uses_the_symmetric_key(Ptr, u32, u32) -> u32
        ))
            .goes_by_address(&[0x00c8_5750])
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(ROUTER, 0x20);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });

                let _counters = counter_map(e);
                let filter = e.mem.alloc(0x60);
                args![filter, 7u32, 3u32 + case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00cb_1cb0, 0x00cb_1bc0])
            .run()
            .assert_same();
    }
}
mod hkpmultithreadedsimulation_threaded_steps {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultithreadedsimulation_threaded_steps;
    #[test]
    fn step_begin_st() {
        Diff::new(entry!(
            0x00d0_22b0,
            hkpmultithreadedsimulation_threaded_steps::step_begin_st(Ptr, u32, u32) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(32);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            let sim = e.mem.alloc(0x300);
            let world = e.mem.alloc(0x500);
            e.mem.set_u32(sim + 12, world);
            e.mem.set_f32(sim + 24, 1.5);
            e.mem.set_f32(sim + 28, 0.5);
            e.register_double(0x00c9_3570, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let integrator = e.mem.alloc(0x80);
            let owner = e.mem.alloc(8);
            let table = e.mem.alloc(0x30);
            let router = e.mem.alloc(48);
            let guard = e.mem.alloc(16);
            e.mem.set_u32(world + 0x78, integrator);
            e.mem.set_u32(world + 0x4c, owner);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(guard, table);
            e.mem.set_u32(table + 20, 0x0300_0014);
            e.mem.set_u32(table + 32, 0x0300_0020);
            e.mem.set_u32(router + 24, guard);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00cb_55d0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c9_2b50, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0300_0014, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x0300_0020, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![sim, 0u32, (0.5 + case.word(0) as f32).to_bits()].to_vec()
        })
        .goes_by_address(&[0x00cb_55d0, 0x00c9_2b50, 0x00c8_5750, 0x00c9_3570])
        .run()
        .assert_same();
    }

    #[test]
    fn finish_mt_step() {
        Diff::new(entry!(
            0x00d0_3290,
            hkpmultithreadedsimulation_threaded_steps::finish_mt_step(Ptr, u32, u32) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(32);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            let sim = e.mem.alloc(0x300);
            let world = e.mem.alloc(0x500);
            e.mem.set_u32(sim + 12, world);
            e.mem.set_f32(sim + 24, 1.5);
            e.mem.set_f32(sim + 28, 0.5);
            e.register_double(0x00c9_3570, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let violations = e.mem.alloc(8);
            e.mem.set_u32(world + 0x1b8, violations);
            e.mem.set_u32(world + 0x94, 1);
            e.mem.set_u32(0x0126_9200, 1);
            e.mem.set_u8(sim + 0x68, (case.word(0) & 1) as u8);
            e.register_double(0x00c9_1180, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c9_1190, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            if case.word(0) < 2 {
                e.register_double(0x00c9_10b0, |_, _| Ret::default());
                return args![sim, 0u32, 0u32].to_vec();
            }
            let islands = e.mem.alloc(12);
            let [old, high, low] = [0, 1, 2].map(|i| {
                let island = e.mem.alloc(0x50);
                e.mem.set_u16(island + 0x20, 0x7777);
                e.mem.set_u32(islands + 4 * i, island);
                island
            });
            let count = case.word(0);
            e.mem.set_u32(sim + 0xb8, 1);
            e.mem.set_u32(world + 0x28, islands);
            e.mem.set_u32(world + 0x2c, count);
            e.register_double(0x00dd_7d00, move |e, a| {
                assert_eq!(a, [islands + 4, 0, 1, 0x00d0_2220]);
                e.mem.set_u32(islands + 4, low);
                e.mem.set_u32(islands + 8, high);
                Ret::default()
            });
            e.register_double(0x00c9_10b0, move |e, _| {
                assert_eq!(e.mem.u16(old + 0x20), 0x7777);
                let ordered = if count == 3 { [low, high] } else { [high, low] };
                for i in 1..count {
                    let island = ordered[(i - 1) as usize];
                    assert_eq!(e.mem.u32(islands + i * 4), island);
                    assert_eq!(u32::from(e.mem.u16(island + 0x20)), i);
                }
                Ret::default()
            });
            let queue = e.mem.alloc(8);
            let pool = e.mem.alloc(4);
            let table = e.mem.alloc(0x14);
            e.mem.set_u32(pool, table);
            e.mem.set_u32(table + 12, 0x0300_0030);
            e.mem.set_u32(table + 16, 0x0300_0034);
            e.mem.set_u32(queue, 0x77);
            e.register_double(0x00d0_4440, |e, a| e.mem.u32(a[0]).into_ret());
            for (addr, offset) in [(0x00d0_49d0, 4), (0x00d0_4450, 0)] {
                e.register_double(addr, move |e, a| {
                    e.mem.set_u32(a[0] + offset, a[1]);
                    Ret::default()
                });
            }
            e.register_double(0x0300_0030, move |e, a| {
                assert_eq!(a, [pool, queue, 11]);
                assert_eq!((e.mem.u32(queue), e.mem.u32(queue + 4)), (2, 1));
                Ret::default()
            });
            e.register_double(0x0300_0034, move |e, a| {
                assert_eq!(a, [pool]);
                assert_eq!((e.mem.u32(queue), e.mem.u32(queue + 4)), (0x77, 0));
                Ret::default()
            });
            args![sim, queue, pool].to_vec()
        })
        .goes_by_address(&[
            0x00c9_1180,
            0x00c9_10b0,
            0x00c9_1190,
            0x00c9_3570,
            0x00dd_7d00,
            0x00d0_4440,
            0x00d0_49d0,
            0x00d0_4450,
        ])
        .run()
        .assert_same();
    }
}
mod hkpmultispheretriangleagent_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::multi_shape::hkpmultispheretriangleagent_traversal;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_TRIANGLE_CACHE: u32 = 0x00cd_7160;

    const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;

    const IDS: u32 = 0x1c;

    const IDS_COUNT: u32 = 8;

    const MANAGER: u32 = 0x08;

    const NO_ID: u16 = 0xffff;

    const RESULT_DISTANCE: u32 = 0x10;

    const SPHERES: u32 = 0x20;

    const SPHERE_COUNT: u32 = 0x10;

    const TRIANGLE_RADIUS: u32 = 0x10;

    const TRIANGLE_VERTICES: u32 = 0x20;

    const AGENT_VTABLE: u32 = 0x0030_0100;

    const COLLECTOR: u32 = 0x0030_0400;

    const COLLECTOR_VTABLE: u32 = 0x0030_0500;

    struct Closest {}

    const FAKE_ADD_POINT: u32 = 0x7000_0200;

    const FAKE_COLLECT: u32 = 0x7000_0300;

    const FAKE_DESTRUCTOR: u32 = 0x7000_0100;

    const FAKE_REMOVE_POINT: u32 = 0x7000_0204;

    const MANAGER_OBJECT: u32 = 0x0030_0200;

    const MANAGER_VTABLE: u32 = 0x0030_0300;

    type Shared<T> = Rc<RefCell<Vec<T>>>;

    struct World {
        agent: u32,

        body_a: u32,
        body_b: u32,
        input: u32,
        output: u32,
    }

    fn collector_log(e: &mut Engine, addr: u32) -> Shared<Hit> {
        let seen: Shared<Hit> = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(addr, move |e, a| {
            let record = if a.len() == 2 {
                [load_vec(e, a[1]), load_vec(e, a[1] + 16)]
            } else {
                [[0.0; 4]; 2]
            };
            log.borrow_mut().push((a.to_vec(), record));
            Ret::default()
        });
        seen
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.map(0x0126_835cu32 & !0xfff, 0x1000);
        e.set_global(0x0126_835cu32, 3u32);
        e.register_double(0x00fd_f044, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }

    type Hit = (Vec<u32>, [Vec4; 2]);

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_multi_sphere_triangle_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d3_8390,
            hkpmultispheretriangleagent_traversal::hkp_multi_sphere_triangle_agent_get_closest_points(Ptr, u32, u32, u32, u32)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {});
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, case.word(0) as f32);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,

                    body_a,
                    body_b,
                    input,
                    output,
                };
                let _stream = profile_stream(e);
                let _records = collector_log(e, FAKE_COLLECT);
                args![w.agent, w.body_a, w.body_b, w.input, COLLECTOR].to_vec()
            })
            .goes_by_address(&[0x00cd_7850])
            .run()
            .assert_same();
    }

    #[test]
    fn static_get_closest_points_does_the_same_with_its_own_cache() {
        Diff::new(entry!(
            0x00d3_86c0,
            hkpmultispheretriangleagent_traversal::static_get_closest_points_does_the_same_with_its_own_cache(u32, u32, u32, u32)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {});
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, case.word(0) as f32);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,

                    body_a,
                    body_b,
                    input,
                    output,
                };
                profile_stream(e);
                let _records = collector_log(e, FAKE_COLLECT);
                args![w.body_a, w.body_b, w.input, COLLECTOR].to_vec()
            })
            .goes_by_address(&[0x00cd_7850, 0x00cd_7160])
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_multi_sphere_triangle_process_collision() {
        Diff::new(entry!(
            0x00d3_8f10,
            hkpmultispheretriangleagent_traversal::hkp_symmetric_agent_linear_cast_multi_sphere_triangle_process_collision(Ptr, u32, u32, u32, u32)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.put_vtable(AGENT_VTABLE, &[FAKE_DESTRUCTOR]);
                e.put_vtable(
                    MANAGER_VTABLE,
                    &[0, 0, 0, FAKE_ADD_POINT, 0, FAKE_REMOVE_POINT],
                );
                e.mem.set_u32(MANAGER_OBJECT, MANAGER_VTABLE);
                e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
                e.map(COLLECTOR, 8);
                e.mem.set_u32(COLLECTOR, COLLECTOR_VTABLE);
                e.register(FAKE_DESTRUCTOR, |_, _| Ret::default());
                e.register(FAKE_REMOVE_POINT, |_, _| Ret::default());
                e.register(FAKE_COLLECT, |_, _| Ret::default());
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 0xffff,
                    ..Ret::default()
                });
                let closest: Shared<Closest> = Rc::default();
                let seen = Rc::clone(&closest);
                e.register_double(CLOSEST_POINT_TRIANGLE, move |e, a| {
                    let sphere = load_vec(e, a[0]);
                    seen.borrow_mut().push(Closest {});
                    store_vec(e, a[3], [0.0, 0.0, 1.0, 5.0]);
                    e.mem.set_f32(a[3] + RESULT_DISTANCE, sphere[0]);
                    Ret::default()
                });
                e.register(BUILD_TRIANGLE_CACHE, |e, a| {
                    e.mem.set_u32(a[1], a[0]);
                    Ret::default()
                });

                let multi = e.mem.alloc(0x60);
                e.mem.set_u32(multi + SPHERE_COUNT, 2);
                store_vec(e, multi + SPHERES, [0.0, -1.5, 0.0, 0.25]);
                store_vec(e, multi + SPHERES + 16, [0.0, 0.0, 0.0, 0.5]);
                let transform_a = e.mem.alloc(0x40);
                store_vec(e, transform_a, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_a + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_a + 0x30, [0.5, 0.0, 0.0, 0.0]);
                let body_a = e.mem.alloc(0x10);
                e.mem.set_u32(body_a, multi);
                e.mem.set_u32(body_a + 8, transform_a);

                let triangle = e.mem.alloc(0x60);
                e.mem.set_f32(triangle + TRIANGLE_RADIUS, 0.75);
                store_vec(e, triangle + TRIANGLE_VERTICES, [0.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 16, [1.0, 0.0, 0.0, 7.0]);
                store_vec(e, triangle + TRIANGLE_VERTICES + 32, [0.0, 1.0, 0.0, 7.0]);
                let transform_b = e.mem.alloc(0x40);
                store_vec(e, transform_b, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, transform_b + 0x30, [10.0, 20.0, 30.0, 1.0]);
                let body_b = e.mem.alloc(0x10);
                e.mem.set_u32(body_b, triangle);
                e.mem.set_u32(body_b + 8, transform_b);

                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, case.word(0) as f32);
                let output = e.mem.alloc(0x3100);
                e.mem.set_u32(output, output + 0x100);
                e.mem.set_u32(output + 4, 0x1234);
                let agent = e.mem.alloc(0x40);
                e.mem.set_u32(agent, AGENT_VTABLE);
                e.mem.set_u32(agent + MANAGER, MANAGER_OBJECT);
                for slot in 0..IDS_COUNT {
                    e.mem.set_u16(agent + IDS + 2 * slot, NO_ID);
                }
                let w = World {
                    agent,

                    body_a,
                    body_b,
                    input,
                    output,
                };
                let mask = 0x010c_4c00u32;
                e.map(mask & !0xfff, 0x1000);
                for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(mask + 4 * lane as u32, bits);
                }
                profile_stream(e);
                e.register(FAKE_ADD_POINT, |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });

                let (first, second) = (w.body_b, w.body_a);
                args![w.agent, first, second, w.input, w.output].to_vec()
            })
            .goes_by_address(&[0x00d3_8b00])
            .run()
            .assert_same();
    }
}
