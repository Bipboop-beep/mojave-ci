//! Differential fixtures for Havok animation and ragdoll.
use engine as _;
mod hkaragdollutils_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollutils_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SINK: u32 = 0x0126_8360;

    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;

    const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;

    const TEXT_BUILDER_APPEND_STRING_PTR: u32 = 0x00cc_05a0;

    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    fn constraint(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT + kind);
        let data = e.mem.alloc(0x100);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0xc, data);
        constraint
    }

    fn install_text(e: &mut Engine) -> u32 {
        for address in [
            TEXT_BUILDER_CONSTRUCT,
            TEXT_BUILDER_APPEND,
            TEXT_BUILDER_APPEND_INT,
            TEXT_BUILDER_APPEND_STRING_PTR,
            TEXT_BUILDER_DESTRUCT,
        ] {
            answer_this(e, address);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, SINK_REPORT);
        e.mem.set_u32(vtable + 0x10, SINK_SET_ENABLED);
        e.mem.set_u32(vtable + 0x14, SINK_IS_ENABLED);
        let sink = e.mem.alloc(0x10);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(SINK, sink);
        answer(e, SINK_REPORT, 0);
        answer(e, SINK_SET_ENABLED, 0);
        e.register_double(SINK_IS_ENABLED, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret::default()
        });
        sink
    }

    fn install_types(e: &mut Engine) {
        for kind in 0..=10 {
            answer(e, TYPE_SLOT + kind, kind);
        }
    }

    const SINK_IS_ENABLED: u32 = 0x0900_2014;

    const SINK_REPORT: u32 = 0x0900_200c;

    const SINK_SET_ENABLED: u32 = 0x0900_2010;

    const TYPE_SLOT: u32 = 0x0900_1000;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn answer_this(e: &mut Engine, address: u32) {
        e.register_double(address, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
    }

    fn data_of(e: &Engine, constraint: u32) -> u32 {
        e.mem.u32(constraint + 0xc)
    }

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    fn list(e: &mut Engine, items: &[u32]) -> u32 {
        array(e, items, items.len() as u32, 0)
    }

    fn record_inverse_pos(e: &mut Engine) -> crate::Observations<(Vec<u32>, Vec<u32>)> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(SET_TRANSFORMED_INVERSE_POS, move |e, a| {
            let position = words(e, a[2], 4);
            sink.borrow_mut().push((a.to_vec(), position));
            Ret::default()
        });
        log
    }

    fn array(e: &mut Engine, items: &[u32], capacity_word: u32, room: u32) -> u32 {
        let data = e.mem.alloc(4 * room.max(items.len() as u32).max(1));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        let header = e.mem.alloc(12);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, items.len() as u32);
        e.mem.set_u32(header + 8, capacity_word);
        header
    }

    fn words(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count)
            .map(|word| e.mem.u32(address + 4 * word))
            .collect()
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const RAGDOLL_INSTANCE_CONSTRUCT: u32 = 0x00ce_2510;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const ALLOCATE_SLOT: u32 = 0x0900_3004;

    fn instance_setup(e: &mut Engine) -> (u32, Built) {
        install_text(e);
        let (router, _) = install_arrays(e);
        e.register_double(STR_CMP, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });
        let built: Built = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&built);
        e.register_double(RAGDOLL_INSTANCE_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((
                a[3],
                contents(e, a[1]),
                contents(e, a[2]),
                contents(e, a[4]),
            ));
            Ret {
                eax: 0x7777,
                ..Ret::default()
            }
        });
        (router, built)
    }

    fn link(e: &mut Engine, first: u32, second: u32) -> u32 {
        let link = e.mem.alloc(0x20);
        e.mem.set_u32(link + 0x14, first);
        e.mem.set_u32(link + 0x18, second);
        link
    }

    fn make_skeleton(e: &mut Engine, names: &[Option<&[u8]>], parents: &[u16]) -> u32 {
        let skeleton = e.mem.alloc(0x50);
        e.mem.set_u32(skeleton + 0x1c, names.len() as u32);
        let bones = e.mem.alloc(8 * names.len() as u32);
        for (index, name) in names.iter().enumerate() {
            if let Some(name) = name {
                let at = text(e, name);
                e.mem.set_u32(bones + 8 * index as u32, at);
            }
        }
        e.mem.set_u32(skeleton + 0x18, bones);
        let table = e.mem.alloc(2 * parents.len() as u32);
        for (index, parent) in parents.iter().enumerate() {
            e.mem.set_u16(table + 2 * index as u32, *parent);
        }
        e.mem.set_u32(skeleton + 0xc, table);
        skeleton
    }

    fn rigid_body(e: &mut Engine, name: Option<&[u8]>) -> u32 {
        let body = e.mem.alloc(0x200);
        if let Some(name) = name {
            let at = text(e, name);
            e.mem.set_u32(body + 0x74, at);
        }
        body
    }

    type Built = crate::Observations<(u32, Vec<u32>, Vec<u32>, Vec<u32>)>;

    fn contents(e: &Engine, header: u32) -> Vec<u32> {
        words(e, e.mem.u32(header), e.mem.u32(header + 4))
    }

    fn install_arrays(e: &mut Engine) -> (u32, u32) {
        let (router, allocator) = install_router(e);
        e.register_double(BUFFER_SLOT, |e, a| {
            let requested = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], requested + 4);
            Ret {
                eax: e.mem.alloc(requested + 4),
                ..Ret::default()
            }
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let buffer = e.mem.alloc(0x40);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 16);
            Ret::default()
        });
        (router, allocator)
    }

    fn text(e: &mut Engine, value: &[u8]) -> u32 {
        let at = e.mem.alloc(value.len() as u32 + 1);
        e.mem.set_cstr(at, value);
        at
    }

    const BUFFER_SLOT: u32 = 0x0900_300c;

    fn install_router(e: &mut Engine) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0xc, BUFFER_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        let stack = e.mem.alloc(0x1000);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        answer(e, FREE_SLOT, 0);
        (router, allocator)
    }

    const FREE_SLOT: u32 = 0x0900_3010;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn an_unsupported_constraint_type_is_reported_when_asked() {
        Diff::new(entry!(0x00ce_9ba0, hkaragdollutils_agent::an_unsupported_constraint_type_is_reported_when_asked(Ptr, u8) -> bool)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        let kind = [3, 4, 5, 9][case.word(0) as usize];
            let c = constraint(e, kind);
args![c, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_pivots_sit_at_a_type_dependent_offset_of_the_data() {
        Diff::new(entry!(0x00ce_9c40, hkaragdollutils_agent::the_pivots_sit_at_a_type_dependent_offset_of_the_data(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        let (kind, _first, _second) = [
            (0u32, Some(0x20u32), Some(0x30u32)),
            (1, Some(0x50), Some(0x90)),
            (2, Some(0x50), Some(0x90)),
            (6, Some(0x50), Some(0x90)),
            (7, Some(0x50), Some(0x90)),
            (8, Some(0x20), Some(0x20)),
            (3, None, None),
            (9, None, None),
        ][case.word(0) as usize];
            let c = constraint(e, kind);
            let _data = data_of(e, c);
args![c].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_pivots_sit_at_a_type_dependent_offset_of_the_data_ov2() {
        Diff::new(entry!(0x00ce_9cf0, hkaragdollutils_agent::the_pivots_sit_at_a_type_dependent_offset_of_the_data_ov2(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        let (kind, _first, _second) = [
            (0u32, Some(0x20u32), Some(0x30u32)),
            (1, Some(0x50), Some(0x90)),
            (2, Some(0x50), Some(0x90)),
            (6, Some(0x50), Some(0x90)),
            (7, Some(0x50), Some(0x90)),
            (8, Some(0x20), Some(0x20)),
            (3, None, None),
            (9, None, None),
        ][case.word(0) as usize];
            let c = constraint(e, kind);
            let _data = data_of(e, c);

args![c].to_vec()
}).run().assert_same();
    }

    #[test]
    fn aligning_a_constraint_clears_pivot_a_and_moves_pivot_b_into_the_second_bodys_space() {
        Diff::new(entry!(0x00ce_9e90, hkaragdollutils_agent::aligning_a_constraint_clears_pivot_a_and_moves_pivot_b_into_the_second_bodys_space(Ptr) -> u32)).goes_by_address(&[0x00ce_9ba0,0x00ce_9c40,0x00ce_9cf0,0x00c7_f690]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        let _log = record_inverse_pos(e);
        let c = constraint(e, 0);
        let (body_a, body_b) = (e.mem.alloc(0x200), e.mem.alloc(0x200));
        e.mem.set_u32(c + 0x14, body_a);
        e.mem.set_u32(c + 0x18, body_b);
        store_vec(e, body_a + 0x120, [1.0+case.word(0) as f32, 2.0, 3.0, 4.0]);
        let data = data_of(e, c);
        store_vec(e, data + 0x20, [9.0, 9.0, 9.0, 9.0]);
        let constraints = list(e, &[c]);
args![constraints].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_ragdoll_utils_create_ragdoll_instance_from_skeleton() {
        Diff::new(entry!(0x00ce_a810, hkaragdollutils_agent::hka_ragdoll_utils_create_ragdoll_instance_from_skeleton(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00cb_0fa0,0x00ce_2510]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        let (router, _built) = instance_setup(e);
        let block = e.mem.alloc(0x40);
        answer(e, ALLOCATE_SLOT, block);
        let _before = e.mem.u32(router);
        let names: [&[u8]; 3] = [b"root", b"spine", b"head"];
        let skeleton = make_skeleton(e, &names.map(Some), &[0xffff, 0, 1]);
        let bodies_list: Vec<u32> = names
            .iter()
            .map(|name| rigid_body(e, Some(*name)))
            .collect();
        let c1 = link(e, bodies_list[1], bodies_list[0]);
        let c2 = link(e, bodies_list[2], bodies_list[1]);
        let bodies = list(e, &bodies_list);
        let constraints = list(e, &if case.word(0)==0{[c1,c2]}else{[c2,c1]});
args![skeleton, bodies, constraints].to_vec()
}).run().assert_same();
    }
}
mod hkarraystreamwriter_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkarraystreamwriter_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00ec_61c0;

    const ALLOCATED_SIZE: u32 = 0x77;

    const ALLOCATE_SLOT: u32 = 0x0900_0021;

    const FREE_ARRAY_SLOT: u32 = 0x0900_0023;

    const FREE_BLOCK_SLOT: u32 = 0x0900_0022;

    type Log = Rc<RefCell<Vec<(u32, Words)>>>;

    fn counting_track(e: &mut Engine) -> u32 {
        track(
            e,
            8,
            5,
            &[(0..8).collect(), (8..16).collect(), (16..21).collect()],
            4,
        )
    }

    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let used = e.mem.u32(array + 4) * element;
        let fresh = e.mem.alloc(capacity * element);
        let kept = e.mem.bytes(old, used);
        e.mem.write(fresh, &kept);
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
    }

    type Words = Vec<u32>;

    fn track(e: &mut Engine, block_size: u32, fill: u32, blocks: &[Vec<u8>], capacity: u32) -> u32 {
        let t = e.mem.alloc(0x14);
        let array = e.mem.alloc(4 * capacity);
        for (index, contents) in blocks.iter().enumerate() {
            let block = e.mem.alloc(block_size);
            e.mem.write(block, contents);
            e.mem.set_u32(array + 4 * index as u32, block);
        }
        e.mem.set_u32(t, block_size);
        e.mem.set_u32(t + 4, fill);
        e.mem.set_u32(t + 8, array);
        e.mem.set_u32(t + 0xc, blocks.len() as u32);
        e.mem.set_u32(t + 0x10, capacity);
        t
    }

    fn block_of(e: &Engine, track: u32, index: u32) -> u32 {
        e.mem.u32(e.mem.u32(track + 8) + 4 * index)
    }

    #[test]
    fn memory_track_read() {
        Diff::new(entry!(
            0x00d4_6660,
            hkarraystreamwriter_dispatch::memory_track_read(Ptr, u32, i32, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                l.borrow_mut().push((4, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                l.borrow_mut().push((8, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_SET, move |e, a| {
                l.borrow_mut().push((MEM_SET, a.to_vec()));
                for offset in 0..a[2] {
                    e.mem.set_u8(a[0] + offset, a[1] as u8);
                }
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                regrow(e, a[1], doubled, a[2]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                Ret {
                    eax: ALLOCATED_SIZE,
                    ..Ret::default()
                }
            });
            let (_log, _) = (log, allocator);
            let t = counting_track(e);
            let dest = e.mem.alloc(32);
            args![t, dest, 10i32, 6i32 - case.word(0) as i32].to_vec()
        })
        .goes_by_address(&[0x00cb_1260])
        .run()
        .assert_same();
    }

    #[test]
    fn memory_track_write() {
        Diff::new(entry!(
            0x00d4_67c0,
            hkarraystreamwriter_dispatch::memory_track_write(Ptr, u32, i32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                l.borrow_mut().push((4, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                l.borrow_mut().push((8, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_SET, move |e, a| {
                l.borrow_mut().push((MEM_SET, a.to_vec()));
                for offset in 0..a[2] {
                    e.mem.set_u8(a[0] + offset, a[1] as u8);
                }
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                regrow(e, a[1], doubled, a[2]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                Ret {
                    eax: ALLOCATED_SIZE,
                    ..Ret::default()
                }
            });

            let t = track(e, 8, 5, &[vec![0xa0; 8]], 1);
            let source = e.mem.alloc(32);
            let contents: Vec<u8> = (1..=20).collect();
            e.mem.write(source, &contents);
            args![t, source, 20i32 - case.word(0) as i32].to_vec()
        })
        .goes_by_address(&[0x00cb_1260])
        .run()
        .assert_same();
    }

    #[test]
    fn memory_track_clear() {
        Diff::new(entry!(
            0x00d4_69e0,
            hkarraystreamwriter_dispatch::memory_track_clear(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                l.borrow_mut().push((4, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                l.borrow_mut().push((8, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_SET, move |e, a| {
                l.borrow_mut().push((MEM_SET, a.to_vec()));
                for offset in 0..a[2] {
                    e.mem.set_u8(a[0] + offset, a[1] as u8);
                }
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                regrow(e, a[1], doubled, a[2]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                Ret {
                    eax: ALLOCATED_SIZE,
                    ..Ret::default()
                }
            });
            let (_log, _) = (log, allocator);
            let t = counting_track(e);
            let _blocks: Vec<u32> = (0..3).map(|index| block_of(e, t, index)).collect();
            let _array = e.mem.u32(t + 8);
            e.mem.set_u32(t + 12, 3 - case.word(0));
            args![t].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkaskeletonmapperutils_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaskeletonmapperutils_dispatch;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const CHAIN_TOLERANCE: u32 = 0x0107_18c0;

    pub(crate) const CONJUGATE_MASK: u32 = 0x010c_4c00;

    const FLOAT_ONE: u32 = 0x0101_2068;

    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    pub(crate) const ROTATION_BIAS: u32 = 0x010c_71e0;

    pub(crate) const XYZ_MASK: u32 = 0x010c_4c10;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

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

    const MAPPING_IS_VALID: u32 = 0x00ce_50e0;

    pub(crate) const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const QUATERNION_SET_MUL_2: u32 = 0x00c7_4ac0;

    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;

    const REPORT_SINK: u32 = 0x0126_8360;

    fn install_quaternion_doubles(e: &mut Engine) {
        e.register(QUATERNION_SET_MUL, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
        e.register(QUATERNION_SET_MUL_2, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
    }

    fn install_report(e: &mut Engine) {
        for address in [
            REPORT_BUILDER_CONSTRUCT,
            REPORT_BUILDER_TEXT,
            REPORT_BUILDER_DESTRUCT,
            SINK_SLOT,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SINK_SLOT);
        let sink = e.mem.alloc(0x10);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
    }

    fn install_validity(e: &mut Engine, valid: bool) {
        if valid {
            e.register(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        } else {
            e.register(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 0);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        }
    }

    fn two_transforms(e: &mut Engine) -> (u32, u32, u32) {
        let a = e.mem.alloc(0x30);
        let b = e.mem.alloc(0x30);
        let out = e.mem.alloc(0x30);
        for at in [a, b] {
            store_bits(e, at + 0x10, [0, 0, 0, 0x3f80_0000]);
        }
        store_vec(e, a, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, a + 0x20, [2.0, 4.0, 8.0, 1.0]);
        store_vec(e, b, [5.0, 6.0, 7.0, 0.0]);
        store_vec(e, b + 0x20, [1.0; 4]);
        (a, b, out)
    }

    const SINK_SLOT: u32 = 0x0900_00c0;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    fn make_skeleton(e: &mut Engine, parents: &[i16]) -> u32 {
        let data = e.mem.alloc(2 * parents.len() as u32);
        for (index, parent) in parents.iter().enumerate() {
            e.mem.set_i16(data + 2 * index as u32, *parent);
        }
        let skeleton = e.mem.alloc(0x10);
        e.mem.set_u32(skeleton + 0xc, data);
        skeleton
    }

    fn set_bone(e: &mut Engine, bones: u32, index: u32, translation: Vec4, rotation: Vec4) {
        store_vec(e, bones + 0x30 * index, translation);
        store_vec(e, bones + 0x30 * index + 0x10, rotation);
        store_vec(e, bones + 0x30 * index + 0x20, [1.0; 4]);
    }

    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn hka_skeleton_mapper_utils_compute_mapping_transform() {
        Diff::new(entry!(
            0x00ce_5a70,
            hkaskeletonmapperutils_dispatch::hka_skeleton_mapper_utils_compute_mapping_transform(
                u32, Ptr, Ptr, Ptr, f32, f32
            )
        ))
        .goes_by_address(&[0x00c6_6320, 0x00ce_50e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_vec(e, ONES, [1.0; 4]);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);

            install_report(e);
            install_validity(e, true);
            install_quaternion_doubles(e);
            let (a, b, out) = two_transforms(e);
            args![0u32, a, b, out, 1.0e-5f32 + case.word(0) as f32, 1.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sums_the_chain_up_to_the_stop_bone() {
        Diff::new(entry!(
            0x00ce_5e60,
            hkaskeletonmapperutils_dispatch::sums_the_chain_up_to_the_stop_bone(
                Ptr, Ptr, i16, i16, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_vec(e, ONES, [1.0; 4]);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);

            let skeleton = make_skeleton(e, &[-1, 0, 1]);
            let bones = e.mem.alloc(0x90);
            let identity = [0.0, 0.0, 0.0, 1.0];
            set_bone(e, bones, 0, [9.0, 9.0, 9.0, 0.0], identity);
            set_bone(e, bones, 1, [0.0, 2.0, 0.0, 0.0], identity);
            set_bone(e, bones, 2, [1.0, 0.0, 0.0, 0.0], identity);
            let length = e.mem.alloc(4);
            let vector = e.mem.alloc(0x10);
            e.mem.set_f32(length, 5.0);
            store_vec(e, vector, [8.0; 4]);
            args![skeleton, bones, case.word(0) as i16, 2i16, length, vector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_utils_params_params() {
        Diff::new(entry!(0x00ce_9580, hkaskeletonmapperutils_dispatch::hka_skeleton_mapper_utils_params_params(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
                e.mem.set_f32(FLOAT_ONE, 1.0);
                store_vec(e, ROTATION_BIAS, [-0.5; 4]);
                store_vec(e, ONES, [1.0; 4]);
                store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
                store_bits(
                    e,
                    CONJUGATE_MASK,
                    [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
                );
                store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
                e.mem.set_f32(ZERO_F32, 0.0);
                e.mem.set_f32(HALF_F32, 0.5);
                e.mem.set_f32(THREE_F32, 3.0);
                e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);

                let router_block = e.mem.alloc(0x20);
                e.mem.set_u32(router_block + 0x10, 0x00a1_1000);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router_block,
                    ..Ret::default()
                });
                e.register(ARRAY_RESERVE, |e, a| {
                    let data = e.mem.alloc(8 * a[2]);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let source = e.mem.alloc(0x54);
                for word in 0..0x15 {
                    e.mem.set_u32(source + 4 * word, 0x100 + word);
                }
                e.mem.set_u32(source + 0xc, 0x7f80_0001);
                e.mem.set_u32(source + 0x10, 0x3fc0_0000);
                e.mem.set_u8(source + 0x38, 1);
                e.mem.set_u8(source + 0x39, 2);

                let first = e.mem.alloc(16);
                let third = e.mem.alloc(8);
                for (index, value) in [11u32, 12, 13, 14].into_iter().enumerate() {
                    e.mem.set_u32(first + 4 * index as u32, value);
                }
                e.mem.set_u32(third, 31);
                e.mem.set_u32(third + 4, 32);
                e.mem.set_u32(source + 0x14, first);
                e.mem.set_u32(source + 0x18, 2);
                e.mem.set_u32(source + 0x1c, 2);
                e.mem.set_u32(source + 0x20, 0);
                e.mem.set_u32(source + 0x24, 0);
                e.mem.set_u32(source + 0x28, 0x8000_0000);
                e.mem.set_u32(source + 0x2c, third);
                e.mem.set_u32(source + 0x30, 1-case.word(0));
                e.mem.set_u32(source + 0x34, 1);
                let this = e.mem.alloc(0x54);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkaprocessflyingcolors_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaprocessflyingcolors_geometry;
    #[test]
    fn hka_process_flying_colors() {
        Diff::new(entry!(0x00e6_3c60, hkaprocessflyingcolors_geometry::hka_process_flying_colors(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000); e.register_double(0x00cb_1750, |_, _| Ret::default()); e.register_double(0x00e2_9910, |_, _| Ret::default()); let valid = e.mem.alloc(4);
        e.mem.set_u8(valid, 0xee+case.word(0) as u8);
args![valid].to_vec()
}).goes_by_address(&[0x00e2_9910]).goes_by_address(&[0x00cb_1750])
.run().assert_same();
    }
}
mod hkaposematchingutility_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaposematchingutility_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUATERNION_FROM_MATRIX: u32 = 0x00cb_26e0;

    const SCALE_FILL: u32 = 0x0101_2068;

    const SIGN_BITS_XYZ: u32 = 0x010c_4c00;

    const WORST_DISTANCE: u32 = 0x0104_da48;

    const ALLOCATOR: u32 = 0x00a1_10c0;

    const NEG_HALF_LANES: u32 = 0x010c_71e0;

    fn put_points(e: &mut Engine, points: &[Vec4]) -> u32 {
        let base = e.mem.alloc(0x30 * points.len() as u32);
        for (k, point) in points.iter().enumerate() {
            store_vec(e, base + 0x30 * k as u32, *point);
        }
        base
    }

    fn utility(e: &mut Engine, indices: [i16; 3], reference: Vec4) -> u32 {
        let this = e.mem.alloc(0x40);
        for (k, index) in indices.into_iter().enumerate() {
            e.mem.set_i16(this + 0x20 + 2 * k as u32, index);
        }
        store_vec(e, this + 0x10, reference);
        this
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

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

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    fn twist_doubles(e: &mut Engine) -> Rc<RefCell<Vec<Vec4>>> {
        let rows: Rc<RefCell<Vec<Vec4>>> = Rc::default();
        let r = Rc::clone(&rows);
        e.register_double(QUATERNION_FROM_MATRIX, move |e, a| {
            r.borrow_mut()
                .extend((0..3).map(|k| load_vec(e, a[1] + 0x10 * k)));
            store_vec(e, a[0], [0.1, 0.2, 0.3, 0.9]);
            Ret::default()
        });
        let r = Rc::clone(&rows);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
            r.borrow_mut().push(p);
            store_vec(e, a[0], add4(p, q));
            Ret::default()
        });
        rows
    }

    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    const COMPUTE_ORIENTATION: u32 = 0x00ce_0d30;

    const REMOVE_TWIST: u32 = 0x00ce_0ff0;

    fn candidates(e: &mut Engine, log: &Log, vectors: &[Vec4]) -> u32 {
        let this = utility(e, [0, 1, 2], [0.25, 0.5, 0.75, 1.0]);
        let data = e.mem.alloc(0x20 * vectors.len() as u32);
        for (k, v) in vectors.iter().enumerate() {
            store_vec(e, data + 0x20 * k as u32, *v);
        }
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, vectors.len() as u32);
        let l = Rc::clone(log);
        e.register_double(COMPUTE_ORIENTATION, move |e, a| {
            l.borrow_mut().push((COMPUTE_ORIENTATION, vec![a[0], a[1]]));
            store_vec(e, a[2], [0.5; 4]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(REMOVE_TWIST, move |e, a| {
            l.borrow_mut().push((REMOVE_TWIST, vec![a[0]]));
            let q = load_vec(e, a[1]);
            store_vec(e, a[1], q.map(|lane| -lane));
            Ret::default()
        });
        this
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const DECOMPOSE_REST_AXIS: u32 = 0x00cb_2ca0;

    const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;

    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    fn bits(v: Vec4) -> Vec<u32> {
        v.iter().map(|lane| lane.to_bits()).collect()
    }

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    fn adder(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(COMPUTE_ORIENTATION, move |e, a| {
            l.borrow_mut().push((COMPUTE_ORIENTATION, vec![a[0], a[1]]));
            store_vec(e, a[2], [1.0, 2.0, 3.0, 4.0]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(REMOVE_TWIST, move |e, a| {
            l.borrow_mut().push((REMOVE_TWIST, vec![a[0]]));
            let q = load_vec(e, a[1]);
            store_vec(e, a[1], q.map(|lane| lane + 10.0));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2;
            let data = e.mem.alloc(capacity * a[2]);
            let old = e.mem.bytes(e.mem.u32(a[1]), e.mem.u32(a[1] + 4) * a[2]);
            e.mem.write(data, &old);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });
    }

    #[test]
    fn hka_pose_matching_utility_compute_orientation() {
        Diff::new(entry!(
            0x00ce_0d30,
            hkaposematchingutility_group::hka_pose_matching_utility_compute_orientation(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00cb_26e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
            e.mem.set_f32(SCALE_FILL, 0.5 + case.word(0) as f32);
            e.mem.set_f32(WORST_DISTANCE, 3.0e38);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let this = utility(e, [0, 1, 2], [0.0; 4]);
            let base = put_points(e, &[[0.0; 4], [2.0, 0.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0]]);
            let seen: Rc<RefCell<Vec<Vec4>>> = Rc::default();
            let s = Rc::clone(&seen);
            e.register_double(QUATERNION_FROM_MATRIX, move |e, a| {
                let rows = (0..3).map(|k| load_vec(e, a[1] + 0x10 * k));
                s.borrow_mut().extend(rows);
                store_vec(e, a[0], [7.0, 8.0, 9.0, 10.0]);
                Ret::default()
            });
            let out = e.mem.alloc(0x10);
            args![this, base, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_remove_twist() {
        Diff::new(entry!(
            0x00ce_0ff0,
            hkaposematchingutility_group::hk_remove_twist(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_26e0, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
            e.mem.set_f32(SCALE_FILL, 0.5);
            e.mem.set_f32(WORST_DISTANCE, 3.0e38);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let _rows = twist_doubles(e);
            let reference = e.mem.alloc(0x10);
            store_vec(e, reference, [0.1 + case.word(0) as f32, 0.2, 0.9, 0.3]);
            let quaternion = e.mem.alloc(0x10);
            store_vec(e, quaternion, [0.0, 0.0, 0.0, 1.0]);
            args![reference, quaternion].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_matching_utility_find_best_candidate_pose_index() {
        Diff::new(entry!(0x00ce_11f0, hkaposematchingutility_group::hka_pose_matching_utility_find_best_candidate_pose_index(Ptr, Ptr, Ptr) -> i32)).goes_by_address(&[0x00ce_0d30,0x00ce_0ff0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(0x0101_1d78, 0.0);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
        store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
        store_bits(
            e,
            SIGN_BITS_XYZ,
            [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
        );
        store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(SCALE_FILL, 0.5);
        e.mem.set_f32(WORST_DISTANCE, 3.0e38);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::default();
        let this = candidates(
            e,
            &log,
            &[
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 2.0, 0.0, 0.0],
                [-0.5, -0.5, -0.5, -0.5],
            ],
        );
        let best = e.mem.alloc(4);
args![this, 0x4000u32+case.word(0), best].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_pose_matching_utility_compute_reference_frame() {
        Diff::new(entry!(
            0x00ce_12a0,
            hkaposematchingutility_group::hka_pose_matching_utility_compute_reference_frame(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00ce_0d30, 0x00cb_2450])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
            e.mem.set_f32(SCALE_FILL, 0.5 + case.word(0) as f32);
            e.mem.set_f32(WORST_DISTANCE, 3.0e38);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let this = utility(e, [1, 0, 0], [0.1, 0.2, 0.3, 0.9]);
            let first = put_points(e, &[[0.0; 4], [1.0, 2.0, 3.0, 4.0]]);
            let second = put_points(e, &[[0.0; 4], [10.0, 20.0, 30.0, 40.0]]);
            let log = Rc::new(RefCell::new(Vec::new()));
            let l = Rc::clone(&log);
            e.register_double(COMPUTE_ORIENTATION, move |e, a| {
                l.borrow_mut().push((COMPUTE_ORIENTATION, vec![a[0], a[1]]));
                let q = if a[1] == first {
                    [1.0, 0.0, 0.0, 0.0]
                } else {
                    [0.0, 1.0, 0.0, 0.0]
                };
                store_vec(e, a[2], q);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_PRODUCT, move |e, a| {
                let mut seen = vec![a[0]];
                seen.extend(bits(load_vec(e, a[1])));
                seen.extend(bits(load_vec(e, a[2])));
                l.borrow_mut().push((QUATERNION_PRODUCT, seen));
                store_vec(e, a[0], [0.0, 0.0, 0.0, 1.0]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(DECOMPOSE_REST_AXIS, move |e, a| {
                let mut seen = vec![a[0], a[1]];
                seen.extend(bits(load_vec(e, a[2])));
                seen.extend(bits(load_vec(e, a[0])));
                l.borrow_mut().push((DECOMPOSE_REST_AXIS, seen));
                e.mem.set_f32(a[3], 0.75);
                store_vec(e, a[2], [9.0; 4]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(SET_AXIS_ANGLE, move |_, a| {
                l.borrow_mut().push((SET_AXIS_ANGLE, a.to_vec()));
                Ret::default()
            });
            let out1 = e.mem.alloc(0x30);
            let out2 = e.mem.alloc(0x30);
            args![this, first, second, out1, out2].to_vec()
        })
        .goes_by_address(&[0x00c7_4ac0, 0x00cb_2ca0])
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_matching_utility_add_candidate_pose() {
        Diff::new(entry!(0x00ce_1420, hkaposematchingutility_group::hka_pose_matching_utility_add_candidate_pose(Ptr, Ptr, u32, f32) -> i32)).goes_by_address(&[0x00ce_0d30,0x00ce_0ff0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(0x0101_1d78, 0.0);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
        store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
        store_bits(
            e,
            SIGN_BITS_XYZ,
            [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
        );
        store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(SCALE_FILL, 0.5);
        e.mem.set_f32(WORST_DISTANCE, 3.0e38);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::default();
        adder(e, &log);
        let list = utility(e, [0, 1, 2], [0.0; 4]);
        let storage = e.mem.alloc(0x80);
        e.mem.set_u32(list, storage);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 4);
args![list, 0x4000u32, 0x1234u32, 0.5f32+case.word(0) as f32*0.5].to_vec()
}).run().assert_same();
    }
}
mod hkaragdollutils_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollutils_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COLLAPSE_TRANSFORMS: u32 = 0x00d7_48d0;

    const HALF_NEGATIVE: u32 = 0x010c_71e0;

    const IDENTITY_ROTATION: u32 = 0x010c_71b0;

    const IS_APPROXIMATELY_EQUAL: u32 = 0x00ce_5120;

    const ONE: u32 = 0x0101_2068;

    const ONES: u32 = 0x010c_7170;

    const OPTIONS_INIT_FIRST: u32 = 0x00d7_33e0;

    const OPTIONS_INIT_SECOND: u32 = 0x00d7_3410;

    const PIVOT_THRESHOLD: u32 = 0x0109_59f4;

    const QS_TO_TRANSFORM: u32 = 0x00ce_50b0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_CENTER_OF_MASS_LOCAL: u32 = 0x00ca_85f0;

    const SET_FROM_TRANSFORM_NO_SCALE: u32 = 0x00ce_5070;

    const SET_TRANSFORM: u32 = 0x00ca_8890;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const SINK: u32 = 0x0126_8360;

    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;

    const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;

    const TEXT_BUILDER_APPEND_STRING_PTR: u32 = 0x00cc_05a0;

    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const TOLERANCE: u32 = 0x0101_7d00;

    const TRANSFORM_SHAPE_CONSTRUCT: u32 = 0x00cf_5990;

    const XYZ_MASK: u32 = 0x010c_4c10;

    const XYZ_SIGN_MASK: u32 = 0x010c_4c00;

    fn pivot_setup(e: &mut Engine, equal: u8, motion_type: u8) -> Pivot {
        install_vectors(e);
        install_text(e);
        let logs: Log = Rc::new(RefCell::new(Vec::new()));
        let compare = Rc::clone(&logs);
        e.register_double(IS_APPROXIMATELY_EQUAL, move |e, a| {
            e.mem.set_u8(a[1], equal);
            compare.borrow_mut().push(("equal", a.to_vec()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, |e, a| {
            store_vec(e, a[0], [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, a[0] + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, a[0] + 0x20, [2.0, 3.0, 4.0, 0.0]);
            Ret::default()
        });
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            store_vec(e, a[0], [7.0, 8.0, 9.0, 10.0]);
            Ret::default()
        });
        let conversions = Rc::clone(&logs);
        e.register_double(QS_TO_TRANSFORM, move |e, a| {
            let mut seen = words(e, a[0], 12);
            seen.push(a[1]);
            conversions.borrow_mut().push(("to_transform", seen));
            Ret::default()
        });
        install_router(e);
        let shape_block = e.mem.alloc(0x80);
        answer(e, ALLOCATE_SLOT, shape_block);
        let shapes = Rc::clone(&logs);
        e.register_double(TRANSFORM_SHAPE_CONSTRUCT, move |_, a| {
            shapes.borrow_mut().push(("shape", a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        for (name, address) in [
            ("remove", REMOVE_REFERENCE),
            ("first_options", OPTIONS_INIT_FIRST),
            ("second_options", OPTIONS_INIT_SECOND),
            ("collapse", COLLAPSE_TRANSFORMS),
            ("set_transform", SET_TRANSFORM),
            ("inverse_pos", SET_TRANSFORMED_INVERSE_POS),
            ("centre", SET_CENTER_OF_MASS_LOCAL),
            ("set_shape", SET_SHAPE_SLOT),
        ] {
            let log = Rc::clone(&logs);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        let body_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(body_vtable + 0xc, SET_SHAPE_SLOT);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(body, body_vtable);
        e.mem.set_u32(body + 0x10, 0x00ab_cdef);
        e.mem.set_u8(body + 0xe8, motion_type);
        store_vec(e, body + 0x140, [0.5, 1.5, 2.5, 3.5]);
        let transform = e.mem.alloc(0x40);
        store_vec(e, transform, [10.0, 20.0, 30.0, 0.0]);
        store_vec(e, transform + 0x10, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, transform + 0x20, [5.0, 6.0, 7.0, 1.0]);
        Pivot { body, transform }
    }

    const ALLOCATE_SLOT: u32 = 0x0900_3004;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    struct Pivot {
        body: u32,
        transform: u32,
    }

    const SET_SHAPE_SLOT: u32 = 0x0900_4000;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn install_router(e: &mut Engine) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0xc, BUFFER_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        let stack = e.mem.alloc(0x1000);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        answer(e, FREE_SLOT, 0);
        (router, allocator)
    }

    fn install_text(e: &mut Engine) -> u32 {
        for address in [
            TEXT_BUILDER_CONSTRUCT,
            TEXT_BUILDER_APPEND,
            TEXT_BUILDER_APPEND_INT,
            TEXT_BUILDER_APPEND_STRING_PTR,
            TEXT_BUILDER_DESTRUCT,
        ] {
            answer_this(e, address);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, SINK_REPORT);
        e.mem.set_u32(vtable + 0x10, SINK_SET_ENABLED);
        e.mem.set_u32(vtable + 0x14, SINK_IS_ENABLED);
        let sink = e.mem.alloc(0x10);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(SINK, sink);
        answer(e, SINK_REPORT, 0);
        answer(e, SINK_SET_ENABLED, 0);
        e.register_double(SINK_IS_ENABLED, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret::default()
        });
        sink
    }

    fn install_vectors(e: &mut Engine) {
        store_vec(e, HALF_NEGATIVE, [-0.5; 4]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                XYZ_SIGN_MASK + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
            e.mem
                .set_u32(XYZ_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
        }
        store_vec(e, ONES, [1.0; 4]);
        store_vec(e, IDENTITY_ROTATION, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(ONE, 1.0);
        e.mem.set_f32(PIVOT_THRESHOLD, 1e-6);
        e.mem.set_f32(TOLERANCE, 0.001);
    }

    fn words(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count)
            .map(|word| e.mem.u32(address + 4 * word))
            .collect()
    }

    const BUFFER_SLOT: u32 = 0x0900_300c;

    const FREE_SLOT: u32 = 0x0900_3010;

    const SINK_IS_ENABLED: u32 = 0x0900_2014;

    const SINK_REPORT: u32 = 0x0900_200c;

    const SINK_SET_ENABLED: u32 = 0x0900_2010;

    fn answer_this(e: &mut Engine, address: u32) {
        e.register_double(address, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
    }

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    fn constraint(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT + kind);
        let data = e.mem.alloc(0x100);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0xc, data);
        constraint
    }

    fn data_of(e: &Engine, constraint: u32) -> u32 {
        e.mem.u32(constraint + 0xc)
    }

    fn install_types(e: &mut Engine) {
        for kind in 0..=10 {
            answer(e, TYPE_SLOT + kind, kind);
        }
    }

    fn list(e: &mut Engine, items: &[u32]) -> u32 {
        array(e, items, items.len() as u32, 0)
    }

    const TYPE_SLOT: u32 = 0x0900_1000;

    fn array(e: &mut Engine, items: &[u32], capacity_word: u32, room: u32) -> u32 {
        let data = e.mem.alloc(4 * room.max(items.len() as u32).max(1));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        let header = e.mem.alloc(12);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, items.len() as u32);
        e.mem.set_u32(header + 8, capacity_word);
        header
    }

    const ARRAY_GROW: u32 = 0x00c9_0940;

    fn install_arrays(e: &mut Engine) -> (u32, u32) {
        let (router, allocator) = install_router(e);
        e.register_double(BUFFER_SLOT, |e, a| {
            let requested = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], requested + 4);
            Ret {
                eax: e.mem.alloc(requested + 4),
                ..Ret::default()
            }
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let buffer = e.mem.alloc(0x40);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 16);
            Ret::default()
        });
        (router, allocator)
    }

    fn link(e: &mut Engine, first: u32, second: u32) -> u32 {
        let link = e.mem.alloc(0x20);
        e.mem.set_u32(link + 0x14, first);
        e.mem.set_u32(link + 0x18, second);
        link
    }

    const MARK_BONES: u32 = 0x00cd_d410;

    const RAGDOLL_INSTANCE_CONSTRUCT: u32 = 0x00ce_2510;

    type Built = crate::Observations<(u32, Vec<u32>, Vec<u32>, Vec<u32>)>;

    fn contents(e: &Engine, header: u32) -> Vec<u32> {
        words(e, e.mem.u32(header), e.mem.u32(header + 4))
    }

    fn make_pieces(e: &mut Engine) -> Pieces {
        let this = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        e.mem.set_u32(skeleton + 0x1c, 3);
        e.mem.set_u32(this + 0x2c, skeleton);
        let bodies = [e.mem.alloc(0x10), e.mem.alloc(0x10)];
        let bodies_array = list(e, &bodies);
        let bodies_data = e.mem.u32(bodies_array);
        e.mem.set_u32(this + 8, bodies_data);
        let constraints = [e.mem.alloc(0x10)];
        let constraints_array = list(e, &constraints);
        let constraints_data = e.mem.u32(constraints_array);
        e.mem.set_u32(this + 0x14, constraints_data);
        let indexes = e.mem.alloc(12);
        for (index, value) in [0u32, 1, 0xffff_ffff].into_iter().enumerate() {
            e.mem.set_u32(indexes + 4 * index as u32, value);
        }
        e.mem.set_u32(this + 0x20, indexes);
        Pieces { this }
    }

    struct Pieces {
        this: u32,
    }

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;

    const STRING_PTR_ASSIGN_TEXT: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn posed_body(
        e: &mut Engine,
        name: Option<&[u8]>,
        translation: [f32; 4],
        rotation: [f32; 4],
        scale: [f32; 4],
    ) -> u32 {
        let body = rigid_body(e, name);
        store_vec(e, body + 0xf0 + 0x10, scale);
        store_vec(e, body + 0xf0 + 0x20, rotation);
        store_vec(e, body + 0xf0 + 0x30, translation);
        body
    }

    fn skeleton_setup(e: &mut Engine) -> (u32, Log, u32) {
        install_vectors(e);
        install_text(e);
        let (_, allocator) = install_router(e);
        let block = e.mem.alloc(0x48);
        answer(e, ALLOCATE_SLOT, block);
        let logs: Log = Rc::new(RefCell::new(Vec::new()));
        e.register_double(ARRAY_RESERVE, |e, a| {
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, |e, a| {
            for lane in 0..4 {
                let translation = e.mem.u32(a[1] + 0x30 + 4 * lane);
                e.mem.set_u32(a[0] + 4 * lane, translation);
                let rotation = e.mem.u32(a[1] + 0x20 + 4 * lane);
                e.mem.set_u32(a[0] + 0x10 + 4 * lane, rotation);
                let scale = e.mem.u32(a[1] + 0x10 + 4 * lane);
                e.mem.set_u32(a[0] + 0x20 + 4 * lane, scale);
            }
            Ret::default()
        });
        let multiplications = Rc::clone(&logs);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let mut seen = a.to_vec();
            seen.extend(words(e, a[1], 4));
            seen.extend(words(e, a[2], 4));
            multiplications.borrow_mut().push(("set_mul", seen));
            store_vec(e, a[0], [1.0, 2.0, 3.0, 4.0]);
            Ret::default()
        });
        for (name, address) in [
            ("construct", STRING_PTR_CONSTRUCT),
            ("destruct", STRING_PTR_DESTRUCT),
            ("assign_text", STRING_PTR_ASSIGN_TEXT),
            ("assign", STRING_PTR_ASSIGN),
        ] {
            let log = Rc::clone(&logs);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        (block, logs, allocator)
    }

    fn rigid_body(e: &mut Engine, name: Option<&[u8]>) -> u32 {
        let body = e.mem.alloc(0x200);
        if let Some(name) = name {
            let at = text(e, name);
            e.mem.set_u32(body + 0x74, at);
        }
        body
    }

    fn text(e: &mut Engine, value: &[u8]) -> u32 {
        let at = e.mem.alloc(value.len() as u32 + 1);
        e.mem.set_cstr(at, value);
        at
    }

    #[test]
    fn an_identity_pivot_leaves_the_body_alone() {
        Diff::new(entry!(0x00ce_9880, hkaragdollutils_group::an_identity_pivot_leaves_the_body_alone(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        let pivot = pivot_setup(e, 1, case.word(0) as u8);
args![pivot.transform, pivot.body].to_vec()
}).goes_by_address(&[0x00ce_5120])
.run().assert_same();
    }

    #[test]
    fn pivots_above_the_threshold_are_moved_and_unsupported_constraints_counted() {
        Diff::new(entry!(0x00ce_9db0, hkaragdollutils_group::pivots_above_the_threshold_are_moved_and_unsupported_constraints_counted(Ptr) -> u32)).goes_by_address(&[0x00ce_9880]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        install_vectors(e);
        e.register_double(IS_APPROXIMATELY_EQUAL, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let unsupported = constraint(e, 3);
        let small = constraint(e, 0);
        let big = constraint(e, 0);
        let body = e.mem.alloc(0x200);
        for c in [unsupported, small, big] {
            e.mem.set_u32(c + 0x14, body);
        }
        {
            let at = data_of(e, small) + 0x20;
            store_vec(e, at, [0.0, 0.0, 0.0005, 0.0]);
        }
        {
            let at = data_of(e, big) + 0x20;
            store_vec(e, at, [1.0, 2.0, 3.0+case.word(0) as f32, 0.0]);
        }
        let constraints = list(e, &[unsupported, small, big]);
args![constraints].to_vec()
}).goes_by_address(&[0x00ce_9ba0, 0x00ce_9c40])
.run().assert_same();
    }

    #[test]
    fn hka_ragdoll_utils_reorder_for_ragdoll() {
        Diff::new(entry!(0x00ce_a030, hkaragdollutils_group::hka_ragdoll_utils_reorder_for_ragdoll(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        install_text(e);
        let (router, _) = install_arrays(e);
        let _before = e.mem.u32(router);
        let (b0, b1, b2) = (0x1000, 0x2000, 0x3000);

        let ca = link(e, b1, b0);
        let cb = link(e, b2, b1);
        let bodies = array(e, &[b2, b0, b1], 4, 4-case.word(0));
        let constraints = array(e, &[ca, cb], 4, 4);
args![bodies, constraints].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_two_marked_groups_of_bones_each_make_an_instance() {
        Diff::new(entry!(
            0x00ce_af60,
            hkaragdollutils_group::the_two_marked_groups_of_bones_each_make_an_instance(
                Ptr, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cd_d410, 0x00c9_0940, 0x00ce_2510])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            install_text(e);
            let (_router, _allocator) = install_arrays(e);
            let pieces = make_pieces(e);

            e.register_double(MARK_BONES, |e, a| {
                for (index, mark) in [0u8, 0, 1].into_iter().enumerate() {
                    e.mem.set_u8(a[2] + index as u32, mark);
                }
                Ret::default()
            });
            let built: Built = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&built);
            e.register_double(RAGDOLL_INSTANCE_CONSTRUCT, move |e, a| {
                sink.borrow_mut().push((
                    a[3],
                    contents(e, a[1]),
                    contents(e, a[2]),
                    contents(e, a[4]),
                ));
                Ret {
                    eax: 0x5000 + sink.borrow().len() as u32,
                    ..Ret::default()
                }
            });
            let block = e.mem.alloc(0x40);
            answer(e, ALLOCATE_SLOT, block);
            let outputs = e.mem.alloc(8);
            let _skeleton = e.mem.u32(pieces.this + 0x2c);
            args![pieces.this, case.word(0), outputs, outputs + 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_ragdoll_utils_construct_skeleton_for_ragdoll() {
        Diff::new(entry!(0x00ce_b2c0, hkaragdollutils_group::hka_ragdoll_utils_construct_skeleton_for_ragdoll(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00ce_5070,0x00c6_6320]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        let (_skeleton, _logs, _allocator) = skeleton_setup(e);
        let identity = [0.0, 0.0, 0.0, 1.0];
        let root = posed_body(
            e,
            Some(b"root"),
            [1.0, 2.0, 3.0, 0.0],
            identity,
            [2.0, 2.0, 2.0, 1.0],
        );
        let child = posed_body(
            e,
            Some(b"child"),
            [4.0, 6.0, 8.0, 0.0],
            identity,
            [4.0, 6.0, 8.0, 1.0],
        );
        let link_to_root = link(e, child, root);
        let bodies = list(e, &if case.word(0)==0{[root,child]}else{[child,root]});
        let constraints = list(e, &[link_to_root]);
args![bodies, constraints].to_vec()
}).goes_by_address(&[0x00cb_0a60, 0x00cb_0c10, 0x00cb_0c30])
.run().assert_same();
    }
}
mod hkarrayutil_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkarrayutil_group;
    use engine_typed::havok::animation_and_ragdoll::HkArrayBase;
    use engine_typed::havok::HAVOK;
    const ALLOCATE: u32 = 0x0200_0100;

    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;

    const FREE: u32 = 0x0200_0104;

    const REALLOCATE: u32 = 0x0200_0108;

    #[test]
    fn hk_array_util_reduce() {
        Diff::new(entry!(
            0x00c9_09d0,
            hkarrayutil_group::hk_array_util_reduce(Ptr, Ptr<HkArrayBase>, i32, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, ALLOCATE, FREE, REALLOCATE]);
            e.register(ALLOCATE, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], bytes + 8);
                e.mem.alloc(bytes + 8).into_ret()
            });
            e.register(FREE, |_, _| Ret::default());
            e.register(REALLOCATE, |e, a| {
                let bytes = e.mem.u32(a[3]);
                e.mem.set_u32(a[3], bytes + 8);
                e.mem.alloc(bytes + 8).into_ret()
            });
            let allocator = e.mem.alloc(4);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let array = e.new_object::<HkArrayBase>();
            let (allocator, array) = (Ptr::<()>::new(allocator), array);
            let old = e.mem.alloc(64);
            let buffer = e.mem.alloc(64);
            e.mem.set_u32(old, 77);
            e.set(array, HkArrayBase::m_data, Ptr::new(old));
            e.set(array, HkArrayBase::m_size, 2);
            e.set(array, HkArrayBase::m_capacityAndFlags, 4);
            args![
                allocator,
                array,
                8i32,
                Ptr::<()>::new(buffer),
                6i32 - case.word(0) as i32
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00ec_44d0])
        .run()
        .assert_same();
    }
}
mod hkaragdollinstance_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollinstance_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

    const QUATERNION_ANGLE: u32 = 0x00c7_4c20;

    const QUATERNION_AXIS: u32 = 0x00c7_4c90;

    const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;

    const QUATERNION_RESCALE: u32 = 0x0056_11c0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const SET_POSITION_AND_ROTATION: u32 = 0x00ca_8860;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn bits(v: Vec4) -> Vec<u32> {
        v.iter().map(|lane| lane.to_bits()).collect()
    }

    fn exe_constants(e: &mut Engine) {
        store_vec(e, 0x010c_71e0, [-0.5; 4]);
        store_vec(e, 0x010c_71b0, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(0x0101_2068, 0.5);
        store_vec(e, 0x010c_7170, [1.0; 4]);
        store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
        store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
        store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
        e.mem.set_f32(0x0101_7d00, 0.001);
        store_bits(e, 0x0101_7d10, [0x7fff_ffff; 4]);
        store_vec(e, 0x0126_7e30, [0.0; 4]);
        e.mem.set_f32(0x0104_da4c, 0.0001);
    }

    fn make_rig(e: &mut Engine, bones: &[(u16, i32)], entity_count: u32, motion: u32) -> Rig {
        let count = bones.len() as u32;
        let instance = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        let parents = e.mem.alloc(2 * count);
        let indices = e.mem.alloc(4 * count);
        let reference = e.mem.alloc(0x30 * count);
        for (k, (parent, body)) in bones.iter().enumerate() {
            let k = k as u32;
            e.mem.set_u16(parents + 2 * k, *parent);
            e.mem.set_i32(indices + 4 * k, *body);
            let unit = 10f32.powi(k as i32);
            let at = reference + 0x30 * k;
            store_vec(e, at, [unit, 2.0 * unit, 3.0 * unit, 0.0]);
            store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, at + 0x20, [k as f32 + 1.0; 4]);
        }
        let data = e.mem.alloc(4 * entity_count.max(1));
        let mut entities = Vec::new();
        for k in 0..entity_count {
            let entity = e.mem.alloc(0x200);
            e.mem.set_u32(entity + 0xe0, motion);
            e.mem.set_u32(data + 4 * k, entity);
            entities.push(entity);
        }
        e.mem.set_u32(skeleton + 0xc, parents);
        e.mem.set_u32(skeleton + 0x1c, count);
        e.mem.set_u32(skeleton + 0x24, reference);
        e.mem.set_u32(instance + 8, data);
        e.mem.set_u32(instance + 0xc, entity_count);
        e.mem.set_u32(instance + 0x20, indices);
        e.mem.set_u32(instance + 0x24, count);
        e.mem.set_u32(instance + 0x2c, skeleton);
        Rig { instance, entities }
    }

    fn motion_doubles(e: &mut Engine, log: &Log) -> u32 {
        for address in [LINEAR_DOUBLE, ANGULAR_DOUBLE] {
            let log = Rc::clone(log);
            e.register_double(address, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(bits(load_vec(e, a[1])));
                log.borrow_mut().push((address, words));
                Ret::default()
            });
        }
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, LINEAR_DOUBLE);
        e.mem.set_u32(vtable + 0x44, ANGULAR_DOUBLE);
        vtable
    }

    fn placing_doubles(e: &mut Engine, log: &Log) {
        add_quaternions(e);
        e.register_double(QUATERNION_RESCALE, |e, a| {
            let halved = mul4(load_vec(e, a[0]), [0.5; 4]);
            store_vec(e, a[0], halved);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(SET_POSITION_AND_ROTATION, move |e, a| {
            let mut words = vec![a[0]];
            words.extend(bits(load_vec(e, a[1])));
            words.extend(bits(load_vec(e, a[2])));
            l.borrow_mut().push((SET_POSITION_AND_ROTATION, words));
            Ret::default()
        });
        log_calls(e, log, ENTITY_ACTIVATE);
    }

    fn put_transform(e: &mut Engine, at: u32, t: Vec4, q: Vec4, s: Vec4) {
        store_vec(e, at, t);
        store_vec(e, at + 0x10, q);
        store_vec(e, at + 0x20, s);
    }

    const ANGULAR_DOUBLE: u32 = 0x0900_0044;

    const LINEAR_DOUBLE: u32 = 0x0900_0040;

    struct Rig {
        instance: u32,
        entities: Vec<u32>,
    }

    fn add_quaternions(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let sum = add4(load_vec(e, a[1]), load_vec(e, a[2]));
            store_vec(e, a[0], sum);
            Ret::default()
        });
    }

    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn mul4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x * y)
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

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn heap(e: &mut Engine, log: &Log) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let arena = e.mem.alloc(0x400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            l.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let l = Rc::clone(log);
        e.register_double(SIZED_ALLOCATE_DOUBLE, move |e, a| {
            let size = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SIZED_ALLOCATE_DOUBLE, vec![a[0], size]));
            let rounded = (size + 15) & !15;
            e.mem.set_u32(a[1], rounded);
            Ret {
                eax: e.mem.alloc(rounded),
                ..Ret::default()
            }
        });
        log_calls(e, log, FREE_DOUBLE);
    }

    fn put_array(e: &mut Engine, words: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (k, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * k as u32, *word);
        }
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        array
    }

    const ALLOCATE_DOUBLE: u32 = 0x0900_0004;

    const FREE_DOUBLE: u32 = 0x0900_0010;

    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;

    #[test]
    fn placing_the_bodies_between_two_poses_gives_them_the_velocities_that_lead_there() {
        Diff::new(entry!(0x00ce_1ca0, hkaragdollinstance_link::placing_the_bodies_between_two_poses_gives_them_the_velocities_that_lead_there(Ptr, Ptr, Ptr, Ptr, Ptr, f32))).goes_by_address(&[0x00c6_6320,0x0056_11c0,0x00ca_8860,0x00c9_c1d0,0x00c7_4c90,0x00c7_4c20]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        exe_constants(e);
        let log = Log::default();
        let motion = motion_doubles(e, &log);
        placing_doubles(e, &log);
        let rig = make_rig(e, &[(0xffff, 0), (0, 1)], 2, motion);
        let (_a, _b) = (rig.entities[0], rig.entities[1]);
        let l = Rc::clone(&log);
        let calls = Rc::new(RefCell::new(0));
        e.register_double(QUATERNION_PRODUCT, move |e, x| {
            let mut words = bits(load_vec(e, x[1]));
            words.extend(bits(load_vec(e, x[2])));
            l.borrow_mut().push((QUATERNION_PRODUCT, words));
            let mut calls = calls.borrow_mut();
            let answer = if *calls == 0 {
                [0.6, 0.0, 0.0, 0.8]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            };
            *calls += 1;
            store_vec(e, x[0], answer);
            Ret::default()
        });
        e.register_double(QUATERNION_AXIS, |e, x| {
            store_vec(e, x[1], [1.0, 0.0, 0.0, 0.0]);
            Ret::default()
        });
        e.register_double(QUATERNION_ANGLE, |_, _| Ret {
            st0: 0.5,
            ..Ret::default()
        });
        let poses = |e: &mut Engine, translations: [Vec4; 2], first_rotation: Vec4| {
            let pose = e.mem.alloc(0x60);
            put_transform(e, pose, translations[0], first_rotation, [1.0; 4]);
            put_transform(
                e,
                pose + 0x30,
                translations[1],
                [0.0, 0.0, 0.0, 1.0],
                [1.0; 4],
            );
            pose
        };
        let pose_a = poses(
            e,
            [[0.0; 4], [1.0, 1.0, 1.0, 0.0]],
            [0.0, 0.0, 0.0, 1.0],
        );
        let pose_b = poses(
            e,
            [[1.0, 2.0, 3.0, 0.0], [1.0, 1.0, 1.0, 0.0]],
            [0.0, 0.0, 2.0, 1.0],
        );
        let transform = e.mem.alloc(0x30);
        put_transform(e, transform, [0.0; 4], [0.0, 0.0, 0.0, 1.0], [1.0; 4]);
args![rig.instance, pose_a, transform, pose_b, transform, 0.5f32+case.word(0) as f32*0.5].to_vec()
}).goes_by_address(&[0x00c7_4ac0])
.run().assert_same();
    }

    #[test]
    fn the_destructor_gives_up_references_and_frees_what_it_owns() {
        Diff::new(entry!(
            0x00ce_2600,
            hkaragdollinstance_link::the_destructor_gives_up_references_and_frees_what_it_owns(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = Log::default();
            heap(e, &log);
            log_calls(e, &log, REMOVE_REFERENCE);
            let instance = e.mem.alloc(0x40);
            let bodies = put_array(e, &[0xb1, 0xb2]);
            let constraints = put_array(e, &[0xc1]);
            let mapping = put_array(e, &[1, 2, 3]);
            let words = |array: u32| (e.mem.u32(array), e.mem.u32(array + 4));
            let (bodies_data, _) = words(bodies);
            let (mapping_data, _) = words(mapping);
            for (offset, word) in [
                (0x8, bodies_data),
                (0xc, 2),
                (0x10, 2),
                (0x14, e.mem.u32(constraints)),
                (0x18, 1 - case.word(0)),
                (0x1c, 0x8000_0001),
                (0x20, mapping_data),
                (0x24, 3),
                (0x28, 4),
                (0x2c, 0x7001),
            ] {
                e.mem.set_u32(instance + offset, word);
            }
            args![instance].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkaragdollrigidbodycontroller_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollrigidbodycontroller_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const KEY_FRAME_INITIALIZE: u32 = 0x00d6_b4b0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const CONSTANTS: [(u32, f32); 6] = [
        (0x0104_722c, 0.17),
        (0x0101_8180, 0.6),
        (0x0101_81bc, 0.05),
        (0x0104_f498, 1.4),
        (0x0105_3154, 1.8),
        (0x0101_e2bc, 0.1),
    ];

    const FREE: u32 = 0x00aa_0010;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let data = e.mem.alloc(capacity * element);
        let size = e.mem.u32(array + 4);
        if size > 0 {
            let old = e.mem.bytes(e.mem.u32(array), size * element);
            e.mem.write(data, &old);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }

    fn build_rig(e: &mut Engine, bones: u32, skeleton_parents: &[u16], bodies: &[i32]) -> Build {
        let controller = e.mem.alloc(0x50);
        let instance = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        let parents = e.mem.alloc(2 * skeleton_parents.len() as u32);
        for (k, parent) in skeleton_parents.iter().enumerate() {
            e.mem.set_u16(parents + 2 * k as u32, *parent);
        }
        let body_array = e.mem.alloc(4 * skeleton_parents.len() as u32);
        for (k, body) in bodies.iter().enumerate() {
            e.mem.set_i32(body_array + 4 * k as u32, *body);
        }
        e.mem.set_u32(skeleton + 0xc, parents);
        e.mem
            .set_u32(skeleton + 0x1c, skeleton_parents.len() as u32);
        e.mem.set_u32(instance + 8, 0x1234);
        e.mem.set_u32(instance + 0xc, bones);
        e.mem.set_u32(instance + 0x20, body_array);
        e.mem.set_u32(instance + 0x2c, skeleton);
        Build {
            controller,
            instance,
        }
    }

    struct Build {
        controller: u32,
        instance: u32,
    }

    #[test]
    fn the_default_record_is_built_from_the_exe_constants() {
        Diff::new(entry!(0x00cd_b360, hkaragdollrigidbodycontroller_link::the_default_record_is_built_from_the_exe_constants(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        for (address, value) in CONSTANTS {
            e.mem.set_f32(address, value);
        }
        e.mem.set_f32(0x0101_7870, 0.3);
        e.mem.set_f32(0x0102_1c9c, 0.02);
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 0x10, FREE);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log: Log = Rc::default();
        for address in [ADD_REFERENCE, REMOVE_REFERENCE, KEY_FRAME_INITIALIZE, FREE] {
            let l = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                l.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let l = Rc::clone(&log);
        e.register_double(0x00c9_08c0, move |e, a| {
            l.borrow_mut().push((0x00c9_08c0, a.to_vec()));
            regrow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let ( _, _) = (log, allocator);
        let record = e.mem.alloc(0x30);
e.mem.set_u32(record,case.word(0)); args![record].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_ragdoll_rigid_body_controller_constructor() {
        Diff::new(entry!(0x00cd_b400, hkaragdollrigidbodycontroller_link::hka_ragdoll_rigid_body_controller_constructor(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00cd_b360,0x00d6_b4b0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        for (address, value) in CONSTANTS {
            e.mem.set_f32(address, value);
        }
        e.mem.set_f32(0x0101_7870, 0.3);
        e.mem.set_f32(0x0102_1c9c, 0.02);
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 0x10, FREE);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log: Log = Rc::default();
        for address in [ADD_REFERENCE, REMOVE_REFERENCE, KEY_FRAME_INITIALIZE, FREE] {
            let l = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                l.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let l = Rc::clone(&log);
        e.register_double(0x00c9_08c0, move |e, a| {
            l.borrow_mut().push((0x00c9_08c0, a.to_vec()));
            regrow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let ( _log, _allocator) = (log, allocator);
        let rig = build_rig(e, 3, &[0xffff, 0, 1-case.word(0) as u16], &[]);
args![rig.controller, rig.instance].to_vec()
}).run().assert_same();
    }
}
mod hkaskeletonmapperutils_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaskeletonmapperutils_link;
    type Vec4 = [f32; 4];

    const CHAIN_TOLERANCE: u32 = 0x0107_18c0;

    pub(crate) const CONJUGATE_MASK: u32 = 0x010c_4c00;

    const FLOAT_ONE: u32 = 0x0101_2068;

    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    const MAPPING_IS_VALID: u32 = 0x00ce_50e0;

    pub(crate) const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const QUATERNION_SET_MUL_2: u32 = 0x00c7_4ac0;

    const QUATERNION_SET_MUL_3: u32 = 0x00c7_4b70;

    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;

    const REPORT_SINK: u32 = 0x0126_8360;

    const ROTATION_BETWEEN: u32 = 0x00cd_9d10;

    pub(crate) const ROTATION_BIAS: u32 = 0x010c_71e0;

    pub(crate) const XYZ_MASK: u32 = 0x010c_4c10;

    fn install_quaternion_doubles(e: &mut Engine) {
        e.register(QUATERNION_SET_MUL, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
        e.register(QUATERNION_SET_MUL_2, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
    }

    fn install_report(e: &mut Engine) {
        for address in [
            REPORT_BUILDER_CONSTRUCT,
            REPORT_BUILDER_TEXT,
            REPORT_BUILDER_DESTRUCT,
            SINK_SLOT,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SINK_SLOT);
        let sink = e.mem.alloc(0x10);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
    }

    fn install_validity(e: &mut Engine, valid: bool) {
        if valid {
            e.register(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        } else {
            e.register(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 0);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        }
    }

    fn make_skeleton(e: &mut Engine, parents: &[i16]) -> u32 {
        let data = e.mem.alloc(2 * parents.len() as u32);
        for (index, parent) in parents.iter().enumerate() {
            e.mem.set_i16(data + 2 * index as u32, *parent);
        }
        let skeleton = e.mem.alloc(0x10);
        e.mem.set_u32(skeleton + 0xc, data);
        skeleton
    }

    fn set_bone(e: &mut Engine, bones: u32, index: u32, translation: Vec4, rotation: Vec4) {
        store_vec(e, bones + 0x30 * index, translation);
        store_vec(e, bones + 0x30 * index + 0x10, rotation);
        store_vec(e, bones + 0x30 * index + 0x20, [1.0; 4]);
    }

    const SINK_SLOT: u32 = 0x0900_00c0;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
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

    #[test]
    fn fills_a_chain_mapping() {
        Diff::new(entry!(
            0x00ce_5fe0,
            hkaskeletonmapperutils_link::fills_a_chain_mapping(
                u32, Ptr, Ptr, u32, u32, Ptr, Ptr, u32, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00ce_5f90, 0x00ce_5e60, 0x00cd_9d10, 0x00c7_4b70])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            use std::cell::RefCell;
            use std::rc::Rc;

            e.map(0x0100_0000, 0x0030_0000);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_vec(e, ONES, [1.0; 4]);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);

            install_report(e);
            install_validity(e, true);
            install_quaternion_doubles(e);
            let identity = [0.0, 0.0, 0.0, 1.0];
            let skeleton_a = make_skeleton(e, &[-1, 0, 1]);
            let skeleton_b = make_skeleton(e, &[-1, 0]);
            let bones_a = e.mem.alloc(0x90);
            let bones_b = e.mem.alloc(0x60);
            set_bone(e, bones_a, 0, [3.0, 4.0, 0.0, 0.0], identity);
            set_bone(e, bones_a, 1, [0.0, 3.0, 0.0, 0.0], identity);
            set_bone(e, bones_a, 2, [4.0, 0.0, 0.0, 0.0], identity);
            set_bone(e, bones_b, 0, [0.0, 0.0, 10.0, 0.0], identity);
            set_bone(e, bones_b, 1, [0.0, 6.0, 0.0, 0.0], identity);
            let chains = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&chains);
            e.register_double(ROTATION_BETWEEN, move |e, a| {
                seen.borrow_mut()
                    .push((load_vec(e, a[1]), load_vec(e, a[2])));
                store_vec(e, a[0], [1.0, 2.0, 3.0, 4.0]);
                Ret::default()
            });
            e.register(QUATERNION_SET_MUL_3, |e, a| {
                store_vec(e, a[0], [9.0; 4]);
                Ret::default()
            });
            let out = e.mem.alloc(0x70);
            args![
                1u32,
                skeleton_a,
                bones_a,
                0x0001_0000u32,
                2u32,
                skeleton_b,
                bones_b,
                0xffff_0000u32 ^ (case.word(0) << 16),
                1u32,
                out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkaskeletonmapper_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaskeletonmapper_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALIGNED_TOLERANCE: u32 = 0x0101_3ea4;

    const HALF_LANES: u32 = 0x010c_71d0;

    const REPORTER: u32 = 0x0126_8360;

    const STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;

    const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;

    const STREAM_FLOAT: u32 = 0x00cc_0320;

    const STREAM_POINTER: u32 = 0x00cc_05a0;

    const STREAM_TEXT: u32 = 0x00cc_01c0;

    const THREE_LANES: u32 = 0x010c_71c0;

    fn check_data(
        e: &mut Engine,
        skeletons: (u32, u32),
        entries: &[(i16, i16, Vec4)],
        kind: u32,
    ) -> u32 {
        let data = e.mem.alloc(0x70);
        let records = e.mem.alloc(0x40 * entries.len().max(1) as u32);
        for (k, (a, b, translation)) in entries.iter().enumerate() {
            let at = records + 0x40 * k as u32;
            e.mem.set_u16(at, *a as u16);
            e.mem.set_u16(at + 2, *b as u16);
            crate::store_vec(e, at + 0x10, *translation);
        }
        e.mem.set_u32(data, skeletons.0);
        e.mem.set_u32(data + 4, skeletons.1);
        e.mem.set_u32(data + 8, records);
        e.mem.set_u32(data + 0xc, entries.len() as u32);
        e.mem.set_u32(data + 0x64, kind);
        data
    }

    fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn skeleton(e: &mut Engine, parents: &[u16], locked: &[u8]) -> u32 {
        let at = e.mem.alloc(0x30);
        let list = words16(e, parents);
        e.mem.set_u32(at + 0xc, list);
        let bones = e.mem.alloc(8 * parents.len().max(1) as u32);
        for (k, flag) in locked.iter().enumerate() {
            e.mem.set_u8(bones + 8 * k as u32 + 4, *flag);
        }
        e.mem.set_u32(at + 0x18, bones);
        e.mem.set_u32(at + 0x1c, parents.len() as u32);
        at
    }

    fn stream_doubles(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
            l.borrow_mut().push((STREAM_CONSTRUCTOR, vec![a[2]]));
            Ret::default()
        });
        for address in [STREAM_TEXT, STREAM_POINTER, STREAM_FLOAT] {
            let l = Rc::clone(log);
            e.register_double(address, move |_, a| {
                l.borrow_mut().push((address, vec![a[1]]));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let l = Rc::clone(log);
        e.register_double(STREAM_DESTRUCTOR, move |_, _| {
            l.borrow_mut().push((STREAM_DESTRUCTOR, vec![]));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, REPORT_DOUBLE);
        let reporter = e.mem.alloc(0x10);
        e.mem.set_u32(reporter, vtable);
        e.set_global(REPORTER, reporter);
        let l = Rc::clone(log);
        e.register_double(REPORT_DOUBLE, move |_, a| {
            l.borrow_mut()
                .push((REPORT_DOUBLE, vec![a[1], a[2], a[4], a[5]]));
            Ret::default()
        });
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const REPORT_DOUBLE: u32 = 0x0900_0030;

    fn at(translation: Vec4, scale: f32) -> Transform {
        [translation, IDENTITY, [scale; 4]]
    }

    fn words16(e: &mut Engine, values: &[u16]) -> u32 {
        let at = e.mem.alloc(2 * values.len().max(1) as u32);
        for (k, value) in values.iter().enumerate() {
            e.mem.set_u16(at + 2 * k as u32, *value);
        }
        at
    }

    const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];

    type Transform = [Vec4; 3];

    pub(crate) type Vec4 = [f32; 4];

    const LOCK_TRANSLATIONS: u32 = 0x00cd_e1d0;

    const LOCK_TRANSLATIONS_FROM_REFERENCE: u32 = 0x00cd_e2d0;

    const NOT_OWNED: u32 = 0x8000_0000;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    fn mapper(e: &mut Engine, skeleton_a: u32, skeleton_b: u32) -> u32 {
        let me = e.mem.alloc(0x80);
        e.mem.set_u32(me + 0x10, skeleton_a);
        e.mem.set_u32(me + 0x14, skeleton_b);
        for field in [0x20, 0x2c, 0x38] {
            e.mem.set_u32(me + field, NOT_OWNED);
        }
        e.mem.set_u32(me + 0x74, 0x1234);
        me
    }

    fn pose(e: &mut Engine, transforms: &[Transform]) -> u32 {
        let at = e.mem.alloc(0x30 * transforms.len().max(1) as u32);
        for (k, transform) in transforms.iter().enumerate() {
            put_transform(e, at + 0x30 * k as u32, *transform);
        }
        at
    }

    fn profile_stream(e: &mut Engine) -> (u32, u32) {
        let buffer = e.mem.alloc(0x400);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 4, buffer);
        e.mem.set_u32(stream + 0xc, buffer);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (buffer, stream)
    }

    fn put_simple(e: &mut Engine, me: u32, entries: &[(i16, i16, Transform)]) {
        let data = e.mem.alloc(0x40 * entries.len().max(1) as u32);
        for (k, (a, b, transform)) in entries.iter().enumerate() {
            let at = data + 0x40 * k as u32;
            e.mem.set_u16(at, *a as u16);
            e.mem.set_u16(at + 2, *b as u16);
            put_transform(e, at + 0x10, *transform);
        }
        e.mem.set_u32(me + 0x18, data);
        e.mem.set_u32(me + 0x1c, entries.len() as u32);
        e.mem.set_u32(me + 0x20, entries.len() as u32);
    }

    fn put_transform(e: &mut Engine, at: u32, transform: Transform) {
        for (k, v) in transform.into_iter().enumerate() {
            crate::store_vec(e, at + 0x10 * k as u32, v);
        }
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn array_doubles(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
    }

    fn heap(e: &mut Engine, log: &Log) -> (u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let arena = e.mem.alloc(0x1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(SIZED_ALLOCATE_DOUBLE, move |e, a| {
            let size = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SIZED_ALLOCATE_DOUBLE, vec![a[0], size]));
            let rounded = (size + 15) & !15;
            e.mem.set_u32(a[1], rounded);
            Ret {
                eax: e.mem.alloc(rounded),
                ..Ret::default()
            }
        });
        log_calls(e, log, FREE_DOUBLE);
        (router, arena)
    }

    fn new_data(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(0x70);
        for field in [0x10, 0x1c, 0x28] {
            e.mem.set_u32(data + field, NOT_OWNED);
        }
        data
    }

    fn source_data(e: &mut Engine) -> (u32, u32, u32) {
        let data = new_data(e);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(data, first);
        e.mem.set_u32(data + 4, second);
        fill_array(e, data + 8, 0x40, 2, 2, 1);
        fill_array(e, data + 0x14, 0x70, 1, 1, 50);
        let words = words16(e, &[7, 8, 9]);
        e.mem.set_u32(data + 0x20, words);
        e.mem.set_u32(data + 0x24, 3);
        e.mem.set_u32(data + 0x28, 3);
        crate::store_vec(e, data + 0x30, [1.0, 2.0, 3.0, 4.0]);
        crate::store_vec(e, data + 0x40, [5.0, 6.0, 7.0, 8.0]);
        crate::store_vec(e, data + 0x50, [9.0, 10.0, 11.0, 12.0]);
        e.mem.set_u8(data + 0x60, 1);
        e.mem.set_u32(data + 0x64, 0x77);
        (data, first, second)
    }

    const FREE_DOUBLE: u32 = 0x0900_0010;

    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;

    fn fill_array(e: &mut Engine, array: u32, size: u32, count: u32, capacity: u32, seed: u8) {
        let data = e.mem.alloc(capacity.max(1) * size);
        for k in 0..count * size {
            e.mem.set_u8(data + k, seed.wrapping_add(k as u8));
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, count);
        e.mem.set_u32(array + 8, capacity);
    }

    fn grow(e: &mut Engine, array: u32, capacity: u32, size: u32) {
        let new = e.mem.alloc(capacity * size);
        let old = e.mem.u32(array);
        for k in 0..e.mem.u32(array + 4) * size {
            let byte = e.mem.u8(old + k);
            e.mem.set_u8(new + k, byte);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn hka_skeleton_mapper_check_mapping() {
        Diff::new(entry!(
            0x00ce_2ae0,
            hkaskeletonmapper_numeric::hka_skeleton_mapper_check_mapping(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crate::store_vec(e, 0x010c_71e0, [-0.5; 4]);
            crate::store_vec(e, THREE_LANES, [3.0; 4]);
            crate::store_vec(e, HALF_LANES, [0.5; 4]);
            crate::store_vec(e, 0x010c_7170, [1.0; 4]);
            crate::store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
            crate::store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            crate::store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
            e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

            let log = new_log();
            stream_doubles(e, &log);
            let a = skeleton(e, &[0xffff, 0], &[0, 0]);
            let b = skeleton(e, &[0xffff, 0], &[1, 0]);
            let entries = [
                (0, 0, [3.0, 4.0, 0.0, 9.0]),
                (1, 1, [30.0, 0.0, 0.0, 0.0]),
                (1, 0, [0.001, 0.0, 0.0, 0.0]),
            ];
            let data = check_data(e, (a, b), &entries, case.word(0));
            args![data].to_vec()
        })
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_05a0, 0x00cc_00e0])
        .goes_by_address(&[0x00cc_0320])
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_map_pose() {
        Diff::new(entry!(
            0x00ce_3a00,
            hkaskeletonmapper_numeric::hka_skeleton_mapper_map_pose(Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let mode = [0u32, 1, 2, 3][case.word(0) as usize];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crate::store_vec(e, 0x010c_71e0, [-0.5; 4]);
            crate::store_vec(e, THREE_LANES, [3.0; 4]);
            crate::store_vec(e, HALF_LANES, [0.5; 4]);
            crate::store_vec(e, 0x010c_7170, [1.0; 4]);
            crate::store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
            crate::store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            crate::store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
            e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

            let log = new_log();
            let (_buffer, _stream) = profile_stream(e);
            log_calls(e, &log, QUATERNION_SET_MUL);
            log_calls(e, &log, LOCK_TRANSLATIONS);
            log_calls(e, &log, LOCK_TRANSLATIONS_FROM_REFERENCE);
            let a = skeleton(e, &[0xffff], &[0]);
            let b = skeleton(e, &[0xffff, 0, 0xffff], &[0; 3]);
            let me = mapper(e, a, b);
            put_simple(e, me, &[(0, 1, at([1.0, 0.0, 0.0, 0.0], 3.0))]);
            let unmapped = words16(e, &[2]);
            e.mem.set_u32(me + 0x30, unmapped);
            e.mem.set_u32(me + 0x34, 1);
            e.mem.set_u8(me + 0x70, 1);
            let pose_a = pose(e, &[at([10.0, 0.0, 0.0, 0.0], 2.0)]);
            let local_pose_b = pose(
                e,
                &[
                    at([0.0; 4], 1.0),
                    at([0.0; 4], 1.0),
                    at([7.0, 8.0, 9.0, 0.0], 5.0),
                ],
            );
            let pose_b = pose(e, &[at([0.0; 4], 1.0); 3]);
            args![me, pose_a, local_pose_b, pose_b, mode].to_vec()
        })
        .goes_by_address(&[0x00c6_6320])
        .goes_by_address(&[0x00cd_e1d0])
        .run()
        .assert_same();
    }

    #[test]
    fn assigning_to_empty_data_takes_the_skeletons_makes_room_and_copies_everything() {
        Diff::new(
            entry!(0x00ce_4ae0, hkaskeletonmapper_numeric::assigning_to_empty_data_takes_the_skeletons_makes_room_and_copies_everything(Ptr, Ptr) -> Ptr),
        )
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                crate::store_vec(e, 0x010c_71e0, [-0.5; 4]);
                crate::store_vec(e, THREE_LANES, [3.0; 4]);
                crate::store_vec(e, HALF_LANES, [0.5; 4]);
                crate::store_vec(e, 0x010c_7170, [1.0; 4]);
                crate::store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                crate::store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                crate::store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                let log = new_log();
                let (router, _) = heap(e, &log);
                let _allocator = e.mem.u32(router + 0x10);
                array_doubles(e, &log);
                log_calls(e, &log, ADD_REFERENCE);
                log_calls(e, &log, REMOVE_REFERENCE);
                let (source, _first, _second) = source_data(e);
                let dest = new_data(e);
                let (old_first, old_second) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
                e.mem.set_u32(dest, old_first);
                e.mem.set_u32(dest + 4, if case.word(0)==0{old_second}else{0});
                args![dest, source].to_vec()
            })
            .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
            .run()
            .assert_same();
    }
}
mod hkaragdollrigidbodycontroller_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollrigidbodycontroller_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const KEY_FRAME_INITIALIZE: u32 = 0x00d6_b4b0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const CONSTANTS: [(u32, f32); 6] = [
        (0x0104_722c, 0.17),
        (0x0101_8180, 0.6),
        (0x0101_81bc, 0.05),
        (0x0104_f498, 1.4),
        (0x0105_3154, 1.8),
        (0x0101_e2bc, 0.1),
    ];

    const FREE: u32 = 0x00aa_0010;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let data = e.mem.alloc(capacity * element);
        let size = e.mem.u32(array + 4);
        if size > 0 {
            let old = e.mem.bytes(e.mem.u32(array), size * element);
            e.mem.write(data, &old);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }

    const KEY_FRAME_APPLY: u32 = 0x00d6_b8e0;

    fn drive_rig(e: &mut Engine, allocator: u32, instance_bones: u32) -> Drive {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let controller = e.mem.alloc(0x50);
        let instance = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        e.mem.set_u32(instance + 0xc, instance_bones);
        e.mem.set_u32(instance + 0x2c, skeleton);
        e.mem.set_u32(skeleton + 0x1c, 3);
        e.mem.set_u32(controller, 0x7001);
        e.mem.set_u32(controller + 0xc, 0x6000);
        e.mem.set_u32(controller + 0x10, 2);
        e.mem.set_u32(controller + 0x18, 2);
        e.mem.set_u32(controller + 0x2c, 0x7002);
        e.mem.set_u32(controller + 0x38, instance);
        let transform = e.mem.alloc(0x30);
        for k in 0..12 {
            e.mem.set_u32(transform + 4 * k, 0x100 + k);
        }
        Drive {
            controller,

            transform,
            router,
        }
    }

    fn register_apply(e: &mut Engine, log: &Log, router: u32, scratch: u32) {
        let l = Rc::clone(log);
        e.register_double(KEY_FRAME_APPLY, move |e, a| {
            let mut seen = vec![a[0], a[2], a[3], a[4], e.mem.u32(router)];
            seen.extend((0..14).map(|k| e.mem.u32(a[1] + 4 * k)));
            let transforms = e.mem.u32(a[1] + 0x30);
            seen.extend((0..scratch).map(|k| e.mem.u32(transforms + 4 * k)));
            l.borrow_mut().push((KEY_FRAME_APPLY, seen));
            Ret::default()
        });
    }

    struct Drive {
        controller: u32,

        transform: u32,
        router: u32,
    }

    #[test]
    fn hka_ragdoll_rigid_body_controller_drive_to_pose() {
        Diff::new(entry!(
            0x00cd_b7c0,
            hkaragdollrigidbodycontroller_object::hka_ragdoll_rigid_body_controller_drive_to_pose(
                Ptr, f32, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for (address, value) in CONSTANTS {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f32(0x0101_7870, 0.3);
            e.mem.set_f32(0x0102_1c9c, 0.02);
            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(8);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(allocator, vtable);
            e.mem.set_u32(vtable + 0x10, FREE);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let log: Log = Rc::default();
            for address in [ADD_REFERENCE, REMOVE_REFERENCE, KEY_FRAME_INITIALIZE, FREE] {
                let l = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    l.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let l = Rc::clone(&log);
            e.register_double(0x00c9_08c0, move |e, a| {
                l.borrow_mut().push((0x00c9_08c0, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });

            let rig = drive_rig(e, allocator, 3);
            register_apply(e, &log, rig.router, 0);
            args![
                rig.controller,
                0.5f32,
                0x5000u32,
                rig.transform,
                0x7003u32 + case.word(0)
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00d6_b8e0])
        .run()
        .assert_same();
    }
}
mod hkaragdollinstance_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollinstance_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NOT_OWNED: u32 = 0x8000_0000;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const ASSIGN_BODIES_AND_CONSTRAINTS: u32 = 0x00ce_22c0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    fn heap(e: &mut Engine, log: &Log) -> Heap {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let arena = e.mem.alloc(0x400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            l.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let l = Rc::clone(log);
        e.register_double(SIZED_ALLOCATE_DOUBLE, move |e, a| {
            let size = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SIZED_ALLOCATE_DOUBLE, vec![a[0], size]));
            let rounded = (size + 15) & !15;
            e.mem.set_u32(a[1], rounded);
            Ret {
                eax: e.mem.alloc(rounded),
                ..Ret::default()
            }
        });
        log_calls(e, log, FREE_DOUBLE);
        Heap {
            _allocator: allocator,
            _arena: arena,
            _router: router,
        }
    }

    fn put_array(e: &mut Engine, words: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (k, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * k as u32, *word);
        }
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        array
    }

    const ALLOCATE_DOUBLE: u32 = 0x0900_0004;

    const FREE_DOUBLE: u32 = 0x0900_0010;

    struct Heap {
        _allocator: u32,
        _arena: u32,
        _router: u32,
    }

    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;

    fn words_of(e: &Engine, data: u32, count: u32) -> Vec<u32> {
        (0..count).map(|k| e.mem.u32(data + 4 * k)).collect()
    }

    #[test]
    fn assigning_bodies_and_constraints_grows_the_arrays_and_takes_references() {
        Diff::new(entry!(0x00ce_22c0, hkaragdollinstance_sdk::assigning_bodies_and_constraints_grows_the_arrays_and_takes_references(Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = Log::default();
        let _heap = heap(e, &log);
        log_calls(e, &log, ADD_REFERENCE);
        log_calls(e, &log, REMOVE_REFERENCE);
        let instance = e.mem.alloc(0x40);
        let old_bodies = e.mem.alloc(4);
        for (offset, word) in [
            (0x8, old_bodies),
            (0xc, 1),
            (0x10, 1),
            (0x14, 0),
            (0x18, 0),
            (0x1c, NOT_OWNED),
            (0x2c, 0x7001),
        ] {
            e.mem.set_u32(instance + offset, word);
        }
        let bodies = put_array(e, &[0xb1, 0, 0xb3]);
        let constraints = put_array(e, &[0xc1]);
args![instance, bodies, constraints, 0x7002u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_ragdoll_instance_constructor() {
        Diff::new(entry!(0x00ce_2510, hkaragdollinstance_sdk::hka_ragdoll_instance_constructor(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00ce_22c0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = Log::default();
        let _heap = heap(e, &log);
        let snapshot: Rc<RefCell<Vec<u32>>> = Rc::default();
        let s = Rc::clone(&snapshot);
        let l = Rc::clone(&log);
        e.register_double(ASSIGN_BODIES_AND_CONSTRAINTS, move |e, a| {
            l.borrow_mut()
                .push((ASSIGN_BODIES_AND_CONSTRAINTS, a.to_vec()));
            *s.borrow_mut() = words_of(e, a[0], 12);
            Ret::default()
        });
        let instance = e.mem.alloc(0x40);
        for k in 0..16 {
            e.mem.set_u32(instance + 4 * k, 0xffff_ffff);
        }
        let mapping = put_array(e, &[7, 8]);
args![instance, 0x1000u32, 0x2000u32, 0x3000u32+case.word(0), mapping].to_vec()
}).run().assert_same();
    }
}
mod hkaragdollrigidbodycontroller_simulation_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollrigidbodycontroller_simulation_records;
    #[test]
    fn release_ragdoll_arrays() {
        Diff::new(entry!(
            0x00cd_b6f0,
            hkaragdollrigidbodycontroller_simulation_records::release_ragdoll_arrays(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let ctrl = e.mem.alloc(0x50);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(ctrl + 0x38, 0x2500);
            for offset in [0u32, 12, 44, 60] {
                let data = e.mem.alloc(48);
                e.mem.set_u32(ctrl + offset, data);
                e.mem.set_u32(ctrl + offset + 4, 1);
                e.mem.set_u32(ctrl + offset + 8, 0x8000_0001 + case.word(0));
            }
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00c9_05b0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![ctrl].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
mod hkaskeletonmapperutils_skeleton_map {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaskeletonmapperutils_skeleton_map;
    const BONE_POINTS: u32 = 0x00ce_5560;

    const CHAIN_TOLERANCE: u32 = 0x0107_18c0;

    pub(crate) const CONJUGATE_MASK: u32 = 0x010c_4c00;

    const FLOAT_ONE: u32 = 0x0101_2068;

    pub(crate) const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    pub(crate) const ROTATION_BIAS: u32 = 0x010c_71e0;

    pub(crate) const XYZ_MASK: u32 = 0x010c_4c10;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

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

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_BITS: u32 = 0x3fff_ffff;

    const CHAIN_MAPPING_COPY: u32 = 0x00ce_4a50;

    const FIND_BONE_WITH_NAME: u32 = 0x00cd_d390;

    const GET_BONE_CHAIN: u32 = 0x00cd_e3d0;

    const LOCAL_POSE_TO_MODEL_POSE: u32 = 0x00cd_dcf0;

    const MAPPING_IS_VALID: u32 = 0x00ce_50e0;

    const NEAREST_START: u32 = 0x0101_7130;

    const NOT_OWNED: u32 = 0x8000_0000;

    const PARAMS_DESTRUCT: u32 = 0x00c7_c2b0;

    pub(crate) const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const QUATERNION_SET_MUL_2: u32 = 0x00c7_4ac0;

    const QUATERNION_SET_MUL_3: u32 = 0x00c7_4b70;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const REPORT_BUILDER_BONE: u32 = 0x00cc_05a0;

    const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;

    const REPORT_SINK: u32 = 0x0126_8360;

    const ROTATION_BETWEEN: u32 = 0x00cd_9d10;

    const BEGIN_SLOT: u32 = 0x0900_00d0;

    const DEALLOCATE: u32 = 0x0900_00f0;

    const END_SLOT: u32 = 0x0900_00e0;

    const SINK_SLOT: u32 = 0x0900_00c0;

    fn bone_name(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(16);
        e.mem.set_cstr(at, text);
        at
    }

    fn grow(e: &mut Engine, array: u32, capacity: u32, size: u32) {
        let data = e.mem.alloc(capacity * size);
        let old = e.mem.u32(array);
        for byte in 0..e.mem.u32(array + 4) * size {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(data + byte, value);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }

    fn install_quaternion_doubles(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
        e.register_double(QUATERNION_SET_MUL_2, |e, a| {
            let left = load_vec(e, a[1]);
            store_vec(e, a[0], left);
            Ret::default()
        });
    }

    fn install_validity(e: &mut Engine, valid: bool) {
        if valid {
            e.register_double(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        } else {
            e.register_double(MAPPING_IS_VALID, |e, a| {
                e.mem.set_u8(a[1], 0);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
        }
    }

    fn mapper_output(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x68);
        for list in [8, 0x14, 0x20] {
            e.mem.set_u32(at + list + 8, NOT_OWNED);
        }
        at
    }

    fn mapper_params(e: &mut Engine, skeleton_a: u32, skeleton_b: u32, mode: u32) -> u32 {
        let at = e.mem.alloc(0x54);
        e.mem.set_u32(at, skeleton_a);
        e.mem.set_u32(at + 4, skeleton_b);
        e.mem.set_f32(at + 0xc, 0.1);
        e.mem.set_f32(at + 0x10, 1.0);
        for list in [0x14, 0x20, 0x2c] {
            e.mem.set_u32(at + list + 8, NOT_OWNED);
        }
        e.mem.set_u32(at + 0x3c, mode);
        at
    }

    fn name_list(e: &mut Engine, params: u32, list: u32, names: &[u32]) {
        let data = e.mem.alloc(4 * names.len() as u32);
        for (index, name) in names.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *name);
        }
        let count = names.len() as u32 / 2;
        e.mem.set_u32(params + list, data);
        e.mem.set_u32(params + list + 4, count);
        e.mem.set_u32(params + list + 8, count);
    }

    fn skeleton(e: &mut Engine, parents: &[i16], names: &[u32], positions: &[Vec4]) -> u32 {
        let count = parents.len() as u32;
        let at = e.mem.alloc(0x30);
        let parent_list = e.mem.alloc(2 * count);
        let records = e.mem.alloc(8 * count);
        let pose = e.mem.alloc(0x30 * count);
        for bone in 0..count {
            let index = bone as usize;
            e.mem.set_i16(parent_list + 2 * bone, parents[index]);
            e.mem.set_u32(records + 8 * bone, names[index]);
            store_vec(e, pose + 0x30 * bone, positions[index]);
            store_vec(e, pose + 0x30 * bone + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, pose + 0x30 * bone + 0x20, [1.0; 4]);
        }
        e.mem.set_u32(at + 0xc, parent_list);
        e.mem.set_u32(at + 0x18, records);
        e.mem.set_u32(at + 0x1c, count);
        e.mem.set_u32(at + 0x24, pose);
        at
    }

    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn scale_mapping_by_bone_length() {
        Diff::new(entry!(
            0x00ce_55d0,
            hkaskeletonmapperutils_skeleton_map::scale_mapping_by_bone_length(
                Ptr, u32, Ptr, u32, Ptr, u32, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_vec(e, ONES, [1.0; 4]);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);
            e.register_double(BONE_POINTS, |e, a| {
                let first = load_vec(e, a[0]);
                let second = load_vec(e, a[0] + 0x10);
                store_vec(e, a[2], first);
                store_vec(e, a[3], second);
                Ret::default()
            });
            let params = e.mem.alloc(0x14);
            e.mem.set_f32(params + 0xc, 2.0);
            e.mem.set_f32(params + 0x10, 4.0);
            let bones_a = e.mem.alloc(0x100);
            let bones_b = e.mem.alloc(0x100);
            let out_a = e.mem.alloc(0x30);
            let out_b = e.mem.alloc(0x30);

            store_vec(e, bones_a, [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, bones_a + 0x10, [4.0, 6.0, 3.0, 0.0]);
            store_vec(e, bones_b, [0.0; 4]);
            store_vec(e, bones_b + 0x10, [0.0, 0.0, 10.0, 0.0]);
            e.mem.set_u32(params, 0);

            args![
                params,
                0x1111u32,
                bones_a,
                7u32,
                bones_b,
                9u32 + case.word(0),
                out_a,
                out_b
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00ce_5560])
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_utils_create_mapping() {
        Diff::new(entry!(
            0x00ce_61c0,
            hkaskeletonmapperutils_skeleton_map::hka_skeleton_mapper_utils_create_mapping(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            store_vec(e, ROTATION_BIAS, [-0.5; 4]);
            store_vec(e, ONES, [1.0; 4]);
            store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            store_bits(
                e,
                CONJUGATE_MASK,
                [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
            );
            store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_u32(CHAIN_TOLERANCE, 0x3727_c5ac);
            install_validity(e, true);
            install_quaternion_doubles(e);
            e.mem.set_f32(NEAREST_START, 100_000.0);
            for address in [
                SINK_SLOT,
                BEGIN_SLOT,
                END_SLOT,
                DEALLOCATE,
                REPORT_BUILDER_CONSTRUCT,
                REPORT_BUILDER_DESTRUCT,
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                PARAMS_DESTRUCT,
                ROTATION_BETWEEN,
                QUATERNION_SET_MUL_3,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            for address in [REPORT_BUILDER_TEXT, REPORT_BUILDER_BONE] {
                e.register_double(address, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
            }
            let vtable = e.mem.alloc(0x24);
            e.mem.set_u32(vtable + 0xc, SINK_SLOT);
            e.mem.set_u32(vtable + 0x1c, BEGIN_SLOT);
            e.mem.set_u32(vtable + 0x20, END_SLOT);
            let sink = e.mem.alloc(0x10);
            e.mem.set_u32(sink, vtable);
            e.mem.set_u32(REPORT_SINK, sink);
            let allocator_vtable = e.mem.alloc(0x14);
            e.mem.set_u32(allocator_vtable + 0x10, DEALLOCATE);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, allocator_vtable);
            let stack = e.mem.alloc(0x4000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                grow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_BITS;
                let wanted = if capacity == 0 { 4 } else { capacity * 2 };
                grow(e, a[1], wanted, a[2]);
                Ret::default()
            });
            e.register_double(FIND_BONE_WITH_NAME, |e, a| {
                let bones = e.mem.u32(a[0] + 0x18);
                let count = e.mem.u32(a[0] + 0x1c);
                let found = (0..count).find(|&bone| e.mem.u32(bones + 8 * bone) == a[1]);
                Ret {
                    eax: found.unwrap_or(0xffff),
                    ..Ret::default()
                }
            });
            e.register_double(GET_BONE_CHAIN, |e, a| {
                let (start, parents) = (a[2] as u16 as i16, e.mem.u32(a[1] + 0xc));
                let mut chain = vec![];
                let mut bone = a[3] as u16 as i16;
                while bone >= 0 && bone != start {
                    chain.push(bone);
                    bone = e.mem.i16(parents + 2 * bone as u32);
                }
                let reached = bone == start;
                if reached {
                    chain.push(start);
                    chain.reverse();
                    let data = e.mem.alloc(2 * chain.len() as u32);
                    for (index, bone) in chain.iter().enumerate() {
                        e.mem.set_i16(data + 2 * index as u32, *bone);
                    }
                    e.mem.set_u32(a[4], data);
                    e.mem.set_u32(a[4] + 4, chain.len() as u32);
                    e.mem.set_u32(a[4] + 8, chain.len() as u32);
                }
                e.mem.set_u8(a[0], u8::from(reached));
                Ret::default()
            });
            e.register_double(LOCAL_POSE_TO_MODEL_POSE, |e, a| {
                for word in 0..a[0] * 12 {
                    let value = e.mem.u32(a[2] + 4 * word);
                    e.mem.set_u32(a[3] + 4 * word, value);
                }
                Ret::default()
            });
            e.register_double(CHAIN_MAPPING_COPY, |e, a| {
                for word in 0..0x1c {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            let [r, s, h, x, missing] =
                [b"r", b"s", b"h", b"x", b"y"].map(|text| bone_name(e, text));
            let a = skeleton(
                e,
                &[-1, 0, 1],
                &[r, s, h],
                &[[0.0; 4], [0.0, 1.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0]],
            );
            let b = skeleton(
                e,
                &[-1, 0, 1, 2],
                &[r, s, h, x],
                &[
                    [0.0; 4],
                    [0.0, 2.0, 0.0, 0.0],
                    [0.0, 4.0, 0.0, 0.0],
                    [0.0, 5.0, 0.0, 0.0],
                ],
            );
            let params = mapper_params(e, a, b, 0);
            name_list(
                e,
                params,
                0x20,
                &[s, s, h, if case.word(0) == 0 { missing } else { s }],
            );
            name_list(e, params, 0x2c, &[r, r]);
            let (out_a, out_b) = (mapper_output(e), mapper_output(e));

            args![params, out_a, out_b].to_vec()
        })
        .goes_by_address(&[
            0x00ce_9580,
            0x00c8_5750,
            0x00cd_dcf0,
            0x00cd_d390,
            0x00ce_5f90,
            0x00c9_0940,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
            0x00c7_c2b0,
        ])
        .run()
        .assert_same();
    }
}
mod hkaragdollinstance_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollinstance_state;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const POSE_FROM_CURRENT_BODIES: u32 = 0x00ce_18d0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    fn bits(v: Vec4) -> Vec<u32> {
        v.iter().map(|lane| lane.to_bits()).collect()
    }

    fn exe_constants(e: &mut Engine) {
        store_vec(e, 0x010c_71e0, [-0.5; 4]);
        store_vec(e, 0x010c_71b0, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(0x0101_2068, 0.5);
        store_vec(e, 0x010c_7170, [1.0; 4]);
        store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
        store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
        store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
        e.mem.set_f32(0x0101_7d00, 0.001);
        store_bits(e, 0x0101_7d10, [0x7fff_ffff; 4]);
        store_vec(e, 0x0126_7e30, [0.0; 4]);
        e.mem.set_f32(0x0104_da4c, 0.0001);
    }

    fn make_rig(e: &mut Engine, bones: &[(u16, i32)], entity_count: u32, motion: u32) -> Rig {
        let count = bones.len() as u32;
        let instance = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        let parents = e.mem.alloc(2 * count);
        let indices = e.mem.alloc(4 * count);
        let reference = e.mem.alloc(0x30 * count);
        for (k, (parent, body)) in bones.iter().enumerate() {
            let k = k as u32;
            e.mem.set_u16(parents + 2 * k, *parent);
            e.mem.set_i32(indices + 4 * k, *body);
            let unit = 10f32.powi(k as i32);
            let at = reference + 0x30 * k;
            store_vec(e, at, [unit, 2.0 * unit, 3.0 * unit, 0.0]);
            store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, at + 0x20, [k as f32 + 1.0; 4]);
        }
        let data = e.mem.alloc(4 * entity_count.max(1));

        for k in 0..entity_count {
            let entity = e.mem.alloc(0x200);
            e.mem.set_u32(entity + 0xe0, motion);
            e.mem.set_u32(data + 4 * k, entity);
        }
        e.mem.set_u32(skeleton + 0xc, parents);
        e.mem.set_u32(skeleton + 0x1c, count);
        e.mem.set_u32(skeleton + 0x24, reference);
        e.mem.set_u32(instance + 8, data);
        e.mem.set_u32(instance + 0xc, entity_count);
        e.mem.set_u32(instance + 0x20, indices);
        e.mem.set_u32(instance + 0x24, count);
        e.mem.set_u32(instance + 0x2c, skeleton);
        Rig { instance }
    }

    fn put_transform(e: &mut Engine, at: u32, t: Vec4, q: Vec4, s: Vec4) {
        store_vec(e, at, t);
        store_vec(e, at + 0x10, q);
        store_vec(e, at + 0x20, s);
    }

    struct Rig {
        instance: u32,
    }

    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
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

    #[test]
    fn hka_ragdoll_instance_get_pose_model_space() {
        Diff::new(entry!(
            0x00ce_18f0,
            hkaragdollinstance_state::hka_ragdoll_instance_get_pose_model_space(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00ce_18d0, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            exe_constants(e);
            let rig = make_rig(e, &[(0xffff, -1), (0, -1)], 0, 0);
            let out = e.mem.alloc(0x60);
            e.register_double(POSE_FROM_CURRENT_BODIES, move |e, a| {
                assert_eq!(a[1], out);
                put_transform(
                    e,
                    out,
                    [1.0, 2.0, 3.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [2.0, 2.0, 2.0, 1.0],
                );
                put_transform(
                    e,
                    out + 0x30,
                    [4.0, 5.0, 6.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [4.0, 4.0, 4.0, 1.0],
                );
                Ret::default()
            });
            type TransformCalls = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>)>>>;
            let seen: TransformCalls = Rc::default();
            let s = Rc::clone(&seen);
            e.register_double(QUATERNION_SET_MUL, move |e, a| {
                s.borrow_mut().push((a.to_vec(), bits(load_vec(e, a[1]))));
                let sum = add4(load_vec(e, a[1]), load_vec(e, a[2]));
                store_vec(e, a[0], sum);
                Ret::default()
            });
            let transform = e.mem.alloc(0x30);
            put_transform(
                e,
                transform,
                [10.0, 20.0, 30.0 + case.word(0) as f32, 0.0],
                [0.0, 0.0, 0.0, 1.0],
                [2.0, 4.0, 8.0, 1.0],
            );
            args![rig.instance, out, transform].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkarraystreamwriter_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkarraystreamwriter_state;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00ec_61c0;

    const ALLOCATED_SIZE: u32 = 0x77;

    const ALLOCATE_SLOT: u32 = 0x0900_0021;

    const FREE_ARRAY_SLOT: u32 = 0x0900_0023;

    const FREE_BLOCK_SLOT: u32 = 0x0900_0022;

    type Log = Rc<RefCell<Vec<(u32, Words)>>>;

    fn byte_array(e: &mut Engine, contents: &[u8], size: u32, flags: u32) -> u32 {
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(contents.len() as u32 + 1);
        e.mem.write(data, contents);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, flags);
        array
    }

    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let used = e.mem.u32(array + 4) * element;
        let fresh = e.mem.alloc(capacity * element);
        let kept = e.mem.bytes(old, used);
        e.mem.write(fresh, &kept);
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
    }

    fn stream(e: &mut Engine, target: u32, position: u32) -> u32 {
        let object = e.mem.alloc(0x14);
        e.mem.set_u32(object + 8, target);
        e.mem.set_u32(object + 0xc, position);
        object
    }

    type Words = Vec<u32>;

    #[test]
    fn array_stream_writer_clear() {
        Diff::new(entry!(
            0x00d4_68c0,
            hkarraystreamwriter_state::array_stream_writer_clear(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                l.borrow_mut().push((4, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                l.borrow_mut().push((8, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                l.borrow_mut().push((MEM_COPY, a.to_vec()));
                let data = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &data);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(MEM_SET, move |e, a| {
                l.borrow_mut().push((MEM_SET, a.to_vec()));
                for offset in 0..a[2] {
                    e.mem.set_u8(a[0] + offset, a[1] as u8);
                }
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let doubled = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
                regrow(e, a[1], doubled, a[2]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
                l.borrow_mut().push((GET_ALLOCATED_SIZE, a.to_vec()));
                Ret {
                    eax: ALLOCATED_SIZE,
                    ..Ret::default()
                }
            });
            let (_log, _allocator) = (log, allocator);
            let array = byte_array(e, &[9, 9, 9, 9], 4, 2);
            let writer = stream(e, array, 3 - case.word(0));
            args![writer].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkaskeletonmapper_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaskeletonmapper_state;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ALIGNED_TOLERANCE: u32 = 0x0101_3ea4;

    const HALF_LANES: u32 = 0x010c_71d0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const THREE_LANES: u32 = 0x010c_71c0;

    fn add_quaternions(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let sum = add4(load_vec(e, a[1]), load_vec(e, a[2]));
            store_vec(e, a[0], sum);
            Ret::default()
        });
    }

    fn pose(e: &mut Engine, transforms: &[Transform]) -> u32 {
        let at = e.mem.alloc(0x30 * transforms.len().max(1) as u32);
        for (k, transform) in transforms.iter().enumerate() {
            put_transform(e, at + 0x30 * k as u32, *transform);
        }
        at
    }

    type Transform = [Vec4; 3];

    fn at(translation: Vec4, scale: f32) -> Transform {
        [translation, IDENTITY, [scale; 4]]
    }

    fn put_transform(e: &mut Engine, at: u32, transform: Transform) {
        for (k, v) in transform.into_iter().enumerate() {
            store_vec(e, at + 0x10 * k as u32, v);
        }
    }

    const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];

    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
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

    const PLACE_POSE: u32 = 0x00ce_2d10;

    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn get_transform(e: &Engine, at: u32) -> Transform {
        std::array::from_fn(|k| load_vec(e, at + 0x10 * k as u32))
    }

    fn heap(e: &mut Engine, log: &Log) -> (u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let arena = e.mem.alloc(0x1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(SIZED_ALLOCATE_DOUBLE, move |e, a| {
            let size = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SIZED_ALLOCATE_DOUBLE, vec![a[0], size]));
            let rounded = (size + 15) & !15;
            e.mem.set_u32(a[1], rounded);
            Ret {
                eax: e.mem.alloc(rounded),
                ..Ret::default()
            }
        });
        log_calls(e, log, FREE_DOUBLE);
        (router, arena)
    }

    const FREE_DOUBLE: u32 = 0x0900_0010;

    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;

    const NOT_OWNED: u32 = 0x8000_0000;

    const PLACE_BONE: u32 = 0x00ce_2ca0;

    fn mapper(e: &mut Engine, skeleton_a: u32, skeleton_b: u32) -> u32 {
        let me = e.mem.alloc(0x80);
        e.mem.set_u32(me + 0x10, skeleton_a);
        e.mem.set_u32(me + 0x14, skeleton_b);
        for field in [0x20, 0x2c, 0x38] {
            e.mem.set_u32(me + field, NOT_OWNED);
        }
        e.mem.set_u32(me + 0x74, 0x1234);
        me
    }

    fn profile_stream(e: &mut Engine) -> (u32, u32) {
        let buffer = e.mem.alloc(0x400);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 4, buffer);
        e.mem.set_u32(stream + 0xc, buffer);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (buffer, stream)
    }

    fn put_simple(e: &mut Engine, me: u32, entries: &[(i16, i16, Transform)]) {
        let data = e.mem.alloc(0x40 * entries.len().max(1) as u32);
        for (k, (a, b, transform)) in entries.iter().enumerate() {
            let at = data + 0x40 * k as u32;
            e.mem.set_u16(at, *a as u16);
            e.mem.set_u16(at + 2, *b as u16);
            put_transform(e, at + 0x10, *transform);
        }
        e.mem.set_u32(me + 0x18, data);
        e.mem.set_u32(me + 0x1c, entries.len() as u32);
        e.mem.set_u32(me + 0x20, entries.len() as u32);
    }

    fn skeleton(e: &mut Engine, parents: &[u16], locked: &[u8]) -> u32 {
        let at = e.mem.alloc(0x30);
        let list = words16(e, parents);
        e.mem.set_u32(at + 0xc, list);
        let bones = e.mem.alloc(8 * parents.len().max(1) as u32);
        for (k, flag) in locked.iter().enumerate() {
            e.mem.set_u8(bones + 8 * k as u32 + 4, *flag);
        }
        e.mem.set_u32(at + 0x18, bones);
        e.mem.set_u32(at + 0x1c, parents.len() as u32);
        at
    }

    fn words16(e: &mut Engine, values: &[u16]) -> u32 {
        let at = e.mem.alloc(2 * values.len().max(1) as u32);
        for (k, value) in values.iter().enumerate() {
            e.mem.set_u16(at + 2 * k as u32, *value);
        }
        at
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const GET_BONE_CHAIN: u32 = 0x00cd_e3d0;

    fn array_doubles(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
    }

    fn chain_double(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(GET_BONE_CHAIN, move |e, a| {
            let (flag, skeleton, first, last, array) = (a[0], a[1], a[2] as u16, a[3] as u16, a[4]);
            l.borrow_mut().push((
                GET_BONE_CHAIN,
                vec![skeleton, a[2], a[3], e.mem.u32(array), e.mem.u32(array + 8)],
            ));
            let parents = e.mem.u32(skeleton + 0xc);
            let mut chain = Vec::new();
            let mut current = last;
            while (current as i16) > 0 && current != first {
                chain.insert(0, current);
                current = e.mem.u16(parents + 2 * u32::from(current));
            }
            chain.insert(0, first);
            let count = chain.len() as u32;
            if e.mem.u32(array + 8) & CAPACITY_MASK < count {
                let data = e.mem.alloc(2 * count);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, count);
            }
            let data = e.mem.u32(array);
            for (k, bone) in chain.iter().enumerate() {
                e.mem.set_u16(data + 2 * k as u32, *bone);
            }
            e.mem.set_u32(array + 4, count);
            e.mem.set_u8(flag, u8::from((current as i16) >= 0));
            Ret {
                eax: flag,
                ..Ret::default()
            }
        });
    }

    fn empty_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 8, NOT_OWNED);
        array
    }

    fn put_chains(e: &mut Engine, me: u32, entries: &[([u16; 4], Transform, Transform)]) {
        let data = e.mem.alloc(0x70 * entries.len().max(1) as u32);
        for (k, (bones, start, end)) in entries.iter().enumerate() {
            let at = data + 0x70 * k as u32;
            for (n, bone) in bones.iter().enumerate() {
                e.mem.set_u16(at + 2 * n as u32, *bone);
            }
            put_transform(e, at + 0x10, *start);
            put_transform(e, at + 0x40, *end);
        }
        e.mem.set_u32(me + 0x24, data);
        e.mem.set_u32(me + 0x28, entries.len() as u32);
        e.mem.set_u32(me + 0x2c, entries.len() as u32);
    }

    fn grow(e: &mut Engine, array: u32, capacity: u32, size: u32) {
        let new = e.mem.alloc(capacity * size);
        let old = e.mem.u32(array);
        for k in 0..e.mem.u32(array + 4) * size {
            let byte = e.mem.u8(old + k);
            e.mem.set_u8(new + k, byte);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn a_bone_is_placed_on_the_translation_of_the_other_with_the_scale_of_the_other() {
        Diff::new(entry!(0x00ce_2ca0, hkaskeletonmapper_state::a_bone_is_placed_on_the_translation_of_the_other_with_the_scale_of_the_other(u32, Ptr, Ptr, Ptr)))

            .goes_by_address(&[0x00c6_6320]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                add_quaternions(e);
                let a = pose(
                    e,
                    &[[
                        [10.0, 20.0, 30.0, 40.0],
                        [1.0, 2.0, 3.0, 4.0],
                        [2.0, 3.0, 4.0, 1.0],
                    ]],
                );
                let b = pose(
                    e,
                    &[[
                        [1.0, 2.0, 3.0, 4.0],
                        [5.0, 6.0, 7.0, 8.0],
                        [9.0, 9.0, 9.0, 9.0],
                    ]],
                );
                let out = pose(e, &[[[0.0; 4]; 3]]);
                args![0xdead_beefu32+case.word(0), out, a, b].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn without_parents_every_transform_is_put_on_the_one_of_the_same_index() {
        Diff::new(entry!(0x00ce_2d10, hkaskeletonmapper_state::without_parents_every_transform_is_put_on_the_one_of_the_same_index(Ptr, Ptr, Ptr, i32, Ptr)))

            .goes_by_address(&[0x00c6_6320]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                add_quaternions(e);
                let a = pose(
                    e,
                    &[
                        at([1.0, 2.0, 3.0, 4.0], 2.0),
                        at([10.0, 20.0, 30.0, 40.0], 3.0),
                    ],
                );
                let b = pose(
                    e,
                    &[at([5.0, 6.0, 7.0, 8.0], 4.0), at([1.0, 1.0, 1.0, 1.0], 2.0)],
                );
                let out = pose(e, &[[[0.0; 4]; 3]; 2]);
                args![a, b, 0u32, 2i32-case.word(0) as i32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_inverse_variant_builds_the_inverses_in_the_arena_and_gives_it_back() {
        Diff::new(entry!(0x00ce_2f40, hkaskeletonmapper_state::the_inverse_variant_builds_the_inverses_in_the_arena_and_gives_it_back(Ptr, Ptr, Ptr, i32, Ptr)))

            .goes_by_address(&[0x00c8_5750,0x00ce_2d10]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                let log = new_log();
                let (router, _arena) = heap(e, &log);
                let calls = Rc::new(RefCell::new(Vec::new()));
                let cursors = Rc::new(RefCell::new(Vec::new()));
                let inverses = Rc::new(RefCell::new(Vec::new()));
                let (c, k, i) = (Rc::clone(&calls), Rc::clone(&cursors), Rc::clone(&inverses));
                e.register_double(PLACE_POSE, move |e, a| {
                    c.borrow_mut().push(a.to_vec());
                    k.borrow_mut().push(e.mem.u32(router));
                    for index in 0..2 {
                        i.borrow_mut().push(get_transform(e, a[1] + 0x30 * index));
                    }
                    Ret::default()
                });
                let b = pose(
                    e,
                    &[
                        [[1.0, 2.0, 3.0, 4.0], IDENTITY, [2.0, 4.0, 8.0, 3.0]],
                        at([0.0; 4], 1.0),
                    ],
                );
                args![0x111u32, b, 0x222u32, 2i32, 0x333u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_map_pose_local_space() {
        Diff::new(entry!(
            0x00ce_3090,
            hkaskeletonmapper_state::hka_skeleton_mapper_map_pose_local_space(
                Ptr, Ptr, Ptr, Ptr, Ptr, u8
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00ce_2ca0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            store_vec(e, 0x010c_71e0, [-0.5; 4]);
            store_vec(e, THREE_LANES, [3.0; 4]);
            store_vec(e, HALF_LANES, [0.5; 4]);
            store_vec(e, 0x010c_7170, [1.0; 4]);
            store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
            store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
            e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

            let log = new_log();
            let (_router, _arena) = heap(e, &log);
            let (_buffer, _stream) = profile_stream(e);
            log_calls(e, &log, PLACE_BONE);
            let a = skeleton(e, &[0xffff, 0], &[0, 0]);
            let b = skeleton(e, &[0xffff, 0], &[0, 0]);
            let me = mapper(e, a, b);
            put_simple(
                e,
                me,
                &[
                    (0, 1, at([1.0 + case.word(0) as f32; 4], 1.0)),
                    (1, 0, at([2.0; 4], 1.0)),
                ],
            );
            let pose_a = pose(e, &[at([0.0; 4], 1.0); 2]);
            let pose_b = pose(e, &[at([0.0; 4], 1.0); 2]);
            args![me, pose_a, pose_b, 0u32, 0u32, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_skeleton_mapper_initialize_binding_maps() {
        Diff::new(entry!(
            0x00ce_35f0,
            hkaskeletonmapper_state::hka_skeleton_mapper_initialize_binding_maps(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00c9_0940, 0x00cd_e3d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            store_vec(e, 0x010c_71e0, [-0.5; 4]);
            store_vec(e, THREE_LANES, [3.0; 4]);
            store_vec(e, HALF_LANES, [0.5; 4]);
            store_vec(e, 0x010c_7170, [1.0; 4]);
            store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
            store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
            e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

            let log = new_log();
            let (router, _) = heap(e, &log);
            let _allocator = e.mem.u32(router + 0x10);
            array_doubles(e, &log);
            chain_double(e, &log);
            let a = skeleton(e, &[0xffff, 0, 1, 2], &[0; 4]);
            let b = skeleton(e, &[0xffff, 0, 1], &[0; 3]);
            let me = mapper(e, a, b);
            put_simple(
                e,
                me,
                &[
                    (1, 1, at([0.0; 4], 1.0)),
                    (3, 2, at([0.0; 4], 1.0)),
                    (0, 0, at([0.0; 4], 1.0)),
                ],
            );
            put_chains(
                e,
                me,
                &[
                    ([0, 2, 0, 2], at([0.0; 4], 1.0), at([0.0; 4], 1.0)),
                    ([1, 3, 1, 2], at([0.0; 4], 1.0), at([0.0; 4], 1.0)),
                ],
            );

            let list = e.mem.alloc(0x20);
            let bones = words16(e, &[0, 1, 2]);
            e.mem.set_u32(list + 0x10, bones);
            e.mem.set_u32(list + 0x14, 3 - case.word(0));
            let (slots_a, slots_b, bones_b) = (empty_array(e), empty_array(e), empty_array(e));
            args![me, list, slots_a, slots_b, bones_b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_chain_mapping_is_copied_except_the_dwords_at_eight() {
        Diff::new(entry!(0x00ce_4a50, hkaskeletonmapper_state::a_chain_mapping_is_copied_except_the_dwords_at_eight(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                store_vec(e, 0x010c_71e0, [-0.5; 4]);
                store_vec(e, THREE_LANES, [3.0; 4]);
                store_vec(e, HALF_LANES, [0.5; 4]);
                store_vec(e, 0x010c_7170, [1.0; 4]);
                store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
                store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
                store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
                e.mem.set_f32(ALIGNED_TOLERANCE, 0.01);

                let to = e.mem.alloc(0x80);
                let from = e.mem.alloc(0x80);
                for k in 0..0x80 {
                    e.mem.set_u8(to + k, 0xaa);
                    e.mem.set_u8(from + k, k as u8+case.word(0) as u8);
                }
                args![to, from].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkaragdollinstance_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_ragdoll::hkaragdollinstance_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ADD_CONSTRAINT: u32 = 0x00c9_7d30;

    const ADD_ENTITY_BATCH: u32 = 0x00c9_4bd0;

    const UPDATE_COLLISION_FILTER: u32 = 0x00c9_46e0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    fn make_rig(e: &mut Engine, bones: &[(u16, i32)], entity_count: u32, motion: u32) -> Rig {
        let count = bones.len() as u32;
        let instance = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        let parents = e.mem.alloc(2 * count);
        let indices = e.mem.alloc(4 * count);
        let reference = e.mem.alloc(0x30 * count);
        for (k, (parent, body)) in bones.iter().enumerate() {
            let k = k as u32;
            e.mem.set_u16(parents + 2 * k, *parent);
            e.mem.set_i32(indices + 4 * k, *body);
            let unit = 10f32.powi(k as i32);
            let at = reference + 0x30 * k;
            store_vec(e, at, [unit, 2.0 * unit, 3.0 * unit, 0.0]);
            store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, at + 0x20, [k as f32 + 1.0; 4]);
        }
        let data = e.mem.alloc(4 * entity_count.max(1));
        let mut entities = Vec::new();
        for k in 0..entity_count {
            let entity = e.mem.alloc(0x200);
            e.mem.set_u32(entity + 0xe0, motion);
            e.mem.set_u32(data + 4 * k, entity);
            entities.push(entity);
        }
        e.mem.set_u32(skeleton + 0xc, parents);
        e.mem.set_u32(skeleton + 0x1c, count);
        e.mem.set_u32(skeleton + 0x24, reference);
        e.mem.set_u32(instance + 8, data);
        e.mem.set_u32(instance + 0xc, entity_count);
        e.mem.set_u32(instance + 0x20, indices);
        e.mem.set_u32(instance + 0x24, count);
        e.mem.set_u32(instance + 0x2c, skeleton);
        Rig { instance, entities }
    }

    struct Rig {
        instance: u32,

        entities: Vec<u32>,
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const ACCUMULATE_SCALE: u32 = 0x00cd_d600;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const SET_FROM_TRANSFORM_NO_SCALE: u32 = 0x00ce_5070;

    fn add_quaternions(e: &mut Engine) {
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            let sum = add4(load_vec(e, a[1]), load_vec(e, a[2]));
            store_vec(e, a[0], sum);
            Ret::default()
        });
    }

    fn body_doubles(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, move |e, a| {
            l.borrow_mut()
                .push((SET_FROM_TRANSFORM_NO_SCALE, a.to_vec()));
            put_transform(
                e,
                a[0],
                [5.0, 6.0, 7.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
                [1.0; 4],
            );
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ACCUMULATE_SCALE, move |e, a| {
            l.borrow_mut().push((ACCUMULATE_SCALE, a.to_vec()));
            store_vec(e, a[3], [3.0; 4]);
            Ret::default()
        });
    }

    fn exe_constants(e: &mut Engine) {
        store_vec(e, 0x010c_71e0, [-0.5; 4]);
        store_vec(e, 0x010c_71b0, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(0x0101_2068, 0.5);
        store_vec(e, 0x010c_7170, [1.0; 4]);
        store_bits(e, 0x010c_44d0, [0x8000_0000; 4]);
        store_bits(e, 0x010c_4c00, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
        store_bits(e, 0x010c_4c10, [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0]);
        e.mem.set_f32(0x0101_7d00, 0.001);
        store_bits(e, 0x0101_7d10, [0x7fff_ffff; 4]);
        store_vec(e, 0x0126_7e30, [0.0; 4]);
        e.mem.set_f32(0x0104_da4c, 0.0001);
    }

    fn put_transform(e: &mut Engine, at: u32, t: Vec4, q: Vec4, s: Vec4) {
        store_vec(e, at, t);
        store_vec(e, at + 0x10, q);
        store_vec(e, at + 0x20, s);
    }

    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }

    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }

    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

    const QUATERNION_RESCALE: u32 = 0x0056_11c0;

    const SET_POSITION_AND_ROTATION: u32 = 0x00ca_8860;

    fn motion_doubles(e: &mut Engine, log: &Log) -> u32 {
        for address in [LINEAR_DOUBLE, ANGULAR_DOUBLE] {
            let log = Rc::clone(log);
            e.register_double(address, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(bits(load_vec(e, a[1])));
                log.borrow_mut().push((address, words));
                Ret::default()
            });
        }
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, LINEAR_DOUBLE);
        e.mem.set_u32(vtable + 0x44, ANGULAR_DOUBLE);
        vtable
    }

    fn placing_doubles(e: &mut Engine, log: &Log) {
        add_quaternions(e);
        e.register_double(QUATERNION_RESCALE, |e, a| {
            let halved = mul4(load_vec(e, a[0]), [0.5; 4]);
            store_vec(e, a[0], halved);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(SET_POSITION_AND_ROTATION, move |e, a| {
            let mut words = vec![a[0]];
            words.extend(bits(load_vec(e, a[1])));
            words.extend(bits(load_vec(e, a[2])));
            l.borrow_mut().push((SET_POSITION_AND_ROTATION, words));
            Ret::default()
        });
        log_calls(e, log, ENTITY_ACTIVATE);
    }

    const ANGULAR_DOUBLE: u32 = 0x0900_0044;

    const LINEAR_DOUBLE: u32 = 0x0900_0040;

    fn bits(v: Vec4) -> Vec<u32> {
        v.iter().map(|lane| lane.to_bits()).collect()
    }

    pub(crate) fn mul4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x * y)
    }

    const MOTION_APPROX_TRANSFORM_AT: u32 = 0x00c8_6490;

    fn single_bone_doubles(e: &mut Engine, log: &Log) {
        add_quaternions(e);
        let l = Rc::clone(log);
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, move |e, a| {
            let first = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SET_FROM_TRANSFORM_NO_SCALE, vec![a[0], a[1], first]));
            put_transform(
                e,
                a[0],
                [5.0, 6.0, 7.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
                [1.0; 4],
            );
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ACCUMULATE_SCALE, move |e, a| {
            l.borrow_mut().push((ACCUMULATE_SCALE, a.to_vec()));
            store_vec(e, a[3], [3.0; 4]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(MOTION_APPROX_TRANSFORM_AT, move |e, a| {
            l.borrow_mut()
                .push((MOTION_APPROX_TRANSFORM_AT, vec![a[0], a[1]]));
            e.mem.set_u32(a[2], 0x1234);
            Ret::default()
        });
    }

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const CLONE_CONSTRAINT: u32 = 0x00cf_3fa0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const CLONE_BODY_DOUBLE: u32 = 0x0900_0018;

    fn heap(e: &mut Engine, log: &Log) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let arena = e.mem.alloc(0x400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            l.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let l = Rc::clone(log);
        e.register_double(SIZED_ALLOCATE_DOUBLE, move |e, a| {
            let size = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SIZED_ALLOCATE_DOUBLE, vec![a[0], size]));
            let rounded = (size + 15) & !15;
            e.mem.set_u32(a[1], rounded);
            Ret {
                eax: e.mem.alloc(rounded),
                ..Ret::default()
            }
        });
        log_calls(e, log, FREE_DOUBLE);
    }

    const ALLOCATE_DOUBLE: u32 = 0x0900_0004;

    const FREE_DOUBLE: u32 = 0x0900_0010;

    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;

    #[test]
    fn hka_ragdoll_instance_add_to_world() {
        Diff::new(entry!(0x00ce_1680, hkaragdollinstance_vector::hka_ragdoll_instance_add_to_world(Ptr, Ptr, u8) -> u32))
            .goes_by_address(&[ADD_ENTITY_BATCH, ADD_CONSTRAINT, UPDATE_COLLISION_FILTER])
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = Log::default();
                let rig = make_rig(e, &[(0xffff, 0)], 2, 0);
                let mode = case.word(0);
                if mode < 2 {
                    e.mem.set_u32(rig.entities[0] + 8, 0x7000);
                } else {
                    let constraints = e.mem.alloc(8);
                    e.mem.set_u32(constraints, 0x9001);
                    e.mem.set_u32(constraints + 4, 0x9002);
                    e.mem.set_u32(rig.instance + 0x14, constraints);
                    e.mem.set_u32(rig.instance + 0x18, 2);
                }
                for address in [ADD_ENTITY_BATCH, ADD_CONSTRAINT, UPDATE_COLLISION_FILTER] {
                    log_calls(e, &log, address);
                }
                let update_filters = u32::from(mode == 0 || mode == 3);
                args![rig.instance, 0x5000u32, update_filters].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_pose_takes_bodies_where_there_are_and_composes_the_rest_from_the_parent() {
        Diff::new(entry!(0x00ce_1760, hkaragdollinstance_vector::the_pose_takes_bodies_where_there_are_and_composes_the_rest_from_the_parent(Ptr, Ptr, Ptr, Ptr)))
            .goes_by_address(&[0x00c6_6320, 0x00ce_5070, 0x00cd_d600])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                exe_constants(e);
                let log = Log::default();
                let rig = make_rig(e, &[(0xffff, -1), (0, 0), (1, -1)], 1, 0);
                add_quaternions(e);
                body_doubles(e, &log);
                let root = e.mem.alloc(0x30);
                put_transform(
                    e,
                    root,
                    [1000.0+case.word(0) as f32, 0.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [2.0, 2.0, 2.0, 1.0],
                );
                let out = e.mem.alloc(0x90);
                args![rig.instance, out, root, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move() {
        Diff::new(entry!(0x00ce_1ad0, hkaragdollinstance_vector::placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move(Ptr, Ptr, Ptr)))
            .goes_by_address(&[0x00c6_6320, 0x0056_11c0, 0x00ca_8860, 0x00c9_c1d0])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                exe_constants(e);
                let log = Log::default();
                let motion = motion_doubles(e, &log);
                placing_doubles(e, &log);
                let rig = make_rig(e, &[(0xffff, 0), (0, 1), (1, -1)], 2, motion);
                let (a, b) = (rig.entities[0], rig.entities[1]);

                store_vec(e, a + 0x1c0, [f32::NAN, 0.0, 0.0, 0.0]);
                store_vec(e, b + 0x1b0, [0.0, 5.0, 0.0, 0.0]);
                store_vec(e, b + 0x1c0, [0.0005, 0.0, 0.0, 0.0]);
                let pose = e.mem.alloc(0x90);
                put_transform(
                    e,
                    pose,
                    [1.0, 2.0, 3.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [1.0; 4],
                );
                put_transform(
                    e,
                    pose + 0x30,
                    [4.0, 5.0, 6.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [3.0; 4],
                );
                let transform = e.mem.alloc(0x30);
                put_transform(
                    e,
                    transform,
                    [10.0+case.word(0) as f32, 0.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [2.0; 4],
                );
                args![rig.instance, pose, transform].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn a_bone_pose_comes_from_its_body_or_from_the_parent_by_recursion() {
        Diff::new(entry!(0x00ce_2000, hkaragdollinstance_vector::a_bone_pose_comes_from_its_body_or_from_the_parent_by_recursion(Ptr, i32, Ptr)))
            .goes_by_address(&[0x00c6_6320])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                exe_constants(e);
                let log = Log::default();
                single_bone_doubles(e, &log);
                let rig = make_rig(e, &[(0xffff, -1), (0, 0), (1, -1)], 1, 0);
                let _body = rig.entities[0];
                let out = e.mem.alloc(0x30);
                args![rig.instance, case.word(0), out].to_vec()
            })
            .goes_by_address(&[0x00ce_5070, 0x00cd_d600])
            .run()
            .assert_same();
    }

    #[test]
    fn a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then() {
        Diff::new(entry!(
            0x00ce_2150,
            hkaragdollinstance_vector::a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then(
                Ptr, i32, f32, Ptr
            )
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            exe_constants(e);
            let log = Log::default();
            single_bone_doubles(e, &log);
            let rig = make_rig(e, &[(0xffff, -1), (0, 0), (1, -1)], 1, 0);
            let _body = rig.entities[0];
            let out = e.mem.alloc(0x30);
            args![rig.instance, 0u32, 1.5f32 + case.word(0) as f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_ragdoll_instance_clone() {
        Diff::new(entry!(0x00ce_2730, hkaragdollinstance_vector::hka_ragdoll_instance_clone(Ptr, Ptr) -> Ptr))
            .goes_by_address(&[0x00c8_5750, 0x00ce_2510])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = Log::default();
                heap(e, &log);
                log_calls(e, &log, ADD_REFERENCE);
                log_calls(e, &log, REMOVE_REFERENCE);
                let rig = make_rig(e, &[(0xffff, 0), (0, 1)], 2, 0);
                let (first, second) = (rig.entities[0], rig.entities[1]);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x18, CLONE_BODY_DOUBLE);
                for entity in [first, second] {
                    e.mem.set_u32(entity, vtable);
                }
                let l = Rc::clone(&log);
                let made = Rc::new(RefCell::new(0xb0));
                e.register_double(CLONE_BODY_DOUBLE, move |_, a| {
                    l.borrow_mut().push((CLONE_BODY_DOUBLE, a.to_vec()));
                    *made.borrow_mut() += 1;
                    Ret {
                        eax: *made.borrow(),
                        ..Ret::default()
                    }
                });
                let l = Rc::clone(&log);
                e.register_double(CLONE_CONSTRAINT, move |_, a| {
                    l.borrow_mut().push((CLONE_CONSTRAINT, a.to_vec()));
                    Ret {
                        eax: 0xd1,
                        ..Ret::default()
                    }
                });
                let constraints = e.mem.alloc(4);
                e.mem.set_u32(constraints, 0xc0);
                e.mem.set_u32(rig.instance + 0x14, constraints);
                e.mem.set_u32(rig.instance + 0x18, 1);
                args![rig.instance, 0x5000u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00cf_3fa0])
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
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
