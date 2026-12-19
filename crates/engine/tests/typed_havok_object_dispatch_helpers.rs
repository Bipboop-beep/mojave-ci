//! Differential fixtures for Havok object dispatch helpers.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_98_the_next_good_triangle_skips_degenerate_ones_and_changes_subpart_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_the_next_good_triangle_skips_degenerate_ones_and_changes_subpart_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;

    const IS_DEGENERATE: u32 = 0x00ce_b8d0;

    const LARGEST_FLOAT: u32 = 0x0104_da48;

    const SMALLEST_FLOAT: u32 = 0x0104_e148;

    const ZERO_FLOAT: u32 = 0x0101_1d78;

    fn mesh_with_triangles(
        e: &mut Engine,
        degenerate: fn(u32) -> bool,
    ) -> (u32, Rc<RefCell<Vec<u32>>>) {
        e.put_vtable(
            0x0073_1000,
            &[0, 0, 0, NEXT_KEY_DOUBLE, 0, GET_TRIANGLE_DOUBLE],
        );
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this, 0x0073_1000);
        let keys: Rc<RefCell<Vec<u32>>> = Rc::default();
        let seen = Rc::clone(&keys);
        let shape = e.mem.alloc(0x60);
        e.register_double(GET_TRIANGLE_DOUBLE, move |e, a| {
            seen.borrow_mut().push(a[1]);
            e.mem.set_u32(shape, a[1]);
            Ret {
                eax: shape,
                ..Ret::default()
            }
        });
        e.register_double(IS_DEGENERATE, move |e, a| {
            let key = e.mem.u32(a[1] - 0x20);
            e.mem.set_u8(a[0], u8::from(degenerate(key)));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register_double(NEXT_KEY_DOUBLE, |_, a| Ret {
            eax: 0x7700 + a[1],
            ..Ret::default()
        });
        (this, keys)
    }

    fn two_subparts(e: &mut Engine, this: u32) {
        let subparts = e.mem.alloc(2 * 0x38);
        put_subpart(e, subparts, &[(0x1c, 3)]);
        put_subpart(e, subparts + 0x38, &[(0x1c, 2)]);
        e.mem.set_u32(this + 0x20, 1);
        e.mem.set_u32(this + 0x24, subparts);
        e.mem.set_u32(this + 0x28, 2);
    }

    const GET_TRIANGLE_DOUBLE: u32 = 0x0073_0010;

    const NEXT_KEY_DOUBLE: u32 = 0x0073_0020;

    fn put_subpart(e: &mut Engine, at: u32, fields: &[(u32, u32)]) {
        for &(offset, value) in fields {
            e.mem.set_u32(at + offset, value);
        }
    }

    #[test]
    fn the_next_good_triangle_skips_degenerate_ones_and_changes_subpart() {
        Diff::new(entry!(0x00dc_cc30, support_98_the_next_good_triangle_skips_degenerate_ones_and_changes_subpart_agent::the_next_good_triangle_skips_degenerate_ones_and_changes_subpart(u32, u32) -> u32)).goes_by_address(&[0x00ce_b8d0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let (this, _keys) = mesh_with_triangles(e, if case.word(0)==0 { |key| key==1 || key==2 } else { |key| key==1 });
        two_subparts(e, this);
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}
mod support_98_drop_index_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_drop_index_callback;
    use engine_typed::havok::HAVOK;
    const FAR: [[f32; 3]; 5] = [
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [0.0, 10.0, 0.0],
        [0.0, 0.0, 10.0],
        [20.0, 20.0, 20.0],
    ];

    const EPSILON: u32 = 0x010d_5270;

    const GROWTH: u32 = 0x010d_5288;

    const RATIO: u32 = 0x010d_5268;

    const SQUARE_LIMIT: u32 = 0x010d_5280;

    const START_MINIMUM: u32 = 0x0104_da48;

    const START_RATIO: u32 = 0x010d_5278;

    fn make_points(e: &mut Engine, positions: [[f32; 3]; 5], depths: [f32; 5]) -> u32 {
        let points = e.mem.alloc(0x120);
        for (k, (position, depth)) in positions.iter().zip(depths).enumerate() {
            let at = points + 0x30 * k as u32;
            store_vec(e, at, [position[0], position[1], position[2], 0.0]);
            e.mem.set_f32(at + 0x1c, depth);
        }
        points
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn drop_index() {
        Diff::new(entry!(0x00da_ee00, support_98_drop_index_callback::drop_index(u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let positions: [[f32; 3]; 5] = FAR;
                let mut depths: [f32; 5] = [0.0; 5];
                depths[1] = case.word(0) as f32;
                e.map(0x0100_0000, 0x0030_0000);

                e.mem.set_u32(START_MINIMUM, 0x7f7f_ffee);
                e.mem.set_u64(GROWTH, 0x3ff0_cccc_c000_0000);
                e.mem.set_u64(SQUARE_LIMIT, 526.0f64.to_bits());
                e.mem.set_u32(START_RATIO, 0x3cf9_8ae9);
                e.mem.set_u64(EPSILON, 0x3e11_2e0b_e000_0000);
                e.mem.set_u64(RATIO, 0x3f9f_315d_2000_0000);

                let points = make_points(e, positions, depths);
                args![points].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_read_boolean_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_read_boolean_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FALSE_TEXT: u32 = 0x0102_fd24;

    const READ_CHARACTER: u32 = 0x00cb_1550;

    const STRING_COMPARE: u32 = 0x00cb_0fd0;

    const TRUE_TEXT: u32 = 0x0102_fd2c;

    const MARK_DOUBLE: u32 = 0x0072_001c;

    const READ_DOUBLE: u32 = 0x0072_0010;

    const REWIND_DOUBLE: u32 = 0x0072_0020;

    const SKIP_DOUBLE: u32 = 0x0072_0014;

    type Shared = Rc<RefCell<Stream>>;

    struct Stream {
        data: Vec<u8>,
        position: usize,
        mark: usize,
        log: Vec<String>,
    }

    fn istream(e: &mut Engine, reader: u32) -> u32 {
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, reader);
        this
    }

    fn set_up_booleans(e: &mut Engine) {
        e.map(0x0102_f000, 0x1000);
        e.mem.set_cstr(TRUE_TEXT, b"true");
        e.mem.set_cstr(FALSE_TEXT, b"false");
        e.register(STRING_COMPARE, |e, a| {
            for i in 0..a[2] {
                let (x, y) = (e.mem.u8(a[0] + i), e.mem.u8(a[1] + i));
                if x != y {
                    return Ret {
                        eax: i32::from(x).wrapping_sub(i32::from(y)) as u32,
                        ..Ret::default()
                    };
                }
                if x == 0 {
                    break;
                }
            }
            Ret::default()
        });
    }

    #[test]
    fn read_boolean() {
        Diff::new(
            entry!(0x00dc_c4a0, support_98_read_boolean_callback::read_boolean(u32, u32) -> u32),
        )
        .goes_by_address(&[0x00dc_c1b0, 0x00cb_0fd0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let text: &[u8] = b"true";

            let text: &[u8] = text;

            let stream: Shared = Rc::new(RefCell::new(Stream {
                data: text.to_vec(),
                position: 0,
                mark: 0,
                log: Vec::new(),
            }));
            e.put_vtable(
                0x0072_1000,
                &[
                    0,
                    0,
                    0,
                    0,
                    READ_DOUBLE,
                    SKIP_DOUBLE,
                    0,
                    MARK_DOUBLE,
                    REWIND_DOUBLE,
                ],
            );
            let reader = e.mem.alloc(8);
            e.mem.set_u32(reader, 0x0072_1000);
            let s = Rc::clone(&stream);
            e.register_double(READ_DOUBLE, move |e, a| {
                let mut s = s.borrow_mut();
                let wanted = a[2] as usize;
                let available = s.data.len() - s.position;
                let n = wanted.min(available);
                for i in 0..n {
                    let byte = s.data[s.position + i];
                    e.mem.set_u8(a[1] + i as u32, byte);
                }
                s.position += n;
                s.log.push(format!("read {wanted} -> {n}"));
                Ret {
                    eax: n as u32,
                    ..Ret::default()
                }
            });
            let s = Rc::clone(&stream);
            e.register_double(SKIP_DOUBLE, move |_, a| {
                let mut s = s.borrow_mut();
                s.position += a[1] as usize;
                s.log.push(format!("skip {}", a[1]));
                Ret::default()
            });
            let s = Rc::clone(&stream);
            e.register_double(MARK_DOUBLE, move |_, a| {
                let mut s = s.borrow_mut();
                s.mark = s.position;
                s.log.push(format!("mark {}", a[1]));
                Ret::default()
            });
            let s = Rc::clone(&stream);
            e.register_double(REWIND_DOUBLE, move |_, _| {
                let mut s = s.borrow_mut();
                s.position = s.mark;
                s.log.push("rewind".to_string());
                Ret::default()
            });
            let s = Rc::clone(&stream);
            e.register_double(READ_CHARACTER, move |_, _| {
                let mut s = s.borrow_mut();
                let value = match s.data.get(s.position) {
                    Some(&byte) => i32::from(byte as i8) as u32,
                    None => 0xffff_ffff,
                };
                s.position += 1;
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            });
            let (reader, _stream) = (reader, stream);
            set_up_booleans(e);
            let this = istream(e, reader);
            let out = e.mem.alloc(8);
            e.mem.set_u8(out, 7 + case.word(0) as u8);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn read_until() {
        Diff::new(entry!(0x00dc_c600, support_98_read_boolean_callback::read_until(u32, u32, i32, u32) -> i32)).goes_by_address(&[0x00dc_c1b0,0x00cb_1550]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let text: &[u8] = b"abc;
let capacity: i32 = def";
let delimiter: u32 = 8;

        let text: &[u8] = text;

        let stream: Shared = Rc::new(RefCell::new(Stream {
            data: text.to_vec(),
            position: 0,
            mark: 0,
            log: Vec::new(),
        }));
        e.put_vtable(
            0x0072_1000,
            &[
                0,
                0,
                0,
                0,
                READ_DOUBLE,
                SKIP_DOUBLE,
                0,
                MARK_DOUBLE,
                REWIND_DOUBLE,
            ],
        );
        let reader = e.mem.alloc(8);
        e.mem.set_u32(reader, 0x0072_1000);
        let s = Rc::clone(&stream);
        e.register_double(READ_DOUBLE, move |e, a| {
            let mut s = s.borrow_mut();
            let wanted = a[2] as usize;
            let available = s.data.len() - s.position;
            let n = wanted.min(available);
            for i in 0..n {
                let byte = s.data[s.position + i];
                e.mem.set_u8(a[1] + i as u32, byte);
            }
            s.position += n;
            s.log.push(format!("read {wanted} -> {n}"));
            Ret {
                eax: n as u32,
                ..Ret::default()
            }
        });
        let s = Rc::clone(&stream);
        e.register_double(SKIP_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.position += a[1] as usize;
            s.log.push(format!("skip {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(MARK_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.mark = s.position;
            s.log.push(format!("mark {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(REWIND_DOUBLE, move |_, _| {
            let mut s = s.borrow_mut();
            s.position = s.mark;
            s.log.push("rewind".to_string());
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(READ_CHARACTER, move |_, _| {
            let mut s = s.borrow_mut();
            let value = match s.data.get(s.position) {
                Some(&byte) => i32::from(byte as i8) as u32,
                None => 0xffff_ffff,
            };
            s.position += 1;
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        let ( reader, _stream) = (reader, stream);
        let this = istream(e, reader);
        let buffer = e.mem.alloc(16);
        for i in 0..16 {
            e.mem.set_u8(buffer + i, 0x55);
        }
args![this, buffer, 16u32-case.word(0), delimiter].to_vec()
}).run().assert_same();
    }
}
mod support_98_run_group_36_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_run_group_36_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;

    const LENGTH_LIMIT: u32 = 0x010d_33d0;

    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn run() {
        Diff::new(entry!(
            0x00dc_fec0,
            support_98_run_group_36_callback::run(u32, u32, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let a: Vec4 = [0.0, 0.0, 0.5, 0.0];
            let b: Vec4 = [0.0, 0.0, 0.5, 0.0];
            let c: Vec4 = [2.0 + case.word(0) as f32, 3.0, 4.0, 0.0];
            let d: Vec4 = [1.0, 0.0, 0.0, 0.0];
            e.map(LENGTH_LIMIT, 8);
            e.mem.set_f64(LENGTH_LIMIT, 1e-16);
            let log: Rc<RefCell<Vec<f32>>> = Rc::default();
            let seen = Rc::clone(&log);
            e.register_double(ATAN2_APPROXIMATION, move |_, w| {
                seen.borrow_mut()
                    .extend(w.iter().map(|word| f32::from_bits(*word)));
                Ret {
                    st0: 0.75,
                    ..Ret::default()
                }
            });
            let (a, b, c, d) = (vector(e, a), vector(e, b), vector(e, c), vector(e, d));
            let axis = e.mem.alloc(16);
            let angle = e.mem.alloc(4);
            args![a, b, c, d, axis, angle].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_98_a_segment_entry_that_passes_writes_its_output_record_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_a_segment_entry_that_passes_writes_its_output_record_dispatch;
    type Vec4 = [f32; 4];

    const MANIFOLD_REMOVE_POINT: u32 = 0x00da_e220;

    const SIGN_BITS: u32 = 0x010c_44d0;

    const ONES: u32 = 0x010e_c7f0;

    const SEGMENT: [Vec4; 2] = [[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]];

    fn make_object_and_cell(e: &mut Engine, records: u32) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, OBJECT_SLOT_14);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.register(OBJECT_SLOT_14, |_, _| Ret::default());
        let out = e.mem.alloc(0x30 * records);
        let cell = e.mem.alloc(8);
        e.mem.set_u32(cell, out);
        e.mem.set_u32(cell + 4, 0xe7a);
        (object, cell, out)
    }

    fn make_points(e: &mut Engine, vertices: &[Vec4], extra: Vec4, floats: [f32; 4]) -> u32 {
        let points = e.mem.alloc(0x130);
        for (offset, vertex) in OFFSETS.iter().zip(vertices) {
            store_vec(e, points + offset, *vertex);
        }
        store_vec(e, points + 0x100, extra);
        for (i, value) in floats.iter().enumerate() {
            e.mem.set_f32(points + 0x110 + 4 * i as u32, *value);
        }
        points
    }

    fn make_record(e: &mut Engine, counts: [u8; 2], entries: &[Entry], words: &[u16]) -> u32 {
        let record = e.mem.alloc(0x100);
        e.mem.set_u8(record, counts[0]);
        e.mem.set_u8(record + 1, counts[1]);
        e.mem.set_u8(record + 2, entries.len() as u8);
        for (i, (a, b, id, vertices)) in entries.iter().enumerate() {
            let at = record + 4 + 8 * i as u32;
            e.mem.set_u8(at, *a);
            e.mem.set_u8(at + 1, *b);
            e.mem.set_u16(at + 2, *id);
            for (k, vertex) in vertices.iter().enumerate() {
                e.mem.set_u8(at + 4 + k as u32, OFFSETS[*vertex] as u8);
            }
        }
        let table = record + 4 + 8 * entries.len() as u32;
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u16(table + 2 * i as u32, *word);
        }
        record
    }

    type Entry = (u8, u8, u16, [usize; 4]);

    const OBJECT_SLOT_14: u32 = 0x0900_0014;

    const OFFSETS: [u32; 6] = [0x10, 0x20, 0x30, 0x40, 0x50, 0x60];

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn a_segment_entry_that_passes_writes_its_output_record() {
        Diff::new(entry!(0x00da_e3a0, support_98_a_segment_entry_that_passes_writes_its_output_record_dispatch::a_segment_entry_that_passes_writes_its_output_record(u32, u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.mem.set_u32(0x0101_1d78, 0);
                e.mem.set_u32(0x0101_7718, 3.0f32.to_bits());
                e.mem.set_u32(0x0101_6248, 0.5f32.to_bits());
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_BITS + 4 * lane, 0x8000_0000);
                    e.mem.set_u32(ONES + 4 * lane, 1.0f32.to_bits());
                }
                e.register(MANIFOLD_REMOVE_POINT, |_, _| Ret::default());

                let points = make_points(e, &SEGMENT, [0.5, 0.0, 0.0, 0.0], [0.25, 2.0, 1.0, 5.0 + case.word(0) as f32 * 0.25]);
                let record =
                    make_record(e, [1, 1], &[(1, 1, 0x11, [0, 1, 0, 0])], &[0xaaa1, 0xaaa2]);
                let (object, cell, _out) = make_object_and_cell(e, 2);
                args![record, points, 0u32, cell, object].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_the_constructors_and_the_destructor_keep_the_reader_referenced_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_the_constructors_and_the_destructor_keep_the_reader_referenced_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const READ_CHARACTER: u32 = 0x00cb_1550;

    const MARK_DOUBLE: u32 = 0x0072_001c;

    const READ_DOUBLE: u32 = 0x0072_0010;

    const REWIND_DOUBLE: u32 = 0x0072_0020;

    const SKIP_DOUBLE: u32 = 0x0072_0014;

    type Shared = Rc<RefCell<Stream>>;

    struct Stream {
        data: Vec<u8>,
        position: usize,
        mark: usize,
        log: Vec<String>,
    }

    #[test]
    fn leading_white_space_is_skipped_up_to_the_first_other_byte() {
        Diff::new(entry!(0x00dc_c1b0, support_98_the_constructors_and_the_destructor_keep_the_reader_referenced_dispatch::leading_white_space_is_skipped_up_to_the_first_other_byte(u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let text: &[u8] = b"  \t\r\n abc";

                let stream: Shared = Rc::new(RefCell::new(Stream {
                    data: text.to_vec(),
                    position: 0,
                    mark: 0,
                    log: Vec::new(),
                }));
                e.put_vtable(
                    0x0072_1000,
                    &[
                        0,
                        0,
                        0,
                        0,
                        READ_DOUBLE,
                        SKIP_DOUBLE,
                        0,
                        MARK_DOUBLE,
                        REWIND_DOUBLE,
                    ],
                );
                let reader = e.mem.alloc(8);
                e.mem.set_u32(reader, 0x0072_1000);
                let s = Rc::clone(&stream);
                e.register_double(READ_DOUBLE, move |e, a| {
                    let mut s = s.borrow_mut();
                    let wanted = a[2] as usize;
                    let available = s.data.len() - s.position;
                    let n = wanted.min(available);
                    for i in 0..n {
                        let byte = s.data[s.position + i];
                        e.mem.set_u8(a[1] + i as u32, byte);
                    }
                    s.position += n;
                    s.log.push(format!("read {wanted} -> {n}"));
                    Ret {
                        eax: n as u32,
                        ..Ret::default()
                    }
                });
                let s = Rc::clone(&stream);
                e.register_double(SKIP_DOUBLE, move |_, a| {
                    let mut s = s.borrow_mut();
                    s.position += a[1] as usize;
                    s.log.push(format!("skip {}", a[1]));
                    Ret::default()
                });
                let s = Rc::clone(&stream);
                e.register_double(MARK_DOUBLE, move |_, a| {
                    let mut s = s.borrow_mut();
                    s.mark = s.position;
                    s.log.push(format!("mark {}", a[1]));
                    Ret::default()
                });
                let s = Rc::clone(&stream);
                e.register_double(REWIND_DOUBLE, move |_, _| {
                    let mut s = s.borrow_mut();
                    s.position = s.mark;
                    s.log.push("rewind".to_string());
                    Ret::default()
                });
                let s = Rc::clone(&stream);
                e.register_double(READ_CHARACTER, move |_, _| {
                    let mut s = s.borrow_mut();
                    let value = match s.data.get(s.position) {
                        Some(&byte) => i32::from(byte as i8) as u32,
                        None => 0xffff_ffff,
                    };
                    s.position += 1;
                    Ret {
                        eax: value,
                        ..Ret::default()
                    }
                });

                args![reader].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_the_destructor_chain_ends_with_the_mesh_vtables_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_the_destructor_chain_ends_with_the_mesh_vtables_dispatch;
    use engine_typed::havok::HAVOK;
    fn mesh_with_counts(e: &mut Engine, counts: &[u32]) -> (u32, u32) {
        let this = e.mem.alloc(0x60);
        let subparts = e.mem.alloc(0x38 * counts.len().max(1) as u32);
        for (i, &count) in counts.iter().enumerate() {
            e.mem.set_u32(subparts + 0x38 * i as u32 + 0x1c, count);
        }
        e.mem.set_u32(this + 0x34, subparts);
        e.mem.set_u32(this + 0x38, counts.len() as u32);
        (this, subparts)
    }

    #[test]
    fn the_destructor_chain_ends_with_the_mesh_vtables() {
        Diff::new(entry!(0x00dc_d380, support_98_the_destructor_chain_ends_with_the_mesh_vtables_dispatch::the_destructor_chain_ends_with_the_mesh_vtables(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, subparts) = mesh_with_counts(e, &[1, 1]);
                e.mem.set_u8(subparts + 0x11, 0);
                e.mem.set_u8(subparts + 0x38 + 0x11, 5);
                e.mem.set_u32(this + 0xc, 0x99+case.word(0));
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_a_second_list_query_meets_the_first_lists_groups_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_a_second_list_query_meets_the_first_lists_groups_geometry;
    use engine_typed::havok::HAVOK;
    fn list(e: &mut Engine, boxes: [([u32; 3], u32, [u32; 3]); 4]) -> u32 {
        let at = e.mem.alloc(0x100);
        for (i, (min, tag, max)) in boxes.into_iter().enumerate() {
            record(e, at + 0x20 * i as u32, min, tag, max);
        }
        e.mem.set_u32(at + 0x80, 0xffff_ffff);
        at
    }

    fn record(e: &mut Engine, at: u32, min: [u32; 3], tag: u32, max: [u32; 3]) {
        e.mem.set_u32(at, min[0]);
        e.mem.set_u32(at + 4, min[1]);
        e.mem.set_u32(at + 8, min[2]);
        e.mem.set_u32(at + 0xc, tag);
        e.mem.set_u32(at + 0x10, max[0]);
        e.mem.set_u32(at + 0x14, max[1]);
        e.mem.set_u32(at + 0x18, max[2]);
    }

    #[test]
    fn a_second_list_query_meets_the_first_lists_groups() {
        Diff::new(entry!(0x00db_00f0, support_98_a_second_list_query_meets_the_first_lists_groups_geometry::a_second_list_query_meets_the_first_lists_groups(u32, i32, u32, i32, u32, i32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let first = list(
            e,
            [
                ([10+case.word(0), 0, 0], 1, [100, 50, 50]),
                ([20, 100, 0], 2, [100, 150, 50]),
                ([30, 10, 10], 3, [100, 20, 20]),
                ([200, 0, 0], 4, [300, 50, 50]),
            ],
        );
        let second = list(
            e,
            [
                ([5, 5, 5], 100, [60, 15, 15]),
                ([0, 0, 0], 0, [0, 0, 0]),
                ([0, 0, 0], 0, [0, 0, 0]),
                ([0, 0, 0], 0, [0, 0, 0]),
            ],
        );
let (first,second,max_pairs,) = (first, second, 8,);

        let out = e.mem.alloc(0x40);
        let overflow = e.mem.alloc(4);
        e.mem.set_u32(overflow, 99);
args![first, 1i32, second, 1i32, out, max_pairs, overflow].to_vec()
}).run().assert_same();
    }
}
mod support_98_the_first_entry_is_written_with_its_vertices_in_the_tables_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_the_first_entry_is_written_with_its_vertices_in_the_tables_geometry;
    use engine_typed::havok::HAVOK;
    const EPSILON: u32 = 0x010d_5270;

    const GROWTH: u32 = 0x010d_5288;

    const RATIO: u32 = 0x010d_5268;

    const SQUARE_LIMIT: u32 = 0x010d_5280;

    const START_MINIMUM: u32 = 0x0104_da48;

    const START_RATIO: u32 = 0x010d_5278;

    fn make_info(e: &mut Engine, counts: [u8; 2], words: &[u16]) -> u32 {
        let info = e.mem.alloc(0x20);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u16(info + 2 * i as u32, *word);
        }
        e.mem.set_u8(info + 8, counts[0]);
        e.mem.set_u8(info + 9, counts[1]);
        info
    }

    fn make_object(e: &mut Engine, answer: u32) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, OBJECT_SLOT_C);
        e.mem.set_u32(vtable + 0x14, OBJECT_SLOT_14);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.register_double(OBJECT_SLOT_C, move |_, _| Ret {
            eax: answer,
            ..Ret::default()
        });
        e.register_double(OBJECT_SLOT_14, |_, _| Ret::default());
        object
    }

    fn make_record(e: &mut Engine, counts: [u8; 2], entries: &[[u8; 8]], words: &[u16]) -> u32 {
        let record = e.mem.alloc(0x80);
        e.mem.set_u8(record, counts[0]);
        e.mem.set_u8(record + 1, counts[1]);
        e.mem.set_u8(record + 2, entries.len() as u8);
        for (i, entry) in entries.iter().enumerate() {
            for (k, byte) in entry.iter().enumerate() {
                e.mem.set_u8(record + 4 + 8 * i as u32 + k as u32, *byte);
            }
        }
        let table = record + 4 + 8 * entries.len() as u32;
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u16(table + 2 * i as u32, *word);
        }
        record
    }

    const OBJECT_SLOT_14: u32 = 0x0900_0002;

    const OBJECT_SLOT_C: u32 = 0x0900_0001;

    #[test]
    fn the_first_entry_is_written_with_its_vertices_in_the_tables() {
        Diff::new(entry!(0x00da_f1e0, support_98_the_first_entry_is_written_with_its_vertices_in_the_tables_geometry::the_first_entry_is_written_with_its_vertices_in_the_tables(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_u32(START_MINIMUM, 0x7f7f_ffee);
        e.mem.set_u64(GROWTH, 0x3ff0_cccc_c000_0000);
        e.mem.set_u64(SQUARE_LIMIT, 526.0f64.to_bits());
        e.mem.set_u32(START_RATIO, 0x3cf9_8ae9);
        e.mem.set_u64(EPSILON, 0x3e11_2e0b_e000_0000);
        e.mem.set_u64(RATIO, 0x3f9f_315d_2000_0000);

        let object = make_object(e, 0x1234);
        let record = make_record(e, [0, 0], &[], &[]);
        let info = make_info(e, [2, 1], &[0x100, 0x200, 0x300]);
let (points,flag)=(0u32,0u32);

        let a4 = e.mem.alloc(8);
        e.mem.set_u32(a4 + 4, 0xa4a4+case.word(0));
        let out = e.mem.alloc(0x30);
args![record, 1u32, 2u32, 3u32, a4, info, out, points, object, flag].to_vec()
}).run().assert_same();
    }
}
mod support_98_runs_the_callee_unless_the_object_is_null_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_runs_the_callee_unless_the_object_is_null_group;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;

    const LARGEST_FLOAT: u32 = 0x0104_da48;

    const SMALLEST_FLOAT: u32 = 0x0104_e148;

    const ZERO_FLOAT: u32 = 0x0101_1d78;

    const IS_DEGENERATE: u32 = 0x00ce_b8d0;

    fn mesh_with_triangles(
        e: &mut Engine,
        degenerate: fn(u32) -> bool,
    ) -> (u32, Rc<RefCell<Vec<u32>>>) {
        e.put_vtable(
            0x0073_1000,
            &[0, 0, 0, NEXT_KEY_DOUBLE, 0, GET_TRIANGLE_DOUBLE],
        );
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this, 0x0073_1000);
        let keys: Rc<RefCell<Vec<u32>>> = Rc::default();
        let seen = Rc::clone(&keys);
        let shape = e.mem.alloc(0x60);
        e.register_double(GET_TRIANGLE_DOUBLE, move |e, a| {
            seen.borrow_mut().push(a[1]);
            e.mem.set_u32(shape, a[1]);
            Ret {
                eax: shape,
                ..Ret::default()
            }
        });
        e.register_double(IS_DEGENERATE, move |e, a| {
            let key = e.mem.u32(a[1] - 0x20);
            e.mem.set_u8(a[0], u8::from(degenerate(key)));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register_double(NEXT_KEY_DOUBLE, |_, a| Ret {
            eax: 0x7700 + a[1],
            ..Ret::default()
        });
        (this, keys)
    }

    const GET_TRIANGLE_DOUBLE: u32 = 0x0073_0010;

    const NEXT_KEY_DOUBLE: u32 = 0x0073_0020;

    fn put_subpart(e: &mut Engine, at: u32, fields: &[(u32, u32)]) {
        for &(offset, value) in fields {
            e.mem.set_u32(at + offset, value);
        }
    }

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    fn shifting_transform(e: &mut Engine) {
        e.register(SET_TRANSFORMED_POS, |e, a| {
            let v = load_vec4(e, a[2]);
            store_vec4(e, a[0], [v[0] + 1.0, v[1] + 1.0, v[2] + 1.0, v[3]]);
            Ret::default()
        });
    }

    fn vec3(e: &mut Engine, lanes: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, v) in lanes.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, v);
        }
        at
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

    fn triangle_mesh(e: &mut Engine, wide: bool) -> (u32, u32) {
        let this = e.mem.alloc(0x60);
        let subparts = e.mem.alloc(0x38);
        let vertices = e.mem.alloc(0x40);
        let triangles = e.mem.alloc(0x40);
        for (i, v) in [1.0f32, 1.0, 1.0, 2.0, 2.0, 2.0, 4.0, 4.0, 4.0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_f32(vertices + 4 * i as u32, v);
        }

        let indices = [0u32, 1, 2, 2, 0, 1];
        for (i, v) in indices.into_iter().enumerate() {
            if wide {
                e.mem.set_u32(triangles + 4 * i as u32, v);
            } else {
                e.mem.set_u16(triangles + 2 * i as u32, v as u16);
            }
        }
        put_subpart(
            e,
            subparts,
            &[
                (0, vertices),
                (4, 12),
                (0xc, triangles),
                (0x14, if wide { 12 } else { 6 }),
                (0x18, 0),
                (0x1c, 2),
                (0x34, 1),
            ],
        );
        e.mem.set_u8(subparts + 0x10, u8::from(!wide));
        e.mem.set_u32(this + 0x20, 1);
        e.mem.set_u32(this + 0x24, subparts);
        for (i, v) in [2.0f32, 3.0, 4.0].into_iter().enumerate() {
            e.mem.set_f32(this + 0x10 + 4 * i as u32, v);
        }
        e.mem.set_f32(this + 0x40, 0.5);
        e.mem.set_u8(this + 0x3c, 9);
        (this, subparts)
    }

    #[test]
    fn a_welding_value_is_stored_at_the_triangles_slot() {
        Diff::new(entry!(0x00dc_cb70, support_98_runs_the_callee_unless_the_object_is_null_group::a_welding_value_is_stored_at_the_triangles_slot(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let this = e.mem.alloc(0x50);
        let subparts = e.mem.alloc(2 * 0x38);
        let welding = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x30, 2);
        e.mem.set_u32(this + 0x34, subparts);
        e.mem.set_u32(this + 0x40, welding);
        e.mem.set_u32(subparts + 0x38 + 0x34, 5);
        let key = (1u32 << 30) | 3;
args![this, key, 0xabcd_1234u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_first_triangle_is_checked_only_when_there_are_subparts() {
        Diff::new(entry!(0x00dc_cbc0, support_98_runs_the_callee_unless_the_object_is_null_group::the_first_triangle_is_checked_only_when_there_are_subparts(u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let (this, _) = mesh_with_triangles(e, if case.word(0)==0 { |_| false } else { |key| key==1 });
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_table_word_is_answered_through_the_interface() {
        Diff::new(entry!(0x00dc_cd00, support_98_runs_the_callee_unless_the_object_is_null_group::a_table_word_is_answered_through_the_interface(u32, u32) -> u32)).goes_by_address(&[0x00dc_d410]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let object = e.mem.alloc(0x50);
        let subparts = e.mem.alloc(2 * 0x38);
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0x30, 1);
        e.mem.set_u32(object + 0x34, subparts);
        put_subpart(e, subparts + 0x38, &[(0x28, table), (0x2c, 8)]);
        e.mem.set_u32(table + 8 * 2, 0xfeed);
        e.register_double(0x00dc_d410, |_, a| Ret {
            eax: if a[1] == 0x8000_0000 { 2 } else { 0xffff_ffff },
            ..Ret::default()
        });
args![object + 0x10, 0x8000_0000u32+2*case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_vertex_is_scaled_transformed_and_merged_into_the_bounds() {
        Diff::new(entry!(0x00dc_cd50, support_98_runs_the_callee_unless_the_object_is_null_group::a_vertex_is_scaled_transformed_and_merged_into_the_bounds(u32, u32, u32, u32))).goes_by_address(&[0x00c7_f640]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        shifting_transform(e);
        let vertex = vec3(e, [1.0, 2.0, 3.0]);
        let scale = vec3(e, [2.0, 2.0, 2.0]);
        let bounds = e.mem.alloc(0x20);
        store_vec4(e, bounds, [5.0, 5.0, 5.0, 5.0 + case.word(0) as f32 * 0.25]);
        store_vec4(e, bounds + 0x10, [0.0, 0.0, 0.0, 0.0]);
args![vertex, scale, bounds, 0x1111u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_bounding_box_covers_every_triangle_and_the_margin() {
        Diff::new(entry!(0x00dc_cdd0, support_98_runs_the_callee_unless_the_object_is_null_group::the_bounding_box_covers_every_triangle_and_the_margin(u32, u32, f32, u32))).goes_by_address(&[0x00dc_cd50]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        shifting_transform(e);
        let this = e.mem.alloc(0x60);
        let subparts = e.mem.alloc(0x38);
        let vertices = e.mem.alloc(0x30);
        let triangles = e.mem.alloc(0x10);

        for (i, v) in [0.0f32, 0.0, 0.0, 1.0, 2.0, 3.0, -1.0, 0.0, 5.0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_f32(vertices + 4 * i as u32, v);
        }
        for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
            e.mem.set_u16(triangles + 2 * i as u32, v);
        }
        put_subpart(
            e,
            subparts,
            &[
                (0, vertices),
                (4, 12),
                (0xc, triangles),
                (0x14, 6),
                (0x1c, 1),
            ],
        );
        e.mem.set_u8(subparts + 0x10, 1);
        e.mem.set_u32(this + 0x34, subparts);
        e.mem.set_u32(this + 0x38, 1);
        for i in 0..3 {
            e.mem.set_f32(this + 0x20 + 4 * i, 1.0);
        }
        e.mem.set_f32(this + 0x50, 0.5);
        let out = e.mem.alloc(0x20);
args![this, 0x2222u32, 0.25f32 + case.word(0) as f32 * 0.25, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_child_shape_answers_the_buffer() {
        Diff::new(entry!(0x00dc_cf60, support_98_runs_the_callee_unless_the_object_is_null_group::the_child_shape_answers_the_buffer(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let (this, _) = triangle_mesh(e, true);
        let result = e.mem.alloc(0x60);

args![this, 1u32-case.word(0), result].to_vec()
}).run().assert_same();
    }
}
mod support_98_every_object_with_a_word_is_told_its_value_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_every_object_with_a_word_is_told_its_value_object;
    use engine_typed::havok::HAVOK;
    fn objects(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * (words.len() as u32 + 1));
        for (i, word) in words.iter().enumerate() {
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object + 0xc, *word);
            e.mem.set_u32(array + 4 * i as u32, object);
        }
        array
    }

    fn target(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SLOT);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, vtable);
        e.register(SLOT, |_, _| Ret::default());
        this
    }

    fn values(e: &mut Engine, items: &[u32]) -> u32 {
        let at = e.mem.alloc(4 * (items.len() as u32 + 1));
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *item);
        }
        at
    }

    const SLOT: u32 = 0x0900_000c;

    #[test]
    fn every_object_with_a_word_is_told_its_value() {
        Diff::new(entry!(0x00db_78a0, support_98_every_object_with_a_word_is_told_its_value_object::every_object_with_a_word_is_told_its_value(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = target(e);
                let array = objects(e, &[0xa1, 0, 0xa3]);
                let list = values(e, &[1, 2, 3+case.word(0)]);
                args![this, array, list].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged_sdk;
    use engine_typed::havok::HAVOK;
    const RECORD_TINY: u32 = 0x010c_9300;

    #[test]
    fn a_record_of_two_vectors_is_appended_and_its_first_word_tagged() {
        Diff::new(entry!(0x00dc_ed90, support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged_sdk::a_record_of_two_vectors_is_appended_and_its_first_word_tagged(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(RECORD_TINY, 16);
        e.mem.set_f64(RECORD_TINY, f64::from(f32::EPSILON));
        let first = e.mem.alloc(16);
        let second = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_f32(first + 4 * i, 1.0 + i as f32);
            e.mem.set_u32(second + 4 * i, 0x200 + i+case.word(0));
        }
        let area = e.mem.alloc(0x40);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, area);
args![first, second, cursor].to_vec()
}).run().assert_same();
    }
}
mod support_98_box_corners_become_sortable_integers_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_box_corners_become_sortable_integers_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SORT_PAIRS: u32 = 0x00da_0010;

    fn sorting_environment(e: &mut Engine) -> Calls {
        let calls: Calls = Rc::default();
        let allocator = e.mem.alloc(8);
        let alloc_double = 0x0071_0010;
        let free_double = 0x0071_0020;
        e.put_vtable(0x0070_0000, &[0, 0, 0, alloc_double, free_double]);
        e.mem.set_u32(allocator, 0x0070_0000);
        let router = e.mem.alloc(0x14);
        e.mem.set_u32(router + 0xc, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(alloc_double, move |e, a| {
            let size = e.mem.u32(a[1]);
            log.borrow_mut().push(("allocate", vec![size]));
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let log = Rc::clone(&calls);
        e.register_double(free_double, move |_, a| {
            log.borrow_mut().push(("free", vec![a[2]]));
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(SORT_PAIRS, move |e, a| {
            log.borrow_mut().push(("sort", vec![a[1]]));
            let mut pairs: Vec<(u32, u32)> = (0..a[1])
                .map(|i| (e.mem.u32(a[0] + 8 * i), e.mem.u32(a[0] + 8 * i + 4)))
                .collect();
            pairs.sort_by_key(|p| p.0);
            for (i, p) in pairs.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 8 * i as u32, p.0);
                e.mem.set_u32(a[0] + 8 * i as u32 + 4, p.1);
            }
            Ret::default()
        });
        calls
    }

    type Calls = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    #[test]
    fn records_are_sorted_by_their_first_word_through_temporary_blocks() {
        Diff::new(entry!(0x00db_06c0, support_98_box_corners_become_sortable_integers_sdk::records_are_sorted_by_their_first_word_through_temporary_blocks(u32, u32))).goes_by_address(&[0x00c8_5750,0x00da_0010]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let _calls = sorting_environment(e);
        let blocks = e.mem.alloc(0x80);

        for (i, key) in [30u32, 10, 20, 0xffff_ffff].into_iter().enumerate() {
            let at = blocks + 0x20 * i as u32;
            e.mem.set_u32(at, key);
            e.mem.set_u32(at + 0x1c, 0xa0 + i as u32);
        }
args![blocks, 3u32-case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_98_mode_six_frees_the_welding_array_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_mode_six_frees_the_welding_array_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn environment(e: &mut Engine, grow: bool) -> Log {
        let log: Log = Rc::default();
        let allocator = e.mem.alloc(8);
        e.put_vtable(0x0074_1000, &[0, 0, 0, 0, FREE_DOUBLE]);
        e.mem.set_u32(allocator, 0x0074_1000);
        let router = e.mem.alloc(0x14);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_DOUBLE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            seen.borrow_mut()
                .push(("reserve", vec![ALLOCATOR, a[1], a[2], a[3]]));
            if grow {
                e.mem.set_u32(a[1] + 8, a[2]);
            }
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut()
                .push(("more", vec![ALLOCATOR, a[1], a[2]]));
            let size = e.mem.u32(a[1] + 4);
            e.mem.set_u32(a[1] + 8, size + 4);
            Ret::default()
        });
        log
    }

    fn mesh_with_counts(e: &mut Engine, counts: &[u32]) -> (u32, u32) {
        let this = e.mem.alloc(0x60);
        let subparts = e.mem.alloc(0x38 * counts.len().max(1) as u32);
        for (i, &count) in counts.iter().enumerate() {
            e.mem.set_u32(subparts + 0x38 * i as u32 + 0x1c, count);
        }
        e.mem.set_u32(this + 0x34, subparts);
        e.mem.set_u32(this + 0x38, counts.len() as u32);
        (this, subparts)
    }

    const ALLOCATOR: u32 = 0xa110;

    const FREE_DOUBLE: u32 = 0x0074_0010;

    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    #[test]
    fn mode_six_frees_the_welding_array() {
        Diff::new(entry!(
            0x00dc_d1b0,
            support_98_mode_six_frees_the_welding_array_sdk::mode_six_frees_the_welding_array(
                u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let _log = environment(e, false);
            let (this, _) = mesh_with_counts(e, &[]);
            e.mem.set_u32(this + 0x40, 0x1234);
            e.mem.set_u32(this + 0x44, 9);
            e.mem.set_u32(this + 0x48, 0x4000_0005);
            args![this, 6u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_subpart_is_appended_with_room_made_when_full() {
        Diff::new(entry!(0x00dc_d270, support_98_mode_six_frees_the_welding_array_sdk::a_subpart_is_appended_with_room_made_when_full(u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let _log = environment(e, false);
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(0x38 * 8);
        e.mem.set_u32(this + 0x34, data);
        e.mem.set_u32(this + 0x3c, 2);
        let source = e.mem.alloc(0x40);
        for word in 0..0xe {
            e.mem.set_u32(source + 4 * word, 0x100 + word+case.word(0));
        }
        e.mem.set_u32(source + 0x20, 0);
args![this, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_material_is_read_as_a_byte_or_a_halfword() {
        Diff::new(entry!(0x00dc_d410, support_98_mode_six_frees_the_welding_array_sdk::a_material_is_read_as_a_byte_or_a_halfword(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (this, subparts) = mesh_with_counts(e, &[2, 4]);
        let materials = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x30, 1);
        let second = subparts + 0x38;
        e.mem.set_u32(second + 0x20, materials);
        e.mem.set_u32(second + 0x24, 2);
        e.mem.set_u16(materials + 4, 0x1234);
        let key = 0x8000_0002u32;
        e.mem.set_u8(second + 0x11, case.word(0) as u8);
args![this, key].to_vec()
}).run().assert_same();
    }
}
mod support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const HALF: u32 = 0x0101_6248;

    const INIT_FIRST: u32 = 0x00dd_50f0;

    const INIT_SECOND: u32 = 0x00dd_5150;

    const SETTING_A: u32 = 0x0101_df44;

    const SETTING_B: u32 = 0x0101_81bc;

    const ZERO: u32 = 0x0101_1d78;

    #[test]
    fn the_constructor_initializes_both_sub_records_and_sets_the_defaults() {
        Diff::new(entry!(0x00dd_4bf0, support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults_sdk::the_constructor_initializes_both_sub_records_and_sets_the_defaults(u32, u32) -> u32)).goes_by_address(&[0x00dd_5150]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x0101_6000, 0x0101_d000, 0x0101_8000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_f32(SETTING_A, 0.2);
        e.mem.set_f32(SETTING_B, 0.05 + case.word(0) as f32 * 0.25);
        e.mem.set_f32(ZERO, 0.0);
        let log: RecordedCalls = Rc::default();
        for address in [INIT_FIRST, INIT_SECOND] {
            let seen = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                seen.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let this = e.mem.alloc(0x70);
        e.mem.set_u32(this + 4, 99);
args![this, 7u32].to_vec()
}).run().assert_same();
    }
}
mod support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag_sdk;
    use engine_typed::havok::HAVOK;
    #[test]
    fn the_size_uses_the_object_count_and_the_fixed_capacity_flag() {
        Diff::new(entry!(0x00dd_4b80, support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag_sdk::the_size_uses_the_object_count_and_the_fixed_capacity_flag(u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.put_vtable(0x0075_0000, &[0, 0, 0, 0, 0x0075_0100]);
        e.register(0x0075_0100, |_, _| Ret {
            eax: 7,
            ..Ret::default()
        });
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, 0x0075_0000);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0xc, 3-case.word(0));
args![this, object].to_vec()
}).run().assert_same();
    }
}
mod support_98_a_leading_sign_and_point_are_a_number_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_a_leading_sign_and_point_are_a_number_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const NO_NUMBER: u32 = 0x0101_2054;

    const READ_CHARACTER: u32 = 0x00cb_1550;

    const TEXT_TO_FLOAT: u32 = 0x00ec_df2d;

    const MARK_DOUBLE: u32 = 0x0072_001c;

    const READ_DOUBLE: u32 = 0x0072_0010;

    const REWIND_DOUBLE: u32 = 0x0072_0020;

    const SKIP_DOUBLE: u32 = 0x0072_0014;

    type Shared = Rc<RefCell<Stream>>;

    struct Stream {
        data: Vec<u8>,
        position: usize,
        mark: usize,
        log: Vec<String>,
    }

    fn set_up_number_reading(e: &mut Engine) {
        e.map(NO_NUMBER, 8);
        e.mem.set_f32(NO_NUMBER, -1.0);

        e.register_double(TEXT_TO_FLOAT, |e, a| {
            let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
            Ret {
                st0: text.parse::<f64>().unwrap(),
                ..Ret::default()
            }
        });
    }

    #[test]
    fn a_leading_sign_and_point_are_a_number() {
        Diff::new(entry!(0x00dc_c3b0, support_98_a_leading_sign_and_point_are_a_number_service::a_leading_sign_and_point_are_a_number(u32) -> f32)).goes_by_address(&[0x00dc_c1b0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let text: &[u8] = if case.word(0)==0 {b"-.5"} else {b"1.5"};

        let stream: Shared = Rc::new(RefCell::new(Stream {
            data: text.to_vec(),
            position: 0,
            mark: 0,
            log: Vec::new(),
        }));
        e.put_vtable(
            0x0072_1000,
            &[
                0,
                0,
                0,
                0,
                READ_DOUBLE,
                SKIP_DOUBLE,
                0,
                MARK_DOUBLE,
                REWIND_DOUBLE,
            ],
        );
        let reader = e.mem.alloc(8);
        e.mem.set_u32(reader, 0x0072_1000);
        let s = Rc::clone(&stream);
        e.register_double(READ_DOUBLE, move |e, a| {
            let mut s = s.borrow_mut();
            let wanted = a[2] as usize;
            let available = s.data.len() - s.position;
            let n = wanted.min(available);
            for i in 0..n {
                let byte = s.data[s.position + i];
                e.mem.set_u8(a[1] + i as u32, byte);
            }
            s.position += n;
            s.log.push(format!("read {wanted} -> {n}"));
            Ret {
                eax: n as u32,
                ..Ret::default()
            }
        });
        let s = Rc::clone(&stream);
        e.register_double(SKIP_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.position += a[1] as usize;
            s.log.push(format!("skip {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(MARK_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.mark = s.position;
            s.log.push(format!("mark {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(REWIND_DOUBLE, move |_, _| {
            let mut s = s.borrow_mut();
            s.position = s.mark;
            s.log.push("rewind".to_string());
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(READ_CHARACTER, move |_, _| {
            let mut s = s.borrow_mut();
            let value = match s.data.get(s.position) {
                Some(&byte) => i32::from(byte as i8) as u32,
                None => 0xffff_ffff,
            };
            s.position += 1;
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        let ( reader, _) = (reader, stream);
        set_up_number_reading(e);
args![reader].to_vec()
}).run().assert_same();
    }
}
mod support_98_lists_the_indices_whose_bits_are_set_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_lists_the_indices_whose_bits_are_set_traversal;
    use std::rc::Rc;
    type Calls = crate::Observations<(u32, Vec<u32>)>;

    struct Setup00da6eb0 {
        _calls: Calls,
        _stream: u32,
        _records: u32,
        _router: u32,
        _scratch: u32,
        input: u32,
        object: u32,
    }

    #[test]
    fn lists_the_indices_whose_bits_are_set() {
        Diff::new(
            entry!(0x00da_6eb0, support_98_lists_the_indices_whose_bits_are_set_traversal::lists_the_indices_whose_bits_are_set(Ptr, u32, u32, u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let count: u32 = 5;

                e.map(0x0126_8000, 0x1000);
                e.set_global(0x0126_835c, 3u32);
                let stream = e.mem.alloc(0x20);
                let records = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let scratch = e.mem.alloc(0x800);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router, scratch);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let object = e.mem.alloc(0x200);
                e.mem.set_u32(object + 0x1c, count);
                let holder = e.mem.alloc(8);
                e.mem.set_u32(holder, object);
                let input = e.mem.alloc(0x10);
                e.mem.set_u32(input + 4, holder);
                let calls: Calls = Rc::default();

                let seen = Rc::clone(&calls);
                e.register_double(0x00da_4aa0, move |e, a| {
                    let mut words = a.to_vec();
                    let mut at = a[3];
                    loop {
                        let value = e.mem.u32(at);
                        words.push(value);
                        if value == 0xffff_ffff {
                            break;
                        }
                        at += 4;
                    }
                    words.push(e.mem.u32(router));
                    seen.borrow_mut().push((0x00da_4aa0, words));
                    Ret::default()
                });
                let s = Setup00da6eb0 {
                    _calls: calls,
                    _stream: stream,
                    _records: records,
                    _router: router,
                    _scratch: scratch,
                    input,
                    object,
                };
                e.mem.set_u32(s.object + 0x50, 0b10110);
                let (input, data) = (s.input, 0x3000u32);
                args![input, 1u32, data, 2u32, 0x77u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}
mod support_98_triangle_from_first_vertex_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_triangle_from_first_vertex_utility;
    use engine_typed::havok::HAVOK;
    const FLOAT_HALF: u32 = 0x0101_6248;

    const FLOAT_THREE: u32 = 0x0101_7718;

    const FLOAT_ZERO: u32 = 0x0101_1d78;

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_BITS: u32 = 0x010c_44d0;

    const OFFSETS: [u8; 4] = [0x10, 0x20, 0x30, 0x40];

    struct Rig {
        base: u32,
        record: u32,
        out: u32,
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn triangle_from_first_vertex() {
        Diff::new(entry!(0x00da_cf10, support_98_triangle_from_first_vertex_utility::triangle_from_first_vertex(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let points: [Vec4; 4] = [[1.0,1.0,0.0,0.5],[0.0,0.0,0.0,0.25],[4.0,0.0,0.0,0.75],[0.0,4.0,0.0,1.5]];
let extra: Vec4 = [0.0,0.0,2.0 + case.word(0) as f32 * 0.25,0.0];
let order: [usize; 4] = [0, 1, 2, 3];

        let points: [Vec4; 4] = points;
let extra: Vec4 =  extra;
let order: [usize; 4] =  order;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FLOAT_ZERO, 0);
        e.mem.set_u32(FLOAT_THREE, 3.0f32.to_bits());
        e.mem.set_u32(FLOAT_HALF, 0.5f32.to_bits());
        for lane in 0..4 {
            e.mem.set_u32(SIGN_BITS + 4 * lane, 0x8000_0000);
            e.mem.set_u32(ONES + 4 * lane, 1.0f32.to_bits());
        }
        let base = e.mem.alloc(0x120);
        for (k, point) in points.iter().enumerate() {
            store_vec(e, base + u32::from(OFFSETS[order[k]]), *point);
        }
        store_vec(e, base + 0x100, extra);
        let record = e.mem.alloc(8);
        for (k, slot) in order.iter().enumerate() {
            e.mem.set_u8(record + 4 + k as u32, OFFSETS[*slot]);
        }
        let out = e.mem.alloc(0x30);
        for word in 0..12 {
            e.mem.set_u32(out + 4 * word, 0xdead);
        }
        let r = Rig{base,
            record,
            out,
        };
args![r.record, r.base, r.out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn triangle_from_fourth_vertex() {
        Diff::new(entry!(0x00da_d110, support_98_triangle_from_first_vertex_utility::triangle_from_fourth_vertex(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let points: [Vec4; 4] = [[1.0,1.0,3.0,0.5],[0.0,0.0,0.0,0.25],[4.0,0.0,0.0,0.75],[0.0,4.0,0.0,1.5]];
let extra: Vec4 = [0.0,0.0,2.0 + case.word(0) as f32 * 0.25,0.0];
let order: [usize; 4] = [0, 1, 2, 3];

        let points: [Vec4; 4] = points;
let extra: Vec4 =  extra;
let order: [usize; 4] =  order;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FLOAT_ZERO, 0);
        e.mem.set_u32(FLOAT_THREE, 3.0f32.to_bits());
        e.mem.set_u32(FLOAT_HALF, 0.5f32.to_bits());
        for lane in 0..4 {
            e.mem.set_u32(SIGN_BITS + 4 * lane, 0x8000_0000);
            e.mem.set_u32(ONES + 4 * lane, 1.0f32.to_bits());
        }
        let base = e.mem.alloc(0x120);
        for (k, point) in points.iter().enumerate() {
            store_vec(e, base + u32::from(OFFSETS[order[k]]), *point);
        }
        store_vec(e, base + 0x100, extra);
        let record = e.mem.alloc(8);
        for (k, slot) in order.iter().enumerate() {
            e.mem.set_u8(record + 4 + k as u32, OFFSETS[*slot]);
        }
        let out = e.mem.alloc(0x30);
        for word in 0..12 {
            e.mem.set_u32(out + 4 * word, 0xdead);
        }
        let r = Rig{base,
            record,
            out,
        };
args![r.record, r.base, r.out].to_vec()
}).run().assert_same();
    }
}
mod support_98_a_lane_is_all_ones_only_when_the_product_is_negative_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_a_lane_is_all_ones_only_when_the_product_is_negative_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    #[test]
    fn a_lane_is_all_ones_only_when_the_product_is_negative() {
        Diff::new(entry!(0x00dd_31b0, support_98_a_lane_is_all_ones_only_when_the_product_is_negative_vector::a_lane_is_all_ones_only_when_the_product_is_negative(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let out = e.mem.alloc(16);
                store_vec4(e, a, [1.0, -1.0, -0.0, f32::NAN]);
                store_vec4(e, b, [2.0, 2.0, 1.0, 1.0 + case.word(0) as f32 * 0.25]);
                args![a, out, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_each_output_takes_the_new_value_only_in_the_masked_lanes_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_each_output_takes_the_new_value_only_in_the_masked_lanes_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    fn mask(e: &mut Engine, lanes: [bool; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (i, on) in lanes.into_iter().enumerate() {
            e.mem
                .set_u32(at + 4 * i as u32, if on { 0xffff_ffff } else { 0 });
        }
        at
    }

    fn vectors(e: &mut Engine, list: &[Vec4]) -> u32 {
        let at = e.mem.alloc(16 * list.len() as u32);
        for (i, v) in list.iter().enumerate() {
            store_vec4(e, at + 16 * i as u32, *v);
        }
        at
    }

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    #[test]
    fn each_output_takes_the_new_value_only_in_the_masked_lanes() {
        Diff::new(entry!(0x00dd_3020, support_98_each_output_takes_the_new_value_only_in_the_masked_lanes_vector::each_output_takes_the_new_value_only_in_the_masked_lanes(u32, u32, u32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let p = vectors(e, &[[2.0; 4], [1.0; 4], [1.0, 0.0, 1.0, 0.0]]);
                let q = vectors(e, &[[1.0; 4], [2.0; 4], [0.0, 1.0, 0.0, 1.0]]);
                let r = vectors(e, &[[1.0, 2.0, 3.0, 4.0]]);
                let s = vectors(e, &[[10.0, 20.0, 30.0, 40.0 + case.word(0) as f32 * 0.25]]);
                let out_a = vectors(e, &[[-1.0; 4]; 3]);
                let out_b = vectors(e, &[[-2.0; 4]; 3]);
                let mask_a = mask(e, [true, false, true, false]);
                let mask_b = mask(e, [false, true, false, true]);
                args![out_b, mask_b, mask_a, p, q, out_a, r, s].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    fn object_with_factor(e: &mut Engine, factor: f32) -> u32 {
        let at = e.mem.alloc(0xb0);
        e.mem.set_f32(at + 0xa0, factor);
        at
    }

    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    fn mover(e: &mut Engine, time: f32, scale: f32, low: [f32; 3], high: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x70);
        store_vec4(e, at + 0x40, [low[0], low[1], low[2], time]);
        store_vec4(e, at + 0x50, [high[0], high[1], high[2], scale]);
        at
    }

    #[test]
    fn the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored() {
        Diff::new(entry!(0x00db_47a0, support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored_vector::the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored(u32, u32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(ONES, 0x10);
                e.map(SIGN_MASK, 0x10);
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }

                let a = vector(e, [3.0, 0.0, 0.0, 0.0]);
                let b = e.mem.alloc(0x20);
                store_vec4(e, b, [0.0, 1.0, 0.0, 0.0]);
                store_vec4(e, b + 0x10, [0.0, 0.0, 1.0, 0.0]);
                let first = object_with_factor(e, 2.0);
                let second = object_with_factor(e, 0.5);
                let c = vector(e, [0.5, 2.0, 3.0, 9.0 + case.word(0) as f32 * 0.25]);
                let out_dot = e.mem.alloc(4);
                let out_sum = e.mem.alloc(4);
                args![a, b, first, second, c, out_dot, out_sum].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_triple_product_of_the_two_offsets_is_weighted_and_summed() {
        Diff::new(entry!(0x00db_48a0, support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored_vector::the_triple_product_of_the_two_offsets_is_weighted_and_summed(u32, u32, u32, u32, u32, u32, f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(ONES, 0x10);
                e.map(SIGN_MASK, 0x10);
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                }

                let a = mover(e, 0.0, 2.0, [9.0; 3], [0.0, 1.0, 1.0]);
                let b = mover(e, 0.25, 4.0, [7.0; 3], [1.0, 1.0, 0.0]);
                let p = vector(e, [1.0, 2.0, 3.0, 0.0]);
                let d = e.mem.alloc(0x20);
                store_vec4(e, d, [1.0, 0.0, 0.0, 0.0]);
                store_vec4(e, d + 0x10, [0.0, 0.0, 1.0, 0.0]);
                let w = vector(e, [1.0, 1.0, 5.0, 0.0]);
                let n = vector(e, [2.0, 0.0, 0.0, 0.0]);
                args![b, d, p, a, w, n, 0.5f32 + case.word(0) as f32 * 0.25].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_two_blocks_carry_the_coupling_into_the_second_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_two_blocks_carry_the_coupling_into_the_second_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const FLOOR_FLOAT: u32 = 0x0104_da4c;

    const TINY_DOUBLE: u32 = 0x010c_9300;

    fn ones_index(e: &mut Engine, entries: u32) -> u32 {
        let target = e.mem.alloc(0x40);
        store_vec4(e, target + 0x30, [1.0; 4]);
        let arr = e.mem.alloc(4 * entries);
        for i in 0..entries {
            e.mem.set_u32(arr + 4 * i, target);
        }
        arr
    }

    fn two_blocks(e: &mut Engine) -> u32 {
        let blocks = e.mem.alloc(0x80);
        let vectors = [
            [1.0, 1.0, 1.0, 1.0],
            [1.0, 2.0, 3.0, 4.0],
            [1.0, 1.0, 1.0, 1.0],
            [1.0, 1.0, 1.0, 4.0],
            [2.0, 2.0, 2.0, 2.0],
            [1.0, 1.0, 1.0, 1.0],
            [0.0; 4],
        ];
        for (i, v) in vectors.into_iter().enumerate() {
            store_vec4(e, blocks + 0x10 * i as u32, v);
        }
        blocks
    }

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    fn record_area(e: &mut Engine) -> (u32, u32, u32) {
        let record = e.mem.alloc(0x100);
        e.mem.set_f32(record, 1.0);
        store_vec4(e, record + 0x20, [1.0, 2.0, 3.0, 4.0]);
        store_vec4(e, record + 0x30, [1.0; 4]);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, record);
        let source = ones_index(e, 2);
        (record, cursor, source)
    }

    #[test]
    fn two_blocks_carry_the_coupling_into_the_second() {
        Diff::new(entry!(0x00dd_0ff0, support_98_two_blocks_carry_the_coupling_into_the_second_vector::two_blocks_carry_the_coupling_into_the_second(u32, u32, i32, f32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(FLOOR_FLOAT, 8);
                e.map(TINY_DOUBLE, 16);
                e.mem.set_f32(FLOOR_FLOAT, f32::EPSILON);
                e.mem.set_f64(TINY_DOUBLE, f64::from(f32::EPSILON));

                let blocks = two_blocks(e);
                let arr = ones_index(e, 3);
                let out = e.mem.alloc(0x30);
                args![out, blocks, 2i32, 0.5f32 + case.word(0) as f32 * 0.25, arr, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn a_record_is_built_with_its_header_copied_words_and_first_block() {
        Diff::new(entry!(0x00dd_1180, support_98_two_blocks_carry_the_coupling_into_the_second_vector::a_record_is_built_with_its_header_copied_words_and_first_block(u32, f32, f32, f32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(FLOOR_FLOAT, 8);
                e.map(TINY_DOUBLE, 16);
                e.mem.set_f32(FLOOR_FLOAT, f32::EPSILON);
                e.mem.set_f64(TINY_DOUBLE, f64::from(f32::EPSILON));

                let (_record, cursor, source) = record_area(e);
                args![1u32, 1.5f32, 2.5f32, 0.5f32 + case.word(0) as f32 * 0.25, source, 0u32, 0u32, 0u32, cursor].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_98_closest_segment_points_vertex_match {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_dispatch_helpers::support_98_closest_segment_points_vertex_match;
    use engine_typed::havok::HAVOK;
    #[test]
    fn closest_segment_points() {
        Diff::new(entry!(0x00da_d340, support_98_closest_segment_points_vertex_match::closest_segment_points(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x100000);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x0101_6248, 0.5);
                let base = e.mem.alloc(64);
                let record = e.mem.alloc(16);
                let out = e.mem.alloc(0x100);
                for i in 0..4u32 {
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_u8(record + 4 + i, (16 * i) as u8);
                }
                e.mem.set_f32(base + 16, 2.0);
                for offset in [32u32, 48] {
                    e.mem.set_f32(base + offset, 1.0);
                    e.mem.set_f32(base + offset + 8, 1.0);
                }
                e.mem.set_f32(base + 36, -1.0);
                e.mem.set_f32(base + 52, 1.0 + case.word(0) as f32 * 0.25);
                args![base, record, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn match_vertex_key() {
        Diff::new(entry!(0x00da_d4d0, support_98_closest_segment_points_vertex_match::match_vertex_key(u32, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let record = e.mem.alloc(32);
                let key = e.mem.alloc(16);
                e.mem.set_u8(record + 2, 1);
                e.mem.set_u16(record + 4, 0x202+case.word(0) as u16);
                e.mem.set_u16(key + 8, 0x202);
                for i in 0..4u32 {
                    e.mem.set_u8(record + 8 + i, (16 * i) as u8);
                    let value = 0x1111 * (i + 1) as u16;
                    e.mem.set_u16(record + 12 + 2 * i, value);
                    e.mem.set_u16(key + 2 * i, value);
                }
                args![record, key].to_vec()
            })
            .run()
            .assert_same();
    }
}
