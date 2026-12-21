//! Differential fixtures for Havok pair sorting helpers.
use engine as _;
mod support_92_run_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_run_callback;
    const LARGEST_SINGLE: u32 = 0x0104_da48;

    fn write_lanes_00d39150(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }

    #[test]
    fn run() {
        Diff::new(entry!(
            0x00d3_9150,
            support_92_run_callback::run(Ptr, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cd_6520])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let upper: f32 = 5.0;
            let lower: f32 = 2.0;
            e.map(0x0104_d000, 0x1000);
            e.mem.set_u32(LARGEST_SINGLE, 0x7f7f_ffee);
            let matrix = |e: &mut Engine, shift: [f32; 3]| {
                let at = e.mem.alloc(0x40);
                for row in 0..4u32 {
                    let mut lanes = [0.0f32; 4];
                    if row < 3 {
                        lanes[row as usize] = 1.0;
                    } else {
                        lanes = [shift[0], shift[1], shift[2], 1.0];
                    }
                    write_lanes_00d39150(e, at + row * 0x10, lanes);
                }
                at
            };
            let first_matrix = matrix(e, [10.0, 20.0, 30.0]);
            let second_matrix = matrix(e, [100.0, 200.0, 300.0]);
            let object = |e: &mut Engine, radius: f32, vectors: usize| {
                let at = e.mem.alloc(0x60);
                e.mem.set_f32(at + 0x10, radius);
                for index in 0..vectors {
                    write_lanes_00d39150(e, at + 0x20 + index as u32 * 0x10, [1.0, 2.0, 3.0, 0.0]);
                }
                at
            };
            let first_object = object(e, 0.5, 2);
            let second_object = object(e, 0.25 + case.word(0) as f32 * 0.25, 3);
            let first_pointer = e.mem.alloc(0x10);
            e.mem.set_u32(first_pointer, first_object);
            e.mem.set_u32(first_pointer + 8, first_matrix);
            let second_pointer = e.mem.alloc(0x10);
            e.mem.set_u32(second_pointer, second_object);
            e.mem.set_u32(second_pointer + 8, second_matrix);
            let job = e.mem.alloc(0x10);
            e.mem.set_u32(job, first_pointer);
            e.mem.set_u32(job + 4, second_pointer);
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cd_6520, move |e, a| {
                let mut words = a.to_vec();
                for index in 0..2 {
                    for lane in 0..4 {
                        words.push(e.mem.u32(a[0] + index * 0x10 + lane * 4));
                    }
                }
                for index in 0..3 {
                    for lane in 0..4 {
                        words.push(e.mem.u32(a[2] + index * 0x10 + lane * 4));
                    }
                }

                for lane in 0..4 {
                    e.mem.set_f32(a[7] + 0x10 + lane * 4, 1.0 + lane as f32);
                    e.mem.set_f32(a[7] + 0x30 + lane * 4, 11.0 + lane as f32);
                }
                e.mem.set_f32(a[7] + 0x1c, lower);
                e.mem.set_f32(a[7] + 0x3c, upper);
                *log.borrow_mut() = words;
                Ret::default()
            });
            let settings = e.mem.alloc(0x20);
            let result = e.mem.alloc(0x10);
            args![job, 0u32, settings, result].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_92_constructor_makes_every_node_a_root_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_constructor_makes_every_node_a_root_collection;
    use engine_typed::havok::pair_sorting_helpers::HkUnionFind;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn forest(e: &mut Engine, entries: &[i32]) -> (u32, u32) {
        let data = e.mem.alloc(entries.len() as u32 * 4);
        for (i, v) in entries.iter().enumerate() {
            e.mem.set_i32(data + 4 * i as u32, *v);
        }
        let array = e.mem.alloc(12);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, entries.len() as u32);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, array);
        e.mem.set_u32(this + 4, entries.len() as u32);
        (this, data)
    }

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn array_router(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        calls
    }

    fn temp_allocator(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(e.mem.u32(a[1])),
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_DOUBLE, move |e, a| {
            let table: Vec<u32> = (0..3).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            free_log
                .borrow_mut()
                .push(vec![a[2], table[0], table[1], table[2]]);
            Ret::default()
        });
        log
    }

    const ALLOCATE_DOUBLE: u32 = 0x0900_0100;

    const FREE_DOUBLE: u32 = 0x0900_0110;

    #[test]
    fn constructor_makes_every_node_a_root() {
        Diff::new(entry!(0x00d2_7f70, support_92_constructor_makes_every_node_a_root_collection::constructor_makes_every_node_a_root(Ptr<HkUnionFind>, Ptr, i32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let data = e.mem.alloc(12);
                let array = e.mem.alloc(12);
                e.mem.set_u32(array, data);
                let this = e.mem.alloc(8);
                args![this, array, 3i32-case.word(0) as i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn join_merges_into_the_smaller_root_and_compresses_paths() {
        Diff::new(entry!(0x00d2_8030, support_92_constructor_makes_every_node_a_root_collection::join_merges_into_the_smaller_root_and_compresses_paths(Ptr<HkUnionFind>, i32, i32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, _data) = forest(e, &[-1, -1, -1, -1, -1]);
                args![this, 1i32+case.word(0) as i32, 3i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn flatten_points_every_node_at_its_root() {
        Diff::new(entry!(0x00d2_80e0, support_92_constructor_makes_every_node_a_root_collection::flatten_points_every_node_at_its_root(Ptr<HkUnionFind>)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, _data) = forest(e, &[-4, 0, 1, 2, -1, 4-case.word(0) as i32]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn numbering_groups_collects_their_sizes() {
        Diff::new(entry!(0x00d2_8120, support_92_constructor_makes_every_node_a_root_collection::numbering_groups_collects_their_sizes(Ptr<HkUnionFind>, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let _calls = array_router(e);
                let (this, _data) = forest(e, &[-2, 0, -3, 2, 2-case.word(0) as i32, -1]);
                let sizes_data = e.mem.alloc(16);
                let sizes = e.mem.alloc(12);
                e.mem.set_u32(sizes, sizes_data);
                e.mem.set_u32(sizes + 8, 4);
                args![this, sizes].to_vec()
            })
            .goes_by_address(&[0x00d2_80e0,0x00c8_5750]).run()
            .assert_same();
    }

    #[test]
    fn moving_the_biggest_group_to_the_front_renumbers_the_nodes() {
        Diff::new(entry!(0x00d2_81b0, support_92_constructor_makes_every_node_a_root_collection::moving_the_biggest_group_to_the_front_renumbers_the_nodes(Ptr<HkUnionFind>, Ptr) -> i32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let _frees = temp_allocator(e);
                let (this, _data) = forest(e, &[0, 1, 2, 0, 2-case.word(0) as i32, 1]);
                let (sizes_owner, _sizes_data) = forest(e, &[1, 5, 3]);
                let sizes = e.mem.u32(sizes_owner);

                let _frame = e.next_stack_local(0x18);
                args![this, sizes].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}
mod support_92_is_the_depth_of_the_hierarchy_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_is_the_depth_of_the_hierarchy_dispatch;
    use engine_typed::havok::HAVOK;
    fn build(e: &mut Engine) -> (u32, u32) {
        let object_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(object_vtable + 0x10, 0x0900_0031);
        e.register(0x0900_0031, |e, a| Ret {
            eax: e.mem.u32(a[0] + 4),
            ..Ret::default()
        });
        let iterator_vtable = e.mem.alloc(0x20);
        for (slot, address) in [(8, 0x0900_0032), (0xc, 0x0900_0033), (0x14, 0x0900_0034)] {
            e.mem.set_u32(iterator_vtable + slot, address);
        }
        e.register(0x0900_0032, |e, a| Ret {
            eax: if e.mem.u32(a[0] + 4) > 0 {
                0
            } else {
                0xffff_ffff
            },
            ..Ret::default()
        });
        e.register(0x0900_0033, |e, a| Ret {
            eax: if a[1] + 1 < e.mem.u32(a[0] + 4) {
                a[1] + 1
            } else {
                0xffff_ffff
            },
            ..Ret::default()
        });
        e.register(0x0900_0034, |e, a| {
            assert_ne!(a[2], 0, "a buffer is given");
            Ret {
                eax: e.mem.u32(a[0] + 8 + a[1] * 4),
                ..Ret::default()
            }
        });
        (object_vtable, iterator_vtable)
    }

    fn object(e: &mut Engine, vtable: u32, iterator: u32) -> u32 {
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 4, iterator);
        object
    }

    #[test]
    fn is_the_depth_of_the_hierarchy() {
        Diff::new(entry!(0x00d2_1960, support_92_is_the_depth_of_the_hierarchy_dispatch::is_the_depth_of_the_hierarchy(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (object_vtable, _iterator_vtable) = build(e);

                let iterator = if case.word(0)==0 {0} else {object(e, _iterator_vtable, 0)}; let leaf = object(e, object_vtable, iterator);
                args![leaf].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_92_is_true_for_an_empty_array_and_quiet_motions_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_is_true_for_an_empty_array_and_quiet_motions_geometry;
    use engine_typed::havok::HAVOK;
    const CHECK_OFFSET: u32 = 0x010c_e490;

    const CHECK_SCALE: u32 = 0x0102_90b0;

    #[test]
    fn is_true_for_an_empty_array_and_quiet_motions() {
        Diff::new(entry!(0x00d2_8560, support_92_is_true_for_an_empty_array_and_quiet_motions_geometry::is_true_for_an_empty_array_and_quiet_motions(u32, Ptr, i32, u32) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0102_9000, 0x1000);
        e.map(0x010c_e000, 0x1000);
        e.set_global(CHECK_SCALE, 0.25f64);
        e.set_global(CHECK_OFFSET, 0.010000001f64);

let (blocks,) = (&[],);

        let array = e.mem.alloc(4 * blocks.len() as u32 + 4);
        for (i, block) in blocks.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *block);
        }
args![0u32, array, blocks.len() as u32, case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_92_asks_the_inner_object_for_a_length_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_asks_the_inner_object_for_a_length_group;
    use engine_typed::havok::HAVOK;
    #[test]
    fn asks_the_inner_object_for_a_length() {
        Diff::new(entry!(0x00d2_63f0, support_92_asks_the_inner_object_for_a_length_group::asks_the_inner_object_for_a_length(Ptr, u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let embedded = [false, true][0];

            let this = e.mem.alloc(0x80);
            let inner = if embedded {
                this + 0x40
            } else {
                e.mem.alloc(0x20)
            };
            e.mem.set_u32(this + 0x18, inner);
            e.mem.set_u32(this + 0x1c, 0x77);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x18, 0x0900_0041);
            e.mem.set_u32(inner, vtable);
            e.register(0x0900_0041, |_, a| {

                let limit = a[2] as i32;
                let answer = match a[1] {
                    1 => 10,
                    2 => -3,
                    3 => limit + 1,
                    _ => limit,
                };
                Ret {
                    eax: answer as u32,
                    ..Ret::default()
                }
            });

args![this, 1u32, 0x140u32+case.word(0)*16].to_vec()
}).run().assert_same();
    }
}
mod support_92_entries_are_sorted_by_key_then_by_length_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_entries_are_sorted_by_key_then_by_length_group;
    use engine_typed::havok::HAVOK;
    const EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_1588;

    const LINE_EPSILON: u32 = 0x010c_b420;

    const MARGIN_STEP: u32 = 0x010c_9300;

    const MINIMUM_ADVANCE: u32 = 0x0103_2980;

    const ONE: u32 = 0x0101_2070;

    const ONE_THOUSANDTH: u32 = 0x0101_6978;

    const PLANE_TOLERANCE: u32 = 0x0104_ffb8;

    const SQUARE_ROOT: u32 = 0x00ec_6040;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_2060;

    fn entry_word(e: &Engine, context: u32, entry: u32, word: u32) -> u32 {
        e.mem.u32(context + 12 * entry + 4 * word)
    }

    pub(super) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn sort_fixture(e: &mut Engine, planes: &[(i32, Vec4)]) -> u32 {
        let solver = e.mem.alloc(0x70);
        e.mem.set_u32(solver + 0x30, planes.len() as u32);
        for (index, (key, vector)) in planes.iter().enumerate() {
            let plane = e.mem.alloc(0x40);
            e.mem.set_i32(plane + 0x30, *key);
            store_vec(e, plane + 0x10, *vector);
            let entry = solver + 12 * index as u32;
            e.mem.set_u32(entry, 10 + index as u32);
            e.mem.set_u32(entry + 4, plane);
            e.mem.set_u32(entry + 8, 20 + index as u32);
        }
        solver
    }

    fn vec_at(e: &mut Engine, v: Vec4) -> u32 {
        let addr = e.mem.alloc(16);
        store_vec(e, addr, v);
        addr
    }

    fn two_planes(e: &mut Engine) -> World {
        let w = world(e);
        let scalars = [0.0, 1.0, 0.0, 1.0];
        set_plane(
            e,
            &w,
            0,
            [[1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0]],
            scalars,
        );
        set_plane(
            e,
            &w,
            1,
            [[0.0, 1.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0]],
            scalars,
        );
        store_vec(e, w.input + 0x30, [0.0, 0.0, 1.0, 0.0]);
        w
    }

    struct World {
        context: u32,
        input: u32,
        _output: u32,
        planes: u32,
        _records: u32,
    }

    fn set_plane(e: &mut Engine, w: &World, index: u32, vectors: [Vec4; 2], scalars: [f32; 4]) {
        let plane = w.planes + 0x40 * index;
        for (n, vector) in vectors.into_iter().enumerate() {
            store_vec(e, plane + 0x10 * n as u32, vector);
        }
        for (n, scalar) in scalars.into_iter().enumerate() {
            e.mem.set_f32(plane + 0x20 + 4 * n as u32, scalar);
        }
    }

    fn world(e: &mut Engine) -> World {
        let context = e.mem.alloc(0x70);
        let input = e.mem.alloc(0x80);
        let output = e.mem.alloc(0x40);
        let planes = e.mem.alloc(0x40 * 4);
        let records = e.mem.alloc(0x10 * 4);
        e.mem.set_u32(context + 0x38, input);
        e.mem.set_u32(context + 0x3c, output);
        e.mem.set_u32(input + 0x48, planes);
        e.mem.set_u32(output + 0x24, records);
        store_vec(e, input + 0x20, [100.0; 4]);
        World {
            context,
            input,
            _output: output,
            planes,
            _records: records,
        }
    }

    fn projection(
        e: &mut Engine,
        radius: f32,
        margins: [f32; 2],
        blend: f32,
        side: Vec4,
    ) -> Projection {
        let shape = e.mem.alloc(0x40);
        store_vec(e, shape, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, shape + 0x10, [1.0, 2.0, 3.0, 0.0]);
        e.mem.set_f32(shape + 0x20, radius);
        e.mem.set_f32(shape + 0x24, margins[0]);
        e.mem.set_f32(shape + 0x28, margins[1]);
        e.mem.set_f32(shape + 0x2c, blend);
        let input = e.mem.alloc(0x80);
        store_vec(e, input + 0x30, side);
        let context = e.mem.alloc(0x70);
        e.mem.set_u32(context + 0x38, input);
        let point = vec_at(e, [5.0, 2.0, 6.0, 0.0]);
        let out = e.mem.alloc(16);
        Projection {
            shape,
            _context: context,
            _point: point,
            _out: out,
        }
    }

    struct Projection {
        shape: u32,
        _context: u32,
        _point: u32,
        _out: u32,
    }

    fn search_fixture(e: &mut Engine, budget: f32) -> (u32, u32) {
        let input = e.mem.alloc(0x80);
        store_vec(e, input, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, input + 0x10, [0.5, 0.0, 0.0, 0.0]);
        e.mem.set_f32(input + 0x40, budget);
        e.mem.set_f32(input + 0x44, 10.0);
        let output = e.mem.alloc(0x40);
        (input, output)
    }

    const HEIGHT_ONE_DOUBLE: u32 = 0x0101_2070;

    const HEIGHT_ONE_SINGLE: u32 = 0x0101_2068;

    fn shape(e: &mut Engine, flag: u8) -> u32 {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(HEIGHT_ONE_SINGLE, 0x3f80_0000);
        e.mem.set_f64(HEIGHT_ONE_DOUBLE, 1.0);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x34, 0x0900_00b1);
        e.mem.set_u32(vtable + 0x38, 0x0900_00b2);
        e.register(0x0900_00b1, |_, a| Ret {
            st0: f64::from(a[1] * a[1] + 3 * a[2]),
            ..Ret::default()
        });
        e.register_double(0x0900_00b2, move |e, a| {
            e.mem.set_u8(a[1], flag);
            Ret::default()
        });
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape, vtable);
        shape
    }

    #[test]
    fn entries_are_sorted_by_key_then_by_length() {
        Diff::new(entry!(0x00d2_3380, support_92_entries_are_sorted_by_key_then_by_length_group::entries_are_sorted_by_key_then_by_length(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let solver = sort_fixture(
            e,
            &[
                (2, [1.0, 0.0, 0.0, 0.0]),
                (1, [2.0, 0.0, 0.0, 0.0]),
                (1, [1.0 + case.word(0) as f32 * 0.25, 0.0, 0.0, 0.0]),
            ],
        );
        let _planes: Vec<u32> = (0..3).map(|n| entry_word(e, solver, n, 1)).collect();
args![solver].to_vec()
}).run().assert_same();
    }

    #[test]
    fn two_planes_meet_in_a_line_and_the_point_is_moved_along_it() {
        Diff::new(entry!(0x00d2_3850, support_92_entries_are_sorted_by_key_then_by_length_group::two_planes_meet_in_a_line_and_the_point_is_moved_along_it(Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let w = two_planes(e);
        let point = vec_at(e, [2.0, 3.0, 5.0 + case.word(0) as f32 * 0.25, 0.0]);
        let out = e.mem.alloc(16);
        let (first, second) = (w.planes, w.planes + 0x40);
args![w.context, first, second, point, out].to_vec()
}).goes_by_address(&[0x00ec_6040])
.run().assert_same();
    }

    #[test]
    fn simplex_of_one_projects_onto_its_plane() {
        Diff::new(entry!(0x00d2_3f50, support_92_entries_are_sorted_by_key_then_by_length_group::simplex_of_one_projects_onto_its_plane(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let p = projection(e, 0.0, [0.0, 0.0], 0.0, [0.0; 4]);
        let w = world(e);

        store_vec(e, w.input + 0x10, [5.0, 2.0, 6.0 + case.word(0) as f32 * 0.25, 0.0]);
        e.mem.set_u32(w.context + 0x30, 1);
        e.mem.set_u32(w.context + 4, p.shape);
args![w.context].to_vec()
}).goes_by_address(&[0x00ec_6040])
.run().assert_same();
    }

    #[test]
    fn the_search_state_sits_at_0x30_of_the_aligned_frame() {
        Diff::new(entry!(0x00d2_4360, support_92_entries_are_sorted_by_key_then_by_length_group::the_search_state_sits_at_0x30_of_the_aligned_frame(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let (input, output) = search_fixture(e, 1.0 + case.word(0) as f32 * 0.25);
        let _raw = e.next_stack_local(0x80);
args![input, output].to_vec()
}).run().assert_same();
    }

    #[test]
    fn query() {
        Diff::new(entry!(
            0x00d2_4670,
            support_92_entries_are_sorted_by_key_then_by_length_group::query(
                Ptr, u32, u32, f32, f32, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let flag: u8 = 1;
            let fx: f32 = 0.75 - case.word(0) as f32 * 0.25;
            let fz: f32 = 0.25;
            let this = shape(e, flag);
            let normal = e.mem.alloc(0x10);
            let outputs = e.mem.alloc(0x10);
            args![this, 2u32, 3u32, fx, fz, normal, outputs, outputs + 4].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_92_fills_the_array_with_ones_and_clears_the_flag_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_fills_the_array_with_ones_and_clears_the_flag_group;
    use engine_typed::havok::HAVOK;
    #[test]
    fn fills_the_array_with_ones_and_clears_the_flag() {
        Diff::new(entry!(0x00d1_fa20, support_92_fills_the_array_with_ones_and_clears_the_flag_group::fills_the_array_with_ones_and_clears_the_flag(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let this = e.mem.alloc(0x30);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, data);
        e.mem.set_u32(this + 0x1c, 3-case.word(0));
        e.mem.set_u8(this + 0x24, 1);
        for index in 0..8 {
            e.mem.set_u32(data + index * 4, 0xffff_ffff);
        }
args![this].to_vec()
}).run().assert_same();
    }
}
mod support_92_dispatch_integration_job_job_queue {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_dispatch_integration_job_job_queue;
    #[test]
    fn dispatch_integration_job() {
        Diff::new(entry!(0x00d0_1e50, support_92_dispatch_integration_job_job_queue::dispatch_integration_job(u32, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let job = e.mem.alloc(0x40);
                e.mem.set_u8(job, 0);
                e.mem.set_u32(job + 0x1c, 0x1234+case.word(0));
                e.register_double(0x00d9_5cf0, |_, _| Ret {
                    eax: 0x55,
                    ..Ret::default()
                });

                args![0x7000u32, job].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_92_adds_the_scaled_square_lengths_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_adds_the_scaled_square_lengths_link;
    use engine_typed::havok::HAVOK;
    #[test]
    fn adds_the_scaled_square_lengths() {
        Diff::new(entry!(0x00d2_84f0, support_92_adds_the_scaled_square_lengths_link::adds_the_scaled_square_lengths(Ptr, f32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let base = e.mem.alloc(0x100);
        for (lane, value) in [1.0f32, 2.0, 2.0, 9.0].into_iter().enumerate() {
            e.mem.set_f32(base + 0xd0 + lane as u32 * 4, value);
        }
        for (lane, value) in [3.0f32, 4.0, 0.0, 5.0].into_iter().enumerate() {
            e.mem.set_f32(base + 0xe0 + lane as u32 * 4, value);
        }
args![base, 2.0f32 + case.word(0) as f32 * 0.25].to_vec()
}).run().assert_same();
    }
}
mod support_92_fills_the_table_for_both_signs_of_the_angle_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_fills_the_table_for_both_signs_of_the_angle_link;
    use engine_typed::havok::HAVOK;
    const ANGLE_STEP: u32 = 0x010c_d5a8;

    const CRT_FIRST_TRIG: u32 = 0x00ec_9f70;

    const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;

    const MINUS_ONE: u32 = 0x0101_2054;

    const PI_DOUBLE: u32 = 0x0101_ff40;

    const PI_FLOAT: u32 = 0x0102_b3c8;

    #[test]
    fn fills_the_table_for_both_signs_of_the_angle() {
        Diff::new(entry!(0x00d1_0890, support_92_fills_the_table_for_both_signs_of_the_angle_link::fills_the_table_for_both_signs_of_the_angle(f32, f32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let (low, high) = (0.25f32 + case.word(0) as f32 * 0.125, 0.5f32);

        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u64(PI_DOUBLE, 0x4009_21fb_6000_0000);
        e.mem.set_u64(ANGLE_STEP, 0x3fca_ceea_0000_0000);
        e.mem.set_u32(PI_FLOAT, 0x4049_0fdb);
        e.mem.set_u32(MINUS_ONE, 0xbf80_0000);
        fn shifted(a: &[u32], add: f64) -> Ret {
            Ret {
                st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) + add,
                ..Ret::default()
            }
        }
        e.register(CRT_FIRST_TRIG, |_, a| shifted(a, 100.0));
        e.register(CRT_SECOND_TRIG, |_, a| shifted(a, 200.0));

args![low, high].to_vec()
}).run().assert_same();
    }
}
mod support_92_grows_and_frees_a_deep_stack_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_grows_and_frees_a_deep_stack_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const LARGE_FLOAT: u32 = 0x0104_da48;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NODE_BY_INDEX: u32 = 0x00d9_a4c0;

    const NODE_SIZE: u32 = 0x30;

    #[test]
    fn grows_and_frees_a_deep_stack() {
        Diff::new(entry!(
            0x00d1_dbb0,
            support_92_grows_and_frees_a_deep_stack_link::grows_and_frees_a_deep_stack(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d9_a4c0, 0x00d1_bad0, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            const DEPTH: u32 = 130;

            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let nodes = e.mem.alloc(NODE_SIZE * (2 * DEPTH + 1));
            let node = |index: u32| nodes + index * NODE_SIZE;

            for i in 0..DEPTH {
                e.mem.set_f32(node(DEPTH + 1 + i), 10.0);
                e.mem.set_f32(
                    node(DEPTH + 1 + i) + 0x10,
                    11.0 + case.word(0) as f32 * 0.25,
                );
                e.mem.set_u32(node(DEPTH + 1 + i) + 0x28, 0x8000_0000);
            }
            e.mem.set_u32(node(DEPTH) + 0x28, 0x8000_0000);
            for i in 0..DEPTH {
                let near = if i + 1 < DEPTH { i + 1 } else { DEPTH };
                e.mem.set_u32(node(i) + 0x20, DEPTH + 1 + i);
                e.mem.set_u32(node(i) + 0x24, near);
            }
            let tree = e.mem.alloc(0x40);
            e.mem.set_u32(tree + 0x10, node(0));
            e.register_double(NODE_BY_INDEX, move |_, a| Ret {
                eax: nodes + a[1] * NODE_SIZE,
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, 0x0900_0162);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            e.register(ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                let old = e.mem.u32(a[1]);
                let block = e.mem.alloc(0x400);
                for word in 0..size {
                    let value = e.mem.u32(old + word * 4);
                    e.mem.set_u32(block + word * 4, value);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, 0x100);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            e.register(0x0900_0162, |_, _| Ret::default());
            let callback_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(callback_vtable + 4, 0x0900_0163);
            let callback = e.mem.alloc(0x10);
            e.mem.set_u32(callback, callback_vtable);
            let visited = Rc::new(RefCell::new(0u32));
            let count = Rc::clone(&visited);
            e.register_double(0x0900_0163, move |_, _| {
                *count.borrow_mut() += 1;
                Ret {
                    st0: 1.0e30,
                    ..Ret::default()
                }
            });
            let point = e.mem.alloc(0x10);

            args![tree, point, callback].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_92_sorts_the_pairs_by_both_words_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_sorts_the_pairs_by_both_words_link;
    use engine_typed::havok::HAVOK;
    #[test]
    fn sorts_the_pairs_by_both_words() {
        Diff::new(entry!(
            0x00d3_6520,
            support_92_sorts_the_pairs_by_both_words_link::sorts_the_pairs_by_both_words(
                Ptr, i32, i32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let pairs: [(u32, u32); 10] = [
                (5, 9),
                (0xffff_fff0, 1),
                (5, 2),
                (1, 7),
                (5, 0xffff_ffff),
                (3, 3),
                (5, 2),
                (0, 0xffff_0000),
                (3, 1),
                (7, 4),
            ];
            let array = e.mem.alloc(8 * pairs.len() as u32);
            for (index, (first, second)) in pairs.iter().enumerate() {
                e.mem.set_u32(array + 8 * index as u32, *first);
                e.mem.set_u32(array + 8 * index as u32 + 4, *second);
            }
            args![
                Ptr::<()>::new(array),
                0i32,
                pairs.len() as i32 - 1 - case.word(0) as i32,
                0u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_92_sorts_the_pairs_by_unsigned_first_word_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_sorts_the_pairs_by_unsigned_first_word_link;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const BOUND_DIVISOR: u32 = 0x0102_17d0;

    const FILL_FLOAT: u32 = 0x010c_d644;

    const LANE_FACTOR: u32 = 0x011b_3810;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(capacity * 4 + 4);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity | 0x8000_0000);
        array
    }

    fn fixture(e: &mut Engine, low: u32, high: u32) -> Fixture {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(BOUND_DIVISOR, 65535.0);
        e.mem.set_u32(FILL_FLOAT, 0x5a0e_1bca);
        for lane in 0..4 {
            e.mem.set_u32(LANE_FACTOR + lane * 4, 0x3780_0080);
        }
        let nodes = e.mem.alloc(0x40);
        e.mem.set_u32(nodes, 0x8000_0010);
        e.mem.set_u32(nodes + 4, low | (high << 16));
        e.mem.set_u32(nodes + 0x10, 0);
        e.mem.set_u32(nodes + 0x14, 1);
        e.mem.set_u32(nodes + 0x18, 1);
        e.mem.set_u32(nodes + 0x1c, 2);
        let leaves = e.mem.alloc(0x30);
        write_record(e, leaves, 1, 7, 4, 1);
        write_record(e, leaves + 0x10, 50, 8, 60, 2);
        write_record(e, leaves + 0x20, 5, 9, 20, 3);
        let scale = e.mem.alloc(0x10);
        let offset = e.mem.alloc(0x10);
        for lane in 0..4 {
            e.mem.set_f32(scale + lane * 4, 65535.0);
            e.mem.set_f32(offset + lane * 4, 0.0);
        }
        let query = e.mem.alloc(0x20);
        for (lane, (minimum, maximum)) in
            [(3.0f32, 10.0f32), (0.0, 100.0), (0.0, 100.0), (0.0, 0.0)]
                .into_iter()
                .enumerate()
        {
            e.mem.set_f32(query + lane as u32 * 4, minimum);
            e.mem.set_f32(query + 0x10 + lane as u32 * 4, maximum);
        }
        let arena = e.mem.alloc(0x400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0xc, 0x7777);
        let cursors = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&cursors);
        e.register_double(MEMORY_ROUTER, move |e, _| {
            seen.borrow_mut().push(e.mem.u32(router));
            Ret {
                eax: router,
                ..Ret::default()
            }
        });
        Fixture {
            root: nodes,
            leaves,
            scale,
            offset,
            query,
            _router: router,
            _arena: arena,
            _cursors: cursors,
        }
    }

    struct Fixture {
        root: u32,
        leaves: u32,
        scale: u32,
        offset: u32,
        query: u32,
        _router: u32,
        _arena: u32,

        _cursors: Rc<RefCell<Vec<u32>>>,
    }

    fn write_record(
        e: &mut Engine,
        at: u32,
        minimum: u16,
        key_low: u16,
        maximum: u16,
        key_high: u16,
    ) {
        for lane in 0..3 {
            e.mem.set_u16(at + lane * 2, minimum);
            e.mem.set_u16(at + 8 + lane * 2, maximum);
        }
        e.mem.set_u16(at + 6, key_low);
        e.mem.set_u16(at + 14, key_high);
    }

    fn tree(e: &mut Engine, f: &Fixture, stack_words: i32) -> u32 {
        let tree = e.mem.alloc(0x50);
        e.mem.set_u32(tree, f.root);
        e.mem.set_i32(tree + 0xc, stack_words);
        e.mem.set_u32(tree + 0x1c, f.leaves);
        for lane in 0..4 {
            e.mem.set_f32(tree + 0x40 + lane * 4, 65535.0);
        }
        tree
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        e.set_global(0x0126_835c, 3u32);
        let stream = e.mem.alloc(0x40);
        let records = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register(0x00fd_f044, |e, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: e.mem.u32(0x0126_8400),
                ..Ret::default()
            }
        });
        e.mem.set_u32(0x0126_8400, stream);
        records
    }

    #[test]
    fn sorts_the_pairs_by_unsigned_first_word() {
        Diff::new(entry!(0x00d1_b1d0, support_92_sorts_the_pairs_by_unsigned_first_word_link::sorts_the_pairs_by_unsigned_first_word(Ptr, i32, i32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let keys = [5u32, 0xffff_fff0, 9, 1, 7, 3, 8, 2, 3];
        let array = e.mem.alloc(8 * keys.len() as u32);
        for (i, key) in keys.iter().enumerate() {
            e.mem.set_u32(array + 8 * i as u32, *key);
            e.mem.set_u32(array + 8 * i as u32 + 4, 500 + i as u32);
        }
args![Ptr::<()>::new(array), 0i32, keys.len() as i32 - 1-case.word(0) as i32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn grows_a_full_array() {
        Diff::new(entry!(
            0x00d1_b290,
            support_92_sorts_the_pairs_by_unsigned_first_word_link::grows_a_full_array(
                u32, u32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let f = fixture(e, 5 - case.word(0), 6);
            let out = array(e, 1);
            let bigger = e.mem.alloc(0x40);
            e.register_double(ARRAY_GROW, move |e, a| {
                let (array, old) = (a[1], e.mem.u32(a[1]));
                let size = e.mem.u32(array + 4);
                for index in 0..size {
                    let word = e.mem.u32(old + index * 4);
                    e.mem.set_u32(bigger + index * 4, word);
                }
                e.mem.set_u32(array, bigger);
                e.mem.set_u32(array + 8, 8);
                Ret::default()
            });

            args![f.root, f.root, f.leaves, f.scale, f.offset, f.query, out].to_vec()
        })
        .goes_by_address(&[0x00d1_b290])
        .run()
        .assert_same();
    }

    #[test]
    fn gives_hits_to_the_callback_until_it_answers_nonzero() {
        Diff::new(entry!(0x00d1_b4d0, support_92_sorts_the_pairs_by_unsigned_first_word_link::gives_hits_to_the_callback_until_it_answers_nonzero(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let f = fixture(e, 5, 6);
        let answers = e.mem.alloc(8);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x0900_0021, move |e, a| {
            log.borrow_mut().push((a[0], a[2]));

            let stop = u8::from(log.borrow().len() > 1);
            e.mem.set_u8(answers, stop);
            Ret {
                eax: answers,
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0021);
        let callback = e.mem.alloc(0x10);
        e.mem.set_u32(callback, vtable);
args![f.root, f.leaves, f.scale, f.offset, f.query, 8u32-case.word(0), 0u32, callback, 0u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn queries_with_the_trees_vectors() {
        Diff::new(entry!(
            0x00d1_b7f0,
            support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_with_the_trees_vectors(
                u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00d1_b290])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let f = fixture(e, 5, 6 + case.word(0));
            let tree = tree(e, &f, 0);
            let out = array(e, 8);
            args![tree, f.query, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn queries_between_two_profiling_records() {
        Diff::new(entry!(0x00d1_b850, support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_between_two_profiling_records(u32, u32, u32))).goes_by_address(&[0x00d1_b4d0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let f = fixture(e, 5-case.word(0), 6);
        let _records = profile_stream(e);

        let tree = tree(e, &f, 0);
        let out = array(e, 8);
args![tree, f.query, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn queries_into_the_cursor() {
        Diff::new(entry!(0x00d1_b930, support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_into_the_cursor(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d1_b4d0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let f = fixture(e, 5, 6);
        let tree = tree(e, &f, 8);
        let buffer = e.mem.alloc(0x20);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, buffer);
args![tree, f.query, cursor, 5u32-case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn queries_through_the_callback_between_two_records() {
        Diff::new(entry!(0x00d1_b9b0, support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_through_the_callback_between_two_records(u32, u32, u32))).goes_by_address(&[0x00d1_b4d0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let f = fixture(e, 5, 6+case.word(0));
        let _records = profile_stream(e);
        let tree = tree(e, &f, 8);
        let flag = e.mem.alloc(4);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x0900_0021, move |_, a| {
            log.borrow_mut().push(a[2]);
            Ret {
                eax: flag,
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0021);
        let callback = e.mem.alloc(0x10);
        e.mem.set_u32(callback, vtable);
args![tree, f.query, callback].to_vec()
}).run().assert_same();
    }
}
mod support_92_copies_the_source_and_fills_the_array_with_ones_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_copies_the_source_and_fills_the_array_with_ones_object;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_reserve(e: &mut Engine) -> u32 {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let buffer = e.mem.alloc(0x100);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2] | 0x8000_0000);
            Ret::default()
        });
        buffer
    }

    #[test]
    fn copies_the_source_and_fills_the_array_with_ones() {
        Diff::new(entry!(0x00d1_fa50, support_92_copies_the_source_and_fills_the_array_with_ones_object::copies_the_source_and_fills_the_array_with_ones(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let _buffer = install_reserve(e);
                let owner = e.mem.alloc(0x40);
                e.mem.set_u32(owner + 0x1c, 3);
                let source = e.mem.alloc(0x10);
                e.mem.set_u32(source, owner);
                e.mem.set_u32(source + 4, 0x2222);
                e.mem.set_u32(source + 8, 0x3333);
                let this = e.mem.alloc(0x30);
                e.mem.set_u8(this + 0x24, 1-case.word(0) as u8);

                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_92_closest_line_points_plane_intersections {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_closest_line_points_plane_intersections;
    use engine_typed::havok::HAVOK;
    const EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_1588;

    const LINE_EPSILON: u32 = 0x010c_b420;

    const MARGIN_STEP: u32 = 0x010c_9300;

    const MINIMUM_ADVANCE: u32 = 0x0103_2980;

    const ONE: u32 = 0x0101_2070;

    const ONE_THOUSANDTH: u32 = 0x0101_6978;

    const PLANE_TOLERANCE: u32 = 0x0104_ffb8;

    const SQUARE_ROOT: u32 = 0x00ec_6040;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_2060;

    use super::support_92_entries_are_sorted_by_key_then_by_length_group::store_vec;

    fn vec_at(e: &mut Engine, v: Vec4) -> u32 {
        let addr = e.mem.alloc(16);
        store_vec(e, addr, v);
        addr
    }

    fn projection(
        e: &mut Engine,
        radius: f32,
        margins: [f32; 2],
        blend: f32,
        side: Vec4,
    ) -> Projection {
        let shape = e.mem.alloc(0x40);
        store_vec(e, shape, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, shape + 0x10, [1.0, 2.0, 3.0, 0.0]);
        e.mem.set_f32(shape + 0x20, radius);
        e.mem.set_f32(shape + 0x24, margins[0]);
        e.mem.set_f32(shape + 0x28, margins[1]);
        e.mem.set_f32(shape + 0x2c, blend);
        let input = e.mem.alloc(0x80);
        store_vec(e, input + 0x30, side);
        let context = e.mem.alloc(0x70);
        e.mem.set_u32(context + 0x38, input);
        let point = vec_at(e, [5.0, 2.0, 6.0, 0.0]);
        let out = e.mem.alloc(16);
        Projection {
            shape,
            context,
            point,
            out,
        }
    }

    struct Projection {
        shape: u32,
        context: u32,
        point: u32,
        out: u32,
    }

    fn three_planes(e: &mut Engine, offsets: [f32; 3]) -> World {
        let w = world(e);
        for (n, offset) in offsets.into_iter().enumerate() {
            let mut normal = [0.0; 4];
            normal[n] = 1.0;
            let mut along = [0.0; 4];
            along[n] = offset;
            set_plane(e, &w, n as u32, [normal, along], [0.0; 4]);
        }
        w
    }

    struct World {
        context: u32,
        planes: u32,
    }

    fn set_plane(e: &mut Engine, w: &World, index: u32, vectors: [Vec4; 2], scalars: [f32; 4]) {
        let plane = w.planes + 0x40 * index;
        for (n, vector) in vectors.into_iter().enumerate() {
            store_vec(e, plane + 0x10 * n as u32, vector);
        }
        for (n, scalar) in scalars.into_iter().enumerate() {
            e.mem.set_f32(plane + 0x20 + 4 * n as u32, scalar);
        }
    }

    fn world(e: &mut Engine) -> World {
        let context = e.mem.alloc(0x70);
        let input = e.mem.alloc(0x80);
        let output = e.mem.alloc(0x40);
        let planes = e.mem.alloc(0x40 * 4);
        let records = e.mem.alloc(0x10 * 4);
        e.mem.set_u32(context + 0x38, input);
        e.mem.set_u32(context + 0x3c, output);
        e.mem.set_u32(input + 0x48, planes);
        e.mem.set_u32(output + 0x24, records);
        store_vec(e, input + 0x20, [100.0; 4]);
        World { context, planes }
    }

    #[test]
    fn closest_line_points() {
        Diff::new(entry!(
            0x00d2_31b0,
            support_92_closest_line_points_plane_intersections::closest_line_points(
                Ptr, Ptr, Ptr, Ptr, Ptr
            ) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
            e.mem.set_f32(PLANE_TOLERANCE, -0.001);
            e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(ZERO, 0.0);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
            e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
            e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
            e.register_double(SQUARE_ROOT, |_, a| {
                let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
                Ret {
                    st0: f64::from_bits(bits).sqrt(),
                    ..Ret::default()
                }
            });
            let from = vec_at(e, [0.0, 0.0, 0.0, 0.0]);
            let skew = case.word(0) == 2;
            let direction = vec_at(
                e,
                if skew {
                    [1.17, 0.33, -0.51, 0.0]
                } else {
                    [1.0, 0.0, 0.0, 0.0]
                },
            );
            let other_from = vec_at(e, [2.0, 1.0, 0.0, 0.0]);
            let other_direction = vec_at(
                e,
                if skew {
                    [-0.29, 0.77, 1.09, 0.0]
                } else {
                    [0.0, 0.0, 1.0 + case.word(0) as f32 * 0.25, 0.0]
                },
            );
            let out = e.mem.alloc(0x30);

            args![from, direction, other_from, other_direction, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn project_onto_plane() {
        Diff::new(entry!(
            0x00d2_34e0,
            support_92_closest_line_points_plane_intersections::project_onto_plane(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
            e.mem.set_f32(PLANE_TOLERANCE, -0.001);
            e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(ZERO, 0.0);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
            e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
            e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
            e.register_double(SQUARE_ROOT, |_, a| {
                let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
                Ret {
                    st0: f64::from_bits(bits).sqrt(),
                    ..Ret::default()
                }
            });
            let p = projection(e, case.word(0) as f32, [0.0, 0.0], 0.0, [0.0; 4]);

            args![p.shape, p.point, p.out, p.context].to_vec()
        })
        .goes_by_address(&[0x00ec_6040])
        .run()
        .assert_same();
    }

    #[test]
    fn intersect_three_planes() {
        Diff::new(entry!(
            0x00d2_3ca0,
            support_92_closest_line_points_plane_intersections::intersect_three_planes(
                Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
            e.mem.set_f32(PLANE_TOLERANCE, -0.001);
            e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(ZERO, 0.0);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
            e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
            e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
            e.register_double(SQUARE_ROOT, |_, a| {
                let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
                Ret {
                    st0: f64::from_bits(bits).sqrt(),
                    ..Ret::default()
                }
            });
            let w = three_planes(e, [7.0, 8.0, 9.0 + case.word(0) as f32 * 0.25]);
            let out = e.mem.alloc(16);
            let point = vec_at(e, [0.0; 4]);
            let planes = [w.planes, w.planes + 0x40, w.planes + 0x80];

            args![w.context, planes[0], planes[1], planes[2], 0u32, point, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_92_builds_the_height_field_constants_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_builds_the_height_field_constants_query;
    const HEIGHT_HALF_DOUBLE: u32 = 0x0101_1588;

    const HEIGHT_MINUS_ONE_SINGLE: u32 = 0x0101_2054;

    const HEIGHT_ZERO_SINGLE: u32 = 0x0101_1d78;

    #[test]
    fn builds_the_height_field_constants() {
        Diff::new(entry!(0x00d2_48a0, support_92_builds_the_height_field_constants_query::builds_the_height_field_constants(Ptr, Ptr, u8) -> Ptr)).goes_by_address(&[0x00d9_7440]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let (q, p, _minus_one) = [(1.0f32, 3.0f32, false), (3.0, 1.0, true)][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(HEIGHT_ZERO_SINGLE, 0);
            e.mem.set_u32(HEIGHT_MINUS_ONE_SINGLE, 0xbf80_0000);
            e.mem.set_f64(HEIGHT_HALF_DOUBLE, 0.5);
            e.register(0x00d9_7440, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            let info = e.mem.alloc(0x30);
            for (lane, value) in [2.0f32, 4.0, 8.0, 16.0 + case.word(0) as f32 * 0.25].into_iter().enumerate() {
                e.mem.set_f32(info + lane as u32 * 4, value);
            }
            e.mem.set_i32(info + 0x10, 5);
            e.mem.set_i32(info + 0x14, 4);
            e.mem.set_f32(info + 0x18, q);
            e.mem.set_f32(info + 0x1c, p);
            e.mem.set_u8(info + 0x20, 0x9b);
            let this = e.mem.alloc(0x60);
args![this, info, 0x5au32].to_vec()
}).run().assert_same();
    }
}
mod support_92_answers_the_slot_count_when_the_value_is_not_there_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_answers_the_slot_count_when_the_value_is_not_there_sdk;
    use engine_typed::havok::HAVOK;
    fn slots_00d3fd60(e: &mut Engine, words: &[u16]) -> u32 {
        let object = e.mem.alloc(0x40);
        e.mem.set_u8(object + 0x21, words.len() as u8);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u16(object + 2 + 4 * index as u32, *word);
        }
        object
    }

    #[test]
    fn answers_the_slot_count_when_the_value_is_not_there() {
        Diff::new(entry!(0x00d3_fd60, support_92_answers_the_slot_count_when_the_value_is_not_there_sdk::answers_the_slot_count_when_the_value_is_not_there(Ptr, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let first = e.mem.alloc(8);
        e.mem.set_u8(first + 2, 5);
        let object = slots_00d3fd60(e, &[0x11, 0x22, 0x33]);
args![first, object, 0x44u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_into_the_first_free_slot() {
        Diff::new(entry!(0x00d3_fda0, support_92_answers_the_slot_count_when_the_value_is_not_there_sdk::stores_into_the_first_free_slot(u32, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let object = e.mem.alloc(0x40);
        for slot in 0..4 {
            e.mem.set_u16(object + 2 + slot * 4, 7);
        }
        e.mem.set_u8(object + 0x21, 4);
        e.mem.set_u16(object + 2 + 2 * 4, 0xffff);
        e.mem.set_u16(object + 2 + 3 * 4, 0xffff);
args![0u32, object, 0x1_0042u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_92_copies_the_float_through_the_x87_stack_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_copies_the_float_through_the_x87_stack_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LARGE_FLOAT: u32 = 0x0104_da48;

    #[test]
    fn copies_the_float_through_the_x87_stack() {
        Diff::new(entry!(0x00d2_f460, support_92_copies_the_float_through_the_x87_stack_sdk::copies_the_float_through_the_x87_stack(Ptr, u32, u32, Ptr, u32, u32))).family_with_doubles(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(LARGE_FLOAT, 0x7f80_0001+case.word(0));
        let info = e.mem.alloc(0x70);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x00d3_15a0, move |e, a| {
            log.borrow_mut().push(e.mem.u32(a[4] + 4));
            Ret::default()
        });
        let this = e.mem.alloc(0x10);
args![this, 0u32, 0u32, info, 0u32, 0u32].to_vec()
}).run().assert_same();
    }
}
mod support_92_is_zero_inside_and_the_squared_distance_outside_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_is_zero_inside_and_the_squared_distance_outside_sdk;
    use engine_typed::havok::HAVOK;
    fn store_lanes_00d1bad0(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }

    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        store_lanes_00d1bad0(e, at, lanes);
        at
    }

    #[test]
    fn is_zero_inside_and_the_squared_distance_outside() {
        Diff::new(entry!(0x00d1_bad0, support_92_is_zero_inside_and_the_squared_distance_outside_sdk::is_zero_inside_and_the_squared_distance_outside(u32, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let aabb = e.mem.alloc(0x20);
        store_lanes_00d1bad0(e, aabb, [0.0, 1.0, 2.0, 9.0]);
        store_lanes_00d1bad0(e, aabb + 0x10, [4.0, 5.0, 6.0, 9.0]);

        let inside = vector(e, [2.0, 3.0, 4.0, 100.0 + case.word(0) as f32 * 0.25]);
args![aabb, inside].to_vec()
}).run().assert_same();
    }
}
mod support_92_registers_the_three_groups_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_registers_the_three_groups_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn registers_the_three_groups() {
        Diff::new(entry!(
            0x00d2_dc70,
            support_92_registers_the_three_groups_sdk::registers_the_three_groups(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00cf_bbe0, move |e, a| {
                let mut words = a.to_vec();
                for index in 0..4 {
                    words.push(e.mem.u32(a[1] + index * 4));
                }
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                log.borrow_mut().push(words);
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .goes_by_address(&[0x00cf_bbe0])
        .run()
        .assert_same();
    }
}
mod support_92_subtracts_the_products_and_the_torques_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_subtracts_the_products_and_the_torques_sdk;
    use engine_typed::havok::HAVOK;
    type Lanes = [f32; 4];

    fn store_lanes_00d22160(e: &mut Engine, at: u32, value: Lanes) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }

    fn scene(e: &mut Engine) -> Scene {
        let this = e.mem.alloc(0x40);
        put(e, this + 0x20, [1.0, 2.0, 3.0, 0.0]);
        put(e, this + 0x30, [0.0, 1.0, 0.0, 0.0]);
        let matrix_a = e.mem.alloc(0x30);
        for (row, v) in [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 10.0]]
            .iter()
            .enumerate()
        {
            put(e, matrix_a + row as u32 * 0x10, [v[0], v[1], v[2], 0.0]);
        }
        let matrix_b = e.mem.alloc(0x30);
        for (row, v) in [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]]
            .iter()
            .enumerate()
        {
            put(e, matrix_b + row as u32 * 0x10, [v[0], v[1], v[2], 0.0]);
        }
        let body_a = e.mem.alloc(0x60);
        e.mem.set_u32(body_a + 0x50, matrix_a);
        put(e, body_a, [100.0, 100.0, 100.0, 0.0]);
        let body_b = e.mem.alloc(0x60);
        e.mem.set_u32(body_b + 0x50, matrix_b);
        put(e, body_b, [10.0, 10.0, 10.0, 0.0]);
        let pair_a = e.mem.alloc(0x20);
        put(e, pair_a, [50.0, 50.0, 50.0, 0.0]);
        put(e, pair_a + 0x10, [1.0, 0.0, 0.0, 0.0]);
        let pair_b = e.mem.alloc(0x20);
        put(e, pair_b, [9.0, 9.0, 9.0, 0.0]);
        put(e, pair_b + 0x10, [0.0, 0.0, 1.0, 0.0]);
        Scene {
            this: Ptr::new(this),
            body_a: Ptr::new(body_a),
            pair_a: Ptr::new(pair_a),
            body_b: Ptr::new(body_b),
            pair_b: Ptr::new(pair_b),
        }
    }

    struct Scene {
        this: Ptr,
        body_a: Ptr,
        pair_a: Ptr,
        body_b: Ptr,
        pair_b: Ptr,
    }

    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_lanes_00d22160(e, at, v);
    }

    #[test]
    fn subtracts_the_products_and_the_torques() {
        Diff::new(entry!(0x00d2_2160, support_92_subtracts_the_products_and_the_torques_sdk::subtracts_the_products_and_the_torques(Ptr, u32, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let s = scene(e);
args![s.this, 0u32, s.body_a, s.pair_a, s.body_b, if case.word(0)==0 {s.pair_b} else {s.pair_a}].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adds_the_torques_and_leaves_the_bodies() {
        Diff::new(entry!(0x00d2_2260, support_92_subtracts_the_products_and_the_torques_sdk::adds_the_torques_and_leaves_the_bodies(Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let s = scene(e);
args![s.this, 0u32, 0u32, s.body_a, s.pair_a, s.body_b, if case.word(0)==0 {s.pair_b} else {s.pair_a}].to_vec()
}).run().assert_same();
    }
}
mod forwarded_words_streaming {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::forwarded_words_streaming::forward_inner_arguments;
    #[test]
    fn check_forward_inner_arguments() {
        Diff::new((0x00d2_7200, forward_inner_arguments as AbiFn))
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let object = e.mem.alloc(64) + 8;
                let receiver = e.mem.alloc(8);
                let table = e.mem.alloc(80);
                e.mem.set_u32(object + 24, receiver);
                e.mem.set_u32(receiver, table);
                e.mem.set_u32(table + 16, 0x0900_0004);
                e.register_double(0x0900_0004, |_, a| Ret {
                    eax: a[1],
                    ..Ret::default()
                });
                vec![object, 3, 5, 7, 9 + case.word(0)]
            })
            .run()
            .assert_same();
    }
}
mod support_92_builds_the_records_and_calls_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_builds_the_records_and_calls_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LARGE_FLOAT: u32 = 0x0104_da48;

    const SIGN_MASK: u32 = 0x010c_44d0;

    #[test]
    fn builds_the_records_and_calls() {
        Diff::new(entry!(
            0x00d2_daf0,
            support_92_builds_the_records_and_calls_utility::builds_the_records_and_calls(
                u32, u32, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00d2_f0d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (value_b, _with_second) = [(0x66u32, true), (0, false)][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + lane * 4, 0x8000_0000);
            }
            let info = e.mem.alloc(0x70);
            for word in 0..0x1c {
                e.mem.set_u32(info + word * 4, 0x1000 + word);
            }
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00d2_f0d0, move |e, a| {
                let mut words = a.to_vec();

                for word in 0..0x1c {
                    words.push(e.mem.u32(a[2] + word * 4));
                }
                for word in 0..9 {
                    words.push(e.mem.u32(a[3] + word * 4));
                }
                if a[4] != 0 {
                    for word in 0..9 {
                        words.push(e.mem.u32(a[4] + word * 4));
                    }
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            args![0x11u32, 0x22u32, info, 0x44u32 + case.word(0), value_b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_92_keeps_the_constructed_object_when_the_holder_word_is_set_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_keeps_the_constructed_object_when_the_holder_word_is_set_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install(e: &mut Engine, holder_word_c: u32) -> Scene {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0101_2054, 0xbf80_0000);
        e.set_global(0x0126_835c, 3u32);
        let stream = e.mem.alloc(0x40);
        let records = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(0x00fd_f044, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        let info = e.mem.alloc(0x80);
        for word in 0..0x20 {
            e.mem.set_u32(info + word * 4, 0x3000 + word);
        }
        let holder = e.mem.alloc(0x80);
        e.mem.set_u32(info, holder);
        e.mem.set_u32(holder, 0x5000);
        e.mem.set_u32(holder + 8, 0x5008);
        e.mem.set_u32(holder + 0xc, holder_word_c);
        for word in 0..11 {
            e.mem.set_u32(holder + 0x20 + word * 4, 0x6000 + word);
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable, 0x0900_00a1);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 0x1c, 9);
        e.mem.set_u32(object + 0x20, 0x4000_0004);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [0x00d3_3260, 0x00d0_1a60, 0x0900_00a1] {
            e.register(address, |_, _| Ret::default());
        }
        e.register_double(0x00cf_5640, move |e, a| {
            assert_eq!(e.mem.u32(a[1]), 0x5000);
            Ret {
                eax: object,
                ..Ret::default()
            }
        });
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x00d3_5770, move |e, a| {
            let mut words = a.to_vec();
            for word in 0..0x20 {
                words.push(e.mem.u32(a[0] + word * 4));
            }
            let record = e.mem.u32(a[0]);
            for word in 0..0x14 {
                words.push(e.mem.u32(record + word * 4));
            }
            for offset in [0x60, 0x70, 0x74, 0x78, 0x7c] {
                words.push(e.mem.u32(a[0] + offset));
            }
            *log.borrow_mut() = words;
            Ret {
                eax: 0x1234,
                ..Ret::default()
            }
        });
        Scene { info }
    }

    struct Scene {
        info: u32,
    }

    #[test]
    fn keeps_the_constructed_object_when_the_holder_word_is_set() {
        Diff::new(entry!(0x00d3_65d0, support_92_keeps_the_constructed_object_when_the_holder_word_is_set_vector::keeps_the_constructed_object_when_the_holder_word_is_set(Ptr, u32, u32, u32, u32) -> u32))
            .goes_by_address(&[0x00d0_1a60, 0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let scene = install(e, 0x5c5c+case.word(0));
                args![scene.info, 0u32, 0u32, 0u32, 0u32].to_vec()
            })
            .goes_by_address(&[0x00d3_3260, 0x00cf_5640, 0x00d3_5770])
            .run()
            .assert_same();
    }
}
mod support_92_transposes_and_takes_reciprocals_of_the_differences_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::pair_sorting_helpers::support_92_transposes_and_takes_reciprocals_of_the_differences_vector;
    use engine_typed::havok::HAVOK;
    fn store_lanes_00d1bad0(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }

    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        store_lanes_00d1bad0(e, at, lanes);
        at
    }

    #[test]
    fn transposes_and_takes_reciprocals_of_the_differences() {
        Diff::new(entry!(0x00d1_bb50, support_92_transposes_and_takes_reciprocals_of_the_differences_vector::transposes_and_takes_reciprocals_of_the_differences(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                store_lanes_00d1bad0(e, 0x0126_7e30, [0.0; 4]);
                store_lanes_00d1bad0(e, 0x010c_d670, [f32::from_bits(0x7f7f_ffee); 4]);
                store_lanes_00d1bad0(e, 0x010c_7170, [1.0; 4]);

                let a: Vec<[f32; 4]> = (0..4)
                    .map(|k| [1.0 + k as f32, 2.0 + k as f32, 3.0 + k as f32, 0.0])
                    .collect();
                let b: Vec<[f32; 4]> = a
                    .iter()
                    .map(|v| [v[0] + 2.0, v[1] + 4.0, v[2], 7.0 + case.word(0) as f32 * 0.25])
                    .collect();
                let mut pointers = vec![];
                for k in 0..4 {
                    pointers.push(vector(e, a[k]));
                    pointers.push(vector(e, b[k]));
                }
                let out = e.mem.alloc(0x70);
                e.mem.set_u32(out + 0x60, 0x1111);
                args![
                    out,
                    pointers[0],
                    pointers[1],
                    pointers[2],
                    pointers[3],
                    pointers[4],
                    pointers[5],
                    pointers[6],
                    pointers[7],
                    0xabcdu32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
