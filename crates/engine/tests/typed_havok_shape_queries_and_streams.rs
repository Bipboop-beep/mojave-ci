//! Differential fixtures for Havok shape queries and streams.
use engine as _;
mod bhkshapephantom_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkshapephantom_dispatch;
    use engine_typed::havok::HAVOK;
    const EMPTY_LOCK: u32 = 0x00a2_9680;

    const HAVOK_TRANSFORM: u32 = 0xb0;

    fn phantom(e: &mut Engine) -> u32 {
        let object = e.mem.alloc(0x100);
        for word in 0..16u32 {
            e.mem.set_u32(object + HAVOK_TRANSFORM + 4 * word, word + 1);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, object);
        this
    }

    #[test]
    fn copies_the_transform_between_two_locks() {
        Diff::new(entry!(
            0x00c9_ec00,
            bhkshapephantom_dispatch::copies_the_transform_between_two_locks(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(EMPTY_LOCK, |_, _| Ret::default());
            let this = phantom(e);
            let out = e.mem.alloc(0x50);
            e.mem.set_u32(out + 0x40, 0xaa + case.word(0));
            args![this, out].to_vec()
        })
        .goes_by_address(&[0x00a2_9680])
        .run()
        .assert_same();
    }
}
mod bhkspringaction_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkspringaction_dispatch;
    use engine_typed::havok::HAVOK;
    const DEFAULT_FLOATS: [u32; 2] = [0x0101_3974, 0x0101_e2bc];

    #[test]
    fn writes_the_default_cinfo() {
        Diff::new(
            entry!(0x00cc_2f40, bhkspringaction_dispatch::writes_the_default_cinfo(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(DEFAULT_FLOATS[0], 0.5f32);
            e.mem.set_u32(DEFAULT_FLOATS[1], 0x7fa0_0000);
            let info = e.mem.alloc(0x50);
            for offset in (0..0x40).step_by(4) {
                e.mem.set_u32(info + offset, 0xdead_beef + case.word(0));
            }
            args![info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkstream_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkstream_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const FOURTH_LANE: u32 = 0x0101_1d78;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn scripted_stream(e: &mut Engine, reads: Vec<Vec<u8>>, log: &Calls) -> (u32, u32, Written) {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, READER);
        e.mem.set_u32(io + 0xc, WRITER);
        let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(reads)));
        let reader_log = Rc::clone(log);
        e.register_double(READER, move |e, a| {
            reader_log.borrow_mut().push((READER, a.to_vec()));
            let chunk = queue.borrow_mut().pop_front().expect("unexpected read");
            assert_eq!(chunk.len() as u32, a[2]);
            e.mem.write(a[1], &chunk);
            ret(a[2])
        });
        let written = Written::default();
        let sink = Rc::clone(&written);
        let writer_log = Rc::clone(log);
        e.register_double(WRITER, move |e, a| {
            writer_log.borrow_mut().push((WRITER, a.to_vec()));
            sink.borrow_mut().push(e.mem.bytes(a[1], a[2]));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        (stream, io, written)
    }

    const READER: u32 = 0x0900_0008;

    const WRITER: u32 = 0x0900_000c;

    type Written = Rc<RefCell<Vec<Vec<u8>>>>;

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    fn reserve_double(e: &mut Engine, log: &Calls) -> u32 {
        let block = e.mem.alloc(0x80);
        let reserved = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserved.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        block
    }

    #[test]
    fn reads_three_vectors_and_stores_each_after_its_words() {
        Diff::new(entry!(
            0x00cf_0b00,
            bhkstream_dispatch::reads_three_vectors_and_stores_each_after_its_words(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(FOURTH_LANE, 0x3f80_0000u32);
            let log: Calls = Rc::default();
            let reads: Vec<Vec<u8>> = (1..=10u32)
                .map(|n| (n * 0x10 + case.word(0)).to_le_bytes().to_vec())
                .collect();
            let (stream, _io, _) = scripted_stream(e, reads, &log);
            let dest = e.mem.alloc(0x30);
            args![stream, dest].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_stream_load_binary() {
        Diff::new(entry!(0x00cf_0f40, bhkstream_dispatch::bhk_stream_load_binary(u32, u32) -> u32))
            .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let block = e.mem.alloc(0x100);
                let heap = e.mem.alloc(0x10);
                let table = e.mem.alloc(0x20);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0900_0004);
                e.mem.set_u32(table + 0x10, FREE_TARGET);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
                e.register_double(0x0900_0004, move |_, a| {
                    assert_eq!(a[0], heap);
                    ret(block)
                });
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let (_word, _) = (word, block);
                let log: Calls = Rc::default();
                record(e, FREE_TARGET, 0, &log);
                let _block = reserve_double(e, &log);
                let mut reads = vec![2u32.to_le_bytes().to_vec()];
                reads.push((0..16).collect());
                reads.push((16..32).collect());
                let (stream, _io, _) = scripted_stream(e, reads, &log);
                e.mem.set_u8(stream + 0x1e5, 0);
                let array = e.mem.alloc(0x10);
                e.mem.set_u32(array, 0x7000);
                e.mem.set_u32(array + 4, 5);
                e.mem.set_u32(array + 8, 3 + case.word(0));
                args![stream, array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_stream_load_binary_ov2() {
        Diff::new(
            entry!(0x00cf_10f0, bhkstream_dispatch::bhk_stream_load_binary_ov2(u32, u32) -> u32),
        )
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, FREE_TARGET, 0, &log);
            let _block = reserve_double(e, &log);
            let reads = vec![
                3u32.to_le_bytes().to_vec(),
                vec![1, 2, 3, 4],
                vec![5, 6, 7, 8],
                vec![9, 10, 11, 12],
            ];
            let (stream, _io, _) = scripted_stream(e, reads, &log);
            e.mem.set_u8(stream + 0x1e5, 0);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array, 0x7000);
            e.mem.set_u32(array + 8, 5 + case.word(0));
            args![stream, array].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkshape_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkshape_geometry;
    const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;

    fn shape(e: &mut Engine, cinfo: u32, flag: u8) -> u32 {
        let mut slots = vec![0u32; 0x30];
        slots[0xa4 / 4] = POST_INIT_SLOT;
        slots[0xb4 / 4] = CREATE_CINFO_SLOT;
        e.put_vtable(OBJECT_VTABLE, &slots);
        e.register_double(CREATE_CINFO_SLOT, move |e, a| {
            e.mem.set_u8(a[1], flag);
            cinfo.into_ret()
        });
        e.register(POST_INIT_SLOT, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }

    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;

    const OBJECT_VTABLE: u32 = 0x7001_1000;

    const POST_INIT_SLOT: u32 = 0x7000_00a4;

    #[test]
    fn bhk_shape_load_binary() {
        Diff::new(entry!(
            0x00c8_4d00,
            bhkshape_geometry::bhk_shape_load_binary(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let cases = [
                (1u8, 0x0000_0005u32, 5u32),
                (0, 0x0500_0000, 5),
                (1, 0x24, 0),
                (1, 0x23, 0x23),
                (1, 0xffff_fffe, 0xffff_fffe),
                (0, 0x2400_0000, 0),
            ];
            let (byte, word, _stored) = cases[case.word(0) as usize];

            e.map(0x0100_0000, 0x0030_0000);

            e.register(SERIALIZABLE_LOAD_BINARY, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo, word);
            let this = shape(e, cinfo, 0);
            e.mem.set_u32(this + 0x10, 0x77);
            let stream = e.mem.alloc(0x200);
            e.mem.set_u8(stream + 0x1e5, byte);
            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_7650])
        .run()
        .assert_same();
    }
}
mod bhkshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkshape_object;
    const CLASS_RTTI: u32 = 0x0126_8100;

    const GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const GET_VIEWER_STRING_FORMATTED: u32 = 0x00a7_d4d0;

    const SCOPE_WORD: u32 = 0x2b4;

    const SERIALIZABLE_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;

    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

    #[test]
    fn bhk_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_51c0,
            bhkshape_object::bhk_shape_get_viewer_strings(Ptr, Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SERIALIZABLE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(GET_VIEWER_STRING_FORMATTED, |_, _| 0x2222u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0x25);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 1);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77 + case.word(0));
            args![this, array].to_vec()
        })
        .goes_by_address(&[0x00c8_78c0, 0x0096_ae90, 0x00a7_d330])
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkshapecollection_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkshapecollection_object;
    use engine_typed::havok::HAVOK;
    const END_KEY: u32 = 0xffff_ffff;

    const VSLOT_CHILD: u32 = 0x14;

    const VSLOT_CHILD_BUILD_DISPLAY: u32 = 0xd4;

    const VSLOT_CHILD_CAN_SHARE: u32 = 0xd0;

    const VSLOT_FIRST_KEY: u32 = 0x8;

    const VSLOT_NEXT_KEY: u32 = 0xc;

    const BUILD_DISPLAY_SLOT: u32 = 0x7000_00d4;

    fn collection(e: &mut Engine, keys: &[u32], children: &[bool]) -> (u32, u32, Vec<u32>) {
        let mut container_slots = vec![0u32; 6];
        container_slots[VSLOT_FIRST_KEY as usize / 4] = FIRST_KEY_SLOT;
        container_slots[VSLOT_NEXT_KEY as usize / 4] = NEXT_KEY_SLOT;
        container_slots[VSLOT_CHILD as usize / 4] = CHILD_SLOT;
        e.put_vtable(CONTAINER_VTABLE, &container_slots);
        let mut child_slots = vec![0u32; 0x36];
        child_slots[VSLOT_CHILD_CAN_SHARE as usize / 4] = CAN_SHARE_SLOT;
        child_slots[VSLOT_CHILD_BUILD_DISPLAY as usize / 4] = BUILD_DISPLAY_SLOT;
        e.put_vtable(CHILD_VTABLE, &child_slots);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object + 0x10, CONTAINER_VTABLE);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, object);
        let mut shapes = vec![];
        let mut wrappers = vec![];
        for has_child in children {
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape, CHILD_VTABLE);
            shapes.push(shape);
            let wrapper = if *has_child {
                let wrapper = e.mem.alloc(0x10);
                e.mem.set_u32(wrapper + 8, shape);
                wrapper
            } else {
                0
            };
            wrappers.push(wrapper);
        }
        let first = keys.first().copied().unwrap_or(END_KEY);
        e.register_double(FIRST_KEY_SLOT, move |_, _| first.into_ret());
        let order = keys.to_vec();
        e.register_double(NEXT_KEY_SLOT, move |_, a| {
            let at = order.iter().position(|k| *k == a[1]).unwrap();
            order.get(at + 1).copied().unwrap_or(END_KEY).into_ret()
        });
        let order = keys.to_vec();
        e.register_double(CHILD_SLOT, move |_, a| {
            let at = order.iter().position(|k| *k == a[1]).unwrap();
            wrappers[at].into_ret()
        });
        (this, object + 0x10, shapes)
    }

    const CAN_SHARE_SLOT: u32 = 0x7000_00d0;

    const CHILD_SLOT: u32 = 0x7000_0014;

    const CHILD_VTABLE: u32 = 0x7001_2000;

    const CONTAINER_VTABLE: u32 = 0x7001_1000;

    const FIRST_KEY_SLOT: u32 = 0x7000_0008;

    const NEXT_KEY_SLOT: u32 = 0x7000_000c;

    const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;

    #[test]
    fn bhk_shape_collection_build_display_geometry() {
        Diff::new(entry!(
            0x00cd_2e50,
            bhkshapecollection_object::bhk_shape_collection_build_display_geometry(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(BUILD_DISPLAY_SLOT, |_, _| Ret::default());
            let (this, _container, _shapes) = collection(e, &[5, 7, 9], &[true, true, true]);
            args![this, 0x1111u32 + case.word(0), 0x2222u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_shape_collection_can_share() {
        Diff::new(entry!(0x00cd_2f10, bhkshapecollection_object::bhk_shape_collection_can_share(Ptr, Ptr) -> bool))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(SHAPE_CAN_SHARE, |_, _| 1u32.into_ret());
                e.register(CAN_SHARE_SLOT, |_, _| 1u32.into_ret());
                let (this, _, _shapes) = collection(e, &[5, 7], &[true, case.word(0)==0]);
                args![this, 0x4444u32].to_vec()
            })
            .goes_by_address(&[0x00c8_4ec0])
            .run()
            .assert_same();
    }
}
mod bhksimpleshapephantom_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhksimpleshapephantom_object;
    use engine_typed::havok::HAVOK;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const PHANTOM_CONSTRUCT: u32 = 0x00c6_d190;

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const SCOPE_WORD: u32 = 0x2b4;

    const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;

    const HAVOK_PHANTOM_CONSTRUCT: u32 = 0x00d1_f730;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const ROTATION_RENORMALIZE: u32 = 0x00cb_2fc0;

    const ALLOCATOR_VTABLE: u32 = 0x7001_2000;

    const ALLOC_SLOT: u32 = 0x7000_0004;

    const POST_INIT_SLOT: u32 = 0x7000_00bc;

    const ROUTER_OBJECT: u32 = 0x7100_0000;

    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;

    fn object(e: &mut Engine) -> u32 {
        let mut slots = vec![0u32; 0x30];
        slots[0x8c / 4] = SET_HK_OBJECT_SLOT;
        slots[0x94 / 4] = GET_WORLD_SLOT;
        slots[0xbc / 4] = POST_INIT_SLOT;
        e.put_vtable(OBJECT_VTABLE, &slots);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }

    const GET_WORLD_SLOT: u32 = 0x7000_0094;

    const OBJECT_VTABLE: u32 = 0x7001_1000;

    const HANDLER_ONE: u32 = 0x7000_2001;

    const HANDLER_TWO: u32 = 0x7000_2002;

    fn dispatch_setup(e: &mut Engine) -> (u32, u32, [u32; 2], u32, u32) {
        let table = e.mem.alloc(0xb00);
        let dispatcher = e.mem.alloc(0x10);
        e.mem.set_u32(dispatcher, table);
        let world = e.mem.alloc(0x100);
        e.mem.set_u32(world + 0x78, dispatcher);
        e.register_double(GET_WORLD_SLOT, move |_, _| world.into_ret());
        let this = object(e);
        let havok = e.mem.alloc(0x180);
        e.mem.set_u32(this + 8, havok);

        let interface_class = e.mem.alloc(0x20);
        e.mem.set_u32(interface_class + 0xc, 1);
        e.mem.set_u32(havok + 0x10, interface_class);
        let list = e.mem.alloc(8);
        e.mem.set_u32(havok + 0x160, list);
        e.mem.set_u32(havok + 0x164, 2);
        let mut elements = [0u32; 2];
        for (n, kind) in [(0usize, 1u8), (1, 2)] {
            let class = e.mem.alloc(0x20);
            e.mem.set_u32(class + 0xc, 2 + n as u32);
            let element = e.mem.alloc(0x10);
            e.mem.set_u32(element, class);
            e.mem.set_u32(list + 4 * n as u32, element);
            elements[n] = element;
            let key = ((1 + 0xd) << 5) + 2 + n as u32;
            e.mem.set_u8(table + key, kind);
            let handler = [HANDLER_ONE, HANDLER_TWO][n];
            e.mem.set_u32(table + 0x9a8 + 20 * u32::from(kind), handler);
        }
        let argument = e.mem.alloc(0x20);
        e.mem.set_u32(argument + 0x10, 1);
        e.mem.set_u32(argument + 0x14, 2);
        (this, havok, elements, dispatcher, argument)
    }

    const CLASS_RTTI: u32 = 0x0126_8230;

    const GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const SHAPE_PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_ed30;

    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

    #[test]
    fn bhk_simple_shape_phantom_create_clone() {
        Diff::new(entry!(0x00c9_efa0, bhksimpleshapephantom_object::bhk_simple_shape_phantom_create_clone(Ptr, Ptr) -> Ptr))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(CLONE_LOCK, |_, _| Ret::default());
                e.register(CLONE_UNLOCK, |_, _| Ret::default());
                let fail_alloc = case.word(0) == 1;
                e.register_double(HEAP_ALLOCATE, move |e, a| {
                    if fail_alloc {
                        0u32.into_ret()
                    } else {
                        e.mem.alloc(a[0]).into_ret()
                    }
                });
                e.register(PHANTOM_CONSTRUCT, |_, a| a[0].into_ret());
                e.register(WORLD_OBJECT_COPY_MEMBERS, |_, _| Ret::default());
                let this = e.mem.alloc(0x20);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                args![this, 0x9999u32 + case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00c8_76f0, 0x00aa_13e0, 0x00c6_d190, 0x00c8_5900, 0x00c8_7700])
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_simple_shape_phantom_init() {
        Diff::new(entry!(
            0x00c9_f050,
            bhksimpleshapephantom_object::bhk_simple_shape_phantom_init(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_2fc0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(ROTATION_RENORMALIZE, |e, a| {
                e.mem.set_u32(a[0], 0x5555);
                Ret::default()
            });
            let mut allocator_slots = vec![0u32; 2];
            allocator_slots[1] = ALLOC_SLOT;
            e.put_vtable(ALLOCATOR_VTABLE, &allocator_slots);
            e.map(ROUTER_OBJECT, 0x40);
            e.mem.set_u32(ROUTER_OBJECT + 0x10, ROUTER_OBJECT + 0x20);
            e.mem.set_u32(ROUTER_OBJECT + 0x20, ALLOCATOR_VTABLE);
            e.register(MEMORY_ROUTER, |_, _| ROUTER_OBJECT.into_ret());
            e.register(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(HAVOK_PHANTOM_CONSTRUCT, |e, a| {
                for word in 0..16 {
                    let value = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[0] + 0x100 + 4 * word, value);
                }
                a[0].into_ret()
            });
            e.register(SET_HK_OBJECT_SLOT, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            e.register(POST_INIT_SLOT, |_, _| Ret::default());
            let this = object(e);
            let cinfo = e.mem.alloc(0x70);
            e.mem.set_u32(cinfo, 0xaaaa);
            e.mem.set_u32(cinfo + 4, 0xbbbb);
            for word in 0..16u32 {
                e.mem.set_u32(cinfo + 0x20 + 4 * word, 0x100 + word);
            }
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77 + case.word(0));
            args![this, cinfo].to_vec()
        })
        .goes_by_address(&[0x00d1_f730])
        .run()
        .assert_same();
    }

    #[test]
    fn calls_the_handler_of_each_element_from_the_last() {
        Diff::new(entry!(
            0x00c9_f1e0,
            bhksimpleshapephantom_object::calls_the_handler_of_each_element_from_the_last(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(HANDLER_ONE, |_, _| Ret::default());
            e.register(HANDLER_TWO, |_, _| Ret::default());
            let (this, _havok, _elements, _dispatcher, argument) = dispatch_setup(e);
            e.mem.set_u32(_havok + 0x164, 2 - case.word(0));
            args![this, argument].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_simple_shape_phantom_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_f270,
            bhksimpleshapephantom_object::bhk_simple_shape_phantom_get_viewer_strings(Ptr, Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(SHAPE_PHANTOM_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = e.mem.alloc(0x20);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 0);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77 + case.word(0));
            args![this, array].to_vec()
        })
        .goes_by_address(&[0x00c9_ed30, 0x0096_ae90, 0x00a7_d330])
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkspcollisionobject_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkspcollisionobject_object;
    use engine_typed::havok::shape_queries_and_streams::BhkSPCollisionObject;
    use engine_typed::havok::HAVOK;
    const SET_TRANSFORM_SLOT: u32 = 0x7000_00b8;

    fn object(e: &mut Engine, scene: u32, world: u32) -> u32 {
        let mut slots = vec![0u32; 0x30];
        slots[0xb8 / 4] = SET_TRANSFORM_SLOT;
        e.put_vtable(OBJECT_TABLE, &slots);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, OBJECT_TABLE);
        e.mem.set_u32(this + 8, scene);
        e.mem.set_u32(this + 0x10, world);
        this
    }

    const OBJECT_TABLE: u32 = 0x7001_1000;

    const LOCK: u32 = 0x0126_7b80;

    const LOCK_ACQUIRE: u32 = 0x0040_fbf0;

    const REFRESH_WORLD_TRANSFORM: u32 = 0x00a6_8bf0;

    const SHAPE_PHANTOM_SET_TRANSFORM: u32 = 0x0056_df20;

    #[test]
    fn bhk_sp_collision_object_ni_to_hk_transform() {
        Diff::new(entry!(
            0x00cb_7790,
            bhkspcollisionobject_object::bhk_sp_collision_object_ni_to_hk_transform(
                Ptr<BhkSPCollisionObject>,
            )
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(REFRESH_WORLD_TRANSFORM, |_, _| Ret::default());
            let lock_count = if case.word(0) == 1 { 1u32 } else { 2u32 };
            e.register_double(LOCK_ACQUIRE, move |e, _| {
                e.mem.set_u32(LOCK, 0x1234);
                e.mem.set_u32(LOCK + 4, lock_count);
                Ret::default()
            });
            e.register(SHAPE_PHANTOM_SET_TRANSFORM, |_, _| Ret::default());
            let scene = if case.word(0) == 2 {
                0
            } else {
                e.mem.alloc(0x100)
            };
            let world = e.mem.alloc(0x20);
            if case.word(0) != 3 {
                e.mem.set_u32(world + 8, 0x4000 + 4 * case.word(0));
            }
            let this = object(e, scene, world);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00a6_8bf0, 0x0040_fbf0, 0x0056_df20])
        .run()
        .assert_same();
    }
}
mod bhksphererepshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhksphererepshape_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_GET_VIEWER_STRINGS: u32 = 0x00c8_51c0;

    const CLASS_RTTI: u32 = 0x0126_8278;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn bhk_sphere_rep_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00ca_05b0,
            bhksphererepshape_object::bhk_sphere_rep_shape_get_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_51c0, 0x00a7_d330])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(CLASS_RTTI, 4);
            e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
            e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
            e.register(STRINGS_GROW, |_, _| Ret::default());
            let stored = Rc::new(RefCell::new(Vec::new()));
            let sink = stored.clone();
            e.register_double(STRINGS_SET_AT, move |e, a| {
                sink.borrow_mut().push((a[1], e.mem.u32(a[2])));
                Ret::default()
            });
            let this = e.mem.alloc(0x14);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 4);
            e.mem.set_u16(strings + 0xa, 1);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42 + case.word(0));
            args![this, strings].to_vec()
        })
        .goes_by_address(&[0x0096_ae90])
        .run()
        .assert_same();
    }
}
mod bhksphereshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhksphereshape_object;
    use engine_typed::havok::shape_queries_and_streams::BhkSphereShape;
    use engine_typed::havok::HAVOK;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const SPHERE_SHAPE_CONSTRUCT: u32 = 0x0094_dbb0;

    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;

    fn shape(e: &mut Engine) -> u32 {
        let mut slots = vec![0u32; 0x38];
        slots[0x8c / 4] = SET_HK_OBJECT_SLOT;
        slots[0xb4 / 4] = CREATE_CINFO_SLOT;
        slots[0xbc / 4] = POST_INIT_SLOT;
        slots[0xc4 / 4] = COPY_MEMBERS_SLOT;
        e.put_vtable(SHAPE_TABLE, &slots);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, SHAPE_TABLE);
        this
    }

    const COPY_MEMBERS_SLOT: u32 = 0x7000_00c4;

    const POST_INIT_SLOT: u32 = 0x7000_00bc;

    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;

    const SHAPE_TABLE: u32 = 0x7001_1000;

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const SCOPE_WORD: u32 = 0x2b4;

    const CONVEX_COPY_CINFO: u32 = 0x00c9_fb70;

    const DEFAULT_RADIUS: u32 = 0x010c_72bc;

    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

    const HAVOK_SPHERE_CONSTRUCT: u32 = 0x00cd_8160;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const ALLOCATOR_VTABLE: u32 = 0x7001_2000;

    const ALLOC_SLOT: u32 = 0x7000_0004;

    const ROUTER_OBJECT: u32 = 0x7100_0000;

    const CLASS_RTTI: u32 = 0x0126_8288;

    const CONVEX_GET_VIEWER_STRINGS: u32 = 0x00c9_fc50;

    const GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

    #[test]
    fn bhk_sphere_shape_create_clone() {
        Diff::new(entry!(0x00ca_0780, bhksphereshape_object::bhk_sphere_shape_create_clone(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(CLONE_LOCK, |_, _| Ret::default());
                e.register(CLONE_UNLOCK, |_, _| Ret::default());
                e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(SPHERE_SHAPE_CONSTRUCT, |_, a| a[0].into_ret());
                e.register(COPY_MEMBERS_SLOT, |_, _| Ret::default());
                let this = shape(e);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                args![this, 0x9999u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00c8_76f0, 0x00aa_13e0, 0x0094_dbb0, 0x00c8_7700])
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_sphere_shape_create_cinfo() {
        Diff::new(entry!(
            0x00ca_0840,
            bhksphereshape_object::bhk_sphere_shape_create_cinfo(Ptr<BhkSphereShape>, Ptr) -> Ptr
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(CONVEX_COPY_CINFO, |_, _| Ret::default());
            e.mem.set_f32(DEFAULT_RADIUS, 1.25);
            let this = shape(e);
            let created = e.mem.alloc(4);
            e.mem.set_u8(created + 1, 0x55);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77 + case.word(0));
            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sphere_shape_init() {
        Diff::new(entry!(
            0x00ca_0900,
            bhksphereshape_object::bhk_sphere_shape_init(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC_SLOT]);
            e.map(ROUTER_OBJECT, 0x40);
            e.mem.set_u32(ROUTER_OBJECT + 0x10, ROUTER_OBJECT + 0x20);
            e.mem.set_u32(ROUTER_OBJECT + 0x20, ALLOCATOR_VTABLE);
            e.register(MEMORY_ROUTER, |_, _| ROUTER_OBJECT.into_ret());
            e.register(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(HAVOK_SPHERE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(SET_HK_OBJECT_SLOT, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            e.register(POST_INIT_SLOT, |_, _| Ret::default());
            let this = shape(e);
            let cinfo = e.mem.alloc(8);
            e.mem.set_u32(cinfo + 4, 0x7f80_0001);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77 + case.word(0));
            args![this, cinfo].to_vec()
        })
        .goes_by_address(&[0x00cd_8160])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_sphere_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00ca_0ac0,
            bhksphereshape_object::bhk_sphere_shape_get_viewer_strings(Ptr, Ptr)
        ))
        .family_with_doubles(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(CONVEX_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = e.mem.alloc(0x14);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 0);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77 + case.word(0));
            args![this, array].to_vec()
        })
        .goes_by_address(&[0x0096_ae90, 0x00a7_d330])
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkspringaction_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkspringaction_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    const BINARY_GET_VIEWER_STRINGS: u32 = 0x00c8_ad40;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const SPRING_ACTION_RTTI: u32 = 0x0126_85b0;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    #[test]
    fn bhk_spring_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_31c0,
            bhkspringaction_object::bhk_spring_action_get_viewer_strings(Ptr, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(SPRING_ACTION_RTTI, 0x1234u32);
            let log: Calls = Rc::default();
            record(e, BINARY_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, STRINGS_GROW, 0, &log);
            let pushed: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let stored = Rc::clone(&pushed);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                let text = e.mem.u32(a[2]);
                stored.borrow_mut().push((a[1], text));
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 16 + case.word(0) as u16);
            args![this, strings].to_vec()
        })
        .goes_by_address(&[0x00c8_ad40, 0x0096_ae90, 0x00a7_d330])
        .run()
        .assert_same();
    }
}
mod bhkstream_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkstream_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    fn reserve_double(e: &mut Engine, log: &Calls) -> u32 {
        let block = e.mem.alloc(0x80);
        let reserved = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserved.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        block
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn scripted_stream(e: &mut Engine, reads: Vec<Vec<u8>>, log: &Calls) -> (u32, u32, Written) {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, READER);
        e.mem.set_u32(io + 0xc, WRITER);
        let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(reads)));
        let reader_log = Rc::clone(log);
        e.register_double(READER, move |e, a| {
            reader_log.borrow_mut().push((READER, a.to_vec()));
            let chunk = queue.borrow_mut().pop_front().expect("unexpected read");
            assert_eq!(chunk.len() as u32, a[2]);
            e.mem.write(a[1], &chunk);
            ret(a[2])
        });
        let written = Written::default();
        let sink = Rc::clone(&written);
        let writer_log = Rc::clone(log);
        e.register_double(WRITER, move |e, a| {
            writer_log.borrow_mut().push((WRITER, a.to_vec()));
            sink.borrow_mut().push(e.mem.bytes(a[1], a[2]));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        (stream, io, written)
    }

    const READER: u32 = 0x0900_0008;

    const WRITER: u32 = 0x0900_000c;

    type Written = Rc<RefCell<Vec<Vec<u8>>>>;

    #[test]
    fn bhk_stream_load_binary_ov3() {
        Diff::new(
            entry!(0x00cf_1270, bhkstream_object::bhk_stream_load_binary_ov3(u32, Ptr) -> u32),
        )
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            let log: Calls = Rc::default();
            let _data_block = reserve_double(e, &log);
            let mut reads = vec![4u32.to_le_bytes().to_vec()];
            reads.push((0x40..0x50).collect());
            reads.push(vec![0xa1, 0xa2, 0xa3, 0xa4 + case.word(0) as u8]);
            let (stream, _io, _) = scripted_stream(e, reads, &log);
            e.mem.set_u32(stream + 4, 6);
            let out = e.mem.alloc(4);
            args![stream, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkshape_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkshape_query;
    const SERIALIZABLE_SAVE_BINARY: u32 = 0x00c8_7850;

    fn shape(e: &mut Engine, cinfo: u32, flag: u8) -> u32 {
        let mut slots = vec![0u32; 0x30];
        slots[0xa4 / 4] = POST_INIT_SLOT;
        slots[0xb4 / 4] = CREATE_CINFO_SLOT;
        e.put_vtable(OBJECT_VTABLE, &slots);
        e.register_double(CREATE_CINFO_SLOT, move |e, a| {
            e.mem.set_u8(a[1], flag);
            cinfo.into_ret()
        });
        e.register(POST_INIT_SLOT, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }

    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;

    const OBJECT_VTABLE: u32 = 0x7001_1000;

    const POST_INIT_SLOT: u32 = 0x7000_00a4;

    #[test]
    fn bhk_shape_save_binary() {
        Diff::new(entry!(
            0x00c8_4d50,
            bhkshape_query::bhk_shape_save_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_7850])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (byte, _during) = [(1u8, 0x0000_0007u32), (0, 0x0700_0000)][case.word(0) as usize];

            e.map(0x0100_0000, 0x0030_0000);

            let cinfo = e.mem.alloc(0x10);
            e.register_double(SERIALIZABLE_SAVE_BINARY, move |_e, _| Ret::default());
            let this = shape(e, cinfo, 1);
            e.mem.set_u32(this + 0x10, 0xffff_ffe7);
            let stream = e.mem.alloc(0x200);
            e.mem.set_u8(stream + 0x1e4, byte);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkshapephantom_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkshapephantom_service;
    const COPY_VECTOR3: u32 = 0x0045_8620;

    const EMPTY_LOCK: u32 = 0x00a2_9680;

    const HAVOK_TRANSFORM: u32 = 0xb0;

    const MATRIX_FROM_TRANSFORM: u32 = 0x0062_4b10;

    fn conversion_doubles(e: &mut Engine) {
        e.register(MATRIX_FROM_TRANSFORM, |e, a| {
            for word in 0..9 {
                let value = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, value);
            }
            Ret::default()
        });
        e.register(COPY_VECTOR3, |e, a| {
            for word in 0..3 {
                let value = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, value);
            }
            Ret::default()
        });
        e.register(EMPTY_LOCK, |_, _| Ret::default());
    }

    fn phantom(e: &mut Engine) -> u32 {
        let object = e.mem.alloc(0x100);
        for word in 0..16u32 {
            e.mem.set_u32(object + HAVOK_TRANSFORM + 4 * word, word + 1);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, object);
        this
    }

    const CLASS_RTTI: u32 = 0x0126_8224;

    const GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;

    const PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_f480;

    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

    const SCOPE_WORD: u32 = 0x2b4;

    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

    #[test]
    fn bhk_shape_phantom_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_ed30,
            bhkshapephantom_service::bhk_shape_phantom_get_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c9_f480, 0x00c9_ec00, 0x00a7_d330])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            conversion_doubles(e);
            e.register(PHANTOM_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x1111u32.into_ret());
            e.register(MATRIX_GET_VIEWER_STRING, |_, _| 0x2222u32.into_ret());
            e.register(POINT_GET_VIEWER_STRING, |_, _| 0x3333u32.into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
                Ret::default()
            });
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            let this = phantom(e);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 2);
            e.mem.set_u16(array + 0xe, 4);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77 + case.word(0));
            args![this, array].to_vec()
        })
        .goes_by_address(&[0x0096_ae90, 0x0045_8620, 0x00a5_9af0])
        .goes_by_address(&[0x0062_4b10])
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkspringaction_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkspringaction_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BINARY_COPY_CINFO: u32 = 0x00c8_a800;

    const COPY_VECTOR: u32 = 0x004b_4db0;

    const DEFAULT_FLOATS: [u32; 2] = [0x0101_3974, 0x0101_e2bc];

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;

    #[test]
    fn bhk_spring_action_create_cinfo() {
        Diff::new(entry!(0x00cc_2f90, bhkspringaction_service::bhk_spring_action_create_cinfo(Ptr, Ptr) -> u32))
            .goes_by_address(&[0x00cc_2f40, 0x00cc_2b60])
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.set_global(DEFAULT_FLOATS[0], 0.5f32);
                e.set_global(DEFAULT_FLOATS[1], 0.25f32);
                let base = e.mem.alloc(0x70);
                let block = base + 4;
                let log: Calls = Rc::default();
                record(e, POOL_ALLOCATE, block, &log);
                record(e, BINARY_COPY_CINFO, 0, &log);
                record(e, COPY_VECTOR, 0, &log);
                record(e, 0x00cc_2b60, 0, &log);
                let this = e.mem.alloc(0x10);
                let created = e.mem.alloc(4);
                match case.word(0) {
                    1 => e.mem.set_u32(this + 8, 0x3333),
                    2 => e.mem.set_u32(this + 0xc, 0x4444),
                    _ => {}
                }
                let word = e.tls() + 0x2b4;
                e.mem.set_u32(word, 0x77 + case.word(0));
                args![this, created].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkspringaction_shape_actions {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkspringaction_shape_actions;
    use engine_typed::havok::HAVOK;
    use std::rc::Rc;
    const BINARY_COPY_MEMBERS: u32 = 0x00c8_a850;

    const BINARY_LOAD_BINARY: u32 = 0x00c8_a7a0;

    const BINARY_SAVE_BINARY: u32 = 0x00c8_aac0;

    #[test]
    fn bhk_spring_action_copy_members() {
        Diff::new(entry!(
            0x00cc_2d20,
            bhkspringaction_shape_actions::bhk_spring_action_copy_members(Ptr, u32, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, BINARY_COPY_MEMBERS, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_00b4, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_00b4)]);
            let process_info = e.mem.alloc(0x20);
            for lane in 0..8 {
                e.mem.set_f32(info + 0x10 + 4 * lane, 1.0 + lane as f32);
            }
            e.mem.set_f32(info + 0x30, 5.0);

            e.mem.set_f32(process_info + 0x10, 1.0);
            args![this, 0x77u32 + case.word(0), process_info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_spring_action_load_binary() {
        Diff::new(entry!(
            0x00cc_2dc0,
            bhkspringaction_shape_actions::bhk_spring_action_load_binary(Ptr, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, BINARY_LOAD_BINARY, 0, &log);
            record(e, BINARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for index in 0..11 {
                e.mem.set_u32(info + 0x10 + 4 * index, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            e.mem.set_u32(info + 0x3c, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1 - case.word(0) as u8);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkstream_shape_actions {
    use super::{ret, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkstream_shape_actions;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn scripted_stream(e: &mut Engine, reads: Vec<Vec<u8>>, log: &Calls) -> (u32, u32, Written) {
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(io + 8, READER);
        e.mem.set_u32(io + 0xc, WRITER);
        let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(reads)));
        let reader_log = Rc::clone(log);
        e.register_double(READER, move |e, a| {
            reader_log.borrow_mut().push((READER, a.to_vec()));
            let chunk = queue.borrow_mut().pop_front().expect("unexpected read");
            assert_eq!(chunk.len() as u32, a[2]);
            e.mem.write(a[1], &chunk);
            ret(a[2])
        });
        let written = Written::default();
        let sink = Rc::clone(&written);
        let writer_log = Rc::clone(log);
        e.register_double(WRITER, move |e, a| {
            writer_log.borrow_mut().push((WRITER, a.to_vec()));
            sink.borrow_mut().push(e.mem.bytes(a[1], a[2]));
            ret(a[2])
        });
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u8(stream + 0x1e4, 1);
        e.mem.set_u8(stream + 0x1e5, 1);
        (stream, io, written)
    }

    const READER: u32 = 0x0900_0008;

    const WRITER: u32 = 0x0900_000c;

    type Written = Rc<RefCell<Vec<Vec<u8>>>>;

    #[test]
    fn writes_ten_words_skipping_the_fourth() {
        Diff::new(entry!(
            0x00cf_09a0,
            bhkstream_shape_actions::writes_ten_words_skipping_the_fourth(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Calls = Rc::default();
            let (stream, _io, _written) = scripted_stream(e, vec![], &log);
            let data = e.mem.alloc(0x30);
            for index in 0..12 {
                e.mem
                    .set_u32(data + 4 * index, 0x100 + index + case.word(0));
            }
            args![stream, data].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_stream_save_binary() {
        Diff::new(
            entry!(0x00cf_0cf0, bhkstream_shape_actions::bhk_stream_save_binary(u32, Ptr) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Calls = Rc::default();
            let (stream, _io, _written) = scripted_stream(e, vec![], &log);
            let data = e.mem.alloc(0x40);
            for index in 0..8 {
                e.mem.set_u32(data + 4 * index, 0x200 + index);
            }
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 2 - case.word(0));
            args![stream, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_stream_save_binary_ov2() {
        Diff::new(entry!(0x00cf_0dc0, bhkstream_shape_actions::bhk_stream_save_binary_ov2(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let log: Calls = Rc::default();
                let (stream, _io, _written) = scripted_stream(e, vec![], &log);
                let object=e.mem.alloc(0x28); e.mem.set_u32(object+0x20,object); e.mem.set_u32(object+0x24,4); args![stream, if case.word(0)==0{0}else{object}].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_stream_save_binary_ov3() {
        Diff::new(entry!(0x00cf_0e90, bhkstream_shape_actions::bhk_stream_save_binary_ov3(u32, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let log: Calls = Rc::default();
                let (stream, _, _written) = scripted_stream(e, vec![], &log);
                let data = e.mem.alloc(0x10);
                e.mem.set_u32(data, 0x0102_0304);
                e.mem.set_u32(data + 4, 0x0a0b_0c0d);
                let array = e.mem.alloc(0x10);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 4, 2-case.word(0));
                args![stream, array].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkshape_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkshape_state;
    const COPY_VERTEX: u32 = 0x0045_8620;

    const CREATE_NORMALS: u32 = 0x00a6_69f0;

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    const INTERN_STRING: u32 = 0x00a5_b690;

    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

    const PREPARE_DEBUG_GEOM: u32 = 0x00c8_11f0;

    const SCOPE_WORD: u32 = 0x2b4;

    const SET_INTERNED_NAME: u32 = 0x00a5_b950;

    const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;

    fn geometry(e: &mut Engine) -> u32 {
        let vertices = e.mem.alloc(0x30);
        for n in 0..3u32 {
            e.mem.set_f32(vertices + 16 * n, (n + 1) as f32);
            e.mem.set_f32(vertices + 16 * n + 4, 10.0);
            e.mem.set_f32(vertices + 16 * n + 8, 20.0);
        }
        let triangles = e.mem.alloc(0x20);
        for (n, indices) in [[0u32, 1, 2], [2, 1, 0x1_0003]].into_iter().enumerate() {
            for (corner, index) in indices.into_iter().enumerate() {
                e.mem
                    .set_u32(triangles + 16 * n as u32 + 4 * corner as u32, index);
            }
        }
        let geometry = e.mem.alloc(0x20);
        e.mem.set_u32(geometry, vertices);
        e.mem.set_u32(geometry + 4, 3);
        e.mem.set_u32(geometry + 0xc, triangles);
        e.mem.set_u32(geometry + 0x10, 2);
        geometry
    }

    #[test]
    fn bhk_shape_build_display_from_hk_geometry() {
        Diff::new(entry!(
            0x00c8_4fa0,
            bhkshape_state::bhk_shape_build_display_from_hk_geometry(Ptr, u32, Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_11f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register_double(MEMORY_ALLOCATE, |e, a| {
                let thread = e.tls();
                assert_eq!(e.mem.u32(thread + SCOPE_WORD), 0x10);
                e.mem.alloc(a[1]).into_ret()
            });
            e.register(COPY_VERTEX, |e, a| {
                for word in 0..3 {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            e.register(HEAP_ALLOCATE, |e, _| e.mem.alloc(0xc4).into_ret());
            e.register(TRI_SHAPE_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0xb8, 0x7777);
                a[0].into_ret()
            });
            e.register(INTERN_STRING, |_, _| 0x5000_0100u32.into_ret());
            e.register(SET_INTERNED_NAME, |_, _| Ret::default());
            e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());
            e.register(CREATE_NORMALS, |_, _| Ret::default());
            e.register(PREPARE_DEBUG_GEOM, |_, _| Ret::default());

            let geometry = geometry(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, 0xffff_ffe9);
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            args![this, 0x1111u32, geometry, 0x3333u32 + case.word(0), 0u32].to_vec()
        })
        .goes_by_address(&[0x0045_8620, 0x00aa_13e0, 0x00a6_69f0])
        .run()
        .assert_same();
    }
}
mod bhkspringaction_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkspringaction_state;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BINARY_LOAD_BINARY: u32 = 0x00c8_a7a0;

    const BINARY_SAVE_BINARY: u32 = 0x00c8_aac0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
    }

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn bhk_spring_action_save_binary() {
        Diff::new(entry!(
            0x00cc_2e50,
            bhkspringaction_state::bhk_spring_action_save_binary(Ptr, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, BINARY_LOAD_BINARY, 0, &log);
            record(e, BINARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for index in 0..11 {
                e.mem.set_u32(info + 0x10 + 4 * index, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            e.mem.set_u32(info + 0x3c, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            e.call(0x00cc_2dc0, &args![this, stream]);
            assert_eq!(e.mem.u32(info + 0x10), 0x0102_0304);
            assert_eq!(calls_to(&log, BINARY_LOAD_BINARY), [[this, stream]]);

            e.mem.set_u8(stream + 0x1e5, 0);
            e.call(0x00cc_2dc0, &args![this, stream]);
            for index in 0..11 {
                assert_eq!(e.mem.u32(info + 0x10 + 4 * index), 0x0403_0201);
            }
            assert_eq!(e.mem.u32(info + 0xc), 0x0102_0304);
            assert_eq!(e.mem.u32(info + 0x3c), 0x0102_0304);

            e.mem.set_u8(stream + 0x1e4, case.word(0) as u8);
            let expected = if case.word(0) == 0 {
                0x0102_0304
            } else {
                0x0403_0201
            };
            e.register_double(BINARY_SAVE_BINARY, move |e, _| {
                assert_eq!(e.mem.u32(info + 0x38), expected);
                Ret::default()
            });
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkspringdamperconstraintmotor_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkspringdamperconstraintmotor_state;
    use engine_typed::havok::shape_queries_and_streams::BhkSpringDamperConstraintMotor;
    const BASE_READ: u32 = 0x00d8_6100;

    const READ_FILE: u32 = 0x7000_0008;

    fn stream_fixture(e: &mut Engine) -> (u32, u32) {
        let stream = e.mem.alloc(0x260);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, READ_FILE);
        e.mem.set_u32(io + 0xc, WRITE_FILE);
        (stream, io)
    }

    const WRITE_FILE: u32 = 0x7000_000c;

    const BASE_WRITE: u32 = 0x00d8_6160;

    #[test]
    fn reads_the_two_words_through_the_input_object() {
        Diff::new(entry!(
            0x00cf_4600,
            bhkspringdamperconstraintmotor_state::reads_the_two_words_through_the_input_object(
                Ptr<BhkSpringDamperConstraintMotor>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00d8_6100])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(BASE_READ, |_, _| Ret::default());
            let mut reads_so_far = case.word(0);
            e.register_double(READ_FILE, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 4);
                reads_so_far += 1;
                e.mem.set_u32(a[1], 0x1000 + reads_so_far);
                4u32.into_ret()
            });
            let (stream, _io) = stream_fixture(e);
            let this = e.new_object::<BhkSpringDamperConstraintMotor>();
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn writes_the_two_words_through_the_output_object() {
        Diff::new(entry!(0x00cf_4670, bhkspringdamperconstraintmotor_state::writes_the_two_words_through_the_output_object(Ptr<BhkSpringDamperConstraintMotor>, Ptr)))

            .goes_by_address(&[0x00d8_6160]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(BASE_WRITE, |_, _| Ret::default());
                let mut writes_so_far = 0u32;
                e.register_double(WRITE_FILE, move |e, a| {
                    assert_eq!(e.mem.u32(a[3]), 4);
                    writes_so_far += 1;

                    (if writes_so_far == 2 { 2u32 } else { 4 }).into_ret()
                });
                let (stream, _io) = stream_fixture(e);
                let this = e.new_object::<BhkSpringDamperConstraintMotor>();
                e.set(this, BhkSpringDamperConstraintMotor::firstWord, 11);
                e.set(this, BhkSpringDamperConstraintMotor::secondWord, 22+case.word(0));
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkstiffspringconstraint_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::shape_queries_and_streams::bhkstiffspringconstraint_state;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;

    const DATA_CONSTRUCT: u32 = 0x00cb_9090;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    #[test]
    fn hk_stiff_spring_constraint_cinfo_clone_data() {
        Diff::new(entry!(
            0x00cc_59c0,
            bhkstiffspringconstraint_state::hk_stiff_spring_constraint_cinfo_clone_data(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d4_f0f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);

            e.map(0x0100_0000, 0x0030_0000);
            let log: Calls = Rc::default();
            record(e, CINFO_CLONE_DATA, 0, &log);
            let built = e.mem.alloc(0x50);
            e.register_double(DATA_CONSTRUCT, move |_, a| {
                assert_eq!(a[0], block);
                ret(built)
            });
            let data = e.mem.alloc(0x50);
            for lane in 0..8 {
                e.mem.set_f32(data + 0x20 + 4 * lane, 1.0 + lane as f32);
            }

            e.mem.set_u32(data + 0x44, 0x7fa0_0000);
            let cinfo = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo + 4, data);
            let info = e.mem.alloc(0x20);
            e.mem.set_f32(info + 0x10, 1.0 + case.word(0) as f32);
            args![cinfo, 0u32, info].to_vec()
        })
        .goes_by_address(&[0x00c8_a1b0])
        .run()
        .assert_same();
    }
}
use engine_core::prelude::*;
use std::{cell::RefCell, rc::Rc};
type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
    let log = Rc::clone(log);
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        ret(eax)
    });
}
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x400);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    object
}
