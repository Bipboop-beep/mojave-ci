//! Differential fixtures for Havok runtime helperss.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_90_run_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_run_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_MATRIX: u32 = 0x00cb_2d90;

    const FILL_LOCAL: u32 = 0x00c7_4ac0;

    const LENGTH_FLAG: u32 = 0x00ce_1500;

    const LOCAL_SCALAR: u32 = 0x00c7_4c20;

    const LOCAL_VECTOR: u32 = 0x00c7_4c90;

    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    #[test]
    fn run() {
        Diff::new(entry!(
            0x00cf_2180,
            support_90_run_callback::run(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u8 = 1;
            let flag: u8 = flag;

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(FILL_LOCAL, move |_, a| {
                sink.borrow_mut().push(("fill", a.to_vec()));
                Ret::default()
            });
            e.register_double(LOCAL_SCALAR, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            e.register_double(LENGTH_FLAG, move |e, a| {
                e.mem.set_u8(a[1], flag);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            e.register_double(LOCAL_VECTOR, |e, a| {
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(a[1] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(BUILD_MATRIX, move |e, a| {
                sink.borrow_mut().push(("matrix", a.to_vec()));
                let rows = [
                    [1.0f32, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                ];
                for (row, values) in rows.into_iter().enumerate() {
                    for (lane, value) in values.into_iter().enumerate() {
                        e.mem
                            .set_f32(a[0] + 0x10 * row as u32 + 4 * lane as u32, value);
                    }
                }
                Ret::default()
            });

            let state = e.mem.alloc(0xa0);
            put(e, state + 0x50, [1.0, 2.0, 3.0, 4.0]);
            put(e, state + 0x70, [5.0, 6.0, 7.0, 8.0]);
            put(e, state + 0x80, [2.0, 3.0, 4.0, 0.0]);
            let first = e.mem.alloc(0x10);
            put(e, first, [10.0, 11.0, 12.0, 13.0]);
            let second = e.mem.alloc(0x10);
            put(e, second, [20.0, 21.0, 22.0, 23.0]);
            let position = e.mem.alloc(0x10);
            put(e, position, [30.0, 31.0, 32.0, 33.0]);
            args![position, first, second, state].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_line_triangle_intersection_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_line_triangle_intersection_contact;
    use engine_typed::havok::HAVOK;
    const EPSILON: u32 = 0x0103_2980;

    const MINUS_EPSILON: u32 = 0x010c_b430;

    const HIT: u32 = 0;

    const SCALED: u32 = 4;

    const U: u32 = 8;

    const V: u32 = 12;

    fn vector(e: &mut Engine, v: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x10);
        for (i, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, value);
        }
        Ptr::new(at)
    }

    #[test]
    fn line_triangle_intersection() {
        Diff::new(entry!(
            0x00ce_b6f0,
            support_90_line_triangle_intersection_contact::line_triangle_intersection(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u8
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(EPSILON, 0.0001);
            e.mem.set_f64(MINUS_EPSILON, -0.0001);

            let outputs = e.mem.alloc(0x10);
            e.mem.set_u8(outputs + HIT, 0xee);
            for lane in 1..4 {
                e.mem.set_f32(outputs + 4 * lane, -7.0);
            }
            let point = [0.25, 0.25, 5.0];
            let direction = [0.0, 0.0, -1.0];
            let corners = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
            let flag = 0u8;
            let point = vector(e, point);
            let direction = vector(e, direction);
            let [base, first, second] = corners.map(|corner| vector(e, corner));
            args![
                outputs + HIT,
                outputs + SCALED,
                outputs + U,
                outputs + V,
                point,
                direction,
                base,
                first,
                second,
                flag
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_right_angle_triangle_factors_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact;
    use engine_typed::havok::HAVOK;
    fn triangle(e: &mut Engine, vertices: [[f32; 4]; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (i, vertex) in vertices.into_iter().enumerate() {
            for (lane, value) in vertex.into_iter().enumerate() {
                e.mem.set_f32(at + 0x10 * i as u32 + 4 * lane as u32, value);
            }
        }
        at
    }

    #[test]
    fn triangle_factors_keep_the_x87_nan_sign() {
        // GOG 00cd7160_6. The two edges carry opposite signs on equal NaN payloads.
        let mut e = Engine::new_untyped_for_test();
        let t = triangle(
            &mut e,
            [
                [2, 3, u32::MAX, 0].map(f32::from_bits),
                [-0.0, f32::from_bits(0x7fff_ffff), 1.0, 0.0],
                [-1.0, 1.5, 0.5, 0.0],
            ],
        );
        let out = e.mem.alloc(16);
        support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(
            &mut e,
            Ptr::new(t),
            Ptr::new(out),
        );
        for offset in [0, 4, 8, 12] {
            assert_eq!(e.mem.u32(out + offset), 0x7fff_ffff);
        }
    }

    #[test]
    fn frame_matrix_negates_the_first_factor_before_multiplication() {
        // GOG 00cd73e0_1. FCHS flips the first NaN's sign before FMULP.
        let mut e = Engine::new_untyped_for_test();
        let t = triangle(&mut e, [[f32::from_bits(u32::MAX); 4]; 3]);
        let factors = e.mem.alloc(32);
        for offset in (0..32).step_by(4) {
            e.mem.set_u32(factors + offset, u32::MAX);
        }
        let matrix = e.mem.alloc(80);
        let normal = e.mem.alloc(32);
        support_90_right_angle_triangle_factors_contact::frame_matrix_and_normal_follow_the_formulas(
            &mut e,
            Ptr::new(t),
            Ptr::new(factors),
            Ptr::new(matrix),
            Ptr::new(normal),
        );
        assert_eq!(e.mem.u32(matrix + 0x30), 0x7fff_ffff);
    }

    #[test]
    fn right_angle_triangle_factors() {
        Diff::new(entry!(
            0x00cd_7160,
            support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let t = triangle(e, [[1.0, 0.0, 0.0, 1.0], [0.0; 4], [0.0, 2.0, 0.0, 1.0]]);
            let out = e.mem.alloc(0x10);
            args![t, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn edge_lengths_and_normal_length_are_inverted() {
        Diff::new(entry!(0x00cd_72a0, support_90_right_angle_triangle_factors_contact::edge_lengths_and_normal_length_are_inverted(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let triangle = e.mem.alloc(0x30);
        for (i, v) in [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 4.0, 0.0]]
            .into_iter()
            .enumerate()
        {
            for (j, c) in v.into_iter().enumerate() {
                e.mem.set_f32(triangle + 0x10 * i as u32 + 4 * j as u32, c);
            }
        }
        let out = e.mem.alloc(0x20);
args![triangle, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn frame_matrix_and_normal_follow_the_formulas() {
        Diff::new(entry!(0x00cd_73e0, support_90_right_angle_triangle_factors_contact::frame_matrix_and_normal_follow_the_formulas(Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = [1.0, 2.0, 3.0, 4.0];
        let b = [2.0, 0.0, 1.0, 0.0];
        let c = [0.0, 1.0, 5.0, 2.0];
        let t = triangle(e, [a, b, c]);
        let q = [1.0f32, 2.0, 3.0, 4.0, 5.0];
        let factors = e.mem.alloc(0x20);
        for (i, value) in q.into_iter().enumerate() {
            e.mem.set_f32(factors + 4 * i as u32, value);
        }
        let matrix = e.mem.alloc(0x40);
        let normal = e.mem.alloc(0x10);
args![t, factors, matrix, normal].to_vec()
}).run().assert_same();
    }
}
mod support_90_constructor_writes_the_final_tables_and_numbers_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_constructor_writes_the_final_tables_and_numbers_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0521;

    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0511;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    fn bit_set(e: &mut Engine, count: i32, bits: &[u32]) -> u32 {
        let this = e.mem.alloc(0x80);
        e.mem.set_i32(this + 0xc, count);
        for bit in bits {
            let at = this + 0x40 + (bit >> 5) * 4;
            let word = e.mem.u32(at);
            e.mem.set_u32(at, word | (1 << (bit & 31)));
        }
        this
    }

    #[test]
    fn destructor_releases_children_and_frees_the_array() {
        Diff::new(entry!(0x00cf_5750, support_90_constructor_writes_the_final_tables_and_numbers_dispatch::destructor_releases_children_and_frees_the_array(Ptr))).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                let log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 8, FREE_BLOCK_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(FREE_ARRAY_DOUBLE, move |_, a| {
                    sink.borrow_mut().extend([1, a[1], a[2]]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(FREE_BLOCK_DOUBLE, move |_, a| {
                    sink.borrow_mut().extend([2, a[1], a[2]]);
                    Ret::default()
                });
                let released = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&released);
                e.register_double(RELEASE_REFERENCE, move |_, a| {
                    sink.borrow_mut().push(a[0]);
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                let data = e.mem.alloc(0x30);
                for (i, shape) in [0x111u32, 0, 0x333].into_iter().enumerate() {
                    e.mem.set_u32(data + 0x10 * i as u32, shape);
                }
                e.mem.set_u32(this + 0x18, data);
                e.mem.set_u32(this + 0x1c, 3);
                e.mem.set_u32(this + 0x20, 5);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn next_set_bit_walks_up_to_the_count() {
        Diff::new(entry!(0x00cf_5840, support_90_constructor_writes_the_final_tables_and_numbers_dispatch::next_set_bit_walks_up_to_the_count(Ptr, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[u32::MAX,3,40,99,5000])]).setup(|e, c| {
                let this = bit_set(e, 100, &[3, 40, 99]);
                args![this,c.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_90_single_cast_places_the_position_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_single_cast_places_the_position_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ABSOLUTE_MASK: u32 = 0x0101_7d10;

    const FRACTION_START: u32 = 0x0104_da48;

    const HALF_SCALAR: u32 = 0x0101_6248;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    const NEAR_MINUS_ONE: u32 = 0x010c_b630;

    const NEAR_ONE: u32 = 0x010c_b620;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE_SCALAR: u32 = 0x0101_7718;

    const THREE_VECTOR: u32 = 0x010c_71c0;

    const TOLERANCE: u32 = 0x0101_7d00;

    type V = Vec4;

    const ZERO_SCALAR: u32 = 0x0101_1d78;

    const ZERO_VECTOR: u32 = 0x010c_7160;

    fn st(e: &mut Engine, at: u32, v: V) {
        store_vec(e, at, v);
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>, V, V)>>>;

    #[derive(Clone)]
    struct Reply {
        hit: bool,
        fraction: f32,
        normal: V,
    }

    fn collidable(e: &mut Engine, replies: &[Reply], calls: &Calls) -> u32 {
        let queue = Rc::new(RefCell::new(VecDeque::from(replies.to_vec())));
        for (address, slot) in [(SLOT_FOUR_DOUBLE, 4u32), (SLOT_EIGHT_DOUBLE, 8)] {
            let queue = Rc::clone(&queue);
            let calls = Rc::clone(calls);
            e.register_double(address, move |e, a| {
                let (fraction_at, out_at) = if slot == 4 {
                    (a[5], a[6])
                } else {
                    (a[4], a[5])
                };
                let start = load_vec(e, a[2]);
                let end = load_vec(e, a[3]);
                calls.borrow_mut().push((slot, a.to_vec(), start, end));
                let reply = queue.borrow_mut().pop_front().expect("unexpected cast");
                e.mem.set_u8(a[1], u8::from(reply.hit));
                if reply.hit {
                    e.mem.set_f32(fraction_at, reply.fraction);
                    store_vec(e, out_at, reply.normal);
                }
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        }
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, SLOT_FOUR_DOUBLE);
        e.mem.set_u32(vtable + 8, SLOT_EIGHT_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }

    fn constants(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        put_bits(e, SIGN_MASK, [0x8000_0000; 4]);
        put(e, NEAR_ONE, [0.99999; 4]);
        put(e, NEAR_MINUS_ONE, [-0.999; 4]);
        put(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        put(e, THREE_VECTOR, [3.0; 4]);
        put(e, HALF_VECTOR, [0.5; 4]);
        e.mem.set_f32(ZERO_SCALAR, 0.0);
        e.mem.set_f32(THREE_SCALAR, 3.0);
        e.mem.set_f32(HALF_SCALAR, 0.5);
        e.mem.set_f32(FRACTION_START, 3.4028235e38);
        e.mem.set_f32(TOLERANCE, 0.001);
        put_bits(e, ABSOLUTE_MASK, [0x7fff_ffff; 4]);
        put(e, ZERO_VECTOR, [0.0; 4]);
        put(e, 0x010c_71e0, [-0.5; 4]);
        put(e, 0x010c_7170, [0.0, 0.0, 0.0, 1.0]);
        put_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
        put_bits(e, 0x010c_4c10, [u32::MAX, u32::MAX, u32::MAX, 0]);
        e.mem.set_f32(0x0101_3ea4, 0.01);
        put(e, 0x010e_c7f0, [1.0; 4]);
    }

    fn probe(e: &mut Engine, collidable: u32, second: V) -> (u32, u32, u32, u32, u32, u32) {
        let this = e.mem.alloc(0x100);
        put(e, this + 0x40, [0.0, 0.0, 1.0, 0.0]);
        e.mem.set_f32(this + 0x7c, 0.5);
        e.mem.set_f32(this + 0x80, 2.0);
        let query = e.mem.alloc(0x100);
        e.mem.set_u32(query + 0x64, collidable);
        e.mem.set_u32(query + 0x80, 0x1234);
        let point = e.mem.alloc(0x10);
        put(e, point, [1.0, 2.0, 3.0, 0.0]);
        let other = e.mem.alloc(0x10);
        put(e, other, second);
        let position = e.mem.alloc(0x10);
        let normal = e.mem.alloc(0x10);
        (this, query, point, other, position, normal)
    }

    const SLOT_EIGHT_DOUBLE: u32 = 0x0900_0711;

    const SLOT_FOUR_DOUBLE: u32 = 0x0900_0701;

    fn put(e: &mut Engine, at: u32, v: V) {
        st(e, at, v);
    }

    fn put_bits(e: &mut Engine, at: u32, words: [u32; 4]) {
        for (lane, word) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * lane as u32, word);
        }
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn single_cast_places_the_position() {
        Diff::new(entry!(0x00cd_8a50, support_90_single_cast_places_the_position_dispatch::single_cast_places_the_position(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                constants(e);
                let calls: Calls = Rc::default();
                let normal = [0.0, 0.0, 1.0, 0.0];
                let hit = Reply {
                    hit: true,
                    fraction: 0.25,
                    normal,
                };
                let object = collidable(e, &[hit], &calls);
                let (this, query, point, other, position, out_normal) =
                    probe(e, object, [1.0004, 2.0, 3.0, 0.0]);
                args![this, query, point, other, position, out_normal].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod foot_placement {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::foot_placement;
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
    fn foot_placement_place() {
        Diff::new(entry!(
            0x00cd_8d90,
            foot_placement::place(Ptr, Ptr, Ptr, Ptr)
        ))
        .family_with_doubles(&HAVOK)
        .control_words(&[0x007f, 0x027f])
        .allow_nan_payloads()
        .max_calls(2000)
        .local_at(0x00cd_8a50, 2, 16)
        .local_at(0x00cd_8a50, 3, 16)
        .local_at(0x00cd_8a50, 4, 0)
        .local_at(0x00cd_8a50, 5, 0)
        .local_at(0x00cd_bae0, 0, 0)
        .local_at(0x00cd_9d10, 0, 0)
        .local_at(0x00cd_9d10, 1, 16)
        .local_at(0x00cd_9d10, 2, 16)
        .local_at(0x00c6_6320, 0, 0)
        .local_at(0x00c6_6320, 1, 16)
        .local_at(0x0056_11c0, 0, 16)
        .ignore_calls(&[0x0056_11e0])
        .inputs(&[engine_core::typed::diff::Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
        ])])
        .setup(|e, case| {
            let [a, b, c, d, u, v, track, _] = buffers(e);
            let mode = case.word(0);
            for lane in 0..3 {
                e.mem.set_u32(0x010c_4c00 + 4 * lane, 0x8000_0000);
            }
            values(e, 0x010c_71e0, &[-0.5; 4]);
            values(e, 0x010c_71c0, &[3.; 4]);
            values(e, 0x010c_71d0, &[0.5; 4]);
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.);
            e.mem.set_f32(0x0101_3ea4, 0.01);
            e.mem.set_f32(0x010c_71bc, 1.);
            e.mem.set_f32(0x0104_da48, f32::MAX);
            e.mem.set_f32(0x0101_7d00, 0.001);
            values(e, 0x010e_c7f0, &[1.; 4]);
            e.mem.set_u16(a + 24, 1);
            e.mem.set_f32(a + 96, 0.25);
            e.mem.set_f32(a + 104, 3.);
            e.mem.set_f32(a + 108, 100.);
            e.mem.set_f32(a + 112, -100.);
            e.mem.set_f32(a + 116, 0.125);
            e.mem.set_f32(a + 120, 0.375);
            e.mem.set_f32(a + 128, 2.);
            let bone = u + 48;
            values(e, bone + 32, &[1.; 4]);
            e.mem.set_u32(d + 16, u);
            e.mem.set_u32(d + 28, v);
            e.mem.set_f32(a + 72, 1.);
            e.mem.set_f32(a + 88, 1.);
            e.mem.set_f32(a + 124, 0.5);
            e.mem.set_f32(a + 176, 0.5);
            e.mem.set_f32(b + 8, 1.5);
            e.mem.set_f32(b + 28, 1.);
            e.mem.set_f32(b + 76, 1.);
            values(e, b + 80, &[1.; 4]);
            values(e, b + 48, &[1., 2., 3., 0.]);
            values(e, bone, &[1., 1., 1., 0.]);
            e.mem.set_f32(bone + 28, 1.);
            e.mem.set_u8(b + 96, u8::from(mode != 0));
            e.mem.set_f32(
                b + 104,
                match mode {
                    0..=2 => 0.,
                    3 => 0.005,
                    4 => 0.01,
                    _ => 0.5,
                },
            );
            values(e, a + 48, &[0., 0.5, 0., 0.]);
            values(e, a + 160, &[9., 8., 7., 6.]);
            if mode == 6 {
                e.mem.set_f32(a + 108, 1.25);
            }
            if mode == 7 {
                e.mem.set_f32(a + 112, 2.5);
            }
            if mode >= 8 {
                e.mem.set_u8(a + 132, 1);
                e.mem.set_u8(a + 180, u8::from(mode != 8));
                e.mem.set_f32(a + 100, if mode < 10 { 2. } else { 0. });
                values(e, a + 192, &[2.5, 3., 4., 0.]);
                values(e, a + 208, &[2.5, 3.5, 4., 0.]);
                values(e, a + 224, &[0.5, 0., 0., 0.]);
                e.mem.set_f32(b + 124, 0.25);
            }
            if mode == 11 {
                values(e, a + 144, &[0.25, 3.]);
                values(e, b + 108, &[0.5, 0.25, 0.75, 0.25]);
                e.mem.set_u8(v + 4, 2);
            }
            e.register_double(0x00cd_a180, move |_, _| bone.into_ret());
            e.register_double(0x00cd_8a50, move |e, args| {
                if mode == 1 {
                    return false.into_ret();
                }
                values(e, args[4], &[2., 3., 3.5, 0.]);
                values(e, args[5], &[0., 0., 1., 0.]);
                true.into_ret()
            });
            e.register_double(0x00cd_bae0, move |e, args| {
                assert_eq!(args[2], d);
                assert_eq!(
                    e.mem.u32(args[1] + 40),
                    match mode {
                        4 => 0x3c23_d70a,
                        11 => 0x3f20_0000,
                        _ => 0x3f00_0000,
                    }
                );
                for i in 0..4 {
                    e.mem
                        .set_u32(c + 16 + i * 4, e.mem.u32(args[1] + 64 + i * 4));
                }
                Ret::default()
            });
            e.register_double(0x00cd_ad80, move |_, _| track.into_ret());
            args![a, b, c, d].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_a_missing_modifier_is_made_and_filled_on_either_side_2_forward {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_a_missing_modifier_is_made_and_filled_on_either_side_2_forward;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_MODIFIER: u32 = 0x00d2_7960;

    const FIND_MODIFIER: u32 = 0x00d2_77c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const ONE: u32 = 0x0101_2068;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ALLOCATE_DOUBLE: u32 = 0x0900_0021;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    const NOTIFY_SLOT_DOUBLE: u32 = 0x0900_0061;

    const OWNER_SLOT_DOUBLE: u32 = 0x0900_0041;

    struct Rig {
        first: u32,
        second: u32,
    }

    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, word) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, word);
        }
        at
    }

    #[test]
    fn a_missing_modifier_is_made_and_filled_on_either_side_2() {
        Diff::new(entry!(0x00cd_fac0, support_90_a_missing_modifier_is_made_and_filled_on_either_side_2_forward::a_missing_modifier_is_made_and_filled_on_either_side_2(u32, u32, u32, u32, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


            let owner_answer: bool = false;
let found: u32 =  0;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x14, 7);
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, OWNER_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x18, NOTIFY_SLOT_DOUBLE);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first, vtable);
        e.mem.set_u32(second, vtable);
        let sink = Rc::clone(&log);
        let answer = if owner_answer { owner } else { 0 };
        e.register_double(OWNER_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("owner", a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(NOTIFY_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("notify", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(FIND_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("find", a.to_vec()));
            Ret {
                eax: found,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ADD_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("add", a.to_vec()));
            Ret::default()
        });
        let block = e.mem.alloc(0x40);
        let allocator_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator_vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, allocator_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("allocate", a.to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0xf0);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        e.mem.set_u32(ONE, 0x3f80_0000);
        let r = Rig{first, second};
            let (a, b) = (
                vector(e, [1, 2, 3, 4]),
                vector(e, [5, 6, 7, 8]),
            );
args![r.first, 7u32, 0u32, r.second, a, b].to_vec()
}).run().assert_same();
    }
}
mod support_90_listeners_are_notified_inside_the_section_1_forward {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_listeners_are_notified_inside_the_section_1_forward;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    const SLOT_4_DOUBLE: u32 = 0x0900_0041;

    const SLOT_8_DOUBLE: u32 = 0x0900_0081;

    #[test]
    fn listeners_are_notified_inside_the_section_1() {
        Diff::new(entry!(0x00c9_83e0, support_90_listeners_are_notified_inside_the_section_1_forward::listeners_are_notified_inside_the_section_1(Ptr, u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


            let count: u32 = 3;

        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("enter", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("leave", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_4_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("slot4", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_8_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("slot8", a.to_vec()));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, SLOT_4_DOUBLE);
        e.mem.set_u32(vtable + 8, SLOT_8_DOUBLE);
        let listeners: Vec<u32> = (0..3)
            .map(|_| {
                let listener = e.mem.alloc(0x10);
                e.mem.set_u32(listener, vtable);
                listener
            })
            .collect();
        let data = e.mem.alloc(0x10);
        for (i, listener) in listeners.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *listener);
        }
        let list = e.mem.alloc(0x20);
        e.mem.set_u32(list + 8, data);
        e.mem.set_u32(list + 0xc, count);
        e.mem.set_u32(list + 0x14, 0x0222_2000);
        let ( _log, list, _listeners) = (log, list, listeners);
args![list, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn listeners_are_notified_inside_the_section_2() {
        Diff::new(entry!(0x00c9_8440, support_90_listeners_are_notified_inside_the_section_1_forward::listeners_are_notified_inside_the_section_2(Ptr, u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


            let count: u32 = 3;

        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("enter", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("leave", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_4_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("slot4", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_8_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("slot8", a.to_vec()));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, SLOT_4_DOUBLE);
        e.mem.set_u32(vtable + 8, SLOT_8_DOUBLE);
        let listeners: Vec<u32> = (0..3)
            .map(|_| {
                let listener = e.mem.alloc(0x10);
                e.mem.set_u32(listener, vtable);
                listener
            })
            .collect();
        let data = e.mem.alloc(0x10);
        for (i, listener) in listeners.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *listener);
        }
        let list = e.mem.alloc(0x20);
        e.mem.set_u32(list + 8, data);
        e.mem.set_u32(list + 0xc, count);
        e.mem.set_u32(list + 0x14, 0x0222_2000);
        let ( _log, list, _listeners) = (log, list, listeners);
args![list, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
}).run().assert_same();
    }
}
mod support_90_report_map_error_job_results {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_report_map_error_job_results;
    const ADD_REFERENCE: u32 = 0x00c9_03a0;

    const OSTREAM_CONSTRUCT: u32 = 0x00cc_00b0;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;

    #[test]
    fn report_map_error() {
        Diff::new(entry!(
            0x00cb_1750,
            support_90_report_map_error_job_results::report_map_error(u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let table = e.mem.alloc(0x20);
            let reporter = e.mem.alloc(8);
            e.mem.set_u32(table + 12, 0x0900_000c);
            e.mem.set_u32(reporter, table);
            e.mem.set_u32(0x0126_8360, reporter);
            for addr in [
                OSTREAM_CONSTRUCT,
                ADD_REFERENCE,
                OSTREAM_WRITE_TEXT,
                OSTREAM_DESTRUCT,
                0x0900_000c,
            ] {
                e.register_double(addr, |_, _| 0u32.into_ret());
            }
            e.register_double(0x00d2_74c0, |_, _| Ret {
                eax: 0x7777,
                ..Ret::default()
            });

            args![0x5555u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_a_count_of_zero_changes_nothing_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_a_count_of_zero_changes_nothing_link;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_6248;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const ONE: u32 = 0x0101_2068;

    const THREE: u32 = 0x0101_7718;

    const THREE_VECTOR: u32 = 0x010c_71c0;

    const ZERO: u32 = 0x0101_1d78;

    const MIDDLE: [[f32; 4]; 6] = [
        [1.0, 2.0, 2.0, 0.0],
        [0.0, 3.0, 4.0, 0.0],
        [1.0, 1.0, 1.0, 1.0],
        [2.0, 3.0, 6.0, 0.0],
        [0.0, 0.0, 12.0, 5.0],
        [8.0, 0.0, 0.0, 6.0],
    ];

    fn blocks(e: &mut Engine, middle: &[[f32; 4]]) -> u32 {
        let at = e.mem.alloc(0x30 * middle.len().max(1) as u32);
        for (i, row) in middle.iter().enumerate() {
            let block = at + 0x30 * i as u32;
            for lane in 0..4 {
                e.mem
                    .set_f32(block + 4 * lane, 1.0 + lane as f32 + i as f32);
                e.mem.set_f32(block + 0x10 + 4 * lane, row[lane as usize]);
                e.mem
                    .set_f32(block + 0x20 + 4 * lane, 10.0 * (1.0 + lane as f32));
            }
        }
        at
    }

    fn scales(e: &mut Engine, values: &[f32]) -> u32 {
        let at = e.mem.alloc(4 * values.len().max(1) as u32);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *value);
        }
        at
    }

    #[test]
    fn a_count_of_zero_changes_nothing() {
        Diff::new(entry!(
            0x00ce_4e20,
            support_90_a_count_of_zero_changes_nothing_link::a_count_of_zero_changes_nothing(
                Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ONE, 1.0);
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            for lane in 0..4 {
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            let at = blocks(e, &MIDDLE[..1]);
            let scale_at = scales(e, &[2.0]);
            args![at, scale_at, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_multiplies_two_quaternions_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_multiplies_two_quaternions_link;
    use engine_typed::havok::HAVOK;
    fn set_quaternion(e: &mut Engine, values: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *value);
        }
        at
    }

    #[test]
    fn multiplies_two_quaternions() {
        Diff::new(entry!(
            0x00ce_0ca0,
            support_90_multiplies_two_quaternions_link::multiplies_two_quaternions(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = set_quaternion(e, [1.0, 2.0, 3.0, 4.0]);
            let b = set_quaternion(e, [5.0, 6.0, 7.0, 8.0]);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_quaternion_identity_and_half_turn_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_quaternion_identity_and_half_turn_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ABSOLUTE_MASK: u32 = 0x0101_7d10;

    const FRACTION_START: u32 = 0x0104_da48;

    const HALF_SCALAR: u32 = 0x0101_6248;

    const HALF_TURN: u32 = 0x00cb_2700;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    const NEAR_MINUS_ONE: u32 = 0x010c_b630;

    const NEAR_ONE: u32 = 0x010c_b620;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE_SCALAR: u32 = 0x0101_7718;

    const THREE_VECTOR: u32 = 0x010c_71c0;

    const TOLERANCE: u32 = 0x0101_7d00;

    type V = Vec4;

    const ZERO_SCALAR: u32 = 0x0101_1d78;

    const ZERO_VECTOR: u32 = 0x010c_7160;

    fn st(e: &mut Engine, at: u32, v: V) {
        store_vec(e, at, v);
    }

    fn constants(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        put_bits(e, SIGN_MASK, [0x8000_0000; 4]);
        put(e, NEAR_ONE, [0.99999; 4]);
        put(e, NEAR_MINUS_ONE, [-0.999; 4]);
        put(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        put(e, THREE_VECTOR, [3.0; 4]);
        put(e, HALF_VECTOR, [0.5; 4]);
        e.mem.set_f32(ZERO_SCALAR, 0.0);
        e.mem.set_f32(THREE_SCALAR, 3.0);
        e.mem.set_f32(HALF_SCALAR, 0.5);
        e.mem.set_f32(FRACTION_START, 3.4028235e38);
        e.mem.set_f32(TOLERANCE, 0.001);
        put_bits(e, ABSOLUTE_MASK, [0x7fff_ffff; 4]);
        put(e, ZERO_VECTOR, [0.0; 4]);
        put(e, 0x010c_71e0, [-0.5; 4]);
        put(e, 0x010c_7170, [0.0, 0.0, 0.0, 1.0]);
        put_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
        put_bits(e, 0x010c_4c10, [u32::MAX, u32::MAX, u32::MAX, 0]);
        e.mem.set_f32(0x0101_3ea4, 0.01);
        put(e, 0x010e_c7f0, [1.0; 4]);
    }

    fn put(e: &mut Engine, at: u32, v: V) {
        st(e, at, v);
    }

    fn quaternion(e: &mut Engine, p: V, q: V) -> V {
        let this = e.mem.alloc(0x10);
        let a0 = e.mem.alloc(0x10);
        let a1 = e.mem.alloc(0x10);
        put(e, a0, p);
        put(e, a1, q);
        e.call(0x00cd_9d10, &args![this, a0, a1]);
        load_vec(e, this)
    }

    fn put_bits(e: &mut Engine, at: u32, words: [u32; 4]) {
        for (lane, word) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * lane as u32, word);
        }
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn quaternion_identity_and_half_turn() {
        Diff::new(entry!(
            0x00cd_9d10,
            support_90_quaternion_identity_and_half_turn_link::quaternion_identity_and_half_turn(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            constants(e);
            let p = [0.6, 0.8, 0.0, 0.0];
            assert_eq!(quaternion(e, p, p), [0.0, 0.0, 0.0, 1.0]);
            let log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(HALF_TURN, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            let a0 = e.mem.alloc(0x10);
            let a1 = e.mem.alloc(0x10);
            put(e, a0, [1.0, 0.0, 0.0, 0.0]);
            put(e, a1, [-1.0, 0.0, 0.0, 0.0]);
            args![this, a0, a1].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_weights_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_weights_numeric;
    use engine_typed::havok::HAVOK;
    fn vector(e: &mut Engine, v: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x40);
        for (i, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, c);
        }
        e.mem.set_f32(at + 12, 1.0);
        Ptr::new(at)
    }

    #[test]
    fn weights() {
        Diff::new(entry!(
            0x00cd_7530,
            support_90_weights_numeric::weights(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let [p, a, b, c] = [
                [0.25, 0.25, 0.0],
                [0.0; 3],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
            ]
            .map(|v| vector(e, v));
            let out = e.mem.alloc(0x10);
            for i in 0..3 {
                e.mem.set_f32(out + 4 * i, 9.0);
            }
            args![p, a, b, c, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_a_count_of_zero_moves_nothing_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_a_count_of_zero_moves_nothing_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;

    const ACTIVATE: u32 = 0x00c9_c1d0;

    const SET_POSITION_AND_ROTATION: u32 = 0x00ca_8860;

    const TOLERANCE: u32 = 0x0101_7d00;

    const VELOCITY_VECTOR: u32 = 0x0126_7e30;

    fn rig(e: &mut Engine, stored_a: [f32; 4], stored_b: [f32; 4]) -> (Log, u32, u32, u32) {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for (address, name) in [
            (SET_POSITION_AND_ROTATION, "set"),
            (ACTIVATE, "activate"),
            (MOTION_SLOT_40, "slot40"),
            (MOTION_SLOT_44, "slot44"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        e.mem.set_f32(TOLERANCE, 0.001);
        for lane in 0..4 {
            e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
        }
        for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
            e.mem.set_f32(VELOCITY_VECTOR + 4 * lane as u32, value);
        }
        let motion_vtable = e.mem.alloc(0x80);
        e.mem.set_u32(motion_vtable + 0x40, MOTION_SLOT_40);
        e.mem.set_u32(motion_vtable + 0x44, MOTION_SLOT_44);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(body + 0xe0, motion_vtable);
        for lane in 0..4 {
            e.mem
                .set_f32(body + 0x1b0 + 4 * lane, stored_a[lane as usize]);
            e.mem
                .set_f32(body + 0x1c0 + 4 * lane, stored_b[lane as usize]);
        }
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x1c, 3);
        let bodies = e.mem.alloc(0x10);
        e.mem.set_u32(bodies + 4, body);
        let indices = e.mem.alloc(0x10);
        for (i, value) in [1i32, -1, 0].into_iter().enumerate() {
            e.mem.set_i32(indices + 4 * i as u32, value);
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x2c, owner);
        e.mem.set_u32(this + 0x20, indices);
        e.mem.set_u32(this + 8, bodies);
        (log, this, body, bodies)
    }

    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    const MOTION_SLOT_40: u32 = 0x0900_0401;

    const MOTION_SLOT_44: u32 = 0x0900_0441;

    #[test]
    fn a_count_of_zero_moves_nothing() {
        Diff::new(entry!(
            0x00ce_1560,
            support_90_a_count_of_zero_moves_nothing_object::a_count_of_zero_moves_nothing(
                Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_, this, _, _) = rig(e, [9.0; 4], [9.0; 4]);
            let owner = e.mem.u32(this + 0x2c);
            e.mem.set_u32(owner + 0x1c, 0);
            let transforms = e.mem.alloc(0x120);
            args![this, transforms].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word_object;
    use engine_typed::havok::HAVOK;
    const LAST_ROW_CONSTANT: u32 = 0x010c_7170;

    const ROW_MASK: u32 = 0x010c_4c10;

    #[test]
    fn matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word() {
        Diff::new(entry!(0x00cb_2050, support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word_object::matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for (lane, word) in [0xffff_ffffu32, 0xffff_ffff, 0xffff_ffff, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(ROW_MASK + 4 * lane as u32, word);
                }
                for (lane, word) in [0x1u32, 0x2, 0x3, 0x3f80_0000].into_iter().enumerate() {
                    e.mem.set_u32(LAST_ROW_CONSTANT + 4 * lane as u32, word);
                }
                let matrix = e.mem.alloc(0x40);
                for i in 0..16 {
                    e.mem.set_u32(matrix + 4 * i, 0x1111_0000 + i);
                }
                let out = e.mem.alloc(0x40);
                args![matrix, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn matrix_copy_in_the_other_direction_is_the_same_copy() {
        Diff::new(entry!(0x00cb_20b0, support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word_object::matrix_copy_in_the_other_direction_is_the_same_copy(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                for (lane, word) in [0xffff_ffffu32, 0xffff_ffff, 0xffff_ffff, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(ROW_MASK + 4 * lane as u32, word);
                }
                for (lane, word) in [0x1u32, 0x2, 0x3, 0x3f80_0000].into_iter().enumerate() {
                    e.mem.set_u32(LAST_ROW_CONSTANT + 4 * lane as u32, word);
                }
                let matrix = e.mem.alloc(0x40);
                for i in 0..16 {
                    e.mem.set_u32(matrix + 4 * i, 0x1111_0000 + i);
                }
                let this = e.mem.alloc(0x40);
                args![this, matrix].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_90_own_records_are_copied_where_flagged_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_own_records_are_copied_where_flagged_object;
    use engine_typed::havok::HAVOK;
    #[test]
    fn own_records_are_copied_where_flagged() {
        Diff::new(entry!(0x00cd_d2d0, support_90_own_records_are_copied_where_flagged_object::own_records_are_copied_where_flagged(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let object = e.mem.alloc(0x40);
                let flags = e.mem.alloc(0x20);
                for (i, flag) in [1u8, 0, 2, 0].into_iter().enumerate() {
                    e.mem.set_u8(flags + 8 * i as u32 + 4, flag);
                }
                e.mem.set_u32(object + 0x18, flags);
                e.mem.set_u32(object + 0x1c, 4);
                let records = e.mem.alloc(0x30 * 4);
                let other = e.mem.alloc(0x30 * 4);
                for i in 0..48 {
                    e.mem.set_u32(records + 4 * i, 0x1000 + i);
                    e.mem.set_u32(other + 4 * i, 0x2000 + i);
                }
                e.mem.set_u32(object + 0x24, records);

                args![object, other].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn explicit_source_records_are_copied_where_flagged() {
        Diff::new(entry!(0x00cd_d320, support_90_own_records_are_copied_where_flagged_object::explicit_source_records_are_copied_where_flagged(Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let object = e.mem.alloc(0x40);
                let flags = e.mem.alloc(0x20);
                for (i, flag) in [1u8, 0, 2, 0].into_iter().enumerate() {
                    e.mem.set_u8(flags + 8 * i as u32 + 4, flag);
                }
                e.mem.set_u32(object + 0x18, flags);
                e.mem.set_u32(object + 0x1c, 4);
                let records = e.mem.alloc(0x30 * 4);
                let other = e.mem.alloc(0x30 * 4);
                for i in 0..48 {
                    e.mem.set_u32(records + 4 * i, 0x1000 + i);
                    e.mem.set_u32(other + 4 * i, 0x2000 + i);
                }
                e.mem.set_u32(object + 0x24, records);

                args![object, records, other].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_90_small_magnitudes_call_the_library_and_large_ones_clamp_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_small_magnitudes_call_the_library_and_large_ones_clamp_object;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARC_FUNCTION: u32 = 0x00ec_9650;

    const ONE: u32 = 0x0101_2068;

    const OTHER_RESULT: u32 = 0x0101_6b78;

    const POSITIVE_RESULT: u32 = 0x0101_ff38;

    #[test]
    fn small_magnitudes_call_the_library_and_large_ones_clamp() {
        Diff::new(entry!(0x00ce_0c40, support_90_small_magnitudes_call_the_library_and_large_ones_clamp_object::small_magnitudes_call_the_library_and_large_ones_clamp(f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(ONE, 1.0);
                e.mem.set_u32(POSITIVE_RESULT, 0x3fc9_0fdb);
                e.mem.set_u32(OTHER_RESULT, 0xbfc9_0fdb);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&seen);
                e.register_double(ARC_FUNCTION, move |_, a| {
                    let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    sink.borrow_mut().push(x);
                    Ret {
                        st0: x.asin(),
                        ..Ret::default()
                    }
                });
                args![0.5f32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_90_the_one_vector_function_handles_new_and_existing_modifiers_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_the_one_vector_function_handles_new_and_existing_modifiers_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_MODIFIER: u32 = 0x00d2_7960;

    const FIND_MODIFIER: u32 = 0x00d2_77c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const ONE: u32 = 0x0101_2068;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ALLOCATE_DOUBLE: u32 = 0x0900_0021;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    const NOTIFY_SLOT_DOUBLE: u32 = 0x0900_0061;

    const OWNER_SLOT_DOUBLE: u32 = 0x0900_0041;

    struct Rig {
        first: u32,
        second: u32,
    }

    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, word) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, word);
        }
        at
    }

    #[test]
    fn the_one_vector_function_handles_new_and_existing_modifiers() {
        Diff::new(entry!(0x00cd_f960, support_90_the_one_vector_function_handles_new_and_existing_modifiers_query::the_one_vector_function_handles_new_and_existing_modifiers(u32, u32, u32, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let (side, _vector_at, _ones_at) = [(7u32, 0x20u32, 0x30u32), (8, 0x30, 0x20)][0];
            let owner_answer: bool = true;
let found: u32 =  0;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x14, 7);
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, OWNER_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x18, NOTIFY_SLOT_DOUBLE);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first, vtable);
        e.mem.set_u32(second, vtable);
        let sink = Rc::clone(&log);
        let answer = if owner_answer { owner } else { 0 };
        e.register_double(OWNER_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("owner", a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(NOTIFY_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("notify", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(FIND_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("find", a.to_vec()));
            Ret {
                eax: found,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ADD_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("add", a.to_vec()));
            Ret::default()
        });
        let block = e.mem.alloc(0x40);
        let allocator_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator_vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, allocator_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("allocate", a.to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        e.mem.set_u32(ONE, 0x3f80_0000);
        let r = Rig{first, second};
            let v = vector(e, [1, 2, 3, 4]);
args![r.first, side, r.second, v].to_vec()
}).run().assert_same();
    }
}
mod scalar {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::typed::diff::Input;
    use engine_typed::havok::runtime_helpers::scalar;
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
    fn clear_collision_bit() {
        Diff::new(entry!(0x00cf_4f00, scalar::clear_collision_bit(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 63])
            .run()
            .assert_same();
    }

    #[test]
    fn set_collision_bit() {
        Diff::new(entry!(0x00cf_4f30, scalar::set_collision_bit(Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|e, c| vec![record(e, c.word(0)), c.word(0) & 63])
            .run()
            .assert_same();
    }

    #[test]
    fn read_key_second() {
        Diff::new(entry!(0x00cf_5080, scalar::read_key_second(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|e, c| vec![linked(e, c.word(0), 8), c.word(0) & 3])
            .run()
            .assert_same();
    }

    #[test]
    fn store_indexed_word() {
        Diff::new(entry!(
            0x00cf_50a0,
            scalar::store_indexed_word(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![linked(e, c.word(0), 24), c.word(0) & 3, c.word(0)])
        .run()
        .assert_same();
    }
}
mod support_90_an_existing_modifier_is_updated_in_place_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_an_existing_modifier_is_updated_in_place_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_MODIFIER: u32 = 0x00d2_7960;

    const FIND_MODIFIER: u32 = 0x00d2_77c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const ONE: u32 = 0x0101_2068;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ALLOCATE_DOUBLE: u32 = 0x0900_0021;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    const NOTIFY_SLOT_DOUBLE: u32 = 0x0900_0061;

    const OWNER_SLOT_DOUBLE: u32 = 0x0900_0041;

    struct Rig {
        first: u32,
        second: u32,
    }

    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, word) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, word);
        }
        at
    }

    #[test]
    fn an_existing_modifier_is_updated_in_place() {
        Diff::new(entry!(0x00cd_f850, support_90_an_existing_modifier_is_updated_in_place_scene::an_existing_modifier_is_updated_in_place(u32, u32, u32, u32, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let owner_answer: bool = true;
let found: u32 =  0;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x14, 7);
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, OWNER_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x18, NOTIFY_SLOT_DOUBLE);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first, vtable);
        e.mem.set_u32(second, vtable);
        let sink = Rc::clone(&log);
        let answer = if owner_answer { owner } else { 0 };
        e.register_double(OWNER_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("owner", a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(NOTIFY_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("notify", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(FIND_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("find", a.to_vec()));
            Ret {
                eax: found,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ADD_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("add", a.to_vec()));
            Ret::default()
        });
        let block = e.mem.alloc(0x40);
        let allocator_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator_vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, allocator_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("allocate", a.to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        e.mem.set_u32(ONE, 0x3f80_0000);
        let r = Rig{first, second};
        let existing = e.mem.alloc(0x40);
        e.register_double(FIND_MODIFIER, move |_, _| Ret {
            eax: existing,
            ..Ret::default()
        });
        let (a, b) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
        );
args![r.first, 7u32, 0u32, r.second, a, b].to_vec()
}).run().assert_same();
    }
}
mod class_name_dispatch_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::class_name_dispatch_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const FIND_CLASS: u32 = 0x00d4_7f90;

    const SOURCE_OBJECT: u32 = 0x0126_8b08;

    const NAME_SLOT_DOUBLE: u32 = 0x0900_0181;

    const SOURCE_SLOT_DOUBLE: u32 = 0x0900_00c1;

    #[test]
    fn dispatch_class_name() {
        Diff::new(entry!(
            0x00cc_0820,
            class_name_dispatch_sdk::dispatch_class_name(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(SOURCE_SLOT_DOUBLE, move |_, a| {
                sink.borrow_mut().push((1, a.to_vec()));
                Ret {
                    eax: 0x111,
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            let this = e.mem.alloc(0x10);
            let replacement = e.mem.alloc(0x40);
            e.register_double(FIND_CLASS, move |e, a| {
                e.mem.set_u32(this, replacement);
                sink.borrow_mut().push((2, a.to_vec()));
                Ret {
                    eax: 0x222,
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                sink.borrow_mut().push((3, a.to_vec()));
                Ret {
                    eax: 0x333,
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(NAME_SLOT_DOUBLE, move |_, a| {
                sink.borrow_mut().push((4, a.to_vec()));
                Ret::default()
            });
            let source_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(source_vtable + 0xc, SOURCE_SLOT_DOUBLE);
            let source = e.mem.alloc(0x10);
            e.mem.set_u32(source, source_vtable);
            e.set_global(SOURCE_OBJECT, source);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x18, NAME_SLOT_DOUBLE);

            e.mem.set_u32(this, vtable);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_90_constructor_writes_every_default_and_nothing_else_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_constructor_writes_every_default_and_nothing_else_sdk;
    use engine_typed::havok::HAVOK;
    const SOURCES: [u32; 18] = [
        0x0101_1d78,
        0x010c_6370,
        0x0105_9ac8,
        0x0101_3d84,
        0x0101_8180,
        0x0104_da48,
        0x010c_636c,
        0x010c_6368,
        0x0101_e2bc,
        0x0101_df44,
        0x0101_7718,
        0x0101_e570,
        0x0101_7868,
        0x0102_d934,
        0x0102_226c,
        0x0102_09a0,
        0x0101_3ea4,
        0x0101_41cc,
    ];

    #[test]
    fn constructor_writes_every_default_and_nothing_else() {
        Diff::new(entry!(0x00c9_0b80, support_90_constructor_writes_every_default_and_nothing_else_sdk::constructor_writes_every_default_and_nothing_else(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        for (i, &at) in SOURCES.iter().enumerate() {
            e.mem.set_u32(at, 0x3f00_0000 + 0x1111 * (i as u32 + 1));
        }
        e.mem.set_u32(0x0101_8180, 0x7f80_0001);
        let _source = |e: &Engine, at: u32| e.mem.u32(at);
        let this = e.mem.alloc(0xe8);
        e.mem.write(this, &[0xaa; 0xe8]);
args![this].to_vec()
}).run().assert_same();
    }
}
mod support_90_copying_the_words_recounts_the_clear_bits_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_copying_the_words_recounts_the_clear_bits_sdk;
    use engine_typed::havok::HAVOK;
    const COUNT_SET_BITS: u32 = 0x00d8_6680;

    #[test]
    fn copying_the_words_recounts_the_clear_bits() {
        Diff::new(entry!(0x00cf_4f70, support_90_copying_the_words_recounts_the_clear_bits_sdk::copying_the_words_recounts_the_clear_bits(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register_double(COUNT_SET_BITS, |e, a| {
            let set: u32 = (0..a[1])
                .map(|i| e.mem.u32(a[0] + 4 * i).count_ones())
                .sum();
            Ret {
                eax: set,
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x70);
        e.mem.set_u32(this + 0x1c, 40);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, 0xff);
        e.mem.set_u32(data + 4, 0x0f);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 2);
args![this, array].to_vec()
}).run().assert_same();
    }
}
mod support_90_initialiser_writes_the_defaults_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_initialiser_writes_the_defaults_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RELEASE_FIELD: u32 = 0x00c9_05b0;

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0101;

    #[test]
    fn destructor_frees_owned_arrays_and_releases_the_pointers() {
        Diff::new(entry!(0x00ce_5370, support_90_initialiser_writes_the_defaults_sdk::destructor_frees_owned_arrays_and_releases_the_pointers(Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push((1, a[1], a[2]));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(RELEASE_FIELD, move |_, a| {
            sink.borrow_mut().push((2, a[0], 0));
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, 0x111);
        e.mem.set_u32(this + 4, 0x222);
        for (offset, data, capacity) in [
            (0x8u32, 0x5000u32, 3u32),
            (0x14, 0x6000, 0x4000_0002),
            (0x20, 0x7000, 0x8000_0004),
        ] {
            e.mem.set_u32(this + offset, data);
            e.mem.set_u32(this + offset + 4, 9);
            e.mem.set_u32(this + offset + 8, capacity);
        }
args![this].to_vec()
}).run().assert_same();
    }
}
mod support_90_masks_the_first_vector_and_copies_the_second_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_masks_the_first_vector_and_copies_the_second_sdk;
    use engine_typed::havok::HAVOK;
    const MASK_010C4C10: u32 = 0x010c_4c10;

    #[test]
    fn masks_the_first_vector_and_copies_the_second() {
        Diff::new(entry!(0x00cf_2280, support_90_masks_the_first_vector_and_copies_the_second_sdk::masks_the_first_vector_and_copies_the_second(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x010c_4000, 0x1000);
        for (i, word) in [0xffff_ffffu32, 0xffff_ffff, 0xffff_ffff, 0]
            .iter()
            .enumerate()
        {
            e.mem.set_u32(MASK_010C4C10 + 4 * i as u32, *word);
        }
        let first = e.mem.alloc(16);
        let second = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_u32(first + 4 * i, 0x1111_1111 * (i + 1));
            e.mem.set_u32(second + 4 * i, 0xa000_0000 + i);
        }
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x44, 0x1234);
args![Ptr::<()>::new(this),
                Ptr::<()>::new(first),
                Ptr::<()>::new(second)].to_vec()
}).run().assert_same();
    }
}
mod support_90_min_returns_a_only_when_b_is_greater_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_min_returns_a_only_when_b_is_greater_sdk;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    type Lanes = [f32; 4];

    const SIGN_MASK: u32 = 0x010c_44d0;

    #[test]
    fn aabb_of_a_transformed_box_spreads_around_the_translation() {
        Diff::new(entry!(0x00c9_e120, support_90_min_returns_a_only_when_b_is_greater_sdk::aabb_of_a_transformed_box_spreads_around_the_translation(Ptr, Ptr, f32, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let transform = e.mem.alloc(0x40);
        let columns: [Lanes; 4] = [
            [1.0, -2.0, 0.5, 0.0],
            [0.0, 3.0, -1.0, 0.0],
            [-1.0, 0.0, 2.0, 0.0],
            [10.0, 20.0, 30.0, 1.0],
        ];
        for (i, c) in columns.iter().enumerate() {
            for (lane, value) in c.iter().enumerate() {
                e.mem
                    .set_f32(transform + 16 * i as u32 + 4 * lane as u32, *value);
            }
        }
        let half = e.mem.alloc(0x10);
        for (lane, value) in [2.0f32, 1.0, 4.0, 0.0].iter().enumerate() {
            e.mem.set_f32(half + 4 * lane as u32, *value);
        }
        let out = e.mem.alloc(0x20);
args![transform, half, 0.25f32, out].to_vec()
}).run().assert_same();
    }
}
mod support_90_sets_every_word_to_one_and_flags_the_object_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_sets_every_word_to_one_and_flags_the_object_sdk;
    use engine_typed::havok::HAVOK;
    #[test]
    fn sets_every_word_to_one_and_flags_the_object() {
        Diff::new(entry!(0x00cd_9fe0, support_90_sets_every_word_to_one_and_flags_the_object_sdk::sets_every_word_to_one_and_flags_the_object(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let owner = e.mem.alloc(0x40);
        let table = e.mem.alloc(0x40);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, owner);
        e.mem.set_u32(this + 0x1c, table);
        e.mem.set_u8(this + 0x29, 7);
        for i in 0..4 {
            e.mem.set_u32(table + 4 * i, 0xaaaa_aaaa);
        }
        e.mem.set_u32(owner + 0x1c, 3);
args![this].to_vec()
}).run().assert_same();
    }
}
mod support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const INIT_PART: u32 = 0x00cf_2280;

    const INIT_SELF: u32 = 0x00cb_2d90;

    #[test]
    fn the_record_takes_the_vector_the_unit_float_and_a_zero_vector() {
        Diff::new(entry!(0x00cf_2410, support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector_sdk::the_record_takes_the_vector_the_unit_float_and_a_zero_vector(Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let calls: RecordedCalls = Rc::new(RefCell::new(Vec::new()));
        for address in [INIT_PART, INIT_SELF] {
            let sink = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let this = e.mem.alloc(0xb0);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_f32(first + 4 * i, 1.5 + i as f32);
            e.mem.set_u32(this + 0x90 + 4 * i, 0xffff_ffff);
        }
args![this, first, second].to_vec()
}).run().assert_same();
    }
}
mod support_90_cast_ray_with_collector_builds_the_body_record_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_cast_ray_with_collector_builds_the_body_record_state;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CHILD_DOUBLE: u32 = 0x0900_0200;

    fn list_shape(e: &mut Engine, count: u32, slot: u32) -> (u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, CHILD_DOUBLE);
        let data = e.mem.alloc(16 * count.max(1));
        let shape = e.mem.alloc(0x80);
        e.mem.set_u32(shape + 0x18, data);
        e.mem.set_u32(shape + 0x1c, count);
        let mut children = Vec::new();
        for i in 0..count {
            let child = e.mem.alloc(0x10);
            e.mem.set_u32(child, vtable);
            e.mem.set_u32(data + 16 * i, child);
            e.mem.set_u32(data + 16 * i + 4, 0x100 + i);
            children.push(child);
        }
        (shape, children)
    }

    #[test]
    fn cast_ray_with_collector_builds_the_body_record() {
        Diff::new(entry!(0x00cf_52c0, support_90_cast_ray_with_collector_builds_the_body_record_state::cast_ray_with_collector_builds_the_body_record(Ptr, Ptr, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(0x100);

                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.mem.set_u32(PROFILE_SLOT, 2);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });

                let (shape, _children) = list_shape(e, 3, 0x24);
                e.mem.set_u32(shape + 0x50, 0b110);
                let records = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&records);
                e.register_double(CHILD_DOUBLE, move |e, a| {
                    let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                    log.borrow_mut().push((a[0], a[1], a[3], record));
                    Ret::default()
                });
                let input = e.mem.alloc(0x30);
                let body = e.mem.alloc(0x10);
                e.mem.set_u32(body + 8, 0x77);

                let frame = e.next_stack_local(0x34);
                let seen = Rc::clone(&records);
                e.register_double(CHILD_DOUBLE, move |e, a| {
                    assert_eq!(a[2], frame + 0x14);
                    let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                    seen.borrow_mut().push((a[0], a[1], a[3], record));
                    Ret::default()
                });
                args![shape, input, body, 0x5555u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_90_without_the_lock_the_objects_are_released_directly_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_without_the_lock_the_objects_are_released_directly_traversal;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const LOCK_STRUCTURE: u32 = 0x0126_81d4;

    const LOCK_TLS_INDEX: u32 = 0x0126_81d8;

    const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TLS_SET_VALUE: u32 = 0x00fd_f04c;

    type Log = crate::Observations<(&'static str, u32, u32)>;

    #[test]
    fn without_the_lock_the_objects_are_released_directly() {
        Diff::new(entry!(0x00c9_0740, support_90_without_the_lock_the_objects_are_released_directly_traversal::without_the_lock_the_objects_are_released_directly(Ptr, i32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let lock_on: bool = false;
                let tls: u32 = 0;

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let lock = e.mem.alloc(0x40);
                e.map(LOCK_STRUCTURE, 8);
                e.set_global(LOCK_STRUCTURE, lock);
                e.set_global(LOCK_TLS_INDEX, 5u32);
                e.mem.set_u32(lock + 8, u32::from(lock_on));
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let slot = Rc::new(RefCell::new(tls));
                let reads = Rc::clone(&slot);
                e.register_double(TLS_GET_VALUE, move |_, a| {
                    assert_eq!(a[0], 5);
                    Ret {
                        eax: *reads.borrow(),
                        ..Ret::default()
                    }
                });
                let writes = Rc::clone(&slot);
                let sink = Rc::clone(&log);
                e.register_double(TLS_SET_VALUE, move |_, a| {
                    sink.borrow_mut().push(("set", a[0], a[1]));
                    *writes.borrow_mut() = a[1];
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("enter", a[0], 0));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
                    sink.borrow_mut().push(("leave", a[0], 0));
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(REMOVE_REFERENCE_UNCHECKED, move |_, a| {
                    sink.borrow_mut().push(("release", a[0], 0));
                    Ret::default()
                });
                let objects = e.mem.alloc(0x20);
                for i in 0..3 {
                    e.mem.set_u32(objects + 8 * i, 0x100 + i);
                }
                let (_log, _, objects) = (log, lock, objects);
                args![objects, 3u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_90_calc_size_for_spu_fills_the_entries_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_calc_size_for_spu_fills_the_entries_vector;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CHILD_DOUBLE: u32 = 0x0900_0200;

    fn list_shape(e: &mut Engine, count: u32, slot: u32) -> (u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, CHILD_DOUBLE);
        let data = e.mem.alloc(16 * count.max(1));
        let shape = e.mem.alloc(0x80);
        e.mem.set_u32(shape + 0x18, data);
        e.mem.set_u32(shape + 0x1c, count);
        let mut children = Vec::new();
        for i in 0..count {
            let child = e.mem.alloc(0x10);
            e.mem.set_u32(child, vtable);
            e.mem.set_u32(data + 16 * i, child);
            e.mem.set_u32(data + 16 * i + 4, 0x100 + i);
            children.push(child);
        }
        (shape, children)
    }

    #[test]
    fn calc_size_for_spu_fills_the_entries() {
        Diff::new(entry!(0x00cf_50c0, support_90_calc_size_for_spu_fills_the_entries_vector::calc_size_for_spu_fills_the_entries(Ptr, Ptr, u32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(0x100);

                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.mem.set_u32(PROFILE_SLOT, 2);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });

                let (shape, _children) = list_shape(e, 2, 0x18);
                let calls = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&calls);
                e.register_double(CHILD_DOUBLE, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret {
                        eax: 0x40,
                        ..Ret::default()
                    }
                });
                let input = e.mem.alloc(8);
                args![shape, input, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn cast_ray_reports_the_last_child_that_hits() {
        Diff::new(entry!(0x00cf_5140, support_90_calc_size_for_spu_fills_the_entries_vector::cast_ray_reports_the_last_child_that_hits(Ptr, Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(0x100);

                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.mem.set_u32(PROFILE_SLOT, 2);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });

                let (shape, _children) = list_shape(e, 3, 0x20);

                e.mem.set_u32(shape + 0x50, 0b101);
                let order = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&order);
                e.register_double(CHILD_DOUBLE, move |e, a| {
                    log.borrow_mut().push(a[0]);
                    e.mem.set_u8(a[1], 1);
                    Ret::default()
                });
                let input = e.mem.alloc(0x30);
                let output = e.mem.alloc(0x50);
                e.mem.set_u32(output + 0x40, 1);
                let result = e.mem.alloc(4);
                args![shape, result, input, output].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_90_scales_the_named_vectors_of_both_record_arrays_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::runtime_helpers::support_90_scales_the_named_vectors_of_both_record_arrays_vector;
    use engine_typed::havok::HAVOK;
    const MAXIMUM_START: u32 = 0x0104_e148;

    const MINIMUM_START: u32 = 0x0104_da48;

    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }

    #[test]
    fn scales_the_named_vectors_of_both_record_arrays() {
        Diff::new(entry!(0x00ce_54c0, support_90_scales_the_named_vectors_of_both_record_arrays_vector::scales_the_named_vectors_of_both_record_arrays(Ptr, f32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(MINIMUM_START, 0x7f7f_ffee);
                e.mem.set_u32(MAXIMUM_START, 0xff7f_ffee);

                let object = e.mem.alloc(0x40);
                let first = e.mem.alloc(0x40 * 2);
                let second = e.mem.alloc(0x70 * 2);
                e.mem.set_u32(object + 0x18, first);
                e.mem.set_u32(object + 0x1c, 2);
                e.mem.set_u32(object + 0x24, second);
                e.mem.set_u32(object + 0x28, 2);
                for record in 0..2u32 {
                    put(e, first + 0x40 * record, [9.0; 4]);
                    put(e, first + 0x40 * record + 0x10, [1.0, 2.0, 3.0, 4.0]);
                    put(e, second + 0x70 * record + 0x10, [1.0, 2.0, 3.0, 4.0]);
                    put(e, second + 0x70 * record + 0x40, [5.0, 6.0, 7.0, 8.0]);
                    put(e, second + 0x70 * record + 0x20, [9.0; 4]);
                }
                args![object, 2.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bounds_are_folded_lane_by_lane() {
        Diff::new(entry!(0x00ce_5560, support_90_scales_the_named_vectors_of_both_record_arrays_vector::bounds_are_folded_lane_by_lane(Ptr, i32, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(MINIMUM_START, 0x7f7f_ffee);
                e.mem.set_u32(MAXIMUM_START, 0xff7f_ffee);

                let vectors = e.mem.alloc(0x30 * 3);
                put(e, vectors, [1.0, -5.0, 3.0, 0.0]);
                put(e, vectors + 0x30, [2.0, -6.0, 1.0, 0.0]);
                put(e, vectors + 0x60, [0.5, -1.0, 9.0, f32::NAN]);
                let low = e.mem.alloc(0x10);
                let high = e.mem.alloc(0x10);
                args![vectors, 3i32, low, high].to_vec()
            })
            .run()
            .assert_same();
    }
}
