//! Differential fixtures for Havok geometry and solver support.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod owned_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::owned_arrays;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RANGE_DIVISOR: u32 = 0x0102_17d0;

    const RANGE_MAXIMUM_START: u32 = 0x0104_e148;

    const RANGE_MINIMUM_START: u32 = 0x0104_da48;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn allocator(e: &mut Engine, granted: i32) -> Calls {
        let calls = record(e, &[0x0ff0_0010]);
        e.mem.set_u32(0x0126_0010, 0x0126_0100);
        e.mem.set_u32(0x0126_0100, 0x0126_0200);
        e.put_vtable(0x0126_0200, &[0, 0, 0, 0x0ff0_000c, 0x0ff0_0010]);
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_000c, move |e, a| {
            let asked = e.mem.i32(a[1]);
            log.borrow_mut().push((0xc, vec![asked as u32]));
            e.mem.set_i32(a[1], granted);
            Ret {
                eax: e.mem.alloc(asked as u32 + 64),
                ..Ret::default()
            }
        });
        calls
    }

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn array_destructor_releases_and_frees_an_owned_block() {
        Diff::new(entry!(
            0x00e4_9f40,
            owned_arrays::array_destructor_releases_and_frees_an_owned_block(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
            e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
            e.mem.set_f64(RANGE_DIVISOR, 65535.0);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });

            let _calls = allocator(e, 0);
            let _refs = record(e, &[REMOVE_REFERENCE]);
            let this = e.mem.alloc(0x40);
            let block = e.mem.alloc(16);
            put_u32s(e, block, &[(0, 0x1000), (4, 0x2000)]);
            put_u32s(
                e,
                this,
                &[(0x30, block), (0x34, 2), (0x38, 8 | (case.word(0) << 31))],
            );
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod referenced_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::referenced_arrays;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }

    fn make_source(e: &mut Engine) -> Ptr {
        let source = alloc_ptr(e, 0x28);
        let s = source.addr();
        e.mem.set_u16(s + 4, 0x1234);
        e.mem.set_u16(s + 6, 7);
        e.mem.set_u32(s + 8, 0x1000);
        put_array(e, s + 0xc, &[0x2000, 0x2001, 0x2002], 4);
        e.mem.set_u32(s + 0x18, 0x3000);
        put_array(e, s + 0x1c, &[0x4000, 0x4001], 2);
        source
    }

    fn put_array(e: &mut Engine, at: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(capacity.max(1) * 4);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, items.len() as u32);
        e.mem.set_u32(at + 8, capacity);
    }

    const HALVES: u32 = 0x010c_71d0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREES: u32 = 0x010c_71c0;

    fn make_machine(e: &mut Engine) -> Ptr {
        e.map(0x0126_9000, 0x1000);
        let machine = alloc_ptr(e, 0x80);
        let m = machine.addr();
        store_vec4(e, m, [1.0, 0.0, 0.0, 0.0]);
        store_vec4(e, m + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec4(e, m + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec4(e, m + 0x30, [1.0, 2.0, 3.0, 0.0]);
        let shape_a = make_shape(e, SHAPE_A_SUPPORT, 0x0126_9000, 10.0);
        let shape_b = make_shape(e, SHAPE_B_SUPPORT, 0x0126_9100, 3.0);
        e.mem.set_u32(m + 0x54, shape_a);
        e.mem.set_u32(m + 0x58, shape_b);
        machine
    }

    fn put_vec4(e: &mut Engine, values: [f32; 4]) -> Ptr {
        let at = alloc_ptr(e, 16);
        store_vec4(e, at.addr(), values);
        at
    }

    fn with_constants(e: &mut Engine) {
        e.map(0x010c_4000, 0x4000);
        e.map(0x0102_2000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(THREES + 4 * lane, 3.0);
            e.mem.set_f32(HALVES + 4 * lane, 0.5);
        }
        e.mem.set_f64(0x0102_29b8, 1.0 / 2_147_483_648.0);
    }

    const SHAPE_A_SUPPORT: u32 = 0x00aa_1000;

    const SHAPE_B_SUPPORT: u32 = 0x00aa_1100;

    fn make_shape(e: &mut Engine, support: u32, vtable: u32, scale: f32) -> u32 {
        e.put_vtable(vtable, &[0, support]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.register_double(support, move |e, a| {
            let direction = load_vec4(e, a[1]);
            store_vec4(e, a[2], direction.map(|lane| lane * scale));
            Ret::default()
        });
        object
    }

    pub(crate) fn load_vec4(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    #[test]
    fn assigns_pointers_and_arrays_with_reference_counts() {
        Diff::new(entry!(0x00e6_1770, referenced_arrays::assigns_pointers_and_arrays_with_reference_counts(Ptr, Ptr) -> Ptr))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, 0xa110c);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [ADD_REFERENCE, REMOVE_REFERENCE] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    let (array, wanted) = (a[1], a[2]);
                    let size = e.mem.u32(array + 4);
                    let data = e.mem.alloc(wanted * 4);
                    for i in 0..size {
                        let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                        e.mem.set_u32(data + 4 * i, word);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, wanted);
                    Ret::default()
                });
                let source = make_source(e);
                let this = alloc_ptr(e, 0x28);
                let t = this.addr();
                e.mem.write(t, &[0x6b; 0x28]);
                e.mem.set_u16(t + 4, 1);
                e.mem.set_u16(t + 6, 2);
                e.mem.set_u32(t + 8, 0x1111);
                match case.word(0) {
                    0 | 1 => {
                        put_array(
                            e,
                            t + 0xc,
                            &[0x5000, 0x5001, 0x5002, 0x5003, 0x5004 + case.word(0)],
                            8,
                        );
                        e.mem.set_u32(t + 0x18, 0);
                        e.mem.set_u32(t + 0x1c, 0);
                        e.mem.set_u32(t + 0x20, 0);
                        e.mem.set_u32(t + 0x24, 0x8000_0000);
                    }
                    2 => {
                        put_array(e, t + 0xc, &[0x5000], 1);
                        e.mem.set_u32(t + 0x18, 0x3333);
                        put_array(e, t + 0x1c, &[0x6000, 0x6001, 0x6002], 4);
                    }
                    _ => {
                        put_array(e, t + 0xc, &[0, 0x5001], 4);
                        e.mem.set_u32(t + 0x18, 0x3000);
                        let shared = e.mem.u32(source.addr() + 0x1c);
                        e.mem.set_u32(t + 0x1c, shared);
                        e.mem.set_u32(t + 0x20, 2);
                        e.mem.set_u32(t + 0x24, 2);
                    }
                }
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn makes_the_support_point_of_the_difference() {
        Diff::new(entry!(
            0x00e6_2b20,
            referenced_arrays::makes_the_support_point_of_the_difference(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            with_constants(e);
            let machine = make_machine(e);
            let direction = put_vec4(e, [1.0, case.word(0) as f32, 0.0, 0.0]);
            let out = alloc_ptr(e, 0x30);
            args![machine, direction, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod filter_bits {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::filter_bits;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn bit_test_answers_its_out_pointer() {
        Diff::new(entry!(0x00e4_9040, filter_bits::bit_test_answers_its_out_pointer(Ptr, u32, u32, u32) -> u32))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[3, 4, 31, 32, 61, 62])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let bits = e.mem.alloc(16);
                let out = e.mem.alloc(8);
                e.mem.write(out, &[0x6b; 8]);
                let raw = case.word(0);
                if raw == 62 {
                    e.mem.set_u32(bits, 1);
                    e.mem.set_u32(bits + 8, 1);
                    args![0u32, out, bits, 0u32].to_vec()
                } else {
                    e.mem.set_u32(bits, 0);
                    e.mem.set_u32(bits + 4, 1 << 3);
                    e.mem.set_u32(bits + 8, 1 | (1 << 30));
                    args![0u32, out, bits, raw].to_vec()
                }
            })
            .run()
            .assert_same();
    }
}
mod group_filter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::group_filter;
    use engine_typed::havok::HAVOK;
    #[test]
    fn the_group_filter_answers_its_out_pointer() {
        Diff::new(entry!(0x00e4_8830, group_filter::the_group_filter_answers_its_out_pointer(Ptr, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, case| {
                let this = e.mem.alloc(0xc0);
                e.mem.write(this, &[0x6b; 0xc0]);
                let out = e.mem.alloc(4);
                e.mem.write(out, &[0x6b; 4]);
                let (first, second) = match case.word(0) {
                    0 => (1u32, 3u32),
                    1 => (1, 2),
                    2 => (0x0001_0020, 0x0001_0040),
                    3 => (0x0001_0001, 0x0001_0021),
                    _ => (0x0001_0001, 0x0002_0001),
                };
                args![this, out, first, second].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod block_insert {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::block_insert;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_MOVE: u32 = 0x00d2_cc70;

    fn array32(e: &mut Engine, size: u32, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(32 * capacity.max(size) + 32);
        for element in 0..size {
            for word in 0..8 {
                e.mem
                    .set_u32(data + 32 * element + 4 * word, element * 100 + word + 1);
            }
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    #[test]
    fn insert_shifts_the_tail_by_32_byte_elements() {
        Diff::new(entry!(
            0x00e5_c370,
            block_insert::insert_shifts_the_tail_by_32_byte_elements(Ptr, u32, i32, i32, u32, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.register(MEM_MOVE, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let array = array32(e, 2, 8);
            let items = array32(e, 1, 1);
            let new_item = e.mem.u32(items);
            args![
                array,
                0x99u32,
                1i32 - case.word(0) as i32,
                0i32,
                new_item,
                1i32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod track_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::track_arrays;
    fn install_router(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        let scratch = e.mem.alloc(0x4000);
        let allocator = e.mem.alloc(0x10);
        e.put_vtable(0x0126_f000, &[0, 0, 0, 0, 0x0ff0_0010]);
        e.mem.set_u32(allocator, 0x0126_f000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, scratch);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| router.into_ret());
        e.register_double(0x0ff0_0010, |_, _| Ret::default());
    }

    fn buffer(e: &mut Engine, values: &[f32]) -> u32 {
        let address = e.mem.alloc(4 * values.len() as u32 + 16);
        put_floats(e, address, values);
        address
    }

    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }

    #[test]
    fn interleave_takes_the_halves_alternately_and_puts_the_router_back() {
        Diff::new(entry!(
            0x00e5_1070,
            track_arrays::interleave_takes_the_halves_alternately_and_puts_the_router_back(
                u32, u32, i32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install_router(e);
            let source = buffer(e, &[0.0, 1.0 + case.word(0) as f32, 2.0, 3.0, 4.0, 5.0]);
            let target = buffer(e, &[-1.0; 7]);
            args![source, target, 6i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod corner_weights {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::corner_weights;
    use engine_typed::havok::HAVOK;
    const REJECTED_WEIGHT: u32 = 0x0101_2054;

    fn corners(e: &mut Engine) -> u32 {
        let base = e.mem.alloc(0x40);
        for (index, v) in [
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]
        .iter()
        .enumerate()
        {
            store_vec(e, base + 16 * index as u32, *v);
        }
        base
    }

    fn weights(e: &mut Engine, values: [f32; 3]) -> u32 {
        let at = e.mem.alloc(16);
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * index as u32, *value);
        }
        at
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    fn segment(e: &mut Engine) -> u32 {
        let record = e.mem.alloc(0x60);
        store_vec(e, record, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, record + 0x10, [2.0, 0.0, 0.0, 0.0]);
        store_vec(e, record + 0x40, [5.0; 4]);
        store_vec(e, record + 0x50, [6.0; 4]);
        record
    }

    #[test]
    fn two_corners_are_rejected_and_the_first_positive_weight_is_returned() {
        Diff::new(entry!(
        0x00e4_b570,
        corner_weights::two_corners_are_rejected_and_the_first_positive_weight_is_returned(u32, u32, u32) -> u32
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0010_0000);
                e.mem.set_f32(REJECTED_WEIGHT, -1.0);

                let (values,) = ([0.5 - case.word(0) as f32, 0.5, 0.5],);

                let vertices = corners(e);
                let point = e.mem.alloc(16);
                store_vec(e, point, [0.25, 0.25, 0.25, 0.0]);
                let at = weights(e, values);
                args![point, vertices, at].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn point_beside_the_segment_gives_a_unit_vector_result() {
        Diff::new(entry!(
            0x00e4_b6e0,
            corner_weights::point_beside_the_segment_gives_a_unit_vector_result(u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0010_0000);
            e.mem.set_f32(REJECTED_WEIGHT, -1.0);

            let record = segment(e);
            let (record, mode, p) = (record, 0, [1.0, 1.0 - case.word(0) as f32, 0.0, 0.0]);

            let point = e.mem.alloc(16);
            store_vec(e, point, p);
            let out = e.mem.alloc(16);
            args![record, out, mode, point].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod triangle_edges {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::triangle_edges;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCTOR: u32 = 0x00a2_9680;

    const MAP_FIND_KEY: u32 = 0x00cb_18f0;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn map_doubles(e: &mut Engine) -> Calls {
        let calls = record(e, &[MAP_RESERVE, MAP_CLEAR_AND_DEALLOCATE, MAP_DESTRUCTOR]);
        e.register(MAP_FIND_KEY, |e, a| {
            let hash_mod = e.mem.i32(a[0] + 8);
            if hash_mod < 0 {
                return Ret::default();
            }
            let data = e.mem.u32(a[0]);
            for index in 0..=hash_mod as u32 {
                if e.mem.u32(data + 8 * index) == a[1] {
                    return Ret {
                        eax: index,
                        ..Ret::default()
                    };
                }
            }
            Ret {
                eax: hash_mod as u32 + 1,
                ..Ret::default()
            }
        });
        e.register(MAP_INSERT, |e, a| {
            if e.mem.i32(a[0] + 8) < 0 {
                let data = e.mem.alloc(16 * 8);
                for index in 0..16 {
                    e.mem.set_u32(data + 8 * index, u32::MAX);
                }
                e.mem.set_u32(a[0], data);
                e.mem.set_u32(a[0] + 8, 15);
            }
            let data = e.mem.u32(a[0]);
            let mut index = 0;
            while e.mem.u32(data + 8 * index) != u32::MAX {
                index += 1;
            }
            e.mem.set_u32(data + 8 * index, a[2]);
            e.mem.set_u32(data + 8 * index + 4, a[3]);
            Ret::default()
        });
        calls
    }

    fn polygons(e: &mut Engine, lists: &[&[u16]]) -> u32 {
        let this = e.mem.alloc(0x40);
        let lengths = e.mem.alloc(lists.len() as u32 + 4);
        let vertices = e.mem.alloc(64);
        let mut cursor = 0;
        for (index, list) in lists.iter().enumerate() {
            e.mem.set_u8(lengths + index as u32, list.len() as u8);
            for vertex in *list {
                e.mem.set_u16(vertices + 2 * cursor, *vertex);
                cursor += 1;
            }
        }
        put_u32s(
            e,
            this,
            &[(8, vertices), (0x14, lengths), (0x18, lists.len() as u32)],
        );
        this
    }

    type Calls = crate::Observations<(u32, Vec<u32>)>;

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    #[test]
    fn two_sided_triangle_pairs_every_edge() {
        Diff::new(entry!(
        0x00e4_8e80,
        triangle_edges::two_sided_triangle_pairs_every_edge(Ptr, u32) -> u32
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });

            let lists: &[&[u16]] = match case.word(0) {
                0 => &[&[0, 1, 2], &[0, 2, 2]],
                1 => &[&[0, 1, 2], &[0, 2, 1]],
                2 => &[&[0, 1, 2], &[0, 1, 2]],
                _ => &[],
            };

            let _calls = map_doubles(e);
            let this = polygons(e, lists);
            let out = e.mem.alloc(8);
            e.mem.write(out, &[0x6b; 8]);
            e.mem.set_u8(out, 0xee);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_matrix {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::support_matrix;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const HALF_FLOAT: u32 = 0x0101_6248;

    const HALVES: u32 = 0x010c_71d0;

    const MINIMUM_STEP: u32 = 0x0101_7d00;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const START_DIRECTIONS: u32 = 0x0126_8370;

    const STEP_SCALE_DOUBLE: u32 = 0x0106_d508;

    const THREES: u32 = 0x010c_71c0;

    const THREE_FLOAT: u32 = 0x0101_7718;

    const WORST_DISTANCE: u32 = 0x0104_e148;

    const ZERO_FLOAT: u32 = 0x0101_1d78;

    const SHAPE_A_SUPPORT: u32 = 0x00aa_1000;

    fn make_machine(e: &mut Engine) -> Ptr {
        e.map(0x0126_9000, 0x1000);
        let machine = alloc_ptr(e, 0x80);
        let m = machine.addr();
        store_vec4(e, m, [1.0, 0.0, 0.0, 0.0]);
        store_vec4(e, m + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec4(e, m + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec4(e, m + 0x30, [1.0, 2.0, 3.0, 0.0]);
        let shape_a = make_shape(e, SHAPE_A_SUPPORT, 0x0126_9000, 10.0);
        let shape_b = make_shape(e, SHAPE_B_SUPPORT, 0x0126_9100, 3.0);
        e.mem.set_u32(m + 0x54, shape_a);
        e.mem.set_u32(m + 0x58, shape_b);
        machine
    }

    fn make_recording_shape(
        e: &mut Engine,
        support: u32,
        vtable: u32,
        scale: f32,
        seen: Rc<RefCell<Vec<[f32; 4]>>>,
    ) -> u32 {
        e.put_vtable(vtable, &[0, support]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.register_double(support, move |e, a| {
            let direction = load_vec4(e, a[1]);
            seen.borrow_mut().push(direction);
            store_vec4(e, a[2], direction.map(|lane| lane * scale));
            Ret::default()
        });
        object
    }

    fn with_constants(e: &mut Engine) {
        e.map(0x010c_4000, 0x4000);
        e.map(0x0102_2000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(THREES + 4 * lane, 3.0);
            e.mem.set_f32(HALVES + 4 * lane, 0.5);
        }
        e.mem.set_f64(0x0102_29b8, 1.0 / 2_147_483_648.0);
    }

    const SHAPE_B_SUPPORT: u32 = 0x00aa_1100;

    fn make_shape(e: &mut Engine, support: u32, vtable: u32, scale: f32) -> u32 {
        e.put_vtable(vtable, &[0, support]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.register_double(support, move |e, a| {
            let direction = load_vec4(e, a[1]);
            store_vec4(e, a[2], direction.map(|lane| lane * scale));
            Ret::default()
        });
        object
    }

    pub(crate) fn load_vec4(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    #[test]
    fn matrix_factor_product_keeps_x87_nan_selection() {
        use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
        use engine_core::x87::{control_word, set_control_word};

        // GOG 00e61fb0. FLD quiets the first factor before FCHS flips its
        // sign. FMULP keeps the larger payload and prefers positive on a tie.
        for (first, last, expected) in [
            (0xffff_ffff, 0xffff_ffff, 0x7fff_ffff),
            (0xffff_ffd1, 0xffff_ffc9, 0x7fff_ffd1),
            (0x7f80_0123, 0x7fc0_0000, 0xffc0_0123),
            (0xffc0_0012, 0xffc0_0023, 0xffc0_0023),
            (0xffc0_0000, 0xff80_0123, 0xffc0_0123),
        ] {
            for word in [MAIN_THREAD, OTHER_THREADS] {
                let mut e = Engine::new_untyped_for_test();
                let triangle = alloc_ptr(&mut e, 0x30);
                let factors = alloc_ptr(&mut e, 0x20);
                let matrix = alloc_ptr(&mut e, 0x40);
                let normal = alloc_ptr(&mut e, 0x10);
                e.mem.write(triangle.addr(), &[0; 0x30]);
                e.mem.write(factors.addr(), &[0; 0x20]);
                e.mem.set_u32(factors.addr(), first);
                e.mem.set_u32(factors.addr() + 0x10, last);
                let saved = control_word();
                set_control_word(word);
                support_matrix::builds_the_matrix_and_the_normal(
                    &mut e, triangle, factors, matrix, normal,
                );
                set_control_word(saved);
                assert_eq!(e.mem.u32(matrix.addr() + 0x30), expected, "{word:#06x}");
            }
        }
    }

    #[test]
    fn builds_the_matrix_and_the_normal() {
        Diff::new(entry!(
            0x00e6_1fb0,
            support_matrix::builds_the_matrix_and_the_normal(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let at = alloc_ptr(e, 0x30);
            for (index, point) in [
                [1.0f32 + case.word(0) as f32, 0.0, 0.0],
                [0.0; 3],
                [0.0, 1.0, 0.0],
            ]
            .iter()
            .enumerate()
            {
                store_vec4(
                    e,
                    at.addr() + 0x10 * index as u32,
                    [point[0], point[1], point[2], 0.0],
                );
            }
            let factors = alloc_ptr(e, 0x20);
            for (index, value) in [1.0f32, 2.0, 3.0, 4.0, 5.0].iter().enumerate() {
                e.mem.set_f32(factors.addr() + 4 * index as u32, *value);
            }
            let matrix = alloc_ptr(e, 0x40);
            let normal = alloc_ptr(e, 0x10);
            args![at, factors, matrix, normal].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn searches_the_penetration_direction_by_halving_steps() {
        Diff::new(entry!(
            0x00e6_2740,
            support_matrix::searches_the_penetration_direction_by_halving_steps(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            with_constants(e);
            e.map(0x0126_8000, 0x1000);
            e.map(0x0104_e000, 0x1000);
            e.map(0x0106_d000, 0x1000);
            e.map(0x0101_6000, 0x2000);
            e.mem.set_f32(WORST_DISTANCE, -3.0e38);
            e.mem.set_f64(STEP_SCALE_DOUBLE, f64::from(0.99f32));
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f32(MINIMUM_STEP, 0.001);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            for (index, direction) in [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
                .iter()
                .enumerate()
            {
                store_vec4(
                    e,
                    START_DIRECTIONS + 0x10 * index as u32,
                    [direction[0], direction[1], direction[2], 0.0],
                );
            }
            let seen_a = Rc::new(RefCell::new(Vec::new()));
            let machine = make_machine(e);
            let m = machine.addr();
            let shape_a = make_recording_shape(
                e,
                SHAPE_A_SUPPORT,
                0x0126_9400,
                10.0 + case.word(0) as f32,
                Rc::clone(&seen_a),
            );
            let shape_b = e.mem.u32(m + 0x58);
            let out0 = alloc_ptr(e, 16);
            let out1 = alloc_ptr(e, 16);
            let out2 = alloc_ptr(e, 0x20);
            args![
                Ptr::<()>::new(shape_a),
                Ptr::<()>::new(shape_b),
                machine,
                out0,
                out1,
                out2
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_three_blocks_and_starts_the_machine() {
        Diff::new(entry!(
            0x00e6_3ba0,
            support_matrix::copies_the_three_blocks_and_starts_the_machine(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            for page in [0x0101_1000u32, 0x0101_6000, 0x0101_7000, 0x010e_d000] {
                if !e.mem.is_mapped(page) {
                    e.map(page, 0x1000);
                }
            }
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            const TETRA_TABLE: [(u32, u32, u32); 12] = [
                (0x00, 0xa0, 0x20),
                (0x80, 0xf0, 0x00),
                (0x40, 0x50, 0x00),
                (0x00, 0x00, 0x20),
                (0x40, 0xf0, 0x20),
                (0xc0, 0xa0, 0x00),
                (0x00, 0x50, 0x20),
                (0xc0, 0xf0, 0x10),
                (0x80, 0x00, 0x00),
                (0x40, 0x00, 0x10),
                (0x80, 0xa0, 0x10),
                (0xc0, 0x50, 0x10),
            ];
            for (i, &(v, f, ed)) in TETRA_TABLE.iter().enumerate() {
                let base = 0x010e_d0f0 + 12 * i as u32;
                e.mem.set_u32(base, v);
                e.mem.set_u32(base + 4, f);
                e.mem.set_u32(base + 8, ed);
            }
            let this = alloc_ptr(e, 0x1200);
            let t = this.addr();
            e.mem.set_u32(t + 0xc, 0xdead);
            e.mem.set_u32(t + 0x50, 0xdead);
            let block = |e: &mut Engine, base: f32| {
                let at = alloc_ptr(e, 0x40);
                for row in 0..4u32 {
                    store_vec4(e, at.addr() + 0x10 * row, [base + row as f32; 4]);
                }
                at
            };
            let (a, b, c) = (
                block(e, 10.0),
                block(e, 20.0),
                block(e, 30.0 + case.word(0) as f32),
            );
            args![this, a, b, c].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod constraint_pivots {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::constraint_pivots;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ADD_BODY: u32 = 0x00dd_04d0;

    const GET_CONSTRAINT_PIVOTS: u32 = 0x00e5_ad40;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_MOVE: u32 = 0x00d2_cc70;

    fn pivots(e: &mut Engine, answer: u32) {
        e.register_double(GET_CONSTRAINT_PIVOTS, move |e, a| {
            store_vec(e, a[1], [1.0; 4]);
            store_vec(e, a[2], [2.0; 4]);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    fn setup(e: &mut Engine, bodies: &[u32]) -> (u32, u32, u32) {
        let constraint = e.mem.alloc(0x30);
        e.mem.set_u32(constraint + 0x14, 0x1111);
        e.mem.set_u32(constraint + 0x18, 0x2222);
        let world = e.mem.alloc(0x50);
        let list = e.mem.alloc(4 * bodies.len() as u32 + 8);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *body);
        }
        e.mem.set_u32(world + 0x38, list);
        e.mem.set_u32(world + 0x3c, bodies.len() as u32);
        let target = e.mem.alloc(0x50);
        let data = e.mem.alloc(0x100);
        e.mem.set_u32(target + 0x18, data);
        e.mem.set_u32(target + 0x1c, 0);
        e.mem.set_u32(target + 0x20, 8);
        (constraint, world, target)
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn failed_pivots_return_one() {
        Diff::new(
            entry!(0x00e5_b8f0, constraint_pivots::failed_pivots_return_one(u32, u32, u32) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.register(MEM_MOVE, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            pivots(e, 1);
            let _calls = record(e, &[ADD_BODY]);
            let (constraint, world, target) = setup(e, &[0x1111 + case.word(0)]);
            args![constraint, world, target].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod wavelet_analysis {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::wavelet_analysis;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ANALYSE_FLAGS: u32 = 0x00e4_ead0;

    const ANALYSE_RANGES: u32 = 0x00e4_ebb0;

    const DISPLAY_REPORT: u32 = 0x00e4_e660;

    const FLOAT_TO_INT: u32 = 0x00ec_62c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RESERVE: u32 = 0x00c9_08c0;

    const EXE_WORDS: [(u32, &[u32]); 18] = [
        (0x0101_1588, &[0, 0x3fe0_0000, 0, 0x4000_0000]),
        (0x0101_1d78, &[0]),
        (0x0101_2068, &[0x3f80_0000]),
        (0x0101_6248, &[0x3f00_0000]),
        (0x0101_7718, &[0x4040_0000]),
        (0x0101_7d10, &[0x7fff_ffff; 4]),
        (0x0101_ffa0, &[0xa000_0000, 0x3fb9_9999]),
        (0x0106_b170, &[0xa000_0000, 0xbfb9_9999]),
        (0x0104_a494, &[0xc000_0000]),
        (0x0104_da48, &[0x7f7f_ffee, 0x3400_0000]),
        (0x0104_e148, &[0xff7f_ffee]),
        (0x0109_9378, &[0x4f80_0000]),
        (0x010c_9300, &[0, 0x3e80_0000]),
        (0x010c_7170, &[0x3f80_0000; 4]),
        (0x010c_71b0, &[0, 0, 0, 0x3f80_0000]),
        (0x010e_c620, &[0x4000_0000]),
        (0x011b_e718, &[0x0c04_0800, 0x0e06_0a02]),
        (0x0104_fd68, &[0xbe80_0000]),
    ];

    const FREE_DOUBLE: u32 = 0x0ff0_0010;

    #[derive(Default)]
    struct Seen {
        frees: Vec<[u32; 3]>,

        reserves: Vec<[u32; 4]>,

        blocks: Vec<u32>,

        analyses: Vec<Vec<u32>>,
        ranges: Vec<Vec<u32>>,

        reports: Vec<u32>,
    }

    fn block(
        e: &mut Engine,
        records: u32,
        tracks: u32,
        samples: u32,
        tolerances: [f32; 4],
        range_byte: u8,
    ) -> u32 {
        let block = e.mem.alloc(0x48);
        e.mem.set_u32(block, records);
        e.mem.set_u32(block + 4, tracks);
        e.mem.set_u32(block + 8, samples);
        for (index, tolerance) in tolerances.into_iter().enumerate() {
            let data = e.mem.alloc(4 * tracks + 4);
            for track in 0..tracks {
                e.mem.set_f32(data + 4 * track, tolerance);
            }
            e.mem.set_u32(block + 0xc + 0xc * index as u32, data);
        }
        let data = e.mem.alloc(tracks + 4);
        for track in 0..tracks {
            e.mem.set_u8(data + track, range_byte);
        }
        e.mem.set_u32(block + 0x3c, data);
        block
    }

    fn buffer(e: &mut Engine, values: &[f32]) -> u32 {
        let address = e.mem.alloc(4 * values.len() as u32 + 16);
        put_floats(e, address, values);
        address
    }

    fn put_record(
        e: &mut Engine,
        address: u32,
        translation: [f32; 3],
        rotation: [f32; 4],
        scale: [f32; 3],
    ) {
        store_vec(
            e,
            address,
            [translation[0], translation[1], translation[2], 0.0],
        );
        store_vec(e, address + 0x10, rotation);
        store_vec(e, address + 0x20, [scale[0], scale[1], scale[2], 1.0]);
    }

    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    fn matrix(e: &mut Engine, columns: u32, rows: &[&[f32]], thresholds: &[f32]) -> u32 {
        let matrix = e.mem.alloc(0x20);
        let cells = e.mem.alloc(4 * columns * rows.len() as u32 + 4);
        for (row, values) in rows.iter().enumerate() {
            put_floats(e, cells + 4 * columns * row as u32, values);
        }
        let limits = buffer(e, thresholds);
        e.mem.set_u32(matrix, cells);
        e.mem.set_u32(matrix + 4, columns);
        e.mem.set_u32(matrix + 0xc, limits);
        matrix
    }

    fn put_table_sources(e: &mut Engine) {
        let sources = [
            0x010e_c7f0u32,
            0x010e_c850,
            0x010e_c840,
            0x010e_c830,
            0x010e_c820,
            0x010e_c810,
            0x010e_c800,
            0x010e_c7b0,
            0x010e_c7e0,
            0x010e_c7d0,
            0x010e_c7c0,
            0x010e_c7a0,
            0x010e_c790,
        ];
        for (index, source) in sources.into_iter().enumerate() {
            store_vec(e, source, [index as f32 + 1.0; 4]);
        }
    }

    #[test]
    fn the_block_for_a_report_run_is_built_from_the_record() {
        Diff::new(entry!(
            0x00e5_0650,
            wavelet_analysis::the_block_for_a_report_run_is_built_from_the_record(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, words) in EXE_WORDS {
                for (index, word) in words.iter().enumerate() {
                    e.mem.set_u32(address + 4 * index as u32, *word);
                }
            }
            let seen = Rc::new(RefCell::new(Seen::default()));
            let scratch = e.mem.alloc(0x4000);
            let allocator = e.mem.alloc(0x10);
            e.put_vtable(0x0126_f000, &[0, 0, 0, 0, FREE_DOUBLE]);
            e.mem.set_u32(allocator, 0x0126_f000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, scratch);
            e.mem.set_u32(router.wrapping_add(0x10), allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(FREE_DOUBLE, move |_, a| {
                log.borrow_mut().frees.push([a[0], a[1], a[2]]);
                Ret::default()
            });

            let log = Rc::clone(&seen);
            e.register_double(RESERVE, move |e, a| {
                log.borrow_mut().reserves.push([a[0], a[1], a[2], a[3]]);
                let block = e.mem.alloc(a[2] * a[3]);
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                for byte in 0..size * a[3] {
                    let value = e.mem.u8(old + byte);
                    e.mem.set_u8(block + byte, value);
                }
                log.borrow_mut().blocks.push(block);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_FLAGS, move |e, a| {
                log.borrow_mut().analyses.push(a.to_vec());
                for (word, value) in [1u32, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[2] + 4 * word as u32, value);
                }
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_RANGES, move |_, a| {
                log.borrow_mut().ranges.push(a.to_vec());
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(DISPLAY_REPORT, move |_, a| {
                log.borrow_mut().reports.push(a[0]);
                Ret::default()
            });

            e.register_double(FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value as i32 as u32,
                    ..Ret::default()
                }
            });
            let source = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x30);
            put_record(e, records, [1.0, 2.0, 3.0], [0.0; 4], [1.0; 3]);
            e.mem.set_u32(source, records);
            e.mem.set_u32(source + 4, 1);
            e.mem.set_u32(source + 8, 1);

            e.mem.set_f32(source + 0xc, 0.1);
            e.mem.set_f32(source + 0x10, 0.0);
            e.mem.set_f32(source + 0x14, 2.0);
            e.mem.set_f32(source + 0x18, 0.1 + case.word(0) as f32);
            e.mem.set_u8(source + 0x1c, 0);
            let flags = e.mem.alloc(8);
            let out = buffer(e, &[-1.0; 5]);
            args![source, flags, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn column_ranges_set_flags_and_write_midpoints() {
        Diff::new(entry!(
            0x00e5_0920,
            wavelet_analysis::column_ranges_set_flags_and_write_midpoints(u32, u32, u32, u32, u8)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, words) in EXE_WORDS {
                for (index, word) in words.iter().enumerate() {
                    e.mem.set_u32(address + 4 * index as u32, *word);
                }
            }
            let seen = Rc::new(RefCell::new(Seen::default()));
            let scratch = e.mem.alloc(0x4000);
            let allocator = e.mem.alloc(0x10);
            e.put_vtable(0x0126_f000, &[0, 0, 0, 0, FREE_DOUBLE]);
            e.mem.set_u32(allocator, 0x0126_f000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, scratch);
            e.mem.set_u32(router.wrapping_add(0x10), allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(FREE_DOUBLE, move |_, a| {
                log.borrow_mut().frees.push([a[0], a[1], a[2]]);
                Ret::default()
            });

            let log = Rc::clone(&seen);
            e.register_double(RESERVE, move |e, a| {
                log.borrow_mut().reserves.push([a[0], a[1], a[2], a[3]]);
                let block = e.mem.alloc(a[2] * a[3]);
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                for byte in 0..size * a[3] {
                    let value = e.mem.u8(old + byte);
                    e.mem.set_u8(block + byte, value);
                }
                log.borrow_mut().blocks.push(block);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_FLAGS, move |e, a| {
                log.borrow_mut().analyses.push(a.to_vec());
                for (word, value) in [1u32, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[2] + 4 * word as u32, value);
                }
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_RANGES, move |_, a| {
                log.borrow_mut().ranges.push(a.to_vec());
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(DISPLAY_REPORT, move |_, a| {
                log.borrow_mut().reports.push(a[0]);
                Ret::default()
            });

            e.register_double(FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value as i32 as u32,
                    ..Ret::default()
                }
            });
            let matrix = matrix(
                e,
                2,
                &[&[1.0, 10.0], &[3.0, 14.0], &[2.0, 12.0]],
                &[1.5, 1.5],
            );
            let records = e.mem.alloc(0x30);
            let info = block(e, records, 0, 3, [0.0; 4], 0);
            let flags = e.mem.alloc(8);
            e.mem.set_u16(flags, 0x77);
            e.mem.set_u16(flags + 2, 0x77);
            let out = buffer(e, &[-1.0; 12]);
            args![info, matrix, flags, out, case.word(0).to_le_bytes()[0]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn first_lifting_step_adds_neighbour_sums_and_the_doubled_end() {
        Diff::new(entry!(
            0x00e5_0d90,
            wavelet_analysis::first_lifting_step_adds_neighbour_sums_and_the_doubled_end(
                f32, u32, u32, i32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, words) in EXE_WORDS {
                for (index, word) in words.iter().enumerate() {
                    e.mem.set_u32(address + 4 * index as u32, *word);
                }
            }
            let seen = Rc::new(RefCell::new(Seen::default()));
            let scratch = e.mem.alloc(0x4000);
            let allocator = e.mem.alloc(0x10);
            e.put_vtable(0x0126_f000, &[0, 0, 0, 0, FREE_DOUBLE]);
            e.mem.set_u32(allocator, 0x0126_f000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, scratch);
            e.mem.set_u32(router.wrapping_add(0x10), allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(FREE_DOUBLE, move |_, a| {
                log.borrow_mut().frees.push([a[0], a[1], a[2]]);
                Ret::default()
            });

            let log = Rc::clone(&seen);
            e.register_double(RESERVE, move |e, a| {
                log.borrow_mut().reserves.push([a[0], a[1], a[2], a[3]]);
                let block = e.mem.alloc(a[2] * a[3]);
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                for byte in 0..size * a[3] {
                    let value = e.mem.u8(old + byte);
                    e.mem.set_u8(block + byte, value);
                }
                log.borrow_mut().blocks.push(block);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_FLAGS, move |e, a| {
                log.borrow_mut().analyses.push(a.to_vec());
                for (word, value) in [1u32, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[2] + 4 * word as u32, value);
                }
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_RANGES, move |_, a| {
                log.borrow_mut().ranges.push(a.to_vec());
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(DISPLAY_REPORT, move |_, a| {
                log.borrow_mut().reports.push(a[0]);
                Ret::default()
            });

            e.register_double(FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value as i32 as u32,
                    ..Ret::default()
                }
            });

            let source = buffer(e, &[1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0]);
            let target = buffer(e, &[0.5; 7]);
            args![0.25f32 + case.word(0) as f32, source, target, 7i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn second_lifting_step_mirrors_the_first() {
        Diff::new(entry!(
            0x00e5_0e50,
            wavelet_analysis::second_lifting_step_mirrors_the_first(f32, u32, u32, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, words) in EXE_WORDS {
                for (index, word) in words.iter().enumerate() {
                    e.mem.set_u32(address + 4 * index as u32, *word);
                }
            }
            let seen = Rc::new(RefCell::new(Seen::default()));
            let scratch = e.mem.alloc(0x4000);
            let allocator = e.mem.alloc(0x10);
            e.put_vtable(0x0126_f000, &[0, 0, 0, 0, FREE_DOUBLE]);
            e.mem.set_u32(allocator, 0x0126_f000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, scratch);
            e.mem.set_u32(router.wrapping_add(0x10), allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(FREE_DOUBLE, move |_, a| {
                log.borrow_mut().frees.push([a[0], a[1], a[2]]);
                Ret::default()
            });

            let log = Rc::clone(&seen);
            e.register_double(RESERVE, move |e, a| {
                log.borrow_mut().reserves.push([a[0], a[1], a[2], a[3]]);
                let block = e.mem.alloc(a[2] * a[3]);
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                for byte in 0..size * a[3] {
                    let value = e.mem.u8(old + byte);
                    e.mem.set_u8(block + byte, value);
                }
                log.borrow_mut().blocks.push(block);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_FLAGS, move |e, a| {
                log.borrow_mut().analyses.push(a.to_vec());
                for (word, value) in [1u32, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[2] + 4 * word as u32, value);
                }
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_RANGES, move |_, a| {
                log.borrow_mut().ranges.push(a.to_vec());
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(DISPLAY_REPORT, move |_, a| {
                log.borrow_mut().reports.push(a[0]);
                Ret::default()
            });

            e.register_double(FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value as i32 as u32,
                    ..Ret::default()
                }
            });

            let source = buffer(e, &[1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0]);
            let target = buffer(e, &[0.5; 7]);
            args![0.25f32 + case.word(0) as f32, target, source, 7i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sort_orders_a_range_ascending() {
        Diff::new(entry!(
            0x00e5_0f10,
            wavelet_analysis::sort_orders_a_range_ascending(u32, i32, i32, u32)
        ))
        .family(&engine_typed::havok::HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let values = [
                5.0,
                -1.0 + case.word(0) as f32,
                3.5,
                3.5,
                0.0,
                9.0,
                -7.0,
                2.0,
                2.0,
                1.0,
                8.0,
            ];
            let array = buffer(e, &values);
            args![array, 0i32, 10i32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn forward_transform_of_eight_sums_the_rows() {
        Diff::new(entry!(
            0x00e5_1140,
            wavelet_analysis::forward_transform_of_eight_sums_the_rows(u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, words) in EXE_WORDS {
                for (index, word) in words.iter().enumerate() {
                    e.mem.set_u32(address + 4 * index as u32, *word);
                }
            }
            let seen = Rc::new(RefCell::new(Seen::default()));
            let scratch = e.mem.alloc(0x4000);
            let allocator = e.mem.alloc(0x10);
            e.put_vtable(0x0126_f000, &[0, 0, 0, 0, FREE_DOUBLE]);
            e.mem.set_u32(allocator, 0x0126_f000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, scratch);
            e.mem.set_u32(router.wrapping_add(0x10), allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(FREE_DOUBLE, move |_, a| {
                log.borrow_mut().frees.push([a[0], a[1], a[2]]);
                Ret::default()
            });

            let log = Rc::clone(&seen);
            e.register_double(RESERVE, move |e, a| {
                log.borrow_mut().reserves.push([a[0], a[1], a[2], a[3]]);
                let block = e.mem.alloc(a[2] * a[3]);
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                for byte in 0..size * a[3] {
                    let value = e.mem.u8(old + byte);
                    e.mem.set_u8(block + byte, value);
                }
                log.borrow_mut().blocks.push(block);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_FLAGS, move |e, a| {
                log.borrow_mut().analyses.push(a.to_vec());
                for (word, value) in [1u32, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[2] + 4 * word as u32, value);
                }
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_RANGES, move |_, a| {
                log.borrow_mut().ranges.push(a.to_vec());
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(DISPLAY_REPORT, move |_, a| {
                log.borrow_mut().reports.push(a[0]);
                Ret::default()
            });

            e.register_double(FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value as i32 as u32,
                    ..Ret::default()
                }
            });

            put_table_sources(e);
            let data = buffer(
                e,
                &[1.0 + case.word(0) as f32, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            );
            args![data, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn small_values_are_zeroed_level_by_level() {
        Diff::new(entry!(
            0x00e5_1390,
            wavelet_analysis::small_values_are_zeroed_level_by_level(u32, u32, f32, u8)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, words) in EXE_WORDS {
                for (index, word) in words.iter().enumerate() {
                    e.mem.set_u32(address + 4 * index as u32, *word);
                }
            }
            let seen = Rc::new(RefCell::new(Seen::default()));
            let scratch = e.mem.alloc(0x4000);
            let allocator = e.mem.alloc(0x10);
            e.put_vtable(0x0126_f000, &[0, 0, 0, 0, FREE_DOUBLE]);
            e.mem.set_u32(allocator, 0x0126_f000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, scratch);
            e.mem.set_u32(router.wrapping_add(0x10), allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(FREE_DOUBLE, move |_, a| {
                log.borrow_mut().frees.push([a[0], a[1], a[2]]);
                Ret::default()
            });

            let log = Rc::clone(&seen);
            e.register_double(RESERVE, move |e, a| {
                log.borrow_mut().reserves.push([a[0], a[1], a[2], a[3]]);
                let block = e.mem.alloc(a[2] * a[3]);
                let old = e.mem.u32(a[1]);
                let size = e.mem.u32(a[1] + 4);
                for byte in 0..size * a[3] {
                    let value = e.mem.u8(old + byte);
                    e.mem.set_u8(block + byte, value);
                }
                log.borrow_mut().blocks.push(block);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_FLAGS, move |e, a| {
                log.borrow_mut().analyses.push(a.to_vec());
                for (word, value) in [1u32, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[2] + 4 * word as u32, value);
                }
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(ANALYSE_RANGES, move |_, a| {
                log.borrow_mut().ranges.push(a.to_vec());
                Ret::default()
            });
            let log = Rc::clone(&seen);
            e.register_double(DISPLAY_REPORT, move |_, a| {
                log.borrow_mut().reports.push(a[0]);
                Ret::default()
            });

            e.register_double(FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    eax: value as i32 as u32,
                    ..Ret::default()
                }
            });

            let data = buffer(e, &[0.5, 0.1, 0.2, 3.0]);
            args![data, 4u32, 0.25f32 + case.word(0) as f32, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod matrix_inverse {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::matrix_inverse;
    use engine_typed::havok::HAVOK;
    #[test]
    fn invert_two_by_two() {
        Diff::new(entry!(
            0x00e5_9340,
            matrix_inverse::invert_two_by_two(u32, u32, u32, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let ok = e.mem.alloc(4);
            let matrix = e.mem.alloc(16);
            let inverse = e.mem.alloc(16);
            e.mem.set_f32(matrix, 5.0);
            e.mem.set_f32(matrix + 4, 2.0);
            e.mem.set_f32(matrix + 8, 3.0);
            e.mem.set_f32(matrix + 12, 4.0);
            args![ok, matrix, inverse, 0.01f32 + case.word(0) as f32 * 100.0].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod array_copy {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::array_copy;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RESERVE: u32 = 0x00c9_08c0;

    const STRING_ASSIGN: u32 = 0x00cb_0c30;

    const STRING_CONSTRUCTOR: u32 = 0x00cb_0a60;

    const STRING_COPY_CONSTRUCTOR: u32 = 0x00cb_0bd0;

    const STRING_DESTRUCTOR: u32 = 0x00cb_0c00;

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn source(e: &mut Engine, floats: &[u32]) -> u32 {
        let source = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * floats.len() as u32 + 8);
        for (index, bits) in floats.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *bits);
        }
        e.mem.set_u32(source + 4, data);
        e.mem.set_u32(source + 8, floats.len() as u32);
        source
    }

    #[test]
    fn copy_constructor_reserves_and_constructs_every_element() {
        Diff::new(entry!(0x00e4_e420, array_copy::copy_constructor_reserves_and_constructs_every_element(Ptr, u32) -> u32)).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0010_0000);
                e.map(0x0126_0000, 0x0000_1000);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });
                e.mem.set_u32(0x0126_0010, 0x4444);
                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                for address in [
                    STRING_CONSTRUCTOR,
                    STRING_COPY_CONSTRUCTOR,
                    STRING_DESTRUCTOR,
                    STRING_ASSIGN,
                ] {
                    let log = Rc::clone(&calls);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let log = Rc::clone(&calls);
                e.register_double(RESERVE, move |e, a| {
                    log.borrow_mut().push((RESERVE, a.to_vec()));
                    let data = e.mem.alloc(8 * a[2] + 8);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let floats = [0x3f80_0000, 0x7f80_0001 + case.word(0), 0x4000_0000];
                let other = source(e, &floats);
                let this = e.mem.alloc(0x20);
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod paired_rows {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::geometry_support::paired_rows;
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
    fn paired_rows_solve() {
        Diff::new(entry!(0x00e5_9a40, paired_rows::solve(u32, u32, u32, u32)))
            .local_at(0x00e5_9340, 0, 0)
            .local_at(0x00e5_9340, 1, 16)
            .local_at(0x00e5_9340, 2, 0)
            .allow_nan_payloads()
            .max_calls(2000)
            .control_words(&[0x007f, 0x027f])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, case| {
                let enabled = case.word(0) != 0;
                let [a, b, c, d, u, v, _, _] = buffers(e);
                e.mem.set_f64(0x0101_1588, 0.5);
                e.mem.set_f64(0x0101_2070, 1.0);
                e.mem.set_f64(0x0102_90b0, 0.25);
                e.mem.set_f64(0x010c_9300, f64::from(f32::EPSILON));
                e.mem.set_f64(0x0103_2980, f64::from(1e-4f32));
                e.mem.set_f32(0x0101_41cc, 1e-4);
                e.mem.set_f32(0x0105_6528, 1.1);
                e.mem.set_f32(0x010e_c9e8, -1.1);
                e.mem.set_f32(a, 0.25);
                e.mem.set_f32(a + 4, 4.);
                for (p, body) in [(c, u), (c + 96, v)] {
                    e.mem.set_u8(p + 80, 1);
                    e.mem.set_u32(p + 48, body);
                    e.mem.set_u32(p + 52, body);
                    e.mem.set_f32(p + 16, 1.);
                    e.mem.set_f32(p + 36, 1.);
                    e.mem.set_f32(p + 56, 1.);
                    e.mem.set_f32(p + 68, 1.);
                    values(e, body + 48, &[1.; 4]);
                }
                e.mem.set_f32(c + 224, 0.125);
                values(e, c + 256, &[1.; 4]);
                e.mem.set_f32(b + 100, 1.);
                e.mem.set_f32(b + 200, 1.);
                if case.word(0) >= 2 {
                    e.mem.set_f32(c + 224, 0.);
                    e.mem.set_f32(c + 192, 1.);
                }
                match case.word(0) {
                    // The first impulse (d + 16): the inverse mass 0.5 times 0.125 is 0.0625.
                    2 => {
                        for p in [c, c + 96] {
                            e.mem.set_u8(p + 80, 0);
                        }
                        e.mem.set_f32(d, 0.125);
                    }
                    // 0.5 * 2.4 + 0.025 * 2.4 is 3fa147af at 53 bits (rounding each product to a
                    // float gives 3fa147ae) and 3fa147ae at 24.
                    3 => {
                        e.mem.set_f32(a, 0.025);
                        e.mem.set_f32(a + 4, 40.);
                        for p in [c, c + 96] {
                            e.mem.set_u8(p + 80, 0);
                            e.mem.set_f32(p + 68, 64.);
                            values(e, p + 16, &[0.8, 0., 0.6, 0.]);
                        }
                        e.mem.set_f32(c + 72, 2.4);
                        e.mem.set_f32(d, 2.4);
                    }
                    // With the flag at p + 80 set, half the slip at d + 24 is held back, and at most
                    // what the friction allows.
                    4 => e.mem.set_f32(d + 24, 0.5),
                    5 => e.mem.set_f32(d + 24, -4.),
                    _ => {}
                }
                e.register_double(0x00ec_6040, |_, a| Ret {
                    st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
                    ..Ret::default()
                });
                e.register_double(0x00df_22f0, move |e, a| {
                    e.mem.set_u8(a[0], u8::from(enabled));
                    Ret::default()
                });
                args![a, b, c, d].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod primitive_indices {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::primitive_indices;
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

    fn array(e: &mut Engine, p: u32, len: u32) {
        e.mem.set_u32(p, p + 64);
        e.mem.set_u32(p + 4, len);
        e.mem.set_u32(p + 8, 0x8000_0080);
    }

    fn router(e: &mut Engine) {
        let r = e.mem.alloc(64);
        let scratch = e.mem.alloc(8192);
        e.mem.set_u32(r, scratch);
        e.register_double(0x00c8_5750, move |_, _| r.into_ret());
    }

    fn register_reserve_and_memcpy(e: &mut Engine) {
        e.register_double(0x00c9_08c0, |e, a| {
            let (array, wanted, width) = (a[1], a[2], a[3]);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            let data = e.mem.alloc(wanted.wrapping_mul(width) + 16);
            let bytes = e.mem.bytes(old, size.wrapping_mul(width));
            e.mem.write(data, &bytes);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, wanted);
            Ret::default()
        });
        e.register_double(0x00cb_1260, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }

    #[test]
    fn primitive_indices_consecutive() {
        Diff::new(entry!(
            0x00e6_0e40,
            primitive_indices::consecutive(i32, i32, i32, Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let [a, b, _, _, _, _, _, _] = buffers(e);
            router(e);
            register_reserve_and_memcpy(e);
            e.mem.write(b, &[0x6b; 0x100]);
            array(e, b, 1);
            for k in 0..6 {
                e.mem.set_u32(a + 4 * k, 3 + k);
            }
            e.mem.set_u8(a + 20, 0);
            match case.word(0) {
                0 | 1 => args![4i32, 5i32, 7i32 + case.word(0) as i32, b].to_vec(),
                2 => args![3i32, 5i32, 0xfffe_i32, b].to_vec(),
                3 => args![5i32, 5i32, 7i32, b].to_vec(),
                _ => {
                    e.mem.set_u32(b + 8, 4);
                    args![4i32, 6i32, 7i32, b].to_vec()
                }
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn primitive_indices_words() {
        Diff::new(entry!(
            0x00e6_0f50,
            primitive_indices::append_word_indices(i32, Ptr, i32, i32, Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let [a, b, _, _, _, _, _, _] = buffers(e);
            router(e);
            register_reserve_and_memcpy(e);
            e.mem.write(b, &[0x6b; 0x100]);
            array(e, b, 1);
            for k in 0..6 {
                e.mem.set_u32(a + 4 * k, 3 + k);
            }
            e.mem.set_u8(a + 20, 0);
            match case.word(0) {
                0 | 1 => args![4i32, a, 5i32, 7i32 + case.word(0) as i32, b].to_vec(),
                2 => args![3i32, a, 4i32, 0i32, b].to_vec(),
                3 => args![3i32, a, 4i32, 9i32, b].to_vec(),
                _ => args![5i32, a, 5i32, 7i32, b].to_vec(),
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn primitive_indices_shorts() {
        Diff::new(entry!(
            0x00e6_1090,
            primitive_indices::shorts(i32, Ptr, i32, i32, Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let [a, b, _, _, _, _, _, _] = buffers(e);
            router(e);
            register_reserve_and_memcpy(e);
            e.mem.write(b, &[0x6b; 0x100]);
            array(e, b, 1);
            for k in 0..6 {
                e.mem.set_u32(a + 4 * k, 3 + k);
            }
            e.mem.set_u8(a + 20, 0);
            match case.word(0) {
                0 | 1 => args![4i32, a, 5i32, 7i32 + case.word(0) as i32, b].to_vec(),
                2 => args![3i32, a, 4i32, 0i32, b].to_vec(),
                3 => args![3i32, a, 4i32, 9i32, b].to_vec(),
                _ => args![5i32, a, 5i32, 7i32, b].to_vec(),
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn primitive_indices_primitive() {
        Diff::new(entry!(0x00e6_1280, primitive_indices::primitive(Ptr, Ptr)))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let [a, b, _, _, _, _, _, _] = buffers(e);
                router(e);
                array(e, b, 1);
                for k in 0..6 {
                    e.mem.set_u32(a + 4 * k, 3 + k + case.word(0));
                }
                e.mem.set_u8(a + 20, 0);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn primitive_indices_triangle_count() {
        Diff::new(entry!(0x00e6_13f0,primitive_indices::triangle_count(Ptr) ->i32))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                let [a, b, c, _, _, _, _, _] = buffers(e);
                e.mem.set_u32(a + 12, b);
                e.mem.set_u32(a + 16, case.word(0));
                e.mem.set_u32(b, c);
                e.mem.set_u32(b + 4, c + 32);
                e.register_double(0x00e6_73f0, |_, _| 3u32.into_ret());
                e.register_double(0x00e6_7420, |_, _| Ret::default());
                args![a].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn primitive_indices_triangle() {
        Diff::new(entry!(
            0x00e6_1420,
            primitive_indices::triangle(Ptr, u32, u32, u32, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[1, 3, 4, 6])])
        .setup(|e, case| {
            let [a, b, c, d, u, v, _, _] = buffers(e);
            e.mem.set_u32(a + 12, b);
            e.mem.set_u32(a + 16, 2);
            e.mem.set_u32(b, c);
            e.mem.set_u32(b + 4, c + 32);
            e.register_double(0x00e6_73f0, |_, _| 3u32.into_ret());
            e.register_double(0x00e6_7420, |_, _| Ret::default());
            args![a, case.word(0), d, u, v].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod chain_root {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::chain_root;
    use engine_typed::havok::HAVOK;
    fn answering_object(e: &mut Engine, slot_address: u32, value: u32) -> u32 {
        e.register_double(slot_address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
        e.put_vtable(slot_address + 0x1000, &[0, 0, 0, 0, slot_address]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, slot_address + 0x1000);
        object
    }

    fn node(e: &mut Engine, parent: u32, value: u32) -> u32 {
        let node = e.mem.alloc(0x30);
        e.mem.set_u32(node + 0xc, parent);
        e.mem.set_u32(node + 0x1c, value);
        node
    }

    fn selective_filter(e: &mut Engine, a: u32, b: u32) -> u32 {
        let this = e.mem.alloc(0xd0) + 0x20;
        e.mem.set_u32(this + 0x34 + 4 * a, 1 << b);
        this
    }

    #[test]
    fn two_object_thunk_replaces_minus_one_by_the_chain_root() {
        Diff::new(entry!(
        0x00e4_8ae0,
        chain_root::two_object_thunk_replaces_minus_one_by_the_chain_root(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let out = e.mem.alloc(8);
                let base = selective_filter(e, 3, 2);
                let root = node(e, 0, 3);
                let leaf = node(e, root, 9);
                let other_root = node(e, 0, 2);
                let other_leaf = node(e, other_root, 8);
                let minus_one = answering_object(e, 0x0ff0_0300, u32::MAX);
                let _plain = answering_object(e, 0x0ff0_0400, 2);

                let _words = args![
                    base + 0xc,
                    out,
                    0u32,
                    leaf,
                    other_leaf,
                    minus_one,
                    minus_one,
                    1u32,
                    2u32
                ];

                let seven = answering_object(e, 0x0ff0_0500, 7);
                args![
                    base + 0xc,
                    out,
                    0u32,
                    leaf,
                    other_leaf,
                    minus_one,
                    seven,
                    1u32,
                    2u32 + case.word(0)
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_direction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::support_direction;
    use engine_typed::havok::HAVOK;
    const HALVES: u32 = 0x010c_71d0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREES: u32 = 0x010c_71c0;

    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }

    fn make_machine(e: &mut Engine) -> Ptr {
        e.map(0x0126_9000, 0x1000);
        let machine = alloc_ptr(e, 0x80);
        let m = machine.addr();
        store_vec4(e, m, [1.0, 0.0, 0.0, 0.0]);
        store_vec4(e, m + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec4(e, m + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec4(e, m + 0x30, [1.0, 2.0, 3.0, 0.0]);
        let shape_a = make_shape(e, SHAPE_A_SUPPORT, 0x0126_9000, 10.0);
        let shape_b = make_shape(e, SHAPE_B_SUPPORT, 0x0126_9100, 3.0);
        e.mem.set_u32(m + 0x54, shape_a);
        e.mem.set_u32(m + 0x58, shape_b);
        machine
    }

    fn put_vec4(e: &mut Engine, values: [f32; 4]) -> Ptr {
        let at = alloc_ptr(e, 16);
        store_vec4(e, at.addr(), values);
        at
    }

    fn with_constants(e: &mut Engine) {
        e.map(0x010c_4000, 0x4000);
        e.map(0x0102_2000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(THREES + 4 * lane, 3.0);
            e.mem.set_f32(HALVES + 4 * lane, 0.5);
        }
        e.mem.set_f64(0x0102_29b8, 1.0 / 2_147_483_648.0);
    }

    const SHAPE_A_SUPPORT: u32 = 0x00aa_1000;

    const SHAPE_B_SUPPORT: u32 = 0x00aa_1100;

    fn make_shape(e: &mut Engine, support: u32, vtable: u32, scale: f32) -> u32 {
        e.put_vtable(vtable, &[0, support]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.register_double(support, move |e, a| {
            let direction = load_vec4(e, a[1]);
            store_vec4(e, a[2], direction.map(|lane| lane * scale));
            Ret::default()
        });
        object
    }

    pub(crate) fn load_vec4(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    fn vec_at(e: &Engine, at: u32) -> [f32; 4] {
        load_vec4(e, at)
    }

    #[test]
    fn updates_the_best_direction_only_when_it_is_farther() {
        Diff::new(entry!(
            0x00e6_25c0,
            support_direction::updates_the_best_direction_only_when_it_is_farther(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (limit, _expect_update) =
                [(-100.0f32, true), (1000.0, false)][case.word(0) as usize];

            with_constants(e);
            let machine = make_machine(e);
            let m = machine.addr();
            let shape_a = e.mem.u32(m + 0x54);
            let shape_b = e.mem.u32(m + 0x58);
            let direction = put_vec4(e, [1.0, 0.5, 0.0, 0.0]);
            let out = alloc_ptr(e, 0x40);
            e.mem.set_f32(out.addr() + 0x3c, limit);
            e.mem.set_f32(out.addr() + 0x30, 9.0);
            args![
                Ptr::<()>::new(shape_a),
                machine,
                direction,
                Ptr::<()>::new(shape_b),
                out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn keeps_the_farther_support_point() {
        Diff::new(entry!(
            0x00e6_2c60,
            support_direction::keeps_the_farther_support_point(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (origin_x, _expect_copy) =
                [(-100.0f32, true), (100.0, false)][case.word(0) as usize];

            with_constants(e);
            let machine = make_machine(e);
            let direction = put_vec4(e, [1.0, 0.0, 0.0, 0.0]);
            let origin = put_vec4(e, [origin_x, 0.0, 0.0, 0.0]);
            let best = alloc_ptr(e, 16);
            let vertex = alloc_ptr(e, 0x40);
            {
                let offset = 0x30u32;
                e.mem.set_u32(vertex.addr() + offset, 0x7777);
            }

            let near = alloc_ptr(e, 0x30);
            e.call(0x00e6_2b20, &args![machine, direction, near]);
            let near_point = vec_at(e, near.addr());
            let negated = put_vec4(e, [-1.0, -0.0, -0.0, -0.0]);
            let far = alloc_ptr(e, 0x30);
            e.call(0x00e6_2b20, &args![machine, negated, far]);
            let far_point = vec_at(e, far.addr());
            let _d1 = near_point[0] - origin_x;
            let _d2 = -(far_point[0] - origin_x);
            args![machine, best, direction, origin, vertex].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod byte_unpack {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::byte_unpack;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RESERVE_MORE: u32 = 0x00c9_0940;

    const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    #[test]
    fn bytes_move_into_the_low_byte_of_each_word() {
        Diff::new(entry!(
            0x00e4_84a0,
            byte_unpack::bytes_move_into_the_low_byte_of_each_word(Ptr, u32)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x20);
            let other = e.mem.alloc(0x40);
            let block = e.mem.alloc(0x20);
            e.mem.write(this, &[0x6b; 0x20]);
            e.mem.write(other, &[0x6b; 0x40]);
            let variant = case.word(0);
            e.mem
                .set_u8(block + 2, 0x11 + (variant & 1).to_le_bytes()[0]);
            e.mem.set_u8(block + 5, 0x22);
            let words = e.mem.alloc(8);
            put_u32s(e, words, &[(0, (2 << 8) | 0xaa), (4, (5 << 8) | 0xbb)]);
            let count = if variant == 2 { 0 } else { 2 };
            put_u32s(e, this, &[(0xc, words), (0x10, count)]);
            e.mem.set_u32(other + 0x20, block);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn membership_and_bit_tests_write_bytes() {
        Diff::new(entry!(
        0x00e4_8510,
        byte_unpack::membership_and_bit_tests_write_bytes(Ptr, u32, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[6, 9, 7, 0])])
        .setup(|e, c| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x40);
            let array = e.mem.alloc(8);
            let data = e.mem.alloc(16);
            for (index, value) in [5u32, 6, 7].iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, *value);
            }
            let size = if c.word(0) == 0 { 0 } else { 3 };
            put_u32s(e, array, &[(0, data), (4, size)]);
            e.mem.set_u32(this + 0x10, array);
            let out = e.mem.alloc(8);
            e.mem.write(out, &[0x6b; 8]);
            args![this, out, c.word(0), 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn appending_shifts_the_value_and_grows_a_full_array() {
        Diff::new(entry!(
            0x00e4_8580,
            byte_unpack::appending_shifts_the_value_and_grows_a_full_array(Ptr, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });
            e.mem.set_u32(0x0126_0010, 0x4444);
            let grown: Calls = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&grown);
            e.register_double(RESERVE_MORE, move |e, a| {
                log.borrow_mut().push((RESERVE_MORE, a.to_vec()));
                let data = e.mem.alloc(64);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 16);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            e.mem.write(this, &[0x6b; 0x20]);
            let data = e.mem.alloc(16);
            if case.word(0) == 2 {
                put_u32s(e, this + 4, &[(0, data), (4, 4), (8, 0x8000_0004)]);
                args![this, 0x5u32].to_vec()
            } else {
                put_u32s(e, this + 4, &[(0, data), (4, 1), (8, 4)]);
                e.mem.set_u32(data, 0x1234);
                args![this, 0x77u32 + case.word(0)].to_vec()
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructors_store_their_tables() {
        Diff::new(entry!(0x00e4_89b0, byte_unpack::constructors_store_their_tables(Ptr) -> u32))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let _calls = record(e, &[BASE_CONSTRUCTOR]);
                let this = e.mem.alloc(0xc0);
                for word in 0..48u32 {
                    e.mem.set_u32(this + 4 * word, 0x1111_1111 + case.word(0));
                }
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod array_insert {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::array_insert;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_MOVE: u32 = 0x00d2_cc70;

    const RESERVE: u32 = 0x00c9_08c0;

    const COLLECT_VERTEX_POSITIONS: u32 = 0x00e6_1480;

    const APPEND_GEOMETRY: u32 = 0x00e6_1530;

    const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;

    const INSERT_TRIANGLES: u32 = 0x00e4_ae00;

    const INSERT_VERTICES: u32 = 0x00d5_a4c0;

    fn array16(e: &mut Engine, size: u32, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(16 * capacity.max(size) + 16);
        for element in 0..size {
            for word in 0..4 {
                e.mem
                    .set_u32(data + 16 * element + 4 * word, element * 10 + word + 1);
            }
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    fn mem_move(e: &mut Engine) {
        e.register(MEM_MOVE, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn geometry_double(e: &mut Engine) -> Calls {
        let calls = record(e, &[GEOMETRY_DESTRUCTOR]);
        let log = Rc::clone(&calls);
        e.register_double(APPEND_GEOMETRY, move |e, a| {
            log.borrow_mut().push((APPEND_GEOMETRY, a.to_vec()));
            let vertices = e.mem.alloc(16);
            let triangles = e.mem.alloc(16);
            for (offset, value) in [(0u32, 0u32), (4, 1), (8, 2), (12, 7)] {
                e.mem.set_u32(triangles + offset, value);
            }
            e.mem.set_u32(a[1], vertices);
            e.mem.set_u32(a[1] + 4, 1);
            e.mem.set_u32(a[1] + 0xc, triangles);
            e.mem.set_u32(a[1] + 0x10, 1);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(INSERT_VERTICES, move |_, a| {
            log.borrow_mut().push((INSERT_VERTICES, a.to_vec()));
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(INSERT_TRIANGLES, move |e, a| {
            let words: Vec<u32> = (0..4).map(|word| e.mem.u32(a[3] + 4 * word)).collect();
            let mut seen = a.to_vec();
            seen.extend(words);
            log.borrow_mut().push((INSERT_TRIANGLES, seen));
            Ret::default()
        });
        calls
    }

    fn scene(e: &mut Engine, keys: &[u32]) -> u32 {
        let this = e.mem.alloc(0x20);
        let list = e.mem.alloc(4 * keys.len() as u32 + 4);
        for (index, key) in keys.iter().enumerate() {
            let section = e.mem.alloc(0x30);
            e.mem.set_u32(section + 0x18, *key);
            e.mem.set_u32(list + 4 * index as u32, section);
        }
        e.mem.set_u32(this + 8, list);
        e.mem.set_u32(this + 0xc, keys.len() as u32);
        this
    }

    #[test]
    fn insert_shifts_the_tail_and_copies_the_new_elements() {
        Diff::new(entry!(
            0x00e4_aaa0,
            array_insert::insert_shifts_the_tail_and_copies_the_new_elements(
                Ptr, u32, i32, i32, u32, i32
            )
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });
            e.mem.set_u32(0x0126_0010, 0x4444);

            mem_move(e);
            e.register_double(RESERVE, |e, a| {
                let data = e.mem.alloc(16 * a[2] + 16);
                let old = e.mem.u32(a[1]);
                let bytes = e.mem.bytes(old, 48);
                e.mem.write(data, &bytes);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            match case.word(0) {
                0 | 1 => {
                    let array = array16(e, 3, 8);
                    let items = array16(e, 2, 2);
                    let new_items = e.mem.u32(items);
                    args![
                        array,
                        0x99u32,
                        1i32 - case.word(0) as i32,
                        0i32,
                        new_items,
                        2i32
                    ]
                    .to_vec()
                }
                2 => {
                    let array = array16(e, 3, 3);
                    let items = array16(e, 3, 3);
                    let new_items = e.mem.u32(items);
                    args![array, 0x99u32, 1i32, 1i32, new_items, 3i32].to_vec()
                }
                _ => {
                    let array = array16(e, 3, 3);
                    args![array, 0x99u32, 0i32, 1i32, 0u32, 0i32].to_vec()
                }
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn every_section_gets_the_collect_call_with_the_argument() {
        Diff::new(entry!(
            0x00e4_ab50,
            array_insert::every_section_gets_the_collect_call_with_the_argument(Ptr, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });
            e.mem.set_u32(0x0126_0010, 0x4444);

            let _calls = record(e, &[COLLECT_VERTEX_POSITIONS]);
            let this = e.mem.alloc(0x20);
            e.mem.write(this, &[0x6b; 0x20]);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 0x1000);
            e.mem.set_u32(list + 4, 0x2000);
            e.mem.set_u32(this + 8, list);
            let variant = case.word(0);
            e.mem.set_u32(this + 0xc, if variant == 2 { 0 } else { 2 });
            args![this, 0x77u32 + (variant & 1)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn geometry_is_appended_with_the_vertex_offset_and_section_ids() {
        Diff::new(entry!(
            0x00e4_ab80,
            array_insert::geometry_is_appended_with_the_vertex_offset_and_section_ids(
                Ptr, u32, u32
            )
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.register_double(0x00c9_0940, |e, a| {
                let data = e.mem.alloc(32);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });

            let _calls = geometry_double(e);
            let target = e.mem.alloc(0x20);
            e.mem.set_u32(target + 4, 10);
            e.mem.set_u32(target + 0x10, 3);
            match case.word(0) {
                0 | 1 => {
                    let this = scene(e, &[50, 60]);
                    let ids = e.mem.alloc(12);
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(ids, data);
                    e.mem.set_u32(ids + 8, 4);
                    e.mem.set_u32(data, 60 + case.word(0));
                    e.mem.set_u32(ids + 4, 1);
                    args![this, target, ids].to_vec()
                }
                2 => {
                    let this = scene(e, &[50]);
                    args![this, target, 0u32].to_vec()
                }
                3 => {
                    let this = scene(e, &[]);
                    args![this, target, 0u32].to_vec()
                }
                _ => {
                    let this = scene(e, &[50]);
                    let ids = e.mem.alloc(12);
                    args![this, target, ids].to_vec()
                }
            }
        })
        .run()
        .assert_same();
    }
}
mod record_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::record_arrays;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn array(e: &mut Engine, at: u32, capacity: u32, element_size: u32) {
        let data = e.mem.alloc(capacity * element_size + 8);
        put_u32s(e, at, &[(0, data), (4, 0), (8, capacity)]);
    }

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    #[test]
    fn record_is_appended_to_both_arrays() {
        Diff::new(entry!(
            0x00e4_8df0,
            record_arrays::record_is_appended_to_both_arrays(Ptr, u32, i32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });
            e.register_double(0x00c9_0940, |e, a| {
                let data = e.mem.alloc(64);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 16);
                Ret::default()
            });

            let this = e.mem.alloc(0x40);
            e.mem.write(this, &[0x6b; 0x40]);
            let items = e.mem.alloc(16);
            for (index, value) in [0x1_0007u32, 0x2_0008, 0x3_0009].iter().enumerate() {
                e.mem.set_u32(items + 4 * index as u32, *value);
            }
            let count = match case.word(0) {
                0 => 3i32,
                1 => 2,
                2 => 0,
                _ => 1,
            };
            let (cap1, cap2) = if case.word(0) == 3 { (0, 0) } else { (4, 8) };
            array(e, this + 0x14, cap1, 1);
            array(e, this + 8, cap2, 2);
            args![this, items, count].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod pair_acceptors {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::pair_acceptors;
    use std::cell::RefCell;
    use std::rc::Rc;
    type RecordedAnswers = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RANGE_DIVISOR: u32 = 0x0102_17d0;

    const RANGE_MAXIMUM_START: u32 = 0x0104_e148;

    const RANGE_MINIMUM_START: u32 = 0x0104_da48;

    fn acceptors(
        e: &mut Engine,
        offsets: [u32; 4],
        answers: &[u8],
    ) -> (u32, Vec<u32>, RecordedAnswers) {
        let [array_offset, count_offset, interface_offset, slot_offset] = offsets;
        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0200, move |e, a| {
            let answer = e.mem.u8(a[0] - interface_offset + 0x60);
            log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1])));
            e.mem.set_u8(a[1], answer);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let mut slots = vec![0u32; slot_offset as usize / 4 + 1];
        slots[slot_offset as usize / 4] = 0x0ff0_0200;
        e.put_vtable(0x0126_0900, &slots);
        let this = e.mem.alloc(0x80);
        let list = e.mem.alloc(4 * answers.len() as u32 + 4);
        let mut objects = Vec::new();
        for (index, answer) in answers.iter().enumerate() {
            let object = e.mem.alloc(0x80);
            e.mem.set_u32(object + interface_offset, 0x0126_0900);
            e.mem.set_u8(object + 0x60, *answer);
            e.mem.set_u32(list + 4 * index as u32, object);
            objects.push(object);
        }
        e.mem.set_u32(this + array_offset, list);
        e.mem.set_u32(this + count_offset, answers.len() as u32);
        (this, objects, calls)
    }

    fn out_byte(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(8);
        e.mem.set_u8(out, 0xee);
        out
    }

    #[test]
    fn two_word_acceptor_asks_last_first_and_stops_at_a_refusal() {
        Diff::new(entry!(
        0x00e4_9bc0,
        pair_acceptors::two_word_acceptor_asks_last_first_and_stops_at_a_refusal(Ptr, u32, u32, u32) -> u32
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let (this, _objects, _calls) = acceptors(e, [0x28, 0x2c, 8, 4], &[1, 0, 1]);
                let out = out_byte(e);
                args![this, out, 0x11u32, 0x22u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn wider_acceptors_pass_all_their_words() {
        Diff::new(entry!(
        0x00e4_9c20,
        pair_acceptors::wider_acceptors_pass_all_their_words(Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let out = out_byte(e);
                let (this, _objects, _calls) = acceptors(e, [0x24, 0x28, 0xc, 4], &[1, 1]);
                args![this, out, 2u32, 3u32, 4u32, 5u32, 6u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod transform_path {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::transform_path;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_TRANSFORM: u32 = 0x00de_8e50;

    const FIND_PATH: u32 = 0x00e3_ed00;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn node(e: &mut Engine, count: u32) -> u32 {
        let node = e.mem.alloc(0x30);
        let transforms = e.mem.alloc(0x40 * count);
        for index in 0..count {
            e.mem.set_u32(transforms + 0x40 * index, index + 1);
        }
        e.mem.set_u32(node + 0x1c, transforms);
        e.mem.set_u32(node + 0x20, count);
        node
    }

    fn path_double(e: &mut Engine, nodes: Vec<u32>, answer: u32) {
        e.register_double(FIND_PATH, move |e, a| {
            let array = a[2];
            let data = e.mem.u32(array);
            for (index, node) in nodes.iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, *node);
            }
            e.mem.set_u32(array + 4, nodes.len() as u32);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn found_path_applies_the_clamped_transforms_in_order() {
        Diff::new(entry!(
        0x00e4_a5a0,
        transform_path::found_path_applies_the_clamped_transforms_in_order(Ptr, u32, u32, i32) -> u32
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });
                e.mem.set_u32(0x0126_0010, 0x0126_0100);
                e.mem.set_u32(0x0126_0100, 0x0126_0200);
                e.put_vtable(0x0126_0200, &[0, 0, 0, 0, 0x0ff0_0010]);

                let _applied = record(e, &[APPLY_TRANSFORM]);
                let first = node(e, 3);
                let second = node(e, 1);
                path_double(e, vec![first, second], 0);
                let this = e.mem.alloc(0x20);
                let out = e.mem.alloc(0x40);
                for word in 0..16u32 {
                    e.mem.set_u32(out + 4 * word, 0xffff_ffff);
                }
                args![this, 0x77u32 + case.word(0), out, 1i32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod polygon_mask {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::polygon_mask;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const BUILD_SHAPE_OBJECT: u32 = 0x00e6_07c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn owner(e: &mut Engine) -> u32 {
        let owner = e.mem.alloc(0x40);
        let numbers = e.mem.alloc(8);
        put_u32s(e, numbers, &[(0, 0), (4, 4)]);
        let words = e.mem.alloc(0x40);

        put_u32s(e, words, &[(0, 2), (4, 5), (8, 6), (0xc, 0b10101)]);

        put_u32s(e, words, &[(0x10, 1), (0x14, 7), (0x18, 0b111)]);
        let extra = e.mem.alloc(16);
        put_u32s(e, extra, &[(0, 8), (4, 9)]);
        put_u32s(
            e,
            owner,
            &[
                (8, words),
                (0x14, numbers),
                (0x18, 2),
                (0x20, extra),
                (0x24, 2),
            ],
        );
        owner
    }

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    fn shape_builder(e: &mut Engine) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(BUILD_SHAPE_OBJECT, move |_, a| {
            log.borrow_mut().push((BUILD_SHAPE_OBJECT, a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        calls
    }

    fn source_object(e: &mut Engine) -> (u32, Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0014, move |e, a| {
            log.borrow_mut().push((0x14, a.to_vec()));
            let triangle = e.mem.alloc(0x60);
            for vertex in 0..3u32 {
                store_vec(
                    e,
                    triangle + 0x20 + 16 * vertex,
                    [(a[1] * 10 + vertex) as f32; 4],
                );
            }
            Ret {
                eax: triangle,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0010, move |_, a| {
            log.borrow_mut().push((0x10, a.to_vec()));
            Ret {
                eax: a[1] + 100,
                ..Ret::default()
            }
        });
        e.put_vtable(0x0126_0400, &[0, 0, 0, 0, 0x0ff0_0010, 0x0ff0_0014]);
        let source = e.mem.alloc(0x40);
        e.mem.set_u32(source + 0x10, 0x0126_0400);
        (source, calls)
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn polygon_entry_keeps_the_vertices_with_set_bits() {
        Diff::new(entry!(
        0x00e4_9120,
        polygon_mask::polygon_entry_keeps_the_vertices_with_set_bits(Ptr, u32, u32) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });

            let _built = shape_builder(e);
            let (source, _calls) = source_object(e);
            let owner = owner(e);
            let this = e.mem.alloc(0x40);
            put_u32s(
                e,
                this,
                &[
                    (8, owner),
                    (0xc, source),
                    (0x10, (0.5f32 + case.word(0) as f32).to_bits()),
                ],
            );
            let buffer = e.mem.alloc(0x200);
            args![this, 0u32, buffer].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod adjusted_thunks {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::adjusted_thunks;
    use engine_typed::havok::HAVOK;
    fn answering_object(e: &mut Engine, slot_address: u32, value: u32) -> u32 {
        e.register_double(slot_address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
        e.put_vtable(slot_address + 0x1000, &[0, 0, 0, 0, slot_address]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, slot_address + 0x1000);
        object
    }

    fn selective_filter(e: &mut Engine, a: u32, b: u32) -> u32 {
        let this = e.mem.alloc(0xd0) + 0x20;
        e.mem.set_u32(this + 0x34 + 4 * a, 1 << b);
        this
    }

    fn chain_setup(e: &mut Engine, kind: u32, flags: u32, wanted: u32) -> ChainSetup {
        let table = e.mem.alloc(0x200);
        e.mem.set_u32(table + 0x110 + 4 * kind, flags);
        let table_owner = e.mem.alloc(8);
        e.mem.set_u32(table_owner, table);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0xc, kind);
        let link = node(e, 0, 5);
        e.mem.set_u32(link, object);
        let start = node(e, link, 7);
        e.mem.set_u32(start + 4, 0x321);
        ChainSetup {
            base: selective_filter(e, wanted, 2),
            table_owner,
            start,
            out: e.mem.alloc(8),
        }
    }

    fn node(e: &mut Engine, parent: u32, value: u32) -> u32 {
        let node = e.mem.alloc(0x30);
        e.mem.set_u32(node + 0xc, parent);
        e.mem.set_u32(node + 0x1c, value);
        node
    }

    struct ChainSetup {
        base: u32,
        table_owner: u32,
        start: u32,
        out: u32,
    }

    #[test]
    fn minus_one_answer_uses_the_fallback_root() {
        Diff::new(entry!(
        0x00e4_8b90,
        adjusted_thunks::minus_one_answer_uses_the_fallback_root(Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let setup = chain_setup(e, 1, 0, 5);
                let fallback = node(e, 0, 2);
                let object = answering_object(e, 0x0ff0_0090, u32::MAX - case.word(0));
                args![
                    setup.base + 0xc,
                    setup.out,
                    setup.table_owner,
                    setup.start,
                    fallback,
                    object,
                    0u32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod simplex_search {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::geometry_support::simplex_search;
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

    fn simplex_fixture(e: &mut Engine, size: u32) -> [u32; 3] {
        let [machine, out, code, points, first, second, shape_a, shape_b] = buffers(e);
        for offset in [0, 20, 40, 48] {
            e.mem.set_f32(machine + offset, 1.);
        }
        for (offset, ptr) in [
            (84, shape_a),
            (88, shape_b),
            (96, first),
            (100, second),
            (104, points),
            (108, size),
        ] {
            e.mem.set_u32(machine + offset, ptr);
        }
        e.mem.set_f32(machine + 80, 0.001);
        e.mem.set_u32(machine + 92, 19);
        e.mem.set_u32(code, 0xffff_ffff);
        for off in [0, 20, 40] {
            e.mem.set_f32(points + off, 1.);
        }
        for i in 0..3 {
            e.mem.set_u32(0x010c_4c10 + 4 * i, u32::MAX);
        }
        values(e, 0x010c_71c0, &[3.; 4]);
        values(e, 0x010c_71d0, &[0.5; 4]);
        values(e, 0x010c_7200, &[f32::EPSILON; 4]);
        values(e, 0x010e_c7f0, &[1.; 4]);
        for (shape, slot, x) in [(shape_a, 0x0200_0010, 1.), (shape_b, 0x0200_0020, 0.)] {
            e.mem.set_u32(shape, shape + 16);
            e.mem.set_u32(shape + 20, slot);
            e.register_double(slot, move |e, a| {
                values(e, a[2], &[x, 0., 0., 0.]);
                Ret::default()
            });
        }
        [machine, out, code]
    }

    #[test]
    fn simplex_search_grow() {
        Diff::new(entry!(0x00e6_2d30,simplex_search::grow(Ptr, Ptr, Ptr) ->u32))
            .family(&HAVOK)
            .stack_bytes(16)
            .control_words(&[0x007f, 0x027f])
            .inputs(&[Input::Of(&[0, 4, 5, 6])])
            .setup(|e, case| {
                if case.word(0) != 6 {
                    return simplex_fixture(e, case.word(0)).to_vec();
                }
                let args = simplex_fixture(e, 4);
                let points = e.mem.u32(args[0] + 104);
                values(e, points + 32, &[0., 0., 0., 0., 0., 0., 1.02, 0.]);
                e.mem.set_u32(args[0] + 80, 0x3f85_2bd3);
                e.mem.set_f32(args[0] + 64, 10.);
                args.to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn simplex_search_search() {
        Diff::new(entry!(0x00e6_3770,simplex_search::search(Ptr, Ptr) ->u32))
            .family(&HAVOK)
            .stack_bytes(16)
            .inputs(&[Input::Of(&[0, 5])])
            .setup(|e, case| simplex_fixture(e, case.word(0))[..2].to_vec())
            .run()
            .assert_same();
    }
}
mod random_sample {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::geometry_support::random_sample;
    use engine_typed::havok::HAVOK;
    #[test]
    fn returns_seed_and_scaled_sample() {
        Diff::new(entry!(0x00e6_2ac0, random_sample::advance_sample(u32) -> Ret))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1, 0x1234_5678, 0x8000_0000, u32::MAX])])
            .setup(|e, c| {
                e.map(0x0102_2000, 0x1000);
                e.mem.set_f64(0x0102_29b8, 1.0 / 2147483648.0);
                vec![c.word(0)]
            })
            .run()
            .assert_same();
    }
}
mod pack_nibbles {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::pack_nibbles;
    use engine_typed::havok::HAVOK;
    #[test]
    fn pack_nibbles() {
        Diff::new(entry!(0x00e5_20b0, pack_nibbles::pack_nibbles(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                let values = e.mem.alloc(16);
                let out = e.mem.alloc(4);
                e.mem.set_f32(values, 0.25 + case.word(0) as f32);
                e.mem.set_f32(values + 4, -0.75);
                e.mem.set_f32(values + 8, 0.125);
                e.mem.set_f32(values + 12, 0.5);
                e.mem.set_f64(0x010a_5798, -7.0);
                args![values, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn pack_quaternion() {
        Diff::new(entry!(0x00e5_2190, pack_nibbles::pack_quaternion(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                let values = e.mem.alloc(16);
                let out = e.mem.alloc(4);
                e.mem.set_f32(values, 0.25 + case.word(0) as f32);
                e.mem.set_f32(values + 4, -0.75);
                e.mem.set_f32(values + 8, 0.125);
                e.mem.set_f32(values + 12, 0.5);
                e.mem.set_u32(0x0126_ef8c, 1);
                e.mem.set_f32(0x0126_ef88, 63.0);
                for i in 0..4 {
                    e.mem.set_u32(0x0101_7d10 + i * 4, 0x7fff_ffff);
                }
                args![values, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod word_acceptors {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::word_acceptors;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RANGE_DIVISOR: u32 = 0x0102_17d0;

    const RANGE_MAXIMUM_START: u32 = 0x0104_e148;

    const RANGE_MINIMUM_START: u32 = 0x0104_da48;

    type AcceptorCalls = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;

    fn acceptors(
        e: &mut Engine,
        offsets: [u32; 4],
        answers: &[u8],
    ) -> (u32, Vec<u32>, AcceptorCalls) {
        let [array_offset, count_offset, interface_offset, slot_offset] = offsets;
        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0200, move |e, a| {
            let answer = e.mem.u8(a[0] - interface_offset + 0x60);
            log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1])));
            e.mem.set_u8(a[1], answer);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let mut slots = vec![0u32; slot_offset as usize / 4 + 1];
        slots[slot_offset as usize / 4] = 0x0ff0_0200;
        e.put_vtable(0x0126_0900, &slots);
        let this = e.mem.alloc(0x80);
        let list = e.mem.alloc(4 * answers.len() as u32 + 4);
        let mut objects = Vec::new();
        for (index, answer) in answers.iter().enumerate() {
            let object = e.mem.alloc(0x80);
            e.mem.set_u32(object + interface_offset, 0x0126_0900);
            e.mem.set_u8(object + 0x60, *answer);
            e.mem.set_u32(list + 4 * index as u32, object);
            objects.push(object);
        }
        e.mem.set_u32(this + array_offset, list);
        e.mem.set_u32(this + count_offset, answers.len() as u32);
        (this, objects, calls)
    }

    fn out_byte(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(8);
        e.mem.set_u8(out, 0xee);
        out
    }

    #[test]
    fn wider_acceptors_pass_all_their_words() {
        Diff::new(entry!(0x00e4_9c90, word_acceptors::wider_acceptors_pass_all_their_words(Ptr, u32, u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let out = out_byte(e);
                let (this, objects, calls) = acceptors(e, [0x24, 0x28, 0xc, 4], &[1, 1]);
                e.call(0x00e4_9c20, &args![this, out, 2u32, 3u32, 4u32, 5u32, 6u32]);
                assert_eq!(e.mem.u8(out), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5, 6]);
                assert_eq!(calls.borrow()[0].0[0], objects[1] + 0xc);
                assert_eq!(calls.borrow()[0].1, 6);
                let (this2, _, _calls) = acceptors(e, [0x20, 0x24, 0x10, 0], &[1, 0]);
                args![this2, out, 2u32, 3u32, 4u32, 5u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn wider_acceptors_pass_all_their_words_ov2() {
        Diff::new(entry!(0x00e4_9cf0, word_acceptors::wider_acceptors_pass_all_their_words_ov2(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let out = out_byte(e);
                let (this, objects, calls) = acceptors(e, [0x24, 0x28, 0xc, 4], &[1, 1]);
                e.call(0x00e4_9c20, &args![this, out, 2u32, 3u32, 4u32, 5u32, 6u32]);
                assert_eq!(e.mem.u8(out), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5, 6]);
                assert_eq!(calls.borrow()[0].0[0], objects[1] + 0xc);
                assert_eq!(calls.borrow()[0].1, 6);
                let (this2, _, calls) = acceptors(e, [0x20, 0x24, 0x10, 0], &[1, 0]);
                e.call(0x00e4_9c90, &args![this2, out, 2u32, 3u32, 4u32, 5u32]);
                assert_eq!(e.mem.u8(out), 0);
                assert_eq!(calls.borrow().len(), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5]);
                assert_eq!(calls.borrow()[0].1, 5);
                let (this3, _, _calls) = acceptors(e, [0x24, 0x28, 0xc, 0], &[1, 1, 1]);
                args![this3, out, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn wider_acceptors_pass_all_their_words_ov3() {
        Diff::new(entry!(0x00e4_9d60, word_acceptors::wider_acceptors_pass_all_their_words_ov3(Ptr, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let out = out_byte(e);
                let (this, objects, calls) = acceptors(e, [0x24, 0x28, 0xc, 4], &[1, 1]);
                e.call(0x00e4_9c20, &args![this, out, 2u32, 3u32, 4u32, 5u32, 6u32]);
                assert_eq!(e.mem.u8(out), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5, 6]);
                assert_eq!(calls.borrow()[0].0[0], objects[1] + 0xc);
                assert_eq!(calls.borrow()[0].1, 6);
                let (this2, _, calls) = acceptors(e, [0x20, 0x24, 0x10, 0], &[1, 0]);
                e.call(0x00e4_9c90, &args![this2, out, 2u32, 3u32, 4u32, 5u32]);
                assert_eq!(e.mem.u8(out), 0);
                assert_eq!(calls.borrow().len(), 1);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5]);
                assert_eq!(calls.borrow()[0].1, 5);
                let (this3, _, calls) = acceptors(e, [0x24, 0x28, 0xc, 0], &[1, 1, 1]);
                e.call(
                    0x00e4_9cf0,
                    &args![this3, out, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32],
                );
                assert_eq!(e.mem.u8(out), 1);
                assert_eq!(calls.borrow().len(), 3);
                assert_eq!(&calls.borrow()[0].0[2..], &[2, 3, 4, 5, 6, 7, 8]);
                assert_eq!(calls.borrow()[0].1, 8);
                let (this4, _, _calls) = acceptors(e, [0x1c, 0x20, 0x14, 4], &[1, 0]);
                args![this4, out, 9u32, 10u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod track_analysis {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::track_analysis;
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
    fn track_analysis_analyze() {
        Diff::new(entry!(
            0x00e4_f910,
            track_analysis::analyze(u32, u32, u32, u8)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let [a, b, c, d, _, v, _, _] = buffers(e);
            router(e);
            for i in 0..4 {
                e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
            }
            e.mem.set_f32(0x010e_c620, 2.);
            e.mem.set_f64(0x0101_ffa0, f64::from(0.1f32));
            e.mem.set_f64(0x0106_b170, f64::from(-0.1f32));
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_1590, 2.);
            e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
            e.mem.set_u32(0x0104_e148, 0xff7f_ffee);
            e.mem.set_f32(0x0101_2068, 1.);
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.);
            e.mem.set_f32(0x0104_da4c, f32::EPSILON);
            e.mem.set_f64(0x010c_9300, f64::from(f32::EPSILON));
            e.mem.set_u32(0x011b_e718, 0x0c04_0800);
            e.mem.set_u32(0x011b_e71c, 0x0e06_0a02);
            e.mem.set_u32(0x011b_e720, 0x0d05_0901);
            e.mem.set_u32(0x011b_e724, 0x0f07_0b03);
            e.mem.set_u32(a, d);
            e.mem.set_u32(a + 4, 1);
            e.mem.set_u32(a + 8, 1);
            values(e, d, &[1., 2., 3., 0., 0., 0., 0., 1., 1., 1., 1., 0.]);
            for k in [12, 24, 36, 48, 60] {
                e.mem.set_u32(a + k, v + k);
                e.mem.set_f32(v + k, 0.1);
            }
            e.mem.set_f32(v + 24, 0.);
            e.mem.set_f32(v + 36, 2. + case.word(0) as f32);
            if case.word(0) == 2 {
                e.mem.set_u32(a + 4, 2);
                e.mem.set_u32(a + 8, 2);
                for (index, x) in (0..).zip([100., 1., f32::NAN, 2.]) {
                    values(
                        e,
                        d + index * 48,
                        &[x, 0., 0., 0., 0., 0., 0., 1., 1., 1., 1., 0.],
                    );
                }
                e.mem.set_f32(v + 28, 0.6);
                e.mem.set_f32(v + 40, 0.1);
                e.mem.set_f32(v + 52, 0.1);
            }
            if case.word(0) == 3 {
                // The sum's squared length is 407fd377 with x paired with z and y with w
                // (00e4fcf1), 407fd378 with x and y: the first rotation word out is 3ea2f2b3.
                e.mem.set_u32(a + 8, 2);
                e.mem.set_f32(v + 36, 0.1);
                e.mem.set_u32(v + 60, 0);
                for (index, w, square) in [(0, 9., 149f32), (1, 10., 168.)] {
                    let [x, z, w] = [4., 6., w].map(|q| q / square.sqrt());
                    values(
                        e,
                        d + index * 48,
                        &[0., 0., 0., 0., x, x, z, w, 1., 1., 1., 0.],
                    );
                }
            }
            if case.word(0) == 4 {
                // In the sign test (00e4fb9e), x and z cancel and y leaves -2^-28.
                // Pairing x with y first loses y, so the rotation is added instead.
                let s = std::f32::consts::FRAC_1_SQRT_2;
                e.mem.set_u32(a + 8, 2);
                e.mem.set_f32(v + 36, 0.5);
                e.mem.set_u32(v + 60, 0);
                values(e, d + 16, &[0.5; 4]);
                values(e, d + 48, &[1., 2., 3., 0., s, -f32::EPSILON / 16., -s, 0.]);
                values(e, d + 80, &[1., 1., 1., 0.]);
            }
            values(e, 0x010c_7170, &[1.; 4]);
            e.mem.set_f32(0x010c_71bc, 1.);
            args![a, b, c, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod triangle_features {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::triangle_features;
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
    fn triangle_features_barycentric() {
        Diff::new(entry!(
            0x00e6_1a10,
            triangle_features::barycentric(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let [a, b, c, d, u, _, _, _] = buffers(e);
            values(e, a, &[0.25 + case.word(0) as f32, 0.5, 0.]);
            values(e, b, &[1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
            e.mem.set_f32(c + 4, 1.);
            e.mem.set_f32(d + 8, 1.);
            args![a, b, c, d, u].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn triangle_features_reciprocal_gram() {
        Diff::new(entry!(
            0x00e6_1d30,
            triangle_features::reciprocal_gram(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let [a, b, c, d, u, _, _, _] = buffers(e);
            values(e, a, &[0.25, 0.5, 0.]);
            values(
                e,
                b,
                &[
                    1. + case.word(0) as f32,
                    0.,
                    0.,
                    0.,
                    0.,
                    1.,
                    0.,
                    0.,
                    0.,
                    0.,
                    1.,
                ],
            );
            e.mem.set_f32(c + 4, 1.);
            e.mem.set_f32(d + 8, 1.);
            args![b, u].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn triangle_features_closest_feature() {
        Diff::new(
            entry!(0x00e6_2100,triangle_features::closest_feature(Ptr, Ptr, Ptr, Ptr, Ptr) ->u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let [a, b, c, d, u, _, _, _] = buffers(e);
            values(e, a, &[0.25 + case.word(0) as f32, 0.5, 0.]);
            values(e, b, &[1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
            e.mem.set_f32(c + 4, 1.);
            e.mem.set_f32(d + 8, 1.);
            args![a, b, c, d, u].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod plane_clip {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::plane_clip;
    use engine_typed::havok::HAVOK;
    const EPSILON_0109A3A0: u32 = 0x0109_a3a0;

    #[test]
    fn clip_against_plane() {
        Diff::new(entry!(0x00e6_3af0, plane_clip::clip_against_plane(Ptr, Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let z: f32 = 2.0 + case.word(0) as f32;
                let low: f32 = 0.0;
                let high: f32 = 5.0;

                e.map(0x0109_a000, 0x1000);
                e.mem.set_f64(EPSILON_0109A3A0, 1.0e-7);
                let origin = e.mem.alloc(16);
                let this = e.mem.alloc(0x20);
                e.mem.set_f32(this + 8, 1.0);
                e.mem.set_u32(this + 0x10, origin);
                let point = e.mem.alloc(16);
                e.mem.set_f32(point + 8, z);
                let interval = e.mem.alloc(8);
                e.mem.set_f32(interval, low);
                e.mem.set_f32(interval + 4, high);
                args![
                    Ptr::<()>::new(this),
                    Ptr::<()>::new(point),
                    Ptr::<()>::new(interval),
                    Ptr::<()>::new(interval + 4)
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod constraint_step {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::constraint_step;
    use engine_typed::havok::HAVOK;
    const X87_SQRT: u32 = 0x00ec_6040;

    const EXE_WORDS: [(u32, &[u32]); 10] = [
        (0x0101_1588, &[0, 0x3fe0_0000]),
        (0x0101_2060, &[0, 0]),
        (0x0101_2070, &[0, 0x3ff0_0000]),
        (0x0101_41cc, &[0x38d1_b717]),
        (0x0103_2980, &[0xe000_0000, 0x3f1a_36e2]),
        (0x0102_90b0, &[0, 0x3fd0_0000]),
        (0x010c_9300, &[0, 0x3e80_0000]),
        (0x0104_da4c, &[0x3400_0000]),
        (0x0105_6528, &[0x3f8c_cccd]),
        (0x010e_c9e8, &[0xbf8c_cccd]),
    ];

    #[test]
    fn advance_constraint() {
        Diff::new(entry!(
            0x00e5_9700,
            constraint_step::advance_constraint(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, words) in EXE_WORDS {
                for (index, word) in words.iter().enumerate() {
                    e.mem.set_u32(address + 4 * index as u32, *word);
                }
            }
            e.register_double(X87_SQRT, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
                ..Ret::default()
            });

            let table = e.mem.alloc(0x50);
            let state = e.mem.alloc(0xb0);
            let out = e.mem.alloc(0x30);

            let (x, y, scale) = match c.word(0) {
                0 => (0.25, 0., 1.),
                1 => (2., 1., 1.),
                2 => (0.8, 0.9, 1.),
                3 => (-1., 1., 0.1),
                _ => (1., 0., 1.),
            };
            for i in 0..16u16 {
                e.mem
                    .set_f32(table + 4 * u32::from(i), 0.3 + 0.07 * f32::from(i) * scale);
            }
            e.mem.set_f32(table + 64, 1.5 * scale);
            e.mem.set_f32(table + 68, 0.75 * scale);
            for (off, value) in [
                (0x94, x),
                (0x90, y),
                (0x84, 1.),
                (0x80, 1.),
                (0x8c, 2.),
                (0x88, 0.5),
                (0x7c, 1.),
                (0x74, 1.),
                (0x60, 0.25),
                (0x68, 0.5),
                (0x98, 3.),
            ] {
                e.mem.set_f32(state + off, value);
            }
            args![table, state, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bounds_list {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::bounds_list;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const BUILD_FROM_AABB: u32 = 0x00e5_d040;

    type BuildCalls = Rc<RefCell<Vec<(Vec<u32>, [f32; 8], u32)>>>;

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    fn resolver(e: &mut Engine) -> (u32, Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        let current = Rc::new(RefCell::new(0u32));
        let remember = Rc::clone(&current);
        e.put_vtable(0x0126_0000, &[0, 0, 0, 0, 0, 0x0ff0_0014]);
        e.put_vtable(0x0126_0100, &[0, 0, 0, 0, 0, 0, 0, 0x0ff0_001c]);
        let query = e.mem.alloc(8);
        e.mem.set_u32(query, 0x0126_0100);
        e.register_double(0x0ff0_0014, move |_, a| {
            *remember.borrow_mut() = a[1];
            log.borrow_mut().push((0x14, a.to_vec()));
            Ret {
                eax: query,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_001c, move |e, a| {
            log.borrow_mut().push((0x1c, a.to_vec()));
            let item = *current.borrow() as f32;
            store_vec(e, a[3], [item - 1.0; 4]);
            store_vec(e, a[3] + 0x10, [item + 1.0; 4]);
            Ret::default()
        });
        let resolver = e.mem.alloc(8);
        e.mem.set_u32(resolver, 0x0126_0000);
        (resolver, calls)
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    fn mesh_owner(e: &mut Engine, with_user_data: bool) -> u32 {
        let this = e.mem.alloc(0x50);
        let mesh = e.mem.alloc(0x40);
        let vertices = e.mem.alloc(0x80);
        for vertex in 0..8u32 {
            store_vec(e, vertices + 16 * vertex, [vertex as f32; 4]);
        }
        let records = e.mem.alloc(0x20);
        for (index, value) in [0u16, 1, 2, 3, 4, 5, 6, 7].iter().enumerate() {
            e.mem.set_u16(records + 2 * index as u32, *value);
        }
        put_u32s(
            e,
            mesh,
            &[
                (0, vertices),
                (4, 16),
                (0xc, records),
                (0x14, 8),
                (0x18, 1),
                (0x34, 1),
            ],
        );
        let user_data = e.mem.alloc(16);
        e.mem.set_u16(user_data + 4, 0x4242);
        e.mem.set_u32(this + 0x24, mesh);
        if with_user_data {
            e.mem.set_u32(this + 0x30, user_data);
            e.mem.set_u32(this + 0x34, 1);
        }
        store_vec(e, this + 0x10, [2.0; 4]);
        e.mem.set_u8(this + 0x3c, 9);
        e.mem.set_f32(this + 0x40, 0.5);
        this
    }

    #[test]
    fn constructor_merges_the_boxes_of_the_listed_objects() {
        Diff::new(entry!(0x00e4_85d0, bounds_list::constructor_merges_the_boxes_of_the_listed_objects(Ptr, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let (resolver, _calls) = resolver(e);
                let built: BuildCalls = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&built);
                e.register_double(BUILD_FROM_AABB, move |e, a| {
                    let mut lanes = [0.0; 8];
                    for (lane, value) in lanes.iter_mut().enumerate() {
                        *value = e.mem.f32(a[1] + 4 * lane as u32);
                    }
                    log.borrow_mut()
                        .push((a.to_vec(), lanes, e.mem.u32(a[2] + 0x10)));
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                let data = e.mem.alloc(16);
                for (index, item) in [10u32, 30, 20].iter().enumerate() {
                    e.mem.set_u32(data + 4 * index as u32, *item);
                }
                let list = e.mem.alloc(8);
                put_u32s(e, list, &[(0, data), (4, 3)]);
                args![this, 0x55u32 + case.word(0), resolver, list].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_triangle_answers_the_buffer() {
        Diff::new(
            entry!(0x00e4_8cb0, bounds_list::the_triangle_answers_the_buffer(Ptr, u32, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = mesh_owner(e, true);
            let out = e.mem.alloc(0x80);

            args![this, 1u32 - case.word(0), out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod frame_offsets {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::frame_offsets;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ADD_BODY: u32 = 0x00dd_04d0;

    const COMBINE_VECTORS: u32 = 0x00c7_4ac0;

    const PASS_VECTORS: u32 = 0x00d5_3d30;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    fn body(e: &mut Engine, framed: bool, offset: i8) -> u32 {
        let body = e.mem.alloc(0x40);
        if framed {
            e.mem.set_u8(body + 0x28, 1);
            e.mem.set_i8(body + 0x20, offset);
        }
        body
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));

                if address == SET_TRANSFORMED_INVERSE_POS || address == COMBINE_VECTORS {
                    store_vec(e, a[0], [a[1] as f32, 0.0, 0.0, 0.0]);
                }
                Ret::default()
            });
        }
        calls
    }

    fn world(e: &mut Engine, bodies: &[u32]) -> u32 {
        let world = e.mem.alloc(0x50);
        let list = e.mem.alloc(4 * bodies.len() as u32 + 4);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *body);
        }
        e.mem.set_u32(world + 0x38, list);
        e.mem.set_u32(world + 0x3c, bodies.len() as u32);
        e.mem.set_u32(world + 0xc, 0x5555);
        world
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const PASS_VECTORS_AND_OBJECTS: u32 = 0x00e3_b850;

    #[test]
    fn frames_follow_the_flag_and_the_signed_offset() {
        Diff::new(entry!(
            0x00e5_b3a0,
            frame_offsets::frames_follow_the_flag_and_the_signed_offset(u32, u32, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let _calls = record(e, &[SET_TRANSFORMED_INVERSE_POS, PASS_VECTORS, ADD_BODY]);
            let variant = case.word(0);
            let (last, other) = if variant == 2 {
                (body(e, true, -8), body(e, true, 0x10))
            } else {
                (body(e, true, 8), body(e, false, 0))
            };
            let world = world(e, &[0x1111, last]);
            args![world, other, 0x4000u32 + (variant & 1)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_extended_version_also_combines_the_frames() {
        Diff::new(entry!(
            0x00e5_b440,
            frame_offsets::the_extended_version_also_combines_the_frames(
                u32, u32, u32, u32, u32, u32
            )
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let _calls = record(
                e,
                &[
                    SET_TRANSFORMED_INVERSE_POS,
                    COMBINE_VECTORS,
                    PASS_VECTORS_AND_OBJECTS,
                    ADD_BODY,
                ],
            );
            let variant = case.word(0);
            let (last, other) = if variant == 2 {
                (body(e, false, 0), body(e, true, -4))
            } else {
                (body(e, true, 0), body(e, true, 4))
            };
            let world = world(e, &[last]);
            args![
                world,
                other,
                0x4000u32,
                0xa1u32,
                0xa2u32,
                0xa3u32 + (variant & 1)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod edge_lengths {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::edge_lengths;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const HALVES: u32 = 0x010c_71d0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREES: u32 = 0x010c_71c0;

    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }

    fn with_constants(e: &mut Engine) {
        e.map(0x010c_4000, 0x4000);
        e.map(0x0102_2000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(THREES + 4 * lane, 3.0);
            e.mem.set_f32(HALVES + 4 * lane, 0.5);
        }
        e.mem.set_f64(0x0102_29b8, 1.0 / 2_147_483_648.0);
    }

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    #[test]
    fn gives_inverse_edge_lengths_and_the_normal_length() {
        Diff::new(entry!(
            0x00e6_1e70,
            edge_lengths::gives_inverse_edge_lengths_and_the_normal_length(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            with_constants(e);
            let at = alloc_ptr(e, 0x30);
            for (index, point) in [
                [0.0f32, 0.0, 0.0],
                [3.0 + case.word(0) as f32, 0.0, 0.0],
                [0.0, 4.0, 0.0],
            ]
            .iter()
            .enumerate()
            {
                store_vec4(
                    e,
                    at.addr() + 0x10 * index as u32,
                    [point[0], point[1], point[2], 0.0],
                );
            }
            let out = alloc_ptr(e, 0x20);
            args![at, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod height_samples {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::height_samples;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RANGE_DIVISOR: u32 = 0x0102_17d0;

    const RANGE_MAXIMUM_START: u32 = 0x0104_e148;

    const RANGE_MINIMUM_START: u32 = 0x0104_da48;

    const RESERVE: u32 = 0x00c9_08c0;

    fn height_source(e: &mut Engine, width: u32, heights: &[f64]) -> u32 {
        let table: Vec<f64> = heights.to_vec();
        e.register_double(0x0ff0_0034, move |_, a| Ret {
            st0: table[(a[2] * width + a[1]) as usize],
            ..Ret::default()
        });
        e.register_double(0x0ff0_0038, |e, a| {
            e.mem.set_u8(a[1], 0x5a);
            Ret::default()
        });
        let mut slots = [0u32; 15];
        slots[13] = 0x0ff0_0034;
        slots[14] = 0x0ff0_0038;
        e.put_vtable(0x0126_0800, &slots);
        let source = e.mem.alloc(0x80);
        let height = heights.len() as u32 / width.max(1);
        put_u32s(
            e,
            source,
            &[
                (0, 0x0126_0800),
                (0x10, width),
                (0x14, height),
                (0x18, 0.25f32.to_bits()),
            ],
        );
        for row in 0..4u32 {
            store_vec(e, source + 0x20 + 16 * row, [row as f32 + 1.0; 4]);
        }
        source
    }

    fn reserve_double(e: &mut Engine) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(RESERVE, move |e, a| {
            log.borrow_mut().push((RESERVE, a.to_vec()));
            let data = e.mem.alloc(2 * a[2] + 8);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        calls
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;

    fn allocator(e: &mut Engine, granted: i32) -> Calls {
        let calls = record(e, &[0x0ff0_0010]);
        e.mem.set_u32(0x0126_0010, 0x0126_0100);
        e.mem.set_u32(0x0126_0100, 0x0126_0200);
        e.put_vtable(0x0126_0200, &[0, 0, 0, 0x0ff0_000c, 0x0ff0_0010]);
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_000c, move |e, a| {
            let asked = e.mem.i32(a[1]);
            log.borrow_mut().push((0xc, vec![asked as u32]));
            e.mem.set_i32(a[1], granted);
            Ret {
                eax: e.mem.alloc(asked as u32 + 64),
                ..Ret::default()
            }
        });
        calls
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    #[test]
    fn heights_are_quantised_to_16_bits_by_truncation() {
        Diff::new(entry!(0x00e4_99d0, height_samples::heights_are_quantised_to_16_bits_by_truncation(Ptr, u32) -> u32))
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let _reserved = reserve_double(e);
                let source = height_source(e, 2, &[-10.0, -9.5 + f64::from(case.word(0)), 0.0, 65525.0]);
                let this = e.mem.alloc(0x80);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn array_constructor_copies_the_pointers_and_references_them() {
        Diff::new(entry!(0x00e4_9e50, height_samples::array_constructor_copies_the_pointers_and_references_them(Ptr, u32) -> u32))
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(0x0126_0010, 0x4444);
                e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
                e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
                e.mem.set_f64(RANGE_DIVISOR, 65535.0);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: 0x0126_0000,
                    ..Ret::default()
                });

                let _calls = allocator(e, 12);
                let _refs = record(e, &[BASE_CONSTRUCTOR, ADD_REFERENCE]);
                let source = e.mem.alloc(8);
                let data = e.mem.alloc(8);
                put_u32s(e, data, &[(0, 0x1000), (4, 0x2000+case.word(0))]);
                put_u32s(e, source, &[(0, data), (4, 2)]);
                let this = e.mem.alloc(0x40);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod iterator_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_support::iterator_bounds;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const BOX_MAXIMUM_START: u32 = 0x0104_e148;

    const BOX_MINIMUM_START: u32 = 0x0104_da48;

    const LANE_THREE: u32 = 0x0101_1d78;

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    #[test]
    fn iterator_boxes_are_merged_into_the_output() {
        Diff::new(entry!(
            0x00e4_92d0,
            iterator_bounds::iterator_boxes_are_merged_into_the_output(Ptr, u32, f32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });

            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            e.mem.set_f32(LANE_THREE, 4.0);

            let calls = record(e, &[]);
            let log = Rc::clone(&calls);
            e.register_double(0x0ff0_0008, move |_, _| Ret {
                eax: 3,
                ..Ret::default()
            });
            e.register_double(0x0ff0_000c, move |_, a| Ret {
                eax: if a[1] == 3 { 5 } else { u32::MAX },
                ..Ret::default()
            });
            let query = e.mem.alloc(8);
            e.put_vtable(0x0126_0500, &[0, 0, 0, 0, 0, 0, 0, 0x0ff0_001c]);
            e.mem.set_u32(query, 0x0126_0500);
            e.register_double(0x0ff0_0014, move |_, a| Ret {
                eax: if a[1] == 3 { query } else { query + 4 },
                ..Ret::default()
            });
            e.mem.set_u32(query + 4, 0x0126_0500);
            e.register_double(0x0ff0_001c, move |e, a| {
                log.borrow_mut().push((0x1c, a.to_vec()));
                let base = if a[0] == query { 10.0 } else { 20.0 };
                store_vec(e, a[3], [base, base, base, 0.0]);
                store_vec(e, a[3] + 0x10, [base + 5.0, base + 5.0, base + 5.0, 0.0]);
                Ret::default()
            });
            e.put_vtable(
                0x0126_0600,
                &[0, 0, 0x0ff0_0008, 0x0ff0_000c, 0, 0x0ff0_0014],
            );
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x10, 0x0126_0600);
            let out = e.mem.alloc(0x20);
            args![this, 0x77u32, 2.0f32 + case.word(0) as f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
