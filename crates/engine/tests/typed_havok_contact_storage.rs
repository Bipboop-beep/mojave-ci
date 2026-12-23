//! Differential fixtures for contact serialization and shape displays.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpshapecollectionagent_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapecollectionagent_collection;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    fn agent_with_pairs(e: &mut Engine, pairs: &[(u32, u32)], capacity: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(8 * capacity.max(1));
        for (index, (key, agent)) in pairs.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *key);
            e.mem.set_u32(data + 8 * index as u32 + 4, *agent);
        }
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x10, pairs.len() as u32);
        e.mem.set_u32(this + 0x14, capacity);
        this
    }

    fn collection(e: &mut Engine, keys: &'static [u32], log: &Log) -> u32 {
        e.register_double(COLLECTION_FIRST_KEY, move |_, _| Ret {
            eax: keys.first().copied().unwrap_or(u32::MAX),
            ..Ret::default()
        });
        e.register_double(COLLECTION_NEXT_KEY, move |_, a| {
            let at = keys.iter().position(|k| *k == a[1]).unwrap();
            Ret {
                eax: keys.get(at + 1).copied().unwrap_or(u32::MAX),
                ..Ret::default()
            }
        });
        let sink = log.clone();
        e.register_double(COLLECTION_CHILD, move |_, a| {
            sink.borrow_mut().push(("child", vec![a[1], a[2]]));

            Ret {
                eax: a[2] + 0x100,
                ..Ret::default()
            }
        });
        object(
            e,
            8,
            &[
                (8, COLLECTION_FIRST_KEY),
                (0xc, COLLECTION_NEXT_KEY),
                (0x14, COLLECTION_CHILD),
            ],
        )
    }

    fn entry_with(e: &mut Engine, collection: u32) -> Ptr {
        let owner = object(e, 8, &[(0x10, OWNER_SLOT_10)]);
        e.register_double(OWNER_SLOT_10, move |_, _| Ret {
            eax: collection,
            ..Ret::default()
        });
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry, owner);
        e.mem.set_u32(entry + 8, 0xe8e8);
        Ptr::new(entry)
    }

    fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for &(slot, target) in slots {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    const COLLECTION_CHILD: u32 = 0x0900_0114;

    const COLLECTION_FIRST_KEY: u32 = 0x0900_0108;

    const COLLECTION_NEXT_KEY: u32 = 0x0900_010c;

    const OWNER_SLOT_10: u32 = 0x0900_0110;

    fn static_scene(e: &mut Engine, log: &Log, table_offset: u32) -> (Ptr, u32, u32) {
        let collection = collection(e, &[4, 6, 8], log);
        let first = entry_with(e, collection);
        let second_object = e.mem.alloc(0x20);
        e.mem.set_u32(second_object + 0xc, 2);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, second_object);
        let dispatcher = e.mem.alloc(0x1000);
        e.register_double(COLLECTION_CHILD, move |e, a| {
            let child = a[2] + 0x100;
            e.mem.set_u32(child + 0xc, a[1] - 4);
            Ret {
                eax: child,
                ..Ret::default()
            }
        });
        for (type_word, index) in [(0u32, 1u8), (4, 2)] {
            e.mem
                .set_u8(dispatcher + 0x20 * (type_word + 0xd) + 2, index);
        }
        for (index, target) in [(1u32, DISPATCHED), (2, DISPATCHED + 4)] {
            e.mem
                .set_u32(dispatcher + table_offset + 0x14 * index, target);
        }
        for target in [DISPATCHED, DISPATCHED + 4] {
            let sink = log.clone();
            e.register_double(target, move |e, a| {
                let mut words = vec![target];
                words.extend((0..4).map(|i| e.mem.u32(a[0] + 4 * i)));
                words.extend(&a[1..]);
                sink.borrow_mut().push(("dispatched", words));
                Ret::default()
            });
        }
        let filter_owner = e.mem.alloc(0x20);
        let filter_table = e.mem.alloc(0x20);
        e.mem.set_u32(filter_table + 4, FILTER_SLOT_4);
        e.mem.set_u32(filter_owner + 0xc, filter_table);
        let third = e.mem.alloc(0x20);
        e.mem.set_u32(third, dispatcher);
        e.mem.set_u32(third + 0xc, filter_owner);
        let sink = log.clone();
        e.register_double(FILTER_SLOT_4, move |e, a| {
            e.mem.set_u8(a[1], u8::from(a[6] != 6));
            sink.borrow_mut().push(("filter", a.to_vec()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        (first, second, third)
    }

    const DISPATCHED: u32 = 0x0900_0400;

    const FILTER_SLOT_4: u32 = 0x0900_0304;

    const DISPATCH_TABLE: u32 = 0x9ac;

    #[test]
    fn hkp_shape_collection_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_37a0,
            hkpshapecollectionagent_collection::hkp_shape_collection_agent_process_collision(
                Ptr, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let records: u32 = 4;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(32);
            let area = e.mem.alloc(12 * records.max(1));
            e.mem.set_u32(stream + 4, area);
            e.mem.set_u32(stream + 12, area);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log: Log = Rc::new(RefCell::new(vec![]));
            let collection = collection(e, &[], &log);
            let entry = entry_with(e, collection);
            let sink = log.clone();
            let (slot, double) = (0x18, 0x0900_0218);
            e.register_double(double, move |e, a| {
                let record = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect::<Vec<_>>();
                let mut words = vec![a[0]];
                words.extend(record);
                words.extend(&a[2..]);
                sink.borrow_mut().push(("agent", words));
                Ret::default()
            });
            let agent_a = object(e, 8, &[(slot, double)]);
            let agent_b = object(e, 8, &[(slot, double)]);
            let this = agent_with_pairs(
                e,
                &[(5, agent_a), (9, agent_b)][..1 + case.word(0) as usize],
                2,
            );
            args![this, entry, 1u32, 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_collection_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d4_3880,
            hkpshapecollectionagent_collection::hkp_shape_collection_agent_get_closest_points(
                Ptr, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let records: u32 = 4;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(32);
            let area = e.mem.alloc(12 * records.max(1));
            e.mem.set_u32(stream + 4, area);
            e.mem.set_u32(stream + 12, area);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log: Log = Rc::new(RefCell::new(vec![]));
            let collection = collection(e, &[], &log);
            let entry = entry_with(e, collection);
            let sink = log.clone();
            let (slot, double) = (0x10, 0x0900_0210);
            e.register_double(double, move |e, a| {
                let record = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect::<Vec<_>>();
                let mut words = vec![a[0]];
                words.extend(record);
                words.extend(&a[2..]);
                sink.borrow_mut().push(("agent", words));
                Ret::default()
            });
            let agent_a = object(e, 8, &[(slot, double)]);
            let agent_b = object(e, 8, &[(slot, double)]);
            let this = agent_with_pairs(
                e,
                &[(5, agent_a), (9, agent_b)][..1 + case.word(0) as usize],
                2,
            );
            args![this, entry, 1u32, 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_static_closest_points_walk_dispatches_through_the_table_at_0x9a8() {
        Diff::new(entry!(
            0x00d4_3960,
            hkpshapecollectionagent_collection::the_static_closest_points_walk_dispatches_through_the_table_at_0x9a8(Ptr, Ptr, Ptr, u32)
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let records: u32 = 4;
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(32);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 12, area);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _start) = (stream, area);
                let log: Log = Rc::new(RefCell::new(vec![]));
                let (first, second, third) = static_scene(e, &log, 0x9a8);

                let fourth = e.mem.alloc(8);
                e.mem.set_u8(fourth + 4, case.word(0) as u8);
                args![first, second, third, fourth].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_filtered_keys_are_dispatched_through_the_table() {
        Diff::new(entry!(
            0x00d4_3b90,
            hkpshapecollectionagent_collection::the_filtered_keys_are_dispatched_through_the_table(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let records: u32 = 4;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(32);
            let area = e.mem.alloc(12 * records.max(1));
            e.mem.set_u32(stream + 4, area);
            e.mem.set_u32(stream + 12, area);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let (_stream, _start) = (stream, area);
            let log: Log = Rc::new(RefCell::new(vec![]));
            let collection = collection(e, &[4, 6, 8], &log);
            let first = entry_with(e, collection);

            let second_object = e.mem.alloc(0x20);
            e.mem.set_u32(second_object + 0xc, 2);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, second_object);

            let dispatcher = e.mem.alloc(0x1000);

            e.register_double(COLLECTION_CHILD, move |e, a| {
                let child = a[2] + 0x100;
                e.mem.set_u32(child + 0xc, a[1] - 4);
                Ret {
                    eax: child,
                    ..Ret::default()
                }
            });

            for (type_word, index) in [(0u32, 1u8), (4, 2)] {
                e.mem
                    .set_u8(dispatcher + 0x20 * (type_word + 0xd) + 2, index);
            }

            for (index, target) in [(1u32, DISPATCHED), (2, DISPATCHED + 4)] {
                e.mem
                    .set_u32(dispatcher + DISPATCH_TABLE + 0x14 * index, target);
            }
            let seen = Rc::new(RefCell::new(vec![]));
            for target in [DISPATCHED, DISPATCHED + 4] {
                let sink = seen.clone();
                e.register_double(target, move |e, a| {
                    let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
                    sink.borrow_mut().push((target, record, a[1..].to_vec()));
                    Ret::default()
                });
            }
            let filter_owner = e.mem.alloc(0x20);
            let filter_table = e.mem.alloc(0x20);
            e.mem.set_u32(filter_table + 4, FILTER_SLOT_4);
            e.mem.set_u32(filter_owner + 0xc, filter_table);
            let third = e.mem.alloc(0x20);
            e.mem.set_u32(third, dispatcher);
            e.mem.set_u32(third + 0xc, filter_owner);
            let sink = log.clone();
            e.register_double(FILTER_SLOT_4, move |e, a| {
                let enabled = a[6] != 6;
                e.mem.set_u8(a[1], u8::from(enabled));
                sink.borrow_mut().push(("filter", a.to_vec()));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            args![first, second, third, 0xaau32 + case.word(0), 0xbbu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_static_penetrations_walk_stops_when_the_flag_is_set() {
        Diff::new(entry!(
            0x00d4_3dc0,
            hkpshapecollectionagent_collection::the_static_penetrations_walk_stops_when_the_flag_is_set(Ptr, Ptr, Ptr, u32)
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let records: u32 = 4;
                e.map(0x0126_8000, 0x1000);
                let stream = e.mem.alloc(32);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 12, area);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _start) = (stream, area);
                let log: Log = Rc::new(RefCell::new(vec![]));
                let (first, second, third) = static_scene(e, &log, 0x9a4);
                let fourth = e.mem.alloc(8);
                e.mem.set_u8(fourth + 4, case.word(0) as u8);
                args![first, second, third, fourth].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpshapeinfoclass_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapeinfoclass_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    fn install_info(e: &mut Engine) -> EventLog {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut slots = vec![0u32; 8];
        slots[4] = BLOCK_FREE_DOUBLE;
        let vtable = 0x0900_0100;
        e.put_vtable(vtable, &slots);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(BLOCK_FREE_DOUBLE, move |_, a| {
            free_log.borrow_mut().push(vec![2, a[1], a[2]]);
            Ret::default()
        });
        let string_log = Rc::clone(&log);
        e.register_double(STRING_PTR_DESTRUCTOR, move |_, a| {
            string_log.borrow_mut().push(vec![1, a[0]]);
            Ret::default()
        });
        let release_log = Rc::clone(&log);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            release_log.borrow_mut().push(vec![3, a[0]]);
            Ret::default()
        });
        log
    }

    const BLOCK_FREE_DOUBLE: u32 = 0x0900_0021;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkp_shape_info_destructor() {
        Diff::new(entry!(
            0x00e0_0830,
            hkpshapeinfoclass_dispatch::hkp_shape_info_destructor(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install_info(e);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, 0x7000);
            e.mem.set_u32(this + 0x10, 0x5000);
            e.mem.set_u32(this + 0x14, 2);
            e.mem.set_u32(this + 0x18, 0x4000_0005);
            e.mem.set_u32(this + 0x1c, 0x6000);
            e.mem.set_u32(this + 0x20, 9 + case.word(0));
            e.mem.set_u32(this + 0x24, 0x4000_0003);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpshapedisplaybuilder_display_shapes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapedisplaybuilder_display_shapes;
    #[test]
    fn hkp_shape_display_builder_build_shape_display() {
        Diff::new(entry!(
            0x00dd_fd10,
            hkpshapedisplaybuilder_display_shapes::hkp_shape_display_builder_build_shape_display(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let builder = e.mem.alloc(64);
            let shape = e.mem.alloc(96);
            let transform = e.mem.alloc(64);
            let out = e.mem.alloc(16);
            let data = e.mem.alloc(16);
            let router = e.mem.alloc(32);
            let heap = e.mem.alloc(8);
            let vt = e.mem.alloc(8);
            let block = e.mem.alloc(0x80);
            e.mem.set_u32(router + 16, heap);
            e.mem.set_u32(heap, vt);
            e.mem.set_u32(vt + 4, 0x0300_0014);
            e.mem.set_u32(out, data);
            e.mem.set_u32(out + 8, 4);
            e.mem.set_u32(shape + 12, 4);
            e.mem.set_f32(shape + 16, 0.5 + case.word(0) as f32);
            for i in 0..3 {
                e.mem.set_f32(shape + 32 + 4 * i, (i + 1) as f32);
                e.mem.set_f32(transform + 20 * i, 1.0);
            }
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x0300_0014, move |_, _| block.into_ret());
            e.register_double(0x00de_1f50, |e, a| {
                let x = e.mem.u32(a[1]);
                e.mem.set_u32(a[0] + 0x50, x);
                a[0].into_ret()
            });
            e.register_double(0x00c6_cd60, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![builder, shape, transform, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsavecontactpointsendianutil_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpsavecontactpointsendianutil_geometry;
    use engine_typed::havok::HAVOK;
    fn bytes(e: &Engine, at: u32, len: u32) -> Vec<u8> {
        (0..len).map(|index| e.mem.u8(at + index)).collect()
    }

    fn numbered(e: &mut Engine, len: u32) -> u32 {
        let block = e.mem.alloc(len + 0x10);
        for index in 0..len {
            e.mem.set_u8(block + index, (index + 1) as u8);
        }
        block
    }

    #[test]
    fn the_counted_block_swaps_records_then_trailing_words() {
        Diff::new(entry!(
            0x00e0_6010,
            hkpsavecontactpointsendianutil_geometry::the_counted_block_swaps_records_then_trailing_words(Ptr)
        ))
            .family(&HAVOK)
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                type Cases = [(u8, u8, u8, Vec<(usize, usize)>); 3];
                let cases: Cases = [
                    (
                        1,
                        2,
                        2,
                        vec![(6, 2), (0xe, 2), (0x14, 2), (0x16, 2), (0x18, 2)],
                    ),
                    (1, 2, 0, vec![(4, 2), (6, 2), (8, 2)]),
                    (0, 0, 0, vec![]),
                ];
                let (first, second, records, _groups) = cases[case.word(0) as usize].clone();

                e.map(0x0100_0000, 0x0030_0000);

                let block = numbered(e, 0x40);
                e.mem.set_u8(block, first);
                e.mem.set_u8(block + 1, second);
                e.mem.set_u8(block + 2, records);
                let _before = bytes(e, block, 0x40);
                args![block].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpshapedisplayviewer_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapedisplayviewer_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_PROPERTY: u32 = 0x00c6_d840;

    fn body_with(e: &mut Engine, props: &[(u32, u32)]) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(16 * props.len().max(1) as u32);
        for (index, (key, value)) in props.iter().enumerate() {
            e.mem.set_u32(records + 16 * index as u32, *key);
            e.mem.set_u32(records + 16 * index as u32 + 8, *value);
        }
        e.mem.set_u32(body + 0x78, records);
        e.mem.set_i32(body + 0x7c, props.len() as i32);
        body
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn properties(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(GET_PROPERTY, move |e, a| {
            log.borrow_mut().push((GET_PROPERTY, a.to_vec()));
            let records = e.mem.u32(a[0] + 0x78);
            let count = e.mem.i32(a[0] + 0x7c);
            let mut value = [0, 0];
            for index in 0..count.max(0) as u32 {
                if e.mem.u32(records + 16 * index) == a[2] {
                    value = [
                        e.mem.u32(records + 16 * index + 8),
                        e.mem.u32(records + 16 * index + 0xc),
                    ];
                    break;
                }
            }
            e.mem.set_u32(a[1], value[0]);
            e.mem.set_u32(a[1] + 4, value[1]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn property_choice_takes_the_first_record_that_is_present() {
        Diff::new(entry!(
            0x00d6_52c0,
            hkpshapedisplayviewer_geometry::property_choice_takes_the_first_record_that_is_present(Ptr, u8, Ptr) -> u32
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
            ])])
            .setup(|e, case| {
                type Cases = Vec<(Vec<(u32, u32)>, u8, u32, u8)>;
                let cases: Cases = vec![
                    (vec![(0x1234, 7), (0x1235, 8), (0x1135, 9)], 1, 7, 0),
                    (vec![(0x1234, 7), (0x1235, 8), (0x1135, 9)], 0, 8, 0),
                    (vec![(0x1234, 0), (0x1235, 8)], 1, 0, 1),
                    (vec![(0x1234, 5)], 0, 0, 0),
                    (vec![(0x1235, 0), (0x1135, 9)], 0, 0, 1),
                    (vec![(0x1135, 9)], 1, 9, 0),
                    (vec![(0x1135, 0)], 0, 0, 1),
                    (vec![], 1, 0, 0),
                    (vec![(0x1234, 3), (0x1135, 9)], 1, 3, 0),
                    (vec![(0x1136, 3)], 1, 0, 0),
                ];
                let (records, use_first, _answer, _out_byte) = cases[case.word(0) as usize].clone();

                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                properties(e, &log);
                let object = body_with(e, &records);
                let out = e.mem.alloc(4);
                e.mem.set_u8(out, 0xee);
                args![object, use_first, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpsavecontactpointsutil_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpsavecontactpointsutil_group;
    use engine_typed::havok::HAVOK;
    const PROCESSES: [u32; 9] = [
        0x00d3_fe90,
        0x00d3_9390,
        0x00d4_1a30,
        0x00d4_0d80,
        0x00d3_2cd0,
        0x00da_6eb0,
        0x00d2_d890,
        0x00d3_5770,
        0x00d3_65d0,
    ];

    fn context_with_agent(e: &mut Engine, slot: u8, process: u32) -> u32 {
        let table = e.mem.alloc(0x2000);
        e.mem
            .set_u32(table + 0x16dc + 0x50 * u32::from(slot), process);
        let context = e.mem.alloc(8);
        e.mem.set_u32(context, table);
        context
    }

    fn entry_of(e: &mut Engine, kind: u8, slot: u8, size: u8) -> u32 {
        let entry = e.mem.alloc(0x80);
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, slot);
        e.mem.set_u8(entry + 3, size);
        entry
    }

    #[test]
    fn hkp_save_contact_points_util_destroy_old_entry() {
        Diff::new(entry!(
            0x00dc_d6a0,
            hkpsavecontactpointsutil_group::hkp_save_contact_points_util_destroy_old_entry(u32, Ptr, u32, u32, Ptr) -> u32
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let context = context_with_agent(e, 2, PROCESSES[3]);
                let kind = [0u8, 1, 3, 5, 6, 12][case.word(0) as usize];
                let entry = entry_of(e, kind, 2, 0);
                args![4u32, context, 0u32, 0u32, entry].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpshapecollection_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapecollection_group;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MONITOR_SLOT: u32 = 0x0126_835c;

    const NO_KEY: u32 = 0xffff_ffff;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CHILD_CAST: u32 = 0x0a10_0012;

    fn rig(e: &mut Engine, children: u32) -> (u32, u32) {
        e.map(0x0104_e000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let mut slots = vec![0u32; 8];
        slots[8 / 4] = FIRST_KEY;
        slots[0xc / 4] = NEXT_KEY;
        slots[0x14 / 4] = GET_CHILD;
        e.put_vtable(CONTAINER_VTABLE, &slots);
        let mut child_slots = vec![0u32; 0x10];
        child_slots[0xc / 4] = CHILD_PROJECTION;
        child_slots[0x20 / 4] = CHILD_CAST;
        e.put_vtable(CHILD_VTABLE, &child_slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x10, CONTAINER_VTABLE);
        let child = e.mem.alloc(0x10);
        e.mem.set_u32(child, CHILD_VTABLE);
        e.register_double(FIRST_KEY, move |_, _| Ret {
            eax: if children == 0 { NO_KEY } else { 0 },
            ..Ret::default()
        });

        e.register_double(NEXT_KEY, move |_, a| Ret {
            eax: if a[1] + 1 < children {
                a[1] + 1
            } else {
                NO_KEY
            },
            ..Ret::default()
        });
        e.register_double(GET_CHILD, move |_, _| Ret {
            eax: child,
            ..Ret::default()
        });

        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.mem.set_u32(MONITOR_SLOT, 3);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (this, stream)
    }

    const CHILD_PROJECTION: u32 = 0x0a10_0011;

    const CHILD_VTABLE: u32 = 0x0a00_1000;

    const CONTAINER_VTABLE: u32 = 0x0a00_0000;

    const FIRST_KEY: u32 = 0x0a10_0001;

    const GET_CHILD: u32 = 0x0a10_0003;

    const NEXT_KEY: u32 = 0x0a10_0002;

    #[test]
    fn walk_without_a_filter_remembers_the_last_hitting_key() {
        Diff::new(entry!(
            0x00d2_1450,
            hkpshapecollection_group::walk_without_a_filter_remembers_the_last_hitting_key(Ptr, Ptr, Ptr, Ptr) -> Ptr
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let (this, _stream) = rig(e, 3);
                let input = e.mem.alloc(0x40);
                let output = e.mem.alloc(0x80);
                e.mem.set_u32(output + 0x40, 5);
                let casts = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&casts);
                let keys_seen = Rc::new(RefCell::new(0u32));
                let hit_count = 2 - case.word(0);
                e.register_double(CHILD_CAST, move |e, a| {
                    log.borrow_mut().push((a[2], a[3], e.mem.u32(a[3] + 0x40)));
                    let mut n = keys_seen.borrow_mut();

                    e.mem.set_u8(a[1], u8::from(*n < hit_count));
                    *n += 1;
                    Ret::default()
                });
                let out = e.mem.alloc(4);
                args![this, out, input, output].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpshape_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshape_link;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF_VECTOR: u32 = 0x010c_71d0;

    const LANE_MASK_VECTORS: u32 = 0x0126_8460;

    const RAY_LANE_MASKS: u32 = 0x010c_92e0;

    const SIGN_MASK_VECTOR: u32 = 0x010c_44d0;

    const CAST_RAY_SLOT: u32 = 0x0900_0020;

    const GET_AABB_SLOT: u32 = 0x0900_001c;

    fn bundle(e: &mut Engine) -> u32 {
        let bundle = e.mem.alloc(0x70);
        for n in 0..4u32 {
            for (group, base) in [(0u32, 0.0f32), (0x30, 30.0)] {
                for axis in 0..3u32 {
                    let value = base + 10.0 * axis as f32 + n as f32;
                    e.mem.set_f32(bundle + group + 0x10 * axis + 4 * n, value);
                }
            }
        }
        e.mem.set_u32(bundle + 0x60, 0x11);
        e.mem.set_u32(bundle + 0x64, 0x22);
        bundle
    }

    fn cast_double(e: &mut Engine, outputs: u32, hitting: &'static [u32]) -> Casts {
        let casts: Casts = Rc::new(RefCell::new(vec![]));
        let sink = casts.clone();
        e.register_double(CAST_RAY_SLOT, move |e, a| {
            let words = (0..10).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
            sink.borrow_mut().push((words, a[3]));
            let ray = (a[3] - outputs) / 0x50;
            e.mem.set_u8(a[1], u8::from(hitting.contains(&ray)));
            Ret::default()
        });
        casts
    }

    fn lanes(e: &mut Engine, signs: [bool; 4]) -> u32 {
        let lanes = e.mem.alloc(16);
        for (i, negative) in signs.into_iter().enumerate() {
            e.mem
                .set_u32(lanes + 4 * i as u32, if negative { 0x8000_0000 } else { 0 });
        }
        lanes
    }

    type Casts = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;

    #[test]
    fn hkp_shape_cast_ray_bundle_impl() {
        Diff::new(entry!(
            0x00c9_e400,
            hkpshape_link::hkp_shape_cast_ray_bundle_impl(Ptr, Ptr, Ptr, u32, Ptr) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            for page in [0x010c_9000, 0x010c_7000, 0x010c_4000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for (i, mask) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * i as u32, mask);
            }
            for lane in 0..4 {
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(SIGN_MASK_VECTOR + 4 * lane, 0x8000_0000);
            }

            for mask in 0..16u32 {
                for lane in 0..4 {
                    e.mem
                        .set_u32(LANE_MASK_VECTORS + 16 * mask + 4 * lane, mask);
                }
            }
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x1c, GET_AABB_SLOT);
            e.mem.set_u32(table + 0x20, CAST_RAY_SLOT);
            let shape = e.mem.alloc(8);
            e.mem.set_u32(shape, table);

            let bundle = bundle(e);
            let outputs = e.mem.alloc(0x50 * 4);
            let lanes = lanes(e, [true, false, case.word(0) != 0, true]);
            let result = e.mem.alloc(16);
            let _casts = cast_double(e, outputs, &[2]);
            args![shape, result, bundle, outputs, lanes].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshape_object;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF_VECTOR: u32 = 0x010c_71d0;

    const LANE_MASK_VECTORS: u32 = 0x0126_8460;

    const RAY_LANE_MASKS: u32 = 0x010c_92e0;

    const SIGN_MASK_VECTOR: u32 = 0x010c_44d0;

    const CAST_RAY_SLOT: u32 = 0x0900_0020;

    const GET_AABB_SLOT: u32 = 0x0900_001c;

    fn direction(e: &mut Engine, values: [f32; 3]) -> u32 {
        let direction = e.mem.alloc(16);
        for (i, value) in values.into_iter().enumerate() {
            e.mem.set_f32(direction + 4 * i as u32, value);
        }
        direction
    }

    fn projection_scene(e: &mut Engine, min: [f32; 3], max: [f32; 3]) -> Rc<RefCell<Vec<u32>>> {
        let seen = Rc::new(RefCell::new(vec![]));
        let sink = seen.clone();
        e.register_double(GET_AABB_SLOT, move |e, a| {
            let identity: Vec<u32> = (0..16).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            sink.borrow_mut().extend(identity);
            sink.borrow_mut().push(a[2]);
            for lane in 0..3u32 {
                e.mem.set_f32(a[3] + 4 * lane, min[lane as usize]);
                e.mem.set_f32(a[3] + 0x10 + 4 * lane, max[lane as usize]);
            }
            Ret::default()
        });
        seen
    }

    #[test]
    fn hkp_shape_get_maximum_projection() {
        Diff::new(
            entry!(0x00c9_e560, hkpshape_object::hkp_shape_get_maximum_projection(Ptr, Ptr) -> f32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            for page in [0x010c_9000, 0x010c_7000, 0x010c_4000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for (i, mask) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * i as u32, mask);
            }
            for lane in 0..4 {
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(SIGN_MASK_VECTOR + 4 * lane, 0x8000_0000);
            }

            for mask in 0..16u32 {
                for lane in 0..4 {
                    e.mem
                        .set_u32(LANE_MASK_VECTORS + 16 * mask + 4 * lane, mask);
                }
            }
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x1c, GET_AABB_SLOT);
            e.mem.set_u32(table + 0x20, CAST_RAY_SLOT);
            let shape = e.mem.alloc(8);
            e.mem.set_u32(shape, table);
            let _seen = projection_scene(e, [-1.0, -2.0, -3.0], [3.0, 2.0, 1.0]);
            let direction = direction(e, [1.0, -1.0, 2.0 - case.word(0) as f32]);
            args![shape, direction].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsavecontactpointsutil_saved_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpsavecontactpointsutil_saved_contacts;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_save_contact_points_util_serialize_entry() {
        Diff::new(entry!(
            0x00dc_d550,
            hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_serialize_entry(Ptr, u8, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
            ])])
            .setup(|e, case| {
                let (kind, layout, agent, flag): (u8, u8, u32, u8) = match case.word(0) {
                    0 => (2, 0, 2, 0),
                    1 => (2, 1, 2, 0),
                    2 => (0, 0, 2, 0),
                    3 => (6, 0, 2, 0),
                    4 => (7, 0, 2, 0),
                    5 => (4, 1, 5, 0),
                    6 => (4, 0, 5, 0x20),
                    7 => (12, 0, 6, 0),
                    8 => (11, 1, 9, 0),
                    _ => (2, 0, 0, 0),
                };
                let entry = e.mem.alloc(64);
                e.mem.write(entry, &[0x6b; 64]);
                let outputs = e.mem.alloc(16);
                e.mem.write(outputs, &[0x6b; 16]);
                let context = e.mem.alloc(8);
                let data = e.mem.alloc(0x1800);
                e.mem.set_u32(context, data);
                e.mem.set_u8(entry, kind);
                e.mem.set_u8(entry + 1, 3);
                e.mem.set_u8(entry + 3, 40);
                let extra = if layout != 0 { 0x10 } else { 0 };
                let payload_off = match kind {
                    4 | 5 | 12 | 13 => 0x20 + extra,
                    _ => 0x10 + extra,
                };
                e.mem.set_u8(entry + payload_off + 0xb, flag);
                e.mem.set_u32(data + 0x17cc, 0x405000 + agent);
                e.mem.set_u32(outputs + 8, u32::MAX);
                e.register_double(0x00dc_d4d0, move |_, _| Ret {
                    eax: agent,
                    ..Ret::default()
                });
                e.register_double(0x00d3_2ad0, |_, _| Ret {
                    eax: 0x0022_1100,
                    ..Ret::default()
                });
                e.register_double(0x00dc_df70, |_, _| Ret {
                    eax: 0x44,
                    ..Ret::default()
                });

                args![
                    entry,
                    layout,
                    context,
                    outputs,
                    outputs + 4,
                    outputs + 8,
                    0x0033_0000u32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_serialize_collision_entry() {
        Diff::new(entry!(
            0x00dc_d720,
            hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_serialize_collision_entry(Ptr, Ptr, Ptr, Ptr) -> u32
        ))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let entry = e.mem.alloc(64);
                let object = e.mem.alloc(64);
                let table = e.mem.alloc(64);
                let record = e.mem.alloc(160);
                e.mem.set_u32(entry + 8, object);
                e.mem.set_u32(object, table);
                e.mem.set_u32(table + 0x34, 0x0300_0014);
                e.mem.set_u8(entry, 6);
                let header = e.mem.alloc(16);
                e.mem.set_u32(object + 60, header);
                e.mem.set_u16(header + 4, case.word(0) as u16);
                e.register_double(0x0300_0014, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0u32, entry, 0u32, record].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_deserialize_collision_entry() {
        Diff::new(entry!(
            0x00dc_e180,
            hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_deserialize_collision_entry(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let options = e.mem.alloc(8);
                let saved = e.mem.alloc(160);
                let first = e.mem.alloc(256);
                let second = e.mem.alloc(256);
                let context = e.mem.alloc(32);
                let agent = e.mem.alloc(64);
                let island = e.mem.alloc(32);
                e.mem.set_u32(first + 204, island);
                e.mem.set_u32(second + 204, island);
                e.mem.set_u8(saved + 25, 4 + case.word(0) as u8);
                e.register_double(0x00dc_d6a0, |_, _| Ret {
                    eax: 1,
                    ..Ret::default()
                });

                args![options, saved, first, second, context, agent].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_load_contact_points_internal() {
        Diff::new(entry!(
            0x00dc_ea10,
            hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_load_contact_points_internal(Ptr, Ptr, Ptr, Ptr)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let world = e.mem.alloc(256);
                let group = e.mem.alloc(96);
                let converter = e.mem.alloc(16);
                let selector = e.mem.alloc(16);
                e.mem.set_u32(world + 0x94, case.word(0).wrapping_neg());
                for offset in [0x8c, 0x90, 0xa4] {
                    e.mem.set_u32(world + offset, 1);
                }
                e.register_double(0x00c9_1120, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00c9_1140, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![converter, group, world, selector].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkprigidmotionutil_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkprigidmotionutil_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const ANGLE_FACTOR: u32 = 0x010c_e4b0;

    const ANGLE_LIMIT: u32 = 0x0106_b9e8;

    const ANGLE_LIMIT_FLOAT: u32 = 0x0101_77e8;

    const HALF: u32 = 0x0101_1588;

    const ONES: u32 = 0x010e_c7f0;

    const PI: u32 = 0x0101_ff40;

    const QUALITY_TABLE: u32 = 0x010c_7948;

    const QUATERNION_NORMALIZE: u32 = 0x0056_11c0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const SERIES_FIRST: u32 = 0x010c_e4a8;

    const SERIES_SECOND: u32 = 0x010c_e4a0;

    const SERIES_THIRD: u32 = 0x010c_e498;

    const SET_ROTATION: u32 = 0x00cb_2d90;

    const VELOCITY_LIMIT: u32 = 0x010c_bf80;

    const VELOCITY_RESET: u32 = 0x0126_8370;

    const X87_SQRT: u32 = 0x00ec_6040;

    const OFFSET: u32 = 0x10;

    fn info(e: &mut Engine, first: f32, step: f32, second: f32) -> u32 {
        let info = e.mem.alloc(0x10);
        e.mem.set_f32(info, first);
        e.mem.set_f32(info + 8, step);
        e.mem.set_f32(info + 0xc, second);
        info
    }

    fn motions(e: &mut Engine, kinds: &[u8]) -> (u32, Vec<u32>) {
        let list = e.mem.alloc(4 * kinds.len() as u32 + 4);
        let mut states = Vec::new();
        for (index, kind) in kinds.iter().enumerate() {
            let object = e.mem.alloc(0x180);
            e.mem.write(object, &[0xab; 0x180]);
            let state = object + OFFSET;
            e.mem.set_u8(state + 8, *kind);
            e.mem.set_u32(list + 4 * index as u32, object);
            states.push(state);
        }
        (list, states)
    }

    fn set_constants(e: &mut Engine) {
        for lane in 0..4 {
            e.set_global(ABS_MASK + 4 * lane, 0x7fff_ffffu32);
            e.set_global(VELOCITY_LIMIT + 4 * lane, 1.0e6f32);
            e.set_global(VELOCITY_RESET + 4 * lane, 7.0f32);
            e.set_global(ONES + 4 * lane, 1.0f32);
        }
        e.set_global(HALF, 0.5f64);
        e.set_global(ANGLE_FACTOR, FACTOR);
        e.set_global(ANGLE_LIMIT, f64::from(0.9f32));
        e.set_global(ANGLE_LIMIT_FLOAT, 0.9f32);
        e.set_global(SERIES_FIRST, COEFFICIENTS[0]);
        e.set_global(SERIES_SECOND, COEFFICIENTS[1]);
        e.set_global(SERIES_THIRD, COEFFICIENTS[2]);
        e.set_global(PI, f64::from(std::f32::consts::PI));

        e.set_global(QUALITY_TABLE + 4, 10.0f32);
        e.set_global(QUALITY_TABLE + 8, 0.5f32);
    }

    fn step_doubles(e: &mut Engine) {
        let log = new_log();
        let roots: Rc<RefCell<Vec<f64>>> = Rc::default();
        let seen = Rc::clone(&roots);
        e.register_double(X87_SQRT, move |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            seen.borrow_mut().push(value);
            Ret {
                st0: value.sqrt(),
                ..Ret::default()
            }
        });
        let deltas: Rc<RefCell<Vec<Vec4>>> = Rc::default();
        let seen = Rc::clone(&deltas);
        let logged = Rc::clone(&log);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            logged.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
            seen.borrow_mut().push(load_vec(e, a[1]));
            store_vec(e, a[0], PRODUCT);
            Ret::default()
        });
        log_double(e, &log, QUATERNION_NORMALIZE, 0);
        let logged = Rc::clone(&log);
        e.register_double(SET_ROTATION, move |e, a| {
            logged.borrow_mut().push((SET_ROTATION, a.to_vec()));
            store_vec(e, a[0], [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
            Ret::default()
        });
    }

    const COEFFICIENTS: [f64; 3] = [0.822_948, 0.130_529, 0.044_408];

    const FACTOR: f64 = 0.405_284_7;

    const PRODUCT: Vec4 = [0.1, 0.2, 0.3, 0.9];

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

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_rigid_motion_util_step() {
        Diff::new(entry!(
            0x00d2_8680,
            hkprigidmotionutil_scene::hk_rigid_motion_util_step(Ptr, Ptr, i32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            set_constants(e);
            step_doubles(e);
            let info = info(e, 1.0, 0.5, 2.0);
            let (list, _states) = motions(e, &[5]);
            args![info, list, case.word(0) as i32, OFFSET].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkprocessfactory_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkprocessfactory_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RESERVE_ARRAY: u32 = 0x00c9_08c0;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn c_string(e: &mut Engine, text: &str) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(at, text.as_bytes());
        e.mem.set_u8(at + text.len() as u32, 0);
        at
    }

    fn factory(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, 0x5ec0);
        e.mem.set_u32(this + 0x14, 0x8000_0000);
        this
    }

    fn factory_doubles(e: &mut Engine, log: &Log, block: u32) -> u32 {
        for address in [
            ENTER_CRITICAL_SECTION,
            LEAVE_CRITICAL_SECTION,
            DELETE_CRITICAL_SECTION,
            STRING_PTR_CONSTRUCT,
            STRING_PTR_DESTRUCT,
            FREE_BLOCK,
            FREE_ARRAY,
        ] {
            log_double(e, log, address, 0);
        }
        log_double(e, log, ALLOCATE, block);
        let logged = Rc::clone(log);
        e.register_double(STRING_COMPARE, move |e, a| {
            logged.borrow_mut().push((STRING_COMPARE, a.to_vec()));
            let (first, second) = (read_c_string(e, a[0]), read_c_string(e, a[1]));
            let order = match first.cmp(&second) {
                std::cmp::Ordering::Less => -1i32,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            };
            Ret {
                eax: order as u32,
                ..Ret::default()
            }
        });
        let logged = Rc::clone(log);
        e.register_double(STRING_PTR_ASSIGN, move |e, a| {
            logged.borrow_mut().push((STRING_PTR_ASSIGN, a.to_vec()));
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let logged = Rc::clone(log);
        e.register_double(RESERVE_ARRAY, move |e, a| {
            logged.borrow_mut().push((RESERVE_ARRAY, a.to_vec()));
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let (old, size) = (e.mem.u32(array), e.mem.u32(array + 4));
            let new = e.mem.alloc((capacity * element).max(8));
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(new + byte, value);
            }
            e.mem.set_u32(array, new);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(table + 4, ALLOCATE);
        e.mem.set_u32(table + 8, FREE_BLOCK);
        e.mem.set_u32(table + 0x10, FREE_ARRAY);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, log, MEMORY_ROUTER, router);
        allocator
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    const ALLOCATE: u32 = 0x0710_0004;

    const FREE_ARRAY: u32 = 0x0710_0010;

    const FREE_BLOCK: u32 = 0x0710_0008;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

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

    fn read_c_string(e: &Engine, mut at: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        while e.mem.u8(at) != 0 {
            bytes.push(e.mem.u8(at));
            at += 1;
        }
        bytes
    }

    #[test]
    fn hk_process_factory_register_process() {
        Diff::new(entry!(
            0x00dd_9380,
            hkprocessfactory_scene::hk_process_factory_register_process(Ptr, u32, u32) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            factory_doubles(e, &log, 0);
            let this = factory(e);
            e.mem.set_u32(this + 8, 5);
            let (first, _second) = (c_string(e, "Alpha"), c_string(e, "Beta"));
            args![
                this,
                if case.word(0) == 0 { first } else { _second },
                0x111u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsavecontactpointsendianutil_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpsavecontactpointsendianutil_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_SERIALIZED_AGENT_TYPE: u32 = 0x00dc_d4d0;

    fn entry_doubles(e: &mut Engine, log: &Log) {
        for address in LEAVES {
            log_double(e, log, address, 0);
        }
        log_double(e, log, 0x00e0_61c0, 0);
        let logged = Rc::clone(log);
        e.register_double(GET_SERIALIZED_AGENT_TYPE, move |_, a| {
            logged
                .borrow_mut()
                .push((GET_SERIALIZED_AGENT_TYPE, a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    const LEAVES: [u32; 7] = [
        0x00e0_5eb0,
        0x00e0_5e50,
        0x00e0_5e20,
        0x00e0_5ef0,
        0x00e0_5f60,
        0x00e0_5fe0,
        0x00e0_6010,
    ];

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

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

    fn bytes(e: &Engine, at: u32, len: u32) -> Vec<u8> {
        (0..len).map(|index| e.mem.u8(at + index)).collect()
    }

    fn collision_entry(e: &mut Engine, stride: u8, size: i32, dwords: u8) -> (u32, u32) {
        let entry = e.mem.alloc(0x140);
        e.mem.write(entry, &[0; 0x140]);
        let records = numbered(e, 0x80);
        e.mem.set_u32(entry + 0x50, records);
        e.mem.set_u8(entry + 0x2a, stride);
        e.mem.set_i32(entry + 0x54, size);
        e.mem.set_u8(entry + 0x28, dwords);
        (entry, records)
    }

    fn numbered(e: &mut Engine, len: u32) -> u32 {
        let block = e.mem.alloc(len + 0x10);
        for index in 0..len {
            e.mem.set_u8(block + index, (index + 1) as u8);
        }
        block
    }

    #[test]
    fn hkp_save_contact_points_endian_util_swap_endian_type_in_entry() {
        Diff::new(entry!(
            0x00e0_6070,
            hkpsavecontactpointsendianutil_scene::hkp_save_contact_points_endian_util_swap_endian_type_in_entry(Ptr, Ptr, Ptr, u8, Ptr, Ptr)
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
            ])])
            .setup(|e, case| {
                let (kind, layout, agent, payload_offset, flags): (u8, u32, u32, u32, u8) =
                    match case.word(0) {
                        0 => (1, 0, 1, 0, 0),
                        1 => (1, 1, 1, 0, 0),
                        2 => (2, 0, 1, 0x10, 0),
                        3 => (2, 1, 1, 0x20, 0),
                        4 => (4, 0, 2, 0x20, 0),
                        5 => (5, 1, 3, 0x30, 0),
                        6 => (10, 0, 5, 0x10, 0),
                        7 => (12, 0, 5, 0x20, 0x20),
                        8 => (13, 1, 7, 0x30, 0),
                        9 => (7, 0, 1, 0, 0),
                        10 => (15, 0, 1, 0, 0),
                        _ => (2, 0, 0, 0x10, 0),
                    };

                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                entry_doubles(e, &log);
                let area = e.mem.alloc(0x2000);
                e.mem.set_u32(area + 0x16dc + 3 * 0x50, agent);
                let context = e.mem.alloc(8);
                e.mem.set_u32(context, area);
                let entry = e.mem.alloc(0x60);
                e.mem.write(entry, &[0x6b; 0x60]);
                e.mem.set_u8(entry, kind);
                e.mem.set_u8(entry + 1, 3);
                e.mem.set_u8(entry + 3, 0x24);
                e.mem.set_u8(entry + payload_offset + 0xb, flags);
                let track = e.mem.alloc(0x20);
                let out = e.mem.alloc(8);
                e.mem.set_u32(out, 0xcdcd_cdcd);
                e.mem.set_u8(out + 4, 0xee);
                args![context, entry, track, layout, out, out + 4].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_endian_util_swap_endian_type_in_1n_track() {
        Diff::new(entry!(
            0x00e0_61c0,
            hkpsavecontactpointsendianutil_scene::hkp_save_contact_points_endian_util_swap_endian_type_in_1n_track(Ptr, Ptr)
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register_double(0x00e0_6070, |e, a| {
                    e.mem.set_u32(a[4], 0x10);
                    Ret::default()
                });
                let track = e.mem.alloc(0x20);
                let item0 = e.mem.alloc(0x40);
                let item1 = e.mem.alloc(0x40);
                let list = e.mem.alloc(8);
                e.mem.set_u32(list, item0);
                e.mem.set_u32(list + 4, item1);
                e.mem.set_u32(track, list);
                if case.word(0) == 2 {
                    e.mem.set_u32(item0, 0x20);
                    e.mem.set_u32(item1, 0x20);
                    let block0 = e.mem.alloc(0x20);
                    e.mem.set_i32(block0 + 0x18, 0);
                    e.mem.set_i32(block0 + 0x1c, 0);
                    let block1 = e.mem.alloc(0x20);
                    e.mem.set_i32(block1 + 0x18, 1);
                    e.mem.set_i32(block1 + 0x1c, 0);
                    let blocks = e.mem.alloc(8);
                    e.mem.set_u32(blocks, block0);
                    e.mem.set_u32(blocks + 4, block1);
                    e.mem.set_u32(track + 0xc, blocks);
                    e.mem.set_u32(track + 0x10, 2);
                    e.mem.set_u32(track + 4, 2);
                } else {
                    e.mem.set_u32(track + 4, case.word(0));
                }
                args![0u32, track].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_endian_util_swap_endian_type_in_collision_entry() {
        Diff::new(entry!(
            0x00e0_62a0,
            hkpsavecontactpointsendianutil_scene::hkp_save_contact_points_endian_util_swap_endian_type_in_collision_entry(Ptr, Ptr)
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let seen = Rc::new(std::cell::RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00e0_6070, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret::default()
                });

                let (entry, records) = collision_entry(e, 0x20, 0x5f, case.word(0) as u8);
                let _before = bytes(e, records, 0x80);

                let _frame = e.next_stack_local(0x18);
                args![0x7777u32, entry].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpsavecontactpointsutil_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpsavecontactpointsutil_scene;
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

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RESERVE_ARRAY: u32 = 0x00c9_08c0;

    fn fill(e: &mut Engine, at: u32, len: u32, first: u8) {
        for index in 0..len {
            e.mem.set_u8(at + index, first.wrapping_add(index as u8));
        }
    }

    fn reserve_double(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(RESERVE_ARRAY, move |e, a| {
            log.borrow_mut().push((RESERVE_ARRAY, a.to_vec()));
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn router(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0xc, ARRAY_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router_block = e.mem.alloc(0x20);
        e.mem.set_u32(router_block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router_block,
            ..Ret::default()
        });
        let allocate_log = Rc::clone(log);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            allocate_log
                .borrow_mut()
                .push((ALLOCATE_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        log_double(e, log, FREE_SLOT_DOUBLE, 0);
        let array_log = Rc::clone(log);
        e.register_double(ARRAY_ALLOCATE_DOUBLE, move |e, a| {
            array_log
                .borrow_mut()
                .push((ARRAY_ALLOCATE_DOUBLE, a.to_vec()));
            let bytes = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], bytes + 8);
            Ret {
                eax: e.mem.alloc(bytes + 8),
                ..Ret::default()
            }
        });
        log_double(e, log, ARRAY_FREE_DOUBLE, 0);
        allocator
    }

    const ALLOCATE_DOUBLE: u32 = 0x0900_0012;

    const ARRAY_ALLOCATE_DOUBLE: u32 = 0x0900_0013;

    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0014;

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;

    const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;

    const CONSTRUCT_RECORD: u32 = 0x00dc_e930;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SERIALIZE_COLLISION_ENTRY: u32 = 0x00dc_d720;

    const STORE_RECORD: u32 = 0x00dc_ec70;

    fn group(e: &mut Engine, count: u32) -> (u32, [u32; 3]) {
        let group = e.mem.alloc(0x100);
        let list = e.mem.alloc(8);
        let mut entries = [0; 3];
        for (index, last) in [0x40u32, 0x20].into_iter().enumerate() {
            let block = e.mem.alloc(0x200);
            for entry in [0u32, 0x20] {
                e.mem.set_u8(block + entry + 3, 0x20);
            }
            if index == 0 {
                entries[0] = block;
                entries[1] = block + 0x20;
            } else {
                entries[2] = block;
            }
            let blocks = e.mem.alloc(4);
            e.mem.set_u32(blocks, block);
            let item = e.mem.alloc(0x80);
            e.mem.set_u32(item + 0x5c, blocks);
            e.mem.set_u32(item + 0x60, 1);
            e.mem.set_u32(item + 0x58, last);
            e.mem.set_u32(list + 4 * index as u32, item);
        }
        e.mem.set_u32(group + 0x28, list);
        e.mem.set_u32(group + 0x2c, count);
        e.mem.set_u32(group + 0x34, 0x11);
        e.mem.set_u32(group + 0x38, 0x22);
        e.mem.set_u32(group + 0x78, 0xc0de);
        (group, entries)
    }

    fn insert_double(e: &mut Engine, log: &Log) {
        let insert_log = Rc::clone(log);
        e.register_double(ARRAY_INSERT_AT, move |e, a| {
            let mut words = a.to_vec();
            let size = e.mem.i32(a[0] + 4);
            words.extend([e.mem.u32(a[0]), e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8)]);
            for index in 0..size.max(0) as u32 {
                words.push(e.mem.u32(e.mem.u32(a[0]) + 4 * index));
            }
            insert_log.borrow_mut().push((ARRAY_INSERT_AT, words));
            Ret::default()
        });
    }

    fn record_doubles(e: &mut Engine, log: &Log, bad: u32) {
        let construct_log = Rc::clone(log);
        e.register_double(CONSTRUCT_RECORD, move |_, a| {
            construct_log
                .borrow_mut()
                .push((CONSTRUCT_RECORD, a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let serialize_log = Rc::clone(log);
        e.register_double(SERIALIZE_COLLISION_ENTRY, move |_, a| {
            serialize_log
                .borrow_mut()
                .push((SERIALIZE_COLLISION_ENTRY, a.to_vec()));
            Ret {
                eax: u32::from(a[1] == bad),
                ..Ret::default()
            }
        });
        log_double(e, log, STORE_RECORD, 0);
        log_double(e, log, REMOVE_REFERENCE, 0);
    }

    const GET_COLLISION_ENTRIES_SORTED: u32 = 0x00d0_8260;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCT: u32 = 0x00a2_9680;

    const MAP_FIND_KEY: u32 = 0x00cb_18f0;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    fn body_in(e: &mut Engine, world: u32) -> u32 {
        let body = e.mem.alloc(0x40);
        e.mem.set_u32(body + 8, world);
        body
    }

    const DESERIALIZE_1N_TRACK: u32 = 0x00dc_d950;

    const GET_AGENT_1N_TRACK: u32 = 0x00d3_2ac0;

    const MEM_COPY: u32 = 0x00cb_1260;

    const PROCESSES: [u32; 9] = [
        0x00d3_fe90,
        0x00d3_9390,
        0x00d4_1a30,
        0x00d4_0d80,
        0x00d3_2cd0,
        0x00da_6eb0,
        0x00d2_d890,
        0x00d3_5770,
        0x00d3_65d0,
    ];

    fn context_with_agent(e: &mut Engine, slot: u8, process: u32) -> u32 {
        let table = e.mem.alloc(0x2000);
        e.mem
            .set_u32(table + 0x16dc + 0x50 * u32::from(slot), process);
        let context = e.mem.alloc(8);
        e.mem.set_u32(context, table);
        context
    }

    fn copy_double(e: &mut Engine) {
        e.register_double(MEM_COPY, |e, a| {
            for index in 0..a[2] {
                let byte = e.mem.u8(a[1] + index);
                e.mem.set_u8(a[0] + index, byte);
            }
            Ret::default()
        });
    }

    fn entry_of(e: &mut Engine, kind: u8, slot: u8, size: u8) -> u32 {
        let entry = e.mem.alloc(0x80);
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, slot);
        e.mem.set_u8(entry + 3, size);
        entry
    }

    const DESTRUCT_TRACK_RECORD: u32 = 0x00e0_5c20;

    const RESERVE_MORE: u32 = 0x00c9_0940;

    const SERIALIZE_ENTRY: u32 = 0x00dc_d550;

    fn entry_double(e: &mut Engine, log: &Log, kept: u32, bad: u32) {
        let log = Rc::clone(log);
        e.register_double(SERIALIZE_ENTRY, move |e, a| {
            log.borrow_mut().push((SERIALIZE_ENTRY, a.to_vec()));
            e.mem.set_u32(a[3], 0x20);
            e.mem.set_u32(a[5], a[0] + 8);
            if a[0] == kept {
                e.mem.set_u32(a[6] + 4, 1);
            }
            Ret {
                eax: u32::from(a[0] == bad),
                ..Ret::default()
            }
        });
    }

    fn one_item_source(e: &mut Engine) -> (u32, u32) {
        let item = e.mem.alloc(0x200);
        fill(e, item, 0x200, 0x20);
        e.mem.set_u32(item, 0x40);
        let items = e.mem.alloc(4);
        e.mem.set_u32(items, item);
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, items);
        e.mem.set_u32(source + 4, 1);
        (source, item)
    }

    #[test]
    fn hkp_save_contact_points_util_deserialize_1n_track() {
        Diff::new(entry!(
            0x00dc_d950,
            hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_deserialize_1n_track(Ptr, u32, Ptr) -> u32
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = new_log();
                router(e, &log);
                reserve_double(e, &log);
                let items = e.mem.alloc(8);
                let first = e.mem.alloc(0x200);
                fill(e, first, 0x200, 0x10);
                let second = e.mem.alloc(0x200);
                fill(e, second, 0x200, 0x70);
                e.mem.set_u32(items, first);
                e.mem.set_u32(items + 4, second);
                let child = e.mem.alloc(0x20);
                e.mem.set_u32(child + 0x18, case.word(0));
                e.mem.set_u32(child + 0x1c, 0x40);
                let children = e.mem.alloc(4);
                e.mem.set_u32(children, child);
                let source = e.mem.alloc(0x20);
                e.mem.set_u32(source, items);
                e.mem.set_u32(source + 4, 1 + case.word(0));
                e.mem.set_u32(source + 0xc, children);
                e.mem.set_u32(source + 0x10, 1);
                let track = e.mem.alloc(0xc);
                args![source, 0x1234u32, track].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn serializes_every_entry_of_every_item() {
        Diff::new(entry!(
            0x00dc_da40,
            hkpsavecontactpointsutil_scene::serializes_every_entry_of_every_item(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let _allocator = router(e, &log);
            insert_double(e, &log);
            let (group, entries) = group(e, 2);
            record_doubles(e, &log, entries[case.word(0) as usize]);
            let converter = e.mem.alloc(8);
            let container = e.mem.alloc(8);

            let _frame = e.next_stack_local(0x30);
            args![converter, group, container].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_save_contact_points() {
        Diff::new(entry!(
            0x00dc_dc00,
            hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_save_contact_points(
                Ptr, Ptr, i32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let _allocator = router(e, &log);

            record_doubles(e, &log, 0x4201);
            for address in [
                MAP_RESERVE,
                MAP_INSERT,
                MAP_CLEAR_AND_DEALLOCATE,
                MAP_DESTRUCT,
            ] {
                log_double(e, &log, address, 0);
            }

            let find_log = Rc::clone(&log);
            e.register_double(MAP_FIND_KEY, move |_, a| {
                find_log.borrow_mut().push((MAP_FIND_KEY, a.to_vec()));
                Ret {
                    eax: if a[1] == 0x4101 { 0xffff_fffe } else { 3 },
                    ..Ret::default()
                }
            });
            let world = e.mem.alloc(0x100);
            e.mem.set_u32(world + 0x78, 0xc0de);
            let first = body_in(e, world);
            let second = body_in(e, world);
            let bodies = e.mem.alloc(8);
            e.mem.set_u32(bodies, first);
            e.mem.set_u32(bodies + 4, second);

            let list_log = Rc::clone(&log);
            e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
                list_log
                    .borrow_mut()
                    .push((GET_COLLISION_ENTRIES_SORTED, a.to_vec()));
                let first_collidable = a[0] == first + 0x10;
                let pairs: &[u32] = if first_collidable {
                    &[0x4001, 0x4101, 0x4002, 0x4102]
                } else {
                    &[0x4201, 0x4202]
                };
                let (count, capacity) = if first_collidable {
                    (2, 0x8000_0002u32)
                } else {
                    (1, 4)
                };
                let data = e.mem.alloc(0x20);
                for (index, word) in pairs.iter().enumerate() {
                    e.mem.set_u32(data + 4 * index as u32, *word);
                }
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 4, count);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let container = e.mem.alloc(8);
            let converter = e.mem.alloc(8);

            let _frame = e.next_stack_local(0x2c);
            args![converter, bodies, 1 + case.word(0) as i32, container].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_deserialize_entry() {
        Diff::new(entry!(
            0x00dc_de10,
            hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_deserialize_entry(Ptr, u32, Ptr, Ptr, Ptr) -> u32
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = new_log();
                copy_double(e);
                log_double(e, &log, DESERIALIZE_1N_TRACK, 0x66);
                let (process, kind, entry_kind, flag): (u32, u32, u8, u8) = match case.word(0) {
                    0 => (PROCESSES[4], 5, 4, 0),
                    1 => (PROCESSES[4], 6, 4, 0),
                    2 => (PROCESSES[4], 5, 4, 0),
                    3 => (PROCESSES[4], 5, 4, 0x20),
                    4 => (PROCESSES[1], 2, 2, 0),
                    5 => (PROCESSES[4], 3, 4, 0),
                    6 => (PROCESSES[4], 5, 3, 0),
                    7 => (0, 0, 2, 0),
                    _ => (PROCESSES[5], 6, 4, 0),
                };
                let context = context_with_agent(e, 1, process);
                let record = e.mem.alloc(0x100);
                fill(e, record, 0x100, 0x6b);
                let track = e.mem.alloc(0xc);
                let found = e.mem.alloc(0xc);
                fill(e, found, 0xc, 0x77);
                let with_track = entry_of(e, entry_kind, 1, 0);
                let skipped = entry_of(e, entry_kind, 1, 0);
                let payload_off = if entry_kind == 2 { 0x20 } else { 0x30 };
                e.mem.set_u8(with_track + payload_off + 0xb, flag);
                e.mem.set_u8(skipped + payload_off + 0xb, flag);

                e.mem.set_u8(record + 0x8c + 0x23, 0x20);
                let lookup_log = Rc::clone(&log);
                e.register_double(GET_AGENT_1N_TRACK, move |_, a| {
                    lookup_log
                        .borrow_mut()
                        .push((GET_AGENT_1N_TRACK, a.to_vec()));
                    Ret {
                        eax: if a[0] == with_track { found } else { 0 },
                        ..Ret::default()
                    }
                });
                let target = if case.word(0) == 2 {
                    with_track
                } else {
                    skipped
                };
                args![record, kind, track, context, target].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_serialize_1n_track() {
        Diff::new(entry!(
            0x00dc_df70,
            hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_serialize_1n_track(Ptr, Ptr, Ptr) -> u32
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = new_log();
                let _allocator = router(e, &log);
                reserve_double(e, &log);
                copy_double(e);
                log_double(e, &log, DESTRUCT_TRACK_RECORD, 0);
                let more_log = Rc::clone(&log);
                e.register_double(RESERVE_MORE, move |e, a| {
                    more_log.borrow_mut().push((RESERVE_MORE, a.to_vec()));
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, 4);
                    Ret::default()
                });
                let (source, item) = one_item_source(e);
                entry_double(e, &log, item + 0x10, 0);
                let track = e.mem.alloc(0x20);

                let _frame = e.next_stack_local(0x28);
                args![source, 0x99u32 + case.word(0), track].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpshapecollection_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapecollection_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const MAXIMUM_FLOAT: u32 = 0x0104_da48;

    const MINIMUM_FLOAT: u32 = 0x0104_e148;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const NO_KEY: u32 = 0xffff_ffff;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn aabb_rig(e: &mut Engine, log: &Log, boxes: &[[f32; 8]]) -> (u32, u32) {
        for page in [0x0104_d000, 0x0104_e000, 0x0126_8000] {
            e.map(page, 0x1000);
        }
        e.set_global(MAXIMUM_FLOAT, 0x7f7f_ffeeu32);
        e.set_global(MINIMUM_FLOAT, 0xff7f_ffeeu32);
        e.put_vtable(
            AABB_CONTAINER_VTABLE,
            &[0, 0, AABB_FIRST_KEY, AABB_NEXT_KEY, 0, AABB_GET_CHILD],
        );
        let mut child_slots = vec![0u32; 8];
        child_slots[0x1c / 4] = AABB_CHILD_SLOT;
        e.put_vtable(AABB_CHILD_VTABLE, &child_slots);
        let shapes: Vec<u32> = boxes
            .iter()
            .map(|_| {
                let shape = e.mem.alloc(0x10);
                e.mem.set_u32(shape, AABB_CHILD_VTABLE);
                shape
            })
            .collect();
        let count = boxes.len() as u32;
        e.register_double(AABB_FIRST_KEY, move |_, _| Ret {
            eax: if count == 0 { NO_KEY } else { 0 },
            ..Ret::default()
        });
        e.register_double(AABB_NEXT_KEY, move |_, a| Ret {
            eax: if a[1] + 1 < count { a[1] + 1 } else { NO_KEY },
            ..Ret::default()
        });
        let child_log = Rc::clone(log);
        let child_shapes = shapes.clone();
        e.register_double(AABB_GET_CHILD, move |_, a| {
            child_log.borrow_mut().push((AABB_GET_CHILD, a.to_vec()));
            Ret {
                eax: child_shapes[a[1] as usize],
                ..Ret::default()
            }
        });
        let box_log = Rc::clone(log);
        let table = boxes.to_vec();
        e.register_double(AABB_CHILD_SLOT, move |e, a| {
            box_log.borrow_mut().push((AABB_CHILD_SLOT, a.to_vec()));
            let which = shapes.iter().position(|shape| *shape == a[0]).unwrap();
            for (lane, value) in table[which].iter().enumerate() {
                e.mem.set_f32(a[3] + 4 * lane as u32, *value);
            }
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x10, AABB_CONTAINER_VTABLE);
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.mem.set_u32(MONITOR_SLOT, 3);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (this, stream)
    }

    const AABB_CHILD_SLOT: u32 = 0x0a10_0041;

    const AABB_CHILD_VTABLE: u32 = 0x0a00_4000;

    const AABB_CONTAINER_VTABLE: u32 = 0x0a00_3000;

    const AABB_FIRST_KEY: u32 = 0x0a10_0031;

    const AABB_GET_CHILD: u32 = 0x0a10_0033;

    const AABB_NEXT_KEY: u32 = 0x0a10_0032;

    #[test]
    fn hkp_shape_collection_get_aabb_impl() {
        Diff::new(entry!(
            0x00d2_15d0,
            hkpshapecollection_scene::hkp_shape_collection_get_aabb_impl(Ptr, Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let log = new_log();
            let boxes = [
                [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
                [0.0, 3.0, 2.0, 9.0, 4.0, 7.0, 6.0, 1.0],
            ];
            let (this, _stream) = aabb_rig(e, &log, &boxes);
            let out = e.mem.alloc(0x20);
            args![
                this,
                0x7000u32,
                if case.word(0) == 0 {
                    0x7f80_0001u32
                } else {
                    0.25f32.to_bits()
                },
                out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpshapecollectionagent_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapecollectionagent_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AGENT_SLOT_1C: u32 = 0x0900_021c;

    const DESTRUCTOR: u32 = 0x0900_0230;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    fn agents_at(e: &mut Engine, log: &Log, slot: u32, double: u32, count: u32) -> (u32, Vec<u32>) {
        let sink = log.clone();
        e.register_double(double, move |_, a| {
            sink.borrow_mut().push(("agent", a.to_vec()));
            Ret::default()
        });
        let agents: Vec<u32> = (0..count)
            .map(|_| object(e, 8, &[(slot, double)]))
            .collect();
        let pairs: Vec<(u32, u32)> = agents
            .iter()
            .enumerate()
            .map(|(index, agent)| (10 + index as u32, *agent))
            .collect();
        (agent_with_pairs(e, &pairs, count), agents)
    }

    fn agent_with_pairs(e: &mut Engine, pairs: &[(u32, u32)], capacity: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(8 * capacity.max(1));
        for (index, (key, agent)) in pairs.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *key);
            e.mem.set_u32(data + 8 * index as u32 + 4, *agent);
        }
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x10, pairs.len() as u32);
        e.mem.set_u32(this + 0x14, capacity);
        this
    }

    fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for &(slot, target) in slots {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    const AGENT_SLOT_24: u32 = 0x0900_0224;

    const AGENT_SLOT_28: u32 = 0x0900_0228;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RESERVE_MORE: u32 = 0x00c9_0940;

    fn logging_agent(e: &mut Engine, log: &Log) -> u32 {
        for (kind, double) in [("cleanup", AGENT_SLOT_1C), ("update", AGENT_SLOT_20)] {
            let sink = log.clone();
            e.register_double(double, move |e, a| {
                let mut words = vec![a[0]];
                if kind == "update" {
                    words.extend((0..4).map(|i| e.mem.u32(a[1] + 4 * i)));
                    words.extend(&a[2..]);
                } else {
                    words.extend(&a[1..]);
                }
                sink.borrow_mut().push((kind, words));
                Ret::default()
            });
        }
        object(e, 8, &[(0x1c, AGENT_SLOT_1C), (0x20, AGENT_SLOT_20)])
    }

    fn update_scene(
        e: &mut Engine,
        log: &Log,
        keys: &'static [u32],
        flag: u32,
        enabled: &'static [u32],
        pairs: &[(u32, u32)],
        capacity: u32,
    ) -> (u32, Ptr, u32, u32) {
        let collection = collection(e, keys, log);
        let body_a = entry_with(e, collection);
        let selector_object = e.mem.alloc(0x20);
        e.mem.set_u32(selector_object + 0xc, 2);
        let body_b = e.mem.alloc(8);
        e.mem.set_u32(body_b, selector_object);
        e.register_double(COLLECTION_CHILD, move |e, a| {
            let child = a[2] + 0x100;
            e.mem.set_u32(child + 0xc, a[1] - 4);
            Ret {
                eax: child,
                ..Ret::default()
            }
        });
        let dispatcher = e.mem.alloc(0x1000);
        let (used, decoy) = if flag == 0 {
            (0x1a0, 0x5a0)
        } else {
            (0x5a0, 0x1a0)
        };
        for type_word in [0u32, 2, 4] {
            e.mem.set_u8(
                dispatcher + used + (type_word << 5) + 2,
                (type_word / 2 + 1) as u8,
            );
            e.mem.set_u8(dispatcher + decoy + (type_word << 5) + 2, 3);
        }
        for index in 1..=3u32 {
            let target = UPDATE_DISPATCHED + 4 * index;
            e.mem.set_u32(dispatcher + 0x9a0 + 0x14 * index, target);
            let sink = log.clone();
            e.register_double(target, move |e, a| {
                let mut words = vec![target];
                words.extend((0..4).map(|i| e.mem.u32(a[0] + 4 * i)));
                words.extend(&a[1..]);
                sink.borrow_mut().push(("dispatched", words));
                Ret {
                    eax: 0x6000 + index,
                    ..Ret::default()
                }
            });
        }
        let filter_owner = e.mem.alloc(0x20);
        let filter_table = e.mem.alloc(0x20);
        e.mem.set_u32(filter_table + 4, FILTER_SLOT_4);
        e.mem.set_u32(filter_owner + 0xc, filter_table);
        let input = e.mem.alloc(0x30);
        e.mem.set_u32(input, dispatcher);
        e.mem.set_u32(input + 0xc, filter_owner);
        e.mem.set_u32(input + 0x14, flag);
        let sink = log.clone();
        e.register_double(FILTER_SLOT_4, move |e, a| {
            e.mem.set_u8(a[1], u8::from(enabled.contains(&a[6])));
            sink.borrow_mut().push(("filter", a.to_vec()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa110);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let grow_log = log.clone();
        e.register_double(RESERVE_MORE, move |e, a| {
            grow_log.borrow_mut().push(("grow", a.to_vec()));
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        let this = agent_with_pairs(e, pairs, capacity);
        e.mem.set_u32(this + 8, 0x7788);
        (this, body_a, body_b, input)
    }

    const AGENT_SLOT_20: u32 = 0x0900_0220;

    const COLLECTION_CHILD: u32 = 0x0900_0114;

    const FILTER_SLOT_4: u32 = 0x0900_0304;

    const UPDATE_DISPATCHED: u32 = 0x0900_0500;

    fn collection(e: &mut Engine, keys: &'static [u32], log: &Log) -> u32 {
        e.register_double(COLLECTION_FIRST_KEY, move |_, _| Ret {
            eax: keys.first().copied().unwrap_or(u32::MAX),
            ..Ret::default()
        });
        e.register_double(COLLECTION_NEXT_KEY, move |_, a| {
            let at = keys.iter().position(|k| *k == a[1]).unwrap();
            Ret {
                eax: keys.get(at + 1).copied().unwrap_or(u32::MAX),
                ..Ret::default()
            }
        });
        let sink = log.clone();
        e.register_double(COLLECTION_CHILD, move |_, a| {
            sink.borrow_mut().push(("child", vec![a[1], a[2]]));

            Ret {
                eax: a[2] + 0x100,
                ..Ret::default()
            }
        });
        object(
            e,
            8,
            &[
                (8, COLLECTION_FIRST_KEY),
                (0xc, COLLECTION_NEXT_KEY),
                (0x14, COLLECTION_CHILD),
            ],
        )
    }

    fn entry_with(e: &mut Engine, collection: u32) -> Ptr {
        let owner = object(e, 8, &[(0x10, OWNER_SLOT_10)]);
        e.register_double(OWNER_SLOT_10, move |_, _| Ret {
            eax: collection,
            ..Ret::default()
        });
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry, owner);
        e.mem.set_u32(entry + 8, 0xe8e8);
        Ptr::new(entry)
    }

    const COLLECTION_FIRST_KEY: u32 = 0x0900_0108;

    const COLLECTION_NEXT_KEY: u32 = 0x0900_010c;

    const OWNER_SLOT_10: u32 = 0x0900_0110;

    #[test]
    fn hkp_shape_collection_agent_cleanup() {
        Diff::new(entry!(
            0x00d4_36f0,
            hkpshapecollectionagent_scene::hkp_shape_collection_agent_cleanup(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(vec![]));
            let (this, _agents) = agents_at(e, &log, 0x1c, AGENT_SLOT_1C, 1 + case.word(0));
            let table = e.mem.alloc(0x10);
            e.mem.set_u32(table, DESTRUCTOR);
            e.mem.set_u32(this, table);
            let sink = log.clone();
            e.register_double(DESTRUCTOR, move |_, a| {
                sink.borrow_mut().push(("destructor", a.to_vec()));
                Ret::default()
            });
            args![this, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_collection_agent_invalidate_tim() {
        Diff::new(entry!(
            0x00d4_3730,
            hkpshapecollectionagent_scene::hkp_shape_collection_agent_invalidate_tim(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(vec![]));
            let (this, _agents) = agents_at(e, &log, 0x24, AGENT_SLOT_24, 2 + case.word(0));
            args![this, 0x66u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_collection_agent_warp_time() {
        Diff::new(entry!(
            0x00d4_3760,
            hkpshapecollectionagent_scene::hkp_shape_collection_agent_warp_time(Ptr, f32, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(vec![]));
            let (this, _agents) = agents_at(e, &log, 0x28, AGENT_SLOT_28, 1 + case.word(0));
            args![this, 0x7f80_0001u32, 1.5f32.to_bits(), 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_collection_agent_update_shape_collection_filter() {
        Diff::new(entry!(
            0x00d4_3f10,
            hkpshapecollectionagent_scene::hkp_shape_collection_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, Ptr, u32)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let log: Log = Rc::new(RefCell::new(vec![]));
                let (agent_x, agent_y, agent_z) = (
                    logging_agent(e, &log),
                    logging_agent(e, &log),
                    logging_agent(e, &log),
                );

                let (this, body_a, body_b, input) = update_scene(
                    e,
                    &log,
                    &[4, 6, 8],
                    0,
                    &[8],
                    &[(4, agent_x), (8, agent_y), (6, agent_z)],
                    4,
                );
                args![this, body_a, body_b, input, 0x99u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpshapedisplayviewer_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapedisplayviewer_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPROX_TRANSFORM_AT: u32 = 0x00c8_6490;

    const GET_CURRENT_TIME: u32 = 0x00c9_1020;

    const GET_PROPERTY: u32 = 0x00c6_d840;

    const PROCESS_ID: u32 = 0x0126_8fe0;

    const HANDLER: u32 = 0x0a30_0000;

    const PROCESS: u32 = 0x55;

    fn body_with(e: &mut Engine, props: &[(u32, u32)]) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(16 * props.len().max(1) as u32);
        for (index, (key, value)) in props.iter().enumerate() {
            e.mem.set_u32(records + 16 * index as u32, *key);
            e.mem.set_u32(records + 16 * index as u32 + 8, *value);
        }
        e.mem.set_u32(body + 0x78, records);
        e.mem.set_i32(body + 0x7c, props.len() as i32);
        body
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

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn object_with_slots(e: &mut Engine, log: &Log, base: u32, slots: &[u32]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in slots {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }

    fn properties(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(GET_PROPERTY, move |e, a| {
            log.borrow_mut().push((GET_PROPERTY, a.to_vec()));
            let records = e.mem.u32(a[0] + 0x78);
            let count = e.mem.i32(a[0] + 0x7c);
            let mut value = [0, 0];
            for index in 0..count.max(0) as u32 {
                if e.mem.u32(records + 16 * index) == a[2] {
                    value = [
                        e.mem.u32(records + 16 * index + 8),
                        e.mem.u32(records + 16 * index + 0xc),
                    ];
                    break;
                }
            }
            e.mem.set_u32(a[1], value[0]);
            e.mem.set_u32(a[1] + 4, value[1]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }

    fn set_islands(e: &mut Engine, world: u32, offset: u32, islands: &[&[u32]]) {
        let data = e.mem.alloc(4 * islands.len().max(1) as u32);
        for (index, bodies) in islands.iter().enumerate() {
            let island = island_with(e, bodies);
            e.mem.set_u32(data + 4 * index as u32, island);
        }
        e.mem.set_u32(world + offset, data);
        e.mem.set_i32(world + offset + 4, islands.len() as i32);
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn island_with(e: &mut Engine, bodies: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * bodies.len().max(1) as u32);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *body);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_i32(island + 0x4c, bodies.len() as i32);
        island
    }

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const ROUTER: u32 = 0x00c8_5750;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const VIEWER_BASE_CONSTRUCTOR: u32 = 0x00dd_ccb0;

    fn memory(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, DEALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, log, ROUTER, router);
        let allocations = Rc::clone(log);
        e.register_double(ALLOCATE, move |e, a| {
            allocations.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: (e.mem.alloc(a[1] + 15) + 15) & !15,
                ..Ret::default()
            }
        });
        log_double(e, log, DEALLOCATE, 0);
        allocator
    }

    const ALLOCATE: u32 = 0x0a20_0004;

    const DEALLOCATE: u32 = 0x0a20_0010;

    const BUILDER_CONSTRUCTOR: u32 = 0x00dd_fb80;

    const BUILDER_ENVIRONMENT: u32 = 0x00dd_fb70;

    const DIAGNOSTIC_SINK: u32 = 0x0126_8360;

    fn added_body(e: &mut Engine, props: &[(u32, u32)], shape: u32) -> u32 {
        let body = body_with(e, props);
        e.mem.set_u32(body + 8, WORLD);
        e.mem.set_u32(body + 0x10, shape);
        body
    }

    fn rig(e: &mut Engine, log: &Log, options: [u8; 6]) -> Rig {
        memory(e, log);
        properties(e, log);
        let handler = object_with_slots(e, log, HANDLER, &[4, 8, 0xc, 0x10, 0x14, 0x48, 0x4c]);
        let viewer = e.mem.alloc(0x100);
        e.mem.set_u32(viewer + 0x18, handler);
        let list = e.mem.alloc(0x10);
        e.mem.set_u32(list, WORLD);
        let data = e.mem.alloc(64);
        e.mem.set_u32(list + 4, data);
        e.mem.set_u32(list + 0xc, 16);
        let lists = e.mem.alloc(4);
        e.mem.set_u32(lists, list);
        e.mem.set_u32(viewer + 0x30, lists);
        e.mem.set_u32(viewer + 0x34, 1);
        let listener = viewer + 0x28;
        for (index, option) in options.iter().enumerate() {
            e.mem.set_u8(listener + 0x39 + index as u32, *option);
        }
        e.set_global(PROCESS_ID, PROCESS);
        let sink = object_with_slots(e, log, SINK, &[0xc]);
        e.set_global(DIAGNOSTIC_SINK, sink);
        e.map(0x010d_8000, 0x1000);
        e.mem.set_u32(0x010d_80e8, GEOMETRY_DESTRUCTOR);
        log_double(e, log, GEOMETRY_DESTRUCTOR, 0);
        for map in [listener + 0x14, listener + 0x20, listener + 0x2c] {
            let slots = e.mem.alloc(64);
            e.mem.write(slots, &[0xff; 64]);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 8, 7);
        }
        for address in [BUILDER_ENVIRONMENT, BUILDER_CONSTRUCTOR] {
            log_double(e, log, address, 0);
        }
        Rig { listener }
    }

    const GEOMETRY_DESTRUCTOR: u32 = 0x0a80_0000;

    struct Rig {
        listener: u32,
    }

    const SINK: u32 = 0x0a50_0000;

    const WORLD: u32 = 0x4444;

    #[test]
    fn hkp_shape_display_viewer_synchronize_transforms() {
        Diff::new(entry!(
            0x00d6_53f0,
            hkpshapedisplayviewer_scene::hkp_shape_display_viewer_synchronize_transforms(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            properties(e, &log);
            e.set_global(PROCESS_ID, PROCESS);
            let handler = object_with_slots(e, &log, HANDLER, &[0x10, 0x48, 0x4c]);
            log_double(e, &log, APPROX_TRANSFORM_AT, 0);
            log_double(e, &log, GET_CURRENT_TIME, 0);
            let plain = body_with(e, &[]);
            let named = body_with(e, &[(0x1134, 0x777)]);
            let world = e.mem.alloc(0x80);
            set_islands(e, world, 0x28, &[&[plain, named], &[]]);
            let this = e.mem.alloc(0x80);
            e.mem.set_f32(this + 0x68, 2.5 + case.word(0) as f32);
            args![this, handler, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_display_viewer_constructor() {
        Diff::new(entry!(
            0x00d6_57d0,
            hkpshapedisplayviewer_scene::hkp_shape_display_viewer_constructor(Ptr, Ptr) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let _allocator = memory(e, &log);
            log_double(e, &log, VIEWER_BASE_CONSTRUCTOR, 0);
            log_double(e, &log, MAP_RESERVE, 0);
            let strings = Rc::clone(&log);
            e.register_double(STR_CMP, move |_, a| {
                strings.borrow_mut().push((STR_CMP, a.to_vec()));
                Ret {
                    eax: 1,
                    ..Ret::default()
                }
            });
            e.set_global(0x0101_2054, 0x7f80_0001u32);
            e.set_global(0x0126_8fe8, 0x1111u32);
            e.set_global(0x0126_8fe4, 0x2222u32);
            let other = object_with_slots(e, &log, 0x0a60_0000, &[4]);
            e.register_double(0x0a60_0004, |_, _| Ret {
                eax: 0x0a70_0000,
                ..Ret::default()
            });
            let processes = e.mem.alloc(8);
            let data = e.mem.alloc(4);
            e.mem.set_u32(data, other);
            e.mem.set_u32(processes, data);
            e.mem.set_u32(processes + 4, case.word(0));
            let at = e.mem.alloc(0x100);
            args![at, processes].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_display_viewer_entity_added_callback() {
        Diff::new(entry!(
            0x00d6_5ad0,
            hkpshapedisplayviewer_scene::hkp_shape_display_viewer_entity_added_callback(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let rig = rig(e, &log, [1, 1, 1, 1, 0, 0]);

            e.mem.set_u32(0x010e_a630, GEOMETRY_DESTRUCTOR);
            let shape = (e.mem.alloc(0x10f) + 15) & !15;
            e.mem.set_u32(shape + 0xc, 1);
            e.mem.set_f32(shape + 16, 0.5);
            let flagged = added_body(
                e,
                &[(0x1235, if case.word(0) == 0 { 0 } else { shape })],
                shape,
            );
            args![rig.listener, flagged].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod terrain_cast_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, ROUNDING_BY_THREAD};
    use engine_typed::havok::contact_storage::terrain_cast_havok;
    use engine_typed::havok::HAVOK;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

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
    fn terrain_cast_cast() {
        Diff::new(entry!(
            0x00d2_4b50,
            terrain_cast_havok::cast(Ptr, Ptr, u32, u8, f32, Ptr)
        ))
        .family(&HAVOK)
        .family(&engine_typed::dispatch::DISPATCH)
        .local_at(0x0200_0010, 1, 1)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
        ])])
        .setup(|e, case| {
            let [a, b, c, d, u, _, _, _] = buffers(e);
            e.mem.set_u32(0x010c_e358, 0x3800_0000);
            e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
            e.mem.set_u32(0x0104_e148, 0xff7f_ffee);
            e.mem.set_f32(0x0101_2068, 1.);
            e.mem.set_f32(0x0101_7718, 3.);
            e.mem.set_f32(0x0101_6248, 0.5);
            values(e, 0x011b_1bd0, &[196608.; 4]);
            values(e, 0x010e_c7f0, &[1.; 4]);
            e.mem.set_f32(0x0101_2054, -1.);
            e.mem.set_f64(0x0101_2070, 1.);
            e.mem.set_u32(a, d);
            e.mem.set_u32(d + 56, 0x0200_0010);
            e.mem.set_f64(0x0101_2070, 1.);
            let calls = std::cell::Cell::new(u8::from(matches!(case.word(0), 3 | 7 | 9)));
            e.register_double(0x0200_0010, move |e, a| {
                e.mem.set_u8(a[1], calls.replace(1));
                Ret::default()
            });
            e.mem.set_u32(d + 52, 0x0200_0020);
            let uneven = case.word(0) >= 6;
            let precision_case = case.word(0) == 11;
            e.register_double(0x0200_0020, move |_, a| {
                assert!(a[1] < 8 && a[2] < 8);
                let height = if precision_case {
                    f64::from(a[1])
                } else if uneven {
                    f64::from((a[1] * 17 + a[2] * 7 + a[1] * a[2] * 3) % 13) * 0.125
                } else {
                    0.
                };
                Ret {
                    st0: height,
                    ..Ret::default()
                }
            });
            e.mem.set_u32(c, u);
            e.mem.set_u32(u, 0x0200_0030);
            e.register_double(0x0200_0030, move |e, a| {
                if precision_case {
                    // Hardware x87 replay of the intersection, including the two
                    // single-precision stores in the fraction calculation.
                    let expected = match engine_core::x87::control_word() {
                        0x007f => 0x3eb9_6293,
                        0x027f => 0x3eb9_6292,
                        word => panic!("unexpected control word {word:04x}"),
                    };
                    assert_eq!(e.mem.u32(a[2] + 16), expected);
                }
                e.mem.set_f32(a[0] + 4, e.mem.f32(a[2] + 16));
                Ret::default()
            });
            e.mem.set_u32(a + 16, 8);
            e.mem.set_u32(a + 20, 8);
            values(e, a + 48, &[1.; 4]);
            let ray = match case.word(0) {
                2 => [0.5, 5., 0.3, 0., 4.3, -5., 2.15, 0.],
                3 => [0.5, 5., 3.3, 0., 4.3, -5., 1.15, 0.],
                4 => [2.5, -5., 3.5, 0., 2.5, 5., 3.5, 0.],
                5 => [-2.5, 5., 3.5, 0., -2.5, -5., 3.5, 0.],
                // Enter from beyond the corner, cross in reverse, or begin below the surface.
                6 => [8.58, 5., 7.23, 0., 3.78, -5., -0.5, 0.],
                7 => [3.0, 5., 3.625, 0., 0.125, -5., 1.5, 0.],
                8 => [0.592, 0.3, 2.889, 0., 6.834, -0.5, 1.67, 0.],
                // Close enough to the next grid line for the cell bias to affect the first sample.
                9 => [3.995, 5., 4.535, 0., 4.445, -5., 6.535, 0.],
                10 => [5.999, 5., 4.205, 0., 4.131, -5., 3.102, 0.],
                11 => [377. / 1024., 2., 0.25, 0., 0.875, -2., 0.625, 0.],
                _ => [2.5, 5., 3.5, 0., 2.5, -5., 3.5, 0.],
            };
            values(e, b, &ray);
            e.mem
                .set_f32(c + 4, if case.word(0) == 1 { 0. } else { 1. });
            args![a, b, 7u32, u8::from(case.word(0) == 8), 0.0f32, c].to_vec()
        })
        .run()
        .assert_same();
    }

    /// Samples along each side of the random fields.
    const SAMPLES: u32 = 33;

    fn mix(x: u64) -> u64 {
        let x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    }

    struct Random(u64);

    impl Random {
        fn between(&mut self, low: f32, high: f32) -> f32 {
            self.0 += 1;
            low + (high - low) * (mix(self.0) >> 40) as f32 / 16_777_216.
        }
    }

    /// Hills with bumps, so that neighbouring triangles differ.
    fn hills(field: u32, x: u32, z: u32) -> f32 {
        let bump = mix(u64::from(field) << 32 | u64::from(x) << 16 | u64::from(z)) >> 44;
        (x as f32 * 0.31 + field as f32).sin() * 1.7
            + (z as f32 * 0.23).cos() * 1.3
            + bump as f32 / 1_747_626.
    }

    /// Where the rays of a kind start and end over the field: x and z.
    fn ends(kind: &str, r: &mut Random) -> [[f32; 2]; 2] {
        let last = (SAMPLES - 1) as f32;
        let from = [r.between(0., last), r.between(0., last)];
        let near = |r: &mut Random, v: f32, by: f32| v + r.between(-by, by);
        match kind {
            "any direction" | "scaled" => [from, from.map(|v| near(r, v, 4.))],
            "steep" => [from, from.map(|v| near(r, v, 0.1))],
            "vertical" => [from, from],
            "long" => [from, [r.between(0., last), r.between(0., last)]],
            "from corner to corner" => {
                let from = from.map(f32::floor);
                [from, from.map(|v| near(r, v, 3.).round())]
            }
            "from outside" => {
                let far = |r: &mut Random| r.between(-0.5 * last, 1.5 * last);
                [[far(r), far(r)], [far(r), far(r)]]
            }
            // It enters the grid exactly on a line, which then counts as passed.
            "from outside along a line" => {
                let line = from[0].floor();
                let outside = if r.between(0., 1.) < 0.5 {
                    -2.
                } else {
                    last + 2.
                };
                let [start, end] = [[near(r, outside, 1.5), line], [from[1], line]];
                if r.between(0., 1.) < 0.5 {
                    [start, end]
                } else {
                    [start, end].map(|[across, along]| [along, across])
                }
            }
            // The last cells before the far side, where the start's cell is found by rounding.
            "at the sides" => {
                let side = if r.between(0., 1.) < 0.5 { last } else { 0. };
                let mut from = from;
                for v in &mut from {
                    if r.between(0., 1.) < 0.7 {
                        *v = near(r, side, 0.02);
                    }
                }
                [from, from.map(|v| near(r, v, 3.))]
            }
            "beside the lines" => {
                let from = from.map(|v| near(r, v.floor(), 0.01));
                let to = from.map(|v| near(r, v, 3.).floor());
                [from, to.map(|v| near(r, v, 0.01))]
            }
            "almost along the lines" => {
                let along = r.between(-4., 4.);
                let x = if r.between(0., 1.) < 0.7 { along } else { 0. };
                let z = match r.between(0., 3.) as u8 {
                    0 => along,
                    1 => -along,
                    _ => along - x,
                };
                [
                    from,
                    [near(r, from[0] + x, 5e-5), near(r, from[1] + z, 5e-5)],
                ]
            }
            _ => unreachable!("{kind}"),
        }
    }

    /// The hits, bit by bit, and the samples read, in order.
    type Seen = Rc<RefCell<(Vec<[u32; 7]>, Vec<[u32; 2]>)>>;

    struct World {
        e: Engine,
        shape: u32,
        ray: u32,
        collector: u32,
        seen: Seen,
        field: Rc<Cell<(u32, u8)>>,
    }

    impl World {
        fn new() -> World {
            let mut e = Engine::new_untyped_for_test();
            let [shape, table, ray, collector, calls, ..] = buffers(&mut e);
            e.map(0x00fd_f000, 0x1000);
            for (at, word) in [
                (0x010c_e358, 0x3800_0000),
                (0x0104_da48, 0x7f7f_ffee),
                (0x0104_e148, 0xff7f_ffee),
                (0x0101_2054, 0xbf80_0000),
            ] {
                e.mem.set_u32(at, word);
            }
            e.mem.set_f64(0x0101_2070, 1.);
            values(&mut e, 0x011b_1bd0, &[196_608.; 4]);
            values(&mut e, 0x010e_c7f0, &[1.; 4]);
            let (seen, field) = (Seen::default(), Rc::new(Cell::new((0, 0))));
            e.mem.set_u32(shape, table);
            e.mem.set_u32(shape + 16, SAMPLES);
            e.mem.set_u32(shape + 20, SAMPLES);
            e.mem.set_u32(table + 56, 0x0200_0010);
            let split = Rc::clone(&field);
            e.register_double(0x0200_0010, move |e, a| {
                e.mem.set_u8(a[1], split.get().1);
                Ret::default()
            });
            e.mem.set_u32(table + 52, 0x0200_0020);
            let (log, from) = (Rc::clone(&seen), Rc::clone(&field));
            e.register_double(0x0200_0020, move |_, a| {
                let [x, z] = [a[1], a[2]];
                assert!(x < SAMPLES && z < SAMPLES, "sample {x} {z}");
                log.borrow_mut().1.push([x, z]);
                Ret {
                    st0: f64::from(hills(from.get().0, x, z)),
                    ..Ret::default()
                }
            });
            e.mem.set_u32(collector, calls);
            e.mem.set_u32(calls, 0x0200_0030);
            let log = Rc::clone(&seen);
            e.register_double(0x0200_0030, move |e, a| {
                assert_eq!(a[1], 7);
                let hit = [0, 4, 8, 12, 16, 20, 32].map(|at| e.mem.u32(a[2] + at));
                log.borrow_mut().0.push(hit);
                e.mem.set_u32(a[0] + 4, hit[4]);
                Ret::default()
            });
            World {
                e,
                shape,
                ray,
                collector,
                seen,
                field,
            }
        }
    }

    // The native once walked the field its own way. It missed rays that start within a hundredth of a cell
    // of the far sides and named another triangle for rays along the lines.
    #[test]
    fn random_rays_hit_as_in_the_original() {
        let kinds = [
            "any direction",
            "scaled",
            "steep",
            "vertical",
            "long",
            "from corner to corner",
            "from outside",
            "from outside along a line",
            "at the sides",
            "beside the lines",
            "almost along the lines",
        ];
        let mut worlds = [World::new(), World::new()];
        for (k, kind) in kinds.into_iter().enumerate() {
            let mut hits = 0;
            for case in 0..2_500u64 {
                let r = &mut Random(mix(case << 8 | k as u64) >> 8);
                let word = ROUNDING_BY_THREAD[(case % 5) as usize];
                let flag = (case / 5 % 2) as u32;
                let field = ((case % 97) as u32, (case / 10 % 2) as u8);
                let [from, to] = ends(kind, r);
                let ground = {
                    let cell = |v: f32| (v.max(0.) as u32).min(SAMPLES - 1);
                    hills(field.0, cell(from[0]), cell(from[1]))
                };
                let mut ray = [
                    from[0],
                    ground + r.between(-0.5, 3.),
                    from[1],
                    0.,
                    to[0],
                    ground - r.between(0., 4.),
                    to[1],
                    0.,
                ];
                let (scale, bias) = if kind == "scaled" {
                    ([0.77, 1.1, 1.43, 1.], [0.31, 0., -0.17, 0.])
                } else {
                    ([1.; 4], [0.; 4])
                };
                for (i, v) in ray.iter_mut().enumerate() {
                    *v /= scale[i % 4];
                }
                let [original, native] = [0, 1].map(|which| {
                    let world = &mut worlds[which];
                    *world.seen.borrow_mut() = Default::default();
                    world.field.set(field);
                    let (e, shape) = (&mut world.e, world.shape);
                    values(e, world.ray, &ray);
                    values(e, shape + 48, &scale);
                    values(e, shape + 64, &bias);
                    e.mem.set_f32(world.collector + 4, 1.);
                    engine_core::x87::set_control_word(word);
                    let a = args![shape, world.ray, 7u32, flag, 0.1f32, world.collector];
                    if which == 0 {
                        e.call(0x00d2_4b50, &a);
                    } else {
                        let cast = entry!(
                            0x00d2_4b50,
                            terrain_cast_havok::cast(Ptr, Ptr, u32, u8, f32, Ptr)
                        );
                        (cast.1)(e, &a);
                    }
                    world.seen.take()
                });
                assert_eq!(
                    native, original,
                    "{kind}, case {case}, word {word:04x}, flag {flag}, field {field:?}: {ray:?}"
                );
                hits += usize::from(!original.0.is_empty());
            }
            assert!(hits > 250, "{kind}: only {hits} rays hit");
        }
    }
}
mod hkpsavecontactpointsendianutil_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpsavecontactpointsendianutil_utility;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SWAP_FOUR_DWORDS: u32 = 0x00e0_5de0;

    fn bytes(e: &Engine, at: u32, len: u32) -> Vec<u8> {
        (0..len).map(|index| e.mem.u8(at + index)).collect()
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

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn numbered(e: &mut Engine, len: u32) -> u32 {
        let block = e.mem.alloc(len + 0x10);
        for index in 0..len {
            e.mem.set_u8(block + index, (index + 1) as u8);
        }
        block
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn the_second_swapper_swaps_three_dwords_and_hands_the_next() {
        Diff::new(entry!(
            0x00e0_5e50,
            hkpsavecontactpointsendianutil_utility::the_second_swapper_swaps_three_dwords_and_hands_the_next(Ptr)
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                log_double(e, &log, SWAP_FOUR_DWORDS, 0);
                let block = numbered(e, 0x20);
                let _before = bytes(e, block, 0x20);
                e.mem.set_u8(block, case.word(0) as u8);
                args![block].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_third_swapper_swaps_two_dwords() {
        Diff::new(entry!(
            0x00e0_5eb0,
            hkpsavecontactpointsendianutil_utility::the_third_swapper_swaps_two_dwords(Ptr)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let block = numbered(e, 0x10);
            let _before = bytes(e, block, 0x10);
            e.mem.set_u8(block, case.word(0) as u8);
            args![block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_three_words_and_five_dwords_are_swapped() {
        Diff::new(entry!(
            0x00e0_5f60,
            hkpsavecontactpointsendianutil_utility::the_three_words_and_five_dwords_are_swapped(
                Ptr
            )
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let block = numbered(e, 0x20);
            let _before = bytes(e, block, 0x20);
            e.mem.set_u8(block, case.word(0) as u8);
            args![block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn four_words_are_swapped() {
        Diff::new(entry!(
            0x00e0_5fe0,
            hkpsavecontactpointsendianutil_utility::four_words_are_swapped(Ptr)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let block = numbered(e, 0x10);
            let _before = bytes(e, block, 0x10);
            e.mem.set_u8(block, case.word(0) as u8);
            args![block].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpserializeddisplaymarkerlistclass_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpserializeddisplaymarkerlistclass_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn array_router(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_double(e, log, ARRAY_FREE_DOUBLE, 0);
        allocator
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

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0014;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn destructor_releases_the_objects_and_frees_an_owned_array() {
        Diff::new(entry!(
            0x00df_f010,
            hkpserializeddisplaymarkerlistclass_utility::destructor_releases_the_objects_and_frees_an_owned_array(Ptr)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = new_log();
                let _allocator = array_router(e, &log);
                log_double(e, &log, REMOVE_REFERENCE, 0);
                let this = e.mem.alloc(0x20);
                let data = e.mem.alloc(0x10);
                e.mem.set_u32(data, 0x1111);
                e.mem.set_u32(data + 4, 0x2222);
                e.mem.set_u32(this + 8, data);
                e.mem.set_u32(this + 0xc, 1 + case.word(0));
                e.mem.set_u32(this + 0x10, 3);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpshapedisplayviewer_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_storage::hkpshapedisplayviewer_utility;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_PROPERTY: u32 = 0x00c6_d840;

    const PROCESS_ID: u32 = 0x0126_8fe0;

    const HANDLER: u32 = 0x0a30_0000;

    const PROCESS: u32 = 0x55;

    fn body_with(e: &mut Engine, props: &[(u32, u32)]) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(16 * props.len().max(1) as u32);
        for (index, (key, value)) in props.iter().enumerate() {
            e.mem.set_u32(records + 16 * index as u32, *key);
            e.mem.set_u32(records + 16 * index as u32 + 8, *value);
        }
        e.mem.set_u32(body + 0x78, records);
        e.mem.set_i32(body + 0x7c, props.len() as i32);
        body
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn object_with_slots(e: &mut Engine, log: &Log, base: u32, slots: &[u32]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in slots {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }

    fn properties(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(GET_PROPERTY, move |e, a| {
            log.borrow_mut().push((GET_PROPERTY, a.to_vec()));
            let records = e.mem.u32(a[0] + 0x78);
            let count = e.mem.i32(a[0] + 0x7c);
            let mut value = [0, 0];
            for index in 0..count.max(0) as u32 {
                if e.mem.u32(records + 16 * index) == a[2] {
                    value = [
                        e.mem.u32(records + 16 * index + 8),
                        e.mem.u32(records + 16 * index + 0xc),
                    ];
                    break;
                }
            }
            e.mem.set_u32(a[1], value[0]);
            e.mem.set_u32(a[1] + 4, value[1]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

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

    const BUILDER_CONSTRUCTOR: u32 = 0x00dd_fb80;

    const BUILDER_ENVIRONMENT: u32 = 0x00dd_fb70;

    const DIAGNOSTIC_SINK: u32 = 0x0126_8360;

    const ROUTER: u32 = 0x00c8_5750;

    fn added_body(e: &mut Engine, props: &[(u32, u32)], shape: u32) -> u32 {
        let body = body_with(e, props);
        e.mem.set_u32(body + 8, WORLD);
        e.mem.set_u32(body + 0x10, shape);
        body
    }

    fn rig(e: &mut Engine, log: &Log, options: [u8; 6]) -> Rig {
        memory(e, log);
        properties(e, log);
        let handler = object_with_slots(e, log, HANDLER, &[4, 8, 0xc, 0x10, 0x14, 0x48, 0x4c]);
        let viewer = e.mem.alloc(0x100);
        e.mem.set_u32(viewer + 0x18, handler);
        let list = e.mem.alloc(0x10);
        e.mem.set_u32(list, WORLD);
        let data = e.mem.alloc(64);
        e.mem.set_u32(list + 4, data);
        e.mem.set_u32(list + 0xc, 16);
        let lists = e.mem.alloc(4);
        e.mem.set_u32(lists, list);
        e.mem.set_u32(viewer + 0x30, lists);
        e.mem.set_u32(viewer + 0x34, 1);
        let listener = viewer + 0x28;
        for (index, option) in options.iter().enumerate() {
            e.mem.set_u8(listener + 0x39 + index as u32, *option);
        }
        e.set_global(PROCESS_ID, PROCESS);
        let sink = object_with_slots(e, log, SINK, &[0xc]);
        e.set_global(DIAGNOSTIC_SINK, sink);
        e.map(0x010d_8000, 0x1000);
        e.mem.set_u32(0x010d_80e8, GEOMETRY_DESTRUCTOR);
        log_double(e, log, GEOMETRY_DESTRUCTOR, 0);
        for map in [listener + 0x14, listener + 0x20, listener + 0x2c] {
            let slots = e.mem.alloc(64);
            e.mem.write(slots, &[0xff; 64]);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 8, 7);
        }
        for address in [BUILDER_ENVIRONMENT, BUILDER_CONSTRUCTOR] {
            log_double(e, log, address, 0);
        }
        Rig {
            listener,
            viewer,
            list,
        }
    }

    const GEOMETRY_DESTRUCTOR: u32 = 0x0a80_0000;

    struct Rig {
        listener: u32,
        viewer: u32,
        list: u32,
    }

    const SINK: u32 = 0x0a50_0000;

    const WORLD: u32 = 0x4444;

    fn memory(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 0x10, DEALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, log, ROUTER, router);
        let allocations = Rc::clone(log);
        e.register_double(ALLOCATE, move |e, a| {
            allocations.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        log_double(e, log, DEALLOCATE, 0);
        allocator
    }

    const ALLOCATE: u32 = 0x0a20_0004;

    const DEALLOCATE: u32 = 0x0a20_0010;

    const ADD_ENTITY_LISTENER: u32 = 0x00c9_3820;

    const ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const LISTENER: u32 = 0x0a40_0000;

    fn growing_arrays(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(ARRAY_GROW, move |e, a| {
            log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
            let size = e.mem.u32(a[1] + 4);
            let old = e.mem.u32(a[1]);
            let block = e.mem.alloc(64);
            for index in 0..size {
                let word = e.mem.u32(old + 4 * index);
                e.mem.set_u32(block + 4 * index, word);
            }
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, 16);
            Ret::default()
        });
    }

    fn registration_world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x80);
        set_islands(e, world, 0x28, &[&[1, 2], &[3]]);
        set_islands(e, world, 0x34, &[&[4]]);
        let fixed = island_with(e, &[5]);
        e.mem.set_u32(world + 0x20, fixed);
        world
    }

    fn island_with(e: &mut Engine, bodies: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * bodies.len().max(1) as u32);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *body);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_i32(island + 0x4c, bodies.len() as i32);
        island
    }

    fn set_islands(e: &mut Engine, world: u32, offset: u32, islands: &[&[u32]]) {
        let data = e.mem.alloc(4 * islands.len().max(1) as u32);
        for (index, bodies) in islands.iter().enumerate() {
            let island = island_with(e, bodies);
            e.mem.set_u32(data + 4 * index as u32, island);
        }
        e.mem.set_u32(world + offset, data);
        e.mem.set_i32(world + offset + 4, islands.len() as i32);
    }

    #[test]
    fn list_index_finds_the_entry_with_the_key() {
        Diff::new(entry!(
            0x00d6_55e0,
            hkpshapedisplayviewer_utility::list_index_finds_the_entry_with_the_key(Ptr, u32) -> i32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x40);
            let data = e.mem.alloc(12);
            for (index, key) in [10u32, 20, 30].iter().enumerate() {
                let entry = e.mem.alloc(8);
                e.mem.set_u32(entry, *key);
                e.mem.set_u32(data + 4 * index as u32, entry);
            }
            e.mem.set_u32(this + 0x30, data);
            e.mem.set_i32(this + 0x34, 3);
            args![this, 20u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn display_update_hands_the_transform_words_to_the_handler() {
        Diff::new(entry!(
            0x00d6_5610,
            hkpshapedisplayviewer_utility::display_update_hands_the_transform_words_to_the_handler(
                Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            properties(e, &log);
            e.set_global(PROCESS_ID, PROCESS);
            let handler = object_with_slots(e, &log, HANDLER, &[0x10]);
            let this = e.mem.alloc(0x40) + 0x20;
            e.mem.set_u32(this - 0x14, handler);
            let named = body_with(e, &[(0x1134, 0x777 + case.word(0))]);
            args![this, named].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn entity_removed_drops_the_display_id_from_the_list() {
        Diff::new(entry!(
            0x00d6_5640,
            hkpshapedisplayviewer_utility::entity_removed_drops_the_display_id_from_the_list(
                Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let rig = rig(e, &log, [0; 6]);
            let body = added_body(e, &[(0x1135, 0x300)], 0);
            let id = body + 0x10;
            let data = e.mem.u32(rig.list + 4);
            for (index, item) in [1u32, id, 3, 4].iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, *item);
            }
            e.mem.set_u32(rig.list + 8, 3 + case.word(0));
            args![rig.listener, body].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn list_clear_hands_every_item_to_the_handler_and_empties() {
        Diff::new(entry!(
            0x00d6_5750,
            hkpshapedisplayviewer_utility::list_clear_hands_every_item_to_the_handler_and_empties(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let rig = rig(e, &log, [0; 6]);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first, 0x11);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, 0x22);
            let data = e.mem.u32(rig.list + 4);
            e.mem.set_u32(data, first);
            e.mem.set_u32(data + 4, second);
            e.mem.set_u32(rig.list + 8, 1 + case.word(0));
            args![rig.viewer, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registration_registers_the_listeners_and_announces_the_bodies() {
        Diff::new(entry!(
            0x00d6_5970,
            hkpshapedisplayviewer_utility::registration_registers_the_listeners_and_announces_the_bodies(Ptr, Ptr)
        ))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                let rig = rig(e, &log, [0; 6]);
                growing_arrays(e, &log);
                log_double(e, &log, ADD_ENTITY_LISTENER, 0);
                log_double(e, &log, ADD_POST_SIMULATION_LISTENER, 0);
                let listener_vtable = e.mem.alloc(0x10);
                e.mem.set_u32(listener_vtable + 4, LISTENER + 4);
                e.mem.set_u32(rig.listener, listener_vtable);
                log_double(e, &log, LISTENER + 4, 0);
                let world = registration_world(e);
                if case.word(0) == 1 {
                    e.mem.set_u32(world + 0x2c, 0);
                }

                e.mem.set_u32(rig.viewer + 0x30, 0);
                e.mem.set_u32(rig.viewer + 0x34, 0);
                e.mem.set_u32(rig.viewer + 0x38, 0x8000_0000);
                args![rig.viewer, world].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn display_id_is_the_property_value_or_an_address_in() {
        Diff::new(entry!(
            0x00d6_6180,
            hkpshapedisplayviewer_utility::display_id_is_the_property_value_or_an_address_in(Ptr) -> u32
        ))
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                properties(e, &log);
                let key = match case.word(0) {
                    2 => 0x1134,
                    other => 0x1135 + other,
                };
                let plain = body_with(e, &[(key, 5)]);
                args![plain].to_vec()
            })
            .run()
            .assert_same();
    }
}
