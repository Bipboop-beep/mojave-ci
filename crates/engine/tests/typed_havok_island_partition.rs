//! Differential checks for simulation island splitting and agent removal.
use engine as _;
mod split {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_partition::split;
    const AGENT_COPY_AND_RELINK_ENTRY: u32 = 0x00cf_eca0;

    const ARRAY_REDUCE: u32 = 0x00c9_09d0;

    const ARRAY_RESERVE_EXACT: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ENTITY_ISLAND: u32 = 0xcc;

    const ISLAND_ARRAY_38: u32 = 0x38;

    const ISLAND_BUILD_UNION_FIND: u32 = 0x00d0_74c0;

    const ISLAND_ENTITIES: u32 = 0x48;

    const ISLAND_ENTITY_COUNT: u32 = 0x4c;

    const ISLAND_INDEX: u32 = 0x20;

    const ISLAND_TRACK_CAPACITY: u32 = 0x64;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const UNION_FIND_CONSTRUCTOR: u32 = 0x00d2_7f70;

    const UNION_FIND_FILL_SIZES: u32 = 0x00d2_8120;

    const UNION_FIND_PICK_GROUP: u32 = 0x00d2_81b0;

    const UNION_FIND_REINDEX: u32 = 0x00d2_82c0;

    const WORLD_AFTER_SPLIT: u32 = 0x00c9_1230;

    const WORLD_AFTER_SPLIT_MOVE: u32 = 0x00c9_11f0;

    const WORLD_FIXED_ISLAND: u32 = 0x20;

    const ALLOCATE_BLOCK: u32 = 0x0300_0100;

    const ALLOCATOR_VTABLE: u32 = 0x0300_0000;

    const FREE_ARRAY: u32 = 0x0300_0120;

    const FREE_BLOCK: u32 = 0x0300_0110;

    const NEW_ISLAND_BYTES: u32 = 0x70;

    fn array(e: &mut Engine, header: u32, values: &[u32], capacity: u32) {
        let data = e.mem.alloc(capacity * 4 + 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, values.len() as u32);
        e.mem.set_u32(header + 8, capacity);
    }

    fn entity(e: &mut Engine, island: u32) -> u32 {
        let entity = e.mem.alloc(0x120);
        e.mem.set_u32(entity + ENTITY_ISLAND, island);
        entity
    }

    #[test]
    fn split_simulation_island() {
        Diff::new(entry!(
            0x00cb_6060,
            split::split_simulation_island(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let entity_groups = [0u32, 0];
            let group_sizes = [2u32 - case.word(0)];
            let count = 2u32 - case.word(0);
            let router = e.mem.alloc(0x20);
            let stack = e.mem.alloc(0x1000);
            e.mem.set_u32(router, stack);
            for (i, group) in entity_groups.iter().enumerate() {
                e.mem.set_u32(stack + 4 * i as u32, *group);
            }
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, ALLOCATE_BLOCK, FREE_BLOCK, 0, FREE_ARRAY],
            );
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let new_island = e.mem.alloc(NEW_ISLAND_BYTES);
            e.register_double(ALLOCATE_BLOCK, move |_, _| new_island.into_ret());
            for address in [FREE_BLOCK, FREE_ARRAY] {
                e.register_double(address, |_, _| Ret::default());
            }
            for address in [
                MEM_SET,
                WORLD_AFTER_SPLIT_MOVE,
                WORLD_AFTER_SPLIT,
                AGENT_COPY_AND_RELINK_ENTRY,
                ARRAY_REDUCE,
                UNION_FIND_REINDEX,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(UNION_FIND_CONSTRUCTOR, move |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 4, a[2]);
                Ret::default()
            });
            for addr in [
                ISLAND_BUILD_UNION_FIND,
                UNION_FIND_PICK_GROUP,
                ARRAY_RESERVE_MORE,
                ARRAY_RESERVE_EXACT,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(UNION_FIND_FILL_SIZES, move |e, a| {
                let array = a[1];
                let data = e.mem.u32(array);
                for (i, size) in group_sizes.iter().enumerate() {
                    e.mem.set_u32(data + 4 * i as u32, *size);
                }
                e.mem.set_u32(array + 4, group_sizes.len() as u32);
                Ret::default()
            });
            let world = e.mem.alloc(0x400);
            let island = e.mem.alloc(0x80);
            e.mem.set_u32(island, 0);
            let list = e.mem.alloc(0x10);
            array(e, list, &[], 4);
            let entities: Vec<u32> = (0..count).map(|_| entity(e, island)).collect();
            array(e, island + ISLAND_ENTITIES, &entities, 8);
            e.mem.set_u32(island + ISLAND_ENTITY_COUNT, count);
            array(e, island + ISLAND_ARRAY_38, &[], 4);
            e.mem.set_u16(island + ISLAND_INDEX, 0);
            e.mem.set_u32(world + WORLD_FIXED_ISLAND, 0x7777);

            e.mem.set_u32(island + ISLAND_TRACK_CAPACITY, 0x8000_0000);

            args![island, world, list, 0u32].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00d2_7f70,
            0x00d0_74c0,
            0x00d2_8120,
            0x00cb_1280,
            0x00d2_81b0,
        ])
        .run()
        .assert_same();
    }
}
mod agents {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_partition::agents;
    const AGENT_COPY_AND_RELINK_ENTRY: u32 = 0x00cf_eca0;

