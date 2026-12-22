//! Differential fixtures for Havok convex geometry.
use engine as _;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpconvexradiusbuilder_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexradiusbuilder_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const HALF: u32 = 0x0101_6248;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MINUS_ONE: u32 = 0x0101_2054;

    const MINUS_THOUSAND: u32 = 0x0101_b31c;

    const MINUS_ZERO: u32 = 0x010c_4990;

    const ONE: u32 = 0x0101_2068;

    const RADIUS_MARGIN: u32 = 0x0102_3b88;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const TRIANGLE_EPSILON: u32 = 0x0101_7d00;

    const ZERO: u32 = 0x0101_1d78;

    const ALLOCATOR: u32 = 0x0900_0000;

    struct World<'a> {
        e: &'a mut Engine,
        log: Log,
        allocator: u32,
    }

    fn double(
        e: &mut Engine,
        log: &Log,
        address: u32,
        body: impl Fn(&mut Engine, &[u32]) -> u32 + 'static,
    ) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: body(e, a),
                ..Ret::default()
            }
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

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const GET_ORIGINAL_VERTICES: u32 = 0x00d5_9200;

    const GET_PLANE_EQUATIONS: u32 = 0x00d5_8d50;

    const SHAPE_RADIUS: u32 = 0x10;

    const SHAPE_TYPE: u32 = 0x0c;

    fn make_shape(e: &mut Engine, shape_type: u32, radius: f32) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_u32(shape + SHAPE_TYPE, shape_type);
        e.mem.set_f32(shape + SHAPE_RADIUS, radius);
        shape
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const CREATE_CONVEX_GEOMETRY: u32 = 0x00d5_a5e0;

    const CREATE_VERTICES_FROM_PLANES: u32 = 0x00d5_a6a0;

    const DISPLAY_CONVEX_CONSTRUCTOR: u32 = 0x00de_1d20;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    fn plane_doubles(world: &mut World) -> Seen {
        let record = seen();
        let noted = Rc::clone(&record);
        let (e, log) = (&mut world.e, &world.log);
        double(e, log, CREATE_VERTICES_FROM_PLANES, |e, a| {
            let data = e.mem.alloc(32);
            store_vec(e, data, [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, data + 16, [4.0, 5.0, 6.0, 0.0]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, 2);
            e.mem.set_u32(a[1] + 8, 2);
            0
        });
        double(e, log, SET_TRANSFORMED_POS, |e, a| {
            let mut v = load_vec(e, a[2]);
            v[0] += 10.0;
            store_vec(e, a[0], v);
            0
        });
        double(e, log, CREATE_CONVEX_GEOMETRY, move |e, a| {
            let data = e.mem.u32(a[0]);
            let count = e.mem.u32(a[0] + 4);
            let mut notes = noted.borrow_mut();
            notes.push([count as f32, e.mem.u32(a[0] + 8) as f32, 0.0, 0.0]);
            for index in 0..count {
                notes.push(load_vec(e, data + 16 * index));
            }
            0
        });
        double(e, log, DISPLAY_CONVEX_CONSTRUCTOR, |_, _| 0x7777);
        record
    }

    type Seen = Rc<RefCell<Vec<Vec4>>>;

    fn seen() -> Seen {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    #[test]
    fn get_plane_to_surface_distance() {
        Diff::new(entry!(0x00de_3110, hkpconvexradiusbuilder_agent::get_plane_to_surface_distance(Ptr) -> f32)).goes_by_address(&[0x00d5_8d50,0x00d5_9200,0x00c8_5750]).control_words(crate::ROUNDING_BY_THREAD).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(MINUS_ZERO, -0.0f32);
        e.set_global(ONE, 1.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(MINUS_THOUSAND, -1000.0f32);
        e.set_global(TRIANGLE_EPSILON, 0.001f32);
        e.set_global(RADIUS_MARGIN, 0.005f64);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
        double(e, &log, ALLOCATOR + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            e.mem.alloc(size)
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        double(e, &log, ARRAY_RESERVE, |e, a| {
            let (array, capacity, size) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * size);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * size;
            for offset in 0..used {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(data + offset, byte);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            0
        });
        let world = World { e, log,
            allocator,
        };
        let _allocator = world.allocator;
        let log=&world.log;
        let planes = world.e.mem.alloc(12);
        let plane_data = world.e.mem.alloc(32);
        store_vec(world.e, plane_data, [0.0, 1.0, 0.0, -2.1]);
        store_vec(world.e, plane_data + 16, [1.0, 0.0, 0.0, -10.3]);
        world.e.mem.set_u32(planes, plane_data);
        world.e.mem.set_u32(planes + 4, 2);
        double(world.e, log, GET_PLANE_EQUATIONS, move |_, _| planes);
        double(world.e, log, GET_ORIGINAL_VERTICES, |e, a| {
            let data = e.mem.alloc(32);
            store_vec(e, data, [0.0, 10.3, 0.0, 0.0]);
            store_vec(e, data + 16, [1.1, 3.3, 0.0, 0.0]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, 2);
            e.mem.set_u32(a[1] + 8, 5);
            0
        });
        let shape = make_shape(world.e, 6, (case.word(0) as f32 + 1.0) * 0.1);
args![shape].to_vec()
}).run().assert_same();
    }

    #[test]
    fn add_bounding_planes() {
        Diff::new(entry!(
            0x00de_3200,
            hkpconvexradiusbuilder_agent::add_bounding_planes(Ptr, Ptr, f32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(MINUS_ZERO, -0.0f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(MINUS_THOUSAND, -1000.0f32);
            e.set_global(TRIANGLE_EPSILON, 0.001f32);
            e.set_global(RADIUS_MARGIN, 0.005f64);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
            double(e, &log, ALLOCATOR + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                e.mem.alloc(size)
            });
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            double(e, &log, ARRAY_RESERVE, |e, a| {
                let (array, capacity, size) = (a[1], a[2], a[3]);
                let data = e.mem.alloc(capacity * size);
                let old = e.mem.u32(array);
                let used = e.mem.u32(array + 4) * size;
                for offset in 0..used {
                    let byte = e.mem.u8(old + offset);
                    e.mem.set_u8(data + offset, byte);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                0
            });
            let world = World { e, log, allocator };
            let _allocator = world.allocator;
            let log = &world.log;
            let shape = world.e.mem.alloc(0x20);
            let vtable = world.e.mem.alloc(0x40);
            world.e.mem.set_u32(vtable + 0x1c, 0x0920_0000);
            world.e.mem.set_u32(shape, vtable);
            double(world.e, log, 0x0920_0000, |e, a| {
                store_vec(e, a[3], [-1.0, -2.0, -3.0, 0.0]);
                store_vec(e, a[3] + 16, [4.0, 5.0, 6.0, 0.0]);
                0
            });
            let array = world.e.mem.alloc(12);
            let data = world.e.mem.alloc(32);
            store_vec(world.e, data, [9.0, 9.0, 9.0, 9.0]);
            world.e.mem.set_u32(array, data);
            world.e.mem.set_u32(array + 4, 1);
            world.e.mem.set_u32(array + 8, 2);
            args![array, shape, (case.word(0) as f32 + 1.0) * 0.25].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_convex_display_from_planes() {
        Diff::new(entry!(0x00de_3360, hkpconvexradiusbuilder_agent::create_convex_display_from_planes(Ptr, Ptr) -> u32)).goes_by_address(&[0x00d5_a6a0,0x00c8_5750,0x00c9_08c0,0x00c7_f640,0x00d5_a5e0,0x00de_1d20]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(MINUS_ZERO, -0.0f32);
        e.set_global(ONE, 1.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(MINUS_THOUSAND, -1000.0f32);
        e.set_global(TRIANGLE_EPSILON, 0.001f32);
        e.set_global(RADIUS_MARGIN, 0.005f64);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        double(e, &log, ALLOCATOR + 4, |e, a| e.mem.alloc(a[1]));
        double(e, &log, ALLOCATOR + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            e.mem.alloc(size)
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        double(e, &log, ARRAY_RESERVE, |e, a| {
            let (array, capacity, size) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * size);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * size;
            for offset in 0..used {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(data + offset, byte);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            0
        });
        let mut world = World { e, log,
            allocator,
        };
        let _record = plane_doubles(&mut world);
        let _allocator = world.allocator;
        let _log=&world.log;
        let planes = world.e.mem.alloc(12); world.e.mem.set_u32(planes+8, case.word(0));
        let transform = world.e.mem.alloc(0x40);
args![planes, transform].to_vec()
}).run().assert_same();
    }
}
mod hkpconvexlistshape_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexlistshape_conversion;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT_0126835C: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CHILD_CAST: u32 = 0x0090_5300;

    const ITERATOR_CHILD: u32 = 0x0090_5200;

    const ITERATOR_FIRST: u32 = 0x0090_5000;

    const ITERATOR_NEXT: u32 = 0x0090_5100;

    #[test]
    fn hkp_convex_list_shape_cast_ray_impl() {
        Diff::new(
            entry!(0x00d5_e500, hkpconvexlistshape_conversion::hkp_convex_list_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let hits: [bool; 3] = [case.word(0)!=0, false, true];
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(0x40);
                let records = e.mem.alloc(0x30);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.set_global(PROFILE_SLOT_0126835C, 5u32);
                e.register_double(TLS_GET_VALUE, move |_, a| {
                    assert_eq!(a, [5]);
                    Ret {
                        eax: stream,
                        ..Ret::default()
                    }
                });
                let mut slots = vec![0u32; 8];
                slots[2] = ITERATOR_FIRST;
                slots[3] = ITERATOR_NEXT;
                slots[5] = ITERATOR_CHILD;
                e.put_vtable(0x0090_2000, &slots);
                let mut child_slots = vec![0u32; 9];
                child_slots[8] = CHILD_CAST;
                e.put_vtable(0x0090_3000, &child_slots);
                let children: Vec<u32> = (0..3)
                    .map(|_| {
                        let child = e.mem.alloc(8);
                        e.mem.set_u32(child, 0x0090_3000);
                        child
                    })
                    .collect();
                e.register(ITERATOR_FIRST, |_, _| Ret::default());
                e.register(ITERATOR_NEXT, |_, a| Ret {
                    eax: if a[1] >= 2 { u32::MAX } else { a[1] + 1 },
                    ..Ret::default()
                });
                e.register_double(ITERATOR_CHILD, move |_, a| Ret {
                    eax: children[a[1] as usize],
                    ..Ret::default()
                });
                let casts = Rc::new(RefCell::new(Vec::new()));
                let cast_log = Rc::clone(&casts);
                e.register_double(CHILD_CAST, move |e, a| {
                    let index = cast_log.borrow().len();
                    cast_log.borrow_mut().push(a.to_vec());
                    e.mem.set_u8(a[1], hits[index] as u8);
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x14, 0x0090_2000);
                let collector = e.mem.alloc(0x60);
                e.mem.set_u32(collector + 0x40, 2);
                let (this, collector, _stream, _casts) = (this, collector, stream, casts);
                let result = e.mem.alloc(4);
                let input = e.mem.alloc(0x20);
                args![
                    Ptr::<()>::new(this),
                    Ptr::<()>::new(result),
                    Ptr::<()>::new(input),
                    Ptr::<()>::new(collector)
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconvexlistagent3_convex_pairs {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexlistagent3_convex_pairs;
    #[test]
    fn process() {
        Diff::new(entry!(0x00d3_2cd0, hkpconvexlistagent3_convex_pairs::process(Ptr, u32, Ptr, Ptr, Ptr) -> u32))

            .control_words(crate::ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,3])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let arena = e.mem.alloc(0x8000);
                let cursor = e.mem.alloc(32);
                e.mem.set_u32(cursor, arena);
                e.register_double(0x00c8_5750, move |_, _| cursor.into_ret());
                let pair = e.mem.alloc(0x80);
                let agent = e.mem.alloc(64);
                let query = e.mem.alloc(256);
                let context = e.mem.alloc(0x3100);
                let body = e.mem.alloc(0x50);
                let owner = e.mem.alloc(128);
                e.mem.set_u32(body, owner);
                e.mem.set_u32(owner + 0x48, if case.word(0) == 1 {3} else {1});
                e.mem.set_u32(pair + 4, body);
                e.mem.set_u16(agent + 12, 3);
                e.mem.set_f32(0x010c_eb6c, 100.0);
                if case.word(0) >= 2 {
                    let first_body = e.mem.alloc(0x50);
                    e.mem.set_u32(first_body, owner);
                    e.mem.set_u32(pair, first_body);
                    e.mem.set_u8(agent + 0xb, 0x20);
                    e.mem.set_u8(agent + 0xe, 1);
                    if case.word(0) == 2 {
                        e.mem.set_f32(first_body + 0x4c, 1.3);
                        e.mem.set_f32(body + 0x4c, 2.7);
                        e.mem.set_f32(query + 0xc, -2.5);
                    } else {
                        e.mem.set_f32(first_body + 0x4c, -0.0);
                        e.mem.set_f32(body + 0x4c, 0.0);
                        e.mem.set_f32(query + 0xc, 0.1);
                    }
                }
                e.register_double(0x00d3_3670, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00da_4aa0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d3_3260, |_, a| a[0].into_ret());
                e.register_double(0x00d4_1a30, |_, _| 0u32.into_ret());

                args![pair, 0u32, agent, query, context].to_vec()
            })
            .goes_by_address(&[0x00d3_3670,0x00c8_5750,0x00da_4aa0,0x00d3_3260,0x00d4_1a30]).run()
            .assert_same();
    }
}
mod hkpconvexpenetrationutil_convex_pairs {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexpenetrationutil_convex_pairs;
    #[test]
    fn hk_calc_multi_penetration_depth() {
        Diff::new(entry!(
            0x00df_aba0,
            hkpconvexpenetrationutil_convex_pairs::hk_calc_multi_penetration_depth(
                Ptr, Ptr, Ptr, i32, Ptr, Ptr
            ) -> u32
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[0, 1]),
            engine_core::typed::diff::Input::Of(&[1, 2, 3]),
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(32);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            let arena = e.mem.alloc(0x9000);
            let cursor = e.mem.alloc(32);
            e.mem.set_u32(cursor, arena);
            e.register_double(0x00c8_5750, move |_, _| cursor.into_ret());
            let matrix = e.mem.alloc(64);
            for i in 0..4 {
                e.mem.set_f32(matrix + i * 20, 1.0);
            }
            let reference = e.mem.alloc(32);
            e.mem.set_f32(reference + 16, 0.001);
            let shapes = e.mem.alloc(16);
            let outputs = e.mem.alloc(16);
            let count = case.word(1);
            for i in 0..count {
                let shape = e.mem.alloc(32);
                e.mem
                    .set_f32(shape + 16, ((case.word(0) + i) as f32 + 1.0) * 0.1 + 0.2);
                let output = e.mem.alloc(48);
                e.mem.set_u32(outputs + 4 * i, output);
                e.mem.set_u32(output, 0xface0000 + i);
                e.mem.set_u32(shapes + 4 * i, shape);
            }
            let transform = e.mem.alloc(64);
            e.mem.set_u32(0x0101_41cc, 0x38d1_b717);
            e.mem.set_u32(0x010d_bb58, 0x322b_cc76);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.register_double(0x00df_9fe0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00df_af80, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00df_9b50, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00e2_d6c0, |e, a| {
                for (lane, value) in [0.25f32, 0.5, -0.75, 1.].into_iter().enumerate() {
                    e.mem.set_f32(a[2] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register_double(0x00df_9d90, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00df_9c90, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });

            args![matrix, reference, shapes, count as i32, transform, outputs].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00df_9fe0,
            0x00df_af80,
            0x00df_9b50,
            0x00df_9c90,
            0x00df_9d90,
            0x00e2_d6c0,
        ])
        .run()
        .assert_same();
    }
}
mod hkpconvexlistagent3_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexlistagent3_dispatch;
    use engine_typed::havok::HAVOK;
    fn numbered(e: &mut Engine, count: u32) -> u32 {
        let block = e.mem.alloc(4 * count);
        for word in 0..count {
            e.mem.set_u32(block + 4 * word, 1000 + word);
        }
        block
    }

    #[test]
    fn copy_record() {
        Diff::new(entry!(0x00d3_3260, hkpconvexlistagent3_dispatch::copy_record(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let source = numbered(e, 0x18);
                e.mem.set_u32(source, case.word(0) + 99);
                let target = e.mem.alloc(0x60);
                args![target, source].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconvexpenetrationutil_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexpenetrationutil_dispatch;
    use engine_typed::havok::convex_geometry::PenetrationState;
    use std::cell::Cell;
    use std::rc::Rc;
    const EXACT_DEPTH: u32 = 0x00e2_db70;

    const FILL_VERTEX: u32 = 0x00df_9b50;

    const FINISH: u32 = 0x00df_9d90;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const PERTURBATION_OFFSET: u32 = 0x0103_2980;

    const PERTURBATION_SCALE: u32 = 0x010d_bb40;

    const RANDOM_VALUE: u32 = 0x00df_9ae0;

    const SEARCH_STEP: u32 = 0x00df_9fe0;

    const SIMPLEX_INIT: u32 = 0x00df_af80;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const STREAM: u32 = 0x0300_0000;

    fn scripted_step(e: &mut Engine, script: Vec<(u32, i32)>) {
        let turn = Rc::new(Cell::new(0usize));
        e.register_double(SEARCH_STEP, move |e, a| {
            let (decided, outcome) = script[turn.get().min(script.len() - 1)];
            turn.set(turn.get() + 1);
            e.mem.set_i32(a[2], outcome);
            decided.into_ret()
        });
    }

    fn state(e: &mut Engine) -> Ptr<PenetrationState> {
        e.new_object::<PenetrationState>()
    }

    #[test]
    fn a_decided_step_other_than_three_is_the_answer() {
        Diff::new(entry!(
            0x00df_a940,
            hkpconvexpenetrationutil_dispatch::a_decided_step_other_than_three_is_the_answer(
                Ptr<PenetrationState>,
                u32,
            )
                -> i32
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .goes_by_address(&[RANDOM_VALUE])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u64(PERTURBATION_OFFSET, 0x3f1a_36e2_e000_0000);
            e.mem.set_u64(PERTURBATION_SCALE, 0x3f2a_36e2_e000_0000);
            e.map(STREAM, 0x200);
            let stream = STREAM;
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x1f0);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            for addr in [SIMPLEX_INIT, FILL_VERTEX, FINISH, EXACT_DEPTH] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register_double(RANDOM_VALUE, |_, _| Ret {
                st0: 0.5001f32 as f64,
                ..Ret::default()
            });

            let this = state(e);
            e.mem.set_f32(this.addr() + 0x30, 1.3);
            e.mem.set_f32(this.addr() + 0x34, 2.7);
            e.mem.set_f32(this.addr() + 0x38, -0.3);
            e.mem.set_f32(this.addr() + 0x3c, 0.1);
            scripted_step(e, vec![(1, case.word(0) as i32 + 1)]);
            args![this, 0x77u32].to_vec()
        })
        .goes_by_address(&[0x00df_9fe0])
        .run()
        .assert_same();
    }

    #[test]
    fn state_is_built_from_the_arguments() {
        Diff::new(entry!(
            0x00df_b1e0,
            hkpconvexpenetrationutil_dispatch::state_is_built_from_the_arguments(
                Ptr<PenetrationState>,
                u32,
                u32,
                Ptr,
                f32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u64(PERTURBATION_OFFSET, 0x3f1a_36e2_e000_0000);
            e.mem.set_u64(PERTURBATION_SCALE, 0x3f2a_36e2_e000_0000);
            e.map(STREAM, 0x200);
            let stream = STREAM;
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x1f0);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            for addr in [SIMPLEX_INIT, FILL_VERTEX, FINISH, EXACT_DEPTH, RANDOM_VALUE] {
                e.register(addr, |_, _| Ret::default());
            }

            let this = state(e);
            let transform = e.mem.alloc(0x40);
            for i in 0..16 {
                e.mem.set_f32(transform + 4 * i, i as f32 + 1.0);
            }
            let radius = match case.word(0) {
                0 => 3.0,
                1 => 4.0,
                _ => 1.1,
            };
            args![
                this,
                0xa1u32,
                0xa2u32,
                Ptr::<()>::new(transform),
                radius,
                5u32,
                6u32,
                7u32,
                8u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconvexverticesshape_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexverticesshape_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AABB_CENTRE: u32 = 0x30;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const BEST_INITIAL_SOURCE: u32 = 0x0104_e148;

    const CALC_AABB: u32 = 0x00cb_eaf0;

    const HALF: u32 = 0x0101_6248;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const LANE_NUMBERS: u32 = 0x010d_9fe0;

    const LANE_STEP: u32 = 0x010d_0fa0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MINUS_ONE: u32 = 0x0101_2054;

    const NUM_VERTICES: u32 = 0x4c;

    const RADIUS: u32 = 0x10;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const ROTATED_VERTICES: u32 = 0x40;

    const ROTATED_VERTICES_SIZE: u32 = 0x44;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const ZERO: u32 = 0x0101_1d78;

    fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn hull(e: &mut Engine) -> Ptr {
        let this = e.mem.alloc(0x70);
        let data = e.mem.alloc(0x60);
        store_vec(e, data, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, data + 0x10, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, data + 0x20, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, data + 0x30, [2.0, -1.0, 0.0, 0.0]);
        store_vec(e, data + 0x40, [3.0, -2.0, 0.0, 0.0]);
        store_vec(e, data + 0x50, [4.0, -3.0, 0.0, 0.0]);
        e.mem.set_u32(this + ROTATED_VERTICES, data);
        e.mem.set_u32(this + ROTATED_VERTICES_SIZE, 2);
        e.mem.set_u32(this + NUM_VERTICES, 6);
        e.mem.set_f32(this + RADIUS, 0.25);
        store_vec(e, this + AABB_CENTRE, [1.0, 2.0, 3.0, 4.0]);
        Ptr::new(this)
    }

    fn services(e: &mut Engine) -> (u32, Events) {
        let events = Events::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        let sink = Rc::clone(&events);
        e.register_double(0x0900_000c, move |e, a| {
            let size = e.mem.u32(a[1]);
            sink.borrow_mut().push(("alloc", vec![size]));
            e.mem.set_u32(a[1], size + 16);
            ret(e.mem.alloc(size + 16))
        });
        let sink = Rc::clone(&events);
        e.register_double(0x0900_0010, move |_, a| {
            sink.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            sink.borrow_mut().push(("release", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(("reserve", a[1..].to_vec()));
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(CALC_AABB, move |e, a| {
            sink.borrow_mut().push(("aabb", a.to_vec()));
            store_vec(e, a[3], [-1.0, -2.0, -3.0, -4.0]);
            store_vec(e, a[3] + 0x10, [3.0, 2.0, 1.0, 0.0]);
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(SET_ROTATED_DIR, move |e, a| {
            sink.borrow_mut().push(("rotate", a.to_vec()));
            let rows: Vec<f32> = (0..12).map(|word| e.mem.f32(a[1] + 4 * word)).collect();
            let source = load_vec(e, a[2]);
            let rotated = std::array::from_fn(|lane| {
                source[1] * rows[4 + lane] + source[0] * rows[lane] + source[2] * rows[8 + lane]
            });
            store_vec(e, a[0], rotated);
            Ret::default()
        });
        store_vec(e, HALF_VECTOR, [0.5; 4]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        (router, events)
    }

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn vertex_block(e: &mut Engine, count: u32) -> u32 {
        let source = e.mem.alloc(20 * count + 4);
        for index in 0..count {
            let at = source + 20 * index;
            e.mem.set_f32(at, index as f32);
            e.mem.set_f32(at + 4, index as f32 + 0.5);
            e.mem.set_f32(at + 8, -(index as f32));
        }
        e.mem.set_u32(source, 0x7f80_0001);
        source
    }

    #[test]
    fn hkp_convex_vertices_shape_get_original_vertices() {
        Diff::new(entry!(
            0x00d5_9200,
            hkpconvexverticesshape_dispatch::hkp_convex_vertices_shape_get_original_vertices(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
            store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
            store_vec(e, LANE_STEP, [4.0; 4]);

            let (_, _events) = services(e);
            let this = hull(e).addr();
            let array = e.mem.alloc(0xc);
            e.mem.set_u32(array + 8, case.word(0) * 2);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_vertices_shape_copy_vertex_data() {
        Diff::new(entry!(
            0x00d5_9900,
            hkpconvexverticesshape_dispatch::hkp_convex_vertices_shape_copy_vertex_data(
                Ptr, Ptr, u32, i32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00cb_eaf0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
            store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
            store_vec(e, LANE_STEP, [4.0; 4]);

            let (_, _events) = services(e);
            let this = e.mem.alloc(0x70);
            let source = vertex_block(e, 5);
            args![
                this,
                source,
                20u32,
                if case.word(0) != 0 { 5i32 } else { 3i32 }
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconvexradiusbuilder_display_shapes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexradiusbuilder_display_shapes;
    #[test]
    fn hkp_convex_radius_builder_build_shape_display() {
        Diff::new(entry!(
            0x00de_3520,
            hkpconvexradiusbuilder_display_shapes::hkp_convex_radius_builder_build_shape_display(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .goes_by_address(&[
            0x00c6_cd60,
            0x00d5_71a0,
            0x00c7_f640,
            0x00d5_8510,
            0x00d5_8d50,
            0x00de_3110,
            0x00de_3200,
            0x00de_3360,
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(0x0101_1d78, 0.0f32);
            e.set_global(0x0101_7718, 3.0f32);
            e.set_global(0x0101_6248, 0.5f32);
            e.mem.set_u64(0x0102_3b88, 0x3f74_7ae1_4000_0000);
            let builder = e.mem.alloc(64);
            let shape = e.mem.alloc(96);
            let transform = e.mem.alloc(64);
            let out = e.mem.alloc(16);
            let data = e.mem.alloc(16);
            let router = e.mem.alloc(32);
            let heap = e.mem.alloc(8);
            let vt = e.mem.alloc(0x18);
            let block = e.mem.alloc(0x90);
            e.mem.set_u32(router + 16, heap);
            e.mem.set_u32(heap, vt);
            e.mem.set_u32(vt + 4, 0x0300_0014);
            e.mem.set_u32(vt + 0xc, 0x0300_0018);
            e.mem.set_u32(vt + 0x10, 0x0300_001c);
            e.mem.set_u32(out, data);
            e.mem.set_u32(out + 8, 4);
            let kind = match case.word(0) {
                2 => 2,
                3 => 6,
                _ => 4,
            };
            e.mem.set_f32(builder + 8, 0.01);
            e.mem.set_u32(shape + 12, kind);
            e.mem.set_f32(
                shape + 16,
                match case.word(0) {
                    2 => 0.3,
                    3 => 0.1,
                    _ => (case.word(0) as f32 + 1.0) * 0.5,
                },
            );
            for i in 0..3 {
                e.mem.set_f32(shape + 32 + 4 * i, (i + 1) as f32);
                e.mem.set_f32(shape + 48 + 4 * i, (i + 2) as f32);
                e.mem.set_f32(transform + 20 * i, 1.0);
            }
            let planes = e.mem.alloc(12);
            let plane_data = e.mem.alloc(32);
            for (slot, plane) in [
                (0u32, [0.0f32, 1.0, 0.0, -10.3]),
                (16, [1.0, 0.0, 0.0, -5.1]),
            ] {
                for (lane, val) in plane.into_iter().enumerate() {
                    e.mem.set_f32(plane_data + slot + 4 * lane as u32, val);
                }
            }
            e.mem.set_u32(planes, plane_data);
            e.mem.set_u32(planes + 4, 2);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x0300_0014, move |_, _| block.into_ret());
            e.register_double(0x0300_0018, |e, a| e.mem.alloc(e.mem.u32(a[1])).into_ret());
            e.register_double(0x0300_001c, |_, _| Ret::default());
            e.register_double(0x00de_1f50, |e, a| {
                let x = e.mem.u32(a[1]);
                e.mem.set_u32(a[0] + 0x50, x);
                a[0].into_ret()
            });
            e.register_double(0x00c6_cd60, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d5_71a0, |_, _| Ret {
                st0: 1.7f32 as f64,
                ..Ret::default()
            });
            e.register_double(0x00c7_f640, |e, a| {
                for lane in 0..4 {
                    let word = e.mem.u32(a[2] + 4 * lane);
                    e.mem.set_u32(a[0] + 4 * lane, word);
                }
                a[0].into_ret()
            });
            e.register_double(0x00d5_8510, |e, a| {
                e.mem.set_u32(a[0] + 0x50, a[3]);
                a[0].into_ret()
            });
            e.register_double(0x00d5_8d50, move |_, _| planes.into_ret());
            e.register_double(0x00de_3110, |_, _| Ret {
                st0: 2.0,
                ..Ret::default()
            });
            e.register_double(0x00de_3200, |e, a| {
                let data = e.mem.u32(a[0]);
                let count = e.mem.u32(a[0] + 4).min(4);
                for i in 0..count {
                    e.mem
                        .set_u32(a[1] + 0x50 + 4 * i, e.mem.u32(data + 16 * i + 12));
                }
                Ret::default()
            });
            e.register_double(0x00de_3360, |_, _| 0u32.into_ret());

            args![builder, shape, transform, out].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00de_1f50])
        .run()
        .assert_same();
    }
}
mod hkpconvexverticesshape_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexverticesshape_geometry;
    use engine_typed::havok::HAVOK;
    const AABB_CENTRE: u32 = 0x30;

    const BEST_INITIAL_SOURCE: u32 = 0x0104_e148;

    const HALF: u32 = 0x0101_6248;

    const LANE_NUMBERS: u32 = 0x010d_9fe0;

    const LANE_STEP: u32 = 0x010d_0fa0;

    const MINUS_ONE: u32 = 0x0101_2054;

    const NUM_VERTICES: u32 = 0x4c;

    const PLANE_EQUATIONS: u32 = 0x54;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const RADIUS: u32 = 0x10;

    const ROTATED_VERTICES: u32 = 0x40;

    const ROTATED_VERTICES_SIZE: u32 = 0x44;

    const THREE: u32 = 0x0101_7718;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn cube(e: &mut Engine) -> Ptr {
        let this = hull(e);
        let planes = e.mem.alloc(0x60);
        let normals = [
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        for (index, normal) in normals.iter().enumerate() {
            store_vec(
                e,
                planes + 0x10 * index as u32,
                [normal[0], normal[1], normal[2], -1.0],
            );
        }
        e.mem.set_u32(this.addr() + PLANE_EQUATIONS, planes);
        e.mem.set_u32(this.addr() + PLANE_EQUATIONS + 4, 6);
        e.mem.set_u32(this.addr() + PLANE_EQUATIONS + 8, 6);
        this
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            ret(stream)
        });
        stream
    }

    fn hull(e: &mut Engine) -> Ptr {
        let this = e.mem.alloc(0x70);
        let data = e.mem.alloc(0x60);
        store_vec(e, data, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, data + 0x10, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, data + 0x20, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, data + 0x30, [2.0, -1.0, 0.0, 0.0]);
        store_vec(e, data + 0x40, [3.0, -2.0, 0.0, 0.0]);
        store_vec(e, data + 0x50, [4.0, -3.0, 0.0, 0.0]);
        e.mem.set_u32(this + ROTATED_VERTICES, data);
        e.mem.set_u32(this + ROTATED_VERTICES_SIZE, 2);
        e.mem.set_u32(this + NUM_VERTICES, 6);
        e.mem.set_f32(this + RADIUS, 0.25);
        store_vec(e, this + AABB_CENTRE, [1.0, 2.0, 3.0, 4.0]);
        Ptr::new(this)
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn hkp_convex_vertices_shape_cast_ray_impl() {
        Diff::new(entry!(0x00d5_92a0, hkpconvexverticesshape_geometry::hkp_convex_vertices_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).control_words(crate::ROUNDING_BY_THREAD).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let this = cube(e);
let (this,from,to,hit_fraction,) = if case.word(0) == 2 {
            (this, [2.0, 0.1, 0.2, 0.0], [1.0 - 1e-3, 0.1, 0.2, 0.0], 1.0)
        } else {
            (this, [3.0, 0.1, 0.2, 0.0], [-3.0, 0.1, 0.2, 0.0], 1.0)
        };

        let _stream = profile_stream(e);
        let input = e.mem.alloc(0x30);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        let output = e.mem.alloc(0x50);
        e.mem.set_f32(output + 0x10, if case.word(0)!=0 {hit_fraction}else{0.25});
        e.mem.set_u32(output + 0x40, 2);
        let result = e.mem.alloc(8);

args![this, result, input, output].to_vec()
}).run().assert_same();
    }
}
mod hkpconvexradiusviewer_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexradiusviewer_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPROX_TRANSFORM_AT: u32 = 0x00c8_6490;

    const GET_CURRENT_TIME: u32 = 0x00c9_1020;

    const PROCESS_TAG: u32 = 0x0126_9010;

    const TAG: u32 = 0x77;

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

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn viewer(e: &mut Engine, log: &Log) -> (u32, u32) {
        let handler = logging_object(e, log, HANDLER);
        let viewer = e.mem.alloc(0x50);
        e.mem.set_u32(viewer + 0x18, handler);
        (viewer, handler)
    }

    const HANDLER: u32 = 0x0900_0000;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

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

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const BUILDER_CONSTRUCTOR: u32 = 0x00de_3060;

    const BUILDER_SETUP: u32 = 0x00de_3050;

    const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_4420;

    const ERROR_REPORTER: u32 = 0x0126_8360;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_STREAM_APPEND: u32 = 0x00cc_01c0;

    const STRING_STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;

    const STRING_STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;

    const ALLOCATOR: u32 = 0x0910_0000;

    const REPORTER: u32 = 0x0920_0000;

    fn display(e: &mut Engine, log: &Log, kind: u32, geometry: u32) -> u32 {
        let logging = logging_object(e, log, DISPLAY);
        let object = e.mem.alloc(0x60);
        let vtable = e.mem.u32(logging);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 0x50, kind);
        e.mem.set_u32(object + 8, geometry);
        object
    }

    fn entry(e: &mut Engine, key: u32, ids: &[u32]) -> u32 {
        let entry = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x20);
        for (index, id) in ids.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *id);
        }
        e.mem.set_u32(entry, key);
        e.mem.set_u32(entry + 4, data);
        e.mem.set_u32(entry + 8, ids.len() as u32);
        e.mem.set_u32(entry + 0xc, 8);
        entry
    }

    fn set_entries(e: &mut Engine, viewer: u32, entries: &[u32]) {
        let data = e.mem.alloc(0x20);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(viewer + 0x30, data);
        e.mem.set_u32(viewer + 0x34, entries.len() as u32);
    }

    const DISPLAY: u32 = 0x0930_0000;

    #[test]
    fn hkp_convex_radius_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_8970,
            hkpconvexradiusviewer_group::hkp_convex_radius_viewer_post_simulation_callback(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c9_1020])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00c8_6490])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            let (_stream, _records) = monitor(e, 0x100);
            let (viewer, _handler) = viewer(e, &log);

            let entities: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x100)).collect();
            let world = e.mem.alloc(0x40);
            let islands = e.mem.alloc(8);
            e.mem.set_u32(world + 0x28, islands);
            e.mem.set_u32(world + 0x2c, 2);
            for (island, members) in [&entities[..1], &entities[1..]].into_iter().enumerate() {
                let record = e.mem.alloc(0x60);
                let data = e.mem.alloc(8);
                for (index, member) in members.iter().enumerate() {
                    e.mem.set_u32(data + 4 * index as u32, *member);
                }
                e.mem.set_u32(record + 0x48, data);
                e.mem.set_u32(record + 0x4c, members.len() as u32);
                e.mem.set_u32(islands + 4 * island as u32, record);
            }
            let time = 2.5 + f64::from(case.word(0));
            e.register_double(GET_CURRENT_TIME, move |_, _| Ret {
                st0: time,
                ..Ret::default()
            });
            log_double(e, &log, APPROX_TRANSFORM_AT, 0);
            args![viewer + 0x2c, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_radius_viewer_entity_added_callback() {
        Diff::new(entry!(
            0x00d6_8c00,
            hkpconvexradiusviewer_group::hkp_convex_radius_viewer_entity_added_callback(Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00de_3050,
            0x00de_3060,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
            0x00c8_5750,
            0x00c9_0940,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d6_8a70, 0x00de_4420])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            let (viewer, handler) = viewer(e, &log);
            let entity = e.mem.alloc(0x100);
            e.mem.set_u32(entity + 8, 0x20);
            e.mem.set_u32(entity + 0x10, 0x4321 + case.word(0));
            let motion_type_5 = [5u8, 3];
            let ids = entry(e, 0x20, &[]);
            e.mem.set_u32(ids + 0xc, 0);
            set_entries(e, viewer, &[ids]);
            let this = viewer + 0x28;
            e.mem.set_u32(this - 0x10, handler);
            e.mem.set_u32(this + 0x14, 0xc3c3);
            e.mem.set_u32(this + 0x18, 0xc4c4);

            let good = display(e, &log, 1, 0);
            let bad = display(e, &log, 6, 0);
            let notes = Rc::clone(&log);
            e.register_double(BUILD_DISPLAY_GEOMETRIES, move |e, a| {
                notes
                    .borrow_mut()
                    .push((BUILD_DISPLAY_GEOMETRIES, a.to_vec()));
                let data = e.mem.alloc(8);
                e.mem.set_u32(data, good);
                e.mem.set_u32(data + 4, bad);
                e.mem.set_u32(a[2], data);
                e.mem.set_u32(a[2] + 4, 2);
                e.mem.set_u32(a[2] + 8, 2);
                Ret::default()
            });
            for address in [
                BUILDER_SETUP,
                BUILDER_CONSTRUCTOR,
                STRING_STREAM_CONSTRUCTOR,
                STRING_STREAM_APPEND,
                STRING_STREAM_DESTRUCTOR,
            ] {
                log_double(e, &log, address, 0);
            }
            let reporter = logging_object(e, &log, REPORTER);
            e.mem.set_u32(ERROR_REPORTER, reporter);
            let router = e.mem.alloc(0x20);
            let allocator = logging_object(e, &log, ALLOCATOR);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            let notes = Rc::clone(&log);
            e.register_double(ARRAY_GROW, move |e, a| {
                notes.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                let data = e.mem.alloc(16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            let motion = motion_type_5[0];
            e.mem.set_u8(entity + 0xe8, motion);
            log.borrow_mut().clear();
            e.mem.set_u32(ids + 4, 0);
            e.mem.set_u32(ids + 8, 0);
            e.mem.set_u32(ids + 0xc, 0);
            args![this, entity].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconvexlistshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexlistshape_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;

    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn list_shape(e: &mut Engine, children: &[u32], capacity: u32) -> (u32, u32) {
        let array = e.mem.alloc(4 * children.len().max(1) as u32);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *child);
        }
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x44, array);
        e.mem.set_u32(this + 0x48, children.len() as u32);
        e.mem.set_u32(this + 0x4c, capacity);
        (this, array)
    }

    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00d5_e480,
            hkpconvexlistshape_object::calc_content_statistics(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d0_6f80])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for (address, answer) in [
                (GET_ALLOCATED_SIZE, 0x777u32),
                (BASE_CALC_CONTENT_STATISTICS, 0),
                (0x0900_000c, 0),
                (0x0900_0014, 0),
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret {
                        eax: answer,
                        ..Ret::default()
                    }
                });
            }
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0xc, 0x0900_000c);
            e.mem.set_u32(table + 0x14, 0x0900_0014);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, table);

            let (this, _array) =
                list_shape(e, &[0x11, 0x22][..1 + case.word(0) as usize], 0x4000_0003);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconvexpiecemeshshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexpiecemeshshape_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CALC_CONTENT_STATISTICS: u32 = 0x00d2_13e0;

    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn shape(e: &mut Engine, capacities: [u32; 3]) -> (u32, u32) {
        let stream = e.mem.alloc(0x40);
        for (index, offset) in [0x14, 0x20, 0x8].into_iter().enumerate() {
            let index = index as u32;
            e.mem.set_u32(stream + offset, 0x1000 * (index + 1));
            e.mem.set_u32(stream + offset + 4, index + 1);
            e.mem
                .set_u32(stream + offset + 8, capacities[index as usize]);
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, stream);
        e.mem.set_u32(this + 0x1c, 0x9999);
        (this, stream)
    }

    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00e4_9410,
            hkpconvexpiecemeshshape_object::calc_content_statistics(Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d0_6f80, 0x00d2_13e0])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for (address, answer) in [
                (GET_ALLOCATED_SIZE, 0x777u32),
                (BASE_CALC_CONTENT_STATISTICS, 0),
                (0x0900_000c, 0),
                (0x0900_0014, 0),
            ] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret {
                        eax: answer,
                        ..Ret::default()
                    }
                });
            }
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0xc, 0x0900_000c);
            e.mem.set_u32(table + 0x14, 0x0900_0014);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, table);

            let (this, _) = shape(e, [10, 20, 0x4000_0030 + case.word(0)]);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconvexlistagent3_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexlistagent3_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const UPDATE_SHAPE_COLLECTION_FILTER: u32 = 0x00da_48e0;

    fn log_doubles(e: &mut Engine, doubles: &[(u32, u32)]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &(address, answer) in doubles {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: answer,
                    ..Ret::default()
                }
            });
        }
        log
    }

    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for &(offset, target) in slots {
            e.mem.set_u32(table + offset, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const INNER_ADD: u32 = 0x0900_0200;

    fn info_block(e: &mut Engine, first: u8, a: u8, second: u8, b: u8) -> u32 {
        let info = e.mem.alloc(0x40);
        e.mem.set_u8(info + 8, first);
        e.mem.set_u8(info + 9, second);
        for pair in 0..u32::from(first) {
            e.mem.set_u8(info + 1 + 2 * pair, a);
        }
        for pair in 0..u32::from(second) {
            e.mem.set_u8(info + 1 + 2 * (u32::from(first) + pair), b);
        }
        info
    }

    fn manager(e: &mut Engine, slot: u32, target: u32) -> (u32, Forwarded) {
        let seen: Forwarded = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(target, move |e, a| {
            let first: Vec<u32> = (0..4).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
            let second: Vec<u32> = (0..4).map(|word| e.mem.u32(a[2] + 4 * word)).collect();
            sink.borrow_mut().push((a.to_vec(), first, second));
            Ret {
                eax: 0x4321,
                ..Ret::default()
            }
        });
        let inner = object_with(e, &[(slot, target)]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, inner);
        (this, seen)
    }

    fn plain_body(e: &mut Engine, tag: u32) -> u32 {
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, 5);
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, 0x300 + tag);
        body
    }

    type Forwarded = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>, Vec<u32>)>>>;

    const CHILD_FETCH: u32 = 0x0900_0100;

    const INNER_TOI: u32 = 0x0900_0300;

    fn list_body(e: &mut Engine, tag: u32) -> (u32, u32) {
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, 0x16);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x14, CHILD_FETCH);
        e.mem.set_u32(shape + 0x14, table);
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, 0x300 + tag);
        (body, shape)
    }

    #[test]
    fn update_shape_collection_filter() {
        Diff::new(entry!(
            0x00d3_2c40,
            hkpconvexlistagent3_sdk::update_shape_collection_filter(
                u32, Ptr, u32, Ptr, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00da_48e0])
        .setup(|e, case| {
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(UPDATE_SHAPE_COLLECTION_FILTER, move |e, a| {
                let words: Vec<u32> = (0..7).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
                sink.borrow_mut().push((a[0], words));
                Ret::default()
            });
            let _log = log_doubles(e, &[(0x0900_0010, 0xabcd)]);
            let object = object_with(e, &[(0x10, 0x0900_0010)]);
            let owner = e.mem.alloc(8);
            e.mem.set_u32(owner, object);
            let entry = e.mem.alloc(0x40);
            args![0u32, entry, 0x11u32, owner, case.word(0) + 5, 6u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_contact_point() {
        Diff::new(entry!(0x00d3_3390, hkpconvexlistagent3_sdk::add_contact_point(Ptr, Ptr, Ptr, u32, u32, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let (this, _seen) = manager(e, 0xc, INNER_ADD);
        let a = plain_body(e, 1);
        let b = plain_body(e, 2);
        let info = info_block(e, 2, 4, 2, 9);
args![this, a, b, 0x10u32, 0x20u32, info, 0x30u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn add_toi() {
        Diff::new(entry!(0x00d3_34c0, hkpconvexlistagent3_sdk::add_toi(Ptr, Ptr, Ptr, u32, u32, u32, u32, Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let _fetch = log_doubles(e, &[(CHILD_FETCH, 0x5555)]);
        let (this, _seen) = manager(e, 0x1c, INNER_TOI);
        let (a, _) = list_body(e, 1);
        let b = plain_body(e, 2);
        let info = info_block(e, 2, 4, 1, 9);
args![this,
                    a,
                    b,
                    1u32,
                    2u32,
                    if case.word(0)!=0 {0x7f80_0001u32} else {0x3f80_0000u32},
                    3u32,
                    info,
                    4u32,
                    5u32].to_vec()
}).run().assert_same();
    }
}
mod hkpconvexshape_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexshape_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }

    type Lanes = [f32; 4];

    const HALF: u32 = 0x0101_6248;

    const SLOT_SUPPORT: u32 = 0x0a10_0003;

    fn shape(e: &mut Engine) -> u32 {
        let mut slots = vec![0u32; 0x40 / 4];
        slots[0x1c / 4] = SLOT_AABB;
        slots[0x20 / 4] = SLOT_CAST;
        slots[0x38 / 4] = SLOT_SUPPORT;
        e.put_vtable(VTABLE, &slots);
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape, VTABLE);
        shape
    }

    const SLOT_AABB: u32 = 0x0a10_0001;

    const SLOT_CAST: u32 = 0x0a10_0002;

    const VTABLE: u32 = 0x0a00_0000;

    #[test]
    fn hkp_convex_shape_get_maximum_projection() {
        Diff::new(entry!(0x00c9_e1f0, hkpconvexshape_sdk::hkp_convex_shape_get_maximum_projection(Ptr, Ptr) -> f32)).family(&HAVOK).control_words(crate::ROUNDING_BY_THREAD).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let this = shape(e);
        e.mem.set_f32(this + 0x10, 0.3);
        let direction = e.mem.alloc(0x10);
        store_lanes(e, direction, [(case.word(0) as f32 + 1.1), 2.3, 3.7, 0.0]);
        let seen = Rc::new(RefCell::new(vec![]));
        let log = Rc::clone(&seen);
        e.register_double(SLOT_SUPPORT, move |e, a| {
            log.borrow_mut().extend_from_slice(a);
            store_lanes(e, a[2], [4.1, 5.3, 6.7, 7.1]);
            Ret::default()
        });
args![this, direction].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_convex_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00c9_e250,
            hkpconvexshape_sdk::hkp_convex_shape_get_centre_impl(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0101_6000, 0x1000);
            e.mem.set_f32(HALF, 0.5);
            let this = shape(e);
            let high = (case.word(0) as f32 + 1.0) + 2.0;
            let seen = Rc::new(RefCell::new(vec![]));
            let log = Rc::clone(&seen);
            e.register_double(SLOT_AABB, move |e, a| {
                log.borrow_mut().extend_from_slice(a);
                store_lanes(e, a[3], [1.0, 2.0, 3.0, 4.0]);
                store_lanes(e, a[3] + 0x10, [high, 4.0, 5.0, 6.0]);
                Ret::default()
            });
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconvexverticesshape_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexverticesshape_sdk;
    use engine_typed::havok::HAVOK;
    const AABB_CENTRE: u32 = 0x30;

    const BEST_INITIAL_SOURCE: u32 = 0x0104_e148;

    const HALF: u32 = 0x0101_6248;

    const LANE_NUMBERS: u32 = 0x010d_9fe0;

    const LANE_STEP: u32 = 0x010d_0fa0;

    const MINUS_ONE: u32 = 0x0101_2054;

    const NUM_VERTICES: u32 = 0x4c;

    const RADIUS: u32 = 0x10;

    const ROTATED_VERTICES: u32 = 0x40;

    const ROTATED_VERTICES_SIZE: u32 = 0x44;

    const THREE: u32 = 0x0101_7718;

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn hull(e: &mut Engine) -> Ptr {
        let this = e.mem.alloc(0x70);
        let data = e.mem.alloc(0x60);
        store_vec(e, data, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, data + 0x10, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, data + 0x20, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, data + 0x30, [2.0, -1.0, 0.0, 0.0]);
        store_vec(e, data + 0x40, [3.0, -2.0, 0.0, 0.0]);
        store_vec(e, data + 0x50, [4.0, -3.0, 0.0, 0.0]);
        e.mem.set_u32(this + ROTATED_VERTICES, data);
        e.mem.set_u32(this + ROTATED_VERTICES_SIZE, 2);
        e.mem.set_u32(this + NUM_VERTICES, 6);
        e.mem.set_f32(this + RADIUS, 0.25);
        store_vec(e, this + AABB_CENTRE, [1.0, 2.0, 3.0, 4.0]);
        Ptr::new(this)
    }

    #[test]
    fn hkp_convex_vertices_shape_get_first_vertex() {
        Diff::new(entry!(
            0x00d5_8d60,
            hkpconvexverticesshape_sdk::hkp_convex_vertices_shape_get_first_vertex(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
            store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
            store_vec(e, LANE_STEP, [4.0; 4]);

            let this = hull(e);
            let data = e.mem.u32(this.addr() + ROTATED_VERTICES);
            e.mem.set_u32(data, 0x7f80_0001);
            e.mem.set_f32(data + 0x10, 5.0);
            e.mem
                .set_f32(data + 0x20, (case.word(0) as f32 + 1.0) + 5.0);
            let out = e.mem.alloc(16);
            e.mem.set_f32(out + 0xc, 9.0);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_vertices_shape_get_collision_spheres_impl() {
        Diff::new(entry!(0x00d5_8d80, hkpconvexverticesshape_sdk::hkp_convex_vertices_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let this = hull(e); e.mem.set_f32(this.addr()+0x10, (case.word(0) as f32 + 1.0)*0.25);
        let out = e.mem.alloc(0x60);

args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn borrows_the_blocks_and_derives_the_box() {
        Diff::new(entry!(0x00d5_9760, hkpconvexverticesshape_sdk::borrows_the_blocks_and_derives_the_box(Ptr, Ptr, i32, Ptr, u32, Ptr, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let this = e.mem.alloc(0x70);
        let bounds = e.mem.alloc(0x20);
        store_vec(e, bounds, [-2.0, -1.0, 0.0, 0.0]);
        store_vec(e, bounds + 0x10, [2.0, 3.0, 4.0, 0.0]);
args![this,
                0x1111_0000u32,
                6i32,
                0x2222_0000u32,
                3u32,
                bounds,
                (case.word(0) as f32 + 1.0)*0.25].to_vec()
}).run().assert_same();
    }
}
mod hkpconvexverticesshape_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexverticesshape_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const BEST_INITIAL_SOURCE: u32 = 0x0104_e148;

    const CALC_AABB: u32 = 0x00cb_eaf0;

    const HALF: u32 = 0x0101_6248;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const LANE_NUMBERS: u32 = 0x010d_9fe0;

    const LANE_STEP: u32 = 0x010d_0fa0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MINUS_ONE: u32 = 0x0101_2054;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const ZERO: u32 = 0x0101_1d78;

    fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn services(e: &mut Engine) -> (u32, Events) {
        let events = Events::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        let sink = Rc::clone(&events);
        e.register_double(0x0900_000c, move |e, a| {
            let size = e.mem.u32(a[1]);
            sink.borrow_mut().push(("alloc", vec![size]));
            e.mem.set_u32(a[1], size + 16);
            ret(e.mem.alloc(size + 16))
        });
        let sink = Rc::clone(&events);
        e.register_double(0x0900_0010, move |_, a| {
            sink.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            sink.borrow_mut().push(("release", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(("reserve", a[1..].to_vec()));
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(CALC_AABB, move |e, a| {
            sink.borrow_mut().push(("aabb", a.to_vec()));
            store_vec(e, a[3], [-1.0, -2.0, -3.0, -4.0]);
            store_vec(e, a[3] + 0x10, [3.0, 2.0, 1.0, 0.0]);
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(SET_ROTATED_DIR, move |e, a| {
            sink.borrow_mut().push(("rotate", a.to_vec()));
            let rows: Vec<f32> = (0..12).map(|word| e.mem.f32(a[1] + 4 * word)).collect();
            let source = load_vec(e, a[2]);
            let rotated = std::array::from_fn(|lane| {
                source[1] * rows[4 + lane] + source[0] * rows[lane] + source[2] * rows[8 + lane]
            });
            store_vec(e, a[0], rotated);
            Ret::default()
        });
        store_vec(e, HALF_VECTOR, [0.5; 4]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        (router, events)
    }

    fn vertex_block(e: &mut Engine, count: u32) -> u32 {
        let source = e.mem.alloc(20 * count + 4);
        for index in 0..count {
            let at = source + 20 * index;
            e.mem.set_f32(at, index as f32);
            e.mem.set_f32(at + 4, index as f32 + 0.5);
            e.mem.set_f32(at + 8, -(index as f32));
        }
        e.mem.set_u32(source, 0x7f80_0001);
        source
    }

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const AABB_CENTRE: u32 = 0x30;

    const NUM_VERTICES: u32 = 0x4c;

    const RADIUS: u32 = 0x10;

    const ROTATED_VERTICES: u32 = 0x40;

    const ROTATED_VERTICES_SIZE: u32 = 0x44;

    fn hull(e: &mut Engine) -> Ptr {
        let this = e.mem.alloc(0x70);
        let data = e.mem.alloc(0x60);
        store_vec(e, data, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, data + 0x10, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, data + 0x20, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, data + 0x30, [2.0, -1.0, 0.0, 0.0]);
        store_vec(e, data + 0x40, [3.0, -2.0, 0.0, 0.0]);
        store_vec(e, data + 0x50, [4.0, -3.0, 0.0, 0.0]);
        e.mem.set_u32(this + ROTATED_VERTICES, data);
        e.mem.set_u32(this + ROTATED_VERTICES_SIZE, 2);
        e.mem.set_u32(this + NUM_VERTICES, 6);
        e.mem.set_f32(this + RADIUS, 0.25);
        store_vec(e, this + AABB_CENTRE, [1.0, 2.0, 3.0, 4.0]);
        Ptr::new(this)
    }

    #[test]
    fn hkp_convex_vertices_shape_ctor() {
        Diff::new(entry!(0x00d5_9bd0, hkpconvexverticesshape_service::hkp_convex_vertices_shape_ctor(Ptr, Ptr, Ptr, f32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d5_9900]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, (case.word(0) as f32 + 1.0)*0.5);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let (_, _events) = services(e);
        let this = e.mem.alloc(0x70);
        let source = vertex_block(e, 2);
        let strided = e.mem.alloc(0xc);
        e.mem.set_u32(strided, source);
        e.mem.set_u32(strided + 4, 2);
        e.mem.set_u32(strided + 8, 20);
        let plane_data = e.mem.alloc(0x20);
        store_vec(e, plane_data, [1.0, 0.0, 0.0, 5.0]);
        store_vec(e, plane_data + 0x10, [0.0, 1.0, 0.0, 6.0]);
        let planes = e.mem.alloc(0xc);
        e.mem.set_u32(planes, plane_data);
        e.mem.set_u32(planes + 4, 2);
args![this, strided, planes, 0.5f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_convex_vertices_shape_transform_vertices_and_plane_equations() {
        Diff::new(entry!(0x00d5_9cc0, hkpconvexverticesshape_service::hkp_convex_vertices_shape_transform_vertices_and_plane_equations(Ptr, Ptr))).goes_by_address(&[0x00c8_5750,0x00d5_9200,0x00d5_9900,0x00c7_f700]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{




        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let (router, _events) = services(e);
        let this = hull(e).addr();
        e.mem.set_u32(this + NUM_VERTICES, 0);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x2c, 0x0900_002c);
        e.mem.set_u32(this, table);
        e.register_double(0x0900_002c, move |_, _| ret(0));
        let base = e.mem.alloc(0x400) + 0x100;
        e.mem.set_u32(router, base);
        store_vec(e, base - 0x10, [1.0, 0.0, 0.0, 0.0]);
        let planes = e.mem.alloc(0x20);
        store_vec(e, planes, [1.0, 0.0, 0.0, 5.0]);
        e.mem.set_u32(this + 0x54, planes);
        e.mem.set_u32(this + 0x58, 1);
        e.mem.set_u32(this + 0x5c, 0x8000_0001);
        let matrix = e.mem.alloc(0x40);
        store_vec(e, matrix, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, matrix + 0x10, [-1.0, 0.0, 0.0, 0.0]);
        store_vec(e, matrix + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, matrix + 0x30, [(case.word(0) as f32 + 1.0), 2.0, 3.0, 1.0]);
args![this, matrix].to_vec()
}).run().assert_same();
    }
}
mod hkpconvexradiusviewer_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_geometry::hkpconvexradiusviewer_utility;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_TAG: u32 = 0x0126_9010;

    const TAG: u32 = 0x77;

    fn entry(e: &mut Engine, key: u32, ids: &[u32]) -> u32 {
        let entry = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x20);
        for (index, id) in ids.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *id);
        }
        e.mem.set_u32(entry, key);
        e.mem.set_u32(entry + 4, data);
        e.mem.set_u32(entry + 8, ids.len() as u32);
        e.mem.set_u32(entry + 0xc, 8);
        entry
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn set_entries(e: &mut Engine, viewer: u32, entries: &[u32]) {
        let data = e.mem.alloc(0x20);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(viewer + 0x30, data);
        e.mem.set_u32(viewer + 0x34, entries.len() as u32);
    }

    fn viewer(e: &mut Engine, log: &Log) -> (u32, u32) {
        let handler = logging_object(e, log, HANDLER);
        let viewer = e.mem.alloc(0x50);
        e.mem.set_u32(viewer + 0x18, handler);
        (viewer, handler)
    }

    const HANDLER: u32 = 0x0900_0000;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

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

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn removing_an_entity_takes_its_id_out_of_the_entry() {
        Diff::new(entry!(
            0x00d6_8aa0,
            hkpconvexradiusviewer_utility::removing_an_entity_takes_its_id_out_of_the_entry(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            let (viewer, handler) = viewer(e, &log);
            let entity = e.mem.alloc(0x20);
            e.mem.set_u32(entity + 8, 0x20);
            e.mem.set_u32(entity + 0x10, 0x1234);
            let id = entity + 0x13;
            let listed = entry(
                e,
                0x20,
                &[0x111, if case.word(0) != 0 { id } else { 0x222 }, 0x333],
            );
            let other = entry(e, 0x10, &[]);
            set_entries(e, viewer, &[other, listed]);

            let this = viewer + 0x28;
            e.mem.set_u32(this - 0x10, handler);
            args![this, entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clearing_an_entry_removes_all_its_geometries() {
        Diff::new(entry!(
            0x00d6_8b20,
            hkpconvexradiusviewer_utility::clearing_an_entry_removes_all_its_geometries(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            let (viewer, _handler) = viewer(e, &log);
            let router = e.mem.alloc(0x20);
            log_double(e, &log, MEMORY_ROUTER, router);
            let first = entry(e, 0x10, &[0xa1, 0xa2]);
            let second = entry(e, 0x20, &[0xb1]);
            set_entries(e, viewer, &[first, second]);
            args![viewer, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
