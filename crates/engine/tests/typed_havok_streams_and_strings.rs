//! Differential fixtures for Havok streams and stringss.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
mod hkstopwatch_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstopwatch_dispatch;
    use engine_typed::havok::HAVOK;
    const SYSTEM_CLOCK: u32 = 0x0126_9cc0;

    fn clock(e: &mut Engine, counter: u64, rate: u64) {
        e.map(0x0126_9000, 0x1000);
        e.register_double(0x0b00_000c, move |_, _| Ret {
            eax: counter as u32,
            edx: (counter >> 32) as u32,
            ..Ret::default()
        });
        e.register_double(0x0b00_0010, move |_, _| Ret {
            eax: rate as u32,
            edx: (rate >> 32) as u32,
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0b00_000c);
        e.mem.set_u32(vtable + 0x10, 0x0b00_0010);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(SYSTEM_CLOCK, object);
    }

    #[test]
    fn hk_stopwatch_get_ticks_per_second() {
        Diff::new(
            entry!(0x00d6_0580, hkstopwatch_dispatch::hk_stopwatch_get_ticks_per_second() -> u64),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            clock(e, 0x1_2345_6789, 0x2_0000_0001 + u64::from(case.word(0)));
            assert_eq!(e.call(0x00d6_0570, &args![]).u64(), 0x1_2345_6789);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstring_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstring_dispatch;
    use engine_typed::havok::HAVOK;
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 8);
        for (i, byte) in text.iter().enumerate() {
            e.mem.set_u8(address + i as u32, *byte);
        }
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }

    #[test]
    fn hk_string_str_cmp() {
        Diff::new(entry!(0x00cb_0fa0, hkstring_dispatch::hk_string_str_cmp(Ptr, Ptr) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let l = put_string(e, b"xA");
                let r = put_string(e, if case.word(0) == 0 { b"xB" } else { b"xb" });
                args![l, r].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_string_str_len() {
        Diff::new(entry!(0x00cb_10d0, hkstring_dispatch::hk_string_str_len(Ptr) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let text = e.mem.alloc(16);
                e.mem.set_cstr(
                    text,
                    if case.word(0) == 0 {
                        b"hello".as_slice()
                    } else {
                        b"".as_slice()
                    },
                );
                args![text].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkstringbuf_dispatch {
    use engine_typed::havok::streams_and_strings::HkStringBuf;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstringbuf_dispatch;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_CPY: u32 = 0x00cb_1260;

    const STR_LEN: u32 = 0x00cb_10d0;

    fn buffer(e: &mut Engine) -> u32 {
        e.mem.alloc(0x8c)
    }

    fn install(e: &mut Engine) {
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0xc, TEMP_ALLOCATOR);
        answer(e, GET_MEMORY_ROUTER, router);
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let block = e.mem.alloc(count);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for i in 0..size.min(count) {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }

    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 8);
        e.mem.write(address, text);
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }

    const TEMP_ALLOCATOR: u32 = 0x00a1_10c0;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    #[test]
    fn hk_string_buf_operator_assign() {
        Diff::new(entry!(
            0x00d6_1c10,
            hkstringbuf_dispatch::hk_string_buf_operator_assign(
                Ptr<HkStringBuf>,
                Ptr,
            ) -> Ptr<HkStringBuf>
        ))
        .goes_by_address(&[0x00cb_10d0, 0x00c8_5750, 0x00cb_1260])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install(e);
            let this = buffer(e);
            let first = put_string(e, b"hello world");
            e.call(0x00d6_1a50, &args![this, first]);
            let second = put_string(e, if case.word(0) == 0 { b"hi" } else { b"ho" });
            args![this, second].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstring_geometry {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstring_geometry;
    use engine_typed::havok::HAVOK;
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 8);
        for (i, byte) in text.iter().enumerate() {
            e.mem.set_u8(address + i as u32, *byte);
        }
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }

    #[test]
    fn hk_string_mem_cmp() {
        Diff::new(entry!(0x00cb_1290, hkstring_geometry::hk_string_mem_cmp(Ptr, Ptr, u32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let (left, right, count) = (b"abcdefgh", b"abcdefgh", 8 - case.word(0));

                let l = put_string(e, left);
                let r = put_string(e, right);
                args![l, r, count].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkstringbuf_object {
    use engine_typed::havok::streams_and_strings::HkStringBuf;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstringbuf_object;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_CPY: u32 = 0x00cb_1260;

    const STR_LEN: u32 = 0x00cb_10d0;

    fn buffer(e: &mut Engine) -> u32 {
        e.mem.alloc(0x8c)
    }

    fn install(e: &mut Engine) {
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0xc, TEMP_ALLOCATOR);
        answer(e, GET_MEMORY_ROUTER, router);
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let block = e.mem.alloc(count);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for i in 0..size.min(count) {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }

    const TEMP_ALLOCATOR: u32 = 0x00a1_10c0;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    #[test]
    fn reserves_one_byte_only_for_a_zero_capacity() {
        Diff::new(entry!(
            0x00d6_1cc0,
            hkstringbuf_object::reserves_one_byte_only_for_a_zero_capacity(Ptr<HkStringBuf>)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, _| {
            install(e);

            let this = buffer(e);

            e.mem.set_u32(this + 8, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstringbuf_record {
    use engine_typed::havok::streams_and_strings::HkStringBuf;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstringbuf_record;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_CPY: u32 = 0x00cb_1260;

    const STR_LEN: u32 = 0x00cb_10d0;

    fn buffer(e: &mut Engine) -> u32 {
        e.mem.alloc(0x8c)
    }

    fn install(e: &mut Engine) {
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0xc, TEMP_ALLOCATOR);
        answer(e, GET_MEMORY_ROUTER, router);
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let block = e.mem.alloc(count);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for i in 0..size.min(count) {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }

    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 8);
        e.mem.write(address, text);
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }

    const TEMP_ALLOCATOR: u32 = 0x00a1_10c0;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    #[test]
    fn hk_string_buf_hk_string_buf() {
        Diff::new(entry!(
            0x00d6_1a50,
            hkstringbuf_record::hk_string_buf_hk_string_buf(
                Ptr<HkStringBuf>,
                Ptr,
            ) -> Ptr<HkStringBuf>
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_10d0, 0x00cb_1260])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install(e);
            let this = buffer(e);
            let first = put_string(
                e,
                if case.word(0) == 0 {
                    b"hello world".as_slice()
                } else {
                    b"world".as_slice()
                },
            );
            args![this, first].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_constructor_allocates_a_block_for_a_large_buffer() {
        Diff::new(entry!(
            0x00d6_1b80,
            hkstringbuf_record::copy_constructor_allocates_a_block_for_a_large_buffer(
                Ptr<HkStringBuf>,
                Ptr<HkStringBuf>,
            )
                -> Ptr<
                HkStringBuf,
            >
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install(e);

            let allocator_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(allocator_vtable + 0xc, 0x0900_0040);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, allocator_vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0xc, allocator);
            answer(e, GET_MEMORY_ROUTER, router);
            let block = e.mem.alloc(0x400);
            let requests = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&requests);
            e.register_double(0x0900_0040, move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[1]));
                e.mem.set_u32(a[1], 1024);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });

            let other = buffer(e);
            let data = e.mem.alloc(200);
            for i in 0..200 {
                e.mem.set_u8(data + i, (i % 251) as u8 + case.word(0) as u8);
            }
            e.mem.set_u32(other, data);
            e.mem.set_u32(other + 4, 200);
            let this = buffer(e);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstreamstatisticscollector_scene {
    use engine_typed::havok::streams_and_strings::HkStreamStatisticsCollector;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstreamstatisticscollector_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_INSERT: u32 = 0x00d1_0710;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const BASE_CONSTRUCTOR: u32 = 0x00d0_6f50;

    const BASE_DESTRUCTOR: u32 = 0x00d0_6f70;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const EMPTY_ARRAY_CAPACITY: u32 = 0x8000_0000;

    const FLOAT_TO_INT: u32 = 0x00ec_62c0;

    const MAP_CLEAR: u32 = 0x00cb_1a60;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCTOR: u32 = 0x00a2_9680;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_CPY: u32 = 0x00cb_1260;

    const NODE_CONSTRUCTOR: u32 = 0x00e0_d000;

    const NODE_DESTRUCTOR: u32 = 0x00e0_d0a0;

    const NODE_SIZE: u32 = 0x58;

    const STRING_PTR_COPY: u32 = 0x00cb_0bd0;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const STRING_PTR_FROM_TEXT: u32 = 0x00cb_0b80;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const STR_LEN: u32 = 0x00cb_10d0;

    const ALLOCATE_BUFFER_SLOT: u32 = 0x0900_0102;

    const ALLOCATE_SLOT: u32 = 0x0900_0100;

    const FREE_BUFFER_SLOT: u32 = 0x0900_0103;

    const FREE_SLOT: u32 = 0x0900_0101;

    type Keys = Rc<RefCell<Vec<u32>>>;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const OBJECT_ID_SLOT: u32 = 0x0900_0104;

    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,
    }

    fn double(
        e: &mut Engine,
        log: &Log,
        address: u32,
        mut f: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            f(e, a)
        });
    }

    fn node(e: &mut Engine, name: &[u8], first: f32, second: f32) -> u32 {
        let node = e.mem.alloc(NODE_SIZE);
        e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
        let text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.write(text, name);
        e.mem.set_u32(node + 0x4c, text);
        e.mem.set_f32(node, first);
        e.mem.set_f32(node + 4, second);
        node
    }

    fn push_word(e: &mut Engine, array: u32, value: u32) {
        let size = e.mem.u32(array + 4);
        if size == e.mem.u32(array + 8) & CAPACITY_MASK {
            regrow(e, array, (size * 2).max(1), 4);
        }
        let data = e.mem.u32(array);
        e.mem.set_u32(data + 4 * size, value);
        e.mem.set_u32(array + 4, size + 1);
    }

    fn regrow(e: &mut Engine, array: u32, count: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let block = e.mem.alloc((count * element).max(4));
        for i in 0..size.min(count) * element {
            let byte = e.mem.u8(old + i);
            e.mem.set_u8(block + i, byte);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, count);
    }

    fn returns(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const POP_DIR_SLOT: u32 = 0x0900_0105;

    fn collector(e: &mut Engine, bytes: &[u8], capacity: u32) -> u32 {
        let this = e.mem.alloc(0x30);
        let data = e.mem.alloc(capacity.max(1));
        e.mem.write(data, bytes);
        e.mem.set_u32(this + 0x14, data);
        e.mem.set_u32(this + 0x18, bytes.len() as u32);
        e.mem.set_u32(this + 0x1c, capacity);
        this
    }

    const COMMAND_POP: u8 = 0x70;

    const COMMAND_PUSH: u8 = 0x50;

    fn command(kind: u8, first: u16, second: u16, name: &[u8]) -> Vec<u8> {
        let mut payload = name.to_vec();
        if !name.is_empty() {
            payload.push(0);
            if payload.len() % 2 == 1 {
                payload.push(0);
            }
        }
        let mut bytes = vec![kind, payload.len() as u8];
        bytes.extend_from_slice(&first.to_le_bytes());
        bytes.extend_from_slice(&second.to_le_bytes());
        bytes.extend_from_slice(&payload);
        bytes
    }

    fn empty_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0xc);
        e.mem.set_u32(array + 8, EMPTY_ARRAY_CAPACITY);
        array
    }

    const SELF_NODE_NAME: u32 = 0x010d_8060;

    fn prepare_self_name(e: &mut Engine) {
        e.mem.set_cstr(SELF_NODE_NAME, b"self");
    }

    const COMMAND_CHUNK: u8 = 0x43;

    fn names_array(e: &mut Engine) -> u32 {
        empty_array(e)
    }

    const GET_REFERENCED_OBJECT_SIZE: u32 = 0x00d0_6d90;

    const REFERENCED_OBJECT_CONTENTS: u32 = 0x00d0_6d50;

    fn counted_object(rig: &mut Rig) -> u32 {
        let vtable = rig.e.mem.alloc(0x40);
        rig.e.mem.set_u32(vtable + 8, 0x0900_0110);
        let object = rig.e.mem.alloc(8);
        rig.e.mem.set_u32(object, vtable);
        let log = Rc::clone(&rig.log);
        double(rig.e, &log, 0x0900_0110, |_, _| Ret::default());
        let log = Rc::clone(&rig.log);
        double(rig.e, &log, GET_REFERENCED_OBJECT_SIZE, |_, _| {
            returns(0x40)
        });
        let log = Rc::clone(&rig.log);
        double(rig.e, &log, REFERENCED_OBJECT_CONTENTS, |_, _| {
            returns(0x77)
        });
        object
    }

    const ADD_CLASS_CONTENTS_ALL: u32 = 0x00cf_6920;

    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;

    #[test]
    fn new_node() {
        Diff::new(entry!(0x00dd_f070, hkstreamstatisticscollector_scene::new_node(Ptr, Ptr, Ptr, i32, i32) -> Ptr)).goes_by_address(&[0x00cb_0fa0]).control_words(super::ROUNDING_BY_THREAD).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let keys: Keys = Rc::new(RefCell::new(Vec::new()));

        let vtable = e.mem.alloc(0x40);
        for (slot, address) in [
            (4, ALLOCATE_SLOT),
            (8, FREE_SLOT),
            (0xc, ALLOCATE_BUFFER_SLOT),
            (0x10, FREE_BUFFER_SLOT),
            (0x2c, OBJECT_ID_SLOT),
        ] {
            e.mem.set_u32(vtable + slot, address);
        }
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
        double(e, &log, ALLOCATE_SLOT, |e, a| {
            returns(e.mem.alloc(a[1]))
        });
        double(e, &log, FREE_SLOT, |_, _| Ret::default());
        double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {

            let size = e.mem.u32(a[1]);
            returns(e.mem.alloc(size))
        });
        double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
        double(e, &log, OBJECT_ID_SLOT, |_, a| {
            returns(0x1_0000 + a[2])
        });
        double(e, &log, ARRAY_GROW, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
            Ret::default()
        });
        double(e, &log, ARRAY_RESERVE, |e, a| {
            regrow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        double(e, &log, ARRAY_INSERT, |e, a| {
            let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
            let size = e.mem.u32(array + 4);
            if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                regrow(e, array, (size * 2).max(1), 4);
            }
            let data = e.mem.u32(array);
            for i in (index..size).rev() {
                let word = e.mem.u32(data + 4 * i);
                e.mem.set_u32(data + 4 * (i + 1), word);
            }
            e.mem.set_u32(data + 4 * index, value);
            e.mem.set_u32(array + 4, size + 1);
            Ret::default()
        });
        e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
        e.register(STR_CMP, |e, a| {
            let left = e.mem.cstr(a[0]);
            let right = e.mem.cstr(a[1]);
            returns(match left.cmp(&right) {
                std::cmp::Ordering::Less => -1i32 as u32,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            })
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            returns(a[0])
        });

        double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.write(copy, &text);
            e.mem.set_u32(a[0], copy + 1);
            returns(a[0])
        });
        double(e, &log, STRING_PTR_COPY, |e, a| {
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            returns(a[0])
        });
        double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());


        double(e, &log, NODE_CONSTRUCTOR, |e, a| {
            let (node, parent, name) = (a[0], a[1], a[2]);
            for offset in (0..NODE_SIZE).step_by(4) {
                e.mem.set_u32(node + offset, 0);
            }
            e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
            e.mem.set_u32(node + 0x48, parent);
            e.mem.set_u32(node + 0x4c, name);
            if parent != 0 {
                push_word(e, parent + 0x30, node);
            }
            returns(node)
        });
        double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

        let seen = Rc::clone(&keys);
        double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
            if seen.borrow().contains(&a[1]) {
                returns(1)
            } else {
                returns(a[2])
            }
        });
        let seen = Rc::clone(&keys);
        double(e, &log, MAP_INSERT, move |_, a| {
            seen.borrow_mut().push(a[2]);
            Ret::default()
        });
        let seen = Rc::clone(&keys);
        double(e, &log, MAP_CLEAR, move |_, _| {
            seen.borrow_mut().clear();
            Ret::default()
        });

        double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
        double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
        double(e, &log, MAP_RESERVE, |_, _| Ret::default());
        double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| {
            Ret::default()
        });
        double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
        double(e, &log, FLOAT_TO_INT, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            returns(value as i32 as u32)
        });
        let rig = Rig { e, log };
        let parent = node(rig.e, b"root", 0.0, 0.0);
        let other = node(rig.e, b"other", 0.0, 0.0);
        let wanted = node(rig.e, b"wanted", 0.3_f32, 1.0_f32 / 3.0);
        push_word(rig.e, parent + 0x30, other);
        push_word(rig.e, parent + 0x30, wanted);
        let text = rig.e.mem.alloc(8);
        rig.e.mem.write(text, b"wanted\0");
        args![text, 0u32, parent, 16_777_217i32, 16_777_219i32 + case.word(0) as i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_stream_statistics_collector_hk_stream_statistics_collector() {
        Diff::new(entry!(0x00dd_f170, hkstreamstatisticscollector_scene::hk_stream_statistics_collector_hk_stream_statistics_collector(Ptr<HkStreamStatisticsCollector>, u32, i32) -> Ptr<HkStreamStatisticsCollector>)).goes_by_address(&[0x00d0_6f50,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let keys: Keys = Rc::new(RefCell::new(Vec::new()));

        let vtable = e.mem.alloc(0x40);
        for (slot, address) in [
            (4, ALLOCATE_SLOT),
            (8, FREE_SLOT),
            (0xc, ALLOCATE_BUFFER_SLOT),
            (0x10, FREE_BUFFER_SLOT),
            (0x2c, OBJECT_ID_SLOT),
        ] {
            e.mem.set_u32(vtable + slot, address);
        }
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
        double(e, &log, ALLOCATE_SLOT, |e, a| {
            returns(e.mem.alloc(a[1]))
        });
        double(e, &log, FREE_SLOT, |_, _| Ret::default());
        double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {

            let size = e.mem.u32(a[1]);
            returns(e.mem.alloc(size))
        });
        double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
        double(e, &log, OBJECT_ID_SLOT, |_, a| {
            returns(0x1_0000 + a[2])
        });
        double(e, &log, ARRAY_GROW, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
            Ret::default()
        });
        double(e, &log, ARRAY_RESERVE, |e, a| {
            regrow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        double(e, &log, ARRAY_INSERT, |e, a| {
            let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
            let size = e.mem.u32(array + 4);
            if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                regrow(e, array, (size * 2).max(1), 4);
            }
            let data = e.mem.u32(array);
            for i in (index..size).rev() {
                let word = e.mem.u32(data + 4 * i);
                e.mem.set_u32(data + 4 * (i + 1), word);
            }
            e.mem.set_u32(data + 4 * index, value);
            e.mem.set_u32(array + 4, size + 1);
            Ret::default()
        });
        e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
        e.register(STR_CMP, |e, a| {
            let left = e.mem.cstr(a[0]);
            let right = e.mem.cstr(a[1]);
            returns(match left.cmp(&right) {
                std::cmp::Ordering::Less => -1i32 as u32,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            })
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            returns(a[0])
        });

        double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.write(copy, &text);
            e.mem.set_u32(a[0], copy + 1);
            returns(a[0])
        });
        double(e, &log, STRING_PTR_COPY, |e, a| {
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            returns(a[0])
        });
        double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());


        double(e, &log, NODE_CONSTRUCTOR, |e, a| {
            let (node, parent, name) = (a[0], a[1], a[2]);
            for offset in (0..NODE_SIZE).step_by(4) {
                e.mem.set_u32(node + offset, 0);
            }
            e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
            e.mem.set_u32(node + 0x48, parent);
            e.mem.set_u32(node + 0x4c, name);
            if parent != 0 {
                push_word(e, parent + 0x30, node);
            }
            returns(node)
        });
        double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

        let seen = Rc::clone(&keys);
        double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
            if seen.borrow().contains(&a[1]) {
                returns(1)
            } else {
                returns(a[2])
            }
        });
        let seen = Rc::clone(&keys);
        double(e, &log, MAP_INSERT, move |_, a| {
            seen.borrow_mut().push(a[2]);
            Ret::default()
        });
        let seen = Rc::clone(&keys);
        double(e, &log, MAP_CLEAR, move |_, _| {
            seen.borrow_mut().clear();
            Ret::default()
        });

        double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
        double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
        double(e, &log, MAP_RESERVE, |_, _| Ret::default());
        double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| {
            Ret::default()
        });
        double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
        double(e, &log, FLOAT_TO_INT, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            returns(value as i32 as u32)
        });
        let rig = Rig { e, log };
        let this = rig.e.mem.alloc(0x30);
