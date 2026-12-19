//! Differential fixtures for Havok display construction helpers.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MATRIX_APPLY: u32 = 0x00e2_9510;

    pub(crate) fn movaps(e: &Engine, at: u32) -> Xmm {
        std::array::from_fn(|lane| e.mem.f32(at.wrapping_add(4 * lane as u32)))
    }

    pub(crate) fn store_xmm(e: &mut Engine, at: u32, v: Xmm) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(at.wrapping_add(4 * lane as u32), *value);
        }
    }

    pub(crate) type Xmm = [f32; 4];

    struct Chain {
        ctx: u32,
        _rows: u32,
        _count: u32,
    }

    fn fill(e: &mut Engine, at: u32, words: u32, seed: &mut u32) {
        for word in 0..words {
            let value = small(seed);
            e.mem.set_f32(at + 4 * word, value);
        }
    }

    fn put(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        store_xmm(e, at, lanes);
    }

    fn recording(
        e: &mut Engine,
        address: u32,
        body: impl Fn(&mut Engine, &[u32]) + 'static,
    ) -> CallLog {
        let log: CallLog = Rc::default();
        let seen = log.clone();
        e.register_double(address, move |e, a| {
            seen.borrow_mut().push(a.to_vec());
            body(e, a);
            Ret::default()
        });
        log
    }

    fn sum(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
    }

    fn vector(e: &Engine, at: u32) -> [f32; 4] {
        movaps(e, at)
    }

    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn small(seed: &mut u32) -> f32 {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((*seed >> 16) % 7) as f32 - 3.0
    }

    const BUILD_CHAIN_ROWS: u32 = 0x00df_19e0;

    const OUTPUT_BIAS: u32 = 0x010c_9300;

    #[test]
    fn the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction() {
        Diff::new(entry!(0x00df_11a0, support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction_agent::the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction(Ptr, Ptr))).goes_by_address(&[0x00e2_9510]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let count: u32 = 2;
let seed: u32 =  31;


        let mut seed = seed;
        let info = e.mem.alloc(0x80);
        let ctx = e.mem.alloc(0x30);
        let links = e.mem.alloc(0x90 * count);
        let seconds = e.mem.alloc(0x60 * count);
        let table = e.mem.alloc(4 * (count + 1));
        let bodies = e.mem.alloc(0x100 * (count + 1));
        let matrices = e.mem.alloc(0x3c0 * count);
        let flags = e.mem.alloc(0x40 * count);
        let vectors = e.mem.alloc(0x20 * (count + 1));
        let rows = e.mem.alloc(0x20 * count);
        e.mem.set_f32(info + 0x40, 2.0);
        fill(e, links, 0x90 / 4 * count, &mut seed);
        fill(e, seconds, 0x60 / 4 * count, &mut seed);
        fill(e, bodies, 0x100 / 4 * (count + 1), &mut seed);
        fill(e, flags, 0x40 / 4 * count, &mut seed);
        for index in 0..=count {
            e.mem.set_u32(table + 4 * index, 0x100 * index);
        }
        for word in 0..0x20 / 4 * count {
            e.mem.set_f32(rows + 4 * word, 99.0);
        }
        for (word, value) in [
            (0, info),
            (1, count),
            (2, 3.0f32.to_bits()),
            (3, 2.0f32.to_bits()),
            (4, links),
            (5, seconds),
            (6, table),
            (7, bodies),
            (8, matrices),
            (9, flags),
            (10, vectors),
            (11, rows),
        ] {
            e.mem.set_u32(ctx + 4 * word, value);
        }
        let c = Chain{ctx,
            _rows: rows,
            _count: count,
        };
        let out = e.mem.alloc(0x20 * 3);
        let rows = e.mem.u32(c.ctx + 0x2c);
        put(e, rows, [10.0, 20.0, 30.0, 40.0]);
        put(e, rows + 0x10, [50.0, 60.0, 70.0, 80.0]);
        put(e, rows + 0x20, [1.0, 2.0, 3.0, 4.0]);
        put(e, rows + 0x30, [5.0, 6.0, 7.0, 8.0 + case.word(0) as f32 * 0.25]);
        let _log = recording(e, MATRIX_APPLY, |e, a| {
            let first = sum(vector(e, a[2]), [1.0, 2.0, 3.0, 4.0]);
            let second = sum(vector(e, a[2] + 0x10), [5.0, 6.0, 7.0, 8.0]);
            put(e, a[0], first);
            put(e, a[0] + 0x10, second);
        });
args![c.ctx, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_chain_block_is_written_into_the_output_buffer() {
        Diff::new(entry!(0x00df_21c0, support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction_agent::a_chain_block_is_written_into_the_output_buffer(Ptr, u32, Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(OUTPUT_BIAS, 1.192_092_895_507_812_5e-7);
        let source = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x100);
        let out = e.mem.alloc(0x1000);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, out);
        e.mem.set_f32(out, 1.5);
        e.mem.set_u32(source, 2);
        e.mem.set_f32(source + 4, 1.25);
        e.mem.set_f32(source + 8, 2.5);
        e.mem.set_u32(source + 0x1c, array);
        e.mem.set_u32(source + 0x20, 0x7777);
        e.mem.set_u32(source + 0x24, records);
        e.mem.set_f32(source + 0x28, 3.5 + case.word(0) as f32 * 0.25);
        e.mem.set_u32(source + 0x2c, 0xaabb);
        for word in 0..3u32 {
            e.mem.set_u32(array + 4 * word, 0x100 + word);
        }
        for word in 0..32u32 {
            e.mem.set_u32(records + 4 * word, 0x200 + word);
        }
        let _log = recording(e, BUILD_CHAIN_ROWS, |_, _| {});
args![source, 0x99u32, cursor].to_vec()
}).run().assert_same();
    }
}
mod support_101_the_winding_check_switches_the_assertion_off_and_back_on_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_winding_check_switches_the_assertion_off_and_back_on_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_BASE: u32 = 0x010c_4990;

    const BOX_W: u32 = 0x0101_1d78;

    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;

    const EDGE_VALUE: u32 = 0x00dd_dc40;

    const ERROR_HANDLER: u32 = 0x0126_8360;

    const MARGIN: u32 = 0x0101_41cc;

    const MATCH_VERTICES: u32 = 0x00dd_d6f0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SET_FIELD: u32 = 0x00dd_cdd0;

    const STREAM_BEGIN: u32 = 0x00cb_1600;

    const STREAM_END: u32 = 0x00cc_00e0;

    const STREAM_INT: u32 = 0x00cc_02d0;

    const STREAM_TEXT: u32 = 0x00cc_01c0;

    const ASSERT_SLOT: u32 = 0x0900_0900;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const OBJECT_SLOT_BOX: u32 = 0x0900_0030;

    struct Rig<'a> {
        e: &'a mut Engine,
        object: u32,
        _triangle: u32,
        log: Log,
        _flags: u32,
        _allocator: u32,
    }

    fn bits(value: f32) -> u32 {
        value.to_bits()
    }

    fn collection(e: &mut Engine, shape: u32) -> u32 {
        let object = e.mem.alloc(8);
        let container = e.mem.alloc(8);
        let object_vtable = e.mem.alloc(0x40);
        let container_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(object, object_vtable);
        e.mem.set_u32(container, container_vtable);
        e.mem.set_u32(object + 4, container);
        e.mem.set_u32(object_vtable + 0x10, OBJECT_SLOT_CONTAINER);
        e.mem.set_u32(object_vtable + 0x30, OBJECT_SLOT_BOX);
        e.mem.set_u32(container_vtable + 0x14, CONTAINER_SLOT_SHAPE);
        e.register(OBJECT_SLOT_CONTAINER, |e, words| Ret {
            eax: e.mem.u32(words[0] + 4),
            ..Ret::default()
        });
        e.register_double(CONTAINER_SLOT_SHAPE, move |_, _| Ret {
            eax: shape,
            ..Ret::default()
        });
        object
    }

    fn error_handler(r: &mut Rig, byte: u8) -> u32 {
        let handler = r.e.mem.u32(ERROR_HANDLER);
        let handler_vtable = r.e.mem.u32(handler);
        r.e.mem.set_u32(handler_vtable + 0x14, 0x0900_0914);
        r.e.mem.set_u32(handler_vtable + 0x10, 0x0900_0920);
        let log = r.log.clone();
        r.e.register_double(0x0900_0914, move |e, words| {
            log.borrow_mut().push(vec![10, words[2]]);
            e.mem.set_u8(words[1], byte);
            Ret::default()
        });
        logging_double(r.e, 0x0900_0920, &r.log, 11, 0);
        handler
    }

    fn logging_double(e: &mut Engine, address: u32, log: &Log, tag: u32, eax: u32) {
        let log = log.clone();
        e.register_double(address, move |_, words| {
            let mut row = vec![tag];
            row.extend_from_slice(words);
            log.borrow_mut().push(row);
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    fn router(e: &mut Engine, log: &Log) -> u32 {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(8);
        let allocator_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, allocator_vtable);
        e.mem.set_u32(allocator_vtable + 0x10, FREE_SLOT);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        logging_double(e, FREE_SLOT, log, 8, 0);
        allocator
    }

    const CONTAINER_SLOT_SHAPE: u32 = 0x0900_0114;

    const FREE_SLOT: u32 = 0x0900_0910;

    const OBJECT_SLOT_CONTAINER: u32 = 0x0900_0010;

    const ROUTER_CELL: u32 = 0x0126_8100;

    #[test]
    fn the_winding_check_switches_the_assertion_off_and_back_on() {
        Diff::new(entry!(0x00dd_e930, support_101_the_winding_check_switches_the_assertion_off_and_back_on_agent::the_winding_check_switches_the_assertion_off_and_back_on(Ptr, u32, Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let keys: Vec<u32> = vec![7];
let shape_type: u32 =  3;
let matches: u32 =  4;
let pair:(u32,u32)=(0,0);


        e.map(0x0101_0000, 0x1_0000);
        e.map(0x010c_4000, 0x1000);
        e.map(0x011b_2000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        e.mem.set_u32(MARGIN, bits(0.5));
        e.mem.set_u32(BOX_BASE, 0x8000_0000);
        e.mem.set_u32(BOX_W, bits(0.0));
        e.mem.set_u32(DEGENERATE_TOLERANCE, bits(0.25));

        let log: Log = Rc::default();
        let shape = e.mem.alloc(0x60);
        e.mem.set_u32(shape + 0xc, shape_type);
        let object = collection(e, shape);
        let triangle = e.mem.alloc(0x80);
        for (vertex, base) in [(0u32, 1.0f32), (1, 2.0), (2, 3.0)] {
            for lane in 0..4 {
                e.mem.set_f32(
                    triangle + 0x20 + 0x10 * vertex + 4 * lane,
                    base + lane as f32 * 0.25 + case.word(0) as f32 * 0.25,
                );
            }
        }
        let flags = e.mem.alloc(8);
        e.mem.set_u16(flags, 0x1234);
        {
            let log = log.clone();
            e.register_double(OBJECT_SLOT_BOX, move |e, words| {
                let (aabb, array) = (words[1], words[2]);
                let mut row = vec![1];
                row.extend((0..8).map(|lane| e.mem.u32(aabb + 4 * lane)));
                log.borrow_mut().push(row);
                let data = e.mem.u32(array);
                for (i, key) in keys.iter().enumerate() {
                    e.mem.set_u32(data + 4 * i as u32, *key);
                }
                e.mem.set_u32(array + 4, keys.len() as u32);
                Ret::default()
            });
        }
        {
            let log = log.clone();
            e.register_double(MATCH_VERTICES, move |e, words| {
                log.borrow_mut().push(vec![3, words[0], words[1], words[2]]);
                e.mem.set_u32(words[4], pair.0);
                e.mem.set_u32(words[4] + 4, pair.1);
                Ret {
                    eax: matches,
                    ..Ret::default()
                }
            });
        }
        logging_double(e, EDGE_VALUE, &log, 4, 0x55);
        e.register(SET_FIELD, |_, words| Ret {
            eax: (words[0] << 4 | words[2]) & 0xffff,
            ..Ret::default()
        });
        logging_double(e, STREAM_BEGIN, &log, 5, 0);
        e.register(STREAM_TEXT, |_, words| Ret {
            eax: words[0],
            ..Ret::default()
        });
        e.register(STREAM_INT, |_, words| Ret {
            eax: words[0],
            ..Ret::default()
        });
        logging_double(e, STREAM_END, &log, 6, 0);
        let handler = e.mem.alloc(8);
        let handler_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(handler, handler_vtable);
        e.mem.set_u32(handler_vtable + 0xc, ASSERT_SLOT);
        e.mem.set_u32(ERROR_HANDLER, handler);
        logging_double(e, ASSERT_SLOT, &log, 7, 0);
        let allocator = router(e, &log);
        let mut r = Rig { e, object,
            _triangle: triangle,
            log,
            _flags: flags,
            _allocator: allocator,
        };
        let _handler = error_handler(&mut r, 1);
        let out = r.e.mem.alloc(8);
args![out, 5u32, r.object].to_vec()
}).run().assert_same();
    }
}
mod support_101_run_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_run_callback;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILDER_CONSTRUCTOR: u32 = 0x00dd_fb80;

    const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_0f90;

    const DISPLAY_OBJECT: u32 = 0x0126_81e0;

    const ENVIRONMENT_CONSTRUCTOR: u32 = 0x00dd_fb70;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PROCESS_GEOMETRIES: u32 = 0x00c9_83e0;

    const DESTRUCTOR: u32 = 0x7000_0001;

    const FREE_ARRAY: u32 = 0x7000_0002;

    const FREE_OBJECT: u32 = 0x7000_0003;

    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    #[test]
    fn run() {
        Diff::new(entry!(
            0x00de_0fe0,
            support_101_run_callback::run(u32, u32, u32)
        ))
        .goes_by_address(&[0x00dd_fb70, 0x00dd_fb80, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let numbers: &[u32] = &[1, 2];
            let capacity: u32 = 4;
            let log: Log = Rc::default();
            let frame = Rc::new(Cell::new(0u32));
            let block = Rc::new(Cell::new(0u32));
            let size_when_freed: Rc<RefCell<Vec<u32>>> = Rc::default();

            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, FREE_OBJECT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let element_vtable = e.mem.alloc(8);
            e.mem.set_u32(element_vtable, DESTRUCTOR);
            let objects: Vec<u32> = (0..3).map(|_| e.mem.alloc(8)).collect();
            for object in &objects {
                e.mem.set_u32(*object, element_vtable);
            }
            e.map(DISPLAY_OBJECT, 4);
            e.mem.set_u32(DISPLAY_OBJECT, 0x5555);

            let seen = Rc::clone(&log);
            let frame_seen = Rc::clone(&frame);
            e.register_double(ENVIRONMENT_CONSTRUCTOR, move |e, a| {
                frame_seen.set(a[0]);
                seen.borrow_mut().push(("environment", a.to_vec()));
                e.mem.set_u32(a[0], 8);
                e.mem.set_u32(a[0] + 4, 8);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(BUILDER_CONSTRUCTOR, move |e, a| {
                let (first, second) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
                seen.borrow_mut()
                    .push(("builder", vec![a[0], a[1], first, second]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let block_seen = Rc::clone(&block);
            let numbers = numbers.to_vec();
            let element_objects = objects.clone();
            e.register_double(BUILD_DISPLAY_GEOMETRIES, move |e, a| {
                let initial = vec![e.mem.u32(a[2]), e.mem.u32(a[2] + 4), e.mem.u32(a[2] + 8)];
                seen.borrow_mut()
                    .push(("build", [vec![a[0], a[1], a[2]], initial].concat()));
                let at = e.mem.alloc(4 * numbers.len().max(1) as u32);
                block_seen.set(at);
                for (k, number) in numbers.iter().enumerate() {
                    let object = match *number {
                        0 => 0,
                        n => element_objects[n as usize - 1],
                    };
                    e.mem.set_u32(at + 4 * k as u32, object);
                }
                e.mem.set_u32(a[2], at);
                e.mem.set_u32(a[2] + 4, numbers.len() as u32);
                e.mem.set_u32(a[2] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(PROCESS_GEOMETRIES, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[1] + 4));
                seen.borrow_mut().push(("process", words));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(DESTRUCTOR, move |_, a| {
                seen.borrow_mut().push(("destroy", a.to_vec()));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let frame_seen = Rc::clone(&frame);
            let sizes = Rc::clone(&size_when_freed);
            e.register_double(FREE_ARRAY, move |e, a| {
                sizes.borrow_mut().push(e.mem.u32(frame_seen.get() + 4));
                seen.borrow_mut().push(("free array", a[1..].to_vec()));
                Ret::default()
            });

            let _pinned = e.next_stack_local(0x24);
            args![0x1111u32, 0x2222u32, 0x3333u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_101_walk_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_walk_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn walk() {
        Diff::new(entry!(
            0x00df_2040,
            support_101_walk_callback::walk(i32, i32, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let found: i32 = 3 - case.word(0) as i32;
            let count: i32 = 5;
            let matrices = e.mem.alloc(0x3c0 * 6);
            let flags = e.mem.alloc(0x40 * 6);
            for word in 0..(0x3c0 * 6 / 4) {
                e.mem.set_f32(matrices + 4 * word, word as f32);
            }
            let log: CallLog = Rc::default();
            let seen = log.clone();
            e.register_double(0x00df_0870, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..48 {
                    words.push(e.mem.u32(a[3] + 4 * word));
                }
                words.push(e.mem.u32(a[4]));
                seen.borrow_mut().push(words);
                Ret::default()
            });
            args![found, count, flags, matrices].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_101_select_limit_axis_chain_limits {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_select_limit_axis_chain_limits;
    #[test]
    fn select_limit_axis() {
        Diff::new(entry!(
            0x00df_1260,
            support_101_select_limit_axis_chain_limits::select_limit_axis(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let count = 1u32;
            let info = e.mem.alloc(0x80);
            let ctx = e.mem.alloc(0x30);
            let links = e.mem.alloc(0x90 * count);
            let seconds = e.mem.alloc(0x60 * count);
            let table = e.mem.alloc(4 * (count + 1));
            let bodies = e.mem.alloc(0x100 * (count + 1));
            let matrices = e.mem.alloc(0x3c0 * count);
            let flags = e.mem.alloc(0x40 * count);
            let vectors = e.mem.alloc(0x20 * (count + 1));
            let rows = e.mem.alloc(0x20 * count);
            e.mem.set_f32(info + 0x40, 2.0);
            for index in 0..=count {
                e.mem.set_u32(table + 4 * index, 0x100 * index);
            }
            for word in 0..0x20 / 4 * count {
                e.mem.set_f32(rows + 4 * word, 99.0);
            }
            for (word, value) in [
                (0, info),
                (1, count),
                (2, 3.0f32.to_bits()),
                (3, 2.0f32.to_bits()),
                (4, links),
                (5, seconds),
                (6, table),
                (7, bodies),
                (8, matrices),
                (9, flags),
                (10, vectors),
                (11, rows),
            ] {
                e.mem.set_u32(ctx + 4 * word, value);
            }
            let link = e.mem.alloc(4);
            let axis = e.mem.alloc(4);
            e.mem.set_u32(link, 0xdead);
            e.mem.set_u32(axis, 0xbeef);
            e.register_double(0x00e2_9510, |e, a| {
                for i in 0..8 {
                    e.mem.set_u32(a[0] + 4 * i, 0);
                }
                Ret::default()
            });
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(0x010d_5288, 2.0);
            let value = e.mem.alloc(4);
            for lane in 0..3 {
                e.mem
                    .set_f32(vectors + 0x30 + lane * 4, [1.0, 2.0, 3.0][lane as usize]);
            }
            e.mem.set_f32(flags + 8, 0.25);
            e.mem.set_f32(flags + 0x18, 0.5);
            e.mem
                .set_f32(flags + 0x2c, 0.25 + case.word(0) as f32 * 0.25);
            args![ctx, link, axis, value].to_vec()
        })
        .goes_by_address(&[0x00e2_9510])
        .run()
        .assert_same();
    }

    #[test]
    fn select_error_axis() {
        Diff::new(entry!(
            0x00df_1430,
            support_101_select_limit_axis_chain_limits::select_error_axis(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let count = 1u32;
            let info = e.mem.alloc(0x80);
            let ctx = e.mem.alloc(0x30);
            let links = e.mem.alloc(0x90 * count);
            let seconds = e.mem.alloc(0x60 * count);
            let table = e.mem.alloc(4 * (count + 1));
            let bodies = e.mem.alloc(0x100 * (count + 1));
            let matrices = e.mem.alloc(0x3c0 * count);
            let flags = e.mem.alloc(0x40 * count);
            let vectors = e.mem.alloc(0x20 * (count + 1));
            let rows = e.mem.alloc(0x20 * count);
            e.mem.set_f32(info + 0x40, 2.0);
            for index in 0..=count {
                e.mem.set_u32(table + 4 * index, 0x100 * index);
            }
            for word in 0..0x20 / 4 * count {
                e.mem.set_f32(rows + 4 * word, 99.0);
            }
            for (word, value) in [
                (0, info),
                (1, count),
                (2, 3.0f32.to_bits()),
                (3, 2.0f32.to_bits()),
                (4, links),
                (5, seconds),
                (6, table),
                (7, bodies),
                (8, matrices),
                (9, flags),
                (10, vectors),
                (11, rows),
            ] {
                e.mem.set_u32(ctx + 4 * word, value);
            }
            let link = e.mem.alloc(4);
            let axis = e.mem.alloc(4);
            e.mem.set_u32(link, 0xdead);
            e.mem.set_u32(axis, 0xbeef);
            e.register_double(0x00e2_9510, |e, a| {
                for i in 0..8 {
                    e.mem.set_u32(a[0] + 4 * i, 0);
                }
                Ret::default()
            });
            e.mem.set_u8(flags, 0x37);
            for (lane, error) in [(0u32, 2.0f32), (1, -3.0), (2, 5.0)] {
                e.mem.set_f32(seconds + 0x20 * lane + 0x1c, error);
                e.mem
                    .set_f32(flags + 0x14 * lane + 0x10, 1.0 + case.word(0) as f32 * 0.25);
            }
            e.register_double(0x00e2_9250, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![ctx, link, axis].to_vec()
        })
        .goes_by_address(&[0x00e2_9510])
        .run()
        .assert_same();
    }

    #[test]
    fn prepare_link_matrices() {
        Diff::new(entry!(
            0x00df_19e0,
            support_101_select_limit_axis_chain_limits::prepare_link_matrices(
                i32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let count = 1u32;
            let floats = e.mem.alloc(0x10);
            let flags = e.mem.alloc(0x40 * count);
            let links = e.mem.alloc(0x90 * count);
            let seconds = e.mem.alloc(0x60 * count);
            let table = e.mem.alloc(4 * (count + 1));
            let bodies = e.mem.alloc(0x100 * (count + 1));
            let matrices = e.mem.alloc(0x3c0 * count);
            for (word, value) in [0.5f32, 2.0, 1.5, 4.0].iter().enumerate() {
                e.mem.set_f32(floats + 4 * word as u32, *value);
            }
            for word in 0..0x3c0 / 4 * count {
                e.mem.set_f32(matrices + 4 * word, 9.0);
            }
            e.mem.set_u32(table + 4, 0x100);
            e.mem.set_f32(links, 1.0);
            e.mem.set_f32(seconds + 4, 2.0 + case.word(0) as f32 * 0.25);
            e.register_double(0x00df_0870, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![1i32, floats, flags, links, seconds, table, bodies, matrices, 0xabcdu32].to_vec()
        })
        .goes_by_address(&[0x00df_0870])
        .run()
        .assert_same();
    }
}
mod display_constraint_drawers {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::display_constraint_drawers;
    fn scene(e: &mut Engine, variant: u32) -> Vec<u32> {
        let set_block = |e: &mut Engine, p: u32, v: [f32; 4]| {
            for (i, value) in v.into_iter().enumerate() {
                e.mem.set_f32(p + 4 * i as u32, value);
            }
        };
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(0x0101_1d78, 0.0);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_u32(0x010c_44d0, 0x8000_0000);
        e.mem.set_u32(0x010c_44d0 + 4, 0x8000_0000);
        e.mem.set_u32(0x010c_44d0 + 8, 0x8000_0000);
        e.mem.set_u32(0x010c_44d0 + 12, 0x8000_0000);
        e.mem
            .set_f64(0x0103_0f38, f64::from_bits(0x3ff9_21fb_6000_0000));
        e.mem.set_f64(0x0101_de30, 0.75);
        e.mem.set_f64(0x0109_7800, -0.75);
        e.mem.set_f64(0x0101_1588, 0.5);

        let drawer = e.mem.alloc(0x300);
        for (offset, value) in [
            (0x1c, 2.0f32),
            (0, 3.0),
            (0xc, 5.0),
            (0x10, 7.0),
            (0x14, 11.0),
            (4, 13.0),
        ] {
            e.mem.set_f32(drawer + offset, value);
        }
        e.mem.set_u32(drawer + 0x18, 24);
        set_block(e, drawer + 0x40, [10.0, 20.0, 30.0, 0.0]);
        set_block(e, drawer + 0x50, [1.0, 2.0, 3.0, 0.0]);
        let data = e.mem.alloc(0x100);
        set_block(e, data + 0x20, [0.0, 0.0, 1.0, 0.0]);
        set_block(e, data + 0x30, [1.0, 0.0, 0.0, 0.0]);
        set_block(e, data + 0x40, [0.0, 3.0, 4.0, 0.0]);
        set_block(e, data + 0x50, [1.0, 0.0, 0.0, 0.0]);
        set_block(e, data + 0x60, [0.0, 1.0, 0.0, 0.0]);
        set_block(e, data + 0x70, [0.0, 0.0, 1.0, 0.0]);
        e.mem.set_f32(data + 0x84, 0.25);
        e.mem.set_f32(data + 0x88, 0.75);
        e.mem.set_f32(data + 0xa0, 0.7);
        e.mem.set_f32(data + 0xb0, 0.4);
        e.mem.set_f32(data + 0xb4, -0.3);
        let constraint = e.mem.alloc(0x20);
        e.mem.set_u32(constraint + 0xc, data);
        let handler = e.mem.alloc(8);
        let vt = e.mem.alloc(0x60);
        e.mem.set_u32(handler, vt);
        e.mem.set_u32(vt + 0x24, 0x0200_0100);
        e.mem.set_u32(vt + 0x38, 0x0200_0120);
        let router = e.mem.alloc(32);
        e.register_double(0x00c8_5750, move |_, _| router.into_ret());
        e.register_double(0x00c9_08c0, |e, a| {
            let data = e.mem.alloc(a[2] * 4);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2] | 0x8000_0000);
            Ret::default()
        });
        e.mem.set_f64(0x0101_1598, -0.5);
        e.mem.set_f32(0x0104_eab4, 1.0);
        for addr in [
            0x00e1_0a10,
            0x00de_47e0,
            0x00de_44c0,
            0x00de_4530,
            0x00c7_f640,
            0x00c7_f700,
            0x00e1_0d50,
            0x00ca_bb00,
            0x00ca_bb30,
            0x00de_5370,
            0x00de_4950,
            0x00de_4ee0,
            0x0200_0100,
            0x0200_0120,
            0x00ec_62c0,
        ] {
            e.register_double(addr, |_, _| Ret {
                eax: 2,
                ..Ret::default()
            });
        }
        args![drawer, constraint, handler, 3u32 + variant, 5u32].to_vec()
    }

    #[test]
    fn draw_cone_plane() {
        Diff::new(entry!(
            0x00de_59f0,
            display_constraint_drawers::draw_cone_plane(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_44c0,
            0x00c7_f700,
            0x00e1_0d50,
            0x00ca_bb00,
            0x00de_5370,
            0x00de_4ee0,
            0x00c8_5750,
            0x00c9_08c0,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn draw_limit_fan() {
        Diff::new(entry!(
            0x00de_5fe0,
            display_constraint_drawers::draw_limit_fan(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_4530,
            0x00de_44c0,
            0x00c7_f700,
            0x00ca_bb30,
            0x00de_4950,
            0x00c8_5750,
            0x00c9_08c0,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn draw_row() {
        Diff::new(entry!(
            0x00de_6550,
            display_constraint_drawers::draw_row(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_44c0,
            0x00de_4530,
            0x00c7_f700,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn draw_packed_cone() {
        Diff::new(entry!(
            0x00de_6730,
            display_constraint_drawers::draw_packed_cone(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_44c0,
            0x00c7_f700,
            0x00e1_0d50,
            0x00ca_bb00,
            0x00de_5370,
            0x00de_4ee0,
            0x00c8_5750,
            0x00c9_08c0,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn draw_frame_limits() {
        Diff::new(entry!(
            0x00de_6d80,
            display_constraint_drawers::draw_frame_limits(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_44c0,
            0x00de_4530,
            0x00c7_f700,
            0x00ca_bb30,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn draw_axis_marks() {
        Diff::new(entry!(
            0x00de_71d0,
            display_constraint_drawers::draw_axis_marks(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_4530,
            0x00de_44c0,
            0x00c7_f700,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn draw_hinge() {
        Diff::new(entry!(
            0x00de_7730,
            display_constraint_drawers::draw_hinge(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_44c0,
            0x00de_4530,
            0x00c7_f700,
            0x00ca_bb30,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn draw_range() {
        Diff::new(entry!(
            0x00de_7a70,
            display_constraint_drawers::draw_range(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_4530,
            0x00de_44c0,
            0x00c7_f700,
            0x00ca_bb30,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn draw_hinge_axis() {
        Diff::new(entry!(
            0x00de_7f20,
            display_constraint_drawers::draw_hinge_axis(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| scene(e, case.word(0)))
        .goes_by_address(&[
            0x00e1_0a10,
            0x00de_47e0,
            0x00c7_f640,
            0x00de_4530,
            0x00de_44c0,
            0x00c7_f700,
            0x00ca_bb30,
        ])
        .run()
        .assert_same();
    }
}
mod support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products_contact;
    use engine_typed::havok::HAVOK;
    fn put(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
    }

    #[test]
    fn the_drift_along_the_normal_is_a_difference_of_two_cross_products() {
        Diff::new(entry!(0x00df_2510, support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products_contact::the_drift_along_the_normal_is_a_difference_of_two_cross_products(Ptr, Ptr, Ptr, Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let a1 = e.mem.alloc(0x1d0 + 0x10);
        let a2 = e.mem.alloc(0x1d0 + 0x10);
        let a3 = e.mem.alloc(0x10);
        let a4 = e.mem.alloc(0x10);
        let a5 = e.mem.alloc(0x20);
        put(e, a5, [5.0, 3.0, 2.0, 0.0]);
        put(e, a5 + 0x10, [1.0, 2.0, 3.0, 0.0]);
        put(e, a3, [1.0, 1.0, 1.0, 0.0]);
        put(e, a4, [2.0, 0.0, 1.0, 0.0]);
        put(e, a1 + 0x1c0, [1.0, 2.0, 3.0, 0.0]);
        put(e, a1 + 0x1b0, [1.0, 0.0, 0.0, 0.0]);
        put(e, a2 + 0x1c0, [0.0, 1.0, 2.0, 0.0]);
        put(e, a2 + 0x1b0, [0.0, 1.0 + case.word(0) as f32 * 0.25, 0.0, 0.0]);


args![a1, a2, a3, a4, a5].to_vec()
}).run().assert_same();
    }
}
mod support_101_check_winding_contact_queries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_check_winding_contact_queries;
    #[test]
    fn check_winding() {
        Diff::new(entry!(0x00dd_e4c0, support_101_check_winding_contact_queries::check_winding(Ptr, u32, u32, i32, u32, Ptr) -> bool))
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let router=e.mem.alloc(32);e.register_double(0x00c8_5750,move|_,_|router.into_ret());
                let object = e.mem.alloc(32);
                let triangle = e.mem.alloc(128);
                let flags = e.mem.alloc(4);
                let vt = e.mem.alloc(64);
                e.mem.set_u32(object, vt);
                e.mem.set_u32(vt + 48, 0x0200_0100);
                e.mem.set_f32(triangle + 0x30, 1.0);
                e.mem.set_f32(0x0101_41cc, 0.0001 + case.word(0) as f32 * 0.25);
                e.register_double(0x0200_0100, |e, a| {
                    let data = e.mem.u32(a[2]);
                    e.mem.set_u32(data, 17);
                    e.mem.set_u32(a[2] + 4, 1);
                    Ret::default()
                });
                args![object, triangle, 17u32, 1i32, 1u32, flags].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}
mod support_101_a_small_divisor_is_raised_to_the_floor_first_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_a_small_divisor_is_raised_to_the_floor_first_conversion;
    use engine_typed::havok::HAVOK;
    struct Rig {
        this: u32,
        pair: u32,
    }

    fn put(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
    }

    #[test]
    fn a_small_divisor_is_raised_to_the_floor_first() {
        Diff::new(
            entry!(0x00df_6380, support_101_a_small_divisor_is_raised_to_the_floor_first_conversion::a_small_divisor_is_raised_to_the_floor_first(Ptr, Ptr) -> f32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let divisor: [f32; 4] = [-1.0, 0.0, f32::NAN, 0.25];
                let floor: [f32; 4] = [0.5, 0.5, 0.5, 0.5];
                let this = e.mem.alloc(0x80);
                let rows = e.mem.alloc(0x30);
                let pair = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x74, rows);
                put(e, rows, [1.0, 2.0, 3.0, 0.0]);
                put(e, rows + 0x10, [4.0, 5.0, 6.0, 0.0]);
                put(e, rows + 0x20, [7.0, 8.0, 9.0, 0.0]);
                put(e, this + 0x60, divisor);
                put(e, pair, [1.0, 2.0, 3.0, 0.0]);
                put(e, pair + 0x10, [1.0, 0.5, 2.0 + case.word(0) as f32 * 0.25, 0.0]);
                e.map(0x0100_0000, 0x0030_0000);
                put(e, 0x010c_7200, floor);
                let r = Rig { this, pair };
                args![r.this, r.pair].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEM_MOVE: u32 = 0x00d2_cc70;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn array_of(e: &mut Engine, values: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(12 * 16);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, values.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 12 * i as u32, *v);
            e.mem.set_u32(data + 12 * i as u32 + 4, *v + 1);
            e.mem.set_u32(data + 12 * i as u32 + 8, *v + 2);
        }
        array
    }

    fn move_double(e: &mut Engine, log: &Log) {
        let log = log.clone();
        e.register_double(MEM_MOVE, move |e, words| {
            let mut row = vec![0];
            row.extend_from_slice(words);
            log.borrow_mut().push(row);
            let bytes = e.mem.bytes(words[1], words[2]);
            e.mem.write(words[0], &bytes);
            Ret::default()
        });
    }

    #[test]
    fn the_record_copy_moves_seventeen_words_and_returns_this() {
        Diff::new(entry!(0x00dd_ea00, support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch::the_record_copy_moves_seventeen_words_and_returns_this(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let source = e.mem.alloc(0x50);
                let this = e.mem.alloc(0x50);
                for word in 0..20 {
                    e.mem.set_u32(source + 4 * word, 0x10 + word+case.word(0));
                }
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn splicing_replaces_elements_and_moves_the_tail() {
        Diff::new(entry!(0x00dd_eab0, support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch::splicing_replaces_elements_and_moves_the_tail(Ptr, u32, i32, i32, u32, i32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let log: Log = Rc::default();
                move_double(e, &log);
                let array = array_of(e, &[10, 20, 30, 40], 8);
                let source = array_of(e, &[1, 2], 2);
                let source_data = e.mem.u32(source);
                args![array, 0u32, 1u32, 2u32, source_data, 2u32-case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_101_a_degenerate_triangle_clears_the_word_and_answers_true_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_a_degenerate_triangle_clears_the_word_and_answers_true_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_BASE: u32 = 0x010c_4990;

    const BOX_W: u32 = 0x0101_1d78;

    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;

    const IS_DEGENERATE: u32 = 0x00ce_b8d0;

    const MARGIN: u32 = 0x0101_41cc;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn bits(value: f32) -> u32 {
        value.to_bits()
    }

    fn collection(e: &mut Engine, shape: u32) -> u32 {
        let object = e.mem.alloc(8);
        let container = e.mem.alloc(8);
        let object_vtable = e.mem.alloc(0x40);
        let container_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(object, object_vtable);
        e.mem.set_u32(container, container_vtable);
        e.mem.set_u32(object + 4, container);
        e.mem.set_u32(object_vtable + 0x10, OBJECT_SLOT_CONTAINER);
        e.mem.set_u32(object_vtable + 0x30, OBJECT_SLOT_BOX);
        e.mem.set_u32(container_vtable + 0x14, CONTAINER_SLOT_SHAPE);
        e.register(OBJECT_SLOT_CONTAINER, |e, words| Ret {
            eax: e.mem.u32(words[0] + 4),
            ..Ret::default()
        });
        e.register_double(CONTAINER_SLOT_SHAPE, move |_, _| Ret {
            eax: shape,
            ..Ret::default()
        });
        object
    }

    const CONTAINER_SLOT_SHAPE: u32 = 0x0900_0114;

    const OBJECT_SLOT_BOX: u32 = 0x0900_0030;

    const OBJECT_SLOT_CONTAINER: u32 = 0x0900_0010;

    const RECORD_LESS: u32 = 0x00dd_cda0;

    fn less_double(e: &mut Engine) {
        e.register(RECORD_LESS, |e, words| {
            let a = e.mem.f32(words[1] + 8);
            let b = e.mem.f32(words[2] + 8);
            e.mem.set_u8(words[0], u8::from(a < b));
            Ret {
                eax: words[0],
                ..Ret::default()
            }
        });
    }

    fn records(e: &mut Engine, keys: &[f32]) -> u32 {
        let data = e.mem.alloc(12 * keys.len() as u32);
        for (i, key) in keys.iter().enumerate() {
            e.mem.set_u32(data + 12 * i as u32, i as u32);
            e.mem.set_u32(data + 12 * i as u32 + 4, 0xaa);
            e.mem.set_f32(data + 12 * i as u32 + 8, *key);
        }
        data
    }

    #[test]
    fn a_degenerate_triangle_clears_the_word_and_answers_true() {
        Diff::new(entry!(0x00dd_e880, support_101_a_degenerate_triangle_clears_the_word_and_answers_true_link::a_degenerate_triangle_clears_the_word_and_answers_true(u32, Ptr, u32, Ptr) -> bool)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0101_0000, 0x1_0000);
        e.map(0x010c_4000, 0x1000);
        e.map(0x011b_2000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        e.mem.set_u32(MARGIN, bits(0.5));
        e.mem.set_u32(BOX_BASE, 0x8000_0000);
        e.mem.set_u32(BOX_W, bits(0.0));
        e.mem.set_u32(DEGENERATE_TOLERANCE, bits(0.25 + case.word(0) as f32 * 0.25));

        let log: Log = Rc::default();
        let shape = e.mem.alloc(0x60);
        let object = collection(e, shape);
        {
            let log = log.clone();
            e.register_double(IS_DEGENERATE, move |e, words| {
                log.borrow_mut().push(words.to_vec());
                e.mem.set_u8(words[0], 1);
                Ret {
                    eax: words[0],
                    ..Ret::default()
                }
            });
        }
        let flags = e.mem.alloc(8);
        e.mem.set_u16(flags, 0xffff);
args![5u32, object, 1u32, flags].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_quicksort_orders_records_by_their_third_float() {
        Diff::new(entry!(0x00dd_eb70, support_101_a_degenerate_triangle_clears_the_word_and_answers_true_link::the_quicksort_orders_records_by_their_third_float(u32, i32, i32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        less_double(e);
        let keys = [5.0, 1.0, 4.0, 2.0, 9.0, 0.5, 7.0, 3.0, 8.0, 6.0, 1.5 + case.word(0) as f32 * 0.25];
        let data = records(e, &keys);
args![data, 0u32, 10u32, 0u32].to_vec()
}).run().assert_same();
    }
}
mod quantized_rays_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::quantized_rays_havok;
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

    fn router(e: &mut Engine) {
        let r = e.mem.alloc(64);
        let scratch = e.mem.alloc(8192);
        e.mem.set_u32(r, scratch);
        e.register_double(0x00c8_5750, move |_, _| r.into_ret());
    }

    #[test]
    fn quantized_rays_sweep() {
        Diff::new(entry!(0x00df_2750,quantized_rays_havok::sweep(Ptr, Ptr, Ptr, Ptr, f32) ->Ptr))
            .local_at(0x0200_0004, 1, 1)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let [a, b, c, d, u, v, w, x] = buffers(e);
                for i in 0..4 {
                    e.mem.set_u32(0x0126_8550 + 4 * i, u32::MAX);
                }
                values(e, 0x011b_9490, &[f32::from_bits(0x3780_0080); 4]);
                router(e);
                e.mem.set_u32(b, u);
                e.mem.set_u32(b + 12, 8);
                e.mem.set_u32(b + 28, v);
                e.mem.set_u32(u + 4, 1);
                for k in 0..3 {
                    e.mem.set_f32(b + 64 + 4 * k, 65535.);
                    e.mem.set_u16(v + 8 + k * 2, 8);
                }
                e.mem.set_u32(w, x);
                for i in [4, 8, 12] {
                    e.mem.set_u32(x + i, 0x0200_0000 + i);
                    e.register_double(0x0200_0000 + i, |_, _| Ret {
                        st0: 1.,
                        ..Ret::default()
                    });
                }
                values(e, c, &[-1., 2., 3., 0., 10., 2., 3., 0.]);
                values(e, d, &[10., 2., 3., 0.]);
                args![a, b, c, w, 0.5f32 + case.word(0) as f32 * 0.25].to_vec()
            })
            .goes_by_address(&[0x00c8_5750])
            .run()
            .assert_same();
    }
}
mod support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene;
    use engine_typed::havok::HAVOK;
    use std::rc::Rc;
    const BLOCK_BUILD: u32 = 0x00e2_9470;

    const BLOCK_FINISH: u32 = 0x00e2_9380;

    const BLOCK_PREPARE: u32 = 0x00e2_9250;

    const BLOCK_REFINE: u32 = 0x00e2_98f0;

    const MINIMUM: u32 = 0x0104_da4c;

    struct Block {
        block: u32,
        flagrec: u32,
        out: u32,
        cursor: u32,
        _log: OrderedLog,
    }

    const E29250: u32 = BLOCK_PREPARE;

    const E29380: u32 = BLOCK_FINISH;

    const E29470: u32 = BLOCK_BUILD;

    const E298F0: u32 = BLOCK_REFINE;

    type OrderedLog = crate::Observations<(u32, Vec<u32>)>;

    struct Chain {
        ctx: u32,
        rows: u32,
        _count: u32,
    }

    fn fill(e: &mut Engine, at: u32, words: u32, seed: &mut u32) {
        for word in 0..words {
            let value = small(seed);
            e.mem.set_f32(at + 4 * word, value);
        }
    }

    fn small(seed: &mut u32) -> f32 {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((*seed >> 16) % 7) as f32 - 3.0
    }

    #[test]
    fn a_block_step_runs_the_helpers_in_order_and_clamps_six_floats() {
        Diff::new(entry!(0x00df_0870, support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::a_block_step_runs_the_helpers_in_order_and_clamps_six_floats(u32, Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x00df_06a0,0x00df_07c0,0x00e2_9250,0x00e2_9470,0x00e2_9380,0x00e2_98f0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        let block = e.mem.alloc(0x3c0 + 0x40);
        for word in 0..0x3c0 / 4 {
            e.mem.set_f32(block + 4 * word, word as f32);
        }
        let flagrec = e.mem.alloc(0x40);
        let out = e.mem.alloc(0xc0);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, 0x1234);
        e.mem.set_f32(MINIMUM, 0.25);
        let log: OrderedLog = Rc::default();
        for (address, words) in [
            (0x00df_06a0u32, 4usize),
            (0x00df_07c0, 2),
            (E29250, 2),
            (E29470, 3),
            (E29380, 2),
            (E298F0, 2),
        ] {
            let seen = log.clone();
            e.register_double(address, move |e, a| {
                assert_eq!(a.len(), words);
                let mut copy = a.to_vec();
                if address == 0x00df_06a0 {
                    for lane in 0..(24 * 4) {
                        copy.push(e.mem.u32(a[2] + 4 * lane));
                    }
                }
                if address == E298F0 {
                    for lane in 0..(12 * 4) {
                        copy.push(e.mem.u32(a[1] + 4 * lane));
                    }
                }
                seen.borrow_mut().push((address, copy));
                Ret::default()
            });
        }
        let r = Block{block,
            flagrec,
            out,
            cursor,
            _log: log,
        };


        let source = r.block + 0x240;
        e.mem.set_f32(source, -1.0);
        e.mem.set_f32(source + 0x10 + 4, 0.25);
        e.mem.set_f32(source + 0x20 + 8, f32::NAN);
        e.mem.set_f32(source + 0x90, 5.0);
        e.mem.set_f32(source + 0xa0 + 4, 0.2);
        e.mem.set_f32(source + 0xb0 + 8, 1.0 + case.word(0) as f32 * 0.25);
args![1u32, r.block, r.flagrec, r.out, r.cursor].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_two_rows_of_every_axis_follow_the_formulas() {
        Diff::new(entry!(0x00df_0d30, support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::the_two_rows_of_every_axis_follow_the_formulas(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let count: u32 = 2;
let seed: u32 =  12345;


        let mut seed = seed;
        let info = e.mem.alloc(0x80);
        let ctx = e.mem.alloc(0x30);
        let links = e.mem.alloc(0x90 * count);
        let seconds = e.mem.alloc(0x60 * count);
        let table = e.mem.alloc(4 * (count + 1));
        let bodies = e.mem.alloc(0x100 * (count + 1));
        let matrices = e.mem.alloc(0x3c0 * count);
        let flags = e.mem.alloc(0x40 * count);
        let vectors = e.mem.alloc(0x20 * (count + 1));
        let rows = e.mem.alloc(0x20 * count);
        e.mem.set_f32(info + 0x40, 2.0);
        fill(e, links, 0x90 / 4 * count, &mut seed);
        fill(e, seconds, 0x60 / 4 * count, &mut seed);
        fill(e, bodies, 0x100 / 4 * (count + 1), &mut seed);
        fill(e, flags, 0x40 / 4 * count, &mut seed);
        for index in 0..=count {
            e.mem.set_u32(table + 4 * index, 0x100 * index);
        }
        for word in 0..0x20 / 4 * count {
            e.mem.set_f32(rows + 4 * word, 99.0 + case.word(0) as f32 * 0.25);
        }
        for (word, value) in [
            (0, info),
            (1, count),
            (2, 3.0f32.to_bits()),
            (3, 2.0f32.to_bits()),
            (4, links),
            (5, seconds),
            (6, table),
            (7, bodies),
            (8, matrices),
            (9, flags),
            (10, vectors),
            (11, rows),
        ] {
            e.mem.set_u32(ctx + 4 * word, value);
        }
        let c = Chain{ctx,
            rows,
            _count: count,
        };
args![c.ctx, c.rows].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_single_row_value_matches_the_second_row_of_the_full_pass() {
        Diff::new(entry!(0x00df_1060, support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::a_single_row_value_matches_the_second_row_of_the_full_pass(u32, u32, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let count: u32 = 2;
let seed: u32 =  99;


        let mut seed = seed;
        let info = e.mem.alloc(0x80);
        let ctx = e.mem.alloc(0x30);
        let links = e.mem.alloc(0x90 * count);
        let seconds = e.mem.alloc(0x60 * count);
        let table = e.mem.alloc(4 * (count + 1));
        let bodies = e.mem.alloc(0x100 * (count + 1));
        let matrices = e.mem.alloc(0x3c0 * count);
        let flags = e.mem.alloc(0x40 * count);
        let vectors = e.mem.alloc(0x20 * (count + 1));
        let rows = e.mem.alloc(0x20 * count);
        e.mem.set_f32(info + 0x40, 2.0);
        fill(e, links, 0x90 / 4 * count, &mut seed);
        fill(e, seconds, 0x60 / 4 * count, &mut seed);
        fill(e, bodies, 0x100 / 4 * (count + 1), &mut seed);
        fill(e, flags, 0x40 / 4 * count, &mut seed);
        for index in 0..=count {
            e.mem.set_u32(table + 4 * index, 0x100 * index);
        }
        for word in 0..0x20 / 4 * count {
            e.mem.set_f32(rows + 4 * word, 99.0 + case.word(0) as f32 * 0.25);
        }
        for (word, value) in [
            (0, info),
            (1, count),
            (2, 3.0f32.to_bits()),
            (3, 2.0f32.to_bits()),
            (4, links),
            (5, seconds),
            (6, table),
            (7, bodies),
            (8, matrices),
            (9, flags),
            (10, vectors),
            (11, rows),
        ] {
            e.mem.set_u32(ctx + 4 * word, value);
        }
        let c = Chain{ctx,
            rows,
            _count: count,
        };
args![0u32, 1u32, c.ctx, c.rows].to_vec()
}).run().assert_same();
    }
}
mod support_101_a_vetted_slot_runs_the_handler_the_table_selects_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_a_vetted_slot_runs_the_handler_the_table_selects_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const HANDLER: u32 = 0x0a00_0020;

    struct Rig {
        this: u32,
        slot: u32,
        _owner: u32,
        _verdict: Rc<Cell<u8>>,
        _verdict_calls: CallLog,
        _handler_calls: CallLog,
    }

    const VERDICT: u32 = 0x0a00_0010;

    #[test]
    fn a_vetted_slot_runs_the_handler_the_table_selects() {
        Diff::new(entry!(0x00df_6a60, support_101_a_vetted_slot_runs_the_handler_the_table_selects_scene::a_vetted_slot_runs_the_handler_the_table_selects(Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let this = e.mem.alloc(0x40);
        let holder = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x10);
        let owner = e.mem.alloc(0x10);
        let other = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x1000);
        let target = e.mem.alloc(0x20);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, target);
        e.mem.set_u32(target + 0xc, 0x10);
        e.mem.set_u32(holder + 8, vtable);
        e.mem.set_u32(vtable + 4, VERDICT);
        e.mem.set_f32(owner + 4, 2.5 + case.word(0) as f32 * 0.25);
        e.mem.set_u32(this + 0xc, holder);
        e.mem.set_u32(this + 0x10, owner);
        e.mem.set_u32(this + 0x14, other);
        e.mem.set_u32(this + 0x18, 3);
        e.mem.set_u32(this + 0x20, table);
        e.mem.set_u8(table + 0x200 + 0x10, 2);
        e.mem.set_u32(table + 0x9a8 + 2 * 20, HANDLER);
        let verdict = Rc::new(Cell::new(1u8));
        let verdict_calls: CallLog = Rc::default();
        let handler_calls: CallLog = Rc::default();
        {
            let verdict = verdict.clone();
            let log = verdict_calls.clone();
            e.register_double(VERDICT, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[1]));
                log.borrow_mut().push(words);
                e.mem.set_u8(a[1], verdict.get());
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        }
        {
            let log = handler_calls.clone();
            e.register_double(HANDLER, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
        }
        let r = Rig{this,
            slot,
            _owner: owner,
            _verdict: verdict,
            _verdict_calls: verdict_calls,
            _handler_calls: handler_calls,
        };
args![r.this, r.slot].to_vec()
}).run().assert_same();
    }
}
mod support_101_the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ALLOCATOR_FREE: u32 = 0x0b00_0010;

    struct Rig {
        this: u32,
        owner: u32,
        a1: u32,
        a2: u32,
        _array: u32,
        _items: Vec<u32>,
        _frees: CallLog,
    }

    fn logging(e: &mut Engine, address: u32, eax: u32) -> CallLog {
        let log: CallLog = Rc::default();
        let seen = log.clone();
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                eax,
                ..Ret::default()
            }
        });
        log
    }

    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed() {
        Diff::new(entry!(0x00df_2640, support_101_the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed_scene::the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let items: usize = 2;
let size: u32 =  3;
let capacity: u32 =  16;


        let this = e.mem.alloc(0x40);
        let owner = e.mem.alloc(0x70);
        let a1 = e.mem.alloc(0x10);
        let a2 = e.mem.alloc(0x30);
        let scene = e.mem.alloc(0x40);
        let holder = e.mem.alloc(0x40);
        let array = holder + 0x28;
        let list = e.mem.alloc(4 * 8);
        let data = e.mem.alloc(4 * 16);
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        let mut item_ptrs = Vec::new();
        for index in 0..items as u32 {
            let item = e.mem.alloc(0x30);
            e.mem.set_u32(list + 4 * index, item);
            item_ptrs.push(item);
        }
        e.mem.set_u32(this + 0x18, owner);
        e.mem.set_u32(owner + 0x5c, list);
        e.mem.set_u32(owner + 0x60, items as u32);
        e.mem.set_u32(owner + 0x64, 8);
        e.mem.set_u32(owner + 0xc, 100);
        e.mem.set_u32(owner + 0x10, 200);
        e.mem.set_u16(a1 + 4, 0x1234);
        e.mem.set_u32(a2 + 0x14, scene);
        e.mem.set_u32(scene + 0x18, holder);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 0x10, ALLOCATOR_FREE);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees = logging(e, ALLOCATOR_FREE, 0);
        let r = Rig{this,
            owner,
            a1,
            a2,
            _array: array,
            _items: item_ptrs,
            _frees: frees,
        };
        let _list = e.mem.u32(r.owner + 0x5c);
args![r.this, r.a1, r.a2].to_vec()
}).run().assert_same();
    }
}
mod support_101_the_default_constructor_zeroes_the_parameters_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_default_constructor_zeroes_the_parameters_sdk;
    use engine_typed::havok::HAVOK;
    #[test]
    fn the_default_constructor_zeroes_the_parameters() {
        Diff::new(entry!(0x00de_4a80, support_101_the_default_constructor_zeroes_the_parameters_sdk::the_default_constructor_zeroes_the_parameters(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let me = e.mem.alloc(0xa0);
        for word in 0..0xa0 / 4 {
            e.mem.set_u32(me + 4 * word, 0xdead_0000 + word+case.word(0));
        }
args![me].to_vec()
}).run().assert_same();
    }
}
mod support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk;
    use engine_typed::havok::HAVOK;
    #[test]
    fn the_default_constructor_zeroes_the_parameters() {
        Diff::new(entry!(0x00de_5450, support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk::the_default_constructor_zeroes_the_parameters(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let me = e.mem.alloc(0x90);
        for word in 0..0x90 / 4 {
            e.mem.set_u32(me + 4 * word, 0xdead_0000 + word+case.word(0));
        }
args![me].to_vec()
}).run().assert_same();
    }
}
mod support_101_the_first_block_marks_each_axis_with_a_unit_entry_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_first_block_marks_each_axis_with_a_unit_entry_sdk;
    use engine_typed::havok::HAVOK;
    fn filled(e: &mut Engine, size: u32) -> u32 {
        let at = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_f32(at + 4 * word, SENTINEL);
        }
        at
    }

    const SENTINEL: f32 = 7.0;

    #[test]
    fn the_first_block_marks_each_axis_with_a_unit_entry() {
        Diff::new(entry!(0x00df_06a0, support_101_the_first_block_marks_each_axis_with_a_unit_entry_sdk::the_first_block_marks_each_axis_with_a_unit_entry(Ptr, u32, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let flags = e.mem.alloc(0x40);
        let a = filled(e, 0xc0);
        let b = filled(e, 0xc0);
        e.mem.set_u8(flags, 0x05+case.word(0) as u8);
args![flags, 1u32, a, b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_flag_entry_copy_picks_its_float_by_the_mode() {
        Diff::new(entry!(0x00df_0810, support_101_the_first_block_marks_each_axis_with_a_unit_entry_sdk::the_flag_entry_copy_picks_its_float_by_the_mode(u32, u32, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let flags = e.mem.alloc(0x80);
        let rows = e.mem.alloc(0x80);
        e.mem.set_u8(flags + 0x40, 0x10);
        e.mem.set_u32(flags + 0x40 + 0x28 + 4, 0x7f80_0001);
        e.mem.set_f32(flags + 0x40 + 0x28 + 8, 5.0 + case.word(0) as f32 * 0.25);
args![1u32, 2u32, flags, rows].to_vec()
}).run().assert_same();
    }
}
mod support_101_the_pulley_constructor_stores_the_defaults_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_pulley_constructor_stores_the_defaults_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn filter(e: &mut Engine, offset: u32, slot: u32, byte: u8) -> (u32, Seen) {
        let child = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(child + offset, vtable);
        e.mem.set_u32(vtable + slot, 0x0900_0000);
        let seen: Seen = Rc::default();
        let log = seen.clone();
        e.register_double(0x0900_0000, move |e, words| {
            log.borrow_mut().push(words.to_vec());
            e.mem.set_u8(words[1], byte);
            Ret {
                eax: words[1],
                ..Ret::default()
            }
        });
        (child, seen)
    }

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn the_five_word_query_allows_without_a_child() {
        Diff::new(entry!(0x00de_f020, support_101_the_pulley_constructor_stores_the_defaults_sdk::the_five_word_query_allows_without_a_child(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(8);
args![this, out, 1u32, 2u32, 3u32, 4u32, 5u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_seven_word_query_forwards_to_slot_zero_of_the_child() {
        Diff::new(entry!(0x00de_f070, support_101_the_pulley_constructor_stores_the_defaults_sdk::the_seven_word_query_forwards_to_slot_zero_of_the_child(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(8);
        let (child, _seen) = filter(e, 0xc, 0, 0);
        e.mem.set_u32(this + 0x30, child);
args![this, out, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_four_word_query_forwards_to_the_sub_object_at_0x10() {
        Diff::new(entry!(0x00de_f0d0, support_101_the_pulley_constructor_stores_the_defaults_sdk::the_four_word_query_forwards_to_the_sub_object_at_0x10(Ptr, Ptr, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(8);
        let (child, _seen) = filter(e, 0x10, 0, 0);
        e.mem.set_u32(this + 0x2c, child);
args![this, out, 1u32, 2u32, 3u32, 4u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_101_the_destructor_removes_the_listener_from_every_world_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_destructor_removes_the_listener_from_every_world_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_DESTRUCT: u32 = 0x00dd_cc60;

    const WORLD_REMOVE_LISTENER: u32 = 0x00c9_18e0;

    fn context(e: &mut Engine, worlds: &[u32]) -> u32 {
        let context = e.mem.alloc(0x80);
        let array = e.mem.alloc(16);
        for (i, w) in worlds.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *w);
        }
        e.mem.set_u32(context + 0x6c, array);
        e.mem.set_u32(context + 0x70, worlds.len() as u32);
        context
    }

    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::default();
        for &address in addresses {
            let log = log.clone();
            e.register_double(address, move |_, words| {
                log.borrow_mut().push((address, words.to_vec()));
                Ret::default()
            });
        }
        log
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn the_destructor_removes_the_listener_from_every_world() {
        Diff::new(entry!(0x00de_2a40, support_101_the_destructor_removes_the_listener_from_every_world_service::the_destructor_removes_the_listener_from_every_world(Ptr))).goes_by_address(&[0x00de_2980,0x00dd_cc60]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let _log = log_calls(e, &[WORLD_REMOVE_LISTENER, BASE_DESTRUCT]);
        let viewer = e.mem.alloc(0x40);
        let ctx = context(e, &[0x111, 0x222+case.word(0)]);
        e.mem.set_u32(viewer + 0x24, ctx);
args![viewer].to_vec()
}).run().assert_same();
    }
}
mod support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_BASE: u32 = 0x010c_4990;

    const BOX_W: u32 = 0x0101_1d78;

    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;

    const MARGIN: u32 = 0x0101_41cc;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RECORD_TEMPLATE: u32 = 0x0126_8370;

    const WELDING_MULTI_SHAPE: u32 = 0x00dd_dcd0;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const ROUTER_CELL: u32 = 0x0126_8100;

    fn bits(value: f32) -> u32 {
        value.to_bits()
    }

    fn router(e: &mut Engine, log: &Log) -> u32 {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(8);
        let allocator_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, allocator_vtable);
        e.mem.set_u32(allocator_vtable + 0x10, FREE_SLOT);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| Ret {
            eax: e.mem.u32(ROUTER_CELL),
            ..Ret::default()
        });
        logging_double(e, FREE_SLOT, log, 8, 0);
        allocator
    }

    const FREE_SLOT: u32 = 0x0900_0910;

    fn logging_double(e: &mut Engine, address: u32, log: &Log, tag: u32, eax: u32) {
        let log = log.clone();
        e.register_double(address, move |_, words| {
            let mut row = vec![tag];
            row.extend_from_slice(words);
            log.borrow_mut().push(row);
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn welding_with_a_record_builds_the_array_and_gives_the_cursor_back() {
        Diff::new(entry!(0x00dd_e760, support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back_service::welding_with_a_record_builds_the_array_and_gives_the_cursor_back(u32, u32, u32, u32))).goes_by_address(&[0x00c8_5750,0x00dd_ea00]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let log: Log = Rc::default();
        let log: &Log = &log;

        e.map(0x0101_0000, 0x1_0000);
        e.map(0x010c_4000, 0x1000);
        e.map(0x011b_2000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        e.mem.set_u32(MARGIN, bits(0.5));
        e.mem.set_u32(BOX_BASE, 0x8000_0000);
        e.mem.set_u32(BOX_W, bits(0.0));
        e.mem.set_u32(DEGENERATE_TOLERANCE, bits(0.25 + case.word(0) as f32 * 0.25));

        let allocator = router(e, log);
        let router_object = e.mem.u32(ROUTER_CELL);
        let block = e.mem.alloc(0x100);
        e.mem.set_u32(router_object, block);
        for word in 0..16u32 {
            e.mem.set_u32(RECORD_TEMPLATE + 4 * word, 0x100 + word);
        }
        let ( _block, _) = (block, allocator);
        let router_object = e.mem.u32(ROUTER_CELL);
        {
            let log = log.clone();
            e.register_double(WELDING_MULTI_SHAPE, move |e, words| {
                let array = words[3];
                let data = e.mem.u32(array);
                let mut row = vec![
                    e.mem.u32(router_object),
                    words[0],
                    words[1],
                    words[2],
                    words[4],
                    data,
                    e.mem.u32(array + 4),
                    e.mem.u32(array + 8),
                ];
                row.extend((0..17).map(|w| e.mem.u32(data + 4 * w)));
                log.borrow_mut().push(row);
                Ret::default()
            });
        }
args![11u32, 22u32, 33u32, 44u32].to_vec()
}).run().assert_same();
    }
}
mod support_101_walks_the_entries_and_accumulates_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_walks_the_entries_and_accumulates_traversal;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn job_with_entries(e: &mut Engine, budgets: &[u32], words: [u32; 3]) -> (u32, u32, CalleeLog) {
        let job = e.mem.alloc(0x40);
        let entries = e.mem.alloc(0x30 * budgets.len().max(1) as u32);
        e.mem.set_u32(job + 0x2c, entries);
        e.mem.set_u32(job + 0x30, budgets.len() as u32);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(job + 0x20 + 4 * i as u32, *word);
        }
        for (i, budget) in budgets.iter().enumerate() {
            let entry = entries + 0x30 * i as u32;
            e.mem.set_u32(entry + 0x20, *budget);
            e.mem.set_u32(entry + 0x24, 0x500 + i as u32);
            e.mem.set_u32(entry + 0x28, 0xdead);
        }
        let log: CalleeLog = Rc::new(RefCell::new(Vec::new()));
        for (address, used) in [(0x00d1_d540u32, 3u32), (0x00d1_d4d0, 4), (0x00d1_b930, 5)] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut()
                    .push((address, vec![a[0], a[1], a[3], e.mem.u32(a[2])]));
                Ret {
                    eax: used,
                    ..Ret::default()
                }
            });
        }
        (job, entries, log)
    }

    type CalleeLog = crate::Observations<(u32, Vec<u32>)>;

    fn pointer_job(
        e: &mut Engine,
        budgets: &[u32],
        pointers: &[u32],
    ) -> (u32, u32, Rc<RefCell<Vec<Vec<u32>>>>) {
        let job = e.mem.alloc(0x40 + 4 * pointers.len() as u32);
        let entries = e.mem.alloc(0x30 * budgets.len().max(1) as u32);
        e.mem.set_u32(job + 0x24, entries);
        e.mem.set_u32(job + 0x28, budgets.len() as u32);
        e.mem.set_u32(job + 0x2c, pointers.len() as u32);
        for (i, pointer) in pointers.iter().enumerate() {
            e.mem.set_u32(job + 0x30 + 4 * i as u32, *pointer);
        }
        for (i, budget) in budgets.iter().enumerate() {
            let entry = entries + 0x30 * i as u32;
            e.mem.set_u32(entry + 0x20, *budget);
            e.mem.set_u32(entry + 0x24, 0x500 + i as u32);
            e.mem.set_u32(entry + 0x28, 0xdead);
        }
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(0x00d1_b930, move |e, a| {
            sink.borrow_mut()
                .push(vec![a[0], a[1], a[3], e.mem.u32(a[2])]);
            Ret {
                eax: 5,
                ..Ret::default()
            }
        });
        e.register_double(0x00d0_4e80, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        (job, entries, log)
    }

    #[test]
    fn walks_the_entries_and_accumulates() {
        Diff::new(
            entry!(0x00df_6850, support_101_walks_the_entries_and_accumulates_traversal::walks_the_entries_and_accumulates(u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let records = 0u32;

                e.map(0x0126_8000, 0x1000);
                e.set_global(PROFILE_SLOT, 3u32);
                let stream = e.mem.alloc(0x20);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 0xc, area + 12 * records);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _area) = (stream, area);
                let (job, _entries, _log) = job_with_entries(e, &[100, 50], [0x11, 0x22, 0x33]);
                e.register_double(0x00d0_4e80, |_, a| Ret {
                    eax: a[1] + a[2] + a[3],
                    ..Ret::default()
                });
                args![0x4000u32+4*case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00d1_d540,0x00d1_d4d0,0x00d1_b930,0x00d0_4e80]).run()
            .assert_same();
    }

    #[test]
    fn calls_the_helper_for_each_pointer_of_each_entry() {
        Diff::new(
            entry!(0x00df_6950, support_101_walks_the_entries_and_accumulates_traversal::calls_the_helper_for_each_pointer_of_each_entry(u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let records = 0u32;

                e.map(0x0126_8000, 0x1000);
                e.set_global(PROFILE_SLOT, 3u32);
                let stream = e.mem.alloc(0x20);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 0xc, area + 12 * records);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _area) = (stream, area);
                let (job, _entries, _log) = pointer_job(e, &[100, 7], &[0x11, 0, 0x33]);
                args![0x4000u32+4*case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00d1_b930,0x00d0_4e80]).run()
            .assert_same();
    }
}
mod support_101_a_vector_is_stored_at_the_indexed_slot_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_a_vector_is_stored_at_the_indexed_slot_vector;
    use engine_typed::havok::HAVOK;
    fn put(e: &mut Engine, at: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
    }

    #[test]
    fn a_vector_is_stored_at_the_indexed_slot() {
        Diff::new(entry!(0x00df_30f0, support_101_a_vector_is_stored_at_the_indexed_slot_vector::a_vector_is_stored_at_the_indexed_slot(Ptr, u32, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let vector = e.mem.alloc(0x10);
                let base = e.mem.alloc(0x100);
                put(e, vector, [1.0, 2.0, 3.0, 4.0 + case.word(0) as f32 * 0.25]);
                args![vector, 3u32, base].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_101_the_callback_draws_every_island_between_two_records_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_callback_draws_every_island_between_two_records_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DRAW_ALL_CONTACT_POINTS: u32 = 0x00de_2da0;

    fn profile(e: &mut Engine, records: u32) -> (u32, u32) {
        e.map(0x0126_8000, 0x1000);
        let stream = e.mem.alloc(0x20);
        let first = e.mem.alloc(12 * records.max(1));
        e.mem.set_u32(stream + 4, first);
        e.mem.set_u32(stream + 0xc, first + 12 * records);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, words| {
            assert_eq!(words[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        (stream, first)
    }

    fn viewer(e: &mut Engine, islands: &[u32]) -> (u32, Calls) {
        let calls: Calls = Rc::default();
        let viewer = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(viewer, vtable);
        e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(4 * islands.len().max(1) as u32);
        for (i, island) in islands.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *island);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, islands.len() as u32);
        for (address, eax) in [(0x0900_000c, array), (DRAW_ALL_CONTACT_POINTS, 0)] {
            let calls = calls.clone();
            e.register_double(address, move |_, words| {
                calls.borrow_mut().push((address, words.to_vec()));
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
        }
        (viewer, calls)
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn the_callback_draws_every_island_between_two_records() {
        Diff::new(entry!(0x00de_2fa0, support_101_the_callback_draws_every_island_between_two_records_vector::the_callback_draws_every_island_between_two_records(Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (_stream, _first) = profile(e, 0);
                let (viewer, _calls) = viewer(e, &[0x111, 0x222]);
                args![viewer + 0x28, 0x77u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_101_the_setter_copies_the_vectors_and_the_parameters_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_setter_copies_the_vectors_and_the_parameters_vector;
    use engine_typed::havok::HAVOK;
    fn vectors(e: &mut Engine) -> (u32, u32, u32) {
        let make = |e: &mut Engine, base: u32| {
            let at = e.mem.alloc(0x10);
            for word in 0..4 {
                e.mem.set_u32(at + 4 * word, base + word);
            }
            at
        };
        (make(e, 0x10), make(e, 0x20), make(e, 0x30))
    }

    #[test]
    fn the_parameter_constructor_builds_the_block_and_copies_the_vectors() {
        Diff::new(entry!(0x00de_49b0, support_101_the_setter_copies_the_vectors_and_the_parameters_vector::the_parameter_constructor_builds_the_block_and_copies_the_vectors(Ptr, Ptr, Ptr, Ptr, f32, f32, f32, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let me = e.mem.alloc(0xa0);
                for word in 0..0xa0 / 4 {
                    e.mem.set_u32(me + 4 * word, 0xdead_0000 + word);
                }
                let (centre, axis, direction) = vectors(e);
                args![me, centre, axis, direction, 0.5f32, 1.5f32, 2.5f32 + case.word(0) as f32 * 0.25, 9u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_101_the_setter_copies_the_vectors_and_the_parameters_group_49_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_setter_copies_the_vectors_and_the_parameters_group_49_vector;
    use engine_typed::havok::HAVOK;
    fn vectors(e: &mut Engine) -> (u32, u32) {
        let make = |e: &mut Engine, base: u32| {
            let at = e.mem.alloc(0x10);
            for word in 0..4 {
                e.mem.set_u32(at + 4 * word, base + word);
            }
            at
        };
        (make(e, 0x10), make(e, 0x20))
    }

    #[test]
    fn the_parameter_constructor_builds_the_block_and_copies_the_vectors() {
        Diff::new(entry!(0x00de_53b0, support_101_the_setter_copies_the_vectors_and_the_parameters_group_49_vector::the_parameter_constructor_builds_the_block_and_copies_the_vectors(Ptr, f32, f32, u32, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let me = e.mem.alloc(0x90);
                for word in 0..0x90 / 4 {
                    e.mem.set_u32(me + 4 * word, 0xdead_0000 + word);
                }
                let (direction, point) = vectors(e);
                args![me, 0.5f32, 1.5f32 + case.word(0) as f32 * 0.25, 9u32, direction, point].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::display_construction_helpers::support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte_vector;
    use engine_typed::havok::HAVOK;
    fn filled(e: &mut Engine, size: u32) -> u32 {
        let at = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_f32(at + 4 * word, SENTINEL);
        }
        at
    }

    const SENTINEL: f32 = 7.0;

    #[test]
    fn the_vector_clearer_takes_the_axes_of_the_flag_byte() {
        Diff::new(entry!(0x00df_07c0, support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte_vector::the_vector_clearer_takes_the_axes_of_the_flag_byte(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let flags = e.mem.alloc(0x40);
                let block = filled(e, 0xc0 + 0x30);
                e.mem.set_u8(flags, 0x04+case.word(0) as u8);
                args![flags, block].to_vec()
            })
            .run()
            .assert_same();
    }
}
