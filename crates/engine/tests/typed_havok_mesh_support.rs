//! Differential fixtures for Havok mesh and array support.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod triangles {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::triangles;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn without_triangles_gives_minus_one() {
        Diff::new(entry!(0x00e3_c340, triangles::without_triangles_gives_minus_one(Ptr) -> i32))
            .goes_by_address(&[0x00ce_b8d0])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let answers: Vec<u8> = vec![];

                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(0x0104_da48, 0x7f7f_ffeeu32);
                e.set_global(0x0104_e148, 0xff7f_ffeeu32);
                e.set_global(0x0101_1d78, 0u32);

                e.set_global(0x011b_2e90, 0x3c23_d70au32);
                let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
                let calls = Rc::clone(&log);
                let remaining = Rc::new(RefCell::new(answers.into_iter()));
                e.register_double(0x00ce_b8d0, move |e, a| {
                    calls.borrow_mut().push(a.to_vec());
                    let answer = remaining.borrow_mut().next().unwrap_or(0);
                    e.mem.set_u8(a[0], answer);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x40);
                let vertices = e.mem.alloc(0x80);
                let triangles = e.mem.alloc(0x40);
                for (index, corners) in [[0u32, 1, 2], [1, 2, 3], [2, 3, 4]].into_iter().enumerate()
                {
                    for (field, corner) in corners.into_iter().enumerate() {
                        e.mem
                            .set_u32(triangles + 16 * index as u32 + 4 * field as u32, corner);
                    }
                }
                e.mem.set_u32(this + 8, vertices);
                e.mem.set_u32(this + 0x14, triangles);
                e.mem.set_u32(this + 0x18, 3);

                e.mem.set_u32(this + 0x18, case.word(0));
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn builds_the_object() {
        Diff::new(entry!(0x00e3_c430, triangles::builds_the_object(Ptr, i32, Ptr) -> Ptr))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let answers: Vec<u8> = vec![];

                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(0x0104_da48, 0x7f7f_ffeeu32);
                e.set_global(0x0104_e148, 0xff7f_ffeeu32);
                e.set_global(0x0101_1d78, 0u32);

                e.set_global(0x011b_2e90, 0x3c23_d70au32);
                let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
                let calls = Rc::clone(&log);
                let remaining = Rc::new(RefCell::new(answers.into_iter()));
                e.register_double(0x00ce_b8d0, move |e, a| {
                    calls.borrow_mut().push(a.to_vec());
                    let answer = remaining.borrow_mut().next().unwrap_or(0);
                    e.mem.set_u8(a[0], answer);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x40);
                let vertices = e.mem.alloc(0x80);
                let triangles = e.mem.alloc(0x40);
                for (index, corners) in [[0u32, 1, 2], [1, 2, 3], [2, 3, 4]].into_iter().enumerate()
                {
                    for (field, corner) in corners.into_iter().enumerate() {
                        e.mem
                            .set_u32(triangles + 16 * index as u32 + 4 * field as u32, corner);
                    }
                }
                e.mem.set_u32(this + 8, vertices);
                e.mem.set_u32(this + 0x14, triangles);
                e.mem.set_u32(this + 0x18, 3);

                e.mem.set_u32(this + 0x2c, 0x7f80_0001);
                e.mem.set_u8(this + 0x30, 9);
                let triangles = e.mem.u32(this + 0x14);
                e.mem.set_u16(triangles + 16 + 0xc, 0x1357);
                for vertex in 0..5u32 {
                    for lane in 0..4u32 {
                        e.mem
                            .set_u32(vertices + 16 * vertex + 4 * lane, 0x100 * vertex + lane);
                    }
                }
                let out = e.mem.alloc(0x60);
                e.mem.write(out, &[0x77; 0x60]);
                args![this, 1i32 - case.word(0) as i32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod face_planes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::face_planes;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const MAX_FLOAT: u32 = 0x0104_da48;

    const MIN_FLOAT: u32 = 0x0104_e148;

    const NEG_TINY: u32 = 0x010e_b190;

    const NINE_TENTHS: u32 = 0x0106_b9e8;

    const SHRINK: u32 = 0x0106_d508;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const SMALL_STEP: u32 = 0x0101_7d00;

    const THREE: u32 = 0x0101_7718;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn face_on(e: &mut Engine, vertices: [Vec4; 3]) -> u32 {
        let face = e.mem.alloc(0x50);
        for (k, v) in vertices.into_iter().enumerate() {
            let at = vector_at(e, v);
            e.mem.set_u32(face + 0x10 + 0x10 * k as u32, at);
        }
        face
    }

    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        address
    }

    fn ring(e: &mut Engine, states: [u32; 3]) -> (u32, [u32; 3], [u32; 3]) {
        let face = e.mem.alloc(0x50);
        let mut records = [0; 3];
        let mut neighbours = [0; 3];
        for k in 0..3 {
            let neighbour = e.mem.alloc(0x50);
            e.mem.set_u32(neighbour + 0x44, states[k]);
            let target = e.mem.alloc(0x40);
            let record = e.mem.alloc(0x10);
            e.mem.set_u32(record, target);
            e.mem.set_u32(record + 0xc, neighbour);
            e.mem.set_u32(face + 0x18 + 0x10 * k as u32, record);
            records[k] = record;
            neighbours[k] = neighbour;
        }
        (face, records, neighbours)
    }

    #[test]
    fn face_plane_is_the_unit_normal_and_its_distance() {
        Diff::new(entry!(
            0x00e2_cfe0,
            face_planes::face_plane_is_the_unit_normal_and_its_distance(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(MAX_FLOAT, f32::from_bits(0x7f7f_ffee));
            e.set_global(MIN_FLOAT, f32::from_bits(0xff7f_ffee));
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(NEG_TINY, -1e-10f32 as f64);
            e.set_global(NINE_TENTHS, 0.9f32 as f64);
            e.set_global(SHRINK, 0.99f32 as f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(SMALL_STEP, 0.001f32);

            let face = face_on(
                e,
                [
                    [1.0, 0.0, 5.0, 0.0],
                    [0.0, 0.0, 3.0 + case.word(0) as f32, 0.0],
                    [0.0, 1.0, 3.0, 0.0],
                ],
            );
            args![face].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn walk_links_neighbours_that_are_in_state_two() {
        Diff::new(entry!(
            0x00e2_d0d0,
            face_planes::walk_links_neighbours_that_are_in_state_two(Ptr, Ptr, u32, Ptr, Ptr) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(MAX_FLOAT, f32::from_bits(0x7f7f_ffee));
            e.set_global(MIN_FLOAT, f32::from_bits(0xff7f_ffee));
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(NEG_TINY, -1e-10f32 as f64);
            e.set_global(NINE_TENTHS, 0.9f32 as f64);
            e.set_global(SHRINK, 0.99f32 as f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(SMALL_STEP, 0.001f32);

            let this = e.mem.alloc(0x1000);
            let (face, _records, _) = ring(e, [2, 5, 2]);
            let counter = e.mem.alloc(8);
            args![this, face, 7u32 + case.word(0), counter, counter + 4].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod triangle_index {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::triangle_index;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn starts_after_the_index() {
        Diff::new(entry!(0x00e3_c3b0, triangle_index::starts_after_the_index(Ptr, i32) -> i32))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let answers: Vec<u8> = vec![1, 0];
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(0x0104_da48, 0x7f7f_ffeeu32);
                e.set_global(0x0104_e148, 0xff7f_ffeeu32);
                e.set_global(0x0101_1d78, 0u32);
                e.set_global(0x011b_2e90, 0x3c23_d70au32);
                let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
                let calls = Rc::clone(&log);
                let remaining = Rc::new(RefCell::new(answers.into_iter()));
                e.register_double(0x00ce_b8d0, move |e, a| {
                    calls.borrow_mut().push(a.to_vec());
                    let answer = remaining.borrow_mut().next().unwrap_or(0);
                    e.mem.set_u8(a[0], answer);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x40);
                let vertices = e.mem.alloc(0x80);
                let triangles = e.mem.alloc(0x40);
                for (index, corners) in [[0u32, 1, 2], [1, 2, 3], [2, 3, 4]].into_iter().enumerate()
                {
                    for (field, corner) in corners.into_iter().enumerate() {
                        e.mem
                            .set_u32(triangles + 16 * index as u32 + 4 * field as u32, corner);
                    }
                }
                e.mem.set_u32(this + 8, vertices);
                e.mem.set_u32(this + 0x14, triangles);
                e.mem.set_u32(this + 0x18, 3);

                args![this, case.word(0) as i32].to_vec()
            })
            .goes_by_address(&[0x00ce_b8d0])
            .run()
            .assert_same();
    }
}
mod padding {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::padding;

    fn byte_array(e: &mut Engine, size: u32, capacity: u32) -> u32 {
        let array = e.mem.alloc(0x10);
        let storage = e.mem.alloc(0x80);
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    fn register_grow(e: &mut Engine) {
        e.register_double(0x00c9_0940, |e, a| {
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let data = e.mem.alloc(64);
            let bytes = e.mem.bytes(old, size);
            e.mem.write(data, &bytes);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 64);
            Ret::default()
        });
    }

    #[test]
    fn appends_zero_bytes() {
        Diff::new(entry!(0x00e3_1800, padding::appends_zero_bytes(i32, Ptr)))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 3, 5])])
            .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                let allocator = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                register_grow(e);
                let array = byte_array(e, 1, 4);
                let storage = e.mem.u32(array);
                e.mem.write(storage, &[0x6b; 0x80]);
                e.mem.set_u8(storage, 0x55);
                e.mem.set_u8(storage + 1, 0x7f);
                args![case.word(0) as i32, array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn pads_to_the_alignment() {
        Diff::new(entry!(
            0x00e3_1850,
            padding::pads_to_the_alignment(u32, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            register_grow(e);
            match case.word(0) {
                0 | 1 => {
                    let array = byte_array(e, 5, 64);
                    args![4u32 << case.word(0), array].to_vec()
                }
                2 => {
                    let array = byte_array(e, 8, 64);
                    args![8u32, array].to_vec()
                }
                _ => {
                    let array = byte_array(e, 5, 5);
                    args![8u32, array].to_vec()
                }
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pads_with_the_table_mask() {
        Diff::new(entry!(
            0x00e3_18a0,
            padding::pads_with_the_table_mask(u32, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 4, 5])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            register_grow(e);
            for (index, mask) in [3u32, 0, 1, 0, 1, 3].into_iter().enumerate() {
                e.mem.set_u32(0x010e_b3e8 + 4 * index as u32, mask);
            }
            let array = byte_array(e, 3, 64);
            args![case.word(0), array].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod walk_table {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::walk_table;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn logging_double(e: &mut Engine, address: u32, result: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            calls.borrow_mut().push(a.to_vec());
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
        log
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn calls_the_table_entry() {
        Diff::new(entry!(0x00e3_0ff0, walk_table::calls_the_table_entry(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.mem.set_u32(0x011b_e4a0 + 4 * 2, 0x0900_0002);
                let _log = logging_double(e, 0x0900_0002, 0x55);
                args![2u32, 0x77u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod tree_paths {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::tree_paths;
    use engine_typed::havok::HAVOK;
    fn tree(e: &mut Engine) -> [u32; 4] {
        let d = node(e, &[]);
        let b = node(e, &[]);
        let c = node(e, &[d]);
        let a = node(e, &[b, c]);
        [a, b, c, d]
    }

    fn node(e: &mut Engine, children: &[u32]) -> u32 {
        let node = e.mem.alloc(0x40);
        let list = e.mem.alloc(4 * children.len() as u32 + 4);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *child);
        }
        e.mem.set_u32(node + 0x28, list);
        e.mem.set_u32(node + 0x2c, children.len() as u32);
        node
    }

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn path_array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(4 * capacity + 4);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    fn router(e: &mut Engine) {
        e.mem.set_u32(0x0126_0010, 0x4444);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
    }

    #[test]
    fn counts_every_node_below() {
        Diff::new(entry!(0x00e3_ec00, tree_paths::counts_every_node_below(Ptr) -> u32))
            .family(&HAVOK)
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let [a, _b, _c, _] = tree(e);
                args![if case.word(0) == 0 { a } else { _b }].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn path_to_a_node_stays_in_the_array() {
        Diff::new(entry!(0x00e3_ed00, tree_paths::path_to_a_node_stays_in_the_array(Ptr, u32, u32) -> u32))
            .goes_by_address(&[0x00c8_5750, 0x00c9_0940, 0x00e3_ed00])
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                router(e);
                e.register_double(0x00c9_0940, |e, a| {
                    let old = e.mem.u32(a[1]);
                    let size = e.mem.u32(a[1] + 4);
                    let data = e.mem.alloc(64);
                    let bytes = e.mem.bytes(old, size * 4);
                    e.mem.write(data, &bytes);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, 16);
                    Ret::default()
                });
                let [a, _, c, d] = tree(e);
                let missing = node(e, &[]);
                let (target, cap) = match case.word(0) {
                    0 => (d, 8),
                    1 => (c, 8),
                    2 => (missing, 8),
                    _ => (d, 0),
                };
                let array = path_array(e, cap);
                args![a, target, array].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod quantized_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::quantized_bounds;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const LANE_THREE: u32 = 0x0101_1d78;

    fn table(e: &mut Engine, values: &[u16], count: u32) -> u32 {
        let words = e.mem.alloc(2 * values.len() as u32 + 8);
        put_words(e, words, values);
        let table = e.mem.alloc(8);
        put_u32s(e, table, &[(0, words), (4, count)]);
        table
    }

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    fn put_words(e: &mut Engine, address: u32, values: &[u16]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_u16(address + 2 * index as u32, *value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    fn quantised_box(e: &mut Engine, base: Vec4, values: &[u16], count: u32) -> u32 {
        let words = e.mem.alloc(2 * values.len() as u32 + 8);
        put_words(e, words, values);
        let this = e.mem.alloc(0x50);
        store_vec(e, this, base);
        put_u32s(e, this, &[(0x10, words), (0x14, count)]);
        this
    }

    #[test]
    fn quantised_box_takes_the_largest_triple_values() {
        Diff::new(entry!(
            0x00e3_cc20,
            quantized_bounds::quantised_box_takes_the_largest_triple_values(
                u32, u32, f32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(LANE_THREE, 8.0);
            let table = table(e, &[1, 5, 2, 3, 4, 9], 7);
            let base = e.mem.alloc(16);
            store_vec(e, base, [10.0, 20.0, 30.0, 40.0]);
            let factor = e.mem.alloc(16);
            store_vec(e, factor, [2.0, 3.0, 4.0, 5.0]);
            let out = e.mem.alloc(32);
            args![table, base, 0.5f32 + case.word(0) as f32, out, factor].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn three_corners_are_scaled_and_offset() {
        Diff::new(entry!(
            0x00e3_cd50,
            quantized_bounds::three_corners_are_scaled_and_offset(
                Ptr, u32, u32, u32, f32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(LANE_THREE, 8.0);
            let values: Vec<u16> = (1..=12).collect();
            let this = quantised_box(e, [100.0, 200.0, 300.0, 400.0], &values, 12);
            let outs = e.mem.alloc(0x30);
            args![
                this,
                3u32,
                0u32,
                6u32,
                2.0f32 + case.word(0) as f32,
                outs,
                outs + 16,
                outs + 32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod release_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::release_arrays;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE_SLOT: u32 = 0x0900_0011;

    const GROW: u32 = 0x00c9_0940;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const RELEASE: u32 = 0x00c9_05b0;

    #[test]
    fn releases_the_objects_and_the_array() {
        Diff::new(entry!(
            0x00e3_a360,
            release_arrays::releases_the_objects_and_the_array(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_SLOT, RELEASE] {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let calls = Rc::clone(&log);
            e.register_double(GROW, move |e, a| {
                calls.borrow_mut().push((GROW, a.to_vec()));
                let storage = e.mem.alloc(0x200);
                e.mem.set_u32(a[1], storage);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });

            let this = e.mem.alloc(0x30);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(data, 0xa1);
            e.mem.set_u32(data + 4, 0);
            e.mem.set_u32(data + 8, 0xa3);
            e.mem.set_u32(this + 0x10, data);
            e.mem.set_u32(this + 0x14, 3);
            e.mem.set_u32(this + 0x18, 5 - case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_the_leading_pointers() {
        Diff::new(entry!(
            0x00e3_a3d0,
            release_arrays::releases_the_leading_pointers(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_SLOT, RELEASE] {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let calls = Rc::clone(&log);
            e.register_double(GROW, move |e, a| {
                calls.borrow_mut().push((GROW, a.to_vec()));
                let storage = e.mem.alloc(0x200);
                e.mem.set_u32(a[1], storage);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });

            let this = e.mem.alloc(0x30);
            let data = e.mem.alloc(0x200);
            e.mem.set_u32(data, 0xb1);
            e.mem.set_u32(data + 0x50, 0xb2);
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0xc, 2);
            e.mem.set_u32(this + 0x10, 3 - case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_everything_in_order() {
        Diff::new(entry!(
            0x00e3_ad80,
            release_arrays::releases_everything_in_order(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_SLOT, RELEASE] {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let calls = Rc::clone(&log);
            e.register_double(GROW, move |e, a| {
                calls.borrow_mut().push((GROW, a.to_vec()));
                let storage = e.mem.alloc(0x200);
                e.mem.set_u32(a[1], storage);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });

            let this = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x30);
            e.mem.set_u32(records + 8, 0xa1);
            e.mem.set_u32(records + 12 + 8, 0);
            e.mem.set_u32(this + 8, records);
            e.mem.set_u32(this + 0xc, 2);
            e.mem.set_u32(this + 0x10, 3);
            let pairs = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x14, pairs);
            e.mem.set_u32(this + 0x18, 1);
            e.mem.set_u32(this + 0x1c, 2);
            let pointers = e.mem.alloc(0x10);
            e.mem.set_u32(pointers, 0xb1);
            e.mem.set_u32(pointers + 4, 0xb2);
            e.mem.set_u32(this + 0x20, pointers);
            e.mem.set_u32(this + 0x24, 2);
            e.mem.set_u32(this + 0x28, 4 - case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod removal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::removal;
    use engine_typed::havok::HAVOK;
    fn owner(e: &mut Engine, items: &[u32]) -> u32 {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        e.mem.set_u32(this + 0x34, array);
        e.mem.set_u32(this + 0x38, items.len() as u32);
        this
    }

    #[test]
    fn remove_answers_its_out_pointer() {
        Diff::new(
            entry!(0x00e4_6820, removal::remove_answers_its_out_pointer(Ptr, u32, u32) -> u32),
        )
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = owner(e, &[0x11, 0x22]);
            let out = e.mem.alloc(8);
            e.mem.write(out, &[0x6b; 8]);
            let item = match case.word(0) {
                0 => 0x22u32,
                1 => 0x23,
                2 => 0x11,
                _ => 0,
            };
            args![this, out, item].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod sift_down {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::sift_down;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn count_references(e: &mut Engine) -> Counts {
        let counts: Counts = Rc::new(RefCell::new(HashMap::new()));
        for (address, delta) in [(ADD_REFERENCE, 1), (REMOVE_REFERENCE, -1)] {
            let log = Rc::clone(&counts);
            e.register_double(address, move |_, a| {
                *log.borrow_mut().entry(a[0]).or_insert(1) += delta;
                Ret::default()
            });
        }
        counts
    }

    fn heap(e: &mut Engine, entries: &[(u32, i32, i32)]) -> u32 {
        let base = e.mem.alloc(12 * entries.len() as u32);
        for (index, (object, first, second)) in entries.iter().enumerate() {
            let at = base + 12 * index as u32;
            e.mem.set_u32(at, *object);
            e.mem.set_i32(at + 4, *first);
            e.mem.set_i32(at + 8, *second);
        }
        base
    }

    type Counts = Rc<RefCell<HashMap<u32, i32>>>;

    #[test]
    fn sift_down_moves_the_larger_child_up() {
        Diff::new(entry!(
            0x00e3_eec0,
            sift_down::sift_down_moves_the_larger_child_up(u32, i32, i32, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let _counts = count_references(e);
            let (entries, limit): (&[(u32, i32, i32)], i32) = match case.word(0) {
                0 => (&[(0x11, 1, 0), (0x22, 5, 0), (0x33, 3, 0)], 3),
                1 => (&[(0x11, 1, 0), (0x22, 5, 0), (0x33, 3, 0)], 2),
                2 => (&[(0x11, 1, 0), (0x22, 3, 0), (0x33, 5, 0)], 3),
                3 => (&[(0x11, 2, 1), (0x22, 2, 3), (0x33, 2, 5)], 3),
                _ => (&[(0x11, 9, 0), (0x22, 5, 0), (0x33, 3, 0)], 3),
            };
            let base = heap(e, entries);
            args![base, 1i32, limit, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod array_cleanup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::array_cleanup;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE_SLOT: u32 = 0x0900_0011;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn set_array(e: &mut Engine, array: u32, data: u32, size: u32, capacity: u32) {
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn destroys_the_elements_and_frees_every_array() {
        Diff::new(entry!(
            0x00e3_dc50,
            array_cleanup::destroys_the_elements_and_frees_every_array(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00df_d440, 0x00df_d380])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00cb_0c00])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_SLOT, 0x00cb_0c00, 0x00df_d440, 0x00df_d380] {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let this = e.mem.alloc(0xe0);
            set_array(e, this + 0xc8, 0xa000, 2, 3);
            set_array(e, this + 0x84, 0xb000, 1, 2);
            set_array(e, this + 0x78, 0xc000, 2, 1);
            set_array(e, this + 0x6c, 0xd000, 1, 2);
            set_array(e, this + 0x60, 0xe000, 1, 0x8000_0001);
            set_array(e, this + 0x54, 0xf000, 1, 1);
            set_array(e, this + 0x48, 0x1100, 1, 5);
            set_array(e, this + 0x3c, 0x1200, 1, 3);
            set_array(e, this + 0x30, 0x1300, 1 - case.word(0), 2);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod face_pair {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::face_pair;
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

    #[test]
    fn face_pair_closest_pair() {
        Diff::new(entry!(
            0x00e2_d6c0,
            face_pair::closest_pair(u32, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00ec_6040])
        .setup(|e, case| {
            let [a, b, c, d, u, _, _, _] = buffers(e);
            e.mem.set_u32(a + 16, 1);
            e.mem.set_u32(b + 16, 2);
            e.mem.set_u32(d, a + 0xf70);
            e.mem.set_u32(u, b + 0xfc0);
            e.mem.set_f32(a + 0xf70, 1.);
            e.mem.set_f32(b + 0xfc0, 1.);
            e.mem.set_f32(a + 0xfb0, 2. + case.word(0) as f32);
            e.mem.set_f32(b + 0x1000, 1.);
            args![a, b, c, d, u].to_vec()
        })
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795])
        .run()
        .assert_same();
    }
}
mod vertex_slots {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::vertex_slots;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn scene<'a>(e: &'a mut Engine) -> (Scene<'a>, Log, u32) {
        let (e, log, allocator) = engine(e);
        let this = e.mem.alloc(0x30);
        let records = e.mem.alloc(0x18);
        for (index, (first, count)) in [(0u32, 1u32), (1, 2)].into_iter().enumerate() {
            e.mem.set_u32(records + 12 * index as u32, first);
            e.mem.set_u32(records + 12 * index as u32 + 4, count);
        }
        e.mem.set_u32(this + 8, records);
        let objects = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        let storage = [e.mem.alloc(0x200), e.mem.alloc(0x200)];
        for (object, storage) in objects.iter().zip(storage) {
            e.mem.set_u32(object + 0x18, storage);
        }
        let entries = e.mem.alloc(0x18);
        for (index, (object, slot)) in [(0usize, 0u32), (0, 1), (1, 2)].into_iter().enumerate() {
            e.mem.set_u32(entries + 8 * index as u32, objects[object]);
            e.mem.set_u32(entries + 8 * index as u32 + 4, slot);
        }
        e.mem.set_u32(this + 0x14, entries);
        (Scene { e, this, storage }, log, allocator)
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    struct Scene<'a> {
        e: &'a mut Engine,
        this: u32,
        storage: [u32; 2],
    }

    fn engine(e: &mut Engine) -> (&mut Engine, Log, u32) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_SLOT, RELEASE] {
            let calls = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                calls.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let calls = Rc::clone(&log);
        e.register_double(GROW, move |e, a| {
            calls.borrow_mut().push((GROW, a.to_vec()));
            let storage = e.mem.alloc(0x200);
            e.mem.set_u32(a[1], storage);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        (e, log, allocator)
    }

    const FREE_SLOT: u32 = 0x0900_0011;

    const GROW: u32 = 0x00c9_0940;

    const RELEASE: u32 = 0x00c9_05b0;

    #[test]
    fn copies_the_vector_into_every_named_slot() {
        Diff::new(entry!(
            0x00e3_a4d0,
            vertex_slots::copies_the_vector_into_every_named_slot(Ptr, i32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (s, _, _) = scene(e);
            let vector = s.e.mem.alloc(0x10);
            for word in 0..4u32 {
                s.e.mem
                    .set_u32(vector + 4 * word, 0x700 + word + case.word(0));
            }
            args![s.this, 1i32, vector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn appends_the_non_null_words() {
        Diff::new(entry!(
            0x00e3_a520,
            vertex_slots::appends_the_non_null_words(Ptr, i32, u32, Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let (s, _log, _allocator) = scene(e);
            s.e.mem.set_u32(s.storage[0] + 0x40 + 12 + 0x50, 0);
            s.e.mem.set_u32(s.storage[1] + 0x40 + 12 + 0xa0, 0xcafe);
            let array = s.e.mem.alloc(0x10);
            let data = s.e.mem.alloc(0x40);
            s.e.mem.write(data, &[0x6b; 0x40]);
            s.e.mem.set_u32(array, data);
            if case.word(0) == 2 {
                s.e.mem.set_u32(array + 4, 4);
                s.e.mem.set_u32(array + 8, 4);
                args![s.this, 1i32, 3u32, array].to_vec()
            } else {
                s.e.mem.set_u32(array + 8, 4);
                args![s.this, 1i32, 3u32 - case.word(0), array].to_vec()
            }
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .run()
        .assert_same();
    }

    #[test]
    fn stores_the_averages() {
        Diff::new(entry!(
            0x00e3_ae70,
            vertex_slots::stores_the_averages(Ptr, i32, u32, f32, f32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (s, _log, _allocator) = scene(e);
            let first = s.e.mem.alloc(0x20);
            let second = s.e.mem.alloc(0x20);
            s.e.mem.set_u32(s.storage[0] + 0x40 + 12 + 0x50, first);
            s.e.mem.set_u32(s.storage[1] + 0x40 + 12 + 0xa0, second);
            args![s.this, 1i32, 3u32, 6.0f32 + case.word(0) as f32, 1.0f32].to_vec()
        })
        .goes_by_address(&[0x00e3_a520, 0x00c8_5750])
        .run()
        .assert_same();
    }
}
mod run_lookup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::run_lookup;
    use engine_typed::havok::HAVOK;
    fn run_table(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let words = e.mem.alloc(8);
        put_words(e, words, &[4, 6]);
        put_u32s(e, this, &[(0x20, 20), (0x28, words), (0x2c, 2)]);
        this
    }

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    fn put_words(e: &mut Engine, address: u32, values: &[u16]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_u16(address + 2 * index as u32, *value);
        }
    }

    #[test]
    fn position_inside_a_run_gives_the_parity_or_the_run_end() {
        Diff::new(entry!(
            0x00e3_ca10,
            run_lookup::position_inside_a_run_gives_the_parity_or_the_run_end(Ptr, i32, u32) -> u32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = run_table(e);
            let index = match case.word(0) {
                0 => 0i32,
                1 => 1,
                2 => -1,
                3 => 5,
                4 => 11,
                _ => 22,
            };

            let out = e.mem.alloc(4);
            e.mem.write(out, &[0x6b; 4]);
            args![this, index, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hole_faces {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::hole_faces;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const MAX_FLOAT: u32 = 0x0104_da48;

    const MIN_FLOAT: u32 = 0x0104_e148;

    const NEG_TINY: u32 = 0x010e_b190;

    const NINE_TENTHS: u32 = 0x0106_b9e8;

    const SHRINK: u32 = 0x0106_d508;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const SMALL_STEP: u32 = 0x0101_7d00;

    const THREE: u32 = 0x0101_7718;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn hole(e: &mut Engine, apex: Vec4) -> (u32, u32, u32, [u32; 3]) {
        let this = e.mem.alloc(0x1200);
        e.mem.set_u32(this + 8, 2);
        let a = e.mem.alloc(0x40);
        let b = e.mem.alloc(0x40);
        let c = e.mem.alloc(0x40);
        store_vec(e, a, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, b, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, c, [0.0, 1.0, 0.0, 0.0]);
        let mut edges = [0; 2];
        for (k, (from, to)) in [(a, b), (b, c)].into_iter().enumerate() {
            let edge = e.mem.alloc(0x10);
            let cell = e.mem.alloc(4);
            e.mem.set_u32(edge, from);
            e.mem.set_u32(edge + 4, cell);
            e.mem.set_u32(cell, to);
            edges[k] = edge;
        }
        e.mem.set_u32(b + 0x30, edges[1]);
        e.mem.set_u32(c + 0x30, edges[0]);
        let point = vector_at(e, apex);
        (this, edges[0], point, [a, b, c])
    }

    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        address
    }

    #[test]
    fn closing_a_hole_builds_a_ring_of_faces() {
        Diff::new(entry!(
            0x00e2_d1b0,
            hole_faces::closing_a_hole_builds_a_ring_of_faces(Ptr, i32, Ptr, Ptr) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(MAX_FLOAT, f32::from_bits(0x7f7f_ffee));
            e.set_global(MIN_FLOAT, f32::from_bits(0xff7f_ffee));
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(NEG_TINY, -1e-10f32 as f64);
            e.set_global(NINE_TENTHS, 0.9f32 as f64);
            e.set_global(SHRINK, 0.99f32 as f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(SMALL_STEP, 0.001f32);

            let (this, edge, point, [_a, _b, _c]) =
                hole(e, [0.0, 0.0, 1.0 + case.word(0) as f32, 0.0]);
            args![this, 2i32, edge, point].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod flagged_entries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::flagged_entries;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn does_nothing_without_a_flag_or_entries() {
        Diff::new(entry!(
            0x00e3_1900,
            flagged_entries::does_nothing_without_a_flag_or_entries(Ptr)
        ))
        .goes_by_address(&[0x00e3_1740, 0x00e3_1780])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for (address, step) in [(0x00e3_1740u32, 4u32), (0x00e3_1780, 2)] {
                let calls = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    let cursor = e.mem.u32(a[2]);
                    e.mem.set_u32(a[2], cursor.wrapping_add(step));
                    Ret::default()
                });
            }
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x90);
            e.mem.write(this, &[0x6b; 0x90]);
            match case.word(0) {
                0 | 1 => {
                    e.mem.set_u32(this + 0x80, 0);
                    e.mem.set_u32(this + 0x2c, 3 + case.word(0));
                }
                2 => {
                    e.mem.set_u32(this + 0x80, 1);
                    e.mem.set_u32(this + 0x2c, 0);
                }
                _ => {
                    let table = e.mem.alloc(8);
                    e.mem.set_u32(table, 0);
                    e.mem.set_u32(table + 4, 12);
                    let buffer = e.mem.alloc(0x40);
                    for i in 0..0x40u32 {
                        e.mem.set_u8(buffer + i, 0x13u8.wrapping_add((i * 7) as u8));
                    }
                    e.mem.set_u32(this + 0x80, 1);
                    e.mem.set_u32(this + 0x2c, 2);
                    e.mem.set_u32(this + 0x10, 2);
                    e.mem.set_u32(this + 0x14, 2);
                    e.mem.set_u32(this + 0x44, table);
                    e.mem.set_u32(this + 0x74, buffer);
                    e.mem.set_u32(this + 0x34, 0x20);
                }
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod chunk_keys {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::chunk_keys;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    fn key_table(e: &mut Engine, first_count: u32, second_count: u32) -> u32 {
        let this = e.mem.alloc(0x80);
        let entries = e.mem.alloc(0xa0);
        let words = e.mem.alloc(8);
        put_words(e, words, &[4, 6]);
        put_u32s(
            e,
            this,
            &[
                (0xc, 4),
                (0x14, 0xf),
                (0x10, 0xf),
                (8, 20),
                (0x68, entries),
                (0x6c, 2),
                (0x60, 4),
                (0x78, 5),
            ],
        );
        put_u32s(
            e,
            entries,
            &[
                (0x20, first_count),
                (0x28, words),
                (0x2c, 2),
                (0x50 + 0x20, second_count),
                (0x50 + 0x28, words),
                (0x50 + 0x2c, 2),
            ],
        );
        put_words(e, entries + 0x44, &[0xffff]);
        put_words(e, entries + 0x50 + 0x44, &[0xffff]);
        this
    }

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    fn put_words(e: &mut Engine, address: u32, values: &[u16]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_u16(address + 2 * index as u32, *value);
        }
    }

    const BOX_MAXIMUM_START: u32 = 0x0104_e148;

    const BOX_MINIMUM_START: u32 = 0x0104_da48;

    fn box_owner(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x100);
        let entries = e.mem.alloc(0xa0);
        let first = [(0u32, [0.0f32; 4]), (0x50, [10.0, 10.0, 10.0, 0.0])];
        for (offset, base) in first {
            store_vec(e, entries + offset, base);
        }
        let first_words = e.mem.alloc(8);
        put_words(e, first_words, &[1, 2, 3]);
        let second_words = e.mem.alloc(8);
        put_words(e, second_words, &[2, 1, 0]);
        put_u32s(
            e,
            entries,
            &[
                (0x10, first_words),
                (0x14, 3),
                (0x50 + 0x10, second_words),
                (0x50 + 0x14, 3),
            ],
        );
        put_u32s(
            e,
            this,
            &[(0x78, entries), (0x7c, 2), (0x90, 1.0f32.to_bits())],
        );
        store_vec(e, this + 0xe0, [1.0; 4]);
        this
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const LANE_THREE: u32 = 0x0101_1d78;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    fn load_rows(e: &Engine, source: u32) -> [Vec4; 4] {
        std::array::from_fn(|row| load_vec(e, source.wrapping_add(16 * row as u32)))
    }

    fn quantised_box(e: &mut Engine, base: Vec4, values: &[u16], count: u32) -> u32 {
        let words = e.mem.alloc(2 * values.len() as u32 + 8);
        put_words(e, words, values);
        let this = e.mem.alloc(0x50);
        store_vec(e, this, base);
        put_u32s(e, this, &[(0x10, words), (0x14, count)]);
        this
    }

    fn transform_double(e: &mut Engine) -> TransformCalls {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            let rows = load_rows(e, a[1]);
            let pos = load_vec(e, a[2]);
            let moved = std::array::from_fn(|lane| pos[lane] + rows[3][lane]);
            store_vec(e, a[0], moved);
            log.borrow_mut().push((a.to_vec(), rows));
            Ret::default()
        });
        seen
    }

    type TransformCalls = Rc<RefCell<Vec<(Vec<u32>, [Vec4; 4])>>>;

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }

    #[test]
    fn next_key_with_a_zero_high_part_adds_one_below_the_limit() {
        Diff::new(entry!(
            0x00e3_cb10,
            chunk_keys::next_key_with_a_zero_high_part_adds_one_below_the_limit(Ptr, u32) -> u32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = key_table(e, 100, 100);
            e.mem.set_u32(this + 0x60, 10);
            let key = match case.word(0) {
                0 => 3u32,
                1 => 4,
                2 => 0x0f,
                3 => {
                    let entries = e.mem.u32(this + 0x68);
                    e.mem.set_u16(entries + 0x44, 1);
                    0x12
                }
                _ => 0xf4,
            };
            args![this, key].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn owner_box_merges_every_entry() {
        Diff::new(entry!(
            0x00e3_cf40,
            chunk_keys::owner_box_merges_every_entry(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let this = box_owner(e);
            e.mem.set_u32(this + 0x7c, 2 - case.word(0));
            let out = e.mem.alloc(32);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chunk_box_without_a_second_tag_only_builds_the_box() {
        Diff::new(entry!(
            0x00e3_d250,
            chunk_keys::chunk_box_without_a_second_tag_only_builds_the_box(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00e3_cd20])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(LANE_THREE, 8.0);
            let _seen = transform_double(e);
            let this = box_owner(e);
            e.mem.set_u32(this + 0x90, 2.0f32.to_bits());
            let record =
                quantised_box(e, [1.0, 1.0, 1.0, 1.0], &[1, 2, 3 + case.word(0) as u16], 3);
            put_words(e, record + 0x44, &[0xffff, 0xffff]);
            let out = e.mem.alloc(32);
            args![this, record, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod contact_frame {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::contact_frame;
    #[test]
    fn build_contact_frame() {
        Diff::new(entry!(
            0x00e2_b070,
            contact_frame::build_contact_frame(Ptr, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00d1_bb50])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, c| fixture(e, c.word(0), 0x00d1_d530, 0x138))
        .run()
        .assert_same();
    }

    #[test]
    fn build_alternate_frame() {
        Diff::new(entry!(
            0x00e2_b510,
            contact_frame::build_alternate_frame(Ptr, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00d1_bb50])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, c| fixture(e, c.word(0), 0x00d1_d490, 0x13c))
        .run()
        .assert_same();
    }

    fn fixture(e: &mut Engine, enabled: u32, callback: u32, offset: u32) -> Vec<u32> {
        if enabled == 0 {
            return args![0u32, 0x1000u32, 0u32, 0x2000u32].to_vec();
        }
        e.map(0x0100_0000, 0x0030_0000);
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 0x10, 0xabc0);
        let source = e.mem.alloc(0x100);
        for word in 0..0x3d {
            e.mem.set_u32(source + 4 * word, 0x1000 + word);
        }
        e.mem.set_u8(source + 0x20, 7);
        e.mem.set_u8(source + 0xc4, 9);
        e.mem.set_u32(source + 0xc0, 2);
        e.mem.set_u32(0x011b_3838, 0x7e57);
        let vector = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_f32(vector + 4 * i, (i + 1) as f32);
        }
        e.register_double(0x00d1_bb50, |_, _| Ret::default());
        e.register_double(callback, move |e, a| {
            let frame = a[3] - 0x340;
            for i in 0..4 {
                assert_eq!(e.mem.u32(a[4] + 4 * i), frame + offset + i * 0x80);
                e.mem.set_u32(frame + 0x68 + 0x40 * i, 0xa1 + i);
                e.mem.set_f32(a[5] + 4 * i, (5 + i) as f32);
            }
            Ret::default()
        });
        args![owner, source, 0x4567u32, vector].to_vec()
    }
}
mod cleared_elements {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::cleared_elements;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FREE_SLOT: u32 = 0x0900_0011;

    const GROW: u32 = 0x00c9_0940;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const RELEASE: u32 = 0x00c9_05b0;

    #[test]
    fn appends_cleared_elements() {
        Diff::new(entry!(
            0x00e3_a1e0,
            cleared_elements::appends_cleared_elements(Ptr, i32)
        ))
        .goes_by_address(&[0x00e3_9e50, 0x00c8_5750, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for address in [FREE_SLOT, RELEASE] {
                let calls = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let calls = Rc::clone(&log);
            e.register_double(GROW, move |e, a| {
                calls.borrow_mut().push((GROW, a.to_vec()));
                let storage = e.mem.alloc(0x200);
                e.mem.set_u32(a[1], storage);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });

            let calls = Rc::clone(&log);
            e.register_double(0x00e3_9e50, move |e, a| {
                calls.borrow_mut().push((0x00e3_9e50, a.to_vec()));
                for word in 0..8 {
                    e.mem.set_u32(a[0] + 4 * word, 0x100 + word);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x30);
            e.mem.write(this, &[0x6b; 0x30]);
            e.mem.set_u32(this + 0x10, 0);
            e.mem.set_u32(this + 0x14, 0);
            e.mem.set_u32(this + 0x18, 0x8000_0000);
            let count = match case.word(0) {
                0 => 3i32,
                1 => 2,
                2 => 0,
                _ => -1,
            };
            args![this, count].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod append_values {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::append_values;
    #[test]
    fn stores_the_word_in_the_new_bytes() {
        Diff::new(entry!(
            0x00e3_1ad0,
            append_values::stores_the_word_in_the_new_bytes(u16, Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00e3_1800])
        .setup(|e, case| {
            e.register_double(0x00e3_1800, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                e.mem.set_u32(a[1] + 4, size + a[0]);
                Ret::default()
            });
            let array = e.mem.alloc(0x10);
            let storage = e.mem.alloc(0x20);
            e.mem.write(storage, &[0xee; 0x20]);
            e.mem.set_u32(array, storage);
            e.mem.set_u32(array + 4, 3);
            e.mem.set_u32(array + 8, 0x20);
            args![0xbeefu32 + case.word(0), array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn stores_the_float_in_the_new_bytes() {
        Diff::new(entry!(
            0x00e3_1b00,
            append_values::stores_the_float_in_the_new_bytes(f32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00e3_1800])
        .setup(|e, case| {
            e.register_double(0x00e3_1800, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                e.mem.set_u32(a[1] + 4, size + a[0]);
                Ret::default()
            });
            let array = e.mem.alloc(0x10);
            let storage = e.mem.alloc(0x20);
            e.mem.write(storage, &[0xee; 0x20]);
            e.mem.set_u32(array, storage);
            e.mem.set_u32(array + 4, 3);
            e.mem.set_u32(array + 8, 0x20);
            args![2.5f32 + case.word(0) as f32, array].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod ray_packets {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::ray_packets;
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

    fn router(e: &mut Engine) {
        let r = e.mem.alloc(64);
        let scratch = e.mem.alloc(8192);
        e.mem.set_u32(r, scratch);
        e.register_double(0x00c8_5750, move |_, _| r.into_ret());
    }

    #[test]
    fn ray_packets_split_float() {
        Diff::new(entry!(
            0x00e2_bbd0,
            ray_packets::split_float(
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
                u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            e.mem.set_u16(b + 36, 0x8000);
            e.mem.set_u32(x + 32, 9);
            e.mem.set_u32(x + 64, 8);
            args![
                a,
                b,
                0u32,
                c,
                d,
                u,
                v,
                0u32,
                w,
                x,
                1u32,
                3u32 - case.word(0),
                1u32,
                1u32,
                x + 16,
                x + 32,
                x + 48,
                x + 64,
                x + 80,
                x + 144
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ray_packets_split_packed() {
        Diff::new(entry!(
            0x00e2_c100,
            ray_packets::split_packed(
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
                u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            e.mem.set_u16(b + 16, 0x8000);
            e.mem.set_u32(x + 32, 9);
            e.mem.set_u32(x + 64, 8);
            args![
                a,
                b,
                0u32,
                c,
                d,
                u,
                v,
                0u32,
                w,
                x,
                1u32,
                3u32 - case.word(0),
                1u32,
                1u32,
                x + 16,
                x + 32,
                x + 48,
                x + 64,
                x + 80,
                x + 144
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ray_packets_cast_float() {
        Diff::new(entry!(
            0x00e2_c8a0,
            ray_packets::cast_float(u32, u32, u32, u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00e4e3f0])
        .stack_bytes(16)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let [a, b, c, d, u, v, _, _] = buffers(e);
            router(e);
            e.mem.set_u32(a + 16, v);
            e.mem.set_u16(v + 16, 0x8000);
            e.mem.set_u16(v + 36, 0x8000);
            e.register_double(0x00e4e3f0, |_, _| Ret::default());
            args![a, b, c, d, u, 0u32, 1u32 - case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00e2_bbd0])
        .run()
        .assert_same();
    }

    #[test]
    fn ray_packets_cast_packed() {
        Diff::new(entry!(
            0x00e2_cc30,
            ray_packets::cast_packed(u32, u32, u32, u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00e4e3f0])
        .local_at(0x00e2_c100, 17, 4)
        .local_at(0x00e2_c100, 15, 4)
        .stack_bytes(16)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let [a, b, c, d, u, v, _, _] = buffers(e);
            router(e);
            e.mem.set_u32(a + 16, v);
            e.mem.set_u16(v + 16, 0x8000);
            e.mem.set_u16(v + 36, 0x8000);
            e.register_double(0x00e4e3f0, |_, _| Ret::default());
            args![a, b, c, d, u, 0u32, 1u32 - case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00e2_c100])
        .run()
        .assert_same();
    }
}
mod scalar {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::mesh_support::scalar;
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
    fn set_table_tag() {
        Diff::new(entry!(0x00e3_c240, scalar::set_table_tag(Ptr, u32, u16)))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|e, c| vec![linked(e, c.word(0), 36), c.word(0) & 3, c.word(0)])
            .run()
            .assert_same();
    }

    #[test]
    fn set_shape_tag() {
        Diff::new(entry!(0x00e3_d060, scalar::set_shape_tag(Ptr, u32, u16)))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|e, c| {
                let v = c.word(0);
                let p = linked(e, 0, 0x6c);
                e.mem.set_u32(p + 28, 4);
                e.mem.set_u32(p + 32, 15);
                e.mem.set_u32(p + 36, 15);
                let entries = record(e, 0);
                e.mem.set_u32(p + 0x78, entries);
                e.mem
                    .set_u16(entries + 0x44, if v == 2 { 1 } else { 0xffff });
                for row in [0, 0x50] {
                    let target = record(e, 0);
                    e.mem.set_u32(entries + row + 0x34, target);
                }
                vec![p, v & 0x1f | if v == 2 { 16 } else { 0 }, v]
            })
            .run()
            .assert_same();
    }
}
mod pack_table {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::pack_table;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn logging_double(e: &mut Engine, address: u32, result: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            calls.borrow_mut().push(a.to_vec());
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
        log
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn set_scales(e: &mut Engine) {
        e.mem.set_f64(0x0101_e568, 255.0);
        e.mem.set_f64(0x0102_17d0, 65535.0);
    }

    #[test]
    fn calls_the_table_entry() {
        Diff::new(entry!(0x00e3_0f50, pack_table::calls_the_table_entry(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.mem.set_u32(0x011b_e488 + 4 * 3, 0x0900_0001);
                let _log = logging_double(e, 0x0900_0001, 0x1234);
                args![3u32, 7u32, 9u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn packs_a_byte() {
        Diff::new(entry!(0x00e3_0f70, pack_table::packs_a_byte(f32, f32, f32) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 0x3f000000, 0x3f800000,
            ])])
            .setup(|e, c| {
                e.map(0x0100_0000, 0x0030_0000);

                set_scales(e);
                args![0u32, 0x3f800000u32, c.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn packs_a_word() {
        Diff::new(entry!(0x00e3_0fb0, pack_table::packs_a_word(f32, f32, f32) -> u16))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 0x3f000000, 0x3f800000,
            ])])
            .setup(|e, c| {
                e.map(0x0100_0000, 0x0030_0000);

                set_scales(e);
                args![0u32, 0x3f800000u32, c.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod free_entries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::free_entries;
    use engine_typed::havok::HAVOK;
    fn candidate(e: &mut Engine, key: f32) -> u32 {
        let candidate = e.mem.alloc(0x20);
        for word in 0..4u32 {
            e.mem.set_u32(candidate + 4 * word, 0xc0de_0000 + word);
        }
        e.mem.set_f32(candidate + 0x10, key);
        e.mem.set_u32(candidate + 0x14, 0xfeed);
        candidate
    }

    fn chain(e: &mut Engine) -> [u32; 3] {
        let nodes = [e.mem.alloc(0x10), e.mem.alloc(0x10), e.mem.alloc(0x10)];
        for (index, node) in nodes.iter().enumerate() {
            e.mem.set_u32(node + 4, 0x111 * (index as u32 + 1));
            e.mem
                .set_u32(node + 0xc, nodes.get(index + 1).copied().unwrap_or(0));
        }
        nodes
    }

    fn store(e: &mut Engine, keys: &[f32], capacity: i32, count: i32) -> (u32, u32) {
        let store = e.mem.alloc(0x20);
        let entries = e.mem.alloc(0x60 * 4);
        for (index, key) in keys.iter().enumerate() {
            e.mem.set_f32(entries + 0x60 * index as u32 + 0x10, *key);
        }
        e.mem.set_u32(store + 8, entries);
        e.mem.set_u32(store + 0xc, entries + 0x60 * count as u32);
        e.mem.set_i32(store + 0x10, capacity);
        e.mem.set_i32(store + 0x14, count);
        (store, entries)
    }

    #[test]
    fn fills_the_next_free_entry() {
        Diff::new(entry!(
            0x00e2_b9b0,
            free_entries::fills_the_next_free_entry(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (store, _entries) = store(e, &[], 3, 0);
            let nodes = chain(e);
            let candidate = candidate(e, 2.5 + case.word(0) as f32);
            args![nodes[0], candidate, store].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod shape_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::shape_bounds;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }

    fn put_words(e: &mut Engine, address: u32, values: &[u16]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_u16(address + 2 * index as u32, *value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const BOX_MAXIMUM_START: u32 = 0x0104_e148;

    const BOX_MINIMUM_START: u32 = 0x0104_da48;

    const BUILD_SHAPE_OBJECT: u32 = 0x00d5_9710;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    fn load_rows(e: &Engine, source: u32) -> [Vec4; 4] {
        std::array::from_fn(|row| load_vec(e, source.wrapping_add(16 * row as u32)))
    }

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    fn shape_source(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x100);
        put_u32s(
            e,
            this,
            &[
                (0xc, 28),
                (0x10, 0xff),
                (0x14, 0xff),
                (0x18, 0.25f32.to_bits()),
                (0x80, 1.0f32.to_bits()),
            ],
        );
        e.mem.set_u8(this + 0x1c, 3);
        this
    }

    fn transform_double(e: &mut Engine) -> TransformCalls {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            let rows = load_rows(e, a[1]);
            let pos = load_vec(e, a[2]);
            let moved = std::array::from_fn(|lane| pos[lane] + rows[3][lane]);
            store_vec(e, a[0], moved);
            log.borrow_mut().push((a.to_vec(), rows));
            Ret::default()
        });
        seen
    }

    type TransformCalls = Rc<RefCell<Vec<(Vec<u32>, [Vec4; 4])>>>;

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }

    #[test]
    fn whole_shape_writes_the_transposed_points_and_the_box() {
        Diff::new(entry!(
            0x00e3_d3f0,
            shape_bounds::whole_shape_writes_the_transposed_points_and_the_box(Ptr, u32, u32) -> u32
        ))
        .goes_by_address(&[0x00d5_9710, 0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            store_vec(e, HALF_VECTOR, [0.5; 4]);
            e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
            e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
            let _seen = transform_double(e);
            let built: Calls = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&built);
            e.register_double(BUILD_SHAPE_OBJECT, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let this = shape_source(e);
            let records = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x74, records);

            let leaf = records + 0x40;
            store_vec(e, leaf, [100.0, 100.0, 100.0, 0.0]);
            let words = e.mem.alloc(16);
            put_words(e, words, &[1, 2, 3, 4, 5, 6]);
            put_u32s(e, leaf, &[(0x10, words), (0x14, 6 - 3 * case.word(0))]);
            put_words(e, leaf + 0x34, &[0xffff, 0xffff]);
            let out = e.mem.alloc(0x80);
            args![this, 0xf000_0001u32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod heap_sort {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::heap_sort;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn count_references(e: &mut Engine) -> Counts {
        let counts: Counts = Rc::new(RefCell::new(HashMap::new()));
        for (address, delta) in [(ADD_REFERENCE, 1), (REMOVE_REFERENCE, -1)] {
            let log = Rc::clone(&counts);
            e.register_double(address, move |_, a| {
                *log.borrow_mut().entry(a[0]).or_insert(1) += delta;
                Ret::default()
            });
        }
        counts
    }

    fn heap(e: &mut Engine, entries: &[(u32, i32, i32)]) -> u32 {
        let base = e.mem.alloc(12 * entries.len() as u32);
        for (index, (object, first, second)) in entries.iter().enumerate() {
            let at = base + 12 * index as u32;
            e.mem.set_u32(at, *object);
            e.mem.set_i32(at + 4, *first);
            e.mem.set_i32(at + 8, *second);
        }
        base
    }

    type Counts = Rc<RefCell<HashMap<u32, i32>>>;

    #[test]
    fn heap_sort_orders_by_both_keys_and_keeps_the_reference_counts() {
        Diff::new(entry!(
            0x00e3_eff0,
            heap_sort::heap_sort_orders_by_both_keys_and_keeps_the_reference_counts(u32, i32, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let _counts = count_references(e);
            let base = heap(
                e,
                &[
                    (0x11, 3, 0),
                    (0x22, 1, 5),
                    (0x33, 2, 2),
                    (0x44, 1, 1),
                    (0x55, 5, 0),
                    (0, 4, 4),
                ],
            );
            let count = match case.word(0) {
                0 => 6i32,
                1 => 5,
                _ => 0,
            };
            args![base, count, 0u32].to_vec()
        })
        .goes_by_address(&[0x00e3_eec0])
        .run()
        .assert_same();
    }
}
mod field_cursor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::field_cursor;
    use engine_typed::havok::HAVOK;
    fn buffer(e: &mut Engine, at: u32) -> (u32, u32) {
        let data = e.mem.alloc(0x40);
        for index in 0..0x40u32 {
            e.mem.set_u8(data + index, 0x10 + index as u8);
        }
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, data + at);
        (data, cursor)
    }

    #[test]
    fn steps_over_the_selected_fields() {
        Diff::new(entry!(
            0x00e3_15a0,
            field_cursor::steps_over_the_selected_fields(u8, i32, u32, Ptr)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let variant = case.word(0);
            let (_data, cursor) = buffer(e, 1 + (variant & 1));
            let (flags, count, wide) = match variant {
                0 | 1 => (0u32, 0i32, 0u32),
                2 => (0x11, 2, 1),
                3 => (0x05, 1, 0),
                _ => (0x22, -1, 0),
            };
            args![flags, count, wide, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod chain_thunk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::chain_thunk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn filter(e: &mut Engine, default: u8) -> u32 {
        let this = e.mem.alloc(0xb8);
        e.mem.set_u8(this + 0x30, default);
        for bit in 0..32u32 {
            e.mem.set_u32(this + 0x34 + 4 * bit, 1 << bit);
        }
        this
    }

    fn holder(e: &mut Engine, at_1c: u32, at_20: u32, at_24: u32) -> u32 {
        let holder = e.mem.alloc(0x30);
        e.mem.set_u32(holder + 0x1c, at_1c);
        e.mem.set_u32(holder + 0x20, at_20);
        e.mem.set_u32(holder + 0x24, at_24);
        holder
    }

    fn answering(
        e: &mut Engine,
        value: u32,
        log: &Rc<RefCell<Vec<u32>>>,
        slot_address: u32,
    ) -> u32 {
        let seen = Rc::clone(log);
        e.register_double(slot_address, move |_, a| {
            seen.borrow_mut().push(a[1]);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        e.put_vtable(slot_address + 0x1000, &[0, 0, 0, 0, slot_address]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, slot_address + 0x1000);
        object
    }

    #[test]
    fn chain_thunk_walks_to_the_root_node() {
        Diff::new(entry!(
            0x00e4_58c0,
            chain_thunk::chain_thunk_walks_to_the_root_node(Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ))
        .family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        e.map(0x0100_0000, 0x0030_0000);

        let object = filter(e, 0);
        let log = Rc::new(RefCell::new(Vec::new()));
        let answerer = answering(e, 0b100, &log, 0x0ff0_0010);
        let root = holder(e, 0b100, 0, 0);
        let middle = holder(e, 0b1, 0, 0);
        e.mem.set_u32(middle + 0xc, root);
        let leaf = holder(e, 0b10, 0, 0);
        e.mem.set_u32(leaf + 0xc, middle);
        let out = e.mem.alloc(8);
args![object + 0xc, out, 0u32, leaf, 0u32, answerer, 0x55u32 + case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod transpose_vertex_pairs {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::transpose_vertex_pairs;
    use engine_typed::havok::HAVOK;
    #[test]
    fn transpose_vertex_pairs() {
        Diff::new(entry!(
            0x00e2_baf0,
            transpose_vertex_pairs::transpose_vertex_pairs(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let data = e.mem.alloc(128);
            let out = e.mem.alloc(128);
            for i in 0..32 {
                e.mem.set_u32(data + i * 4, i + 1 + case.word(0));
            }
            args![
                out,
                data,
                data + 16,
                data + 32,
                data + 48,
                data + 64,
                data + 80,
                data + 96,
                data + 112,
                0u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn walk_support_faces() {
        Diff::new(entry!(0x00e2_d550, transpose_vertex_pairs::walk_support_faces(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .goes_by_address(&[0x00e6_7fd0])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(0x010e_b190, -1e-6);
                e.mem.set_f64(0x0106_b9e8, 0.9);
                let object = e.mem.alloc(64);
                let face = e.mem.alloc(0x50);
                let point = e.mem.alloc(16);
                let link = e.mem.alloc(4);
                e.mem.set_u32(link, point);
                for i in 0..3 {
                    e.mem.set_u32(face + 16 + i * 16, point);
                    e.mem.set_u32(face + 20 + i * 16, link);
                }
                e.register_double(0x00e6_7fd0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                e.mem.set_f32(point, case.word(0) as f32);
                args![object, face].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn update_best_support() {
        Diff::new(entry!(
            0x00e2_da40,
            transpose_vertex_pairs::update_best_support(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            let table = e.mem.alloc(64);
            let matrix = e.mem.alloc(64);
            let record = e.mem.alloc(64);
            e.mem.set_u32(a, table);
            e.mem.set_u32(b, table);
            e.mem.set_u32(table + 56, 0x0300_0010);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(matrix + 20 * i, 1.0 + case.word(0) as f32);
                e.mem.set_f32(0x0126_8370 + 20 * i, 1.0);
            }
            e.register_double(0x0300_0010, move |e, x| {
                e.mem.set_f32(x[2], if x[0] == a { 3.0 } else { 1.0 });
                Ret::default()
            });
            let direction = e.mem.alloc(16);
            e.mem.set_f32(direction, 1.0);
            args![a, matrix, direction, b, record].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn refine_support_direction() {
        Diff::new(entry!(
            0x00e2_db70,
            transpose_vertex_pairs::refine_support_direction(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            let table = e.mem.alloc(64);
            let matrix = e.mem.alloc(64);
            let record = e.mem.alloc(64);
            e.mem.set_u32(a, table);
            e.mem.set_u32(b, table);
            e.mem.set_u32(table + 56, 0x0300_0010);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(matrix + 20 * i, 1.0);
                e.mem.set_f32(0x0126_8370 + 20 * i, 1.0);
            }
            e.register_double(0x0300_0010, move |e, x| {
                e.mem.set_f32(x[2], if x[0] == a { 3.0 } else { 1.0 });
                Ret::default()
            });
            let x = e.mem.alloc(16);
            let y = e.mem.alloc(16);
            e.mem.set_f32(0x0104_e148, -1e20);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_7d00, 0.1 + case.word(0) as f32);
            e.mem.set_f64(0x0106_d508, 0.75);
            e.mem.set_f64(0x0101_1588, 0.5);
            args![a, b, matrix, x, y, record].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod grown_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::grown_bounds;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn set_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    #[test]
    fn builds_the_grown_bounds() {
        Diff::new(entry!(
            0x00e3_c270,
            grown_bounds::builds_the_grown_bounds(Ptr, Ptr, f32, Ptr)
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(0x0104_da48, 0x7f7f_ffeeu32);
            e.set_global(0x0104_e148, 0xff7f_ffeeu32);
            e.set_global(0x0101_1d78, 0u32);

            let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            let calls = Rc::clone(&log);
            e.register_double(0x00c7_f640, move |e, a| {
                calls.borrow_mut().push(a.to_vec());
                for lane in 0..4 {
                    let word = e.mem.u32(a[2] + 4 * lane);
                    e.mem.set_u32(a[0] + 4 * lane, word);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x50);
            let points = e.mem.alloc(0x30);
            set_vec(e, points, [1.0, 2.0, 3.0, 0.0]);
            set_vec(e, points + 0x10, [-1.0, 5.0, 0.0, 0.0]);
            set_vec(e, points + 0x20, [4.0, -2.0, 2.0, 0.0]);
            e.mem.set_u32(this + 0x18, points);
            e.mem.set_u32(this + 0x1c, 3);
            e.mem.set_f32(this + 0x3c, 0.5);
            let bounds = e.mem.alloc(0x20);
            args![this, 0x7000u32, 0.25f32 + case.word(0) as f32, bounds].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod initial_faces {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::initial_faces;

    const FACE_TABLE: u32 = 0x010e_d0f0;

    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const MAX_FLOAT: u32 = 0x0104_da48;

    const MIN_FLOAT: u32 = 0x0104_e148;

    const NEG_TINY: u32 = 0x010e_b190;

    const NINE_TENTHS: u32 = 0x0106_b9e8;

    const NORMALIZE_FACE: u32 = 0x00e2_cfe0;

    const SHRINK: u32 = 0x0106_d508;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const SMALL_STEP: u32 = 0x0101_7d00;

    const THREE: u32 = 0x0101_7718;

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    #[test]
    fn first_faces_are_built_from_the_table() {
        Diff::new(entry!(
            0x00e2_d440,
            initial_faces::first_faces_are_built_from_the_table(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00e2_cfe0])
        .setup(|e, case| {
            let offset = case.word(0) as f32;
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(MAX_FLOAT, f32::from_bits(0x7f7f_ffee));
            e.set_global(MIN_FLOAT, f32::from_bits(0xff7f_ffee));
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(NEG_TINY, -1e-10f32 as f64);
            e.set_global(NINE_TENTHS, 0.9f32 as f64);
            e.set_global(SHRINK, 0.99f32 as f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(SMALL_STEP, 0.001f32);

            for j in 0..12u32 {
                e.mem.set_u32(FACE_TABLE + 12 * j, 0x40 * (j % 4));
                e.mem.set_u32(FACE_TABLE + 12 * j + 4, 0x10 * j);
                e.mem.set_u32(FACE_TABLE + 12 * j + 8, 0x20);
            }
            let this = e.mem.alloc(0x1200);
            store_vec(e, this + 0x20, [0.0, 0.0, 1.0 + offset, 0.0]);
            store_vec(e, this + 0x60, [0.0; 4]);
            let faces: std::rc::Rc<std::cell::RefCell<Vec<u32>>> = Default::default();
            let log = faces.clone();
            let last = this + 0x1060;
            e.register_double(NORMALIZE_FACE, move |e, a| {
                log.borrow_mut().push(a[0]);
                if a[0] == last {
                    store_vec(e, a[0], [0.0, 0.0, 1.0, 0.0]);
                }
                Ret::default()
            });
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod transforms {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::transforms;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const ROTATION_CONSTANT: u32 = 0x010c_71e0;

    fn element_array(e: &mut Engine, stride: i32, total: i32, elements: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x30 * elements);
        for index in 0..elements {
            let at = array + 0x30 * index;
            store_vec(e, at, [index as f32, 2.0, 3.0, 4.0]);
            store_vec(e, at + 0x10, [0.0, 0.0, index as f32, 1.0]);
            store_vec(e, at + 0x20, [2.0; 4]);
        }
        e.mem.set_i32(this + 0x10, stride);
        e.mem.set_i32(this + 0x2c, total);
        e.mem.set_u32(this + 0x28, array);
        this
    }

    fn mul_double(e: &mut Engine) -> MulCalls {
        let seen: MulCalls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            log.borrow_mut().push((a.to_vec(), load_vec(e, a[2])));
            store_vec(e, a[0], [7.0, 7.0, 7.0, 7.0]);
            Ret::default()
        });
        seen
    }

    fn transform(e: &mut Engine, rotation: Vec4) -> u32 {
        let transform = e.mem.alloc(0x30);
        store_vec(e, transform, [10.0, 20.0, 30.0, 40.0]);
        store_vec(e, transform + 0x10, rotation);
        store_vec(e, transform + 0x20, [3.0, 4.0, 5.0, 6.0]);
        transform
    }

    type MulCalls = Rc<RefCell<Vec<(Vec<u32>, Vec4)>>>;

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const BASE_ANIMATION_COPY: u32 = 0x00e2_f500;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn allocator(e: &mut Engine, granted: [i32; 2]) -> AllocatorLog {
        let log: AllocatorLog = Rc::new(RefCell::new(Vec::new()));
        e.mem.set_u32(0x0126_0010, 0x0126_0100);
        e.mem.set_u32(0x0126_0100, 0x0126_0200);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
        e.put_vtable(0x0126_0200, &[0, 0, 0, 0x0ff0_0001, 0x0ff0_0002]);
        let allocations = Rc::new(RefCell::new(0usize));
        let seen = Rc::clone(&log);
        e.register_double(0x0ff0_0001, move |e, a| {
            let mut count = allocations.borrow_mut();
            let asked = e.mem.i32(a[1]);
            seen.borrow_mut().push((0xc, vec![asked as u32]));
            e.mem.set_i32(a[1], granted[(*count).min(1)]);
            *count += 1;
            Ret {
                eax: e.mem.alloc(asked as u32 + 64),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x0ff0_0002, move |_, a| {
            seen.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        log
    }

    fn source(e: &mut Engine, floats: &[u32]) -> u32 {
        let source = e.mem.alloc(0x40);
        let elements = e.mem.alloc(0x60);
        for index in 0..2u32 {
            for row in 0..3u32 {
                let value = (index * 3 + row) as f32;
                store_vec(e, elements + 0x30 * index + 16 * row, [value; 4]);
            }
        }
        let data = e.mem.alloc(4 * floats.len() as u32 + 4);
        for (index, bits) in floats.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *bits);
        }
        e.mem.set_u32(source + 0x28, elements);
        e.mem.set_u32(source + 0x2c, 2);
        e.mem.set_u32(source + 0x34, data);
        e.mem.set_u32(source + 0x38, floats.len() as u32);
        source
    }

    type AllocatorLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn identity_rotation_only_translates_the_position() {
        Diff::new(entry!(
            0x00e4_01d0,
            transforms::identity_rotation_only_translates_the_position(Ptr, i32, u32)
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            store_vec(e, ROTATION_CONSTANT, [-0.5; 4]);
            let _seen = mul_double(e);
            let this = element_array(e, 2, 6, 6);
            let transform = transform(e, [0.0, 0.0, 0.0, 1.0]);
            args![this, 1i32 - case.word(0) as i32, transform].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_constructor_allocates_and_copies_both_arrays() {
        Diff::new(entry!(0x00e4_02e0, transforms::copy_constructor_allocates_and_copies_both_arrays(Ptr, u32) -> u32))
            .goes_by_address(&[0x00c8_5750, 0x00e2_f500])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let _log = allocator(e, [0x70, 32]);
                let base: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
                let seen = Rc::clone(&base);
                e.register_double(BASE_ANIMATION_COPY, move |_, a| {
                    seen.borrow_mut().push(a.to_vec());
                    Ret::default()
                });
                let floats: Vec<u32> = (0..6).map(|index| (index as f32 + case.word(0) as f32).to_bits()).collect();
                let source = source(e, &floats);
                let this = e.mem.alloc(0x40);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod aabb_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_support::aabb_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const CALC_AABB: u32 = 0x00d2_6230;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    type BoxCalls = Rc<RefCell<Vec<(Vec<u32>, Vec4, Vec4)>>>;

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }

    #[test]
    fn aabb_call_gets_centre_and_extent() {
        Diff::new(entry!(
            0x00e3_d380,
            aabb_query::aabb_call_gets_centre_and_extent(Ptr, u32, f32, u32)
        ))
        .goes_by_address(&[0x00d2_6230])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            store_vec(e, HALF_VECTOR, [0.5; 4]);
            let this = e.mem.alloc(0x100);
            store_vec(e, this + 0xa0, [1.0, 1.0, 1.0, 1.0]);
            store_vec(e, this + 0xb0, [3.0, 5.0, 7.0, 9.0]);
            let seen: BoxCalls = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(CALC_AABB, move |e, a| {
                log.borrow_mut()
                    .push((a.to_vec(), load_vec(e, a[1]), load_vec(e, a[2])));
                Ret::default()
            });
            args![this, 0x77u32, 1.5f32 + case.word(0) as f32, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