    const AGENT_DEALLOCATE_ENTRY: u32 = 0x00cf_e020;

    const AGENT_UTIL_GET_ISLAND_FROM_ENTRY: u32 = 0x00cc_0e20;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ENTITY_ISLAND: u32 = 0xcc;

    const ENTITY_MOTION_TYPE: u32 = 0xe8;

    const LINKED_COLLIDABLE_ENTRIES: u32 = 0x00d0_81e0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MOTION_FIXED: u32 = 5;

    const ALLOCATE: u32 = 0x0200_0100;

    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;

    const FREE: u32 = 0x0200_0110;

    const OBJECT_SLOT_10: u32 = 0x0200_0300;

    const OBJECT_SLOT_14: u32 = 0x0200_0304;

    const OBJECT_SLOT_18: u32 = 0x0200_0308;

    const OBJECT_SLOT_1C: u32 = 0x0200_030c;

    const OBJECT_SLOT_20: u32 = 0x0200_0310;

    const OBJECT_SLOT_2C: u32 = 0x0200_0314;

    const OBJECT_SLOT_64: u32 = 0x0200_0318;

    const OBJECT_SLOT_6C: u32 = 0x0200_031c;

    const OBJECT_VTABLE: u32 = 0x0200_0200;

    fn stub(e: &mut Engine, addrs: &[u32]) {
        for &addr in addrs {
            e.register(addr, |_, _| 0u32.into_ret());
        }
    }

    #[test]
    fn remove_fixed_partner_agents() {
        Diff::new(entry!(
            0x00cb_3ee0,
            agents::remove_fixed_partner_agents(Ptr, Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00cc_0e20])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00d0_81e0, 0x00cf_eca0, 0x00cf_e020])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let router = e.mem.alloc(0x20);
            let allocator = e.mem.alloc(0x10);
            let stack = e.mem.alloc(0x1000);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |_, _| 0u32.into_ret());
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                let (array, element) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
                let fresh = e.mem.alloc(capacity * element);
                let old = e.mem.bytes(e.mem.u32(array), size * element);
                e.mem.write(fresh, &old);
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                0u32.into_ret()
            });

            let mut words = vec![0u32; 28];
            words[0x10 / 4] = OBJECT_SLOT_10;
            words[0x14 / 4] = OBJECT_SLOT_14;
            words[0x18 / 4] = OBJECT_SLOT_18;
            words[0x1c / 4] = OBJECT_SLOT_1C;
            words[0x20 / 4] = OBJECT_SLOT_20;
            words[0x2c / 4] = OBJECT_SLOT_2C;
            words[0x64 / 4] = OBJECT_SLOT_64;
            words[0x6c / 4] = OBJECT_SLOT_6C;
            e.put_vtable(OBJECT_VTABLE, &words);
            for slot in [
                OBJECT_SLOT_10,
                OBJECT_SLOT_14,
                OBJECT_SLOT_18,
                OBJECT_SLOT_1C,
                OBJECT_SLOT_20,
                OBJECT_SLOT_2C,
                OBJECT_SLOT_64,
                OBJECT_SLOT_6C,
            ] {
                e.register(slot, |_, _| 0u32.into_ret());
            }
            let _ = router;
            stub(e, &[AGENT_COPY_AND_RELINK_ENTRY, AGENT_DEALLOCATE_ENTRY]);
            let entity = e.mem.alloc(0x220);
            let entity_island = e.mem.alloc(0x6c);
            e.mem.set_u32(entity + ENTITY_ISLAND, entity_island);

            let fixed = e.mem.alloc(0x220);
            e.mem.set_u8(fixed + ENTITY_MOTION_TYPE, 5);
            let dynamic = e.mem.alloc(0x220);
            e.mem.set_u8(dynamic + ENTITY_MOTION_TYPE, 1);
            let partner_island = e.mem.alloc(0x6c);
            e.mem.set_u32(dynamic + ENTITY_ISLAND, partner_island);

            for partner in [fixed, dynamic] {
                e.mem.set_i8(partner + 0x20, -0x10);
            }
            let entries = e.mem.alloc(12);
            let data = e.mem.alloc(16);
            e.mem.set_u32(data, 0xa1);
            e.mem.set_u32(data + 4, fixed + 0x10);
            e.mem.set_u32(data + 8, 0xa2);
            e.mem.set_u32(data + 12, dynamic + 0x10);
            e.mem.set_u32(entries, data);
            e.mem.set_u32(entries + 4, 2 - case.word(0));
            e.register_double(LINKED_COLLIDABLE_ENTRIES, move |_, _| entries.into_ret());
            e.register_double(AGENT_UTIL_GET_ISLAND_FROM_ENTRY, move |_, _| {
                entity_island.into_ret()
            });
            args![0x7000u32, entity, 0x8000u32, MOTION_FIXED].to_vec()
        })
        .run()
        .assert_same();
    }
}
