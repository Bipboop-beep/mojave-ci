//! Differential fixtures for Havok world slot helpers.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_95_draws_the_two_counts_and_writes_the_low_count_back_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_draws_the_two_counts_and_writes_the_low_count_back_collection;
    use std::rc::Rc;
    const DRAW_ARROW: u32 = 0x00d6_7a50;

    const EMPTY_DESTRUCTOR: u32 = 0x00a2_9680;

    const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;

    const LARGEST_COMPONENT: u32 = 0x00d6_79c0;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_FIND_KEY: u32 = 0x00cb_18f0;

    const MAP_REMOVE: u32 = 0x00cb_1fb0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_BUFFER_CONSTRUCT: u32 = 0x00cb_bd80;

    const STRING_BUFFER_FORMAT: u32 = 0x00d6_1d00;

    const TEXT_SCALE: u32 = 0x0101_e2bc;

    const WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER: u32 = 0x00c9_1a20;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const GET_TAG: u32 = 0x0900_0204;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const PROCESS_OBJECT_VTABLE: u32 = 0x0900_0160;

    const RESERVE: u32 = 0x00c9_0940;

    const ROUTER: u32 = 0x0900_0100;

    const STRING_DATA_OFFSET: u32 = 0xc;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn draws_the_two_counts_and_writes_the_low_count_back() {
        Diff::new(entry!(0x00d6_8030, support_95_draws_the_two_counts_and_writes_the_low_count_back_collection::draws_the_two_counts_and_writes_the_low_count_back(Ptr, u32, i32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let value: u32 = 0x0200_0005;

                e.map(0x0900_0000, 0x1000);
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::default();

                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    ENTITY_REMOVE_LISTENER,
                    MAP_REMOVE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    EMPTY_DESTRUCTOR,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let seen = Rc::clone(&log);
                e.register_double(RESERVE, move |e, a| {
                    seen.borrow_mut().push((RESERVE, a.to_vec()));
                    let array = a[1];
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 4);
                    Ret::default()
                });
                e.mem.set_u32(PROCESS_OBJECT_VTABLE + 4, GET_TAG);
                record(e, &log, GET_TAG, 0x7777);
                let this = e.mem.alloc(0x80);
                e.mem.set_u32(this + 8, PROCESS_OBJECT_VTABLE);
                e.mem.set_u32(this + 0x18, 0x5ee5);
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data + 8 + 4, value);
                e.mem.set_u32(this + 0x34, data);
                e.mem.set_u32(this + 0x3c, 3);
                e.mem.set_u32(TEXT_SCALE, 0.1f32.to_bits());
                let seen = Rc::clone(&log);
                e.register_double(MAP_FIND_KEY, move |_, a| {
                    seen.borrow_mut().push((MAP_FIND_KEY, a.to_vec()));
                    Ret {
                        eax: if a[1] == 0xe1 { 1 } else { 4 },
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(STRING_BUFFER_CONSTRUCT, move |e, a| {
                    seen.borrow_mut()
                        .push((STRING_BUFFER_CONSTRUCT, a.to_vec()));

                    e.mem.set_u32(a[0], a[0] + STRING_DATA_OFFSET);
                    e.mem.set_u32(a[0] + 4, 1);
                    e.mem.set_u32(a[0] + 8, 0x8000_0080);
                    Ret::default()
                });
                record(e, &log, STRING_BUFFER_FORMAT, 0);
                record(e, &log, DRAW_ARROW, 0);
                record(e, &log, LARGEST_COMPONENT, 3);
                let (_log, this) = (log, this);
                args![this, 0xe1u32+case.word(0), 3i32].to_vec()
            })
            .goes_by_address(&[0x00cb_18f0,0x00cb_bd80,0x00d6_7a50,0x00c8_5750]).goes_by_address(&[0x00d6_1d00])
            .run()
            .assert_same();
    }

    #[test]
    fn shows_every_entity_with_the_largest_axis_of_the_world() {
        Diff::new(entry!(0x00d6_8130, support_95_draws_the_two_counts_and_writes_the_low_count_back_collection::shows_every_entity_with_the_largest_axis_of_the_world(Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let value: u32 = 0x0200_0005;

                e.map(0x0900_0000, 0x1000);
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::default();

                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    ENTITY_REMOVE_LISTENER,
                    MAP_REMOVE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    EMPTY_DESTRUCTOR,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let seen = Rc::clone(&log);
                e.register_double(RESERVE, move |e, a| {
                    seen.borrow_mut().push((RESERVE, a.to_vec()));
                    let array = a[1];
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 4);
                    Ret::default()
                });
                e.mem.set_u32(PROCESS_OBJECT_VTABLE + 4, GET_TAG);
                record(e, &log, GET_TAG, 0x7777);
                let this = e.mem.alloc(0x80);
                e.mem.set_u32(this + 8, PROCESS_OBJECT_VTABLE);
                e.mem.set_u32(this + 0x18, 0x5ee5);
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data + 8 + 4, value);
                e.mem.set_u32(this + 0x34, data);
                e.mem.set_u32(this + 0x3c, 3);
                e.mem.set_u32(TEXT_SCALE, 0.1f32.to_bits());
                let seen = Rc::clone(&log);
                e.register_double(MAP_FIND_KEY, move |_, a| {
                    seen.borrow_mut().push((MAP_FIND_KEY, a.to_vec()));
                    Ret {
                        eax: if a[1] == 0xe1 { 1 } else { 4 },
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(STRING_BUFFER_CONSTRUCT, move |e, a| {
                    seen.borrow_mut()
                        .push((STRING_BUFFER_CONSTRUCT, a.to_vec()));

                    e.mem.set_u32(a[0], a[0] + STRING_DATA_OFFSET);
                    e.mem.set_u32(a[0] + 4, 1);
                    e.mem.set_u32(a[0] + 8, 0x8000_0080);
                    Ret::default()
                });
                record(e, &log, STRING_BUFFER_FORMAT, 0);
                record(e, &log, DRAW_ARROW, 0);
                record(e, &log, LARGEST_COMPONENT, 3);
                let (_log, viewer) = (log, this);
                let this = viewer + 0x2c;
                let island_entities = |e: &mut Engine, entities: &[u32]| {
                    let island = e.mem.alloc(0x60);
                    let data = e.mem.alloc(4 * entities.len() as u32 + 4);
                    for (i, v) in entities.iter().enumerate() {
                        e.mem.set_u32(data + 4 * i as u32, *v);
                    }
                    e.mem.set_u32(island + 0x48, data);
                    e.mem.set_u32(island + 0x4c, entities.len() as u32);
                    island
                };
                let world = e.mem.alloc(0x80);
                let first = island_entities(e, &[0xe2, 0xe3]);
                let second = island_entities(e, &[0xe4]);
                let single = island_entities(e, &[0xe5]);
                let list = e.mem.alloc(8);
                e.mem.set_u32(list, first);
                e.mem.set_u32(list + 4, second);
                e.mem.set_u32(world + 0x28, list);
                e.mem.set_u32(world + 0x2c, 2-case.word(0));
                e.mem.set_u32(world + 0x20, single);
                args![this, world].to_vec()
            })
            .goes_by_address(&[0x00d6_79c0,0x00d6_8030]).run()
            .assert_same();
    }
}
mod support_95_draws_an_arrow_from_the_centre_of_the_face_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_draws_an_arrow_from_the_centre_of_the_face_conversion;
    use engine_typed::havok::HAVOK;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const ARROW_DIRECTIONS: u32 = 0x0126_7e30;

    const HALF: u32 = 0x0101_6248;

    const DRAW_FIRST: u32 = 0x0900_0201;

    const DRAW_SECOND: u32 = 0x0900_0202;

    const GET_BOX: u32 = 0x0900_0203;

    type Points = crate::Observations<(u32, Vec<u32>, [f32; 4])>;

    const SHAPE: u32 = 0x0900_0140;

    const SHAPE_VTABLE: u32 = 0x0900_0160;

    const TARGET: u32 = 0x0900_0100;

    const TARGET_VTABLE: u32 = 0x0900_0120;

    #[test]
    fn draws_an_arrow_from_the_centre_of_the_face() {
        Diff::new(entry!(0x00d6_7a50, support_95_draws_an_arrow_from_the_centre_of_the_face_conversion::draws_an_arrow_from_the_centre_of_the_face(Ptr, u32, Ptr, i32, u32, u32, f32, u8)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let directions: [f32; 4] = [0.0, 0.0, 0.0, 7.0];
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x0126_8000, 0x2000);
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                e.mem.set_u32(HALF, 0.5f32.to_bits());
                e.map(0x0900_0000, 0x1000);
                for (i, v) in directions.iter().enumerate() {
                    e.mem.set_f32(ARROW_DIRECTIONS + 4 * i as u32, *v);
                }
                e.mem.set_u32(TARGET, TARGET_VTABLE);
                e.mem.set_u32(TARGET_VTABLE + 0x30, DRAW_FIRST);
                e.mem.set_u32(TARGET_VTABLE + 0x24, DRAW_SECOND);
                e.mem.set_u32(SHAPE, SHAPE_VTABLE);
                e.mem.set_u32(SHAPE_VTABLE + 0x1c, GET_BOX);
                let points: Points = Rc::default();
                let seen = Rc::clone(&points);
                e.register_double(DRAW_FIRST, move |e, a| {
                    let at = a[2];
                    let lanes = std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32));
                    seen.borrow_mut().push((DRAW_FIRST, a.to_vec(), lanes));
                    Ret::default()
                });
                let seen = Rc::clone(&points);
                e.register_double(DRAW_SECOND, move |e, a| {
                    let at = a[1];
                    let lanes = std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32));
                    seen.borrow_mut().push((DRAW_SECOND, a.to_vec(), lanes));
                    Ret::default()
                });
                e.register_double(GET_BOX, move |e, a| {
                    assert_eq!(a[2], 0);
                    for (i, v) in [-1.0f32, -2.0, -3.0, 0.0, 3.0, 4.0, 5.0, 0.0]
                        .iter()
                        .enumerate()
                    {
                        e.mem.set_f32(a[3] + 4 * i as u32, *v);
                    }
                    Ret::default()
                });
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entity + 0x10, SHAPE);
                let (_points, entity) = (points, entity);
                args![TARGET, 0x22u32, entity, 4i32, 0x55u32, 0x66u32, 2.0f32 + case.word(0) as f32 * 0.25, 0u8].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_95_removes_the_entities_of_the_world_from_the_map_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_removes_the_entities_of_the_world_from_the_map_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY_DESTRUCTOR: u32 = 0x00a2_9680;

    const EMPTY_KEY: u32 = 0xffff_ffff;

    const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_REMOVE: u32 = 0x00cb_1fb0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER: u32 = 0x00c9_1a20;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const RESERVE: u32 = 0x00c9_0940;

    const ROUTER: u32 = 0x0900_0100;

    fn entity_of(e: &mut Engine, world: u32) -> u32 {
        let entity = e.mem.alloc(0x20);
        e.mem.set_u32(entity + 8, world);
        entity
    }

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn sub_object(e: &mut Engine, keys: &[u32]) -> u32 {
        let block = e.mem.alloc(0x80);
        let this = block + 0x20;
        let data = e.mem.alloc(8 * keys.len() as u32 + 8);
        for (i, key) in keys.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *key);
        }
        e.mem.set_u32(this + 0x14, data);
        e.mem
            .set_u32(this + 0x1c, (keys.len() as u32).wrapping_sub(1));
        this
    }

    #[test]
    fn removes_the_entities_of_the_world_from_the_map() {
        Diff::new(entry!(0x00d6_7e30, support_95_removes_the_entities_of_the_world_from_the_map_dispatch::removes_the_entities_of_the_world_from_the_map(Ptr, Ptr)))

            .goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00c9_c670,0x00c9_1a20,0x00c9_18e0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::default();

                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    ENTITY_REMOVE_LISTENER,
                    MAP_REMOVE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    EMPTY_DESTRUCTOR,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let seen = Rc::clone(&log);
                e.register_double(RESERVE, move |e, a| {
                    seen.borrow_mut().push((RESERVE, a.to_vec()));
                    let array = a[1];
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 4);
                    Ret::default()
                });
                let (world, other) = (0x7000, 0x7100);
                let first = entity_of(e, world);
                let second = entity_of(e, if case.word(0)==0 {other} else {world});
                let third = entity_of(e, world);
                let this = sub_object(e, &[EMPTY_KEY, first, EMPTY_KEY, second, third, EMPTY_KEY]);
                args![this, world].to_vec()
            })
            .goes_by_address(&[0x00cb_1fb0])
            .run()
            .assert_same();
    }
}
mod support_95_removes_the_listeners_and_notifies_slot_8_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_removes_the_listeners_and_notifies_slot_8_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const HANDLER: u32 = 0x0900_0180;

    const HANDLER_CALL: u32 = 0x0900_0206;

    const HANDLER_VTABLE: u32 = 0x0900_01a0;

    const LISTENER_ADDED: u32 = 0x0900_0204;

    const LISTENER_REMOVED: u32 = 0x0900_0205;

    const LISTENER_VTABLE: u32 = 0x0900_0160;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }

    fn world(e: &mut Engine, phantoms: &[u32]) -> u32 {
        let world = e.mem.alloc(0x120);
        let data = e.mem.alloc(4 * phantoms.len() as u32 + 4);
        for (i, p) in phantoms.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *p);
        }
        e.mem.set_u32(world + 0x110, data);
        e.mem.set_u32(world + 0x114, phantoms.len() as u32);
        world
    }

    #[test]
    fn removes_the_listeners_and_notifies_slot_8() {
        Diff::new(entry!(0x00d6_6250, support_95_removes_the_listeners_and_notifies_slot_8_dispatch::removes_the_listeners_and_notifies_slot_8(Ptr, Ptr)))

            .goes_by_address(&[0x00c9_17f0,0x00c9_18e0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(HANDLER, HANDLER_VTABLE);
                e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    HANDLER_CALL,
                    WORLD_ADD_PHANTOM_LISTENER,
                    WORLD_REMOVE_PHANTOM_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let this = viewer(e);
                let world = world(e, &[0x11, 0x22+case.word(0)]);
                args![this, world].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn adds_the_listeners_and_notifies_slot_4() {
        Diff::new(entry!(0x00d6_62c0, support_95_removes_the_listeners_and_notifies_slot_8_dispatch::adds_the_listeners_and_notifies_slot_4(Ptr, Ptr)))

            .goes_by_address(&[0x00c9_3860,0x00c9_3920]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(HANDLER, HANDLER_VTABLE);
                e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    HANDLER_CALL,
                    WORLD_ADD_PHANTOM_LISTENER,
                    WORLD_REMOVE_PHANTOM_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let this = viewer(e);
                let world = world(e, &[0x11, 0x22+case.word(0)]);
                args![this, world].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const ELEMENT_DESTRUCTOR: u32 = 0x0900_0206;

    const ELEMENT_VTABLE: u32 = 0x0900_0180;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const LISTENER_ADDED: u32 = 0x0900_0204;

    const LISTENER_REMOVED: u32 = 0x0900_0205;

    const LISTENER_VTABLE: u32 = 0x0900_0160;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }

    fn world(e: &mut Engine, single: Option<&[u32]>) -> u32 {
        let world = e.mem.alloc(0x80);
        let first = island(e, &[0x11]);
        let second = island(e, &[0x21, 0x22]);
        let third = island(e, &[0x41]);
        let list_a = e.mem.alloc(8);
        e.mem.set_u32(list_a, first);
        e.mem.set_u32(list_a + 4, second);
        let list_b = e.mem.alloc(4);
        e.mem.set_u32(list_b, third);
        if let Some(entities) = single {
            let single = island(e, entities);
            e.mem.set_u32(world + 0x20, single);
        }
        e.mem.set_u32(world + 0x28, list_a);
        e.mem.set_u32(world + 0x2c, 2);
        e.mem.set_u32(world + 0x34, list_b);
        e.mem.set_u32(world + 0x38, 1);
        world
    }

    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (i, v) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }

    #[test]
    fn removes_the_listeners_and_notifies_slot_8_for_every_entity() {
        Diff::new(entry!(0x00d6_6f30, support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity_dispatch::removes_the_listeners_and_notifies_slot_8_for_every_entity(Ptr, Ptr)))

            .goes_by_address(&[0x00c9_17a0,0x00c9_18e0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    ELEMENT_DESTRUCTOR,
                    WORLD_ADD_ISLAND_LISTENER,
                    WORLD_REMOVE_ISLAND_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let this = viewer(e);
                let world = world(e, Some(&[0x31, 0x32+case.word(0)]));
                args![this, world].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn adds_the_listeners_and_notifies_slot_4_and_skips_a_null_island() {
        Diff::new(entry!(0x00d6_7020, support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity_dispatch::adds_the_listeners_and_notifies_slot_4_and_skips_a_null_island(Ptr, Ptr)))

            .goes_by_address(&[0x00c9_3820,0x00c9_3920]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    ELEMENT_DESTRUCTOR,
                    WORLD_ADD_ISLAND_LISTENER,
                    WORLD_REMOVE_ISLAND_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let this = viewer(e);

                let world = world(e, if case.word(0)==0 {None} else {Some(&[0x31])});
                args![this, world].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_95_finds_the_largest_component_and_adds_3_when_it_is_positive_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_finds_the_largest_component_and_adds_3_when_it_is_positive_geometry;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const HALF: u32 = 0x0101_6248;

    #[test]
    fn finds_the_largest_component_and_adds_3_when_it_is_positive() {
        Diff::new(entry!(0x00d6_79c0, support_95_finds_the_largest_component_and_adds_3_when_it_is_positive_geometry::finds_the_largest_component_and_adds_3_when_it_is_positive(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

let (values,) = ([3.0, 1.0, 2.0 + case.word(0) as f32 * 0.25, 0.0],);

        let at = e.mem.alloc(16);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *v);
        }
args![at].to_vec()
}).run().assert_same();
    }
}
mod support_95_answers_the_registered_process_id_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_answers_the_registered_process_id_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const HANDLER: u32 = 0x0900_0180;

    const HANDLER_CALL: u32 = 0x0900_0206;

    const HANDLER_VTABLE: u32 = 0x0900_01a0;

    const LISTENER_ADDED: u32 = 0x0900_0204;

    const LISTENER_REMOVED: u32 = 0x0900_0205;

    const LISTENER_VTABLE: u32 = 0x0900_0160;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    const PHANTOM_REGISTERED_TAG: u32 = 0x0126_8ff0;

    fn phantom_list(e: &mut Engine, phantoms: &[u32]) -> u32 {
        let block = e.mem.alloc(0x40);
        let this = block + 0x10;
        let data = e.mem.alloc(4 * phantoms.len() as u32 + 4);
        for (i, p) in phantoms.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *p);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, phantoms.len() as u32);
        e.mem.set_u32(this - 0x10, HANDLER);
        this
    }

    #[test]
    fn swaps_the_last_phantom_in_and_tells_the_display_handler() {
        Diff::new(entry!(0x00d6_6390, support_95_answers_the_registered_process_id_object::swaps_the_last_phantom_in_and_tells_the_display_handler(Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(HANDLER, HANDLER_VTABLE);
                e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    HANDLER_CALL,
                    WORLD_ADD_PHANTOM_LISTENER,
                    WORLD_REMOVE_PHANTOM_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                e.set_global(PHANTOM_REGISTERED_TAG, 0x55u32);
                let first = e.mem.alloc(0x20);
                let second = e.mem.alloc(0x20);
                let third = e.mem.alloc(0x20);
                e.mem.set_u32(first + 0x10, 0x71);
                e.mem.set_u32(second + 0x10, 0x72);
                let this = phantom_list(e, &[first, second, third]);
                args![this, if case.word(0)==0 {first} else {third}].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_95_answers_the_registered_process_id_group_146_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_answers_the_registered_process_id_group_146_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const ELEMENT_DESTRUCTOR: u32 = 0x0900_0206;

    const ELEMENT_VTABLE: u32 = 0x0900_0180;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const LISTENER_ADDED: u32 = 0x0900_0204;

    const LISTENER_REMOVED: u32 = 0x0900_0205;

    const LISTENER_VTABLE: u32 = 0x0900_0160;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn entity_array(e: &mut Engine, values: &[u32]) -> u32 {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(4 * values.len() as u32 + 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, values.len() as u32);
        e.mem.set_u32(this + 0x10, values.len() as u32 + 1);
        this
    }

    #[test]
    fn swaps_the_last_entity_into_the_hole() {
        Diff::new(entry!(0x00d6_7170, support_95_answers_the_registered_process_id_group_146_object::swaps_the_last_entity_into_the_hole(Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::default();
                e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
                e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
                e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
                e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
                record(e, &log, MEMORY_ROUTER, ROUTER);
                for address in [
                    FREE_ARRAY,
                    LISTENER_ADDED,
                    LISTENER_REMOVED,
                    ELEMENT_DESTRUCTOR,
                    WORLD_ADD_ISLAND_LISTENER,
                    WORLD_REMOVE_ISLAND_LISTENER,
                    WORLD_ADD_POST_SIMULATION_LISTENER,
                    WORLD_REMOVE_POST_SIMULATION_LISTENER,
                    WORLD_VIEWER_CONSTRUCT,
                ] {
                    record(e, &log, address, 0);
                }
                record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
                let _ = log;
                let this = entity_array(e, &[10, 20, 30]);
                args![this, 10u32+10*case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_95_keeps_a_record_and_replays_every_entity_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_keeps_a_record_and_replays_every_entity_scene;
    use std::cell::Cell;
    use std::rc::Rc;
    const FIND_WORLD_RECORD: u32 = 0x00d6_3ff0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const TAKE_DOWN_WORLD_RECORD: u32 = 0x00d6_41f0;

    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATE: u32 = 0x0900_0201;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const FREE_BLOCK: u32 = 0x0900_0202;

    const LISTENER_CALLBACK: u32 = 0x0900_0204;

    const LISTENER_VTABLE: u32 = 0x0900_0160;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }

    fn world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x80);
        let single = island(e, &[0x31, 0x32]);
        let first = island(e, &[0x11]);
        let second = island(e, &[0x21, 0x22]);
        let third = island(e, &[]);
        let list_a = e.mem.alloc(8);
        e.mem.set_u32(list_a, first);
        e.mem.set_u32(list_a + 4, second);
        let list_b = e.mem.alloc(4);
        e.mem.set_u32(list_b, third);
        e.mem.set_u32(world + 0x20, single);
        e.mem.set_u32(world + 0x28, list_a);
        e.mem.set_u32(world + 0x2c, 2);
        e.mem.set_u32(world + 0x34, list_b);
        e.mem.set_u32(world + 0x38, 1);
        world
    }

    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (i, v) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }

    fn viewer_with_records(
        e: &mut Engine,
        worlds: &[u32],
        capacity: u32,
    ) -> (u32, Vec<(u32, u32)>) {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * worlds.len() as u32 + 4);
        let mut records = Vec::new();
        for (i, world) in worlds.iter().enumerate() {
            let node = e.mem.alloc(0x10);
            let block = e.mem.alloc(16);
            e.mem.set_u32(node, *world);
            e.mem.set_u32(node + 4, block);
            e.mem.set_u32(node + 8, 2);
            e.mem.set_u32(node + 0xc, capacity);
            e.mem.set_u32(data + 4 * i as u32, node);
            records.push((node, block));
        }
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_u32(this + 0x34, worlds.len() as u32);
        e.mem.set_u32(this + 0x38, worlds.len() as u32 + 1);
        (this, records)
    }

    #[test]
    fn keeps_a_record_and_replays_every_entity() {
        Diff::new(entry!(0x00d6_4650, support_95_keeps_a_record_and_replays_every_entity_scene::keeps_a_record_and_replays_every_entity(Ptr, Ptr))).goes_by_address(&[0x00c9_3820,0x00c9_3920,0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_CALLBACK);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        let fail_allocation = Rc::new(Cell::new(false));
        let seen = Rc::clone(&log);
        let fail = Rc::clone(&fail_allocation);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: if fail.get() { 0 } else { e.mem.alloc(a[1]) },
                ..Ret::default()
            }
        });
        record(e, &log, FREE_BLOCK, 0);
        record(e, &log, FREE_ARRAY, 0);
        record(e, &log, LISTENER_CALLBACK, 0);
        for address in [
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            TAKE_DOWN_WORLD_RECORD,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(64);
            let size = e.mem.u32(array + 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
            Ret::default()
        });

        let world = world(e);
        let this = viewer(e);
args![this, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn takes_a_record_down_and_moves_the_last_into_the_hole() {
        Diff::new(entry!(0x00d6_4800, support_95_keeps_a_record_and_replays_every_entity_scene::takes_a_record_down_and_moves_the_last_into_the_hole(Ptr, i32))).goes_by_address(&[0x00c9_17a0,0x00c9_18e0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_CALLBACK);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        let fail_allocation = Rc::new(Cell::new(false));
        let seen = Rc::clone(&log);
        let fail = Rc::clone(&fail_allocation);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: if fail.get() { 0 } else { e.mem.alloc(a[1]) },
                ..Ret::default()
            }
        });
        record(e, &log, FREE_BLOCK, 0);
        record(e, &log, FREE_ARRAY, 0);
        record(e, &log, LISTENER_CALLBACK, 0);
        for address in [
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            TAKE_DOWN_WORLD_RECORD,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(64);
            let size = e.mem.u32(array + 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
            Ret::default()
        });

        let (this, _records) = viewer_with_records(e, &[0xa1, 0xa2, 0xa3], 3-case.word(0));
args![this, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sets_up_the_island_viewer_and_registers_with_each_world() {
        Diff::new(entry!(0x00d6_4a50, support_95_keeps_a_record_and_replays_every_entity_scene::sets_up_the_island_viewer_and_registers_with_each_world(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00dd_ccb0,0x00c9_3920]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_CALLBACK);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        let fail_allocation = Rc::new(Cell::new(false));
        let seen = Rc::clone(&log);
        let fail = Rc::clone(&fail_allocation);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: if fail.get() { 0 } else { e.mem.alloc(a[1]) },
                ..Ret::default()
            }
        });
        record(e, &log, FREE_BLOCK, 0);
        record(e, &log, FREE_ARRAY, 0);
        record(e, &log, LISTENER_CALLBACK, 0);
        for address in [
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            TAKE_DOWN_WORLD_RECORD,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(64);
            let size = e.mem.u32(array + 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
            Ret::default()
        });

        let world = e.mem.alloc(0x80);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, 0x1000);
        e.mem.set_u32(list + 4, 0x1001);
        e.mem.set_u32(world + 0x70, 2);
        e.mem.set_u32(world + 0x6c, list);
        let this = e.mem.alloc(0x60);
        e.register_double(WORLD_VIEWER_CONSTRUCT, move |e, a| {
            e.mem.set_u32(a[0] + 0x24, world);
            e.mem.set_u32(a[0] + 0x28, 0xdead);
            Ret::default()
        });
args![this, 0x1234u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_95_adds_the_adjusted_listeners_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_adds_the_adjusted_listeners_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const HALF: u32 = 0x0101_6248;

    const ENTITY_ADD_LISTENER: u32 = 0x00c9_c5b0;

    const MAP_FIND_KEY: u32 = 0x00cb_18f0;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn calls_slot_4_per_world_and_stops_when_the_container_goes() {
        Diff::new(entry!(0x00d6_7bf0, support_95_adds_the_adjusted_listeners_sdk::calls_slot_4_per_world_and_stops_when_the_container_goes(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

        e.map(0x0900_0000, 0x1000);
        let log: Log = Rc::default();

        e.mem.set_u32(0x0900_000c, 0x0900_0011);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, 0x0900_0008);
        let container = e.mem.alloc(0x80);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, 0x1111);
        e.mem.set_u32(list + 4, 0x2222);
        e.mem.set_u32(container + 0x70, 2-case.word(0));
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x1c, container);
        record(e, &log, 0x0900_0011, 0);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn counts_known_entities_and_registers_new_ones() {
        Diff::new(entry!(0x00d6_7c30, support_95_adds_the_adjusted_listeners_sdk::counts_known_entities_and_registers_new_ones(Ptr, Ptr))).goes_by_address(&[0x00c8_5750,0x00c9_c5b0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

        let log: Log = Rc::default();
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x5555);
        record(e, &log, MEMORY_ROUTER, router);
        record(e, &log, MAP_INSERT, 0);
        record(e, &log, ENTITY_ADD_LISTENER, 0);
        let this = e.mem.alloc(0x40);

        let data = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x14, 3);
        e.mem.set_u32(data + 8 + 4, 0x0100_0001);
        e.mem.set_u32(data + 16 + 4, 0xfeff_ffff);
        let seen = Rc::clone(&log);
        e.register_double(MAP_FIND_KEY, move |_, a| {
            seen.borrow_mut().push((MAP_FIND_KEY, a.to_vec()));
            let index = match a[1] {
                0xa1 => 4,
                0xa2 => 1,
                _ => 2,
            };
            Ret {
                eax: index,
                ..Ret::default()
            }
        });
        let event = e.mem.alloc(0x20);
        e.mem.set_u32(event + 4, 0xa1);
        e.mem.set_u32(event + 8, 0xa2+case.word(0));
args![this, event].to_vec()
}).goes_by_address(&[0x00cb_18f0, 0x00cb_1870])
.run().assert_same();
    }
}
mod support_95_calls_the_slot_for_each_world_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_calls_the_slot_for_each_world_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const WORLD_ADD_LISTENER: u32 = 0x00c9_37a0;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_ENTITIES: u32 = 0x00c9_29e0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn object_array(e: &mut Engine, values: &[u32]) -> u32 {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(4 * values.len() as u32 + 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, values.len() as u32);
        e.mem.set_u32(this + 0x10, values.len() as u32 + 1);
        this
    }

    #[test]
    fn calls_the_slot_for_each_world() {
        Diff::new(entry!(
            0x00d6_34e0,
            support_95_calls_the_slot_for_each_world_sdk::calls_the_slot_for_each_world(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::default();
            record(e, &log, 0x0900_0011, 0);
            e.map(0x0900_0000, 0x100);
            e.mem.set_u32(0x0900_000c, 0x0900_0011);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x18, 0x0900_0008);
            let container = e.mem.alloc(0x80);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 0x1111);
            e.mem.set_u32(list + 4, 0x2222);
            e.mem.set_u32(container + 0x70, 2 - case.word(0));
            e.mem.set_u32(container + 0x6c, list);
            e.mem.set_u32(this + 0x1c, container);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registers_the_listeners_and_replays_the_entities() {
        Diff::new(entry!(0x00d6_3520, support_95_calls_the_slot_for_each_world_sdk::registers_the_listeners_and_replays_the_entities(Ptr, Ptr))).goes_by_address(&[0x00c9_37a0,0x00c9_3920,0x00c9_29e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let log: Log = Rc::default();
        e.map(0x0900_0000, 0x100);

        e.mem.set_u32(0x0900_0014, 0x0900_0021);
        record(e, &log, 0x0900_0021, 0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, 0x0900_0010);
        let list = e.mem.alloc(0x40);
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, 0xaaaa);
        e.mem.set_u32(data + 4, 0xbbbb);
        e.mem.set_u32(list + 0x20, data);
        e.mem.set_u32(list + 0x24, 2);
        record(e, &log, WORLD_ADD_LISTENER, 0);
        record(e, &log, WORLD_ADD_POST_SIMULATION_LISTENER, 0);
        record(e, &log, WORLD_ENTITIES, list);
        record(e, &log, REMOVE_REFERENCE, 0);
args![this, 0x7000u32+4*case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn swaps_the_last_element_into_the_hole() {
        Diff::new(entry!(
            0x00d6_3590,
            support_95_calls_the_slot_for_each_world_sdk::swaps_the_last_element_into_the_hole(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::default();
            record(e, &log, REMOVE_REFERENCE, 0);
            let this = object_array(e, &[10, 20, 30]);
            args![this, 10u32 + 10 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_95_adds_every_world_on_this_minus_8_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_adds_every_world_on_this_minus_8_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const HANDLER: u32 = 0x0900_0180;

    const HANDLER_CALL: u32 = 0x0900_0206;

    const HANDLER_VTABLE: u32 = 0x0900_01a0;

    const LISTENER_ADDED: u32 = 0x0900_0204;

    const LISTENER_REMOVED: u32 = 0x0900_0205;

    const LISTENER_VTABLE: u32 = 0x0900_0160;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }

    fn world(e: &mut Engine, phantoms: &[u32]) -> u32 {
        let world = e.mem.alloc(0x120);
        let data = e.mem.alloc(4 * phantoms.len() as u32 + 4);
        for (i, p) in phantoms.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *p);
        }
        e.mem.set_u32(world + 0x110, data);
        e.mem.set_u32(world + 0x114, phantoms.len() as u32);
        world
    }

    #[test]
    fn adds_every_world_on_this_minus_8() {
        Diff::new(entry!(
            0x00d6_6330,
            support_95_adds_every_world_on_this_minus_8_service::adds_every_world_on_this_minus_8(
                Ptr
            )
        ))
        .goes_by_address(&[0x00d6_62c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0900_0000, 0x1000);
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::default();
            e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
            e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
            e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
            e.mem.set_u32(HANDLER, HANDLER_VTABLE);
            e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
            record(e, &log, MEMORY_ROUTER, ROUTER);
            for address in [
                FREE_ARRAY,
                LISTENER_ADDED,
                LISTENER_REMOVED,
                HANDLER_CALL,
                WORLD_ADD_PHANTOM_LISTENER,
                WORLD_REMOVE_PHANTOM_LISTENER,
                WORLD_ADD_POST_SIMULATION_LISTENER,
                WORLD_REMOVE_POST_SIMULATION_LISTENER,
                WORLD_VIEWER_CONSTRUCT,
            ] {
                record(e, &log, address, 0);
            }
            record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

            let viewer_base = viewer(e);
            let this = viewer_base + 8;
            let first = world(e, &[]);
            let second = world(e, &[]);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, first);
            e.mem.set_u32(list + 4, second);
            let container = e.mem.alloc(0x80);
            e.mem.set_u32(container + 0x70, 2 - case.word(0));
            e.mem.set_u32(container + 0x6c, list);
            e.mem.set_u32(this + 0x1c, container);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn removes_every_world_and_frees_the_array() {
        Diff::new(entry!(0x00d6_6490, support_95_adds_every_world_on_this_minus_8_service::removes_every_world_and_frees_the_array(Ptr) -> u32)).goes_by_address(&[0x00d6_6250,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(HANDLER, HANDLER_VTABLE);
        e.mem.set_u32(HANDLER_VTABLE + 0x14, HANDLER_CALL);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            HANDLER_CALL,
            WORLD_ADD_PHANTOM_LISTENER,
            WORLD_REMOVE_PHANTOM_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let this = viewer(e);
        let first = world(e, &[]);
        let second = world(e, &[]);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, second);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 2);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x24, container);
        let data = e.mem.alloc(16);
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_u32(this + 0x34, 2);
        e.mem.set_u32(this + 0x38, 4-case.word(0));
args![this].to_vec()
}).goes_by_address(&[0x00dd_cc60])
.run().assert_same();
    }
}
mod support_95_adds_every_world_on_this_minus_8_with_the_count_read_once_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_adds_every_world_on_this_minus_8_with_the_count_read_once_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const ELEMENT_DESTRUCTOR: u32 = 0x0900_0206;

    const ELEMENT_VTABLE: u32 = 0x0900_0180;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const LISTENER_ADDED: u32 = 0x0900_0204;

    const LISTENER_REMOVED: u32 = 0x0900_0205;

    const LISTENER_VTABLE: u32 = 0x0900_0160;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }

    fn world(e: &mut Engine, single: Option<&[u32]>) -> u32 {
        let world = e.mem.alloc(0x80);
        let first = island(e, &[0x11]);
        let second = island(e, &[0x21, 0x22]);
        let third = island(e, &[0x41]);
        let list_a = e.mem.alloc(8);
        e.mem.set_u32(list_a, first);
        e.mem.set_u32(list_a + 4, second);
        let list_b = e.mem.alloc(4);
        e.mem.set_u32(list_b, third);
        if let Some(entities) = single {
            let single = island(e, entities);
            e.mem.set_u32(world + 0x20, single);
        }
        e.mem.set_u32(world + 0x28, list_a);
        e.mem.set_u32(world + 0x2c, 2);
        e.mem.set_u32(world + 0x34, list_b);
        e.mem.set_u32(world + 0x38, 1);
        world
    }

    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (i, v) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }

    #[test]
    fn adds_every_world_on_this_minus_8_with_the_count_read_once() {
        Diff::new(entry!(0x00d6_7110, support_95_adds_every_world_on_this_minus_8_with_the_count_read_once_service::adds_every_world_on_this_minus_8_with_the_count_read_once(Ptr))).goes_by_address(&[0x00d6_7020]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            ELEMENT_DESTRUCTOR,
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let viewer_base = viewer(e);
        let this = viewer_base + 8;
        let first = world(e, None);
        let second = world(e, None);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, second);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 2-case.word(0));
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x1c, container);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn removes_the_worlds_destroys_the_elements_and_frees_both_arrays() {
        Diff::new(entry!(0x00d6_7250, support_95_adds_every_world_on_this_minus_8_with_the_count_read_once_service::removes_the_worlds_destroys_the_elements_and_frees_both_arrays(Ptr) -> u32)).goes_by_address(&[0x00d6_6f30,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_ADDED);
        e.mem.set_u32(LISTENER_VTABLE + 8, LISTENER_REMOVED);
        e.mem.set_u32(ELEMENT_VTABLE, ELEMENT_DESTRUCTOR);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            LISTENER_ADDED,
            LISTENER_REMOVED,
            ELEMENT_DESTRUCTOR,
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);

        let this = viewer(e);
        let first = world(e, None);

        e.mem.set_u32(first + 0x2c, 0);
        e.mem.set_u32(first + 0x38, 0);
        let list = e.mem.alloc(4);
        e.mem.set_u32(list, first);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 1);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x24, container);

        let elements = e.mem.alloc(0xe0);
        e.mem.set_u32(elements, ELEMENT_VTABLE);
        e.mem.set_u32(elements + 0x70, ELEMENT_VTABLE);
        e.mem.set_u32(this + 0x3c, elements);
        e.mem.set_u32(this + 0x40, 2);
        e.mem.set_u32(this + 0x44, 3);
        let words = e.mem.alloc(16);
        e.mem.set_u32(this + 0x30, words);
        e.mem.set_u32(this + 0x34, 2);
        e.mem.set_u32(this + 0x38, 4-case.word(0));
args![this].to_vec()
}).goes_by_address(&[0x00dd_cc60])
.run().assert_same();
    }
}
mod support_95_takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY_DESTRUCTOR: u32 = 0x00a2_9680;

    const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_REMOVE: u32 = 0x00cb_1fb0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER: u32 = 0x00c9_1a20;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const RESERVE: u32 = 0x00c9_0940;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor() {
        Diff::new(entry!(0x00d6_7fa0, support_95_takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor_service::takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor(Ptr) -> u32)).goes_by_address(&[0x00d6_7e30,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0900_0000, 0x1000);
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();

        e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_ARRAY,
            WORLD_REMOVE_ISLAND_ACTIVATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            ENTITY_REMOVE_LISTENER,
            MAP_REMOVE,
            MAP_CLEAR_AND_DEALLOCATE,
            EMPTY_DESTRUCTOR,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let seen = Rc::clone(&log);
        e.register_double(RESERVE, move |e, a| {
            seen.borrow_mut().push((RESERVE, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(16);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 4);
            Ret::default()
        });

        let this = e.mem.alloc(0x80);

        let data = e.mem.alloc(8);
        e.mem.set_u32(this + 0x34, data);
        e.mem.set_u32(this + 0x3c, 0xffff_ffff);
        let list = e.mem.alloc(4);
        e.mem.set_u32(list, 0x7000);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 1-case.word(0));
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x24, container);
args![this].to_vec()
}).goes_by_address(&[0x00cb_1a90, 0x00a2_9680, 0x00dd_cc60])
.run().assert_same();
    }
}
mod support_95_runs_for_each_world_on_this_minus_8_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_runs_for_each_world_on_this_minus_8_utility;
    use std::cell::Cell;
    use std::rc::Rc;
    const FIND_WORLD_RECORD: u32 = 0x00d6_3ff0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const TAKE_DOWN_WORLD_RECORD: u32 = 0x00d6_41f0;

    const WORLD_ADD_ISLAND_LISTENER: u32 = 0x00c9_3820;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATE: u32 = 0x0900_0201;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const FREE_BLOCK: u32 = 0x0900_0202;

    const LISTENER_CALLBACK: u32 = 0x0900_0204;

    const LISTENER_VTABLE: u32 = 0x0900_0160;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const ROUTER: u32 = 0x0900_0100;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn viewer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x28, LISTENER_VTABLE);
        this
    }

    fn world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x80);
        let single = island(e, &[0x31, 0x32]);
        let first = island(e, &[0x11]);
        let second = island(e, &[0x21, 0x22]);
        let third = island(e, &[]);
        let list_a = e.mem.alloc(8);
        e.mem.set_u32(list_a, first);
        e.mem.set_u32(list_a + 4, second);
        let list_b = e.mem.alloc(4);
        e.mem.set_u32(list_b, third);
        e.mem.set_u32(world + 0x20, single);
        e.mem.set_u32(world + 0x28, list_a);
        e.mem.set_u32(world + 0x2c, 2);
        e.mem.set_u32(world + 0x34, list_b);
        e.mem.set_u32(world + 0x38, 1);
        world
    }

    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (i, v) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }

    #[test]
    fn runs_for_each_world_on_this_minus_8() {
        Diff::new(entry!(0x00d6_47b0, support_95_runs_for_each_world_on_this_minus_8_utility::runs_for_each_world_on_this_minus_8(Ptr))).goes_by_address(&[0x00d6_4650]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0900_0000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        e.mem.set_u32(LISTENER_VTABLE + 4, LISTENER_CALLBACK);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        let fail_allocation = Rc::new(Cell::new(false));
        let seen = Rc::clone(&log);
        let fail = Rc::clone(&fail_allocation);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push((ALLOCATE, a.to_vec()));
            Ret {
                eax: if fail.get() { 0 } else { e.mem.alloc(a[1]) },
                ..Ret::default()
            }
        });
        record(e, &log, FREE_BLOCK, 0);
        record(e, &log, FREE_ARRAY, 0);
        record(e, &log, LISTENER_CALLBACK, 0);
        for address in [
            WORLD_ADD_ISLAND_LISTENER,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_ADD_POST_SIMULATION_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
            TAKE_DOWN_WORLD_RECORD,
            WORLD_VIEWER_CONSTRUCT,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let array = a[1];
            let data = e.mem.alloc(64);
            let size = e.mem.u32(array + 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
            Ret::default()
        });


        let viewer_base = viewer(e);
        let this = viewer_base + 8;
        let first = world(e);
        let second = world(e);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, second);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 2-case.word(0));
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x1c, container);
args![this].to_vec()
}).run().assert_same();
    }
}
mod support_95_runs_for_each_world_on_this_minus_8_group_22_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_slot_helpers::support_95_runs_for_each_world_on_this_minus_8_group_22_utility;
    use std::cell::Cell;
    use std::rc::Rc;
    const EMPTY_DESTRUCTOR: u32 = 0x00a2_9680;

    const FIND_WORLD_RECORD: u32 = 0x00d6_55e0;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const TAKE_DOWN_WORLD_RECORD: u32 = 0x00d6_5750;

    const WORLD_ADDED: u32 = 0x00d6_5970;

    const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;

    const ALLOCATOR: u32 = 0x0900_0120;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0140;

    const FREE_ARRAY: u32 = 0x0900_0203;

    const FREE_BLOCK: u32 = 0x0900_0202;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const ROUTER: u32 = 0x0900_0100;

    const WORLD_REMOVE_ISLAND_LISTENER: u32 = 0x00c9_17a0;

    const WORLD_REMOVE_POST_SIMULATION_LISTENER: u32 = 0x00c9_18e0;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn viewer_with_records(e: &mut Engine, worlds: &[u32]) -> (u32, Vec<(u32, u32)>) {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * worlds.len() as u32 + 4);
        let mut records = Vec::new();
        for (i, world) in worlds.iter().enumerate() {
            let node = e.mem.alloc(0x10);
            let block = e.mem.alloc(8);
            e.mem.set_u32(node, *world);
            e.mem.set_u32(node + 4, block);
            e.mem.set_u32(node + 8, 2);
            e.mem.set_u32(node + 0xc, 2);
            e.mem.set_u32(data + 4 * i as u32, node);
            records.push((node, block));
        }
        e.mem.set_u32(this + 0x30, data);
        e.mem.set_u32(this + 0x34, worlds.len() as u32);
        e.mem.set_u32(this + 0x38, worlds.len() as u32 + 1);
        (this, records)
    }

    #[test]
    fn runs_for_each_world_on_this_minus_8() {
        Diff::new(entry!(0x00d6_5f70, support_95_runs_for_each_world_on_this_minus_8_group_22_utility::runs_for_each_world_on_this_minus_8(Ptr))).goes_by_address(&[0x00d6_5970]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0900_0000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_BLOCK,
            FREE_ARRAY,
            WORLD_ADDED,
            TAKE_DOWN_WORLD_RECORD,
            MAP_CLEAR_AND_DEALLOCATE,
            EMPTY_DESTRUCTOR,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });

        let this = e.mem.alloc(0x60) + 8;
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, 0x1111);
        e.mem.set_u32(list + 4, 0x2222);
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container + 0x70, 2-case.word(0));
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x1c, container);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn takes_a_record_down_through() {
        Diff::new(entry!(0x00d6_5fc0, support_95_runs_for_each_world_on_this_minus_8_group_22_utility::takes_a_record_down_through(Ptr, i32))).goes_by_address(&[0x00c9_17a0,0x00c9_18e0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0900_0000, 0x1000);
        let log: Log = Rc::default();
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 8, FREE_BLOCK);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, FREE_ARRAY);
        record(e, &log, MEMORY_ROUTER, ROUTER);
        for address in [
            FREE_BLOCK,
            FREE_ARRAY,
            WORLD_ADDED,
            TAKE_DOWN_WORLD_RECORD,
            MAP_CLEAR_AND_DEALLOCATE,
            EMPTY_DESTRUCTOR,
            WORLD_REMOVE_ISLAND_LISTENER,
            WORLD_REMOVE_POST_SIMULATION_LISTENER,
        ] {
            record(e, &log, address, 0);
        }
        record(e, &log, WORLD_VIEWER_DESTRUCT, 0x99);
        let found = Rc::new(Cell::new(-1));
        let seen = Rc::clone(&log);
        let index = Rc::clone(&found);
        e.register_double(FIND_WORLD_RECORD, move |_, a| {
            seen.borrow_mut().push((FIND_WORLD_RECORD, a.to_vec()));
            Ret {
                eax: index.get() as u32,
                ..Ret::default()
            }
        });

        let (this, _records) = viewer_with_records(e, &[0xa1, 0xa2+case.word(0)]);
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}
