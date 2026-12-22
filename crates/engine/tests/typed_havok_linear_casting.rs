//! Differential fixtures for world casts, motion, curves and hinge constraints.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkplatformobjectwriter_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkplatformobjectwriter_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const OFFSET_WRITER_CONSTRUCT: u32 = 0x00e0_2ef0;

    const CONVERTER_DOUBLE: u32 = 0x0900_0300;

    const OK_DOUBLE: u32 = 0x0900_0200;

    struct Rig {
        log: Log,
        this: u32,
        stream: u32,
    }

    const TELL_DOUBLE: u32 = 0x0900_0400;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, function) in slots {
            e.mem.set_u32(vtable + slot, *function);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn hk_platform_object_writer_write_object() {
        Diff::new(entry!(0x00e0_2a80, hkplatformobjectwriter_agent::hk_platform_object_writer_write_object(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00e0_2ef0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{

        let cache: u32 = 0;
let status_byte: u8 =  0;


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let converter = object(e, &[(0xc, CONVERTER_DOUBLE)]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, converter);
        e.mem.set_u32(this + 0xc, cache);
        let status = e.mem.alloc(4);
        e.mem.set_u8(status, status_byte);
        let stream = object(e, &[(0xc, OK_DOUBLE), (0x20, TELL_DOUBLE)]);
        e.register_double(OK_DOUBLE, move |_, _| Ret {
            eax: status,
            ..Ret::default()
        });
        log_double(e, &log, TELL_DOUBLE, 0x44);
        log_double(e, &log, OFFSET_WRITER_CONSTRUCT, 0);
        let r = Rig{log,
            this,
            stream,
        };
        log_double(e, &r.log, CONVERTER_DOUBLE, 0);
        let (object, class, extra) = (0x1000u32, 0x2000u32, 0x3000u32+case.word(0));
args![r.this, r.stream, object, class, extra].to_vec()
}).run().assert_same();
    }
}
mod hkplinearparametriccurve_computation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkplinearparametriccurve_computation;
    use engine_typed::havok::linear_casting::HkpLinearParametricCurve;
    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
    #[test]
    fn append_point_and_accumulated_distance() {
        Diff::new(entry!(
            0x00e4_7e80,
            hkplinearparametriccurve_computation::append_point_and_accumulated_distance(
                Ptr<HkpLinearParametricCurve>,
                Ptr,
            )
                -> u32
        ))
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let curve = e.mem.alloc(0x40);
            let points = e.mem.alloc(0x20);
            let distances = e.mem.alloc(8);
            let router = e.mem.alloc(0x20);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let count = if case.word(0) == 2 { 0 } else { 1 };
            for (offset, data) in [(0x20, points), (0x2c, distances)] {
                e.mem.set_u32(curve + offset, data);
                e.mem.set_u32(curve + offset + 4, count);
                e.mem.set_u32(curve + offset + 8, 2);
            }
            e.mem.set_f32(distances, 2.13);
            let point = e.mem.alloc(16);
            e.mem.set_f32(point, 3.15 + case.word(0) as f32 * 0.37);
            e.mem.set_f32(point + 4, 4.29);
            e.mem.set_f32(point + 8, -0.63);
            args![curve, point].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
mod hkplinkedcollidable_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::box_contacts::HkArrayBase;
    use engine_typed::havok::linear_casting::hkplinkedcollidable_dispatch;
    use engine_typed::havok::linear_casting::HkpLinkedCollidable;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUICK_SORT: u32 = 0x00d0_4200;

    const ALLOCATOR: u32 = 0x0300_0040;

    const ROUTER: u32 = 0x0300_0000;

    fn fill_entries(e: &mut Engine, collidable: Ptr<HkpLinkedCollidable>, pairs: &[(u32, u32)]) {
        let entries = collidable.at(HkpLinkedCollidable::m_collisionEntries);
        let data = e.mem.alloc(8 * pairs.len() as u32);
        for (i, (first, second)) in pairs.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *first);
            e.mem.set_u32(data + 8 * i as u32 + 4, *second);
        }
        e.set(entries, HkArrayBase::m_data, Ptr::new(data));
        e.set(entries, HkArrayBase::m_size, pairs.len() as i32);
        e.set(entries, HkArrayBase::m_capacityAndFlags, pairs.len() as u32);
    }

    #[test]
    fn hkp_linked_collidable_sort_entries() {
        Diff::new(entry!(
            0x00d0_8210,
            hkplinkedcollidable_dispatch::hkp_linked_collidable_sort_entries(
                Ptr<HkpLinkedCollidable>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(ROUTER, 0x100);
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.register(MEMORY_ROUTER, |_, _| ROUTER.into_ret());
            e.register(QUICK_SORT, |_, _| Ret::default());

            e.register(ARRAY_RESERVE, |e, a| {
                let block = e.mem.alloc(8 * a[2].max(1));
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let owner = e.mem.alloc(0x200);
            let collidable = Ptr::new(owner + 0x20);
            e.mem.set_i8(collidable.addr() + 0x10, -0x20);

            let a = e.mem.alloc(0x20);
            let b = e.mem.alloc(0x20);
            let c = e.mem.alloc(0x20);
            e.mem.set_u32(b + 0x14, collidable.addr());
            e.mem.set_u32(a + 0x14, 0x1234);
            e.mem.set_u32(c + 0x14, 0x1234 + case.word(0));
            fill_entries(e, collidable, &[(a, 0), (b, 0), (c, 0)]);
            args![collidable].to_vec()
        })
        .goes_by_address(&[0x00d0_4200])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linked_collidable_get_collision_entries_sorted() {
        Diff::new(entry!(
            0x00d0_8260,
            hkplinkedcollidable_dispatch::hkp_linked_collidable_get_collision_entries_sorted(
                Ptr<HkpLinkedCollidable>,
                Ptr<HkArrayBase>,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(ROUTER, 0x100);
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.register(MEMORY_ROUTER, |_, _| ROUTER.into_ret());
            e.register(QUICK_SORT, |_, _| Ret::default());

            e.register(ARRAY_RESERVE, |e, a| {
                let block = e.mem.alloc(8 * a[2].max(1));
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let owner = e.mem.alloc(0x200);
            let collidable = Ptr::new(owner + 0x20);
            e.mem.set_i8(collidable.addr() + 0x10, -0x20);
            fill_entries(
                e,
                collidable,
                &[(0x11, 0x21), (0x12, 0x22), (0x13, 0x23 + case.word(0))],
            );
            let out = e.new_object::<HkArrayBase>();
            args![collidable, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkplinearparametriccurve_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkplinearparametriccurve_geometry;
    use engine_typed::havok::linear_casting::HkpLinearParametricCurve;
    const FLOAT_TO_INT: u32 = 0x00cb_fef0;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const JUST_BEFORE: u32 = 0x0106_682c;

    const JUST_PAST: u32 = 0x0101_3ea4;

    type Lanes = [f32; 4];

    const ONE: u32 = 0x0101_2068;

    const ONES: u32 = 0x010e_c7f0;

    const PARALLEL_LIMIT: u32 = 0x010d_5378;

    const QUARTER: u32 = 0x0101_622c;

    const QUARTER_DOUBLE: u32 = 0x0102_90b0;

    const THREE: u32 = 0x0101_7718;

    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr.wrapping_add(4 * lane as u32), *value);
        }
    }

    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

    fn tangent_curve(e: &mut Engine) -> Ptr<HkpLinearParametricCurve> {
        let this = curve(
            e,
            &[
                [0.15, -0.2, 0.3, 0.0],
                [10.37, 0.41, -0.19, 0.0],
                [9.82, 10.63, 0.57, 0.0],
                [10.11, 9.74, 10.89, 0.0],
            ],
        );
        e.mem.set_f32(this.addr() + 8, 0.37);
        this
    }

    fn curve(e: &mut Engine, points: &[Lanes]) -> Ptr<HkpLinearParametricCurve> {
        let this = e.new_object::<HkpLinearParametricCurve>();
        let data = e.mem.alloc(16 * points.len() as u32);
        for (index, lanes) in points.iter().enumerate() {
            store(e, data + 16 * index as u32, *lanes);
        }
        e.mem.set_u32(this.addr() + 0x20, data);
        e.mem.set_u32(this.addr() + 0x24, points.len() as u32);
        e.mem.set_u32(this.addr() + 0x28, points.len() as u32);
        this
    }

    #[test]
    fn hkp_linear_parametric_curve_get_tangent() {
        Diff::new(entry!(
            0x00e4_78d0,
            hkplinearparametriccurve_geometry::hkp_linear_parametric_curve_get_tangent(
                Ptr<HkpLinearParametricCurve>,
                f32,
                Ptr,
            )
        ))
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32 + case.word(0) as f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = tangent_curve(e);
            let parameter = [0.25f32, 1.13, 1.87, -0.35, 3.42][case.word(0) as usize];

            let out = e.mem.alloc(16);
            e.mem.write(out, &[0x6b; 16]);
            args![this, parameter, out].to_vec()
        })
        .goes_by_address(&[0x00cb_fef0])
        .run()
        .assert_same();
    }
}
mod hkplinearparametriccurve_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkplinearparametriccurve_link;
    use engine_typed::havok::linear_casting::HkpLinearParametricCurve;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLOAT_TO_INT: u32 = 0x00cb_fef0;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const JUST_BEFORE: u32 = 0x0106_682c;

    const JUST_PAST: u32 = 0x0101_3ea4;

    type Lanes = [f32; 4];

    const ONE: u32 = 0x0101_2068;

    const ONES: u32 = 0x010e_c7f0;

    const PARALLEL_LIMIT: u32 = 0x010d_5378;

    const QUARTER: u32 = 0x0101_622c;

    const QUARTER_DOUBLE: u32 = 0x0102_90b0;

    const THREE: u32 = 0x0101_7718;

    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr.wrapping_add(4 * lane as u32), *value);
        }
    }

    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

    fn corner_curve(e: &mut Engine) -> Ptr<HkpLinearParametricCurve> {
        curve(
            e,
            &[
                [0.1, -0.2, 0.05, 0.0],
                [3.3, 0.15, -0.1, 0.0],
                [3.1, 4.7, 0.25, 0.0],
            ],
        )
    }

    fn install_slots(
        e: &mut Engine,
        this: Ptr<HkpLinearParametricCurve>,
        answer: f64,
        fill: Option<Lanes>,
    ) -> Log {
        let log: Log = Rc::new(RefCell::new(vec![]));
        let sink = log.clone();
        e.register_double(SLOT_DOUBLE, move |e, a| {
            sink.borrow_mut().push(a.to_vec());
            if let Some(lanes) = fill {
                store(e, a[2], lanes);
            }
            Ret {
                st0: answer,
                ..Ret::default()
            }
        });
        e.put_vtable(CURVE_TEST_VTABLE, &[0, 0, 0, 0, SLOT_DOUBLE, SLOT_DOUBLE]);
        e.mem.set_u32(this.addr(), CURVE_TEST_VTABLE);
        log
    }

    const CURVE_TEST_VTABLE: u32 = 0x0900_0200;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const SLOT_DOUBLE: u32 = 0x0900_0201;

    fn curve(e: &mut Engine, points: &[Lanes]) -> Ptr<HkpLinearParametricCurve> {
        let this = e.new_object::<HkpLinearParametricCurve>();
        let data = e.mem.alloc(16 * points.len() as u32);
        for (index, lanes) in points.iter().enumerate() {
            store(e, data + 16 * index as u32, *lanes);
        }
        e.mem.set_u32(this.addr() + 0x20, data);
        e.mem.set_u32(this.addr() + 0x24, points.len() as u32);
        e.mem.set_u32(this.addr() + 0x28, points.len() as u32);
        this
    }

    fn set_distances(e: &mut Engine, this: Ptr<HkpLinearParametricCurve>, values: &[f32]) {
        let data = e.mem.alloc(4 * values.len() as u32);
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(data + 4 * index as u32, *value);
        }
        e.mem.set_u32(this.addr() + 0x2c, data);
        e.mem.set_u32(this.addr() + 0x30, values.len() as u32);
        e.mem.set_u32(this.addr() + 0x34, values.len() as u32);
    }

    fn tangent_curve(e: &mut Engine) -> Ptr<HkpLinearParametricCurve> {
        let this = curve(
            e,
            &[
                [0.0; 4],
                [10.0, 0.0, 0.0, 0.0],
                [10.0, 10.0, 0.0, 0.0],
                [10.0, 10.0, 10.0, 0.0],
            ],
        );
        e.mem.set_f32(this.addr() + 8, 0.5);
        this
    }

    const BINORMAL_WEIGHTS: u32 = 0x0126_8380;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_allocator(e: &mut Engine) -> Log {
        let frees: Log = Rc::new(RefCell::new(vec![]));
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, ALLOCATE_BY_VALUE, 0, ALLOCATE_BY_POINTER, FREE],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_BY_VALUE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(ALLOCATE_BY_POINTER, |e, a| {
            let size = e.mem.u32(a[1]) + 8;
            e.mem.set_u32(a[1], size);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let sink = frees.clone();
        e.register_double(FREE, move |_, a| {
            sink.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        frees
    }

    fn install_reserve(e: &mut Engine) -> Log {
        let log: Log = Rc::new(RefCell::new(vec![]));
        let sink = log.clone();
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            sink.borrow_mut().push(vec![a[1], a[2]]);
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let block = e.mem.alloc(element * (size + 4));
            let old = e.mem.u32(array);
            for byte in 0..element * size {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, size + 4);
            Ret::default()
        });
        log
    }

    const ALLOCATE_BY_POINTER: u32 = 0x0900_0102;

    const ALLOCATE_BY_VALUE: u32 = 0x0900_0101;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0000;

    const FREE: u32 = 0x0900_0103;

    #[test]
    fn hkp_linear_parametric_curve_get_nearest_point() {
        Diff::new(entry!(
            0x00e4_74e0,
            hkplinearparametriccurve_link::hkp_linear_parametric_curve_get_nearest_point(
                Ptr<HkpLinearParametricCurve>,
                f32,
                Ptr,
                Ptr,
            )
                -> f32
        ))
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = corner_curve(e);
            if case.word(0) < 2 {
                e.mem.set_u8(this.addr() + 0xc, 1);
                let _log = install_slots(e, this, 7.53, None);
            }

            let query = e.mem.alloc(16);
            let out = e.mem.alloc(16);
            e.mem.write(out, &[0x6b; 16]);
            let (start, point) = match case.word(0) {
                0 => (0.17f32, [0.43, 1.37, 0.09, 0.0]),
                1 => (0.13, [1.91, 4.53, 0.11, 0.0]),
                // Projection lies before segment 1, so walk back to segment 0.
                2 => (1.15, [4.31, -2.73, 0.17, 0.0]),
                // Past segment 0 and behind segment 1: hits the vertex angle choice.
                3 => (0.2, [5.1, -0.8, 0.0, 0.0]),
                // Past segment 0 and along segment 1: walks forward.
                _ => (0.2, [3.6, 5.2, 0.2, 0.0]),
            };
            store(e, query, point);
            args![this, start, query, out].to_vec()
        })
        .goes_by_address(&[0x00cb_fef0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_get_length_from_start() {
        Diff::new(entry!(
            0x00e4_7c30,
            hkplinearparametriccurve_link::hkp_linear_parametric_curve_get_length_from_start(
                Ptr<HkpLinearParametricCurve>,
                f32,
            )
                -> f32
        ))
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = tangent_curve(e);
            set_distances(e, this, &[0.13, 10.71, 25.37, 31.83]);
            let parameter = [0.0f32, 0.37, 1.13, 1.67, 2.29, -0.45, 3.41][c.word(0) as usize];
            args![this, parameter].to_vec()
        })
        .goes_by_address(&[0x00cb_fef0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_get_binormal() {
        Diff::new(entry!(
            0x00e4_7cb0,
            hkplinearparametriccurve_link::hkp_linear_parametric_curve_get_binormal(
                Ptr<HkpLinearParametricCurve>,
                f32,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = corner_curve(e);
            store(e, BINORMAL_WEIGHTS, [1.0, 0.0, 0.0, 0.0]);
            store(e, this.addr() + 0x10, [0.0, 0.0, 1.0, 0.0]);
            let _log = install_slots(e, this, 0.0, Some([0.0, 1.0, 0.0, 0.0]));
            let out = e.mem.alloc(16);
            args![this, 0.75f32 + case.word(0) as f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_clone() {
        Diff::new(entry!(
            0x00e4_8090,
            hkplinearparametriccurve_link::hkp_linear_parametric_curve_clone(
                Ptr<HkpLinearParametricCurve>,
            ) -> Ptr<
                HkpLinearParametricCurve,
            >
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00e4_8030, 0x00e4_7e80])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let _frees = install_allocator(e);
            install_reserve(e);
            let this = corner_curve(e);

            set_distances(e, this, &[0.0, 11.0, 22.0, 33.0, 44.0, 55.0]);
            e.mem.set_u8(this.addr() + 0xc, 1);
            e.mem.set_f32(this.addr() + 8, 0.25);
            store(
                e,
                this.addr() + 0x10,
                [0.5 + case.word(0) as f32, 0.25, 2.0, 7.0],
            );
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpkdtreeworldmanager_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkpkdtreeworldmanager_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ALLOCATE_BUFFERS: u32 = 0x00d9_d800;

    const BUILD_TREE: u32 = 0x00d9_db30;

    const CINFO_CONSTRUCT: u32 = 0x00d9_76d0;

    const COMPLETE_DISTRIBUTED_BUILD: u32 = 0x00d9_d950;

    const DEALLOCATE_BUFFERS: u32 = 0x00d9_d840;

    const JOB_QUEUE_PROCESS_ALL: u32 = 0x00d0_51b0;

    const MEDIATOR_CONSTRUCT: u32 = 0x00d9_df50;

    const MEDIATOR_NUM_PRIMITIVES: u32 = 0x00d9_e000;

    const PROJECT_PRIMITIVES: u32 = 0x00d9_dab0;

    const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;

    const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;

    const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;

    const TREE_CONSTRUCT: u32 = 0x00d9_7970;

    const TREE_DESTRUCT: u32 = 0x00d9_7850;

    fn manager(
        e: &mut Engine,
        log: &Log,
        old_tree: u32,
        blocks: Vec<u32>,
        grants: Vec<(u32, i32)>,
    ) -> Manager {
        let heap = heap_allocator(e, log, blocks);
        let stack = stack_allocator(e, log, grants);
        install_router(e, heap, stack);
        for address in [
            MEDIATOR_CONSTRUCT,
            CINFO_CONSTRUCT,
            TREE_DESTRUCT,
            PROJECT_PRIMITIVES,
            BUILD_TREE,
            DEALLOCATE_BUFFERS,
            COMPLETE_DISTRIBUTED_BUILD,
            SEMAPHORE_DESTRUCT,
            SEMAPHORE_ACQUIRE,
            JOB_QUEUE_PROCESS_ALL,
        ] {
            log_double(e, log, address, 0);
        }
        log_double(e, log, MEDIATOR_NUM_PRIMITIVES, 7);
        for address in [TREE_CONSTRUCT, SEMAPHORE_CONSTRUCT] {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let sink = Rc::clone(log);
        e.register_double(ALLOCATE_BUFFERS, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_BUFFERS, a.to_vec()));
            e.mem.set_u32(a[0], 0x5000);
            e.mem.set_u32(a[0] + 4, 0x6000);
            Ret::default()
        });
        let broad_phase = broad_phase_object(e, log);
        let sink = Rc::clone(log);
        e.register_double(BROAD_PHASE + 0x40, move |e, a| {
            sink.borrow_mut().push((BROAD_PHASE + 0x40, a.to_vec()));
            super::hkplimitedhingeconstraintdata_scene::store_vec(e, a[1], [1.0, 2.0, 3.0, 0.0]);
            super::hkplimitedhingeconstraintdata_scene::store_vec(e, a[2], [4.0, 5.0, 6.0, 0.0]);
            Ret::default()
        });
        monitor(e, 0x100);
        let world = e.mem.alloc(0x200);
        e.mem.set_u32(world + 0x58, broad_phase);
        e.mem.set_u32(world + 0x78, 0x7878);
        let fixed = e.mem.alloc(0x60);
        e.mem.set_u32(world + 0x20, fixed);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x1c, world);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, old_tree);
        let collidables = e.mem.alloc(0x10);
        e.mem.set_u32(collidables, 0x1234_5000);
        e.mem.set_u32(collidables + 4, 5);
        Manager {
            this,
            world,
            slot,
            collidables,
        }
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn tree(e: &mut Engine) -> u32 {
        let tree = e.mem.alloc(0x50);
        e.mem.set_u32(tree, 0x1111);
        e.mem.set_u32(tree + 0x10, 0x2222);
        e.mem.set_u32(tree + 0x14, 5);
        e.mem.set_u32(tree + 0x18, 7);
        e.mem.set_u32(tree + 0x1c, 0x3333);
        tree
    }

    const BROAD_PHASE: u32 = 0x0900_0000;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    struct Manager {
        this: u32,
        world: u32,
        slot: u32,
        collidables: u32,
    }

    fn broad_phase_object(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x48);
        for slot in (0..0x48).step_by(4) {
            log_double(e, log, BROAD_PHASE + slot, 0);
            e.mem.set_u32(vtable + slot, BROAD_PHASE + slot);
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }

    fn heap_allocator(e: &mut Engine, log: &Log, blocks: Vec<u32>) -> u32 {
        let object = logging_object(e, log, HEAP);
        let sink = Rc::clone(log);
        let mut next = blocks.into_iter();
        e.register_double(HEAP + 4, move |_, a| {
            sink.borrow_mut().push((HEAP + 4, a.to_vec()));
            Ret {
                eax: next.next().unwrap_or(0),
                ..Ret::default()
            }
        });
        object
    }

    fn install_router(e: &mut Engine, heap: u32, stack: u32) {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, stack);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    fn stack_allocator(e: &mut Engine, log: &Log, grants: Vec<(u32, i32)>) -> u32 {
        let object = logging_object(e, log, STACK);
        let sink = Rc::clone(log);
        let mut next = grants.into_iter();
        e.register_double(STACK + 0xc, move |e, a| {
            sink.borrow_mut().push((STACK + 0xc, a.to_vec()));
            let (block, bytes) = next.next().unwrap();
            e.mem.set_i32(a[1], bytes);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        object
    }

    const HEAP: u32 = 0x0900_1000;

    const STACK: u32 = 0x0900_2000;

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn pointer_array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 9);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    fn populate_world(e: &mut Engine, world: u32) -> Vec<u32> {
        let list_of = |e: &mut Engine, items: &[u32]| {
            let list = e.mem.alloc(0x20);
            for (n, item) in items.iter().enumerate() {
                e.mem.set_u32(list + 4 * n as u32, *item);
            }
            list
        };
        let island = |e: &mut Engine, entities: &[u32]| {
            let list = list_of(e, entities);
            let island = e.mem.alloc(0x60);
            e.mem.set_u32(island + 0x48, list);
            e.mem.set_u32(island + 0x4c, entities.len() as u32);
            island
        };
        let array_at = |e: &mut Engine, at: u32, items: &[u32]| {
            let list = list_of(e, items);
            e.mem.set_u32(at, list);
            e.mem.set_u32(at + 4, items.len() as u32);
        };
        let entities: Vec<u32> = (0..7).map(|_| e.mem.alloc(0x30)).collect();
        let first = island(e, &entities[0..2]);
        let second = island(e, &entities[2..3]);
        let third = island(e, &entities[3..4]);
        array_at(e, world + 0x28, &[first, second]);
        array_at(e, world + 0x34, &[third]);
        let counted = e.mem.alloc(0x20);
        e.mem.set_u32(counted + 0x10, SHAPE);
        let ignored = e.mem.alloc(0x20);
        array_at(e, world + 0x110, &[counted, ignored]);
        let fixed = island(e, &entities[4..7]);
        e.mem.set_u32(world + 0x20, fixed);
        e.mem.set_u32(world + 0x24, entities[5]);
        vec![
            entities[0] + 0x10,
            entities[1] + 0x10,
            entities[2] + 0x10,
            entities[3] + 0x10,
            counted + 0x10,
            entities[4] + 0x10,
            entities[6] + 0x10,
        ]
    }

    const SHAPE: u32 = 0x5555;

    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b50;

    fn distributed(
        e: &mut Engine,
        log: &Log,
        blocks: [u32; 3],
    ) -> (Manager, u32, Rc<RefCell<Vec<u8>>>) {
        let m = manager(
            e,
            log,
            0,
            blocks.to_vec(),
            vec![(0xa000, 0x20), (0xb000, 0)],
        );
        let snapshot = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&snapshot);
        let queue_log = Rc::clone(log);
        e.register_double(JOB_QUEUE_ADD_JOB, move |e, a| {
            queue_log.borrow_mut().push((JOB_QUEUE_ADD_JOB, a.to_vec()));
            *sink.borrow_mut() = e.mem.bytes(a[1], 0x60);
            Ret::default()
        });
        let workers = logging_object(e, log, WORKERS);
        (m, workers, snapshot)
    }

    const WORKERS: u32 = 0x0900_3000;

    #[test]
    fn gather_collidables_from_world() {
        Diff::new(entry!(
            0x00d0_a6a0,
            hkpkdtreeworldmanager_numeric::gather_collidables_from_world(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let m = manager(e, &log, 0, Vec::new(), Vec::new());
            log_double(e, &log, BROAD_PHASE + 0x24, 4);
            log_double(e, &log, ARRAY_RESERVE, 0);
            let _expected = populate_world(e, m.world);
            let array = pointer_array(e, 0x10 + case.word(0));
            args![m.this, array].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn runs_a_job_on_the_queue_and_waits() {
        Diff::new(entry!(
            0x00d0_a810,
            hkpkdtreeworldmanager_numeric::runs_a_job_on_the_queue_and_waits(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let new_block = tree(e);
            let job_block = e.mem.alloc(0x10);
            let semaphore = e.mem.alloc(4);
            let (m, workers, _snapshot) = distributed(e, &log, [new_block, job_block, semaphore]);
            args![
                m.this,
                m.slot,
                m.collidables,
                0x7100u32 + case.word(0),
                workers
            ]
            .to_vec()
        })
        .goes_by_address(&[
            0x00d9_76d0,
            0x00c8_5750,
            0x00d9_7970,
            0x00d9_d800,
            0x00d0_4350,
            0x00d0_4b50,
            0x00d0_51b0,
            0x00d0_4380,
            0x00d9_d950,
            0x00d9_d840,
            0x00d0_4370,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn update_from_world() {
        Diff::new(entry!(
            0x00d0_ac70,
            hkpkdtreeworldmanager_numeric::update_from_world(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let new_block = tree(e);
            let m = manager(e, &log, 0, vec![new_block], Vec::new());
            log_double(e, &log, BROAD_PHASE + 0x24, 3);

            let data = Rc::new(RefCell::new(0u32));
            let sink = Rc::clone(&log);
            let kept = Rc::clone(&data);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                let block = e.mem.alloc(0x10);
                *kept.borrow_mut() = block;
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.mem.set_u8(m.this + 0x20, case.word(0) as u8);
            args![m.this, 0u32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00d0_a6a0, 0x00d0_ac40, 0x00c8_5750])
        .run()
        .assert_same();
    }
}
mod hkplimitedhingeconstraintdata_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkplimitedhingeconstraintdata_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn orthonormal_double(e: &mut Engine, log: &Log, answers: Vec<u8>) {
        let log = Rc::clone(log);
        let mut answers = answers.into_iter();
        e.register_double(IS_ORTHONORMAL, move |e, a| {
            log.borrow_mut().push((IS_ORTHONORMAL, a.to_vec()));
            e.mem.set_u8(a[1], answers.next().unwrap());
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const IS_ORTHONORMAL: u32 = 0x00cb_2e70;

    pub(crate) const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;

    #[test]
    fn hkp_limited_hinge_constraint_data_is_valid() {
        Diff::new(entry!(0x00cb_9020, hkplimitedhingeconstraintdata_query::hkp_limited_hinge_constraint_data_is_valid(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00cb_2e70]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,3,4])]).setup(|e,case|{

        let (answers, motor, limit, _expected, _asked) = [
            (vec![1u8, 1], 0u8, 0u8, 1u8, 2usize),
            (vec![1, 1], 1, 0, 0, 2),
            (vec![1, 1], 1, 1, 1, 2),
            (vec![1, 0], 0, 0, 0, 2),
            (vec![0, 1], 0, 0, 0, 1),
        ].into_iter().nth(case.word(0) as usize).unwrap();

        e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ORTHONORMAL_TOLERANCE, 0x3a83_126fu32);
            let log = new_log();
            orthonormal_double(e, &log, answers);
            let this = e.mem.alloc(0x100);
            e.mem.set_u8(this + 0xa2, motor);
            e.mem.set_u8(this + 0xc2, limit);
            let result = e.mem.alloc(4);
            e.mem.set_u8(result, 0x55);
args![this, result].to_vec()
}).run().assert_same();
    }
}
mod hkplinearparametriccurve_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::box_contacts::HkArrayBase;
    use engine_typed::havok::linear_casting::hkplinearparametriccurve_record;
    use engine_typed::havok::linear_casting::HkpLinearParametricCurve;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLOAT_TO_INT: u32 = 0x00cb_fef0;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const JUST_BEFORE: u32 = 0x0106_682c;

    const JUST_PAST: u32 = 0x0101_3ea4;

    type Lanes = [f32; 4];

    const ONE: u32 = 0x0101_2068;

    const ONES: u32 = 0x010e_c7f0;

    const PARALLEL_LIMIT: u32 = 0x010d_5378;

    const QUARTER: u32 = 0x0101_622c;

    const QUARTER_DOUBLE: u32 = 0x0102_90b0;

    const THREE: u32 = 0x0101_7718;

    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr.wrapping_add(4 * lane as u32), *value);
        }
    }

    fn curve(e: &mut Engine, points: &[Lanes]) -> Ptr<HkpLinearParametricCurve> {
        let this = e.new_object::<HkpLinearParametricCurve>();
        let data = e.mem.alloc(16 * points.len() as u32);
        for (index, lanes) in points.iter().enumerate() {
            store(e, data + 16 * index as u32, *lanes);
        }
        e.mem.set_u32(this.addr() + 0x20, data);
        e.mem.set_u32(this.addr() + 0x24, points.len() as u32);
        e.mem.set_u32(this.addr() + 0x28, points.len() as u32);
        this
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn corner_curve(e: &mut Engine) -> Ptr<HkpLinearParametricCurve> {
        curve(
            e,
            &[[0.0; 4], [10.0, 0.0, 0.0, 0.0], [10.0, 10.0, 0.0, 0.0]],
        )
    }

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_allocator(e: &mut Engine) -> Log {
        let frees: Log = Rc::new(RefCell::new(vec![]));
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, ALLOCATE_BY_VALUE, 0, ALLOCATE_BY_POINTER, FREE],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_BY_VALUE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(ALLOCATE_BY_POINTER, |e, a| {
            let size = e.mem.u32(a[1]) + 8;
            e.mem.set_u32(a[1], size);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let sink = frees.clone();
        e.register_double(FREE, move |_, a| {
            sink.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        frees
    }

    const ALLOCATE_BY_POINTER: u32 = 0x0900_0102;

    const ALLOCATE_BY_VALUE: u32 = 0x0900_0101;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0000;

    const FREE: u32 = 0x0900_0103;

    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

    #[test]
    fn hkp_linear_parametric_curve_get_point() {
        Diff::new(entry!(
            0x00e4_7440,
            hkplinearparametriccurve_record::hkp_linear_parametric_curve_get_point(
                Ptr<HkpLinearParametricCurve>,
                f32,
                Ptr,
            )
        ))
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32 + case.word(0) as f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = curve(
                e,
                &[
                    [0.15, -0.25, 0.35, 0.45],
                    [10.37, 20.19, 30.83, 40.11],
                    [1.29, 2.71, 3.13, 4.67],
                ],
            );
            let out = e.mem.alloc(16);
            e.mem.write(out, &[0x6b; 16]);
            let parameter = [0.37f32, -0.29, 2.41][case.word(0) as usize];
            args![this, parameter, out].to_vec()
        })
        .goes_by_address(&[0x00cb_fef0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_get_points_to_draw() {
        Diff::new(entry!(
            0x00e4_7fa0,
            hkplinearparametriccurve_record::hkp_linear_parametric_curve_get_points_to_draw(
                Ptr<HkpLinearParametricCurve>,
                Ptr<HkArrayBase>,
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let _frees = install_allocator(e);
            let this = corner_curve(e);
            let out = e.mem.alloc(12);

            let old = e.mem.alloc(16);
            e.mem.set_u32(out, old);
            e.mem.set_u32(out + 8, case.word(0));
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::scalar_havok;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    #[test]
    fn hkp_limited_hinge_constraint_data_set_body_to_notify() {
        Diff::new(entry!(0x00cb_8a90, scalar_havok::hkp_limited_hinge_constraint_data_set_body_to_notify(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),c.word(0)]}).run().assert_same();
    }
}
mod hkpkeyframedrigidmotion_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkpkeyframedrigidmotion_scene;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_keyframed_rigid_motion_get_inertia_local() {
        Diff::new(entry!(
            0x00d1_e010,
            hkpkeyframedrigidmotion_scene::hkp_keyframed_rigid_motion_get_inertia_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x120);
            let out = e.mem.alloc(0x40);
            e.mem
                .write(out, &[if case.word(0) == 0 { 0xff } else { 0x55 }; 0x40]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_keyframed_rigid_motion_get_inertia_world() {
        Diff::new(entry!(
            0x00d1_e030,
            hkpkeyframedrigidmotion_scene::hkp_keyframed_rigid_motion_get_inertia_world(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x120);
            let out = e.mem.alloc(0x40);
            e.mem
                .write(out, &[if case.word(0) == 0 { 0xff } else { 0x55 }; 0x40]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_keyframed_rigid_motion_get_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_e050,
            hkpkeyframedrigidmotion_scene::hkp_keyframed_rigid_motion_get_inertia_inv_local(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x120);
            let out = e.mem.alloc(0x40);
            e.mem
                .write(out, &[if case.word(0) == 0 { 0xff } else { 0x55 }; 0x40]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_keyframed_rigid_motion_get_inertia_inv_world() {
        Diff::new(entry!(
            0x00d1_e070,
            hkpkeyframedrigidmotion_scene::hkp_keyframed_rigid_motion_get_inertia_inv_world(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x120);
            let out = e.mem.alloc(0x40);
            e.mem
                .write(out, &[if case.word(0) == 0 { 0xff } else { 0x55 }; 0x40]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkplatformobjectwriter_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkplatformobjectwriter_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const CONVERTER_CONSTRUCT: u32 = 0x00e0_3120;

    const HOST_RULES: u32 = 0x011b_7b88;

    const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn construct_doubles(e: &mut Engine, log: &Log) {
        e.set_global(HOST_RULES, 0x0403_0201u32);
        e.register_double(LAYOUT_RULES_COPY, |e, a| {
            let rules = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], rules);
            Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(CONVERTER_CONSTRUCT, move |e, a| {
            sink.borrow_mut()
                .push((CONVERTER_CONSTRUCT, vec![a[0], e.mem.u32(a[1]), a[2], a[3]]));
            let rules = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0xc, rules);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        log_double(e, log, MAP_RESERVE, 0);
    }

    fn pool(e: &mut Engine, log: &Log, refuse: u32) -> u32 {
        let vtable = e.mem.alloc(0x20);
        for (slot, double) in [(4, POOL_ALLOC), (8, POOL_FREE), (0x10, POOL_FREE_ARRAY)] {
            e.mem.set_u32(vtable + slot, double);
        }
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(POOL_ALLOC, move |e, a| {
            sink.borrow_mut().push((POOL_ALLOC, a.to_vec()));
            let block = if a[1] == refuse { 0 } else { e.mem.alloc(a[1]) };
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        log_double(e, log, POOL_FREE, 0);
        log_double(e, log, POOL_FREE_ARRAY, 0);
        allocator
    }

    const POOL_ALLOC: u32 = 0x0900_0004;

    const POOL_FREE: u32 = 0x0900_0008;

    const POOL_FREE_ARRAY: u32 = 0x0900_0010;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const NO_OP_DESTRUCTOR: u32 = 0x00a2_9680;

    const DEEP_COPY: u32 = 0x00e4_afe0;

    const MAP_GET: u32 = 0x00cb_1980;

    #[test]
    fn hk_platform_object_writer_construct() {
        Diff::new(entry!(0x00e0_2bb0, hkplatformobjectwriter_scene::hk_platform_object_writer_construct(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00e0_3120,0x00e0_2a70]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00dc_1680, 0x00e0_2de0])
            .setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        pool(e, &log, 0);
        construct_doubles(e, &log);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, 0xdead);
        let rules = e.mem.alloc(4);
        e.mem.set_u32(rules, 0x0403_0201+case.word(0));
args![this, rules].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_platform_object_writer_cache_get() {
        Diff::new(entry!(0x00e0_2cb0, hkplatformobjectwriter_scene::hk_platform_object_writer_cache_get(Ptr, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).goes_by_address(&[0x00cb_1980])
            .setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        pool(e, &log, 0);
        e.register_double(MAP_GET, |e, a| {
            e.mem.set_u32(a[2], 0xabcd);
            Ret::default()
        });
        log_double(e, &log, DEEP_COPY, 0);
        let cache = e.mem.alloc(0x24);
args![cache, 0x77u32+case.word(0), 0x88u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_platform_object_writer_cache_destruct() {
        Diff::new(entry!(
            0x00e0_2d40,
            hkplatformobjectwriter_scene::hk_platform_object_writer_cache_destruct(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00cb_1a90, 0x00a2_9680])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            pool(e, &log, 0);
            for double in [EASY_FREE, MAP_CLEAR_AND_DEALLOCATE, NO_OP_DESTRUCTOR] {
                log_double(e, &log, double, 0);
            }
            let cache = e.mem.alloc(0x24);
            e.mem.set_u32(cache + 0x20, 0x8000_0000 + case.word(0));
            args![cache].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_platform_object_writer_cache_construct() {
        Diff::new(entry!(0x00e0_2de0, hkplatformobjectwriter_scene::hk_platform_object_writer_cache_construct(Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let _allocator = pool(e, &log, 0);
        log_double(e, &log, MAP_RESERVE, 0);
        let cache = e.mem.alloc(0x24);
        e.mem.write(cache, &[if case.word(0)==0 {0xcd}else{0x55}; 0x24]);
args![cache].to_vec()
}).goes_by_address(&[0x00cb_1fe0]).run().assert_same();
    }
}
mod hkplimitedhingeconstraintdata_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkplimitedhingeconstraintdata_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn set_constants(e: &mut Engine) {
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
    }

    fn vector_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|lane| e.mem.u32(a[2] + 4 * lane)));
            log.borrow_mut().push((address, words));
            Ret::default()
        });
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn hkp_limited_hinge_constraint_data_set_in_world_space() {
        Diff::new(entry!(0x00cb_8b60, hkplimitedhingeconstraintdata_scene::hkp_limited_hinge_constraint_data_set_in_world_space(Ptr, Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x004b_4ab0,0x00c7_f690]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        set_constants(e);
        let log = new_log();
        vector_double(e, &log, 0x004b_4ab0);
        vector_double(e, &log, SET_TRANSFORMED_INVERSE_POS);
        let this = e.mem.alloc(0x100);
        let axis = e.mem.alloc(0x10);
        store_vec(e, axis, [0.0, 0.0, 2.0+case.word(0) as f32, 0.5]);
        let pivot = e.mem.alloc(0x10);
        let (transform_a, transform_b) = (0x1000u32, 0x2000u32);
args![this, transform_a, transform_b, pivot, axis].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_limited_hinge_constraint_data_set_in_body_space() {
        Diff::new(entry!(0x00cb_8da0, hkplimitedhingeconstraintdata_scene::hkp_limited_hinge_constraint_data_set_in_body_space(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        set_constants(e);
        let this = e.mem.alloc(0x100);
        let [pivot_a, pivot_b, axis_a, axis_b, perpendicular_a, perpendicular_b] =
            [0; 6].map(|_| e.mem.alloc(0x10));
        store_vec(e, pivot_a, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, pivot_b, [5.0, 6.0, 7.0, 8.0]);
        store_vec(e, axis_a, [0.0, 0.0, 2.0, 0.5]);
        store_vec(e, perpendicular_a, [0.0, 3.0, 0.0, 0.0]);
        store_vec(e, axis_b, [0.0, 4.0, 0.0, 0.0]);
        store_vec(e, perpendicular_b, [2.0+case.word(0) as f32, 0.0, 0.0, 1.0]);
args![this,
                pivot_a,
                pivot_b,
                axis_a,
                axis_b,
                perpendicular_a,
                perpendicular_b].to_vec()
}).run().assert_same();
    }
}
mod hkpkeyframedrigidmotion_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkpkeyframedrigidmotion_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MOTION_CONSTRUCT: u32 = 0x00c8_6530;

    #[test]
    fn hkp_keyframed_rigid_motion_construct() {
        Diff::new(entry!(0x00d1_dfa0, hkpkeyframedrigidmotion_sdk::hkp_keyframed_rigid_motion_construct(Ptr, Ptr, Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(MOTION_CONSTRUCT, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x120);
        e.mem.write(this + 0xc0, &[0xff; 16]);
        e.mem.set_u32(this + 0x118, 0x1234);
        e.mem.set_u16(this + 0x11c, 9);
args![this, 5u32+case.word(0), 6u32].to_vec()
}).goes_by_address(&[0x00c8_6530]).run().assert_same();
    }
}
mod hkpkdtreeworldlinearcaster_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::linear_casting::hkpkdtreeworldlinearcaster_traversal;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn add_hit_setup(e: &mut Engine, log: &Log, verdict: u8, held: u32) -> (u32, u32, u32) {
        let filter = logging_object(e, log, FILTER);
        let byte = e.mem.alloc(4);
        e.mem.set_u8(byte, verdict);
        log_double(e, log, FILTER + 4, byte);
        log_double(e, log, HANDLER, 0);
        let dispatcher = e.mem.alloc(0xa40);
        e.mem.set_u8(dispatcher + (0xf << 5) + 3, 2);
        e.mem.set_u32(dispatcher + 0x9ac + 2 * 20, HANDLER);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0xc, 3);
        let candidate = e.mem.alloc(0x10);
        e.mem.set_u32(candidate, object);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 8, filter);
        e.mem.set_u32(this + 0xc, 0x1111);
        e.mem.set_u32(this + 0x10, 0x2222);
        e.mem.set_u32(this + 0x14, held);
        e.mem.set_u32(this + 0x18, 2);
        e.mem.set_u32(this + 0x20, dispatcher);
        (this, candidate, filter)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    const FILTER: u32 = 0x0900_1000;

    const HANDLER: u32 = 0x0900_3000;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn hkp_kd_tree_world_linear_caster_add_mid_phase_hit() {
        Diff::new(
            entry!(0x00d9_8430, hkpkdtreeworldlinearcaster_traversal::hkp_kd_tree_world_linear_caster_add_mid_phase_hit(Ptr, Ptr, Ptr) -> Ptr),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                let (this, candidate, _filter) = add_hit_setup(e, &log, case.word(0) as u8, 0x5000);
                let result = e.mem.alloc(4);
                e.mem.set_u8(result, 0xee);
                args![this, result, candidate].to_vec()
            })
            .run()
            .assert_same();
    }
}
