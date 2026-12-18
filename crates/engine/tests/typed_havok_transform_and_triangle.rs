//! Differential fixtures for Havok transform and triangles.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkptransformagent_agent {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformagent_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const LARGE_FLOAT: u32 = 0x0104_da48;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;

    const CHILD: u32 = 0x0900_0000;

    const CHILD_TYPE: u32 = 3;

    const OTHER_TYPE: u32 = 7;

    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,
        this: u32,
        transform_shape: u32,
        motion: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
        dispatcher: u32,
    }

    const THIS: u32 = 0x0910_0000;

    pub(crate) fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }

    pub(crate) fn input(e: &mut Engine) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x1000);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(input, dispatcher);
        (input, dispatcher)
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

    pub(crate) fn shape(e: &mut Engine, shape_type: u32, bv: u32, child: u32) -> u32 {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, shape_type);
        e.mem.set_u32(shape + 0x10, bv);
        e.mem.set_u32(shape + 0x18, child);
        shape
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn lay_out_motion(r: &mut Rig) {
        let columns = [
            [1.0f32, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0],
            [0.5, 1.5, 2.5, 3.5],
        ];
        for (index, column) in columns.iter().enumerate() {
            for (lane, value) in column.iter().enumerate() {
                r.e.mem.set_f32(
                    r.transform_shape + 0x30 + 0x10 * index as u32 + 4 * lane as u32,
                    *value,
                );
            }
        }
        for (lane, value) in [10.0f32, 20.0, 30.0, 40.0].into_iter().enumerate() {
            r.e.mem.set_f32(r.motion + 0x80 + 4 * lane as u32, value);
        }
        for offset in (0x40..0x60).chain(0x90..0xa0) {
            r.e.mem.set_u8(r.motion + offset, offset as u8);
        }
        r.e.mem.set_u32(r.motion + 0xa0, 0x7f80_0001);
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

    fn snapshot(e: &mut Engine, log: &Log, address: u32, index: usize, eax: u32) -> Bytes {
        let seen: Bytes = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            copies.borrow_mut().push(e.mem.bytes(a[index], 0xc0));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }

    type Bytes = Rc<RefCell<Vec<Vec<u8>>>>;

    const STATIC_FUNCTION: u32 = 0x0940_0000;

    fn offer(r: &mut Rig, row: u32, index: u8, slot: u32, function: u32) {
        set_matrix(r.e, r.dispatcher, row, (CHILD_TYPE, OTHER_TYPE), index);
        set_entry(r.e, r.dispatcher, index, slot, function);
    }

    pub(crate) fn set_entry(e: &mut Engine, dispatcher: u32, index: u8, slot: u32, function: u32) {
        e.mem.set_u32(
            dispatcher + 0x9a0 + u32::from(index) * 0x14 + slot,
            function,
        );
    }

    pub(crate) fn set_matrix(
        e: &mut Engine,
        dispatcher: u32,
        offset: u32,
        types: (u32, u32),
        index: u8,
    ) {
        e.mem
            .set_u8(dispatcher + offset + (types.0 << 5) + types.1, index);
    }

    fn capture(e: &mut Engine, log: &Log, address: u32, index: usize, n: u32, eax: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let words = (0..n).map(|word| e.mem.u32(a[index] + 4 * word)).collect();
            copies.borrow_mut().push(words);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkp_transform_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_2b50,
            hkptransformagent_agent::hkp_transform_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_2240, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let mut r = Rig {
                e,
                log,
                this,
                transform_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let (_stream, _records) = monitor(r.e, 0x100);
            lay_out_motion(&mut r);

            let _seen = snapshot(r.e, &r.log, CHILD + 0x18, 1, 0);
            args![
                r.this,
                r.body_a,
                r.body_b,
                r.input,
                0x6161u32 + case.word(0)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_linear_cast_passes_both_collectors() {
        Diff::new(entry!(
            0x00d4_2d60,
            hkptransformagent_agent::static_linear_cast_passes_both_collectors(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let mut r = Rig {
                e,
                log,
                this,
                transform_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            offer(&mut r, 0x1a0, 5, 0xc, STATIC_FUNCTION + 0xc);
            log_double(r.e, &r.log, STATIC_FUNCTION + 0xc, 0);
            args![r.body_a, r.body_b, r.input, 0xc1u32 + case.word(0), 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_update_shape_collection_filter() {
        Diff::new(entry!(
            0x00d4_2fc0,
            hkptransformagent_agent::hkp_transform_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                e,
                log,
                this,
                transform_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let _seen = capture(r.e, &r.log, CHILD + 0x20, 1, 4, 0);
            args![r.this, r.body_a, r.body_b, 3u32, 4u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptransformcollapseutil_agent {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformcollapseutil_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;

    const AXIS_TOLERANCE: u32 = 0x0103_2980;

    const BOX_RADIUS: u32 = 0x011b_153c;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const EPSILON: u32 = 0x0101_7d00;

    const IDENTITY_TRANSFORM: u32 = 0x0126_8370;

    const KIND_LIST: u32 = 9;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NOT_OWNED: u32 = 0x8000_0000;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const TRANSLATION_MASK: u32 = 0x010c_4c10;

    const ALLOCATE: u32 = 0x0900_0004;

    const FREE: u32 = 0x0900_0010;

    const IDENTITY_COLUMNS: Columns = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];

    fn list_shape(e: &mut Engine, log: &Log, children: &[u32]) -> u32 {
        let count = children.len() as u32;
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, COUNT);
        logged(e, log, COUNT, move |_, _| Ret {
            eax: count,
            ..Ret::default()
        });
        let list = object(e, KIND_LIST);
        e.mem.set_u32(list + 0x10, vtable);
        let block = e.mem.alloc(0x10 * children.len().max(1) as u32);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(block + 0x10 * index as u32, *child);
        }
        e.mem.set_u32(list + 0x18, block);
        list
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

    fn logged(
        e: &mut Engine,
        log: &Log,
        address: u32,
        answer: impl Fn(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            record(&log, address, a);
            answer(e, a)
        });
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    const COUNT: u32 = 0x0900_0020;

    type Columns = [[f32; 4]; 4];

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn object(e: &mut Engine, kind: u32) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object + 0xc, kind);
        object
    }

    fn record(log: &Log, address: u32, words: &[u32]) {
        log.borrow_mut().push((address, words.to_vec()));
    }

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

    pub(crate) type Vec4 = [f32; 4];

    const KIND_CONVEX_TRANSLATE: u32 = 0xb;

    fn make_policy(e: &mut Engine, mode: u32, limit: u32, flag: u8) -> u32 {
        let policy = e.mem.alloc(0x10);
        e.mem.set_u32(policy, mode);
        e.mem.set_u32(policy + 4, limit);
        e.mem.set_u8(policy + 8, flag);
        policy
    }

    fn shared_array(e: &mut Engine, entries: &[(u32, u32, u32)]) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(12 * entries.len().max(1) as u32);
        for (index, (shape, replacement, uses)) in entries.iter().enumerate() {
            let entry = data + 12 * index as u32;
            e.mem.set_u32(entry, *shape);
            e.mem.set_u32(entry + 4, *replacement);
            e.mem.set_u32(entry + 8, *uses);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, entries.len() as u32);
        e.mem.set_u32(array + 8, entries.len() as u32);
        array
    }

    const SHARED_SHAPES_ADD_SHAPE: u32 = 0x00d7_38f0;

    const SHARED_SHAPES_CLEAR: u32 = 0x00d7_4aa0;

    const SHARED_SHAPES_FINISH: u32 = 0x00d7_4a20;

    const COLLAPSE_SHAPES_RECURSIVELY: u32 = 0x00d7_4480;

    const COUNTERS_RESET: u32 = 0x00d7_3400;

    const SHARED_SHAPES_BUILD: u32 = 0x00d7_4b20;

    fn word_array(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, words.len() as u32);
        array
    }

    #[test]
    fn collect_child_shapes() {
        Diff::new(entry!(
            0x00d7_37d0,
            hkptransformcollapseutil_agent::collect_child_shapes(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            logged(e, &log, ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            log_double(e, &log, FREE, 0x77);
            logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
                let size = e.mem.u32(array + 4);
                let old = e.mem.u32(array);
                let data = e.mem.alloc(capacity * element);
                if size > 0 {
                    let bytes = e.mem.bytes(old, size * element);
                    e.mem.write(data, &bytes);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            log_double(e, &log, ADD_REFERENCE, 0);
            log_double(e, &log, REMOVE_REFERENCE, 0);
            e.mem.set_f32(EPSILON, 0.001);
            e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
            e.mem.set_f32(BOX_RADIUS, 0.05);
            store_bits(
                e,
                TRANSLATION_MASK,
                [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
            );
            for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
                store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
            }

            let list = list_shape(e, &log, &[0xc1, 0xc2, 0xc3 + case.word(0)]);
            let array = e.mem.alloc(0xc);
            e.mem.set_u32(array + 8, NOT_OWNED);
            args![array, list].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn shared_shapes_add_shape() {
        Diff::new(entry!(0x00d7_38f0, hkptransformcollapseutil_agent::shared_shapes_add_shape(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d7_37d0,0x00d7_38f0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let shared = e.mem.alloc(0xc);
        e.mem.set_u32(shared + 8, NOT_OWNED);
        let child = object(e, 5+case.word(0));
        let shape = object(e, KIND_CONVEX_TRANSLATE);
        e.mem.set_u32(shape + 0x18, child);
args![shared, shape].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collapse_transform_shape() {
        Diff::new(entry!(0x00d7_39f0, hkptransformcollapseutil_agent::collapse_transform_shape(Ptr, Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let shape = object(e, 5);
        let (policy, shared, counters) = (
            make_policy(e, 0, case.word(0), 0),
            shared_array(e, &[]),
            e.mem.alloc(0x10),
        );
args![shape, policy, shared, counters].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collapse_shapes_recursively() {
        Diff::new(entry!(0x00d7_4480, hkptransformcollapseutil_agent::collapse_shapes_recursively(Ptr, Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let shape = object(e, 5);
        let shared = shared_array(e, &[(0x31, 0x32, 1), (shape, 0x99+case.word(0), 1)]);
        let (policy, counters) = (make_policy(e, 0, 0, 0), e.mem.alloc(0x10));
args![shape, policy, shared, counters].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collapse_holders() {
        Diff::new(entry!(0x00d7_4850, hkptransformcollapseutil_agent::collapse_holders(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00d7_3400,0x00d7_4b20,0x00d7_4480,0x00d7_4aa0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        log_double(e, &log, COUNTERS_RESET, 0);
        log_double(e, &log, SHARED_SHAPES_BUILD, 0);
        log_double(e, &log, SHARED_SHAPES_CLEAR, 0);
        logged(e, &log, COLLAPSE_SHAPES_RECURSIVELY, |_, a| Ret {
            eax: a[0] + 1,
            ..Ret::default()
        });
        let first = e.mem.alloc(0x20);
        e.mem.set_u32(first + 0x10, 0x1000);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(second + 0x10, 0x2000+case.word(0));
        let holders = word_array(e, &[first, second]);
        let (policy, counters) = (make_policy(e, 0, 0, 0), e.mem.alloc(0x10));
args![holders, policy, counters].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shared_shapes_get_use_count() {
        Diff::new(entry!(0x00d7_4980, hkptransformcollapseutil_agent::shared_shapes_get_use_count(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }
        let _log = log;
        let shared = shared_array(e, &[(0x100, 0x200, 3), (0x300, 0, 5)]);
args![shared, 0x100u32+0x100*case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shared_shapes_set_replacement() {
        Diff::new(entry!(0x00d7_49c0, hkptransformcollapseutil_agent::shared_shapes_set_replacement(Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let shared = shared_array(e, &[(0x100, 0x555, 1), (0x300, 0, 1)]);
args![shared,0x100u32,0x777u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shared_shapes_clear() {
        Diff::new(entry!(
            0x00d7_4aa0,
            hkptransformcollapseutil_agent::shared_shapes_clear(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            logged(e, &log, ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            log_double(e, &log, FREE, 0x77);
            logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
                let size = e.mem.u32(array + 4);
                let old = e.mem.u32(array);
                let data = e.mem.alloc(capacity * element);
                if size > 0 {
                    let bytes = e.mem.bytes(old, size * element);
                    e.mem.write(data, &bytes);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            log_double(e, &log, ADD_REFERENCE, 0);
            log_double(e, &log, REMOVE_REFERENCE, 0);
            e.mem.set_f32(EPSILON, 0.001);
            e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
            e.mem.set_f32(BOX_RADIUS, 0.05);
            store_bits(
                e,
                TRANSLATION_MASK,
                [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
            );
            for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
                store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
            }

            let shared = shared_array(e, &[(0x100, 0x200, 1), (0x300, 0, 2)]);
            let _data = e.mem.u32(shared);
            e.mem.set_u32(shared + 8, 4 - case.word(0));
            args![shared].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn shared_shapes_build() {
        Diff::new(entry!(0x00d7_4b20, hkptransformcollapseutil_agent::shared_shapes_build(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00d7_38f0,0x00d7_4a20]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        log_double(e, &log, SHARED_SHAPES_ADD_SHAPE, 0);
        log_double(e, &log, SHARED_SHAPES_FINISH, 0);
        let first = e.mem.alloc(0x20);
        e.mem.set_u32(first + 0x10, 0xa1);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(second + 0x10, 0xa2);
        let holders = word_array(e, &[first, second]);
        let this = e.mem.alloc(0xc);
        for offset in [0, 4, 8] {
            e.mem.set_u32(this + offset, 9+case.word(0));
        }
args![this, holders].to_vec()
}).run().assert_same();
    }
}
mod hkptyremarksinfo_agent {
    use engine_typed::havok::transform_and_triangle::HkpTyremarksInfo;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptyremarksinfo_agent;
    const POINT_CONSTRUCTOR: u32 = 0x00e3_9e50;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    struct Rig {
        info: u32,
        vehicle: u32,
    }

    fn wheel(e: &mut Engine, count: i32, current: i32, capacity: u32) -> (u32, u32) {
        let wheel = e.mem.alloc(0x20);
        let data = e.mem.alloc(0x20 * count.max(1) as u32);
        for point in 0..count.max(0) as u32 {
            for lane in 0..8 {
                e.mem.set_f32(data + 0x20 * point + 4 * lane, point as f32);
            }
        }
        e.mem.set_i32(wheel + 8, current);
        e.mem.set_i32(wheel + 0xc, count);
        e.mem.set_u32(wheel + 0x10, data);
        e.mem.set_u32(wheel + 0x14, count as u32);
        e.mem.set_u32(wheel + 0x18, capacity);
        (wheel, data)
    }

    #[test]
    fn update_tyremarks_info() {
        Diff::new(entry!(
            0x00e3_9fd0,
            hkptyremarksinfo_agent::update_tyremarks_info(Ptr<HkpTyremarksInfo>, f32, Ptr)
        ))
        .goes_by_address(&[0x00c7_f700, 0x00e3_9e50, 0x00e3_9f50])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let energies: &[f32] = &[7.0];

            e.map(0x0100_0000, 0x0030_0000);

            let body = e.mem.alloc(0x200);
            for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(body + 0x1b0 + 4 * lane as u32, value);
            }
            let data = e.mem.alloc(0x100);
            e.mem.set_u8(data + 0x20, energies.len() as u8);
            let table = e.mem.alloc(0x28 * energies.len().max(1) as u32);
            for i in 0..energies.len() as u32 {
                e.mem.set_f32(table + 0x28 * i + 8, 0.25);
            }
            e.mem.set_u32(data + 0x8c, table);
            let states = e.mem.alloc(0xe0 * energies.len().max(1) as u32);
            for (i, energy) in energies.iter().enumerate() {
                let state = states + 0xe0 * i as u32;
                e.mem.set_f32(state + 0xc8, *energy);
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(state + 4 * lane as u32, value);
                    e.mem.set_f32(state + 0x10 + 4 * lane as u32, 8.0 * value);
                }
            }
            let vehicle = e.mem.alloc(0x60);
            e.mem.set_u32(vehicle + 0x18, body);
            e.mem.set_u32(vehicle + 0x1c, data);
            e.mem.set_u32(vehicle + 0x48, states);
            let info = e.mem.alloc(0x18);
            e.mem.set_f32(info + 8, 3.0);
            e.mem.set_f32(info + 0xc, 5.0);
            let list = e.mem.alloc(4 * energies.len().max(1) as u32);
            let mut datas = Vec::new();
            let mut wheels = Vec::new();
            for i in 0..energies.len() as u32 {
                let (w, d) = wheel(e, 2, 0, 2);

                e.mem.write(d, &[0; 0x40]);
                e.mem.set_u32(list + 4 * i, w);
                datas.push(d);
                wheels.push(w);
            }
            e.mem.set_u32(info + 0x10, list);
            e.mem.set_i32(info + 0x14, energies.len() as i32);
            e.register_double(SET_ROTATED_DIR, |e, a| {
                for (lane, value) in [10.0f32, 20.0, 30.0, 40.0].into_iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register_double(POINT_CONSTRUCTOR, |e, a| {
                e.mem.write(a[0], &[0; 0x20]);
                Ret::default()
            });
            let rig = Rig { info, vehicle };
            args![rig.info, 2.0f32 + case.word(0) as f32, rig.vehicle].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptransformshape_callback {
    use engine_typed::havok::transform_and_triangle::HkpTransformShape;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformshape_callback;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CHILD_DOUBLE: u32 = 0x0900_0200;

    fn log_calls(e: &mut Engine, address: u32, eax: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax,
                ..Ret::default()
            }
        });
        log
    }

    #[test]
    fn calc_size_for_spu() {
        Diff::new(entry!(
            0x00cf_5900,
            hkptransformshape_callback::calc_size_for_spu(Ptr<HkpTransformShape>, u32, i32) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let size: i32 = 0x20;
            let inline: bool = false;
            let limit: i32 = 0x200;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x18, CHILD_DOUBLE);
            let shape = e.mem.alloc(0x100);
            let child = if inline { shape + 0x70 } else { shape + 0xb0 };
            e.mem.set_u32(child, vtable);
            e.mem.set_u32(shape + 0x14, child);
            e.mem.set_u32(shape + 0x18, 0x5a5a);
            let _asked = log_calls(e, CHILD_DOUBLE, size as u32);
            args![shape, 0x99u32 + case.word(0), limit].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptriangleshape_contact {
    use engine_typed::havok::transform_and_triangle::HkpTriangleShape;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptriangleshape_contact;
    use engine_typed::havok::HAVOK;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const ALL_ONES: u32 = 0x010c_e1c0;

    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;

    const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;

    const EXTRUSION: u32 = 0x50;

    const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;

    const ONES_CAST_RAY: u32 = 0x010e_c7f0;

    const ONE_THIRD: u32 = 0x0106_c2e0;

    const VERTEX_A: u32 = 0x20;

    const VERTEX_B: u32 = 0x30;

    const VERTEX_C: u32 = 0x40;

    const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;

    fn triangle(e: &mut Engine, extruded: bool) -> Ptr<HkpTriangleShape> {
        let this = e.new_object::<HkpTriangleShape>();
        e.set(this, HkpTriangleShape::m_radius, 0.1);
        e.set(this, HkpTriangleShape::m_isExtruded, extruded as u8);
        let base = this.addr();
        store_vec(e, base + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_C, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + EXTRUSION, [0.0, 0.0, -1.0, 0.0]);
        this
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    #[test]
    fn hkp_triangle_shape_get_collision_spheres_impl() {
        Diff::new(entry!(
            0x00d2_0110,
            hkptriangleshape_contact::hkp_triangle_shape_get_collision_spheres_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, case.word(0) != 0);
            let out = e.mem.alloc(0x60);

            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptransformagent_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformagent_dispatch;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_motion_state_copy_constructor() {
        Diff::new(entry!(0x00d4_31b0, hkptransformagent_dispatch::hkp_motion_state_copy_constructor(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let source = e.mem.alloc(0xb0);
                for offset in 0..0xaf {
                    e.mem.set_u8(
                        source + offset,
                        (offset as u8).wrapping_mul(3).wrapping_add(1),
                    );
                }

                e.mem.set_u32(source + 0xa4, 0x7f80_0001);
                let this = e.mem.alloc(0xb0);
                e.mem.set_u8(this + 0xaf, 0x5a+case.word(0) as u8);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkptransformshape_dispatch {
    use engine_typed::havok::transform_and_triangle::HkpTransformShape;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformshape_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUATERNION_SET: u32 = 0x00cb_26e0;

    fn log_calls(e: &mut Engine, address: u32, eax: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax,
                ..Ret::default()
            }
        });
        log
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn set_transform_copies_the_matrix_and_sets_the_quaternion() {
        Diff::new(entry!(
            0x00cf_5950,
            hkptransformshape_dispatch::set_transform_copies_the_matrix_and_sets_the_quaternion(
                Ptr<HkpTransformShape>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00cb_26e0])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let _quaternion = log_calls(e, QUATERNION_SET, 0);
            let source = e.mem.alloc(0x40);
            for offset in 0..0x40 {
                e.mem
                    .set_u8(source + offset, offset as u8 + 1 + case.word(0) as u8);
            }
            let shape = e.mem.alloc(0x70);
            args![shape, source].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptypedbroadphasedispatcher_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptypedbroadphasedispatcher_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn list(e: &mut Engine, pairs: &[(u32, u32)], capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(8 * capacity.max(pairs.len() as u32).max(1));
        for (i, (a, b)) in pairs.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *a);
            e.mem.set_u32(data + 8 * i as u32 + 4, *b);
        }
        e.mem.set_u32(array, data);
        e.mem.set_i32(array + 4, pairs.len() as i32);
        e.mem.set_u32(array + 8, capacity | 0x8000_0000);
        array
    }

    fn rig(e: &mut Engine) -> (CallLog, CallLog, u32) {
        let mut slots = vec![0u32; 8];
        slots[0xc / 4] = ALLOCATE_SLOT;
        slots[0x10 / 4] = FREE_SLOT;
        e.put_vtable(ALLOCATOR_VTABLE, &slots);
        let stack_allocator = e.mem.alloc(8);
        e.mem.set_u32(stack_allocator, ALLOCATOR_VTABLE);
        let heap_allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, stack_allocator);
        e.mem.set_u32(router + 0x10, heap_allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let reserves: CallLog = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&reserves);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let frees: CallLog = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(FREE_SLOT, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });

        e.register_double(ALLOCATE_SLOT, |e, a| {
            let entries = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(16 * entries),
                ..Ret::default()
            }
        });
        (reserves, frees, stack_allocator)
    }

    const ALLOCATE_SLOT: u32 = 0x0a10_0001;

    const ALLOCATOR_VTABLE: u32 = 0x0a00_0000;

    const FREE_SLOT: u32 = 0x0a10_0002;

    #[test]
    fn hkp_typed_broad_phase_dispatcher_remove_duplicates() {
        Diff::new(entry!(0x00cf_7130, hkptypedbroadphasedispatcher_dispatch::hkp_typed_broad_phase_dispatcher_remove_duplicates(Ptr, Ptr)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (_reserves, _, _) = rig(e);
                let first = list(e, &[(1, 2), (3, 4), (5, 6)], 8);
                let second = list(e, &[(4, 3), (7, 8), (1, 9+case.word(0)), (2, 1)], 8);
                args![first, second].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkptransformagent_forward {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformagent_forward;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LARGE_FLOAT: u32 = 0x0104_da48;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;

    const CHILD: u32 = 0x0900_0000;

    const CHILD_TYPE: u32 = 3;

    const OTHER_TYPE: u32 = 7;

    struct Rig {
        log: Log,
        this: u32,
        motion: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
        dispatcher: u32,
    }

    const THIS: u32 = 0x0910_0000;

    pub(crate) fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }

    pub(crate) fn input(e: &mut Engine) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x1000);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(input, dispatcher);
        (input, dispatcher)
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

    pub(crate) fn shape(e: &mut Engine, shape_type: u32, bv: u32, child: u32) -> u32 {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, shape_type);
        e.mem.set_u32(shape + 0x10, bv);
        e.mem.set_u32(shape + 0x18, child);
        shape
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const CREATE_FUNCTION: u32 = 0x0930_0000;

    fn install_allocator(e: &mut Engine, r: &Rig, block: u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_double(e, &r.log, ALLOCATE, block);
    }

    fn offer(e: &mut Engine, r: &Rig, row: u32, index: u8, slot: u32, function: u32) {
        set_matrix(e, r.dispatcher, row, (CHILD_TYPE, OTHER_TYPE), index);
        set_entry(e, r.dispatcher, index, slot, function);
    }

    fn snapshot(e: &mut Engine, log: &Log, address: u32, index: usize, eax: u32) -> Bytes {
        let seen: Bytes = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            copies.borrow_mut().push(e.mem.bytes(a[index], 0xc0));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }

    const ALLOCATE: u32 = 0x0950_0004;

    type Bytes = Rc<RefCell<Vec<Vec<u8>>>>;

    pub(crate) fn set_entry(e: &mut Engine, dispatcher: u32, index: u8, slot: u32, function: u32) {
        e.mem.set_u32(
            dispatcher + 0x9a0 + u32::from(index) * 0x14 + slot,
            function,
        );
    }

    pub(crate) fn set_matrix(
        e: &mut Engine,
        dispatcher: u32,
        offset: u32,
        types: (u32, u32),
        index: u8,
    ) {
        e.mem
            .set_u8(dispatcher + offset + (types.0 << 5) + types.1, index);
    }

    fn capture(e: &mut Engine, log: &Log, address: u32, index: usize, n: u32, eax: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let words = (0..n).map(|word| e.mem.u32(a[index] + 4 * word)).collect();
            copies.borrow_mut().push(words);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    const STATIC_FUNCTION: u32 = 0x0940_0000;

    #[test]
    fn creation_makes_the_child_agent_and_fills_the_header_1() {
        Diff::new(entry!(0x00d4_2a70, hkptransformagent_forward::creation_makes_the_child_agent_and_fills_the_header_1(Ptr, Ptr, Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let flag = 0;
let row = 0x1a0;
let swapped = false;




        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig{log,
            this,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            let block = e.mem.alloc(0x10);
            install_allocator(e,&r, block);
            e.mem.set_u32(r.input + 0x14, flag);
            for offset in 0..0xb0 {
                e.mem.set_u8(r.motion + offset, (offset as u8) ^ 0x55);
            }
            offer(e,&r, row, 1, 0, CREATE_FUNCTION);
            let _seen = snapshot(e, &r.log, CREATE_FUNCTION, 0, 0x4141);
            let (first, second) = if swapped {
                (r.body_b, r.body_a)
            } else {
                (r.body_a, r.body_b)
            };
args![first, second, r.input, 0x77u32+case.word(0)].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00d4_31b0,0x00cb_2240]).run().assert_same();
    }

    #[test]
    fn hkp_transform_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d4_2de0,
            hkptransformagent_forward::hkp_transform_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let slot = 0x10;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let _seen = capture(e, &r.log, CHILD + slot, 1, 4, 0);
            args![
                r.this,
                r.body_a,
                r.body_b,
                r.input,
                0x5151u32 + case.word(0)
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00cb_2240])
        .run()
        .assert_same();
    }

    #[test]
    fn static_queries_pick_the_table_word_by_the_types_2() {
        Diff::new(entry!(
            0x00d4_2e50,
            hkptransformagent_forward::static_queries_pick_the_table_word_by_the_types_2(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let slot = 8;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            offer(e, &r, 0x1a0, 2, slot, STATIC_FUNCTION + slot);
            let _seen = capture(e, &r.log, STATIC_FUNCTION + slot, 0, 4, 0);
            args![r.body_a, r.body_b, r.input, 0x5151u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00cb_2240])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d4_2ed0,
            hkptransformagent_forward::hkp_transform_agent_get_penetrations(
                Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let slot = 0xc;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let _seen = capture(e, &r.log, CHILD + slot, 1, 4, 0);
            args![
                r.this,
                r.body_a,
                r.body_b,
                r.input,
                0x5151u32 + case.word(0)
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00cb_2240])
        .run()
        .assert_same();
    }

    #[test]
    fn static_queries_pick_the_table_word_by_the_types_1() {
        Diff::new(entry!(
            0x00d4_2f40,
            hkptransformagent_forward::static_queries_pick_the_table_word_by_the_types_1(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let slot = 4;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            offer(e, &r, 0x1a0, 2, slot, STATIC_FUNCTION + slot);
            let _seen = capture(e, &r.log, STATIC_FUNCTION + slot, 0, 4, 0);
            args![r.body_a, r.body_b, r.input, 0x5151u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00cb_2240])
        .run()
        .assert_same();
    }

    #[test]
    fn creation_makes_the_child_agent_and_fills_the_header_2() {
        Diff::new(entry!(0x00d4_3030, hkptransformagent_forward::creation_makes_the_child_agent_and_fills_the_header_2(Ptr, Ptr, Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let flag = 1;
let row = 0x5a0;
let swapped = true;




        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig{log,
            this,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            let block = e.mem.alloc(0x10);
            install_allocator(e,&r, block);
            e.mem.set_u32(r.input + 0x14, flag);
            for offset in 0..0xb0 {
                e.mem.set_u8(r.motion + offset, (offset as u8) ^ 0x55);
            }
            offer(e,&r, row, 1, 0, CREATE_FUNCTION);
            let _seen = snapshot(e, &r.log, CREATE_FUNCTION, 0, 0x4141);
            let (first, second) = if swapped {
                (r.body_b, r.body_a)
            } else {
                (r.body_a, r.body_b)
            };
args![first, second, r.input, 0x77u32+case.word(0)].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00d4_31b0,0x00cb_2240]).run().assert_same();
    }
}
mod hkptriangleshape_geometry {
    use engine_typed::havok::transform_and_triangle::HkpTriangleShape;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptriangleshape_geometry;
    use engine_typed::havok::HAVOK;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const ALL_ONES: u32 = 0x010c_e1c0;

    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;

    const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;

    const EXTRUSION: u32 = 0x50;

    const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;

    const FLOAT_MINIMUM: u32 = 0x00c9_e0f0;

    const ONES_CAST_RAY: u32 = 0x010e_c7f0;

    const ONE_THIRD: u32 = 0x0106_c2e0;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const VERTEX_A: u32 = 0x20;

    const VERTEX_B: u32 = 0x30;

    const VERTEX_C: u32 = 0x40;

    const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;

    fn triangle(e: &mut Engine, extruded: bool) -> Ptr<HkpTriangleShape> {
        let this = e.new_object::<HkpTriangleShape>();
        e.set(this, HkpTriangleShape::m_radius, 0.1);
        e.set(this, HkpTriangleShape::m_isExtruded, extruded as u8);
        let base = this.addr();
        store_vec(e, base + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_C, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + EXTRUSION, [0.0, 0.0, -1.0, 0.0]);
        this
    }

    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }

    fn weld_doubles(e: &mut Engine) -> u32 {
        for helper in [
            SET_ROTATED_DIR,
            SET_TRANSFORMED_INVERSE_POS,
            SET_TRANSFORMED_POS,
        ] {
            e.register_double(helper, |e, a| {
                let v = load_vec(e, a[2]);
                store_vec(e, a[0], v);
                Ret::default()
            });
        }
        e.register_double(FLOAT_MINIMUM, |_, a| {
            let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
            Ret {
                st0: if y > x { x } else { y } as f64,
                ..Ret::default()
            }
        });
        e.put_vtable(COLLIDING_VTABLE, &[FAKE_CENTRE; 24]);
        e.register_double(FAKE_CENTRE, |e, a| {
            store_vec(e, a[1], [0.0; 4]);
            Ret::default()
        });
        let shape = e.mem.alloc(0x10);
        e.mem.set_u32(shape, COLLIDING_VTABLE);
        shape
    }

    const COLLIDING_VTABLE: u32 = 0x0200_0000;

    const FAKE_CENTRE: u32 = 0x7000_0044;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn hkp_triangle_shape_weld_contact_point_impl() {
        Diff::new(entry!(
            0x00d2_03f0,
            hkptriangleshape_geometry::hkp_triangle_shape_weld_contact_point_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, false);
            e.set(this, HkpTriangleShape::m_weldingType, 6);
            let (this, ids, contact) = (this, &[0], [0.0, 0.0, -1.0, 0.0]);

            let shape = weld_doubles(e);

            let points = e.mem.alloc(8);
            for (index, id) in ids.iter().enumerate() {
                e.mem.set_u16(points + 2 * index as u32, *id);
            }
            let count = e.mem.alloc(4);
            e.mem.set_u8(count, ids.len() as u8);
            let contact = vector_at(e, contact);
            let transform = e.mem.alloc(0x40);
            for (index, column) in [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ]
            .into_iter()
            .enumerate()
            {
                store_vec(e, transform + 0x10 * index as u32, column);
            }
            let colliding_transform = e.mem.alloc(0x40);
            let separating = vector_at(e, [0.0, 0.0, 1.0, 0.5 + case.word(0) as f32]);
            args![
                this,
                points,
                count,
                contact,
                transform,
                shape,
                colliding_transform,
                separating
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_triangle_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00d2_0a70,
            hkptriangleshape_geometry::hkp_triangle_shape_cast_ray_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let (from, to, hit_fraction) = ([0.25, 0.25, 1.0, 0.0], [0.25, 0.25, -1.0, 0.0], 1.0);

            let this = triangle(e, false);
            let _stream = profile_stream(e);
            let input = e.mem.alloc(0x20);
            store_vec(e, input, from);
            store_vec(e, input + 0x10, to);
            let output = e.mem.alloc(0x50);
            e.mem
                .set_f32(output + 0x10, hit_fraction + case.word(0) as f32);
            e.mem.set_u32(output + 0x40, 1);
            let result = e.mem.alloc(8);
            args![this, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptriangleshape_link {
    use engine_typed::havok::transform_and_triangle::HkpTriangleShape;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptriangleshape_link;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const ALL_ONES: u32 = 0x010c_e1c0;

    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;

    const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;

    const EXTRUSION: u32 = 0x50;

    const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;

    const ONES_CAST_RAY: u32 = 0x010e_c7f0;

    const ONE_THIRD: u32 = 0x0106_c2e0;

    const VERTEX_A: u32 = 0x20;

    const VERTEX_B: u32 = 0x30;

    const VERTEX_C: u32 = 0x40;

    const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }

    fn triangle(e: &mut Engine, extruded: bool) -> Ptr<HkpTriangleShape> {
        let this = e.new_object::<HkpTriangleShape>();
        e.set(this, HkpTriangleShape::m_radius, 0.1);
        e.set(this, HkpTriangleShape::m_isExtruded, extruded as u8);
        let base = this.addr();
        store_vec(e, base + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_C, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + EXTRUSION, [0.0, 0.0, -1.0, 0.0]);
        this
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_triangle_shape_cast_ray_bundle_impl() {
        Diff::new(entry!(
            0x00d2_0e70,
            hkptriangleshape_link::hkp_triangle_shape_cast_ray_bundle_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, false);
            let _stream = profile_stream(e);

            let input = e.mem.alloc(0x60);
            store_vec(e, input, [0.25, 0.25, 1.0, 0.25]);
            store_vec(e, input + 0x10, [0.25, 0.25, 1.0, 0.25]);
            store_vec(e, input + 0x20, [1.0, -1.0, 1.0, 1.0]);
            store_vec(e, input + 0x30, [0.25, 0.25, 1.0, 0.25]);
            store_vec(e, input + 0x40, [0.25, 0.25, 1.0, 0.25]);
            store_vec(e, input + 0x50, [-1.0, 1.0, -1.0, -1.0]);
            let outputs = e.mem.alloc(0x140);
            for ray in 0..4u32 {
                e.mem.set_f32(outputs + 0x50 * ray + 0x10, 1.0);
            }
            let in_mask = e.mem.alloc(0x10);
            for word in 0..3 - case.word(0) {
                e.mem.set_u32(in_mask + 4 * word, u32::MAX);
            }
            let result = e.mem.alloc(0x10);
            args![this, result, input, outputs, in_mask].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptrisampledheightfieldbvtreeshape_numeric {
    use engine_typed::havok::transform_and_triangle::HkpTriSampledHeightFieldBvTreeShape;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptrisampledheightfieldbvtreeshape_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const GET_EXTENTS_FOR_QUERY_AABB: u32 = 0x00d2_6940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    struct ArrayRig {
        shape: u32,
        array: u32,
    }

    fn extents_double(e: &mut Engine, cells: Option<[u32; 4]>, min_y: f32, max_y: f32) {
        e.register_double(GET_EXTENTS_FOR_QUERY_AABB, move |e, a| {
            e.mem.set_f32(a[1] + 4, min_y);
            e.mem.set_f32(a[1] + 0x14, max_y);
            match cells {
                None => e.mem.set_u8(a[0], 0),
                Some(cells) => {
                    e.mem.set_u8(a[0], 1);
                    for (i, cell) in cells.into_iter().enumerate() {
                        e.mem.set_u32(a[3 + i], cell);
                    }
                }
            }
            Ret::default()
        });
    }

    fn shape(e: &mut Engine, rejection_test: u8) -> (u32, u32, u32) {
        let hf_vtable = e.mem.alloc(0x40);
        for slot in [0x1c, 0x20, 0x24, 0x34] {
            e.mem.set_u32(hf_vtable + slot, 0x0900_0000 + slot);
        }
        let height_field = e.mem.alloc(0x60);
        e.mem.set_u32(height_field, hf_vtable);
        e.mem.set_u32(height_field + 0x10, 12);
        e.mem.set_u32(height_field + 0x14, 14);
        e.mem.set_f32(height_field + 0x24, 1.0);
        for (lane, value) in [2.0f32, 1.0, 2.0, 1.0].into_iter().enumerate() {
            e.mem.set_f32(height_field + 0x30 + 4 * lane as u32, value);
        }
        for (lane, value) in [1.0f32, 0.0, 1.0, 0.0].into_iter().enumerate() {
            e.mem.set_f32(height_field + 0x40 + 4 * lane as u32, value);
        }
        let collection_vtable = e.mem.alloc(0x40);
        e.mem
            .set_u32(collection_vtable + 0x18, COLLECTION_SIZE_SLOT);
        e.mem.set_u32(collection_vtable + 0x1c, AABB_SLOT + 0x100);
        let collection = e.mem.alloc(0x40);
        e.mem.set_u32(collection, collection_vtable);
        e.mem.set_u32(collection + 0x18, height_field);
        let shape = e.mem.alloc(0x30);
        e.mem.set_u32(shape + 0x18, collection);
        e.mem.set_u8(shape + 0x20, rejection_test);
        (shape, collection, height_field)
    }

    const AABB_SLOT: u32 = 0x0900_001c;

    const COLLECTION_SIZE_SLOT: u32 = 0x0900_0118;

    #[test]
    fn query_aabb() {
        Diff::new(entry!(
            0x00d2_6e50,
            hkptrisampledheightfieldbvtreeshape_numeric::query_aabb(
                Ptr<HkpTriSampledHeightFieldBvTreeShape>,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let rejection_test: u8 = 0;
            let size: u32 = 1;
            let capacity: u32 = 2;

            e.map(0x0100_0000, 0x0030_0000);

            let (shape, _, _) = shape(e, rejection_test);
            let router = e.mem.alloc(0x20);
            let allocator = 0x7777_0000;
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let array = e.mem.alloc(0x10);
            let data = e.mem.alloc(0x400);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, size);
            e.mem.set_u32(array + 8, capacity | 0x8000_0000);
            let reserve_more = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&reserve_more);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                sink.borrow_mut().push(a.to_vec());
                let old = e.mem.u32(a[1]);
                let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
                let block = e.mem.alloc(0x400);
                let bytes = e.mem.bytes(old, 4 * capacity);
                e.mem.write(block, &bytes);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity * 2);
                Ret::default()
            });
            let reserve = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&reserve);
            e.register_double(ARRAY_RESERVE, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let rig = ArrayRig { shape, array };
            let data = e.mem.u32(rig.array);
            e.mem.set_u32(data, 0xfeed);
            extents_double(e, Some([1, 2, 3, 4]), 0.0, 10.0 + case.word(0) as f32);
            let aabb = e.mem.alloc(0x20);
            args![rig.shape, aabb, rig.array].to_vec()
        })
        .goes_by_address(&[0x00d2_6940, 0x00d2_6450, 0x00c8_5750, 0x00c9_0940])
        .run()
        .assert_same();
    }
}
mod hkptransformshape_record {
    use engine_typed::havok::transform_and_triangle::HkpTransformShape;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformshape_record;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }

    type Vec4 = [f32; 4];

    fn shape(e: &mut Engine, slot: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, CHILD_DOUBLE);
        let child = e.mem.alloc(0x10);
        e.mem.set_u32(child, vtable);
        let shape = e.mem.alloc(0x70);
        e.mem.set_u32(shape + 0x14, child);
        store_vec(e, shape + 0x30, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, shape + 0x40, [-1.0, 0.0, 0.0, 0.0]);
        store_vec(e, shape + 0x50, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, shape + 0x60, [1.0, 2.0, 3.0, 0.0]);
        (shape, child)
    }

    const CHILD_DOUBLE: u32 = 0x0900_0200;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    #[test]
    fn get_maximum_projection() {
        Diff::new(entry!(
            0x00cf_5a20,
            hkptransformshape_record::get_maximum_projection(Ptr<HkpTransformShape>, Ptr) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let (shape, _) = shape(e, 0xc);
            let local = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&local);
            e.register_double(CHILD_DOUBLE, move |e, a| {
                log.borrow_mut()
                    .extend((0..4).map(|i| e.mem.f32(a[1] + 4 * i)));
                Ret {
                    st0: 2.0,
                    ..Ret::default()
                }
            });
            let direction = e.mem.alloc(16);
            store_vec(e, direction, [1.0, 2.0, 3.0 + case.word(0) as f32, 0.0]);

            let _block = e.next_stack_local(0x30);
            args![shape, direction].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray_impl() {
        Diff::new(entry!(
            0x00cf_5b20,
            hkptransformshape_record::cast_ray_impl(Ptr<HkpTransformShape>, Ptr, Ptr, Ptr) -> Ptr
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let (shape, _child) = shape(e, 0x20);
            let seen = Rc::new(RefCell::new(Vec::new()));
            e.register_double(CHILD_DOUBLE, {
                let log = Rc::clone(&seen);
                move |e, a| {
                    let mut words = a.to_vec();
                    words.extend((0..12).map(|i| e.mem.u32(a[2] + 4 * i)));
                    words.push(e.mem.u32(a[3] + 0x40));
                    log.borrow_mut().push(words);
                    e.mem.set_u8(a[1], 1);
                    Ret::default()
                }
            });
            let rotated = Rc::new(RefCell::new(Vec::new()));
            let rotated_log = Rc::clone(&rotated);
            e.register_double(SET_ROTATED_DIR, move |e, a| {
                rotated_log.borrow_mut().push((a.to_vec(), e.mem.u32(a[2])));
                Ret::default()
            });
            let input = e.mem.alloc(0x30);
            store_vec(e, input, [2.0, 3.0, 4.0, 0.0]);
            store_vec(e, input + 0x10, [1.0, 2.0, 3.0, 0.0]);
            e.mem.set_u32(input + 0x24, 0x1234);
            let output = e.mem.alloc(0x50);
            e.mem.set_u32(output, 0x3f80_0000);
            e.mem.set_u32(output + 0x40, 1);
            e.mem.set_u32(output + 0x20 + 4, 9 + case.word(0));
            let result = e.mem.alloc(4);

            let block = e.next_stack_local(0x60);
            let _frame = (block + 0xf) & !0xf;
            args![shape, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray_with_collector_impl() {
        Diff::new(entry!(
            0x00cf_5cc0,
            hkptransformshape_record::cast_ray_with_collector_impl(
                Ptr<HkpTransformShape>,
                Ptr,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let (shape, _child) = shape(e, 0x24);
            let composed = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&composed);
            e.register_double(TRANSFORM_SET_MUL, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let seen = Rc::new(RefCell::new(Vec::new()));
            let child_log = Rc::clone(&seen);
            e.register_double(CHILD_DOUBLE, move |e, a| {
                let ray: Vec<f32> = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                child_log.borrow_mut().push((a.to_vec(), ray, record));
                Ret::default()
            });
            let input = e.mem.alloc(0x30);
            store_vec(e, input, [2.0, 3.0, 4.0, 0.0]);
            store_vec(e, input + 0x10, [3.0, 2.0, 1.0, 0.0]);
            let body = e.mem.alloc(0x10);
            let body_transform = e.mem.alloc(0x40);
            e.mem.set_u32(body + 8, body_transform);

            let block = e.next_stack_local(0xa0);
            let _frame = (block + 0xf) & !0xf;
            args![shape, input, body, 0x5555u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptriangleshape_record {
    use engine_typed::havok::transform_and_triangle::HkpTriangleShape;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptriangleshape_record;
    type Vec4 = [f32; 4];

    const ALL_ONES: u32 = 0x010c_e1c0;

    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;

    const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;

    const EXTRUSION: u32 = 0x50;

    const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;

    const ONES_CAST_RAY: u32 = 0x010e_c7f0;

    const ONE_THIRD: u32 = 0x0106_c2e0;

    const VERTEX_A: u32 = 0x20;

    const VERTEX_B: u32 = 0x30;

    const VERTEX_C: u32 = 0x40;

    const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;

    fn triangle(e: &mut Engine, extruded: bool) -> Ptr<HkpTriangleShape> {
        let this = e.new_object::<HkpTriangleShape>();
        e.set(this, HkpTriangleShape::m_radius, 0.1);
        e.set(this, HkpTriangleShape::m_isExtruded, extruded as u8);
        let base = this.addr();
        store_vec(e, base + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_C, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + EXTRUSION, [0.0, 0.0, -1.0, 0.0]);
        this
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    #[test]
    fn hkp_triangle_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00d2_0050,
            hkptriangleshape_record::hkp_triangle_shape_get_aabb_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
                f32,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, true);
            e.register_double(SET_TRANSFORMED_POS, |e, a| {
                let moved = zip_with(load_vec(e, a[2]), [10.0, 0.0, 0.0, 0.0], |p, q| p + q);
                store_vec(e, a[0], moved);
                Ret::default()
            });
            let transform = e.mem.alloc(0x40);
            let out = e.mem.alloc(0x20);
            args![this, transform, 0.15f32 + case.word(0) as f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptransformagent_scene {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformagent_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    #[test]
    fn registration_hands_the_dispatcher_both_entries() {
        Diff::new(entry!(
            0x00d4_3120,
            hkptransformagent_scene::registration_hands_the_dispatcher_both_entries(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00cf_bbe0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Seen = Rc::new(RefCell::new(Vec::new()));
            let copies = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend_from_slice(a);
                copies.borrow_mut().push(entry);
                Ret::default()
            });
            args![0x0777_0000u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkptransformcollapseutil_scene {
    use std::collections::VecDeque;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptransformcollapseutil_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_GROW_BY_ONE: u32 = 0x00c9_0940;

    const AXIS_TOLERANCE: u32 = 0x0103_2980;

    const BOX_RADIUS: u32 = 0x011b_153c;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const EPSILON: u32 = 0x0101_7d00;

    const IDENTITY_TRANSFORM: u32 = 0x0126_8370;

    const KIND_TRANSFORM: u32 = 0xf;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const TRANSFORM_IS_APPROX_EQUAL: u32 = 0x00cb_2160;

    const TRANSLATION_MASK: u32 = 0x010c_4c10;

    const ALLOCATE: u32 = 0x0900_0004;

    const FREE: u32 = 0x0900_0010;

    const IDENTITY_COLUMNS: Columns = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];

    fn comparison_double(e: &mut Engine, log: &Log, address: u32, answers: &[bool]) {
        let queue = Rc::new(RefCell::new(VecDeque::from(answers.to_vec())));
        logged(e, log, address, move |e, a| {
            let answer = queue
                .borrow_mut()
                .pop_front()
                .expect("a comparison nobody expected");
            e.mem.set_u8(a[1], u8::from(answer));
            Ret {
                eax: a[1],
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

    fn logged(
        e: &mut Engine,
        log: &Log,
        address: u32,
        answer: impl Fn(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            record(&log, address, a);
            answer(e, a)
        });
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn object(e: &mut Engine, kind: u32) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object + 0xc, kind);
        object
    }

    type Columns = [[f32; 4]; 4];

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn record(log: &Log, address: u32, words: &[u32]) {
        log.borrow_mut().push((address, words.to_vec()));
    }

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

    pub(crate) type Vec4 = [f32; 4];

    const COLLAPSE_HOLDERS: u32 = 0x00d7_4850;

    fn make_policy(e: &mut Engine, mode: u32, limit: u32, flag: u8) -> u32 {
        let policy = e.mem.alloc(0x10);
        e.mem.set_u32(policy, mode);
        e.mem.set_u32(policy + 4, limit);
        e.mem.set_u8(policy + 8, flag);
        policy
    }

    fn read_words(e: &Engine, array: u32) -> Vec<u32> {
        let data = e.mem.u32(array);
        (0..e.mem.u32(array + 4))
            .map(|index| e.mem.u32(data + 4 * index))
            .collect()
    }

    #[test]
    fn transform_transform_shape() {
        Diff::new(entry!(0x00d7_3590, hkptransformcollapseutil_scene::transform_transform_shape(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00cb_2240]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        comparison_double(e, &log, TRANSFORM_IS_APPROX_EQUAL, &[case.word(0)==0, true]);
        let shape = object(e, KIND_TRANSFORM);
        let transform = e.mem.alloc(0x40);
let child=object(e,5);
        e.mem.set_u32(shape+0x14,child);
        for (index,column) in IDENTITY_COLUMNS.iter().enumerate() {
            store_vec(e,shape+0x30+16*index as u32,*column);
            store_vec(e,transform+16*index as u32,*column);
        }
        let offset=case.word(0) as f32;
        e.mem.set_f32(shape+0x60,-offset);
        e.mem.set_f32(transform+0x30,offset);
        args![shape, transform].to_vec()
}).run().assert_same();
    }

    #[test]
    fn collapse_holder() {
        Diff::new(entry!(0x00d7_48d0, hkptransformcollapseutil_scene::collapse_holder(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00d7_4850])
.setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        logged(e, &log, ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        log_double(e, &log, FREE, 0x77);
        logged(e, &log, ARRAY_GROW_BY_ONE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let data = e.mem.alloc(capacity * element);
            if size > 0 {
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log_double(e, &log, ADD_REFERENCE, 0);
        log_double(e, &log, REMOVE_REFERENCE, 0);
        e.mem.set_f32(EPSILON, 0.001);
        e.mem.set_f64(AXIS_TOLERANCE, 0.0001);
        e.mem.set_f32(BOX_RADIUS, 0.05);
        store_bits(
            e,
            TRANSLATION_MASK,
            [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0],
        );
        for (index, column) in IDENTITY_COLUMNS.iter().take(3).enumerate() {
            store_vec(e, IDENTITY_TRANSFORM + 0x10 * index as u32, *column);
        }

        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        logged(e, &log, COLLAPSE_HOLDERS, move |e, a| {
            sink.borrow_mut().push(read_words(e, a[0]));
            Ret {
                eax: 0x1234,
                ..Ret::default()
            }
        });
        let (policy, counters) = (make_policy(e, 0, 0, 0), e.mem.alloc(0x10));
args![0xabcdu32+case.word(0), policy, counters].to_vec()
}).run().assert_same();
    }
}
mod hkptriangleutil_scene {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptriangleutil_scene;
    use engine_typed::havok::HAVOK;
    const ZERO_01011D78: u32 = 0x0101_1d78;

    #[test]
    fn hkp_triangle_util_is_degenerate() {
        Diff::new(entry!(0x00ce_b8d0, hkptriangleutil_scene::hkp_triangle_util_is_degenerate(Ptr, Ptr, Ptr, Ptr, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let points: [[f32; 3]; 3] = [[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]];
let tolerance: f32 = 1.0e-6+case.word(0) as f32*1.0e-6;


        e.map(0x0101_1000, 0x1000);
        e.set_global(ZERO_01011D78, 0.0f32);
        let mut pointers = [Ptr::<()>::NULL; 3];
        for (slot, point) in pointers.iter_mut().zip(points) {
            let block = e.mem.alloc(16);
            for (i, value) in point.iter().enumerate() {
                e.mem.set_f32(block + 4 * i as u32, *value);
            }
            *slot = Ptr::<()>::new(block);
        }
        let result = e.mem.alloc(4);
        e.mem.set_u8(result, 0xee);
args![Ptr::<()>::new(result),
                pointers[0],
                pointers[1],
                pointers[2],
                tolerance].to_vec()
}).run().assert_same();
    }
}
mod hkptyremarksinfo_scene {
    use engine_typed::havok::transform_and_triangle::HkpTyremarksInfo;
    use engine_typed::havok::transform_and_triangle::HkpTyremarksWheel;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkptyremarksinfo_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn wheel(e: &mut Engine, count: i32, current: i32, capacity: u32) -> (u32, u32) {
        let wheel = e.mem.alloc(0x20);
        let data = e.mem.alloc(0x20 * count.max(1) as u32);
        for point in 0..count.max(0) as u32 {
            for lane in 0..8 {
                e.mem.set_f32(data + 0x20 * point + 4 * lane, point as f32);
            }
        }
        e.mem.set_i32(wheel + 8, current);
        e.mem.set_i32(wheel + 0xc, count);
        e.mem.set_u32(wheel + 0x10, data);
        e.mem.set_u32(wheel + 0x14, count as u32);
        e.mem.set_u32(wheel + 0x18, capacity);
        (wheel, data)
    }

    fn point(e: &mut Engine, marker: f32, strength: f32) -> u32 {
        let point = e.mem.alloc(0x20);
        e.mem.set_f32(point, marker);
        e.mem.set_f32(point + 0x1c, strength);
        point
    }

    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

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

    #[test]
    fn point_lookup_wraps_round_the_ring() {
        Diff::new(entry!(
            0x00e3_9e60,
            hkptyremarksinfo_scene::point_lookup_wraps_round_the_ring(
                Ptr<HkpTyremarksWheel>,
                i32,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (wheel, _data) = wheel(e, 5, 3, 5);
            args![wheel, 1u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_wheel_tyremarks_strips() {
        Diff::new(entry!(
            0x00e3_9e90,
            hkptyremarksinfo_scene::get_wheel_tyremarks_strips(
                Ptr<HkpTyremarksInfo>,
                u32,
                i32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (first, _) = wheel(e, 2, 0, 2);
            let (second, _) = wheel(e, 3, 1, 3);
            let wheels = e.mem.alloc(8);
            e.mem.set_u32(wheels, first);
            e.mem.set_u32(wheels + 4, second);
            let info = e.mem.alloc(0x18);
            e.mem.set_u32(info + 0x10, wheels);
            let strips = e.mem.alloc(0x60);
            args![info, 0x1234u32 + case.word(0), 1i32, strips].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00e3_9ee0,
            hkptyremarksinfo_scene::calc_content_statistics(Ptr<HkpTyremarksInfo>, Ptr, u32)
        ))
        .goes_by_address(&[0x00d0_6f80])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, GET_ALLOCATED_SIZE, 0x99);
            let (owned, _owned_data) = wheel(e, 4, 0, 6);
            let (borrowed, _borrowed_data) = wheel(e, 2, 0, 0x8000_0003);
            let wheels = e.mem.alloc(8);
            e.mem.set_u32(wheels, owned);
            e.mem.set_u32(wheels + 4, borrowed);
            let info = e.mem.alloc(0x18);
            e.mem.set_u32(info + 0x10, wheels);
            e.mem.set_i32(info + 0x14, 2);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x14, 0x0900_0014);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, vtable);
            log_double(e, &log, 0x0900_0014, 0);
            args![info, collector, 0x55u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn adding_a_point_stores_it_and_advances_the_ring() {
        Diff::new(entry!(
            0x00e3_9f50,
            hkptyremarksinfo_scene::adding_a_point_stores_it_and_advances_the_ring(
                Ptr<HkpTyremarksWheel>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (wheel, _data) = wheel(e, 3, 2, 3);
            let new = point(e, 42.0 + case.word(0) as f32, 5.0);
            args![wheel, new].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehiclecastbatchingmanager_scene {
    use engine_typed::havok::transform_and_triangle::HkpVehicleCastBatchingManager;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkpvehiclecastbatchingmanager_scene;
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

    const VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION: u32 = 0x00e3_7940;

    #[test]
    fn update_before_collision_detection() {
        Diff::new(entry!(
            0x00e4_2910,
            hkpvehiclecastbatchingmanager_scene::update_before_collision_detection(
                Ptr<HkpVehicleCastBatchingManager>,
            )
        ))
        .goes_by_address(&[0x00e3_7940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION, 0);
            let manager = e.mem.alloc(0x18);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 0x11);
            e.mem.set_u32(list + 4, 0x22);
            e.mem.set_u32(manager + 8, list);
            e.mem.set_u32(manager + 0xc, 2 - case.word(0));
            args![manager].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaultaerodynamics_scene {
    use engine_typed::havok::transform_and_triangle::HkpVehicleDefaultAerodynamics;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkpvehicledefaultaerodynamics_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EXTRA_GRAVITY: u32 = 0x20;

    fn write_vec4(e: &mut Engine, address: u32, value: Vec4) {
        for (i, lane) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *lane);
        }
    }

    type Vec4 = [f32; 4];

    fn aerodynamics(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x30);
        e.mem.set_f32(this + 8, 2.0);
        e.mem.set_f32(this + 0xc, 3.0);
        e.mem.set_f32(this + 0x10, 0.5);
        e.mem.set_f32(this + 0x14, 4.0);
        write_vec4(e, this + EXTRA_GRAVITY, [0.0, 0.0, -10.0, 0.0]);
        this
    }

    const MOTION_GET_MASS: u32 = 0x00c8_6430;

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn calc_aerodynamic_lift() {
        Diff::new(entry!(
            0x00e4_42e0,
            hkpvehicledefaultaerodynamics_scene::calc_aerodynamic_lift(
                Ptr<HkpVehicleDefaultAerodynamics>,
                f32,
            ) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = aerodynamics(e);

            args![this, 5.0f32 + case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aerodynamic_drag() {
        Diff::new(entry!(
            0x00e4_4340,
            hkpvehicledefaultaerodynamics_scene::calc_aerodynamic_drag(
                Ptr<HkpVehicleDefaultAerodynamics>,
                f32,
            ) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = aerodynamics(e);

            args![this, 5.0f32 + case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aerodynamics() {
        Diff::new(entry!(
            0x00e4_4370,
            hkpvehicledefaultaerodynamics_scene::calc_aerodynamics(
                Ptr<HkpVehicleDefaultAerodynamics>,
                u32,
                Ptr,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_6430])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = aerodynamics(e);

            let vtable = e.mem.alloc(0x20);
            for (slot, value) in [(0x10u32, 0.5f64), (0x14, 0.25)] {
                e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
                let log = std::rc::Rc::clone(&log);
                e.register_double(0x0900_0000 + slot, move |_, a| {
                    log.borrow_mut().push((0x0900_0000 + slot, a.to_vec()));
                    Ret {
                        st0: value,
                        ..Ret::default()
                    }
                });
            }
            e.mem.set_u32(this, vtable);

            let body = e.mem.alloc(0x200);
            let data = e.mem.alloc(0x80);
            let instance = e.mem.alloc(0x40);
            e.mem.set_u32(instance + 0x18, body);
            e.mem.set_u32(instance + 0x1c, data);
            write_vec4(e, body + 0xf0, [1.0, 2.0, 3.0, 4.0]);
            write_vec4(e, body + 0x100, [5.0, 6.0, 7.0, 8.0]);
            write_vec4(e, body + 0x110, [9.0, 10.0, 11.0, 12.0]);
            write_vec4(e, body + 0x1b0, [1.0, 1.0, 1.0, 1.0]);
            write_vec4(e, data + 0x40, [1.0, 2.0, 3.0, 0.5]);
            write_vec4(e, data + 0x30, [1.0, 0.0, 2.0, 0.0]);
            e.register_double(MOTION_GET_MASS, |_, _| Ret {
                st0: 2.0,
                ..Ret::default()
            });
            let output = e.mem.alloc(0x20);
            write_vec4(e, output + 0x10, [7.0; 4]);
            args![this, 0x1234u32 + case.word(0), instance, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledata_vehicle_motion {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::transform_and_triangle::hkpvehicledata_vehicle_motion;
    const TRANSFORM_SIZE: u32 = 0x30;

    const WHEEL_AXLE: u32 = 0x24;

    const WHEEL_SIZE: u32 = 0x28;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn hkp_vehicle_data_init() {
        Diff::new(entry!(
            0x00e3_9ab0,
            hkpvehicledata_vehicle_motion::hkp_vehicle_data_init(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_7000, 0x1000);
            for i in 0..4u32 {
                e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
            }
            let wheels = &[(0i8, 1.0f32, 0.5f32), (1i8, 1.5f32, 0.8f32)];
            let size = 2u32;
            let capacity = 4u32;
            let router = e.mem.alloc(32);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00c8_6430, |_, _| Ret {
                st0: 4.0,
                ..Ret::default()
            });
            e.register_double(0x00cd_5610, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00e5_93f0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x1a0);
            e.mem.set_u8(this + 0x20, wheels.len() as u8);
            let records = e.mem.alloc(WHEEL_SIZE * wheels.len() as u32 + 4);
            let blocks = e.mem.alloc(TRANSFORM_SIZE * wheels.len() as u32 + 4);
            for (index, (axle, first, second)) in wheels.iter().enumerate() {
                let wheel = records + WHEEL_SIZE * index as u32;
                e.mem.set_f32(wheel, *first);
                e.mem.set_f32(wheel + 4, *second);
                e.mem.set_u8(wheel + WHEEL_AXLE, *axle as u8);

                let transform = blocks + TRANSFORM_SIZE * index as u32;
                store_vec(e, transform, [index as f32 + 1.0, 2.0, 3.0, 4.0]);
                store_vec(e, transform + 0x10, [10.0, 20.0, 30.0, 40.0]);
                e.mem.set_f32(transform + 0x20, 2.0);
            }
            e.mem.set_u32(this + 0x8c, records);
            let storage = e.mem.alloc(16);
            for index in 0..16 {
                e.mem.set_u8(storage + index, 0xee);
            }
            e.mem.set_u32(this + 0x98, storage);
            e.mem.set_u32(this + 0x9c, size);
            e.mem.set_u32(this + 0xa0, capacity);
            store_vec(e, this + 0x30, [1.0, -2.0, 3.0, 0.5]);
            store_vec(e, this + 0x40, [-1.0, 2.0, -3.0, 1.0]);
            store_vec(e, this + 0x50, [2.0, -1.0, -0.0, 4.0]);
            e.mem.set_f32(this + 0x60, 6.0);
            e.mem.set_f32(this + 0x64, 9.0);
            e.mem.set_f32(this + 0x68, 8.0);
            e.mem.set_f32(this + 0x74, 2.0);
            e.mem.set_f32(this + 0x78, 3.0);
            e.mem.set_f32(this + 0x7c, 3.0);
            e.mem.set_f32(this + 0x80, 0.75);
            let chassis = e.mem.alloc(0x1c0);
            store_vec(e, chassis + 0xf0, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, chassis + 0x100, [5.0, 6.0, 7.0, 8.0]);
            store_vec(e, chassis + 0x110, [9.0, 10.0, 11.0, 12.0]);
            store_vec(e, chassis + 0x170, [0.5, 1.5, 2.5, 3.5]);
            e.mem.set_f32(chassis + 0x1ac, 7.0 + case.word(0) as f32);
            let transforms = e.mem.alloc(4);
            e.mem.set_u32(transforms, blocks);

            args![this, transforms, chassis].to_vec()
        })
        .goes_by_address(&[0x00c8_6430, 0x00cd_5610, 0x00e5_93f0])
        .run()
        .assert_same();
    }
}
