//! Differential fixtures for Havok axis selection helpers.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity_dispatch;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_ADD_LISTENER_FIRST: u32 = 0x00c9_3820;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(16);
        for (i, entity) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *entity);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let data = e.mem.alloc(16);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        data
    }

    fn viewer(e: &mut Engine, capacity: u32) -> u32 {
        install_router(e);
        let base = e.mem.alloc(0x60);
        let listener_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(listener_vtable + 4, ENTITY_SLOT);
        e.mem.set_u32(base + 0x28, listener_vtable);
        let data = e.mem.alloc(16);
        e.mem.set_u32(base + 0x30, data);
        e.mem.set_u32(base + 0x38, capacity);
        e.register(WORLD_ADD_LISTENER_FIRST, |_, _| Ret::default());
        e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
        e.register(ENTITY_SLOT, |_, _| Ret::default());
        base
    }

    const ENTITY_SLOT: u32 = 0x0900_0004;

    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOC_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SLOT, |_, _| Ret::default());
        e.register(BUFFER_FREE_SLOT, |_, _| Ret::default());
        allocator
    }

    const ALLOC_SLOT: u32 = 0x0900_0001;

    const BUFFER_FREE_SLOT: u32 = 0x0900_0003;

    const FREE_SLOT: u32 = 0x0900_0002;


    const WORLD_REMOVE_LISTENER_FIRST: u32 = 0x00c9_17a0;

    const WORLD_REMOVE_LISTENER_SECOND: u32 = 0x00c9_18e0;

    fn viewer_with_records(e: &mut Engine) -> (u32, [u32; 3]) {
        let this = viewer(e, 4);
        let mut records = [0u32; 3];
        for (i, record) in records.iter_mut().enumerate() {
            *record = e.mem.alloc(0x10);
            e.mem.set_u32(*record, 0x100 * (i as u32 + 1));
            e.mem.set_u32(*record + 4, 0x5000 + i as u32);
        }
        e.mem.set_u32(records[0] + 0xc, 3);
        e.mem.set_u32(records[1] + 0xc, 0x8000_0000);
        e.mem.set_u32(records[2] + 0xc, 0x8000_0000);
        let data = e.mem.u32(this + 0x30);
        for (i, record) in records.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *record);
        }
        e.mem.set_u32(this + 0x34, 3);
        e.register(WORLD_REMOVE_LISTENER_FIRST, |_, _| Ret::default());
        e.register(WORLD_REMOVE_LISTENER_SECOND, |_, _| Ret::default());
        (this, records)
    }

    #[test]
    fn add_world_registers_listeners_keeps_a_record_and_announces_every_entity() {
        Diff::new(entry!(0x00d6_8e60, support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity_dispatch::add_world_registers_listeners_keeps_a_record_and_announces_every_entity(Ptr, u32)))

            .goes_by_address(&[0x00c9_3820,0x00c9_3920,0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = viewer(e, 4);
                let active = [island(e, &[0x11, 0x12+case.word(0)]), island(e, &[]), island(e, &[0x13])];
                let inactive = [island(e, &[0x21])];
                let fixed = island(e, &[0x31, 0x32]);
                let world = e.mem.alloc(0x80);
                let active_data = pointer_array(e, &active);
                let inactive_data = pointer_array(e, &inactive);
                e.mem.set_u32(world + 0x28, active_data);
                e.mem.set_u32(world + 0x2c, 3);
                e.mem.set_u32(world + 0x34, inactive_data);
                e.mem.set_u32(world + 0x38, 1);
                e.mem.set_u32(world + 0x20, fixed);

                args![this, world].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn remove_world_frees_an_owned_array_and_moves_the_last_record_in() {
        Diff::new(entry!(0x00d6_9010, support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity_dispatch::remove_world_frees_an_owned_array_and_moves_the_last_record_in(Ptr, u32)))

            .goes_by_address(&[0x00c9_17a0,0x00c9_18e0,0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, _records) = viewer_with_records(e);

                args![this, case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00d6_8b20])
            .run()
            .assert_same();
    }
}
mod support_96_constructor_sets_the_vtables_and_registers_with_every_world_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_constructor_sets_the_vtables_and_registers_with_every_world_dispatch;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    const WORLD_VIEWER_BASE_CONSTRUCTOR: u32 = 0x00dd_ccb0;

    #[test]
    fn constructor_sets_the_vtables_and_registers_with_every_world() {
        Diff::new(entry!(0x00d6_a940, support_96_constructor_sets_the_vtables_and_registers_with_every_world_dispatch::constructor_sets_the_vtables_and_registers_with_every_world(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00dd_ccb0,0x00c9_3920]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register(WORLD_VIEWER_BASE_CONSTRUCTOR, |_, _| Ret::default());
                e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
                let this = e.mem.alloc(0x40);

                for offset in [0x2c, 0x30, 0x34] {
                    e.mem.set_u32(this + offset, 0x9999);
                }
                let context = e.mem.alloc(0x80);
                let data = e.mem.alloc(16);
                e.mem.set_u32(data, 0x501);
                e.mem.set_u32(data + 4, 0x502);
                e.mem.set_u32(context + 0x6c, data);
                e.mem.set_u32(context + 0x70, 2);
                e.mem.set_u32(this + 0x24, context);

                args![this, 0x77u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_96_stores_the_vtables_and_registers_with_each_world_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_stores_the_vtables_and_registers_with_each_world_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_LISTENER: u32 = 0x00c9_3920;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    fn viewer(e: &mut Engine, world: u32) -> (u32, Log) {
        let this = e.mem.alloc(0x40);
        let log: Log = Rc::default();
        record(e, &log, ADD_LISTENER);
        let seen = Rc::clone(&log);
        e.register_double(WORLD_VIEWER_CONSTRUCT, move |e, a| {
            seen.borrow_mut().push((WORLD_VIEWER_CONSTRUCT, a.to_vec()));
            e.mem.set_u32(a[0] + 0x24, world);
            e.mem.set_u32(a[0] + 0x28, 0xdead);
            Ret::default()
        });
        (this, log)
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn record(e: &mut Engine, log: &Log, address: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    #[test]
    fn stores_the_vtables_and_registers_with_each_world() {
        Diff::new(entry!(0x00d6_a280, support_96_stores_the_vtables_and_registers_with_each_world_dispatch::stores_the_vtables_and_registers_with_each_world(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00dd_ccb0,0x00c9_3920]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let world = e.mem.alloc(0x80);
                let list = e.mem.alloc(12);
                for i in 0..3u32 {
                    e.mem.set_u32(list + 4 * i, 0x1000 + i);
                }
                e.mem.set_u32(world + 0x70, 3);
                e.mem.set_u32(world + 0x6c, list);
                let (this, _log) = viewer(e, world);
                args![this, 0x1234u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_96_linear_info_normalises_the_difference_of_the_points_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_linear_info_normalises_the_difference_of_the_points_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_JACOBIAN_FIRST: u32 = 0x00dc_f5b0;

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    fn block(e: &mut Engine, vectors: u32, contents: &[Vec4]) -> u32 {
        let address = e.mem.alloc(vectors * 16);
        put(e, address, contents);
        address
    }

    fn record(e: &mut Engine, callee: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(callee, move |e, a| {
            let at = a[0];
            let frame = [
                load_vec(e, at),
                load_vec(e, at + 0x10),
                load_vec(e, at + 0x20),
            ];
            log.borrow_mut().push((a.to_vec(), frame));
            Ret::default()
        });
        seen
    }

    type Seen = crate::Observations<(Vec<u32>, [Vec4; 3])>;

    fn put(e: &mut Engine, address: u32, vectors: &[Vec4]) {
        for (index, vector) in vectors.iter().enumerate() {
            store_vec(e, address + 16 * index as u32, *vector);
        }
    }

    #[test]
    fn linear_info_normalises_the_difference_of_the_points() {
        Diff::new(entry!(0x00d6_bf60, support_96_linear_info_normalises_the_difference_of_the_points_geometry::linear_info_normalises_the_difference_of_the_points(u32, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

let (a,b,) = ([3.0, 5.0, 4.0, 1.0], [0.0, 5.0, 0.0, 0.5],);

        let _seen = record(e, BUILD_JACOBIAN_FIRST);
        let object_a = block(e, 4, &[[0.0; 4], [0.0; 4], [0.0; 4], a]);
        let object_b = block(e, 4, &[[0.0; 4], [0.0; 4], [0.0; 4], b]);
        let holder = e.mem.alloc(8);
        e.mem.set_f32(holder + 4, 7.0 + case.word(0) as f32 * 0.25);
args![object_a, object_b, holder, 0x1111u32, 0x2222u32].to_vec()
}).goes_by_address(&[0x00dc_f5b0]).run().assert_same();
    }
}
mod support_96_entities_of_both_island_arrays_are_visited_and_each_item_is_handed_on_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_entities_of_both_island_arrays_are_visited_and_each_item_is_handed_on_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_COUNT: u32 = 0x00c9_c380;

    const ENTITY_ITEM: u32 = 0x00c9_c390;

    const MAP_CALL: u32 = 0x00cb_1e00;

    const NOTIFY_SLOT: u32 = 0x0900_0004;

    fn entity_with_items(e: &mut Engine, items: u32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block + 8, items);
        block
    }

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * items.len() as u32 + 4);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        data
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let calls = Rc::clone(&log);
            let address = *address;
            e.register_double(address, move |_, a| {
                calls.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn entities_of_both_island_arrays_are_visited_and_each_item_is_handed_on() {
        Diff::new(entry!(0x00d8_7ca0, support_96_entities_of_both_island_arrays_are_visited_and_each_item_is_handed_on_link::entities_of_both_island_arrays_are_visited_and_each_item_is_handed_on(Ptr, u32))).goes_by_address(&[0x00cb_1e00,0x00c9_c380]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let _log = record(e, &[MAP_CALL, NOTIFY_SLOT]);
        e.register(ENTITY_COUNT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register(ENTITY_ITEM, |_, a| Ret {
            eax: a[0] + a[1],
            ..Ret::default()
        });

        let entities = [
            entity_with_items(e, 2),
            entity_with_items(e, 0),
            entity_with_items(e, 1),
            entity_with_items(e, 1),
        ];
        let island = |e: &mut Engine, list: &[u32]| {
            let island = e.mem.alloc(0x60);
            let data = pointer_array(e, list);
            e.mem.set_u32(island + 0x48, data);
            e.mem.set_u32(island + 0x4c, list.len() as u32);
            island
        };
        let first_island = island(e, &entities[..3]);
        let second_island = island(e, &entities[3..]);
        let world = e.mem.alloc(0x80);
        let first_data = pointer_array(e, &[first_island]);
        let second_data = pointer_array(e, &[second_island]);
        e.mem.set_u32(world + 0x28, first_data);
        e.mem.set_u32(world + 0x2c, 1);
        e.mem.set_u32(world + 0x34, second_data);
        e.mem.set_u32(world + 0x38, 1-case.word(0));

        let this = e.mem.alloc(0x60);
        e.put_vtable(0x0900_0000, &[0, NOTIFY_SLOT]);
        e.mem.set_u32(this + 0x40, 0x0900_0000);
args![this, world].to_vec()
}).goes_by_address(&[0x00c9_c390])
.run().assert_same();
    }
}
mod support_96_elements_below_two_are_released_and_replaced_by_the_last_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_elements_below_two_are_released_and_replaced_by_the_last_object;
    const RELEASE: u32 = 0x00c9_05b0;

    fn array(e: &mut Engine, elements: &[(u32, u32, u32)]) -> u32 {
        let this = e.mem.alloc(8);
        let data = e.mem.alloc(12 * elements.len() as u32);
        for (i, (a, b, c)) in elements.iter().enumerate() {
            let at = data + 12 * i as u32;
            e.mem.set_u32(at, *a);
            e.mem.set_u32(at + 4, *b);
            e.mem.set_u32(at + 8, *c);
        }
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, elements.len() as u32);
        this
    }

    #[test]
    fn elements_below_two_are_released_and_replaced_by_the_last() {
        Diff::new(entry!(0x00d7_4a20, support_96_elements_below_two_are_released_and_replaced_by_the_last_object::elements_below_two_are_released_and_replaced_by_the_last(Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register(RELEASE, |_, _| Ret::default());
                let this = array(
                    e,
                    &[
                        (0x11, 0x12, 5),
                        (0x21, 0, 1),
                        (0, 0x32, 2),
                        (0x41, 0x42, 0),
                        (0x51, 0x52+case.word(0), 9),
                    ],
                );

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_96_the_member_is_passed_to_the_size_function_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_the_member_is_passed_to_the_size_function_object;
    const MEMBER_GET_SIZE_IN_BYTES: u32 = 0x00d8_6980;

    #[test]
    fn the_member_is_passed_to_the_size_function() {
        Diff::new(entry!(0x00d8_6bc0, support_96_the_member_is_passed_to_the_size_function_object::the_member_is_passed_to_the_size_function(u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register(MEMBER_GET_SIZE_IN_BYTES, |_, _| Ret::default());
                let target = e.mem.alloc(8);
                args![0x77u32, target, 5u32-case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00d8_6980])
            .run()
            .assert_same();
    }
}
mod support_96_prepare_simulation_records_packfile_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_prepare_simulation_records_packfile_records;
    fn cell(e: &mut Engine, value: u32) -> u32 {
        let cell = e.mem.alloc(8);
        e.mem.set_u32(cell, value);
        cell
    }

    #[test]
    fn prepare_simulation_records() {
        Diff::new(entry!(
            0x00d9_4ec0,
            support_96_prepare_simulation_records_packfile_records::prepare_simulation_records(
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u8, u8, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable + 4, 0x0900_0001);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0001, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            let flags = &[0u8, 2];
            let header = e.mem.alloc(8);
            let a0 = e.mem.alloc(0x40);
            e.mem.set_u32(a0 + 0x30, 0x3030);
            let a2 = cell(e, 0);
            let a3 = cell(e, 0);
            let a4 = cell(e, 0);
            let a5 = cell(e, 0);
            let a6 = cell(e, 0x100);
            let a7 = cell(e, 0x201);
            let a8 = e.mem.alloc(8);
            let entries = e.mem.alloc(8 * flags.len() as u32 + 8);

            for (i, flag) in flags.iter().enumerate() {
                let q = e.mem.alloc(0x40);
                e.mem.set_u8(q + 0x12, *flag);
                e.mem.set_u32(q + 0xc, 0x1000 + i as u32);
                e.mem.set_u16(q + 0x10, 0x20 + i as u16);
                e.mem.set_u32(q, 0x2000 + i as u32);
                e.mem.set_u32(q + 0x1c, 0x3000 + i as u32);
                e.mem.set_u16(q + 0x20, 0x40 + i as u16);
                e.mem.set_u32(q + 4, 0x10 + i as u32);
                e.mem.set_u32(q + 8, 0x20 + i as u32);
                e.mem.set_u16(q + 0x14, 3);
                e.mem.set_u16(q + 0x18, 5);
                e.mem.set_u32(entries + 8 * i as u32, q);
                e.mem.set_u16(entries + 8 * i as u32 + 4, 10 + i as u16);
                e.mem.set_u16(entries + 8 * i as u32 + 6, 20 + i as u16);
            }
            e.mem.set_u32(a8, entries);
            e.mem.set_u32(a8 + 4, flags.len() as u32);
            let a9 = cell(e, 0);
            let a11_counter = cell(e, 0);
            let a11 = cell(e, a11_counter);
            let a14 = e.mem.alloc(8);
            let a14_data = e.mem.alloc(0x40);
            e.mem.set_u32(a14, a14_data);
            let a1 = cell(e, case.word(0));

            args![header, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, 0u32, a11, 0u32, 0u32, a14]
                .to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}
mod support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const STREAM_WRITE: u32 = 0x0900_0010;

    fn stream_context(
        e: &mut Engine,
        offset: u32,
        callback_offset: u32,
        callback: u32,
    ) -> (u32, u32) {
        let stream = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 4, 100);
        e.mem.set_u32(stream + callback_offset, callback);
        let context = e.mem.alloc(0x260);
        e.mem.set_u32(context + offset, stream);
        (context, stream)
    }

    fn transfer_double(e: &mut Engine, address: u32) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(address, move |e, a| {
            log.borrow_mut()
                .push((address, vec![a[0], a[1], a[2], e.mem.u32(a[3]), a[4]]));

            e.mem.set_u32(a[3], 0x99);
            Ret {
                eax: 4,
                ..Ret::default()
            }
        });
        calls
    }

    const STREAM_READ: u32 = 0x0900_0011;

    #[test]
    fn stream_transfers_hand_both_fields_to_the_streams_function() {
        Diff::new(entry!(0x00d8_6100, support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records_sdk::stream_transfers_hand_both_fields_to_the_streams_function(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(PROFILE_SLOT, 5u32);

        let (context, _stream) = stream_context(e, 0x24c, 8, STREAM_WRITE);
        let _calls = transfer_double(e, STREAM_WRITE);
        let data = e.mem.alloc(0x20); e.mem.set_u32(data, case.word(0));
args![context, data].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_second_transfer_uses_the_other_stream_slot() {
        Diff::new(entry!(0x00d8_6160, support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records_sdk::the_second_transfer_uses_the_other_stream_slot(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(PROFILE_SLOT, 5u32+case.word(0));

        let (context, _stream) = stream_context(e, 0x250, 0xc, STREAM_READ);
        let _calls = transfer_double(e, STREAM_READ);
        let data = e.mem.alloc(0x20);
args![context, data].to_vec()
}).run().assert_same();
    }
}
mod support_96_calls_slot_1c_of_the_held_object_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_calls_slot_1c_of_the_held_object_sdk;
    use engine_typed::havok::HAVOK;
    const CREATE_FUNCTION: u32 = 0x0900_0100;

    fn setup(e: &mut Engine, use_second_table: bool) -> (u32, u32, u32) {
        let dispatcher = e.mem.alloc(0xb00);
        e.mem
            .set_u32(dispatcher + 0x9a0 + 3 * 0x14, CREATE_FUNCTION);
        let shape_a = e.mem.alloc(0x20);
        e.mem.set_u32(shape_a + 0xc, 2);
        let shape_b = e.mem.alloc(0x20);
        e.mem.set_u32(shape_b + 0xc, 5);
        let body_a = e.mem.alloc(0x10);
        e.mem.set_u32(body_a, shape_a);
        let body_b = e.mem.alloc(0x10);
        e.mem.set_u32(body_b, shape_b);
        let table = if use_second_table { 0x5a0 } else { 0x1a0 };
        e.mem.set_u8(dispatcher + table + (2 << 5) + 5, 3);
        let context = e.mem.alloc(0x20);
        e.mem.set_u32(context, dispatcher);
        e.mem.set_u32(context + 0x14, u32::from(use_second_table));
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(input, body_a);
        e.mem.set_u32(input + 4, body_b);
        e.mem.set_u32(input + 0xc, context);
        e.mem.set_u32(input + 0x10, 0x4444);
        (input, body_b, context)
    }

    #[test]
    fn the_header_keeps_only_bit_three() {
        Diff::new(entry!(0x00d9_2300, support_96_calls_slot_1c_of_the_held_object_sdk::the_header_keeps_only_bit_three(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (input, _, _) = setup(e, case.word(0)!=0);
        e.register(CREATE_FUNCTION, |_, _| Ret::default());
        let header = e.mem.alloc(8);
        let out = e.mem.alloc(0x20);
        e.mem.set_u8(header, 0x10);
args![input, header, out].to_vec()
}).run().assert_same();
    }
}
mod support_96_each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_JACOBIAN_CONTACT: u32 = 0x00d7_2190;

    const BUILD_JACOBIAN_NOT_CONTACT: u32 = 0x00d6_f460;

    fn builders(e: &mut Engine) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for address in [BUILD_JACOBIAN_CONTACT, BUILD_JACOBIAN_NOT_CONTACT] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));
                let cursor = a[3];
                let value = e.mem.u32(cursor);
                e.mem.set_u32(cursor, value + 0x10);
                Ret::default()
            });
        }
        seen
    }

    fn make_job(e: &mut Engine, entries: &[(u16, u16)], limit: u32, flag: u8) -> (u32, u32) {
        e.map(0x2000, 0x1000);
        let job = e.mem.alloc(0x20);
        let data = e.mem.alloc(0x1c * entries.len() as u32 + 8);
        for (i, (atoms_type, kind)) in entries.iter().enumerate() {
            let entry = data + 0x1c * i as u32;
            let atoms = e.mem.alloc(8);
            e.mem.set_u16(atoms, *atoms_type);
            e.mem.set_u32(entry, atoms);
            e.mem.set_u32(entry + 4, 0x100 + i as u32);
            e.mem.set_u32(entry + 8, 0x200 + i as u32);
            e.mem.set_u32(entry + 0xc, 0x300 + i as u32);
            e.mem.set_u32(entry + 0x10, 0x400 + i as u32);
            e.mem.set_u16(entry + 0x14, *kind);
            e.mem.set_u16(entry + 0x18, 2 + i as u16);
            e.mem.set_u16(entry + 0x1a, 7);
        }
        e.mem.set_u32(job, data);
        e.mem.set_u32(job + 4, entries.len() as u32);
        e.mem.set_u32(job + 8, 0x10000);
        e.mem.set_u32(job + 0xc, 0x2000);
        e.mem.set_u32(job + 0x10, limit);
        e.mem.set_u8(job + 0x18, flag);
        let info = e.mem.alloc(0x80);
        (job, info)
    }

    type Seen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type() {
        Diff::new(entry!(0x00d9_49a0, support_96_each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type_sdk::each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type(u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let _seen = builders(e);
        let (job, info) = make_job(e, &[(0x16, 5+case.word(0) as u16), (0x20, 6)], 0x2100, 0);
        let _atoms_first = e.mem.u32(e.mem.u32(job));
        let _atoms_second = e.mem.u32(e.mem.u32(job) + 0x1c);
args![job, info].to_vec()
}).goes_by_address(&[0x00d7_2190, 0x00d6_f460])
.run().assert_same();
    }
}
mod support_96_locators_follow_both_kinds_of_wrapper_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_locators_follow_both_kinds_of_wrapper_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_WRAPPED_DATA_TWIN: u32 = 0x00cd_f6d0;

    const COLLECTOR_CONSTRUCT: u32 = 0x00cb_fba0;

    const COLLECTOR_DESTRUCT: u32 = 0x00cf_a860;

    const QUERY_DISTANCE: u32 = 0x0104_da48;

    const QUERY_TOLERANCE: u32 = 0x010c_c3b0;

    const SPHERE_RADIUS: u32 = 0x0101_3ea4;

    const SPHERE_SHAPE_CONSTRUCT: u32 = 0x00cd_8160;

    const TYPE_SLOT: u32 = 0x0900_0020;

    fn data(e: &mut Engine, ty: u32) -> u32 {
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, 0x0900_0000);
        e.mem.set_u32(data + 0x1c, ty);
        data
    }

    fn put_vector(e: &mut Engine, address: u32, base: u32) {
        for lane in 0..4u32 {
            e.mem.set_u32(address + 4 * lane, base + lane);
        }
    }

    fn identity_block(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(0x40);
        for word in 0..16u32 {
            e.mem.set_u32(out + 4 * word, 0xdead_0000 + word);
        }
        out
    }

    fn agent(e: &mut Engine, found: bool) -> Frame {
        let seen: Frame = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(AGENT_FUNCTION, move |e, a| {
            let frame = a[0] - 0x20;
            let words = (0..0x68u32).map(|i| e.mem.u32(frame + 4 * i)).collect();
            log.borrow_mut().push((a.to_vec(), words));
            if found {
                e.mem.set_u32(frame + 0xf0, 1);
                e.mem.set_u32(frame + 0x11c, 0xabcd);
            }
            Ret::default()
        });
        seen
    }

    fn query_setup(e: &mut Engine) -> (u32, u32, u32) {
        e.set_global(SPHERE_RADIUS, 0x3c23_d70au32);
        e.set_global(QUERY_DISTANCE, 0x7f7f_ffeeu32);
        e.set_global(QUERY_TOLERANCE, 0x7eff_ffeeu32);
        let world = e.mem.alloc(0x100);
        let source = e.mem.alloc(0x50);
        for word in 0..0x14u32 {
            e.mem.set_u32(source + 4 * word, 0x5000 + word);
        }
        let dispatcher = e.mem.alloc(0xb00);
        let body = e.mem.alloc(0x40);
        e.mem.set_u32(body + 0xc, 2);
        e.mem.set_u8(dispatcher + (0xe << 5) + 2, 3);
        e.mem.set_u32(dispatcher + 0x9a8 + 3 * 0x14, AGENT_FUNCTION);
        e.mem.set_u32(world + 0x78, source);
        e.mem.set_u32(world + 0x80, dispatcher);
        let position = e.mem.alloc(16);
        put_vector(e, position, 0x600);
        e.register(SPHERE_SHAPE_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 0xc, 1);
            e.mem.set_u32(a[0] + 0x10, a[1]);
            Ret::default()
        });
        e.register(COLLECTOR_CONSTRUCT, |_, _| Ret::default());
        e.register(COLLECTOR_DESTRUCT, |_, _| Ret::default());
        (world, body, position)
    }

    const AGENT_FUNCTION: u32 = 0x0900_0100;

    type Frame = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>)>>>;

    #[test]
    fn locators_follow_both_kinds_of_wrapper() {
        Diff::new(entry!(0x00d8_4ca0, support_96_locators_follow_both_kinds_of_wrapper_sdk::locators_follow_both_kinds_of_wrapper(u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        e.register(GET_WRAPPED_DATA_TWIN, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        let inner = data(e, 1+case.word(0));
        let wrapper = data(e, 12);
        e.mem.set_u32(wrapper + 0x18, inner);
args![wrapper].to_vec()
}).run().assert_same();
    }

    #[test]
    fn store_vector_writes_to_the_slot_the_type_selects() {
        Diff::new(entry!(0x00d8_4dc0, support_96_locators_follow_both_kinds_of_wrapper_sdk::store_vector_writes_to_the_slot_the_type_selects(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let vector = e.mem.alloc(16);
        put_vector(e, vector, 0x100);
        let translation = data(e, 0);
args![translation, vector, 3u32-case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn frame_reader_starts_from_the_identity_and_copies_a_translation() {
        Diff::new(entry!(0x00d8_4ee0, support_96_locators_follow_both_kinds_of_wrapper_sdk::frame_reader_starts_from_the_identity_and_copies_a_translation(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let out = identity_block(e);
        let object = data(e, 8);
        put_vector(e, object + 0x50, 0x300);
args![object, 3u32-case.word(0), out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn frame_writer_stores_the_translation_or_calls_the_rotation_copy() {
        Diff::new(entry!(0x00d8_5040, support_96_locators_follow_both_kinds_of_wrapper_sdk::frame_writer_stores_the_translation_or_calls_the_rotation_copy(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let transform = e.mem.alloc(0x40);
        put_vector(e, transform + 0x30, 0x400);
        let translation = data(e, 15);
args![translation, transform, 1u32-case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn contact_query_answers_zero_when_nothing_was_found() {
        Diff::new(entry!(0x00d8_5160, support_96_locators_follow_both_kinds_of_wrapper_sdk::contact_query_answers_zero_when_nothing_was_found(u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let (world, body, position) = query_setup(e);
        let _seen = agent(e, case.word(0)!=0);
args![world, body, position].to_vec()
}).goes_by_address(&[0x00cd_8160, 0x00cb_fba0, 0x00cf_a860])
.run().assert_same();
    }

    #[test]
    fn record_copy_moves_the_word_and_eight_vectors() {
        Diff::new(entry!(0x00d8_5300, support_96_locators_follow_both_kinds_of_wrapper_sdk::record_copy_moves_the_word_and_eight_vectors(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let source = e.mem.alloc(0x90);
        for word in 0..0x24u32 {
            e.mem.set_u32(source + 4 * word, 0x1000_0000 + word+case.word(0));
        }
        let this = e.mem.alloc(0xa0);
        e.mem.set_u32(this + 2, 0xffff_ffff);
args![this, source].to_vec()
}).run().assert_same();
    }
}
mod support_96_nothing_beyond_the_record_is_written_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_nothing_beyond_the_record_is_written_sdk;
    use engine_typed::havok::HAVOK;
    const MINUS_FOUR_TENTHS: u32 = 0x010d_3d48;

    const MINUS_SIXTH_TENTHS: u32 = 0x010d_3d58;

    const ONE_SIXTY_FOURTH: u32 = 0x010d_3d50;

    #[test]
    fn nothing_beyond_the_record_is_written() {
        Diff::new(entry!(0x00d8_81d0, support_96_nothing_beyond_the_record_is_written_sdk::nothing_beyond_the_record_is_written(u32, u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f64(MINUS_SIXTH_TENTHS, f64::from(-0.6f32));
        e.mem.set_f64(ONE_SIXTY_FOURTH, 0.015625);
        e.mem.set_f64(MINUS_FOUR_TENTHS, f64::from(-0.4f32 + case.word(0) as f32 * 0.25));

        let out = e.mem.alloc(0x60);
        e.mem.set_u32(out + 0x50, 0x1234_5678);
args![1u32, 2u32, 3u32, 0x100u32, 0x100u32, out].to_vec()
}).run().assert_same();
    }
}
mod support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIND_AGENT: u32 = 0x00cf_dd70;

    const PAIR_FILTER_CHECK_FIRST: u32 = 0x00de_f2b0;

    const REMOVE_AGENT: u32 = 0x00cc_1160;

    const WORLD_CALL_FIRST: u32 = 0x00c9_1120;

    const WORLD_CALL_SECOND: u32 = 0x00c9_1140;

    const PAIR_FILTER_CHECK_SECOND: u32 = 0x00de_f1e0;

    const REENABLE_COLLISION: u32 = 0x00c9_13b0;

    const NOTIFY_OBJECT: u32 = 0x00d8_7c20;

    const WORLD_QUEUE_OPERATION: u32 = 0x00c9_1160;

    const THIS: u32 = 0x0001_0040;

    fn make_request(e: &mut Engine, ty: u32, flags: (u32, u32), world: u32) -> (u32, u32, u32) {
        e.put_vtable(0x0900_0000, &[0, 0, 0, 0, 0, 0, 0, 0, TYPE_SLOT]);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, 0x0900_0000);
        e.mem.set_u32(object + 8, ty);
        let first = e.mem.alloc(0x40);
        e.mem.set_u32(first + 8, world);
        e.mem.set_u32(first + 0x10, flags.0);
        let second = e.mem.alloc(0x40);
        e.mem.set_u32(second + 0x10, flags.1);
        let request = e.mem.alloc(0x20);
        e.mem.set_u32(request + 0xc, object);
        e.mem.set_u32(request + 0x14, first);
        e.mem.set_u32(request + 0x18, second);
        (request, first, second)
    }

    fn make_world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0xb0);
        e.mem.set_u32(world + 0x94, 0);
        world
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let calls = Rc::clone(&log);
            let address = *address;
            e.register_double(address, move |_, a| {
                calls.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const TYPE_SLOT: u32 = 0x0900_0020;

    fn enable_setup(e: &mut Engine) -> (u32, u32, u32, u32, Log) {
        let world = make_world(e);
        let (request, first, second) = make_request(e, 3, (1, 1), world);
        let log = record(
            e,
            &[WORLD_CALL_FIRST, WORLD_CALL_SECOND, REENABLE_COLLISION],
        );
        e.register(PAIR_FILTER_CHECK_SECOND, |_, _| Ret::default());
        (world, request, first, second, log)
    }

    fn pair(e: &mut Engine, world: u32, word: u32) -> u32 {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, world);
        e.mem.set_u32(pair + 4, word);
        pair
    }

    #[test]
    fn picks_slot_8_for_a_set_flag_and_slot_4_otherwise() {
        Diff::new(entry!(0x00d8_7c20, support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise_sdk::picks_slot_8_for_a_set_flag_and_slot_4_otherwise(Ptr, u32, u8) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.put_vtable(0x0090_2000, &[0, 0x0090_5000, 0x0090_5100]);
        e.register(0x0090_5000, |_, a| Ret {
            eax: 1000 + a[1],
            ..Ret::default()
        });
        e.register(0x0090_5100, |_, a| Ret {
            eax: 2000 + a[1],
            ..Ret::default()
        });
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x40, 0x0090_2000);
args![Ptr::<()>::new(this), 7u32+case.word(0), 1u8].to_vec()
}).run().assert_same();
    }

    #[test]
    fn disable_path_removes_the_agent_and_runs_the_world_tail() {
        Diff::new(entry!(0x00d8_7d70, support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise_sdk::disable_path_removes_the_agent_and_runs_the_world_tail(Ptr, u32))).goes_by_address(&[0x00de_f2b0,0x00c9_1120,0x00c9_1140]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let world = make_world(e);
        e.mem.set_u32(world + 0x8c, 1-case.word(0));
        e.mem.set_u32(world + 0xa4, 1);
        e.mem.set_u32(world + 0x90, 1);
        let (request, _, _) = make_request(e, 3, (1, 1), world);
        let _log = record(e, &[WORLD_CALL_FIRST, WORLD_CALL_SECOND, REMOVE_AGENT]);
        e.register(PAIR_FILTER_CHECK_FIRST, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        e.register(FIND_AGENT, |_, _| Ret {
            eax: 0xa11,
            ..Ret::default()
        });
args![THIS, request].to_vec()
}).goes_by_address(&[0x00cf_dd70, 0x00cc_1160])
.run().assert_same();
    }

    #[test]
    fn enable_path_without_a_filter_holder_reenables_the_pair() {
        Diff::new(entry!(0x00d8_7e30, support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise_sdk::enable_path_without_a_filter_holder_reenables_the_pair(Ptr, u32))).goes_by_address(&[0x00de_f1e0,0x00c9_13b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0000_0000, 0x0002_0000);
        let (_world, request, _first, _second, _log) = enable_setup(e);
args![THIS, request].to_vec()
}).run().assert_same();
    }

    #[test]
    fn queued_operation_or_direct_notification_depends_on_the_worlds_word() {
        Diff::new(entry!(0x00d8_7f00, support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise_sdk::queued_operation_or_direct_notification_depends_on_the_worlds_word(Ptr, u32))).goes_by_address(&[0x00c9_1160]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(WORLD_QUEUE_OPERATION, move |e, a| {
            let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            log.borrow_mut().push((a[0], record));
            Ret::default()
        });
        let _notified = record(e, &[NOTIFY_OBJECT]);
        let busy = make_world(e);
        e.mem.set_u32(busy + 0x94, 2);
        let idle = make_world(e);
        let busy_pair = pair(e, busy, 0x77+case.word(0));
        let _idle_pair = pair(e, idle, 0x88);
args![THIS, busy_pair].to_vec()
}).run().assert_same();
    }
}
mod support_96_zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call_sdk;
    use engine_typed::havok::HAVOK;
    fn entry(e: &mut Engine, first: u32, second: u32) -> u32 {
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + 0x14, first);
        e.mem.set_u32(entry + 0x18, second);
        entry
    }

    fn list(e: &mut Engine, entries: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * entries.len() as u32);
        for (i, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *entry);
        }
        data
    }

    fn object(e: &mut Engine, word: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object + 0x10, 1);
        e.mem.set_u32(object + 0x2c, word);
        object
    }

    #[test]
    fn zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call() {
        Diff::new(entry!(0x00d7_4b70, support_96_zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call_sdk::zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call(u32, i32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let a0 = object(e, 0x03);
        let b0 = object(e, 0x04);


        let a1 = object(e, (9 << 10) | 0x1f);
        let b1 = object(e, (7 << 5) | (6 << 10) | 0x01);
        let entries = [entry(e, a0, b0), entry(e, a1, b1)];
        let data = list(e, &entries);
args![data, 2i32, 5u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_96_init_adds_each_world_of_the_context_to_the_viewer_before_it_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_init_adds_each_world_of_the_context_to_the_viewer_before_it_service;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_ADD_LISTENER_FIRST: u32 = 0x00c9_3820;

    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let data = e.mem.alloc(16);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        data
    }

    fn viewer(e: &mut Engine, capacity: u32) -> u32 {
        install_router(e);
        let base = e.mem.alloc(0x60);
        let listener_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(listener_vtable + 4, ENTITY_SLOT);
        e.mem.set_u32(base + 0x28, listener_vtable);
        let data = e.mem.alloc(16);
        e.mem.set_u32(base + 0x30, data);
        e.mem.set_u32(base + 0x38, capacity);
        e.register(WORLD_ADD_LISTENER_FIRST, |_, _| Ret::default());
        e.register(WORLD_ADD_POST_SIMULATION_LISTENER, |_, _| Ret::default());
        e.register(ENTITY_SLOT, |_, _| Ret::default());
        base
    }

    const ENTITY_SLOT: u32 = 0x0900_0004;

    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOC_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SLOT, |_, _| Ret::default());
        e.register(BUFFER_FREE_SLOT, |_, _| Ret::default());
        allocator
    }

    const ALLOC_SLOT: u32 = 0x0900_0001;

    const BUFFER_FREE_SLOT: u32 = 0x0900_0003;

    const FREE_SLOT: u32 = 0x0900_0002;

    #[test]
    fn init_adds_each_world_of_the_context_to_the_viewer_before_it() {
        Diff::new(entry!(0x00d6_8fc0, support_96_init_adds_each_world_of_the_context_to_the_viewer_before_it_service::init_adds_each_world_of_the_context_to_the_viewer_before_it(Ptr))).goes_by_address(&[0x00d6_8e60]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let base = viewer(e, 4);
        let this = base + 8;

        let world_a = e.mem.alloc(0x80);
        let world_b = e.mem.alloc(0x80);
        let data = pointer_array(e, &[world_a, world_b]);
        let context = e.mem.alloc(0x80);
        e.mem.set_u32(context + 0x6c, data);
        e.mem.set_u32(context + 0x70, 2-case.word(0));
        e.mem.set_u32(this + 0x1c, context);

args![this].to_vec()
}).run().assert_same();
    }
}
mod support_96_locators_follow_both_kinds_of_wrapper_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_locators_follow_both_kinds_of_wrapper_state;
    const GET_WRAPPED_DATA_TWIN: u32 = 0x00cd_f6d0;

    const TYPE_SLOT: u32 = 0x0900_0020;

    fn data(e: &mut Engine, ty: u32) -> u32 {
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, 0x0900_0000);
        e.mem.set_u32(data + 0x1c, ty);
        data
    }

    #[test]
    fn locators_follow_both_kinds_of_wrapper() {
        Diff::new(entry!(0x00d8_4d30, support_96_locators_follow_both_kinds_of_wrapper_state::locators_follow_both_kinds_of_wrapper(u32) -> u32))

            .goes_by_address(&[0x00cd_f6d0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.put_vtable(0x0900_0000, &[0; 9]);
                e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
                e.register(TYPE_SLOT, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0x1c),
                    ..Ret::default()
                });

                e.register(GET_WRAPPED_DATA_TWIN, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0xc),
                    ..Ret::default()
                });
                let inner = data(e, 1);
                let wrapper = data(e, 12);
                e.mem.set_u32(wrapper + 0x18, inner);
                assert_eq!(e.call(0x00d8_4ca0, &args![wrapper]).u32(), inner + 0x50);
                let malleable = data(e, 13);
                e.mem.set_u32(malleable + 0xc, if case.word(0)==0 {wrapper} else {inner});
                args![malleable].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_96_queued_operation_or_direct_notification_depends_on_the_worlds_word_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_queued_operation_or_direct_notification_depends_on_the_worlds_word_state;
    use std::cell::RefCell;
    use std::rc::Rc;
    const NOTIFY_OBJECT: u32 = 0x00d8_7c20;

    const WORLD_QUEUE_OPERATION: u32 = 0x00c9_1160;

    const THIS: u32 = 0x0001_0040;

    fn make_world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0xb0);
        e.mem.set_u32(world + 0x94, 0);
        world
    }

    fn pair(e: &mut Engine, world: u32, word: u32) -> u32 {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, world);
        e.mem.set_u32(pair + 4, word);
        pair
    }

    fn record(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let calls = Rc::clone(&log);
            let address = *address;
            e.register_double(address, move |_, a| {
                calls.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn queued_operation_or_direct_notification_depends_on_the_worlds_word() {
        Diff::new(entry!(0x00d8_7f60, support_96_queued_operation_or_direct_notification_depends_on_the_worlds_word_state::queued_operation_or_direct_notification_depends_on_the_worlds_word(Ptr, u32)))

            .goes_by_address(&[0x00c9_1160]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let calls = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&calls);
                e.register_double(WORLD_QUEUE_OPERATION, move |e, a| {
                    let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                    log.borrow_mut().push((a[0], record));
                    Ret::default()
                });
                let _notified = record(e, &[NOTIFY_OBJECT]);
                let busy = make_world(e);
                e.mem.set_u32(busy + 0x94, 2);
                let idle = make_world(e);
                let busy_pair = pair(e, busy, 0x77+case.word(0));
                let _idle_pair = pair(e, idle, 0x88);
                e.call(0x00d8_7f00, &args![THIS, busy_pair]);
                args![THIS, busy_pair].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::axis_selection_helpers::support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LINEAR_BUILD_JACOBIAN: u32 = 0x00dc_f280;

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    fn block(e: &mut Engine, vectors: u32, contents: &[Vec4]) -> u32 {
        let address = e.mem.alloc(vectors * 16);
        put(e, address, contents);
        address
    }

    fn record(e: &mut Engine, callee: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(callee, move |e, a| {
            let at = a[0];
            let frame = [
                load_vec(e, at),
                load_vec(e, at + 0x10),
                load_vec(e, at + 0x20),
            ];
            log.borrow_mut().push((a.to_vec(), frame));
            Ret::default()
        });
        seen
    }

    type Seen = Rc<RefCell<Vec<(Vec<u32>, [Vec4; 3])>>>;

    fn put(e: &mut Engine, address: u32, vectors: &[Vec4]) {
        for (index, vector) in vectors.iter().enumerate() {
            store_vec(e, address + 16 * index as u32, *vector);
        }
    }

    const VECTOR_PAIR_OP: u32 = 0x004b_4ab0;

    const COLUMNS: [Vec4; 3] = [
        [1.0, 2.0, 3.0, 4.0],
        [0.5, -1.0, 2.0, 8.0],
        [3.0, 0.25, -2.0, 1.0],
    ];

    fn source_vectors() -> [Vec4; 9] {
        std::array::from_fn(|i| [i as f32 + 1.0, 0.5 * i as f32, 2.0 - i as f32, 1.0])
    }

    fn two_transforms(e: &mut Engine) -> (u32, [Vec4; 4], [Vec4; 4]) {
        let first_columns: [Vec4; 4] = [
            COLUMNS[0],
            COLUMNS[1],
            COLUMNS[2],
            [100.0, 200.0, 300.0, 400.0],
        ];
        let second_columns: [Vec4; 4] = [
            [2.0, 0.0, 0.0, 1.0],
            [0.0, 3.0, 0.0, 2.0],
            [0.0, 0.0, 4.0, 3.0],
            [1.0, 1.0, 1.0, 1.0],
        ];
        let object = e.mem.alloc(0x40);
        let first = block(e, 4, &first_columns);
        let second = block(e, 4, &second_columns);
        e.mem.set_u32(object + 0x38, first);
        e.mem.set_u32(object + 0x3c, second);
        (object, first_columns, second_columns)
    }

    const ANGULAR_BUILD_JACOBIAN: u32 = 0x00dc_ee80;

    const AXIS_OFFSETS: u32 = 0x010d_33c0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    fn put_axis_table(e: &mut Engine) {
        for (index, byte) in [
            0u8, 0x10, 0x20, 0, 0x10, 0x20, 0, 0x10, 0x20, 0, 0, 0, 0, 0, 0, 0,
        ]
        .iter()
        .enumerate()
        {
            e.mem.set_u8(AXIS_OFFSETS + index as u32, *byte);
        }
        e.set_global(SIGN_MASK, 0x8000_0000u32);
        e.set_global(SIGN_MASK + 4, 0x8000_0000u32);
        e.set_global(SIGN_MASK + 8, 0x8000_0000u32);
        e.set_global(SIGN_MASK + 12, 0x8000_0000u32);
    }

    #[test]
    fn axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks() {
        Diff::new(entry!(0x00d6_c030, support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector::axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks(u32, u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let _seen = record(e, LINEAR_BUILD_JACOBIAN);
                let first = block(e, 4, &[[0.0; 4], [0.0; 4], [0.0; 4], [1.0, 2.0, 3.0, 4.0]]);
                let second = block(e, 4, &[[9.0; 4], [8.0; 4], [7.0; 4], [5.0, 6.0, 7.0, 8.0 + case.word(0) as f32 * 0.25]]);
                let holder = e.mem.alloc(8);
                e.mem.set_u8(holder + 2, 1);
                args![first, second, holder, 0xaaaau32, 0xbbbbu32].to_vec()
            })
            .goes_by_address(&[0x00dc_f280])
            .run()
            .assert_same();
    }

    #[test]
    fn cross_product_builder_combines_the_two_crosses_with_the_scale() {
        Diff::new(entry!(0x00d6_c080, support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector::cross_product_builder_combines_the_two_crosses_with_the_scale(u32, u32, u32, u32, u32, f32, f32)))
            .goes_by_address(&[0x004b_4ab0])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let ecx = block(e, 1, &[[1.0, 2.0, 3.0, 4.0]]);
                let edx = block(e, 1, &[[0.5, 0.25, 2.0, 1.0]]);
                let edi = block(e, 1, &[]);
                let first = block(e, 6, &[]);
                let second = block(e, 6, &[]);
                put(e, first + 0x40, &[[1.0, 1.0, 1.0, 1.0]]);
                put(e, second + 0x40, &[[2.0, 0.0, 1.0, 3.0]]);
                let results: [Vec4; 2] = [[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]];
                let count = Rc::new(RefCell::new(0usize));
                let seen = Rc::new(RefCell::new(Vec::new()));
                let (counter, log) = (Rc::clone(&count), Rc::clone(&seen));
                e.register_double(VECTOR_PAIR_OP, move |e, a| {
                    let mut n = counter.borrow_mut();
                    store_vec(e, a[0], results[*n]);
                    log.borrow_mut().push(a.to_vec());
                    *n += 1;
                    Ret::default()
                });
                args![ecx, edx, edi, first, second, 2.0f32, 3.0f32 + case.word(0) as f32 * 0.25].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn transform_product_scales_the_columns_and_adds_the_translation() {
        Diff::new(entry!(0x00d6_c1d0, support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector::transform_product_scales_the_columns_and_adds_the_translation(u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let left = block(
                    e,
                    4,
                    &[COLUMNS[0], COLUMNS[1], COLUMNS[2], [10.0, 20.0, 30.0, 40.0]],
                );
                let vectors: [Vec4; 4] = [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [1.0, 2.0, 3.0, 0.0],
                    [0.5, 0.25, 2.0, 1.0 + case.word(0) as f32 * 0.25],
                ];
                let right = block(e, 4, &vectors);
                let result = block(e, 4, &[]);
                args![left, right, result].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn two_transforms_of_four_vectors_each_with_translations_added() {
        Diff::new(entry!(0x00d6_c240, support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector::two_transforms_of_four_vectors_each_with_translations_added(u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let (object, _first, _second) = two_transforms(e);
                let mut vectors = source_vectors(); vectors[0][0]+=case.word(0) as f32;
                let source = block(e, 9, &vectors);
                let out_first = block(e, 4, &[]);
                let out_second = block(e, 4, &[]);
                args![out_first, source, object, out_second].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn two_column_passes_read_the_second_pointer_after_the_first_pass() {
        Diff::new(entry!(0x00d6_c3c0, support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector::two_column_passes_read_the_second_pointer_after_the_first_pass(u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let (object, _first, _second) = two_transforms(e);
                let mut vectors = source_vectors(); vectors[0][0]+=case.word(0) as f32;
                let source = block(e, 8, &vectors[..8]);
                let out_first = block(e, 4, &[]);
                let out_second = block(e, 4, &[]);
                args![object, out_first, source, out_second].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn angular_info_calls_twice_with_the_next_axes_and_the_flipped_one() {
        Diff::new(entry!(0x00d6_c470, support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector::angular_info_calls_twice_with_the_next_axes_and_the_flipped_one(u32, u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                put_axis_table(e);
                let _seen = record(e, ANGULAR_BUILD_JACOBIAN);
                let holder = e.mem.alloc(8);
                e.mem.set_u8(holder + 2, 1);
                let own = block(e, 3, &[[0.0; 4], [1.0, 2.0, 3.0, 4.0], [0.0; 4]]);
                let other = block(
                    e,
                    3,
                    &[
                        [10.0, 11.0, 12.0, 13.0],
                        [20.0, 21.0, 22.0, 23.0],
                        [30.0, 31.0, 32.0, 33.0 + case.word(0) as f32 * 0.25],
                    ],
                );
                args![holder, own, other, 0x77u32, 0x88u32].to_vec()
            })
            .goes_by_address(&[0x00dc_ee80])
            .run()
            .assert_same();
    }

    #[test]
    fn angular_loop_runs_once_per_axis_and_not_at_all_for_a_zero_count() {
        Diff::new(entry!(0x00d6_c500, support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks_vector::angular_loop_runs_once_per_axis_and_not_at_all_for_a_zero_count(u32, u32, u32, u32, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                put_axis_table(e);
                let _seen = record(e, ANGULAR_BUILD_JACOBIAN);
                let holder = e.mem.alloc(8);
                let base_first = block(
                    e,
                    3,
                    &[
                        [1.0, 1.0, 1.0, 1.0],
                        [2.0, 2.0, 2.0, 2.0],
                        [3.0, 3.0, 3.0, 3.0],
                    ],
                );
                let base_second = block(
                    e,
                    3,
                    &[
                        [4.0, 4.0, 4.0, 4.0],
                        [5.0, 5.0, 5.0, 5.0],
                        [6.0, 6.0, 6.0, 6.0 + case.word(0) as f32 * 0.25],
                    ],
                );

                e.mem.set_u8(holder + 2, 1);
                e.mem.set_u8(holder + 3, 0);
                args![holder, 0x51u32, base_first, base_second, 0x53u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