args![this, 0x77u32, 0x100i32-case.word(0) as i32].to_vec()
}).goes_by_address(&[0x00cb_1fe0]).run().assert_same();
    }

    #[test]
    fn copies_and_swaps_the_header_numbers() {
        Diff::new(entry!(
            0x00dd_f2a0,
            hkstreamstatisticscollector_scene::copies_and_swaps_the_header_numbers(
                Ptr<HkStreamStatisticsCollector>,
                Ptr,
                i32,
                u8,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_1260])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            let mut bytes = command(COMMAND_PUSH, 0x1234, 0x5678, b"x");
            bytes.extend(command(COMMAND_POP, 0xabcd, 0, b""));
            let source = rig.e.mem.alloc(bytes.len() as u32);
            rig.e.mem.write(source, &bytes);
            let this = collector(rig.e, &[], 0x100);
            args![this, source, bytes.len() as i32, 1u8 - case.word(0) as u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn new_command() {
        Diff::new(
            entry!(0x00dd_f370, hkstreamstatisticscollector_scene::new_command(Ptr, i32) -> u32),
        )
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            let array = empty_array(rig.e);

            args![array, 4i32 + case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stream_statistics_collector_start_object() {
        Diff::new(entry!(
            0x00dd_f420,
            hkstreamstatisticscollector_scene::hk_stream_statistics_collector_start_object(
                Ptr<HkStreamStatisticsCollector>,
                Ptr,
                u32,
                i32,
            )
        ))
        .goes_by_address(&[0x00cb_10d0, 0x00dd_f370, 0x00c8_5750, 0x00cb_1260])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            let this = collector(rig.e, &[], 0x100);
            let name = rig.e.mem.alloc(8);
            rig.e.mem.write(name, b"ab\0");
            args![this, name, 0x9000u32, 0x1_2345i32 + case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stream_statistics_collector_add_chunk() {
        Diff::new(entry!(
            0x00dd_f4d0,
            hkstreamstatisticscollector_scene::hk_stream_statistics_collector_add_chunk(
                Ptr<HkStreamStatisticsCollector>,
                u32,
                Ptr,
                u32,
                u32,
                i32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            let this = collector(rig.e, &[], 0x100);
            let name = rig.e.mem.alloc(8);
            rig.e.mem.write(name, b"x\0");
            args![this, 0u32, name, 0x9000u32 + case.word(0), 0u32, 0i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stream_statistics_collector_push_dir() {
        Diff::new(entry!(
            0x00dd_f5a0,
            hkstreamstatisticscollector_scene::hk_stream_statistics_collector_push_dir(
                Ptr<HkStreamStatisticsCollector>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00cb_10d0, 0x00dd_f370, 0x00cb_1260])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            let name = rig.e.mem.alloc(8);
            rig.e.mem.write(name, b"x\0");

            let full = collector(rig.e, &[0; 4], 0x4a + case.word(0));
            args![full, name].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sum_nodes() {
        Diff::new(entry!(
            0x00dd_f680,
            hkstreamstatisticscollector_scene::sum_nodes(Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00dd_f070,
            0x00c8_5750,
            0x00d1_0710,
            0x00dd_f680,
            0x00ec_62c0,
        ])
        .control_words(super::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            prepare_self_name(rig.e);
            let parent = node(rig.e, b"parent", 10.25, 20.75);
            let first = node(rig.e, b"first", 16_777_216.0, 1.0_f32 / 3.0);
            let second = node(
                rig.e,
                b"second",
                0.3_f32 + case.word(0) as f32 * 0.25,
                16_777_216.0 + case.word(0) as f32 * 2.0,
            );
            push_word(rig.e, parent + 0x30, first);
            push_word(rig.e, parent + 0x30, second);
            args![parent, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stream_statistics_collector_make_tree() {
        Diff::new(entry!(
            0x00dd_f740,
            hkstreamstatisticscollector_scene::hk_stream_statistics_collector_make_tree(
                Ptr<HkStreamStatisticsCollector>,
                Ptr,
                Ptr,
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00e0_d000,
            0x00c9_0940,
            0x00dd_f070,
            0x00dd_f680,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            prepare_self_name(rig.e);
            let mut stream = command(COMMAND_PUSH, 5, 7, b"a");
            stream.extend(command(COMMAND_CHUNK, 3, 4, b"b"));
            stream.extend(command(COMMAND_POP, 0, 0, b""));
            stream.extend(command(COMMAND_CHUNK, 1, 0, b"c"));
            let this = collector(rig.e, &stream, 0x200 + 16 * case.word(0));
            let roots = empty_array(rig.e);
            let names = names_array(rig.e);
            args![this, roots, names].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stream_statistics_collector_write_statistics() {
        Diff::new(entry!(
            0x00dd_f970,
            hkstreamstatisticscollector_scene::hk_stream_statistics_collector_write_statistics(
                Ptr<HkStreamStatisticsCollector>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00dd_f740, 0x00e0_d0a0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            prepare_self_name(rig.e);
            let this = collector(
                rig.e,
                &command(COMMAND_CHUNK, 2, 2, b"x"),
                0x200 + 16 * case.word(0),
            );
            args![this, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stream_statistics_collector_add_referenced_object() {
        Diff::new(entry!(0x00dd_fa10, hkstreamstatisticscollector_scene::hk_stream_statistics_collector_add_referenced_object(Ptr<HkStreamStatisticsCollector>, Ptr, Ptr, u8))).goes_by_address(&[0x00c8_5750,0x00d0_6d90,0x00dd_f420,0x00d0_6d50,0x00dd_f020]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let keys: Keys = Rc::new(RefCell::new(Vec::new()));

        let vtable = e.mem.alloc(0x40);
        for (slot, address) in [
            (4, ALLOCATE_SLOT),
            (8, FREE_SLOT),
            (0xc, ALLOCATE_BUFFER_SLOT),
            (0x10, FREE_BUFFER_SLOT),
            (0x2c, OBJECT_ID_SLOT),
        ] {
            e.mem.set_u32(vtable + slot, address);
        }
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
        double(e, &log, ALLOCATE_SLOT, |e, a| {
            returns(e.mem.alloc(a[1]))
        });
        double(e, &log, FREE_SLOT, |_, _| Ret::default());
        double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {

            let size = e.mem.u32(a[1]);
            returns(e.mem.alloc(size))
        });
        double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
        double(e, &log, OBJECT_ID_SLOT, |_, a| {
            returns(0x1_0000 + a[2])
        });
        double(e, &log, ARRAY_GROW, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
            Ret::default()
        });
        double(e, &log, ARRAY_RESERVE, |e, a| {
            regrow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        double(e, &log, ARRAY_INSERT, |e, a| {
            let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
            let size = e.mem.u32(array + 4);
            if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                regrow(e, array, (size * 2).max(1), 4);
            }
            let data = e.mem.u32(array);
            for i in (index..size).rev() {
                let word = e.mem.u32(data + 4 * i);
                e.mem.set_u32(data + 4 * (i + 1), word);
            }
            e.mem.set_u32(data + 4 * index, value);
            e.mem.set_u32(array + 4, size + 1);
            Ret::default()
        });
        e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
        e.register(STR_CMP, |e, a| {
            let left = e.mem.cstr(a[0]);
            let right = e.mem.cstr(a[1]);
            returns(match left.cmp(&right) {
                std::cmp::Ordering::Less => -1i32 as u32,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            })
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            returns(a[0])
        });

        double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.write(copy, &text);
            e.mem.set_u32(a[0], copy + 1);
            returns(a[0])
        });
        double(e, &log, STRING_PTR_COPY, |e, a| {
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            returns(a[0])
        });
        double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());


        double(e, &log, NODE_CONSTRUCTOR, |e, a| {
            let (node, parent, name) = (a[0], a[1], a[2]);
            for offset in (0..NODE_SIZE).step_by(4) {
                e.mem.set_u32(node + offset, 0);
            }
            e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
            e.mem.set_u32(node + 0x48, parent);
            e.mem.set_u32(node + 0x4c, name);
            if parent != 0 {
                push_word(e, parent + 0x30, node);
            }
            returns(node)
        });
        double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

        let seen = Rc::clone(&keys);
        double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
            if seen.borrow().contains(&a[1]) {
                returns(1)
            } else {
                returns(a[2])
            }
        });
        let seen = Rc::clone(&keys);
        double(e, &log, MAP_INSERT, move |_, a| {
            seen.borrow_mut().push(a[2]);
            Ret::default()
        });
        let seen = Rc::clone(&keys);
        double(e, &log, MAP_CLEAR, move |_, _| {
            seen.borrow_mut().clear();
            Ret::default()
        });

        double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
        double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
        double(e, &log, MAP_RESERVE, |_, _| Ret::default());
        double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| {
            Ret::default()
        });
        double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
        double(e, &log, FLOAT_TO_INT, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            returns(value as i32 as u32)
        });
        let mut rig = Rig { e, log };
        let object = counted_object(&mut rig);

        let pop = rig.e.mem.alloc(0x40);
        rig.e.mem.set_u32(pop + 0x1c, POP_DIR_SLOT);
        let log = Rc::clone(&rig.log);
        double(rig.e, &log, POP_DIR_SLOT, |_, _| Ret::default());
        let this = collector(rig.e, &[], 0x100);
        rig.e.mem.set_u32(this, pop);
        let name = rig.e.mem.alloc(8);
        rig.e.mem.write(name, b"obj\0");
args![this, name, object, case.word(0) as u8].to_vec()
}).goes_by_address(&[0x00cb_1930, 0x00cb_1870]).run().assert_same();
    }

    #[test]
    fn hk_stream_statistics_collector_add_object() {
        Diff::new(entry!(
            0x00dd_fab0,
            hkstreamstatisticscollector_scene::hk_stream_statistics_collector_add_object(
                Ptr<HkStreamStatisticsCollector>,
                Ptr,
                Ptr,
                Ptr,
                u8,
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d4_70d0,
            0x00dd_f420,
            0x00cf_6920,
            0x00dd_f020,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let keys: Keys = Rc::new(RefCell::new(Vec::new()));

            let vtable = e.mem.alloc(0x40);
            for (slot, address) in [
                (4, ALLOCATE_SLOT),
                (8, FREE_SLOT),
                (0xc, ALLOCATE_BUFFER_SLOT),
                (0x10, FREE_BUFFER_SLOT),
                (0x2c, OBJECT_ID_SLOT),
            ] {
                e.mem.set_u32(vtable + slot, address);
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0x10, allocator);
            double(e, &log, MEMORY_ROUTER, move |_, _| returns(router));
            double(e, &log, ALLOCATE_SLOT, |e, a| returns(e.mem.alloc(a[1])));
            double(e, &log, FREE_SLOT, |_, _| Ret::default());
            double(e, &log, ALLOCATE_BUFFER_SLOT, |e, a| {
                let size = e.mem.u32(a[1]);
                returns(e.mem.alloc(size))
            });
            double(e, &log, FREE_BUFFER_SLOT, |_, _| Ret::default());
            double(e, &log, OBJECT_ID_SLOT, |_, a| returns(0x1_0000 + a[2]));
            double(e, &log, ARRAY_GROW, |e, a| {
                let size = e.mem.u32(a[1] + 4);
                regrow(e, a[1], if size == 0 { 1 } else { size * 2 }, a[2]);
                Ret::default()
            });
            double(e, &log, ARRAY_RESERVE, |e, a| {
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            double(e, &log, ARRAY_INSERT, |e, a| {
                let (array, index, value) = (a[0], a[2], e.mem.u32(a[3]));
                let size = e.mem.u32(array + 4);
                if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                    regrow(e, array, (size * 2).max(1), 4);
                }
                let data = e.mem.u32(array);
                for i in (index..size).rev() {
                    let word = e.mem.u32(data + 4 * i);
                    e.mem.set_u32(data + 4 * (i + 1), word);
                }
                e.mem.set_u32(data + 4 * index, value);
                e.mem.set_u32(array + 4, size + 1);
                Ret::default()
            });
            e.register(STR_LEN, |e, a| returns(e.mem.cstr(a[0]).len() as u32));
            e.register(STR_CMP, |e, a| {
                let left = e.mem.cstr(a[0]);
                let right = e.mem.cstr(a[1]);
                returns(match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            });
            e.register(MEM_CPY, |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                returns(a[0])
            });

            double(e, &log, STRING_PTR_FROM_TEXT, |e, a| {
                let text = e.mem.cstr(a[1]);
                let copy = e.mem.alloc(text.len() as u32 + 1);
                e.mem.write(copy, &text);
                e.mem.set_u32(a[0], copy + 1);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_COPY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                returns(a[0])
            });
            double(e, &log, STRING_PTR_DESTRUCTOR, |_, _| Ret::default());

            double(e, &log, NODE_CONSTRUCTOR, |e, a| {
                let (node, parent, name) = (a[0], a[1], a[2]);
                for offset in (0..NODE_SIZE).step_by(4) {
                    e.mem.set_u32(node + offset, 0);
                }
                e.mem.set_u32(node + 0x38, EMPTY_ARRAY_CAPACITY);
                e.mem.set_u32(node + 0x48, parent);
                e.mem.set_u32(node + 0x4c, name);
                if parent != 0 {
                    push_word(e, parent + 0x30, node);
                }
                returns(node)
            });
            double(e, &log, NODE_DESTRUCTOR, |_, _| Ret::default());

            let seen = Rc::clone(&keys);
            double(e, &log, MAP_GET_WITH_DEFAULT, move |_, a| {
                if seen.borrow().contains(&a[1]) {
                    returns(1)
                } else {
                    returns(a[2])
                }
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_INSERT, move |_, a| {
                seen.borrow_mut().push(a[2]);
                Ret::default()
            });
            let seen = Rc::clone(&keys);
            double(e, &log, MAP_CLEAR, move |_, _| {
                seen.borrow_mut().clear();
                Ret::default()
            });

            double(e, &log, BASE_CONSTRUCTOR, |_, _| Ret::default());
            double(e, &log, BASE_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, MAP_RESERVE, |_, _| Ret::default());
            double(e, &log, MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            double(e, &log, MAP_DESTRUCTOR, |_, _| Ret::default());
            double(e, &log, FLOAT_TO_INT, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                returns(value as i32 as u32)
            });
            let rig = Rig { e, log };
            let log = Rc::clone(&rig.log);
            double(rig.e, &log, CLASS_GET_OBJECT_SIZE, |_, _| returns(0x30));
            let log = Rc::clone(&rig.log);
            double(rig.e, &log, ADD_CLASS_CONTENTS_ALL, |_, _| Ret::default());
            let pop = rig.e.mem.alloc(0x40);
            rig.e.mem.set_u32(pop + 0x1c, POP_DIR_SLOT);
            let log = Rc::clone(&rig.log);
            double(rig.e, &log, POP_DIR_SLOT, |_, _| Ret::default());
            let this = collector(rig.e, &[], 0x100);
            rig.e.mem.set_u32(this, pop);
            let name = rig.e.mem.alloc(8);
            rig.e.mem.write(name, b"obj\0");
            args![this, 0xc1a5u32, name, 0x9000u32, case.word(0) as u8].to_vec()
        })
        .goes_by_address(&[0x00cb_1930, 0x00cb_1870])
        .run()
        .assert_same();
    }
}
mod hkstopwatch_sdk {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstopwatch_sdk;
    use engine_typed::havok::HAVOK;
    const SYSTEM_CLOCK: u32 = 0x0126_9cc0;

    fn clock(e: &mut Engine, counter: u64, rate: u64) {
        e.map(0x0126_9000, 0x1000);
        e.register_double(0x0b00_000c, move |_, _| Ret {
            eax: counter as u32,
            edx: (counter >> 32) as u32,
            ..Ret::default()
        });
        e.register_double(0x0b00_0010, move |_, _| Ret {
            eax: rate as u32,
            edx: (rate >> 32) as u32,
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0b00_000c);
        e.mem.set_u32(vtable + 0x10, 0x0b00_0010);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(SYSTEM_CLOCK, object);
    }

    #[test]
    fn hk_stopwatch_divide64() {
        Diff::new(entry!(0x00d6_0550, hkstopwatch_sdk::hk_stopwatch_divide64(u64, u64) -> f32))
            .family(&HAVOK)
            .control_words(super::ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[
                engine_core::typed::diff::Input::Of(&[0, 1, 3, u32::MAX]),
                engine_core::typed::diff::Input::Of(&[0, 1, 3, u32::MAX]),
                engine_core::typed::diff::Input::Of(&[0, 1 << 22, u32::MAX]),
            ])
            .setup(|_, c| {
                let high = u64::from(c.word(2)) << 32;
                args![high | u64::from(c.word(0)), high | u64::from(c.word(1))].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_stopwatch_get_tick_counter() {
        Diff::new(entry!(0x00d6_0570, hkstopwatch_sdk::hk_stopwatch_get_tick_counter() -> u64))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                clock(e, 0x1_2345_6789 + u64::from(case.word(0)), 0x2_0000_0001);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkstreamreader_sdk {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstreamreader_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn reader(e: &mut Engine, answers: Vec<u32>) -> (u32, Reads) {
        let vtable = e.mem.alloc(0x30);
        e.mem.set_u32(vtable + 0x10, READ_DOUBLE);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, vtable);
        let log: Reads = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        let mut remaining = answers.into_iter();
        e.register_double(READ_DOUBLE, move |_, a| {
            seen.borrow_mut().push((a[1], a[2] as i32));
            Ret {
                eax: remaining.next().unwrap_or(0),
                ..Ret::default()
            }
        });
        (this, log)
    }

    const READ_DOUBLE: u32 = 0x0900_0020;

    type Reads = Rc<RefCell<Vec<(u32, i32)>>>;

    #[test]
    fn hk_stream_reader_skip() {
        Diff::new(entry!(0x00cb_14f0, hkstreamreader_sdk::hk_stream_reader_skip(Ptr, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let (this, _log) = reader(e, vec![5 + case.word(0)]);
                args![this, 0i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn answers_minus_one_when_nothing_was_read() {
        Diff::new(entry!(0x00cb_1550, hkstreamreader_sdk::answers_minus_one_when_nothing_was_read(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (this, _log) = reader(e, vec![case.word(0)]);
args![this].to_vec()
}).run().assert_same();
    }
}
mod hkstring_sdk {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::hkstring_sdk;
    const MAP_CHARACTER: u32 = 0x00cb_0f30;

    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.iter().enumerate() {
            e.mem.set_u8(address + i as u32, *byte);
        }
        address
    }

    #[test]
    fn hk_string_str_casecmp() {
        Diff::new(entry!(0x00cb_0fe0, hkstring_sdk::hk_string_str_casecmp(u32, u32) -> i32))
            .goes_by_address(&[0x00cb_0f30])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.register(MAP_CHARACTER, |_, a| Ret {
                    eax: (a[0] as u8).to_ascii_lowercase() as u32,
                    ..Ret::default()
                });
                let hello = put_string(e, b"Hello");
                let shout = put_string(
                    e,
                    if case.word(0) == 0 {
                        b"HELLO"
                    } else {
                        b"HELLP"
                    },
                );
                let _longer = put_string(e, b"HELLOS");
                let _bigger = put_string(e, b"hellp");
                args![hello, shout].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod formatting_text_replace {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::streams_and_strings::formatting_text_replace::{
        append_six_strings, format_into_array, format_string_buffer,
    };
    fn buffer(e: &mut Engine, capacity: u32) -> u32 {
        let router = e.mem.alloc(32);
        e.mem.set_u32(router + 12, 0xdead);
        e.register_double(0x00c8_5750, move |_, _| router.into_ret());
        e.register_double(0x00c9_08c0, |e, a| {
            let old = e.mem.u32(a[1]);
            let n = e.mem.u32(a[1] + 4);
            let bytes = e.mem.bytes(old, n);
            let data = e.mem.alloc(a[2]);
            e.mem.write(data, &bytes);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let b = e.mem.alloc(12);
        let data = e.mem.alloc(capacity);
        e.mem.set_cstr(data, b"x");
        e.mem.set_u32(b, data);
        e.mem.set_u32(b + 4, 2);
        e.mem.set_u32(b + 8, 0x8000_0000 | capacity);
        b
    }

    fn formatter(e: &mut Engine, address: u32) -> u32 {
        let fmt = e.mem.alloc(12);
        e.mem.set_cstr(fmt, b"%u:%u");
        e.register_double(address, |e, a| {
            let output = format!("{}:{}", e.mem.u32(a[3]), e.mem.u32(a[3] + 4));
            let n = u32::try_from(output.len()).unwrap();
            if n < a[1] {
                e.mem.set_cstr(a[0], output.as_bytes());
            }
            n.into_ret()
        });
        fmt
    }

    #[test]
    fn format_array_words() {
        Diff::new((0x00cb_0f60, format_into_array as AbiFn))
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let fmt = formatter(e, 0x00ec_ddf1);
                vec![e.mem.alloc(32), 32, fmt, 11 + case.word(0), 22]
            })
            .goes_by_address(&[0x00ec_ddf1])
            .run()
            .assert_same();
    }

    #[test]
    fn grow_and_retry_formatting() {
        Diff::new((0x00d6_1d00, format_string_buffer as AbiFn))
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let fmt = formatter(e, 0x00cb_0f50);
                vec![buffer(e, 3), fmt, 11 + case.word(0), 22]
            })
            .goes_by_address(&[0x00cb_0f50, 0x00c8_5750, 0x00c9_08c0])
            .run()
            .assert_same();
    }

    #[test]
    fn stop_at_first_null() {
        Diff::new((0x00d6_1e30, append_six_strings as AbiFn))
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let b = buffer(e, 4);
                let s = e.mem.alloc(12);
                e.mem.set_cstr(s, b"ab");
                e.mem
                    .set_cstr(s + 4, if case.word(0) == 0 { b"cde" } else { b"abc" });
                vec![b, s, s + 4, 0, s, 0, 0]
            })
            .goes_by_address(&[0x00cb_10d0, 0x00cb_1260, 0x00c8_5750, 0x00c9_08c0])
            .run()
            .assert_same();
    }
}
