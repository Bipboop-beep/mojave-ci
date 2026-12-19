//! Differential fixtures for Havok counted block helpers.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_97_an_inner_node_takes_the_union_of_its_children_and_tags_them_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_an_inner_node_takes_the_union_of_its_children_and_tags_them_dispatch;
    type Vec4 = [f32; 4];

    const NODE_AT: u32 = 0x00d9_a4c0;

    fn node(tree: &Tree, index: u32) -> u32 {
        tree.nodes + 0x30 * index
    }

    fn set_box(e: &mut Engine, node: u32, min: Vec4, max: Vec4) {
        store_vec(e, node, min);
        store_vec(e, node + 0x10, max);
    }

    fn tree(e: &mut Engine) -> Tree {
        e.register(NODE_AT, |e, a| Ret {
            eax: e.mem.u32(a[0]) + 0x30 * a[1],
            ..Ret::default()
        });
        let this = e.mem.alloc(0x40);
        let nodes = e.mem.alloc(0x30 * 8);
        e.mem.set_u32(this + 0x1c, nodes);
        Tree { this, nodes }
    }

    struct Tree {
        this: u32,
        nodes: u32,
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn an_inner_node_takes_the_union_of_its_children_and_tags_them() {
        Diff::new(entry!(0x00d9_af30, support_97_an_inner_node_takes_the_union_of_its_children_and_tags_them_dispatch::an_inner_node_takes_the_union_of_its_children_and_tags_them(Ptr, u32, u32, u32)))

            .goes_by_address(&[0x00d9_a4c0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let tree = tree(e);
                let root = node(&tree, 0);
                let (left, right) = (node(&tree, 1), node(&tree, 2));
                e.mem.set_u32(root + 0x20, 1);
                e.mem.set_u32(root + 0x24, 2);
                e.mem.set_u32(left + 0x28, 0x8000_0000);
                e.mem.set_u32(right + 0x28, 0x8000_0000);
                set_box(e, left, [1.0, 5.0, 3.0, 0.0], [4.0, 6.0, 9.0, 1.0]);
                set_box(e, right, [2.0, 4.0, 2.0, 0.5], [3.0, 8.0, 10.0 + case.word(0) as f32 * 0.25, 0.0]);
                args![tree.this, root, 0x77u32, 0x7fff_ffffu32].to_vec()
            })
            .goes_by_address(&[0x00d9_af30])
            .run()
            .assert_same();
    }
}
mod support_97_the_elements_end_up_ordered_by_first_second_and_signed_fourth_word_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_elements_end_up_ordered_by_first_second_and_signed_fourth_word_dispatch;
    use engine_typed::havok::HAVOK;
    fn key_words(e: &Engine, object: u32) -> (u32, u32) {
        let first = e.mem.u32(e.mem.u32(object + 0x58) + 0xd4);
        let second = e.mem.u32(e.mem.u32(object + 0x5c) + 0xd4);
        (first, second)
    }

    fn array(e: &mut Engine, items: &[(u32, u32, u32)]) -> u32 {
        let data = e.mem.alloc(16 * items.len() as u32);
        for (i, (first, second, tail)) in items.iter().enumerate() {
            let q = object(e, *first, *second);
            e.mem.set_u32(data + 16 * i as u32, q);
            e.mem.set_u32(data + 16 * i as u32 + 4, 0xa000 + i as u32);
            e.mem.set_u32(data + 16 * i as u32 + 8, 0xb000 + i as u32);
            e.mem.set_u32(data + 16 * i as u32 + 0xc, *tail);
        }
        data
    }

    fn keys(e: &Engine, data: u32, count: u32) -> Vec<(u32, u32, i32)> {
        (0..count)
            .map(|i| {
                let q = e.mem.u32(data + 16 * i);
                let (first, second) = key_words(e, q);
                (first, second, e.mem.u32(data + 16 * i + 0xc) as i32)
            })
            .collect()
    }

    fn object(e: &mut Engine, first: u32, second: u32) -> u32 {
        let q = e.mem.alloc(0x80);
        let a = e.mem.alloc(0xe0);
        let b = e.mem.alloc(0xe0);
        e.mem.set_u32(a + 0xd4, first);
        e.mem.set_u32(b + 0xd4, second);
        e.mem.set_u32(q + 0x58, a);
        e.mem.set_u32(q + 0x5c, b);
        q
    }

    #[test]
    fn the_elements_end_up_ordered_by_first_second_and_signed_fourth_word() {
        Diff::new(entry!(0x00d9_ec40, support_97_the_elements_end_up_ordered_by_first_second_and_signed_fourth_word_dispatch::the_elements_end_up_ordered_by_first_second_and_signed_fourth_word(u32, i32, i32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let items = [
                    (5, 1, 0),
                    (3, 9, 4),
                    (5, 1, 0u32.wrapping_sub(2)),
                    (3, 2, 7),
                    (9, 0, 1),
                    (3, 2, 5),
                    (0xffff_fff0, 3, 0),
                    (1, 0xffff_ffff, 2),
                    (5, 0, 0),
                    (3, 9, 1),
                    (3, 9, 0),
                ];
                let data = array(e, &items);
                let _before = keys(e, data, items.len() as u32);
                args![data, 0u32, (items.len() - 1) as u32, 0x77u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_97_the_parent_takes_larger_first_words_and_smaller_second_words_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_parent_takes_larger_first_words_and_smaller_second_words_dispatch;
    const NODE_AT: u32 = 0x00d9_a4d0;

    fn node(tree: &Tree, index: u32) -> u32 {
        tree.nodes + 0x14 * index
    }

    fn set_box(e: &mut Engine, node: u32, words: [u16; 6]) {
        for (i, value) in words.iter().enumerate() {
            let offset = [0u32, 2, 4, 6, 8, 0xa][i];
            e.mem.set_u16(node + offset, *value);
        }
    }

    fn tree(e: &mut Engine) -> Tree {
        e.register(NODE_AT, |e, a| Ret {
            eax: e.mem.u32(a[0]) + 0x14 * (a[1] & 0xffff),
            ..Ret::default()
        });
        let this = e.mem.alloc(0x40);
        let nodes = e.mem.alloc(0x14 * 8);
        e.mem.set_u32(this + 0x1c, nodes);
        Tree { this, nodes }
    }

    struct Tree {
        this: u32,
        nodes: u32,
    }

    #[test]
    fn the_parent_takes_larger_first_words_and_smaller_second_words() {
        Diff::new(entry!(0x00d9_b450, support_97_the_parent_takes_larger_first_words_and_smaller_second_words_dispatch::the_parent_takes_larger_first_words_and_smaller_second_words(Ptr, u32, u32, u32)))

            .goes_by_address(&[0x00d9_a4d0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let tree = tree(e);
                let root = node(&tree, 0);
                let (left, right) = (node(&tree, 1), node(&tree, 2));
                e.mem.set_u16(root + 0xc, 1);
                e.mem.set_u16(root + 0xe, 2);
                e.mem.set_u16(left + 0x10, 0x8000);
                e.mem.set_u16(right + 0x10, 0x8000);
                set_box(e, left, [10, 20, 30, 5, 6, 7]);
                set_box(e, right, [12, 18, 31, 4, 9, 3]);
                args![tree.this, root, 0x1_0044u32+case.word(0), 0x7fffu32].to_vec()
            })
            .goes_by_address(&[0x00d9_b450])
            .run()
            .assert_same();
    }
}
mod support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    fn ray_fixture(e: &mut Engine) -> (u32, u32, u32) {
        e.put_vtable(0x0900_0200, &[0; 10]);
        e.mem.set_u32(0x0900_0200 + 0x20, 0x0900_0220);
        e.mem.set_u32(0x0900_0200 + 0x24, 0x0900_0224);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape, 0x0900_0200);
        let transform = e.mem.alloc(0x40);
        put(e, transform, [1.0, 0.0, 0.0, 0.0]);
        put(e, transform + 0x10, [0.0, 1.0, 0.0, 0.0]);
        put(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
        put(e, transform + 0x30, [1.0, 2.0, 3.0, 0.0]);
        let query = e.mem.alloc(0x20);
        e.mem.set_u32(query, shape);
        e.mem.set_u32(query + 8, transform);
        let ray = e.mem.alloc(0x40);
        put(e, ray, [5.0, 7.0, 9.0, 0.0]);
        put(e, ray + 0x10, [6.0, 8.0, 10.0, 0.0]);
        e.mem.set_u32(ray + 0x24, 0xabcd);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, ray);
        e.mem.set_u32(this + 0x10, 0x4321);
        (this, query, shape)
    }

    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    fn dispatch_fixture(e: &mut Engine) -> (u32, u32, u32) {
        let dispatcher = e.mem.alloc(0xc00);
        e.mem.set_u8(dispatcher + 32 * (3 + 0xd) + 5, 2);
        e.mem.set_u32(dispatcher + 0x9ac + 2 * 0x14, 0x0900_0400);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, 5);
        let arg = e.mem.alloc(0x10);
        e.mem.set_u32(arg, shape);

        e.put_vtable(0x0900_0300, &[0, 0x0900_0304]);
        let checker = e.mem.alloc(0x10);
        e.mem.set_u32(checker, 0x0900_0300);
        let flag = e.mem.alloc(8);
        e.mem.set_u8(flag, 1);
        e.register_double(0x0900_0304, move |_, _| Ret {
            eax: flag,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, checker);
        e.mem.set_u32(this + 0x10, 0x11);
        e.mem.set_u32(this + 0x14, 0x22);
        e.mem.set_u32(this + 0x18, 0x9999);
        e.mem.set_u32(this + 0x1c, 3);
        e.mem.set_u32(this + 0x20, dispatcher);
        (this, arg, flag)
    }

    #[test]
    fn the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction() {
        Diff::new(entry!(0x00d9_a070, support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction_dispatch::the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, query, _shape) = ray_fixture(e);
                let collector = e.mem.alloc(0x10);
                e.mem.set_f32(collector + 4, 0.75 + case.word(0) as f32 * 0.25);
                e.mem.set_u32(this + 0x18, collector);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x0900_0224, move |e, a| {
                    let frame: Vec<u32> = (0..10).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                    log.borrow_mut().push((a.to_vec(), frame));
                    Ret::default()
                });
                args![this, query].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_dispatching_callback_calls_the_function_the_table_picks() {
        Diff::new(entry!(0x00d9_a410, support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction_dispatch::the_dispatching_callback_calls_the_function_the_table_picks(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, arg, _flag) = dispatch_fixture(e);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x0900_0400, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret::default()
                });
                e.mem.set_u8(_flag, 1-case.word(0) as u8); args![this, arg].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_97_the_tracer_cleans_up_the_library_and_restores_the_base_vtable_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_tracer_cleans_up_the_library_and_restores_the_base_vtable_dispatch;
    use engine_typed::havok::HAVOK;
    const FREE_LIBRARY: u32 = 0x00fd_f0a8;

    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;

    const TEXT_DOT: u32 = 0x0104_4c28;

    const TEXT_DOT_DOT: u32 = 0x010a_2560;

    const TEXT_SLASH: u32 = 0x0106_3cbc;

    const TEXT_STAR: u32 = 0x0101_ffbc;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn put_text(e: &mut Engine, address: u32, text: &str) {
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(address + i as u32, byte);
        }
        e.mem.set_u8(address + text.len() as u32, 0);
    }

    #[test]
    fn the_tracer_cleans_up_the_library_and_restores_the_base_vtable() {
        Diff::new(entry!(0x00da_2930, support_97_the_tracer_cleans_up_the_library_and_restores_the_base_vtable_dispatch::the_tracer_cleans_up_the_library_and_restores_the_base_vtable(u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                for (address, text) in [
                    (TEXT_SLASH, "/"),
                    (TEXT_STAR, "*"),
                    (TEXT_DOT, "."),
                    (TEXT_DOT_DOT, ".."),
                ] {
                    put_text(e, address, text);
                }

                answer(e, GET_CURRENT_PROCESS, 0x4242);
                answer(e, FREE_LIBRARY, 1);
                answer(e, 0x0a00_0500+case.word(0)*4, 1);
                let state = e.mem.alloc(0x30);
                e.mem.set_u32(state, 0x6000);
                e.mem.set_u32(state + 4, 1);
                for slot in 2..12u32 {
                    e.mem.set_u32(state + 4 * slot, 0x0a00_0000 + 0x100 * slot);
                }
                e.mem.set_u32(state + 0x2c, 0x0a00_0500+case.word(0)*4);
                let tracer = e.mem.alloc(0x10);
                e.mem.set_u32(tracer + 8, state);
                args![tracer].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_97_close_vertices_are_welded_into_the_first_of_their_group_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_close_vertices_are_welded_into_the_first_of_their_group_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const HALF: u32 = 0x0101_1588;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RECORD_INIT: u32 = 0x00db_0060;

    const RECORD_SORT: u32 = 0x00db_06c0;

    fn empty_array(e: &mut Engine, array: u32) {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
    }

    fn empty(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        empty_array(e, array);
        array
    }

    fn install(e: &mut Engine) -> Frees {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(HALF, 0.5f64);
        e.put_vtable(0x0900_0000, &[0, 0, 0, ALLOC_SLOT, FREE_SLOT]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOC_SLOT, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(FREE_SLOT, move |_, a| {
            log.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let block = e.mem.alloc(capacity * element);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            let wanted = (capacity * 2).max(4);
            let block = e.mem.alloc(wanted * element);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, wanted);
            Ret::default()
        });
        e.register(RECORD_INIT, |e, a| {
            let low = e.mem.u32(a[1]);
            let high = e.mem.u32(a[1] + 0x10);
            e.mem.set_u32(a[0], low);
            e.mem.set_u32(a[0] + 0xc, a[2]);
            e.mem.set_u32(a[0] + 0x10, high);
            Ret::default()
        });
        e.register(RECORD_SORT, |e, a| {
            let mut records: Vec<Vec<u32>> = (0..a[1])
                .map(|i| (0..8).map(|w| e.mem.u32(a[0] + 0x20 * i + 4 * w)).collect())
                .collect();
            records.sort_by(|x, y| f32::from_bits(x[0]).total_cmp(&f32::from_bits(y[0])));
            for (i, record) in records.iter().enumerate() {
                for (w, word) in record.iter().enumerate() {
                    e.mem.set_u32(a[0] + 0x20 * i as u32 + 4 * w as u32, *word);
                }
            }
            Ret::default()
        });
        frees
    }

    fn vector_array(e: &mut Engine, vectors: &[Vec4]) -> u32 {
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(16 * vectors.len() as u32 + 16);
        for (i, v) in vectors.iter().enumerate() {
            put(e, data + 16 * i as u32, *v);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, vectors.len() as u32);
        e.mem.set_u32(array + 8, vectors.len() as u32);
        array
    }

    const ALLOC_SLOT: u32 = 0x0900_000c;

    const FREE_SLOT: u32 = 0x0900_0010;

    type Frees = crate::Observations<(u32, u32)>;

    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn close_vertices_are_welded_into_the_first_of_their_group() {
        Diff::new(entry!(0x00da_0f10, support_97_close_vertices_are_welded_into_the_first_of_their_group_geometry::close_vertices_are_welded_into_the_first_of_their_group(u32, u32, u32, f32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let vertices = [
            [1.0, 1.0, 1.0, 0.0],
            [1.05, 1.0, 1.0, 0.0],
            [5.0, 5.0, 5.0, 0.0],
            [1.02, 1.01, 1.0, 0.0],
            [5.05, 5.0, 5.0, 0.0],
            [9.0, 9.0, 9.0, 0.0],
        ];
let (vertices,tolerance,) = (&vertices, 0.2 + case.word(0) as f32 * 0.25,);

        let _frees = install(e);
        let array = vector_array(e, vertices);
        let unique = empty(e);
        let remap = empty(e);
args![array, unique, remap, tolerance].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00db_0060,0x00db_06c0,0x00c9_0940]).run().assert_same();
    }
}
mod support_97_kind_4_with_the_flag_byte_makes_a_kind_6_record_and_queues_a_job_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_kind_4_with_the_flag_byte_makes_a_kind_6_record_and_queues_a_job_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_JOB_QUEUE_LOCKED: u32 = 0x00d0_4b00;

    fn job(e: &mut Engine, kind: u8, count: u32) -> (u32, u32, u32) {
        let source = e.mem.alloc(0x80);
        for word in 0..0x20u32 {
            e.mem.set_u32(source + 4 * word, 0x2000_0000 + word);
        }
        e.mem.set_u8(source, kind);
        let p = e.mem.alloc(0x100);
        for word in 0..0x40u32 {
            e.mem.set_u32(p + 4 * word, 0x3000_0000 + word);
        }
        e.mem.set_u32(p, count);
        e.mem.set_u32(source + 0x18, p);
        let out = e.mem.alloc(0x80);
        e.mem.set_u32(out, 0x5555);
        (source, p, out)
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let log = Rc::clone(&calls);
            let address = *address;
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn kind_4_with_the_flag_byte_makes_a_kind_6_record_and_queues_a_job() {
        Diff::new(entry!(0x00d9_69e0, support_97_kind_4_with_the_flag_byte_makes_a_kind_6_record_and_queues_a_job_link::kind_4_with_the_flag_byte_makes_a_kind_6_record_and_queues_a_job(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d0_4b00]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let _queued = record(e, &[ADD_JOB_QUEUE_LOCKED]);
        let (source, p, out) = job(e, 4, 1);
        e.mem.set_u8(p + 0x58, 1);
        e.mem.set_u8(p + 0x59, 1);
        e.mem.set_u8(p + 0x21, 1);
        e.mem.set_u32(p + 0x14, 100);
        e.mem.set_u32(p + 0x30, 160);
        e.mem.set_u32(p + 0x3c, 170);
        e.mem.set_u32(p + 0x40, 180);
args![0x11u32, 0x22u32+case.word(0), source, out].to_vec()
}).run().assert_same();
    }
}
mod support_97_the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes_link;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const AXIS_MASKS: u32 = 0x010c_92e0;

    const BOX_WORD_SCALE: u32 = 0x011b_6de0;

    const FLOAT_MAX: u32 = 0x00c9_8210;

    const FLOAT_MIN: u32 = 0x00c9_e0f0;

    const HIGH_WEIGHT: u32 = 0x010c_d644;

    const MARGIN: u32 = 0x0102_90b0;

    const ONES: u32 = 0x010c_7170;

    const SIXTEEN_BIT_RANGE: u32 = 0x0102_17d0;

    const ZERO_LANE_FAR: u32 = 0x0104_da48;

    const ZERO_LANE_NEAR: u32 = 0x0104_e148;

    fn collector(e: &mut Engine, length: f32) -> (u32, Ids, Rc<RefCell<u32>>) {
        e.put_vtable(0x0900_0000, &[0, ID_SLOT, BYTE_SLOT, LENGTH_SLOT]);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, 0x0900_0000);
        let ids: Ids = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&ids);
        e.register_double(ID_SLOT, move |_, a| {
            log.borrow_mut().push(a[2]);
            Ret::default()
        });
        let bytes = Rc::new(RefCell::new(0u32));
        let counter = Rc::clone(&bytes);
        e.register_double(BYTE_SLOT, move |_, _| {
            *counter.borrow_mut() += 1;
            Ret::default()
        });
        e.register_double(LENGTH_SLOT, move |_, _| Ret {
            st0: f64::from(length),
            ..Ret::default()
        });
        (object, ids, bytes)
    }

    fn constants(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(SIXTEEN_BIT_RANGE, 65535.0f64);
        e.set_global(MARGIN, 0.25f64);
        for (lane, mask) in [1u32, 2, 4, 8].iter().enumerate() {
            e.set_global(AXIS_MASKS + 4 * lane as u32, *mask);
        }
        e.set_global(HIGH_WEIGHT, 65536.0f32);
        e.set_global(ZERO_LANE_NEAR, 0xff7f_ffeeu32);
        e.set_global(ZERO_LANE_FAR, 0x7f7f_ffeeu32);
        for lane in 0..4u32 {
            e.set_global(BOX_WORD_SCALE + 4 * lane, 1.0f32);
            e.set_global(ONES + 4 * lane, 1.0f32);
        }

        e.register(FLOAT_MAX, |_, a| {
            let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
            Ret {
                st0: f64::from(if second < first { first } else { second }),
                ..Ret::default()
            }
        });
        e.register(FLOAT_MIN, |_, a| {
            let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
            Ret {
                st0: f64::from(if second <= first { second } else { first }),
                ..Ret::default()
            }
        });
    }

    fn entry(e: &mut Engine, address: u32, min: [u16; 3], max: [u16; 3], id: u32) {
        for lane in 0..3u32 {
            e.mem.set_u16(address + 2 * lane, min[lane as usize]);
            e.mem.set_u16(address + 8 + 2 * lane, max[lane as usize]);
        }
        e.mem.set_u16(address + 6, id as u16);
        e.mem.set_u16(address + 14, (id >> 16) as u16);
    }

    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }

    const BYTE_SLOT: u32 = 0x0900_0008;

    const ID_SLOT: u32 = 0x0900_0004;

    type Ids = Rc<RefCell<Vec<u32>>>;

    const LENGTH_SLOT: u32 = 0x0900_000c;

    #[test]
    fn the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes() {
        Diff::new(entry!(0x00d9_8630, support_97_the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes_link::the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let a = e.mem.alloc(0x30);
        let b = e.mem.alloc(0x30);
        let out = e.mem.alloc(8);
        let fill = |e: &mut Engine, base: u32, vectors: [Vec4; 3]| {
            for (i, v) in vectors.iter().enumerate() {
                store_vec(e, base + 16 * i as u32, *v);
            }
        };
        let zero = [0.0; 4];
        fill(e, b, [zero; 3]);

        fill(e, a, [[1.0; 4], [0.0; 4], [-1.0; 4]]);
args![out, b, a, 0xfu32-case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_wrapper_scans_with_the_bounds_of_its_object() {
        Diff::new(entry!(0x00d9_9fc0, support_97_the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes_link::the_wrapper_scans_with_the_bounds_of_its_object(u32, u32, u32, f32, f32, f32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        constants(e);
        let (object, _ids, _) = collector(e, 0.0);
        let base = e.mem.alloc(0x40);
        entry(e, base, [0, 4, 4], [1, 8, 8], 0x77);
        let leaf = e.mem.alloc(8);
        e.mem.set_u32(leaf, 0);
        e.mem.set_u32(leaf + 4, 1);
        let p = e.mem.alloc(0x60);
        e.mem.set_u32(p, leaf);
        e.mem.set_u32(p + 0x1c, base);
        put(e, p + 0x30, [0.0; 4]);
        put(e, p + 0x40, [65535.0, 1.0, 1.0, 1.0]);
        let origin = e.mem.alloc(0x20);
        put(e, origin, [0.0, 6.0, 6.0, 0.0]);
        let direction = e.mem.alloc(0x20);
        put(e, direction, [1.0, 0.0, 0.0, 0.0]);
args![p, origin, direction, 0.0f32, 100.0f32, 1.0f32 + case.word(0) as f32 * 0.25, object].to_vec()
}).goes_by_address(&[0x00d9_86c0])
.run().assert_same();
    }
}
mod support_97_weld_rewrites_the_vertices_and_drops_degenerate_triangles_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_weld_rewrites_the_vertices_and_drops_degenerate_triangles_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const HALF: u32 = 0x0101_1588;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RECORD_INIT: u32 = 0x00db_0060;

    const RECORD_SORT: u32 = 0x00db_06c0;

    fn empty_array(e: &mut Engine, array: u32) {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
    }

    fn empty(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        empty_array(e, array);
        array
    }

    fn geometry(e: &mut Engine, vertices: &[Vec4], triangles: &[[u32; 4]]) -> u32 {
        let geometry = e.mem.alloc(0x20);
        let data = e.mem.alloc(16 * vertices.len() as u32 + 16);
        for (i, v) in vertices.iter().enumerate() {
            put(e, data + 16 * i as u32, *v);
        }
        e.mem.set_u32(geometry, data);
        e.mem.set_u32(geometry + 4, vertices.len() as u32);
        e.mem.set_u32(geometry + 8, vertices.len() as u32);
        let tri = e.mem.alloc(16 * triangles.len() as u32 + 16);
        for (i, t) in triangles.iter().enumerate() {
            for (w, word) in t.iter().enumerate() {
                e.mem.set_u32(tri + 16 * i as u32 + 4 * w as u32, *word);
            }
        }
        e.mem.set_u32(geometry + 0xc, tri);
        e.mem.set_u32(geometry + 0x10, triangles.len() as u32);
        e.mem.set_u32(geometry + 0x14, triangles.len() as u32);
        geometry
    }

    fn install(e: &mut Engine) -> Frees {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(HALF, 0.5f64);
        e.put_vtable(0x0900_0000, &[0, 0, 0, ALLOC_SLOT, FREE_SLOT]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOC_SLOT, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(FREE_SLOT, move |_, a| {
            log.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let block = e.mem.alloc(capacity * element);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            let wanted = (capacity * 2).max(4);
            let block = e.mem.alloc(wanted * element);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, wanted);
            Ret::default()
        });
        e.register(RECORD_INIT, |e, a| {
            let low = e.mem.u32(a[1]);
            let high = e.mem.u32(a[1] + 0x10);
            e.mem.set_u32(a[0], low);
            e.mem.set_u32(a[0] + 0xc, a[2]);
            e.mem.set_u32(a[0] + 0x10, high);
            Ret::default()
        });
        e.register(RECORD_SORT, |e, a| {
            let mut records: Vec<Vec<u32>> = (0..a[1])
                .map(|i| (0..8).map(|w| e.mem.u32(a[0] + 0x20 * i + 4 * w)).collect())
                .collect();
            records.sort_by(|x, y| f32::from_bits(x[0]).total_cmp(&f32::from_bits(y[0])));
            for (i, record) in records.iter().enumerate() {
                for (w, word) in record.iter().enumerate() {
                    e.mem.set_u32(a[0] + 0x20 * i as u32 + 4 * w as u32, *word);
                }
            }
            Ret::default()
        });
        frees
    }

    const ALLOC_SLOT: u32 = 0x0900_000c;

    const FREE_SLOT: u32 = 0x0900_0010;

    type Frees = Rc<RefCell<Vec<(u32, u32)>>>;

    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn weld_rewrites_the_vertices_and_drops_degenerate_triangles() {
        Diff::new(entry!(0x00da_12b0, support_97_weld_rewrites_the_vertices_and_drops_degenerate_triangles_link::weld_rewrites_the_vertices_and_drops_degenerate_triangles(u32, f32, u8, u32, u32))).goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let _frees = install(e);
        let vertices = [
            [1.0, 1.0, 1.0, 0.0],
            [1.05, 1.0, 1.0, 0.0],
            [5.0, 5.0, 5.0, 0.0],
            [1.02, 1.01, 1.0, 0.0],
            [5.05, 5.0, 5.0, 0.0],
            [9.0, 9.0, 9.0, 0.0],
        ];
        let triangles = [
            [0, 2, 5, 0xa0],
            [0, 1, 3, 0xa1],
            [2, 4, 5, 0xa2],
            [1, 2, 5, 0xa3],
        ];
        let geometry = geometry(e, &vertices, &triangles);
        let vertex_remap = empty(e);
        let triangle_remap = empty(e);
args![geometry, 0.2f32 + case.word(0) as f32 * 0.25, 0u32, vertex_remap, triangle_remap].to_vec()
}).goes_by_address(&[0x00da_0f10, 0x00da_0ba0])
.run().assert_same();
    }
}
mod support_97_the_loop_walk_finds_what_the_recursive_walk_finds_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_loop_walk_finds_what_the_recursive_walk_finds_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AXIS_MASKS: u32 = 0x010c_92e0;

    const FLOAT_MAX: u32 = 0x00c9_8210;

    const FLOAT_MIN: u32 = 0x00c9_e0f0;

    const MARGIN: u32 = 0x0102_90b0;

    const SIXTEEN_BIT_RANGE: u32 = 0x0102_17d0;

    fn collector(e: &mut Engine, length: f32) -> (u32, Log) {
        e.put_vtable(0x0900_0000, &[0, ID_SLOT, FINISH_SLOT, LENGTH_SLOT]);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, 0x0900_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let hits = Rc::clone(&log);
        e.register_double(ID_SLOT, move |_, a| {
            hits.borrow_mut().push(vec![4, a[1], a[2]]);
            Ret::default()
        });
        let finishes = Rc::clone(&log);
        e.register_double(FINISH_SLOT, move |_, a| {
            finishes.borrow_mut().push(vec![8, a[1]]);
            Ret::default()
        });
        e.register_double(LENGTH_SLOT, move |_, _| Ret {
            st0: f64::from(length),
            ..Ret::default()
        });
        (object, log)
    }

    fn constants(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(0x0101_1d78u32, 0.0f32);
        e.set_global(0x0101_7718u32, 3.0f32);
        e.set_global(0x0101_6248u32, 0.5f32);
        e.set_global(0x0101_2068u32, 1.0f32);
        e.set_global(0x0107_18c0u32, f32::from_bits(0x3727_c5ac));
        e.set_global(SIXTEEN_BIT_RANGE, 65535.0f64);
        e.set_global(0x0103_2980u32, f64::from_bits(0x3f1a_36e2_e000_0000));
        e.set_global(0x010c_d644u32, f32::from_bits(0x5a0e_1bca));
        e.set_global(0x0104_e148u32, 0xff7f_ffeeu32);
        e.set_global(0x0104_da48u32, 0x7f7f_ffeeu32);
        e.set_global(0x010d_4080u32, f32::from_bits(0x3780_0080));
        for (lane, mask) in [1u32, 2, 4, 8].iter().enumerate() {
            e.set_global(AXIS_MASKS + 4 * lane as u32, *mask);
        }
        for lane in 0..4u32 {
            e.set_global(0x010c_7170 + 4 * lane, 1.0f32);
            e.set_global(0x011b_6de0 + 4 * lane, f32::from_bits(0x3780_0080));
            e.set_global(0x010c_71c0 + 4 * lane, 3.0f32);
            e.set_global(0x010c_71d0 + 4 * lane, 0.5f32);
            e.set_global(
                0x010c_4c10 + 4 * lane,
                if lane < 3 { 0xffff_ffffu32 } else { 0 },
            );
        }
    }

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 33) as u32
        }

        fn below(&mut self, limit: u32) -> u32 {
            self.next() % limit
        }
    }

    fn random_tree(e: &mut Engine, rng: &mut Lcg) -> (u32, u32) {
        let axis = rng.below(3) as usize;
        let low = 20000 + rng.below(10000);
        let high = low + rng.below(20000);
        let base = e.mem.alloc(0x100);
        for i in 0..8u32 {
            let mut min = [rng.below(50000), rng.below(50000), rng.below(50000)];
            let mut max = [0, 1, 2].map(|k| (min[k] + 100 + rng.below(15000)).min(65535));

            if i < 4 {
                min[axis] = rng.below(low - 300);
                max[axis] = (min[axis] + 100 + rng.below(low - 200 - min[axis])).min(low - 100);
            } else {
                min[axis] = high + 200 + rng.below(65000 - high - 200);
                max[axis] = (min[axis] + 100 + rng.below(65535 - min[axis] - 100)).min(65535);
            }
            entry(
                e,
                base + 16 * i,
                min.map(|w| w as u16),
                max.map(|w| w as u16),
                i + 1,
            );
        }
        let nodes = e.mem.alloc(0x20);
        e.mem.set_u32(nodes, 0x8000_0008 | axis as u32);
        e.mem.set_u32(nodes + 4, low | (high << 16));
        for (i, first) in [0u32, 4].iter().enumerate() {
            e.mem.set_u32(nodes + 8 + 8 * i as u32, *first);
            e.mem.set_u32(nodes + 12 + 8 * i as u32, 4);
        }
        (nodes, base)
    }

    fn router(e: &mut Engine) -> (u32, u32) {
        let region = e.mem.alloc(0x4000);
        let router = e.mem.alloc(8);
        e.mem.set_u32(router, region);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (router, region)
    }

    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        crate::store_vec(e, at, lanes);
        at
    }

    const FINISH_SLOT: u32 = 0x0900_0008;

    const ID_SLOT: u32 = 0x0900_0004;

    const LENGTH_SLOT: u32 = 0x0900_000c;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn entry(e: &mut Engine, address: u32, min: [u16; 3], max: [u16; 3], id: u32) {
        for lane in 0..3u32 {
            e.mem.set_u16(address + 2 * lane, min[lane as usize]);
            e.mem.set_u16(address + 8 + 2 * lane, max[lane as usize]);
        }
        e.mem.set_u16(address + 6, id as u16);
        e.mem.set_u16(address + 14, (id >> 16) as u16);
    }

    #[test]
    fn the_loop_walk_finds_what_the_recursive_walk_finds() {
        Diff::new(entry!(0x00d9_86c0, support_97_the_loop_walk_finds_what_the_recursive_walk_finds_numeric::the_loop_walk_finds_what_the_recursive_walk_finds(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, u32)))
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let mut rng = Lcg(0x1234_5678_9abc_def0);

                constants(e);
                e.set_global(MARGIN, 0.25f64);
                e.register_double(FLOAT_MAX, |_, a| {
                    let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
                    Ret {
                        st0: f64::from(if second < first { first } else { second }),
                        ..Ret::default()
                    }
                });
                e.register_double(FLOAT_MIN, |_, a| {
                    let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
                    Ret {
                        st0: f64::from(if second <= first { second } else { first }),
                        ..Ret::default()
                    }
                });
                router(e);
                let (root, base) = random_tree(e, &mut rng);
                let from = [0, 1, 2].map(|_| rng.below(70000) as f32 - 3000.0);
                let to = [0, 1, 2].map(|_| rng.below(70000) as f32 - 3000.0);
                let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
                let length =
                    (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
                let direction = [delta[0] / length, delta[1] / length, delta[2] / length, 0.0];
                let (object, _log) = collector(e, 1000.0);
                let scale = vector(e, [65535.0, 65535.0, 65535.0 + case.word(0) as f32 * 0.25, 0.0]);
                let offset = vector(e, [0.0; 4]);
                let origin = vector(e, [from[0], from[1], from[2], 0.0]);
                let aim = vector(e, direction);
                args![0u32, root, base, scale, offset, origin, aim, 0.0f32, length, length, object]
                    .to_vec()
            })
            .goes_by_address(&[0x00c9_e0f0])
            .goes_by_address(&[0x00c9_8210, 0x00d9_86c0])
            .run()
            .assert_same();
    }
}
mod support_97_the_second_bisection_compares_the_rounded_middle_with_the_step_limit_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_second_bisection_compares_the_rounded_middle_with_the_step_limit_numeric;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_1588;

    const LOWER_START: u32 = 0x0101_7b78;

    const OFFSET: u32 = 0x0103_5718;

    const ONE: u32 = 0x0101_2068;

    const SECOND_ADDEND: u32 = 0x011b_1bd0;

    const UPPER_START: u32 = 0x0105_0cb0;

    #[test]
    fn the_second_bisection_compares_the_rounded_middle_with_the_step_limit() {
        Diff::new(
            entry!(0x00d9_74f0, support_97_the_second_bisection_compares_the_rounded_middle_with_the_step_limit_numeric::the_second_bisection_compares_the_rounded_middle_with_the_step_limit() -> f32),
        )
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let second_addend: f32 = 0.0;

                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(LOWER_START, 10.0f32);
                e.set_global(UPPER_START, 11.0f32);
                e.set_global(ONE, 1.0f32 + case.word(0) as f32 * 0.25);
                e.set_global(HALF, 0.5f64);
                e.set_global(OFFSET, 11.0f64);
                for lane in 0..4 {
                    e.set_global(SECOND_ADDEND + 4 * lane, second_addend);
                }

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_97_the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb_object;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_1588;

    const LOWER_START: u32 = 0x0101_7b78;

    const OFFSET: u32 = 0x0103_5718;

    const ONE: u32 = 0x0101_2068;

    const SECOND_ADDEND: u32 = 0x011b_1bd0;

    const UPPER_START: u32 = 0x0105_0cb0;

    #[test]
    fn the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb() {
        Diff::new(entry!(0x00d9_7440, support_97_the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb_object::the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb() -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let second_addend: f32 = 196608.0;

                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(LOWER_START, 10.0f32);
                e.set_global(UPPER_START, 11.0f32);
                e.set_global(ONE, 1.0f32 + case.word(0) as f32 * 0.25);
                e.set_global(HALF, 0.5f64);
                e.set_global(OFFSET, 11.0f64);
                for lane in 0..4 {
                    e.set_global(SECOND_ADDEND + 4 * lane, second_addend);
                }

                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod quantized_rays_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::quantized_rays_havok;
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
    fn quantized_rays_cast() {
        Diff::new(entry!(0x00d9_8ca0,quantized_rays_havok::cast(u32, u32, u32, u32, u32) ->u32))
            .local_at(0x0200_0004, 1, 1)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let [a, b, c, d, u, v, w, x] = buffers(e);
                for i in 0..4 {
                    e.mem.set_u32(0x0126_8550 + 4 * i, u32::MAX);
                }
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
                values(
                    e,
                    c,
                    &[-1., 2., 3., 0., 10. + case.word(0) as f32, 2., 3., 0.],
                );
                values(e, d, &[10., 2., 3., 0.]);
                args![a, b, c, d, w].to_vec()
            })
            .goes_by_address(&[0x00c8_5750])
            .run()
            .assert_same();
    }

    #[test]
    fn quantized_rays_packet() {
        Diff::new(
            entry!(0x00d9_9570,quantized_rays_havok::packet(u32, u32, u32, u32, u32, u32) ->u32),
        )
        .local_at(0x0200_0004, 2, 16)
        .local_at(0x0200_0008, 1, 16)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            for i in 0..4 {
                e.mem.set_u32(0x0126_8550 + 4 * i, u32::MAX);
            }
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
            for i in 0..4 {
                e.mem.set_u32(0x0126_8460 + 4 * i, u32::MAX);
                e.mem.set_f32(c + 4 * i, -1.);
                e.mem.set_f32(d + 4 * i, 10. + case.word(0) as f32);
            }
            args![a, b, c, d, w, 0u32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::scalar_havok;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    #[test]
    fn equal_triplet() {
        Diff::new(entry!(0x00d9_e2b0, scalar_havok::equal_triplet(Ptr, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|e, c| vec![record(e, c.word(0)), record(e, c.word(0)), record(e, 1)])
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_keyframed_rigid_motion_finish_loaded_object() {
        Diff::new(entry!(
            0x00da_08e0,
            scalar_havok::hkp_keyframed_rigid_motion_finish_loaded_object(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_max_size_motion_finish_loaded_object() {
        Diff::new(entry!(
            0x00da_0920,
            scalar_havok::hkp_max_size_motion_finish_loaded_object(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
    }
}
mod support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const FIND_CLOSE: u32 = 0x00fd_f064;

    const FIND_FIRST_FILE: u32 = 0x00fd_f070;

    const FIND_NEXT_FILE: u32 = 0x00fd_f068;

    const GET_FILE_ATTRIBUTES: u32 = 0x00fd_f160;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NATIVE_PATH_POINTER: u32 = 0x011b_3dc0;

    const STRING_BUFFER_APPEND: u32 = 0x00d6_1df0;

    const STRING_BUFFER_ENDS_WITH: u32 = 0x00d6_1700;

    const STRING_BUFFER_FROM_TEXT: u32 = 0x00d6_1a50;

    const STRING_BUFFER_NEW: u32 = 0x00cb_bd80;

    const STRING_BUFFER_REPLACE: u32 = 0x00d6_1840;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_COPY: u32 = 0x00cb_1160;

    const TEXT_DOT: u32 = 0x0104_4c28;

    const TEXT_DOT_DOT: u32 = 0x010a_2560;

    const TEXT_SLASH: u32 = 0x0106_3cbc;

    const TEXT_STAR: u32 = 0x0101_ffbc;

    const UNIX_EPOCH_FILETIME: u64 = 0x019d_b1de_d53e_8000;

    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;

    const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;

    const LOAD_LIBRARY: u32 = 0x00fd_f0b0;

    const OUTPUT_DEBUG_STRING: u32 = 0x00fd_f16c;

    type Item = (&'static str, u32, u64);

    fn entry_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 0xc, 0xa_110c);
        array
    }

    fn install(e: &mut Engine, attributes: u32, items: &[Item]) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, ALLOCATOR_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        answer(e, MEMORY_ROUTER, router);
        answer(e, ALLOCATOR_FREE, 0);
        e.register(STRING_BUFFER_NEW, |e, a| {
            let text = e.mem.alloc(0x40);
            e.mem.set_u32(a[0], text);
            e.mem.set_u32(a[0] + 4, 1);
            e.mem.set_u32(a[0] + 8, 0x40);
            Ret::default()
        });
        e.register(STRING_BUFFER_FROM_TEXT, |e, a| {
            let text = e.mem.alloc(0x40);
            let copy = read_text(e, a[1]);
            put_text(e, text, &copy);
            e.mem.set_u32(a[0], text);
            e.mem.set_u32(a[0] + 4, copy.len() as u32 + 1);
            e.mem.set_u32(a[0] + 8, 0x8000_0040);
            Ret::default()
        });
        e.register(STRING_BUFFER_REPLACE, |e, a| {
            let mut at = e.mem.u32(a[0]);
            while e.mem.u8(at) != 0 {
                if u32::from(e.mem.u8(at)) == a[1] {
                    e.mem.set_u8(at, a[2] as u8);
                }
                at += 1;
            }
            Ret::default()
        });
        e.register(STRING_BUFFER_ENDS_WITH, |e, a| {
            let text = read_text(e, e.mem.u32(a[0]));
            let tail = read_text(e, a[1]);
            u32::from(text.ends_with(&tail)).into_ret()
        });
        e.register(STRING_BUFFER_APPEND, |e, a| {
            let text = e.mem.u32(a[0]);
            let mut joined = read_text(e, text);
            joined.push_str(&read_text(e, a[1]));
            put_text(e, text, &joined);
            e.mem.set_u32(a[0] + 4, joined.len() as u32 + 1);
            Ret::default()
        });
        e.mem.set_u32(NATIVE_PATH_POINTER, 0x0900_0300);
        e.register(0x0900_0300, |e, a| {
            let text = e.mem.alloc(0x40);
            put_text(e, text, &format!("C:\\{}", read_text(e, a[0])));
            e.mem.set_u32(a[1], text);
            e.mem.set_u32(a[1] + 4, read_text(e, text).len() as u32 + 1);
            e.mem.set_u32(a[1] + 8, 0x40);
            Ret::default()
        });
        answer(e, GET_FILE_ATTRIBUTES, attributes);
        e.register(STRING_COMPARE, |e, a| {
            let left = read_text(e, a[0]);
            let right = read_text(e, a[1]);
            (left.cmp(&right) as i32 as u32).into_ret()
        });
        e.register(STRING_COPY, |e, a| {
            let copy = e.mem.alloc(0x40);
            let text = read_text(e, a[0]);
            put_text(e, copy, &text);
            copy.into_ret()
        });
        e.register(ARRAY_GROW, |e, a| {
            let array = a[1];
            let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) * 2 + 2;
            let block = e.mem.alloc(capacity * 12);
            for byte in 0..e.mem.u32(array + 4) * 12 {
                let value = e.mem.u8(e.mem.u32(array) + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let pending = Rc::new(RefCell::new(items.to_vec()));
        let first = pending.clone();
        e.register_double(FIND_FIRST_FILE, move |e, a| {
            if first.borrow().is_empty() {
                return Ret {
                    eax: 0xffff_ffff,
                    ..Ret::default()
                };
            }
            let item = first.borrow_mut().remove(0);
            deliver(e, a[1], &item);
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
        e.register_double(FIND_NEXT_FILE, move |e, a| {
            if pending.borrow().is_empty() {
                return Ret::default();
            }
            let item = pending.borrow_mut().remove(0);
            deliver(e, a[1], &item);
            Ret {
                eax: 1,
                ..Ret::default()
            }
        });
        answer(e, FIND_CLOSE, 1);
    }

    fn put_text(e: &mut Engine, address: u32, text: &str) {
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(address + i as u32, byte);
        }
        e.mem.set_u8(address + text.len() as u32, 0);
    }

    const ALLOCATOR_FREE: u32 = 0x0900_0010;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn deliver(e: &mut Engine, find: u32, item: &Item) {
        e.mem.set_u32(find, item.1);
        e.mem.set_u32(find + 0x14, item.2 as u32);
        e.mem.set_u32(find + 0x18, (item.2 >> 32) as u32);
        put_text(e, find + 0x2c, item.0);
    }

    fn read_text(e: &Engine, address: u32) -> String {
        let mut text = String::new();
        let mut at = address;
        while e.mem.u8(at) != 0 {
            text.push(e.mem.u8(at) as char);
            at += 1;
        }
        text
    }

    fn debug_help(e: &mut Engine, module: u32, missing: &'static [u32]) {
        e.mem.set_u32(0x011b_76d0, 0x010d_4c54);
        answer(e, LOAD_LIBRARY, module);
        e.register_double(GET_PROC_ADDRESS, move |_, a| {
            if missing.contains(&a[1]) {
                0u32.into_ret()
            } else {
                (0x0a00_0000 + (a[1] & 0xffff)).into_ret()
            }
        });
        answer(e, OUTPUT_DEBUG_STRING, 0);
        answer(e, GET_CURRENT_PROCESS, 0x4242);
        answer(e, 0x0a00_0000 + (0x010d_4ce4 & 0xffff), 0x5);
        answer(e, 0x0a00_0000 + (0x010d_4cd4 & 0xffff), 0);
        answer(e, 0x0a00_0000 + (0x010d_4d90 & 0xffff), 1);
    }

    #[test]
    fn a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped() {
        Diff::new(entry!(0x00da_25a0, support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped_sdk::a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped(u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        for (address, text) in [
            (TEXT_SLASH, "/"),
            (TEXT_STAR, "*"),
            (TEXT_DOT, "."),
            (TEXT_DOT_DOT, ".."),
        ] {
            put_text(e, address, text);
        }

        let items: [Item; 5] = [
            (".", 0x10, 0),
            ("..", 0x10, 0),
            ("a.txt", 0x20, UNIX_EPOCH_FILETIME + 5 * 10_000_000 + 9),
            ("sub", 0x10, 0x1234),

            ("old", 0x20, UNIX_EPOCH_FILETIME - 3 * 10_000_000),
        ];
        install(e, 0x10, &items);
        let path = e.mem.alloc(0x40);
        put_text(e, path, if case.word(0)==0 {"data\\meshes"} else {"data\\sound"});
        let entries = entry_array(e);
args![path, entries].to_vec()
}).goes_by_address(&[0x00cb_bd80, 0x00d6_1a50, 0x00d6_1840, 0x00d6_1700, 0x00d6_1df0, 0x00cb_0fa0, 0x00cb_1160])
.run().assert_same();
    }

    #[test]
    fn the_library_is_loaded_and_its_entry_points_stored_in_order() {
        Diff::new(entry!(0x00da_2840, support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped_sdk::the_library_is_loaded_and_its_entry_points_stored_in_order(u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        for (address, text) in [
            (TEXT_SLASH, "/"),
            (TEXT_STAR, "*"),
            (TEXT_DOT, "."),
            (TEXT_DOT_DOT, ".."),
        ] {
            put_text(e, address, text);
        }

        debug_help(e, 0x6000+case.word(0), &[]);
        let state = e.mem.alloc(0x30);
args![state].to_vec()
}).run().assert_same();
    }
}
mod support_97_an_element_is_appended_with_the_running_counter_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_an_element_is_appended_with_the_running_counter_sdk;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn setup(e: &mut Engine, capacity_word: u32, size: u32) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x20, data);
        e.mem.set_u32(this + 0x24, size);
        e.mem.set_u32(this + 0x28, capacity_word);
        e.mem.set_u32(this + 0xc, 7);
        (this, allocator)
    }

    #[test]
    fn an_element_is_appended_with_the_running_counter() {
        Diff::new(entry!(0x00d9_e3f0, support_97_an_element_is_appended_with_the_running_counter_sdk::an_element_is_appended_with_the_running_counter(Ptr, u32, u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (this, _) = setup(e, 4, 1);
        e.register(ARRAY_GROW, |_, _| panic!("no growth wanted"));
args![this, 0x11u32, 0x22u32, 0x33u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_97_the_counted_block_frees_each_pointer_and_then_itself_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_counted_block_frees_each_pointer_and_then_itself_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ADD_JOB_QUEUE_LOCKED: u32 = 0x00d0_4b00;

    const FREE_SLOT: u32 = 0x0900_0008;

    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let log = Rc::clone(&calls);
            let address = *address;
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }

    fn router(e: &mut Engine) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn pair(e: &mut Engine) -> (u32, u32) {
        let owner = e.mem.alloc(0x40);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x28, table);
        for slot in 0..8u32 {
            e.mem.set_u32(table + 4 * slot, 0xe000 + slot);
        }
        let outer = e.mem.alloc(0x10);
        e.mem.set_u32(outer, owner);
        let source = e.mem.alloc(0x90);
        for word in 0..0x24u32 {
            e.mem.set_u32(source + 4 * word, 0x1000_0000 + word);
        }
        e.mem.set_u32(source + 0x1c, outer);
        let destination = e.mem.alloc(0x90);
        e.mem.set_u16(source + 0x10, 3);
        (source, destination)
    }

    fn set_kind(e: &mut Engine, source: u32, kind: u8) {
        e.mem.set_u8(source, kind);
    }

    fn source_00d967a0(e: &mut Engine, kind: u8, total: u16, part: u16) -> u32 {
        let source = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 8, 0xbeef);
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x28, table);
        let outer = e.mem.alloc(8);
        e.mem.set_u32(outer, owner);
        e.mem.set_u8(source, kind);
        e.mem.set_u16(source + 0x10, 2);
        e.mem.set_u32(source + 0x14, 0x1414);
        e.mem.set_u32(source + 0x1c, outer);
        e.mem.set_u16(source + 0x24, 7);
        e.mem.set_u16(source + 0x28, total);
        e.mem.set_u16(source + 0x2a, part);
        e.mem.set_u32(source + 0x40, 0x1000);
        source
    }

    fn shared_source_00d968e0(e: &mut Engine, kind: u8, count: u32) -> (u32, u32) {
        let source = e.mem.alloc(0x40);
        let shared = e.mem.alloc(8);
        e.mem.set_u32(shared + 4, count);
        e.mem.set_u8(source, kind);
        e.mem.set_u16(source + 0x10, 0x1234);
        e.mem.set_u32(source + 0x14, 1);
        e.mem.set_u32(source + 0x18, 2);
        e.mem.set_u32(source + 0x1c, 3);
        e.mem.set_u32(source + 0x20, shared);
        (source, shared)
    }

    #[test]
    fn the_counted_block_frees_each_pointer_and_then_itself() {
        Diff::new(entry!(0x00d9_65b0, support_97_the_counted_block_frees_each_pointer_and_then_itself_sdk::the_counted_block_frees_each_pointer_and_then_itself(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        router(e);
        let _frees = record(e, &[FREE_SLOT]);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, 2);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, 0xa000);
        e.mem.set_u32(this + 0x10, 0xb000+4*case.word(0));
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_callback_copies_the_record_and_looks_up_the_table_entry() {
        Diff::new(entry!(0x00d9_6600, support_97_the_counted_block_frees_each_pointer_and_then_itself_sdk::the_callback_copies_the_record_and_looks_up_the_table_entry(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (source, destination) = pair(e);
        set_kind(e, source, 2+case.word(0) as u8);
args![0u32, 0u32, source, destination].to_vec()
}).run().assert_same();
    }

    #[test]
    fn splits_kind_0xd_by_the_part_size() {
        Diff::new(entry!(0x00d9_67a0, support_97_the_counted_block_frees_each_pointer_and_then_itself_sdk::splits_kind_0xd_by_the_part_size(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let source = source_00d967a0(e, 0xd, 10+case.word(0) as u16, 3);
        let destination = e.mem.alloc(0x100);
args![0u32, 0u32, source, destination].to_vec()
}).run().assert_same();
    }

    #[test]
    fn answers_one_for_other_kinds_and_for_a_shared_count_above_one() {
        Diff::new(entry!(0x00d9_68e0, support_97_the_counted_block_frees_each_pointer_and_then_itself_sdk::answers_one_for_other_kinds_and_for_a_shared_count_above_one(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let destination = e.mem.alloc(0x80);
        let (other, _) = shared_source_00d968e0(e, 4-case.word(0) as u8, 1);
args![0u32, 0u32, other, destination].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_queue_helper_builds_the_kind_5_record() {
        Diff::new(entry!(0x00d9_6970, support_97_the_counted_block_frees_each_pointer_and_then_itself_sdk::the_queue_helper_builds_the_kind_5_record(u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0, 0x1000);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(ADD_JOB_QUEUE_LOCKED, move |e, a| {
            let words: Vec<u32> = (0..8).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
            log.borrow_mut().push((
                a.to_vec(),
                words,
                e.mem.u8(a[2]),
                e.mem.u8(a[2] + 1),
                e.mem.u8(a[2] + 2),
            ));
            Ret::default()
        });
        let source = e.mem.alloc(0x40);
        e.mem.set_u16(source + 0x10, 0x1111);
        e.mem.set_u32(source + 0x14, 0x14);
        e.mem.set_u32(source + 0x18, 0x18);
        e.mem.set_u32(source + 0x1c, 0x1c);
        let ecx = e.mem.alloc(0x40);
        e.mem.set_u8(ecx + 0x21, 1);
args![ecx, source, 0x31u32, 0x32u32+case.word(0)].to_vec()
}).goes_by_address(&[0x00d0_4b00])
.run().assert_same();
    }
}
mod support_97_the_pairs_are_sorted_by_key_and_stay_stable_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_pairs_are_sorted_by_key_and_stay_stable_sdk;
    use engine_typed::havok::HAVOK;
    fn pairs(e: &mut Engine, items: &[(u32, u32)], padding: usize) -> u32 {
        let data = e.mem.alloc(8 * (items.len() + padding) as u32);
        for (i, (key, value)) in items.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *key);
            e.mem.set_u32(data + 8 * i as u32 + 4, *value);
        }
        data
    }

    #[test]
    fn the_pairs_are_sorted_by_key_and_stay_stable() {
        Diff::new(entry!(0x00da_0010, support_97_the_pairs_are_sorted_by_key_and_stay_stable_sdk::the_pairs_are_sorted_by_key_and_stay_stable(u32, i32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let items: Vec<(u32, u32)> = [
            0x0001_0000u32,
            5,
            0xffff_ffff,
            5,
            0x0100_0001,
            0,
            0x8000_0000,
            5,
            0x00ff_ff00,
            1,
            0xdead_beef,
            0x0100_0001,
            2,
            7,
            0x0000_0200,
        ]
        .iter()
        .enumerate()
        .map(|(i, key)| (*key, 100 + i as u32))
        .collect();

        let mut items = items;
        items.push((0x1234_5678, 999));
        let data = pairs(e, &items, 0);
        let buffer = e.mem.alloc(8 * items.len() as u32);
args![data, items.len() as u32-case.word(0), buffer].to_vec()
}).run().assert_same();
    }
}
mod support_97_write_simulation_job_simulation_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_write_simulation_job_simulation_records;
    use engine_typed::havok::HAVOK;
    #[test]
    fn write_simulation_job() {
        Diff::new(entry!(0x00d9_6870, support_97_write_simulation_job_simulation_records::write_simulation_job(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let job = e.mem.alloc(0x80);
                let source = e.mem.alloc(0x60);
                let out = e.mem.alloc(0x60);
                e.mem.set_u32(job + 0x68, 0x345);
                e.mem.set_u32(job + 0x6c, 0x234);
                e.mem.set_u32(job + 0x4c, 0x123);
                e.mem.set_u8(job + 0x58, 6-case.word(0) as u8);
                args![job, source, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_97_the_first_cast_records_the_query_and_hands_the_box_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_first_cast_records_the_query_and_hands_the_box_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_SCALE: u32 = 0x010e_c7f0;

    const CAST_FIRST: u32 = 0x00df_2750;

    const CAST_SECOND: u32 = 0x00d1_c2b0;

    const PADDING: u32 = 0x0101_6248;

    fn cast_fixture(e: &mut Engine) -> (u32, u32, u32, u32, u32) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(PADDING, 0.25f32);
        put(e, BOX_SCALE, [2.0, 3.0, 4.0, 5.0]);

        e.put_vtable(0x0900_0000, &[0; 8]);
        e.mem.set_u32(0x0900_0000 + 0x1c, BOUNDS_SLOT);
        e.register(BOUNDS_SLOT, |e, a| {
            store_vec(e, a[3], [-1.0, -2.0, -3.0, 0.0]);
            store_vec(e, a[3] + 0x10, [1.0, 2.0, 3.0, 0.0]);
            Ret::default()
        });
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, 0x0900_0000);
        e.mem.set_u32(object + 0xc, 0x7e7e);
        let transform = e.mem.alloc(0x40);
        put(e, transform + 0x30, [1.0, 2.0, 3.0, 0.0]);
        let node = e.mem.alloc(0x20);
        e.mem.set_u32(node, object);
        e.mem.set_u32(node + 8, transform);
        let ray = e.mem.alloc(0x20);
        put(e, ray, [4.0, 6.0, 3.0, 0.0]);
        e.mem.set_f32(ray + 0x10, 7.5);
        e.mem.set_f32(ray + 0x14, 0.5);
        let record = e.mem.alloc(0x50);
        for word in 0..0x14u32 {
            e.mem.set_u32(record + 4 * word, 0x100 + word);
        }
        put(e, record + 0x20, [11.0, 12.0, 13.0, 14.0]);
        put(e, record + 0x30, [21.0, 22.0, 23.0, 24.0]);
        put(e, record + 0x40, [31.0, 32.0, 33.0, 34.0]);
        let fraction = e.mem.alloc(8);
        e.mem.set_f32(fraction, 9.0);
        let this = e.mem.alloc(0xa0);
        (this, node, ray, record, fraction)
    }

    fn final_double(e: &mut Engine) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for address in [CAST_FIRST, CAST_SECOND] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |e, a| {
                let boxes = [
                    load_vec(e, a[2]),
                    load_vec(e, a[2] + 0x10),
                    load_vec(e, a[2] + 0x20),
                ];
                log.borrow_mut().push((a.to_vec(), boxes));
                Ret {
                    eax: 0x5151,
                    ..Ret::default()
                }
            });
        }
        seen
    }

    const BOUNDS_SLOT: u32 = 0x0900_001c;

    type Seen = crate::Observations<(Vec<u32>, [Vec4; 3])>;

    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn the_first_cast_records_the_query_and_hands_the_box() {
        Diff::new(entry!(0x00d9_84b0, support_97_the_first_cast_records_the_query_and_hands_the_box_utility::the_first_cast_records_the_query_and_hands_the_box(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (this, node, ray, record, fraction) = cast_fixture(e);
        let _seen = final_double(e);
args![this, 0x9000u32, node, ray, 0x33u32, record, fraction, 0x66u32, 0x77u32+case.word(0)].to_vec()
}).goes_by_address(&[0x00df_2750])
.run().assert_same();
    }

    #[test]
    fn the_second_cast_shifts_the_fields_and_ends_in() {
        Diff::new(entry!(0x00d9_a2a0, support_97_the_first_cast_records_the_query_and_hands_the_box_utility::the_second_cast_shifts_the_fields_and_ends_in(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (this, node, ray, record, fraction) = cast_fixture(e);
        let _seen = final_double(e);
args![this, 0x9000u32, node, ray, 0x33u32, record, fraction, 0x66u32, 0x77u32+case.word(0)].to_vec()
}).goes_by_address(&[0x00d1_c2b0])
.run().assert_same();
    }
}
mod support_97_the_triple_product_of_three_vectors_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::counted_block_helpers::support_97_the_triple_product_of_three_vectors_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const SIX: u32 = 0x0103_4208;

    fn vector_array(e: &mut Engine, vectors: &[Vec4]) -> u32 {
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(16 * vectors.len() as u32 + 16);
        for (i, v) in vectors.iter().enumerate() {
            put(e, data + 16 * i as u32, *v);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, vectors.len() as u32);
        e.mem.set_u32(array + 8, vectors.len() as u32);
        array
    }

    const BOX_MARGIN: u32 = 0x0101_3ea4;

    const HIGH_WEIGHT: u32 = 0x010c_d644;

    const MAX_START: u32 = 0x0104_da48;

    const MIN_START: u32 = 0x0104_e148;

    const ONE: u32 = 0x0101_2070;

    #[test]
    fn the_signed_volume_of_a_tetrahedron_is_a_sixth_and_an_empty_mesh_is_zero() {
        Diff::new(entry!(0x00da_0c30, support_97_the_triple_product_of_three_vectors_vector::the_signed_volume_of_a_tetrahedron_is_a_sixth_and_an_empty_mesh_is_zero(u32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SIX, 6.0f64);
                let mesh = e.mem.alloc(0x20);
                let vertices = vector_array(
                    e,
                    &[
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0 + case.word(0) as f32 * 0.25, 0.0],
                    ],
                );
                e.mem.set_u32(mesh, e.mem.u32(vertices));
                let triangles = e.mem.alloc(0x40);
                for (i, corner) in [0u32, 1, 2, 0].iter().enumerate() {
                    e.mem.set_u32(triangles + 4 * i as u32, *corner);
                }
                e.mem.set_u32(mesh + 0xc, triangles);
                e.mem.set_u32(mesh + 0x10, 1);
                args![mesh].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_points_are_moved_by_the_transform_in_place() {
        Diff::new(entry!(0x00da_0ce0, support_97_the_triple_product_of_three_vectors_vector::the_points_are_moved_by_the_transform_in_place(u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x1000);
                let transform = 0x0100_0100;
                put(e, transform, [0.0, 1.0, 0.0, 0.0]);
                put(e, transform + 0x10, [-1.0, 0.0, 0.0, 0.0]);
                put(e, transform + 0x20, [0.0, 0.0, 2.0, 0.0]);
                put(e, transform + 0x30, [10.0, 20.0, 30.0, 0.0]);
                let array = vector_array(e, &[[1.0, 2.0, 3.0 + case.word(0) as f32 * 0.25, 0.0], [0.0, 0.0, 0.0, 0.0]]);
                args![transform, array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn points_snap_to_a_grid_inside_their_bounding_box() {
        Diff::new(entry!(0x00da_0d50, support_97_the_triple_product_of_three_vectors_vector::points_snap_to_a_grid_inside_their_bounding_box(u32, i32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(MAX_START, 0x7f7f_ffeeu32);
                e.set_global(MIN_START, 0xff7f_ffeeu32);
                e.set_global(BOX_MARGIN, 0.01f32);
                e.set_global(ONE, 1.0f64);
                e.set_global(HIGH_WEIGHT, 65536.0f32);
                let points = [
                    [0.0, 0.0, 0.0, 0.0],
                    [10.0, 20.0, 30.0, 0.0],
                    [5.0, 5.0, 5.0 + case.word(0) as f32 * 0.25, 0.0],
                ];
                let array = vector_array(e, &points);
                args![array, 11u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
fn store_bits(e: &mut engine_core::prelude::Engine, at: u32, v: [u32; 4]) {
    for (i, value) in v.into_iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, value);
    }
}
fn store_vec(e: &mut engine_core::prelude::Engine, at: u32, v: [f32; 4]) {
    store_bits(e, at, v.map(f32::to_bits));
}
