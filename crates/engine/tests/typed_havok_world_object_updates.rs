//! Differential fixtures for Havok world object updates.
use engine as _;
mod bhkworld_world {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_object_updates::bhkworld_world;
    use engine_typed::havok::world_object_updates::BhkWorld;
    use engine_typed::havok::HAVOK;
    fn quiet(e: &mut Engine, addresses: &[u32]) {
        for &address in addresses {
            e.register_double(address, |_, _| Ret::default());
        }
    }

    fn world_with(e: &mut Engine, hk_world: u32) -> Ptr<BhkWorld> {
        let this: Ptr<BhkWorld> = e.new_object();
        let mut slots = vec![0; 0x30];
        slots[0x94 / 4] = GETTER;
        e.put_vtable(0x0400_0000, &slots);
        e.mem.set_u32(this.addr(), 0x0400_0000);
        e.mem.set_u32(this.addr() + 0x98, hk_world);
        e.register_double(GETTER, |e, a| ret(e.mem.u32(a[0] + 0x98)));
        this
    }

    const GETTER: u32 = 0x0400_0094;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const HAVOK_RELEASE: u32 = 0x00c9_05b0;

    const MEMSET: u32 = 0x00ec_61c0;

    const SCOPE_WORD: u32 = 0x2b4;

    fn memset_double(e: &mut Engine) {
        e.register_double(MEMSET, |e, a| {
            e.mem.write(a[0], &vec![0; a[2] as usize]);
            Ret::default()
        });
    }

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(items.len() as u32 * 4 + 16);
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(array + i as u32 * 4, *item);
        }
        array
    }

    fn scope_marker(e: &mut Engine) -> u32 {
        let tls = e.tls();
        e.mem.set_u32(tls + SCOPE_WORD, 7);
        tls
    }

    const HEAP_FREE: u32 = 0x00aa_4060;

    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    fn interlocked_doubles(e: &mut Engine) {
        e.register_double(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
        e.register_double(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            ret(value)
        });
    }

    fn counted_object(e: &mut Engine, table: u32, delete_address: u32) -> u32 {
        e.put_vtable(table, &[0, delete_address]);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        e.mem.set_u32(object + 4, 1);
        object
    }

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const GLOBAL_QUATERNION_BIAS: u32 = 0x010c_71e0;

    const OBJECT_RECORD: u32 = 0x00c4_3490;

    const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;

    const SET_COLLISION_OBJECT: u32 = 0x0062_bc90;

    fn move_fixture(e: &mut Engine, blocked: bool) -> MoveFixture {
        let this = world_with(e, 0);
        registered(e, 2);
        interlocked_doubles(e);
        let collision = e.mem.alloc(0x40);
        let body = e.mem.alloc(0x80);
        let _node = visitable_object_with(e, 1, collision);
        let other = visitable_object_with(e, 2, FOUND);
        e.mem.set_u32(collision + 0x10, body);
        vtable_at(e, 0x0400_b400, &[(0xb4, 0x0400_b4f0)]);
        e.mem.set_u32(collision, 0x0400_b400);
        e.register_double(0x0400_b4f0, move |_, _| ret(blocked as u32));
        for lane in 0..4 {
            e.mem.set_f32(GLOBAL_QUATERNION_BIAS + lane * 4, -0.5);
        }
        let _sink = record_requests(e, 0, 0);
        let _prelude = record_requests(e, 0xa, 0);
        quiet(e, &[SET_COLLISION_OBJECT]);
        MoveFixture { this, other }
    }

    const FOUND: u32 = 0x0abc_0001;

    struct MoveFixture {
        this: Ptr<BhkWorld>,
        other: u32,
    }

    fn record_requests(e: &mut Engine, kind: u32, reply: u32) -> u32 {
        let sink = e.mem.alloc(0x40);
        let double = 0x0400_8000 + kind * 4;
        e.mem.set_u32(REQUEST_CALLBACK_TABLE + kind * 4, double);
        e.register_double(double, move |e, a| {
            let bytes = e.mem.bytes(a[1], 0x1c);
            e.mem.write(sink, &bytes);
            e.mem.set_u32(sink + 0x20, a[0]);
            let count = e.mem.u32(sink + 0x24);
            e.mem.set_u32(sink + 0x24, count + 1);
            if reply != 0 {
                e.mem.set_u32(a[1] + 0xc, reply);
            }
            Ret::default()
        });
        sink
    }

    fn registered(e: &mut Engine, bits: u32) {
        let record = e.mem.alloc(0x20);
        e.mem.set_u32(record + 0xc, bits);
        e.register_double(OBJECT_RECORD, move |_, _| ret(record));
    }

    fn visitable_object_with(e: &mut Engine, id: u32, found: u32) -> u32 {
        let base = 0x0400_c000 + id * 0x1000;
        vtable_at(e, base, &[(0xc, base + 0x800)]);
        vtable_at(e, base + 0x400, &[(0x38, base + 0x804)]);
        e.register_double(base + 0x800, |_, _| Ret::default());
        e.register_double(base + 0x804, move |_, _| ret(found));
        let object = e.mem.alloc(0xb0);
        let holder = e.mem.alloc(0x10);
        e.mem.set_u32(object, base);
        e.mem.set_u32(object + 0x1c, holder);
        e.mem.set_u32(holder, base + 0x400);
        object
    }

    fn vtable_at(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        let mut table = vec![0u32; 0x80];
        for &(offset, target) in slots {
            table[(offset / 4) as usize] = target;
        }
        e.put_vtable(address, &table);
    }

    #[test]
    fn bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory() {
        Diff::new(entry!(
            0x00c6_8050,
            bhkworld_world::bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory(Ptr)
        ))
        .goes_by_address(&[0x00cb_bfc0, 0x00cb_b930])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let index = 2 + case.word(0);
            let table = e.mem.alloc(0x2e0);
            e.mem.set_u32(table + 0x2d8, index);
            let element = table + 0x18 + index * 0x2c;
            let block = e.mem.alloc(0x40);
            let allocator = counted_object(e, 0x0400_3000, 0x0400_3100);
            let manager = e.mem.alloc(8);
            e.put_vtable(0x0400_3200, &[0, 0, 0, 0x0400_3300]);
            e.mem.set_u32(manager, 0x0400_3200);
            e.register_double(0x0400_3100, move |_, _a| ret(block));
            e.register_double(0x0400_3300, move |_, _a| Ret::default());
            e.register_double(0x00cb_bfc0, move |_, _| ret(manager));
            e.register_double(0x00cb_b930, move |e, _a| {
                e.mem.set_u32(element + 0x14, allocator);
                Ret::default()
            });
            e.register_double(GET_CURRENT_THREAD_ID, |_, _| ret(0x1234));
            quiet(e, &[ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION]);

            args![table].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_create_cinfo() {
        Diff::new(entry!(
            0x00c6_87b0,
            bhkworld_world::bhk_world_create_cinfo(Ptr<BhkWorld>, Ptr) -> Ptr
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c6_81c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let hk_world = 0x0500_0000 + case.word(0) * 16;
            let this = world_with(e, hk_world);
            let created = e.mem.alloc(4);
            let object = e.mem.alloc(0x100);
            let allocator = counted_object(e, 0x0400_5000, 0x0400_5100);
            e.register_double(0x0400_5100, move |_, _a| ret(object));
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            quiet(e, &[0x00c9_0b80, 0x00c9_1c50]);

            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn flush_of_entity_additions_clamps_and_empties_the_batch() {
        Diff::new(entry!(
            0x00c6_8a40,
            bhkworld_world::flush_of_entity_additions_clamps_and_empties_the_batch(Ptr<BhkWorld>)
        ))
        .allow_nan_payloads()
        .max_calls(20000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _tls = scope_marker(e);
            let world = 0x0500_0000;
            let this = world_with(e, world);
            let entity = e.mem.alloc(0x100);
            let array = pointer_array(e, &vec![entity; 3000]);
            e.set(this, BhkWorld::pEntityBatch, Ptr::new(array));
            e.set(
                this,
                BhkWorld::iEntityBatchCount,
                3500 - case.word(0) * 1000,
            );
            quiet(
                e,
                &[
                    0x00c9_4bd0,
                    0x00c9_1620,
                    0x00c9_2a80,
                    0x00cb_6e70,
                    HAVOK_RELEASE,
                ],
            );
            memset_double(e);

            args![this].to_vec()
        })
        .goes_by_address(&[0x00c6_74d0])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_add_objects_and_move_controller() {
        Diff::new(entry!(
            0x00c6_9960,
            bhkworld_world::bhk_world_add_objects_and_move_controller(
                Ptr<BhkWorld>,
                Ptr,
                Ptr,
            ) -> bool
        ))
        .goes_by_address(&[0x0062_bc90])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let f = move_fixture(e, case.word(0) != 0);
            let _scope = scope_marker(e);
            let this = f.this;
            args![this, 0u32, f.other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_update_actions() {
        Diff::new(entry!(
            0x00c6_a540,
            bhkworld_world::bhk_world_update_actions(Ptr<BhkWorld>, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = world_with(e, 0);
            interlocked_doubles(e);
            quiet(e, &[HEAP_FREE]);
            e.register_double(0x0400_d0f0, |_, _| ret(0x0500_0000));
            e.register_double(0x0400_d0f4, |_, _| Ret::default());
            e.register_double(0x0400_d0f8, |_, _| ret(0));
            let live = e.mem.alloc(0x20);
            let dead = e.mem.alloc(0x20);

            let delete = e.mem.alloc(8);
            e.mem.set_u32(delete, 0);
            vtable_at(
                e,
                0x0400_d000,
                &[(0x94, 0x0400_d0f0), (0xc4, 0x0400_d0f4), (4, 0x0400_d0fc)],
            );
            vtable_at(
                e,
                0x0400_d400,
                &[(0x94, 0x0400_d0f8), (0xc4, 0x0400_d0f4), (4, 0x0400_d0fc)],
            );
            e.register_double(0x0400_d0fc, move |e, _a| {
                let n = e.mem.u32(delete);
                e.mem.set_u32(delete, n + 1);

                Ret::default()
            });
            e.mem.set_u32(live, 0x0400_d000);
            e.mem.set_u32(live + 4, 1);
            e.mem.set_u32(dead, 0x0400_d400);
            e.mem.set_u32(dead + 4, 1);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, dead);
            e.mem.set_u32(this.addr() + 0x90, live);
            e.mem.set_u32(this.addr() + 0x94, second);

            args![this, 0.25f32 + case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
