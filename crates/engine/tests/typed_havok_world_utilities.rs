//! Differential fixtures for Havok world utilitiess.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpworldconstraintutil_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldconstraintutil_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_CONSTRAINT_INFO: u32 = 0x00cb_74d0;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_INSERT: u32 = 0x00d2_7ec0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_MOVE: u32 = 0x00cb_1270;

    const MERGE_ISLANDS: u32 = 0x00cb_5570;

    struct AddRig {
        instance: u32,
        master: u32,
        other: u32,
        island: u32,
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn body(e: &mut Engine) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(0x30 * 4);
        e.mem.set_u32(body + 0xac, records);
        e.mem.set_u16(body + 0xb2, 4);
        let block = e.mem.alloc(0x100);
        e.mem.set_u32(body + 0xc0, block);
        e.mem.set_u32(body + 0xc8, 0x100);
        let slaves = e.mem.alloc(0x40);
        e.mem.set_u32(body + 0xb4, slaves);
        e.mem.set_u32(body + 0xbc, 0x8000_0004);
        body
    }

    fn log_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    fn mem_move_double(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(MEM_MOVE, move |e, a| {
            log.borrow_mut().push((MEM_MOVE, a.to_vec()));
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
    }

    #[test]
    fn hkp_world_constraint_util_add_constraint() {
        Diff::new(entry!(
            0x00d2_7ac0,
            hkpworldconstraintutil_agent::hkp_world_constraint_util_add_constraint(u32, Ptr)
        ))
        .goes_by_address(&[0x00cb_74d0, 0x00d2_7f50, 0x00c8_5750, 0x00cb_1270])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let master_fixed: bool = false;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for address in [
                ADD_REFERENCE,
                MERGE_ISLANDS,
                ADD_CONSTRAINT_INFO,
                ARRAY_RESERVE,
            ] {
                log_double(e, &log, address);
            }
            mem_move_double(e, &log);

            e.register_double(ARRAY_INSERT, |e, a| {
                let (array, index, source) = (a[0], a[1], a[2]);
                let size = u32::from(e.mem.u16(array + 4));
                let data = e.mem.u32(array);
                let tail = e.mem.bytes(data + index * 0x30, (size - index) * 0x30);
                e.mem.write(data + (index + 1) * 0x30, &tail);
                let record = e.mem.bytes(source, 0x30);
                e.mem.write(data + index * 0x30, &record);
                e.mem.set_u16(array + 4, (size + 1) as u16);
                Ret::default()
            });
            let island = e.mem.alloc(0x40);
            let mut bodies = [0u32; 2];
            for body_slot in &mut bodies {
                *body_slot = body(e);
                e.mem.set_u32(*body_slot + 0xcc, island);
                e.mem.set_u8(*body_slot + 0xd2, 0x5);
            }
            let (a, b) = (bodies[0], bodies[1]);
            if master_fixed {
                e.mem.set_u8(a + 0xe8, 5);
            }
            let (master, other) = if master_fixed { (b, a) } else { (a, b) };

            let runtime_calls = Rc::new(RefCell::new(Vec::new()));
            let initialized = Rc::clone(&runtime_calls);
            let atom = e.mem.alloc(0x20);
            e.mem.set_u16(atom, 1);
            e.register_double(0x0900_003c, move |e, a| {
                e.mem.set_u32(a[1] + 0x10, atom);
                e.mem.set_u16(a[1] + 0x14, 0x20);
                Ret::default()
            });
            let reported = e.mem.alloc(4);
            e.mem.set_u8(reported, 1);
            e.register_double(0x0900_0034, move |_, _| Ret {
                eax: reported,
                ..Ret::default()
            });
            e.register_double(0x0900_0024, |e, a| {
                e.mem.set_u32(a[2], 0x15);
                Ret::default()
            });
            e.register_double(0x0900_002c, move |_, a| {
                initialized.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let data_vtable = e.mem.alloc(0x80);
            for slot in [0x3c, 0x34, 0x24, 0x2c] {
                e.mem.set_u32(data_vtable + slot, 0x0900_0000 + slot);
            }
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(data, data_vtable);
            e.register_double(0x0900_0018, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            let instance_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(instance_vtable + 0x18, 0x0900_0018);
            let instance = e.mem.alloc(0x40);
            e.mem.set_u32(instance, instance_vtable);
            e.mem.set_u32(instance + 0xc, data);
            e.mem.set_u32(instance + 0x14, a);
            e.mem.set_u32(instance + 0x18, b);
            e.mem.set_u8(instance + 0x1c, 3);
            e.mem.set_u8(instance + 0x1d, 9);
            e.mem.set_u32(instance + 0x34, 7);

            let router = e.mem.alloc(0x20);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let records = e.mem.u32(master + 0xac);
            let existing_instance = e.mem.alloc(0x40);
            e.mem.set_u32(records, existing_instance);
            e.mem.set_u32(existing_instance + 0x30, records);
            e.mem.set_u8(records + 0x13, 5);
            e.mem.set_u16(master + 0xb0, 1);
            let block = e.mem.u32(master + 0xc0);
            e.mem.set_u32(records + 0x1c, block);
            e.mem.set_u16(records + 0x20, 0x10);
            e.mem.set_u32(master + 0xc4, 0x10);
            e.mem.write(block, &[0xab; 0x10]);
            let rig = AddRig {
                instance,
                master,
                other,
                island,
            };
            let (instance, _master, _other, _island) =
                (rig.instance, rig.master, rig.other, rig.island);

            args![0xdeadu32 + case.word(0), instance].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpworldagentutil_computation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldagentutil_computation;
    #[test]
    fn hkp_world_agent_util_remove_agent() {
        Diff::new(entry!(0x00cc_10b0, hkpworldagentutil_computation::hkp_world_agent_util_remove_agent(Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let entry = e.mem.alloc(0x20);
                let manager = e.mem.alloc(8);
                let table = e.mem.alloc(0x30);
                e.mem.set_u32(entry + 8, manager);
                e.mem.set_u32(manager, table);
                e.mem.set_u32(table + 0x24, 0x0900_0004);
                let island = e.mem.alloc(0x100);
                let holder = e.mem.alloc(0x90);
                e.mem.set_u32(island + 0x18, holder);
                e.mem.set_u32(holder + 0x80, 0x1111);
                e.mem.set_u8(island + 0x25, 0xfe+case.word(0) as u8);
                for k in [0x10, 0x14] {
                    let owner = e.mem.alloc(0x100);
                    e.mem.set_u32(entry + k, owner + 32);
                    e.mem.set_u8(owner + 48, 0xe0);
                    e.mem.set_u32(owner + 0xcc, island);
                }
                e.register_double(0x0900_0004, |_, _| Ret {
                    eax: 0xa5,
                    ..Ret::default()
                });
                e.register_double(0x00cf_ea30, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![entry].to_vec()
            })
            .goes_by_address(&[0x00cf_ea30]).run()
            .assert_same();
    }
}
mod hkpworldagentutil_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldagentutil_dispatch;
    use engine_typed::havok::HAVOK;
    fn block(e: &mut Engine, chunks: &[u32]) -> u32 {
        let b = e.mem.alloc(0x80);
        let array = e.mem.alloc(4 * chunks.len().max(1) as u32);
        for (i, c) in chunks.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *c);
        }
        e.mem.set_u32(b + 0x5c, array);
        e.mem.set_i32(b + 0x60, chunks.len() as i32);
        b
    }

    #[test]
    fn hkp_world_agent_util_get_island_from_agent_entry() {
        Diff::new(entry!(0x00cc_0e20, hkpworldagentutil_dispatch::hkp_world_agent_util_get_island_from_agent_entry(u32, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0x1000,0x1010,0x1200,0x5010])]).setup(|e, c| {
                let small = block(e, &[0x1000]);
                let big = block(e, &[0x5000, 0x6000, 0x7000]);
                args![c.word(0),small,big].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpworldlinearcaster_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldlinearcaster_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF_01016248: u32 = 0x0101_6248;

    const ONES_010EC7F0: u32 = 0x010e_c7f0;

    #[test]
    fn hkp_world_linear_caster_linear_cast() {
        Diff::new(entry!(
            0x00cf_aed0,
            hkpworldlinearcaster_dispatch::hkp_world_linear_caster_linear_cast(
                Ptr, Ptr, Ptr, Ptr, u32, Ptr, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_6000, 0x1000);
            e.map(0x010e_c000, 0x1000);
            e.set_global(HALF_01016248, 0.5f32);
            for i in 0..4 {
                e.set_global(ONES_010EC7F0 + 4 * i, 1.0f32);
            }

            let mut slots = vec![0u32; 8];
            slots[0x1c / 4] = 0x0090_5000;
            e.put_vtable(0x0090_2000, &slots);
            let holder = e.mem.alloc(0x20);
            e.mem.set_u32(holder, 0x0090_2000);
            e.mem.set_u32(holder + 0xc, 0xabcd);
            let body = e.mem.alloc(0x40);
            for (i, value) in [1.0f32, 2.0, 3.0, 0.0].iter().enumerate() {
                e.mem.set_f32(body + 0x30 + 4 * i as u32, *value);
            }
            let collidable = e.mem.alloc(0x10);
            e.mem.set_u32(collidable, holder);
            e.mem.set_u32(collidable + 8, body);
            e.register(0x0090_5000, |e, a| {
                assert_eq!(a[2], 0.25f32.to_bits());
                for (i, v) in [1.0f32, 2.0, 3.0, 4.0, 3.0, 2.0, 1.0, 0.0]
                    .iter()
                    .enumerate()
                {
                    e.mem.set_f32(a[3] + 4 * i as u32, *v);
                }
                Ret::default()
            });

            let mut collector_slots = vec![0u32; 0x20];
            collector_slots[0x6c / 4] = 0x0090_5100;
            e.put_vtable(0x0090_3000, &collector_slots);
            let collector = e.mem.alloc(8);
            e.mem.set_u32(collector, 0x0090_3000);
            let block = Rc::new(RefCell::new(Vec::new()));
            let block_log = Rc::clone(&block);
            e.register_double(0x0090_5100, move |e, a| {
                let words: Vec<u32> = (0..0x24).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                block_log.borrow_mut().push((a.to_vec(), words));
                Ret::default()
            });

            let input = e.mem.alloc(0x20);
            for (i, v) in [5.0f32, 5.0, 5.0, 0.0, 9.0, 0.25].iter().enumerate() {
                e.mem.set_f32(input + 4 * i as u32, *v);
            }
            let config = e.mem.alloc(0x50);
            for i in 0..0x14 {
                e.mem.set_u32(config + 4 * i, 0x100 + i);
            }
            let this = e.mem.alloc(0x90);
            args![
                Ptr::<()>::new(this),
                Ptr::<()>::new(collector),
                Ptr::<()>::new(collidable),
                Ptr::<()>::new(input),
                11u32,
                Ptr::<()>::new(config),
                33u32 + case.word(0),
                44u32,
                55u32,
                66u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkreferencedobject_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkreferencedobject_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LOCK_RECORD: u32 = 0x0126_81d4;

    const LOCK_TLS_INDEX: u32 = 0x0126_81d8;

    const LOCK: u32 = 0x0900_0000;

    fn object(e: &mut Engine, size: u16, count: u16) -> (u32, Rc<RefCell<Vec<u32>>>) {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, DESTRUCTOR_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u16(object + 4, size);
        e.mem.set_u16(object + 6, count);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(DESTRUCTOR_DOUBLE, move |_, a| {
            l.borrow_mut().extend_from_slice(a);
            Ret::default()
        });
        (object, log)
    }

    const DESTRUCTOR_DOUBLE: u32 = 0x0900_0100;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TLS_SET_VALUE: u32 = 0x00fd_f04c;

    fn install_imports(e: &mut Engine) -> (Rc<RefCell<u32>>, CallLog) {
        let slot = Rc::new(RefCell::new(0u32));
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let (s, l) = (Rc::clone(&slot), Rc::clone(&log));
        e.register_double(TLS_GET_VALUE, move |_, a| {
            l.borrow_mut().push((TLS_GET_VALUE, a[0]));
            Ret {
                eax: *s.borrow(),
                ..Ret::default()
            }
        });
        let (s, l) = (Rc::clone(&slot), Rc::clone(&log));
        e.register_double(TLS_SET_VALUE, move |_, a| {
            l.borrow_mut().push((TLS_SET_VALUE, a[1]));
            *s.borrow_mut() = a[1];
            Ret::default()
        });
        for import in [ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION] {
            let l = Rc::clone(&log);
            e.register_double(import, move |_, a| {
                l.borrow_mut().push((import, a[0]));
                Ret::default()
            });
        }
        (slot, log)
    }

    type CallLog = Rc<RefCell<Vec<(u32, u32)>>>;

    #[test]
    fn add_reference_lock_unchecked() {
        Diff::new(entry!(
            0x00c9_03a0,
            hkreferencedobject_dispatch::add_reference_lock_unchecked(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let (counted, _) = object(e, 0x20, 5 + case.word(0) as u16);
            args![counted].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn lock_enter_takes_the_critical_section_once_and_recurses() {
        Diff::new(entry!(
            0x00c9_0490,
            hkreferencedobject_dispatch::lock_enter_takes_the_critical_section_once_and_recurses()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3 + case.word(0));

            let (_slot, _log) = install_imports(e);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkrelocationinfo_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkrelocationinfo_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MAP_CLEAR: u32 = 0x00d8_7760;

    const MAP_IS_VALID: u32 = 0x00d8_74b0;

    const MAP_ITERATOR: u32 = 0x00d8_7410;

    const MAP_KEY: u32 = 0x00d8_7430;

    const MAP_NEXT: u32 = 0x00d8_7480;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_FREE: u32 = 0x00cb_1190;

    const FREE_ARRAY: u32 = 0x0900_0020;

    const FREE_BLOCK: u32 = 0x0900_0010;

    type Log = Rc<RefCell<Vec<String>>>;

    fn install_map(e: &mut Engine, log: &Log) {
        let seen = Rc::clone(log);
        e.register_double(MAP_ITERATOR, move |_, a| {
            seen.borrow_mut().push(format!("iterator:{:x}", a[0]));
            Ret::default()
        });
        e.register(MAP_IS_VALID, |e, a| {
            e.mem.set_u8(a[1], u8::from(a[2] < 2));
            Ret::default()
        });
        e.register(MAP_KEY, |_, a| Ret {
            eax: 0x100 * (a[1] + 1),
            ..Ret::default()
        });
        e.register(MAP_NEXT, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        let seen = Rc::clone(log);
        e.register_double(STRING_FREE, move |_, a| {
            seen.borrow_mut().push(format!("string:{:x}", a[0]));
            Ret::default()
        });
        let seen = Rc::clone(log);
        e.register_double(MAP_CLEAR, move |_, a| {
            seen.borrow_mut().push(format!("clear:{:x}", a[0]));
            Ret::default()
        });
    }

    #[test]
    fn hk_storage_string_map_clear() {
        Diff::new(entry!(
            0x00e0_29d0,
            hkrelocationinfo_dispatch::hk_storage_string_map_clear(Ptr)
        ))
        .goes_by_address(&[
            0x00d8_7410,
            0x00d8_74b0,
            0x00d8_7430,
            0x00c8_5750,
            0x00cb_1190,
            0x00d8_7480,
            0x00d8_7760,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, FREE_BLOCK);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_BLOCK, move |_, a| {
                seen.borrow_mut()
                    .push(format!("block:{:x}:{:x}", a[1], a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut()
                    .push(format!("array:{:x}:{:x}", a[1], a[2]));
                Ret::default()
            });
            install_map(e, &log);
            let map = e.mem.alloc(0x20);
            e.mem.set_u32(map + 8, case.word(0));
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpwheelconstraintdata_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpwheelconstraintdata_group;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    fn put(e: &mut Engine, vector: [f32; 4]) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, vector);
        address
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const MEMSET: u32 = 0x00ec_61c0;

    fn log_memset(e: &mut Engine, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(MEMSET, move |_, a| {
            sink.borrow_mut().push((MEMSET, a.to_vec()));
            Ret::default()
        });
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const IS_ORTHONORMAL: u32 = 0x00cb_2e70;

    #[test]
    fn hkp_wheel_constraint_data_set_in_body_space() {
        Diff::new(entry!(
            0x00d4_e960,
            hkpwheelconstraintdata_group::hkp_wheel_constraint_data_set_in_body_space(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);

            let this = e.mem.alloc(0x180);
            let pivot_a = put(e, [1.0, 2.0, 3.0, 4.0]);
            let pivot_b = put(e, [5.0, 6.0, 7.0, 8.0]);
            let first = put(e, [0.0, 0.0, 2.0, 0.0]);
            let second = put(e, [3.0, 0.0, 0.0, 0.0]);
            let axle = put(e, [1.0, 2.0, -3.0 + case.word(0) as f32, 0.0]);
            let third = put(e, [0.0, 0.0, 5.0, 0.0]);
            args![this, pivot_a, pivot_b, first, second, axle, third].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_wheel_constraint_data_is_valid() {
        Diff::new(entry!(0x00d4_eec0, hkpwheelconstraintdata_group::hkp_wheel_constraint_data_is_valid(Ptr, u32) -> u32)).goes_by_address(&[0x00cb_2e70]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);

        e.register_double(IS_ORTHONORMAL, |e, a| {
            e.mem.set_u8(a[1], 0);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x140);
        e.mem.set_f32(this+0x20,case.word(0) as f32);let out = e.mem.alloc(4);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_atom_types() {
        Diff::new(
            entry!(0x00d4_f000, hkpwheelconstraintdata_group::stores_the_atom_types(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            let log = Rc::new(RefCell::new(Vec::new()));
            log_memset(e, &log);
            let this = e.mem.alloc(0x140);
            e.mem.set_u32(this, case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpworldsnapshotviewer_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldsnapshotviewer_group;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NATIVE_PROCESS_ID: u32 = 0x0126_8fc4;

    const PC_PROCESS_ID: u32 = 0x0126_8fc0;

    const SNAPSHOT_SAVE: u32 = 0x00cc_0d60;

    const STREAM_WRITER_CONSTRUCT: u32 = 0x00cc_06f0;

    const STREAM_WRITER_DESTRUCT: u32 = 0x00cc_0780;

    const TAG_CLEAR: u32 = 0x011b_7b88;

    const TAG_SET: u32 = 0x010d_6ae8;

    fn buffer_doubles(e: &mut Engine, log: &Log, buffer: u32, reserves: bool, sizes: Vec<u32>) {
        let sink = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            if reserves {
                e.mem.set_u32(a[1], buffer);
                e.mem.set_u32(a[1] + 8, a[2]);
            }
            Ret::default()
        });
        let array = Rc::new(Cell::new(0u32));
        let remember = Rc::clone(&array);
        let sink = Rc::clone(log);
        e.register_double(STREAM_WRITER_CONSTRUCT, move |_, a| {
            sink.borrow_mut()
                .push((STREAM_WRITER_CONSTRUCT, a.to_vec()));
            remember.set(a[1]);
            Ret::default()
        });
        let sink = Rc::clone(log);
        let mut sizes = sizes.into_iter();
        e.register_double(SNAPSHOT_SAVE, move |e, a| {
            sink.borrow_mut().push((SNAPSHOT_SAVE, a.to_vec()));
            assert_eq!(e.mem.u32(array.get() + 4), 0);
            e.mem.set_u32(array.get() + 4, sizes.next().unwrap());
            Ret::default()
        });
    }

    fn viewer(e: &mut Engine, log: &Log, archive: u32, flag: u8, count: u32) -> (u32, u32, u32) {
        e.set_global(NATIVE_PROCESS_ID, 0x40u32);
        e.set_global(PC_PROCESS_ID, 0x70u32);
        e.mem.set_u8(TAG_SET, 1);
        e.mem.set_u8(TAG_SET + 1, 2);
        e.mem.set_u8(TAG_SET + 2, 3);
        e.mem.set_u8(TAG_SET + 3, 4);
        e.mem.set_u8(TAG_CLEAR, 9);
        let this = e.mem.alloc(0x30);
        let context = e.mem.alloc(0x80);
        let bodies = e.mem.alloc(8);
        e.mem.set_u32(bodies, 0x111);
        e.mem.set_u32(bodies + 4, 0x222);
        e.mem.set_u32(context + 0x6c, bodies);
        e.mem.set_u32(context + 0x70, count);
        e.mem.set_u32(this + 0xc, archive);
        e.mem.set_u32(this + 0x1c, context);
        e.mem.set_u8(this + 0x20, flag);
        let next = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(next, table);
        e.mem.set_u32(table + 0x18, SLOT_BASE + 0x18);
        e.mem.set_u32(this + 0x14, next);
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let allocator_table = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, allocator_table);
        e.mem.set_u32(allocator_table + 0x10, SLOT_BASE + 0x10);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_callees(
            e,
            log,
            &[
                STREAM_WRITER_DESTRUCT,
                ARCHIVE_WRITE_32U,
                ARCHIVE_WRITE_BYTE,
                ARCHIVE_WRITE_32,
                ARCHIVE_WRITE_RAW,
                SLOT_BASE + 0x10,
                SLOT_BASE + 0x18,
            ],
        );
        (this, next, allocator)
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_BASE: u32 = 0x0900_0000;

    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    #[test]
    fn hkp_world_snapshot_viewer_step() {
        Diff::new(entry!(
            0x00d6_3040,
            hkpworldsnapshotviewer_group::hkp_world_snapshot_viewer_step(Ptr, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00cc_06f0,
            0x00d6_05d0,
            0x00d6_07b0,
            0x00cc_0780,
            0x00cc_0d60,
            0x00d6_0940,
            0x00d6_0960,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _next, _allocator) = viewer(e, &log, 0xa000, 1, 2);
            let buffer = e.mem.alloc(0x40);
            buffer_doubles(e, &log, buffer, true, vec![0, 5]);
            args![this, 0x1234u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkquaternion_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkquaternion_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DOUBLE_HALF: u32 = 0x0101_1588;

    const DOUBLE_ONE: u32 = 0x0101_2070;

    const FLOAT_HALF: u32 = 0x0101_6248;

    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;

    const FLOAT_PI: u32 = 0x0102_b3c8;

    const FLOAT_THREE: u32 = 0x0101_7718;

    const FLOAT_ZERO: u32 = 0x0101_1d78;

    const MATH_ACOS: u32 = 0x00c7_4a70;

    const REMOVE_LOWER_LIMIT: u32 = 0x010c_8760;

    const REMOVE_UPPER_LIMIT: u32 = 0x0101_6978;

    const SLERP_THRESHOLD: u32 = 0x010c_8758;

    const VECTOR_IDENTITY: u32 = 0x010c_71b0;

    const VECTOR_MINUS_HALF: u32 = 0x010c_71e0;

    const VECTOR_SIGN_BITS: u32 = 0x010c_4c00;

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }

    fn rotation(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let matrix = e.mem.alloc(0x30);
        for (column, values) in columns.iter().enumerate() {
            for (row, value) in values.iter().enumerate() {
                e.mem
                    .set_f32(matrix + 16 * column as u32 + 4 * row as u32, *value);
            }
        }
        matrix
    }

    fn vec_at(e: &mut Engine, lanes: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, lanes);
        address
    }

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(e.mem.u32(address + 4 * lane as u32)))
    }

    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    fn axis_angle_log(e: &mut Engine) -> AxisAngleLog {
        let log = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(SET_AXIS_ANGLE, move |e, a| {
            seen.borrow_mut()
                .push((a[0], load_vec(e, a[1]), f32::from_bits(a[2])));
            Ret::default()
        });
        log
    }

    type AxisAngleLog = Rc<RefCell<Vec<(u32, Vec4, f32)>>>;

    #[test]
    fn quaternion_from_rotation() {
        Diff::new(entry!(
            0x00cb_2550,
            hkquaternion_link::quaternion_from_rotation(Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00ed_2808,
            0x00ed_2795,
            0x00ed_5ae4,
            0x00ed_5abb,
            0x00ec_6040,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0020_0000);
            e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
            e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
            e.mem.set_u64(SLERP_THRESHOLD, 0.999f64.to_bits());
            e.mem.set_u64(REMOVE_LOWER_LIMIT, (-0.001f64).to_bits());
            e.mem.set_u64(REMOVE_UPPER_LIMIT, 0.001f64.to_bits());
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_THREE, 3.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
            e.mem.set_f32(FLOAT_PI, std::f32::consts::PI);
            store_vec(e, VECTOR_MINUS_HALF, [-0.5; 4]);
            store_vec(e, VECTOR_IDENTITY, [0.0, 0.0, 0.0, 1.0]);
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(VECTOR_SIGN_BITS + 4 * lane as u32, bits);
            }
            e.register(MATH_ACOS, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])).acos(),
                ..Ret::default()
            });

            let out = vec_at(e, [9.0; 4]);
            let identity = rotation(
                e,
                [
                    [1.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                    [0.0, 0.0, 1.0 - case.word(0) as f32],
                ],
            );
            args![identity, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_quaternion_remove_axis_component() {
        Diff::new(entry!(
            0x00cb_2a50,
            hkquaternion_link::hk_quaternion_remove_axis_component(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0020_0000);
            e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
            e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
            e.mem.set_u64(SLERP_THRESHOLD, 0.999f64.to_bits());
            e.mem.set_u64(REMOVE_LOWER_LIMIT, (-0.001f64).to_bits());
            e.mem.set_u64(REMOVE_UPPER_LIMIT, 0.001f64.to_bits());
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_THREE, 3.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
            e.mem.set_f32(FLOAT_PI, std::f32::consts::PI);
            store_vec(e, VECTOR_MINUS_HALF, [-0.5; 4]);
            store_vec(e, VECTOR_IDENTITY, [0.0, 0.0, 0.0, 1.0]);
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(VECTOR_SIGN_BITS + 4 * lane as u32, bits);
            }
            e.register(MATH_ACOS, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])).acos(),
                ..Ret::default()
            });

            let h = std::f32::consts::FRAC_1_SQRT_2;
            let this = vec_at(e, [0.0, 0.0, h, if case.word(0) == 0 { h } else { -h }]);
            let axis = vec_at(e, [0.0, 0.0, 1.0, 0.0]);
            let _log = axis_angle_log(e);
            args![this, axis].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpwheelconstraintdata_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpwheelconstraintdata_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ROTATE_INVERSE: u32 = 0x004b_4ab0;

    fn put(e: &mut Engine, vector: [f32; 4]) -> u32 {
        let address = e.mem.alloc(0x10);
        crate::store_vec(e, address, vector);
        address
    }

    fn rotate_double(e: &mut Engine, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(ROTATE_INVERSE, move |e, a| {
            let mut logged = a.to_vec();
            logged.extend(crate::load_bits(e, a[2]));
            sink.borrow_mut().push((ROTATE_INVERSE, logged));
            copy_vec(e, a[2], a[0]);
            Ret::default()
        });
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn copy_vec(e: &mut Engine, from: u32, to: u32) {
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, word);
        }
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn sets_up_the_world_space_data() {
        Diff::new(entry!(
            0x00d4_e5c0,
            hkpwheelconstraintdata_numeric::sets_up_the_world_space_data(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            let log = Rc::new(RefCell::new(Vec::new()));
            rotate_double(e, &log);
            let this = e.mem.alloc(0x180);
            let transform_a = e.mem.alloc(0x40);
            let transform_b = e.mem.alloc(0x40);
            crate::store_vec(e, transform_a + 0x30, [1.0, 2.0, 3.0, 0.0]);
            crate::store_vec(e, transform_b + 0x30, [2.0, 4.0, 6.0, 0.0]);
            let pivot = put(e, [10.0, 20.0, 30.0, 0.0]);
            let first = put(e, [0.0, 0.0, 2.0, 0.0]);
            let axle = put(e, [1.0, 2.0, -3.0 + case.word(0) as f32, 0.0]);
            let second = put(e, [3.0, 0.0, 0.0, 0.0]);
            args![this, transform_a, transform_b, pivot, first, axle, second].to_vec()
        })
        .goes_by_address(&[0x004b_4ab0])
        .run()
        .assert_same();
    }
}
mod hkpworldmemoryutil_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldmemoryutil_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MEM_USAGE_FOR_INTEGRATION: u32 = 0x00c9_2b50;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SPLIT_SIMULATION_ISLAND: u32 = 0x00cb_6e70;

    const WORLD_LOCK_ENTER: u32 = 0x00c9_1180;

    const WORLD_LOCK_LEAVE: u32 = 0x00c9_1190;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    fn memory(e: &mut Engine, log: &Log, answers: Vec<bool>, allocator_ok: bool) -> u32 {
        let router = e.mem.alloc(0x20);
        let checker = e.mem.alloc(0x10);
        let checker_table = e.mem.alloc(0x40);
        e.mem.set_u32(checker, checker_table);
        e.mem.set_u32(checker_table + 0x20, SLOT_BASE + 0x20);
        e.mem.set_u32(router + 0x18, checker);
        let allocator = e.mem.alloc(0x10);
        let allocator_table = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, allocator_table);
        e.mem.set_u32(allocator_table + 0x24, SLOT_BASE + 0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let mut answers: std::collections::VecDeque<bool> = answers.into();
        let sink = Rc::clone(log);
        e.register_double(SLOT_BASE + 0x20, move |_, a| {
            sink.borrow_mut().push((SLOT_BASE + 0x20, a.to_vec()));
            let answer = if answers.len() > 1 {
                answers.pop_front().unwrap()
            } else {
                answers[0]
            };
            Ret {
                eax: answer as u32,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(log);
        e.register_double(SLOT_BASE + 0x24, move |_, a| {
            sink.borrow_mut().push((SLOT_BASE + 0x24, a.to_vec()));
            Ret {
                eax: allocator_ok as u32,
                ..Ret::default()
            }
        });
        router
    }

    fn usages(e: &mut Engine, log: &Log, usages: Vec<[u32; 3]>) {
        let mut usages: std::collections::VecDeque<[u32; 3]> = usages.into();
        let sink = Rc::clone(log);
        e.register_double(GET_MEM_USAGE_FOR_INTEGRATION, move |e, a| {
            sink.borrow_mut()
                .push((GET_MEM_USAGE_FOR_INTEGRATION, a.to_vec()));
            let usage = if usages.len() > 1 {
                usages.pop_front().unwrap()
            } else {
                usages[0]
            };
            for (i, word) in usage.iter().enumerate() {
                e.mem.set_u32(a[1] + 4 * i as u32, *word);
            }
            Ret::default()
        });
    }

    const SLOT_BASE: u32 = 0x0900_0000;

    const GET_MEMORY_WATCH_DOG: u32 = 0x00c9_3570;

    #[test]
    fn hkp_world_memory_util_check_memory_for_integration() {
        Diff::new(entry!(
            0x00d0_1bc0,
            hkpworldmemoryutil_object::hkp_world_memory_util_check_memory_for_integration(Ptr)
        ))
        .goes_by_address(&[0x00c9_1180, 0x00c9_2b50, 0x00c8_5750, 0x00c9_1190])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let mode: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let world = e.mem.alloc(0x100);
            let simulation = e.mem.alloc(0x40);
            e.mem.set_u32(world + 8, simulation);
            e.mem.set_u32(world + 0xb4, 0x55);
            e.mem.set_u32(simulation + 0x28, mode);
            log_callees(
                e,
                &log,
                &[WORLD_LOCK_ENTER, WORLD_LOCK_LEAVE, SPLIT_SIMULATION_ISLAND],
            );

            memory(e, &log, vec![true], true);
            usages(e, &log, vec![[0x300, 0, 0x7000 + case.word(0)]]);
            args![world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_memory_util_try_to_recover_from_memory_errors() {
        Diff::new(entry!(
            0x00d0_1df0,
            hkpworldmemoryutil_object::hkp_world_memory_util_try_to_recover_from_memory_errors(Ptr)
        ))
        .goes_by_address(&[0x00c9_3570])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let mode: u32 = case.word(0);

            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let world = e.mem.alloc(0x100);
            let simulation = e.mem.alloc(0x40);
            e.mem.set_u32(world + 8, simulation);
            e.mem.set_u32(world + 0xb4, 0x55);
            e.mem.set_u32(simulation + 0x28, mode);
            log_callees(
                e,
                &log,
                &[WORLD_LOCK_ENTER, WORLD_LOCK_LEAVE, SPLIT_SIMULATION_ISLAND],
            );

            e.register(GET_MEMORY_WATCH_DOG, |_, _| Ret::default());
            args![world].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkquaternion_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkquaternion_query;
    const DOUBLE_HALF: u32 = 0x0101_1588;

    const DOUBLE_ONE: u32 = 0x0101_2070;

    const FLOAT_HALF: u32 = 0x0101_6248;

    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;

    const FLOAT_PI: u32 = 0x0102_b3c8;

    const FLOAT_THREE: u32 = 0x0101_7718;

    const FLOAT_ZERO: u32 = 0x0101_1d78;

    const GET_ANGLE: u32 = 0x00c7_4c20;

    const MATH_ACOS: u32 = 0x00c7_4a70;

    const REMOVE_LOWER_LIMIT: u32 = 0x010c_8760;

    const REMOVE_UPPER_LIMIT: u32 = 0x0101_6978;

    const SET_MUL: u32 = 0x00c6_6320;

    const SLERP_THRESHOLD: u32 = 0x010c_8758;

    const VECTOR_IDENTITY: u32 = 0x010c_71b0;

    const VECTOR_MINUS_HALF: u32 = 0x010c_71e0;

    const VECTOR_SIGN_BITS: u32 = 0x010c_4c00;

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(e.mem.u32(address + 4 * lane as u32)))
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }

    fn vec_at(e: &mut Engine, lanes: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, lanes);
        address
    }

    #[test]
    fn hk_quaternion_decompose_rest_axis() {
        Diff::new(entry!(
            0x00cb_2ca0,
            hkquaternion_query::hk_quaternion_decompose_rest_axis(Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00cb_2a50,
            0x00c6_6320,
            0x00c7_4c20,
            0x00ed_2808,
            0x00ed_5ae4,
            0x00ed_5abb,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (quaternion, _expected) = [
                ([0.0, 0.0, 0.6, 0.8], 1.0f32),
                ([0.0, 0.0, -0.6, 0.8], -1.0f32),
            ][0];

            e.map(0x0100_0000, 0x0020_0000);
            e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
            e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
            e.mem.set_u64(SLERP_THRESHOLD, 0.999f64.to_bits());
            e.mem.set_u64(REMOVE_LOWER_LIMIT, (-0.001f64).to_bits());
            e.mem.set_u64(REMOVE_UPPER_LIMIT, 0.001f64.to_bits());
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_THREE, 3.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
            e.mem.set_f32(FLOAT_PI, std::f32::consts::PI);
            store_vec(e, VECTOR_MINUS_HALF, [-0.5; 4]);
            store_vec(e, VECTOR_IDENTITY, [0.0, 0.0, 0.0, 1.0]);
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(VECTOR_SIGN_BITS + 4 * lane as u32, bits);
            }
            e.register(MATH_ACOS, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])).acos(),
                ..Ret::default()
            });

            e.register(SET_MUL, |e, a| {
                let q = load_vec(e, a[2]);
                store_vec(e, a[0], q);
                Ret::default()
            });
            e.register(GET_ANGLE, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            let this = vec_at(e, quaternion);
            let axis = vec_at(e, [0.0, 0.0, 1.0 - case.word(0) as f32, 0.0]);
            let rest = vec_at(e, [9.0; 4]);
            let angle = e.mem.alloc(4);
            args![this, axis, rest, angle].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpworldagentutil_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldagentutil_scene;
    struct Setup00cc0f40 {
        a: u32,
        b: u32,
        input: u32,
    }

    #[test]
    fn hkp_world_agent_util_add_agent() {
        Diff::new(entry!(0x00cc_0f40, hkpworldagentutil_scene::hkp_world_agent_util_add_agent(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00cb_5570, 0x00cf_df60, 0x00cf_e8a0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let offset=0x200+4*case.word(0);let owner_a = e.mem.alloc(offset);
        let owner_b = e.mem.alloc(0x200);
        let a = owner_a + 0x60;
        let b = owner_b + 0x50;
        e.mem.set_i8(a + 0x10, -0x60);
        e.mem.set_i8(b + 0x10, -0x50);
        let group_a = e.mem.alloc(0x100);
        let group_b = e.mem.alloc(0x100);
        e.mem.set_u16(group_a + 0x20, 3);
        e.mem.set_u16(group_b + 0x20, 4);
        for (owner, group, world) in [(owner_a, group_a, 0x1111), (owner_b, group_b, 0x2222)] {
            e.mem.set_u32(owner + 8, world);
            e.mem.set_u32(owner + 0xcc, group);
        }
        e.mem.set_i8(owner_a + 0x8c, 2);
        e.mem.set_i8(owner_b + 0x8c, 3);
        for collidable in [a, b] {
            let shape = e.mem.alloc(0x20);
            e.mem.set_u32(shape + 0xc, 7);
            e.mem.set_u32(collidable, shape);
        }

        e.put_vtable(0x0900_0000, &[0, 0, 0, 0x0900_0100]);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, 0x0900_0000);
        let table = e.mem.alloc(0x100);
        e.mem.set_u32(table + 19 * 4 + 0xc, object);
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(input, table);
        e.register(0x0900_0100, |_, _| Ret {
            eax: 0x66,
            ..Ret::default()
        });
        e.register(0x00cb_5570, |_, _| Ret::default());
        e.register(0x00cf_df60, |_, _| Ret::default());
        e.register(0x00cf_e8a0, |_, _| Ret {
            eax: 0xe47,
            ..Ret::default()
        });

        let s = Setup00cc0f40{a,
            b,
            input,
        };
        let (a, b, input) = (s.a, s.b, s.input);
args![a, b, input].to_vec()
}).run().assert_same();
    }
}
mod hkpworldagentutil_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldagentutil_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const INVALIDATE_TIM_IN_AGENT: u32 = 0x00cf_dbe0;

    const WARP_TIME_IN_AGENT: u32 = 0x00cf_dc90;

    fn block(e: &mut Engine, chunks: &[u32]) -> u32 {
        let b = e.mem.alloc(0x80);
        let array = e.mem.alloc(4 * chunks.len().max(1) as u32);
        for (i, c) in chunks.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *c);
        }
        e.mem.set_u32(b + 0x5c, array);
        e.mem.set_i32(b + 0x60, chunks.len() as i32);
        b
    }

    #[test]
    fn hkp_world_agent_util_invalidate_tim() {
        Diff::new(entry!(
            0x00cc_0ea0,
            hkpworldagentutil_sdk::hkp_world_agent_util_invalidate_tim(Ptr, u32)
        ))
        .goes_by_address(&[0x00cf_dbe0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let container = e.mem.alloc(0x80);
            let elements = e.mem.alloc(0x20);
            for (i, agent) in [0x11u32, 0x22, 0x33].iter().enumerate() {
                e.mem.set_u32(elements + 8 * i as u32, *agent);
                e.mem.set_u32(elements + 8 * i as u32 + 4, 0xdead);
            }
            e.mem.set_u32(container + 0x60, elements);
            e.mem.set_u32(container + 0x64, 3);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(INVALIDATE_TIM_IN_AGENT, move |e, a| {
                sink.borrow_mut().push(a.to_vec());
                if a[0] == 0x22 {
                    e.mem.set_u32(container + 0x64, 2);
                }
                Ret::default()
            });
            args![container, 0x99u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_agent_util_warp_time() {
        Diff::new(entry!(
            0x00cc_0ed0,
            hkpworldagentutil_sdk::hkp_world_agent_util_warp_time(Ptr, f32, f32, u32)
        ))
        .goes_by_address(&[0x00cf_dc90])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let first_chunk = e.mem.alloc(0x200);
            let last_chunk = e.mem.alloc(0x200);

            for i in 0..4 {
                e.mem.set_u8(first_chunk + 0x80 * i + 3, 0x80);
            }
            e.mem.set_u8(last_chunk + 3, 0x10);
            e.mem.set_u8(last_chunk + 0x10 + 3, 0x20);
            let island = block(e, &[first_chunk, last_chunk]);
            e.mem.set_u32(island + 0x58, 0x30);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(WARP_TIME_IN_AGENT, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![
                island,
                f32::from_bits(0x7f80_0001),
                2.5f32 + case.word(0) as f32,
                0x77u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpworldconstraintutil_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldconstraintutil_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SIZE_TABLE: u32 = 0x010c_b7a8;

    const MEM_MOVE: u32 = 0x00cb_1270;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn atom(e: &mut Engine, kind: u16, size: u16) -> u32 {
        let atom = e.mem.alloc(0x20);
        e.mem.set_u16(atom, kind);
        e.mem.set_u16(atom + 0x10, size);
        atom
    }

    fn chain(e: &mut Engine, instance: u32, atoms: &[u32]) {
        let end = atom(e, 0x10, 0);
        for (i, &a) in atoms.iter().enumerate() {
            let next = atoms.get(i + 1).copied().unwrap_or(end);
            e.mem.set_u32(a + 0x14, next);
            let next_size = e.mem.u16(next + 0x10);
            e.mem.set_u16(a + 0x12, next_size);
        }
        e.mem.set_u32(instance + 0x10, atoms[0]);
    }

    fn instance_with_bodies(e: &mut Engine, a: u8, b: u8) -> u32 {
        let instance = e.mem.alloc(0x40);
        let body_a = e.mem.alloc(0x100);
        let body_b = e.mem.alloc(0x100);
        e.mem.set_u8(body_a + 0xd2, a);
        e.mem.set_u8(body_b + 0xd2, b);
        e.mem.set_u32(instance + 0x14, body_a);
        e.mem.set_u32(instance + 0x18, body_b);
        instance
    }

    fn world(e: &mut Engine, log: &Log) -> u32 {
        let owner = object_with(e, &[(0x18, OWNER_HOOK)]);
        fn log_answer(e: &mut Engine, log: &Log, address: u32, answer: u32) {
            let log = Rc::clone(log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: answer,
                    ..Ret::default()
                }
            });
        }
        log_answer(e, log, OWNER_HOOK, 0);
        let allocator = object_with(e, &[(8, FREE_HOOK)]);
        log_answer(e, log, FREE_HOOK, 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_answer(e, log, MEMORY_ROUTER, router);
        for index in 0..8u32 {
            e.mem.set_u16(SIZE_TABLE + 2 * index, 0x10 * index as u16);
        }
        owner
    }

    const FREE_HOOK: u32 = 0x0900_0002;

    const OWNER_HOOK: u32 = 0x0900_0001;

    fn log_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    fn object_with(e: &mut Engine, hooks: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(slot, target) in hooks {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }

    fn body(e: &mut Engine) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(0x30 * 4);
        e.mem.set_u32(body + 0xac, records);
        e.mem.set_u16(body + 0xb2, 4);
        let block = e.mem.alloc(0x100);
        e.mem.set_u32(body + 0xc0, block);
        e.mem.set_u32(body + 0xc8, 0x100);
        let slaves = e.mem.alloc(0x40);
        e.mem.set_u32(body + 0xb4, slaves);
        e.mem.set_u32(body + 0xbc, 0x8000_0004);
        body
    }

    fn mem_move_double(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(MEM_MOVE, move |e, a| {
            log.borrow_mut().push((MEM_MOVE, a.to_vec()));
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
    }

    #[test]
    fn hkp_world_constraint_util_update_father_of_moved_atom() {
        Diff::new(entry!(
            0x00d2_75a0,
            hkpworldconstraintutil_sdk::hkp_world_constraint_util_update_father_of_moved_atom(
                Ptr, u32, u32, u16
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let instance = e.mem.alloc(0x40);
            let record = e.mem.alloc(0x40);

            e.mem.set_u32(instance + 0x30, record);
            args![
                instance,
                0x1000u32,
                0x2000u32,
                0xffff_0007u32 + case.word(0)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn record_search_xors_the_body_words_with_the_body() {
        Diff::new(entry!(0x00d2_7610, hkpworldconstraintutil_sdk::record_search_xors_the_body_words_with_the_body(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (_a, _c) = (0x1000u32, 0x3000u32);
        let body_a = e.mem.alloc(0x100);
        let body_b = e.mem.alloc(0x100);
args![body_a, if case.word(0)==0 {body_b} else {body_a}].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_world_constraint_util_remove_and_delete_modifier() {
        Diff::new(entry!(
            0x00d2_7690,
            hkpworldconstraintutil_sdk::hkp_world_constraint_util_remove_and_delete_modifier(
                Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let owner = world(e, &log);
            let instance = instance_with_bodies(e, 0, 0);
            let first = atom(e, 0x1a, 0x30);
            let second = atom(e, 0x1b, 0x40);
            let third = atom(e, 0x1c, 0x50);
            chain(e, instance, &[first, second, third]);
            args![instance, owner, 0x1du32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_constraint_util_find_modifier() {
        Diff::new(entry!(0x00d2_77c0, hkpworldconstraintutil_sdk::hkp_world_constraint_util_find_modifier(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let instance = e.mem.alloc(0x40);
args![instance, 0x1au32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_world_constraint_util_remove_constraint() {
        Diff::new(entry!(
            0x00d2_7820,
            hkpworldconstraintutil_sdk::hkp_world_constraint_util_remove_constraint(Ptr)
        ))
        .goes_by_address(&[0x00cb_1270])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            log_double(e, &log, REMOVE_REFERENCE);
            mem_move_double(e, &log);
            let master = body(e);
            let other = body(e);
            let owner = e.mem.alloc(0x40);
            e.mem.set_u8(owner + 0x25, 0xfe);
            e.mem.set_u32(owner + 0x1c, 3);
            for (offset, value) in [(0xc, 100u32), (0x10, 200), (0x14, 300)] {
                e.mem.set_u32(owner + offset, value);
            }

            let block = e.mem.u32(master + 0xc0);
            let records = e.mem.u32(master + 0xac);
            e.mem.set_u16(master + 0xb0, 3);
            e.mem.set_u32(master + 0xc4, 0x40);
            let mut instances = Vec::new();
            for i in 0..3u32 {
                let instance = e.mem.alloc(0x40);
                let record = records + 0x30 * i;
                e.mem.set_u32(record, instance);
                e.mem.set_u32(instance + 0x30, record);
                e.mem.set_u32(instance + 8, owner);

                e.mem.set_u8(record + 0x1a, 0);
                e.mem.set_u32(record + 4, master);
                e.mem.set_u32(record + 8, other);
                instances.push(instance);
            }
            for (i, (offset, size)) in [(0u32, 0x10u32), (0x10, 0x20), (0x30, 0x10)]
                .into_iter()
                .enumerate()
            {
                let record = records + 0x30 * i as u32;
                e.mem.set_u32(record + 0x1c, block + offset);
                e.mem.set_u16(record + 0x20, size as u16);
                e.mem.set_u16(record + 0x22, i as u16);
            }

            let slaves = e.mem.u32(other + 0xb4);
            for (i, instance) in instances.iter().enumerate() {
                e.mem.set_u32(slaves + 4 * i as u32, *instance);
            }
            e.mem.set_u32(other + 0xb8, 3);

            let doomed = instances[1];
            let doomed_record = records + 0x30;
            e.mem.set_u16(doomed_record + 0x14, 1);
            e.mem.set_u16(doomed_record + 0x16, 2);
            e.mem.set_u16(doomed_record + 0x18, 3 + case.word(0) as u16);
            args![doomed].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpworldlinearcaster_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldlinearcaster_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DISPATCH: u32 = 0x0a00_1000;

    fn caster(e: &mut Engine, accepts: bool) -> (u32, u32, u32, u32) {
        let this = e.mem.alloc(0x40);
        let handle = e.mem.alloc(0x40);
        let collidable = handle + 0x10;
        e.mem.set_i8(handle + 5, 0x10);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, 3);
        e.mem.set_u32(collidable, shape);
        let filter = e.mem.alloc(0x10);
        let filter_table = e.mem.alloc(0x10);
        e.mem.set_u32(filter, filter_table);
        e.mem.set_u32(filter_table + 4, FILTER_SLOT);
        let answer = e.mem.alloc(4);
        e.mem.set_u8(answer, accepts as u8);
        e.register_double(FILTER_SLOT, move |e, a| {
            assert_eq!(e.mem.u32(a[1]), a[3] - 0x10);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        let output = e.mem.alloc(0x10);
        e.mem.set_f32(output + 4, 1.5);
        let table = e.mem.alloc(0xa00);
        e.mem.set_u8(table + 15 * 32 + 3, 2);
        e.mem.set_u32(table + 2 * 0x14 + 0x9ac, DISPATCH);
        e.mem.set_u32(this + 8, filter);
        e.mem.set_u32(this + 0xc, output);
        e.mem.set_u32(this + 0x10, 0x4242);
        e.mem.set_u32(this + 0x14, 0x7777);
        e.mem.set_u32(this + 0x18, 2);
        e.mem.set_u32(this + 0x20, table);
        (this, handle, collidable, output)
    }

    const FILTER_SLOT: u32 = 0x0a00_0004;

    #[test]
    fn hkp_world_linear_caster_add_broad_phase_handle() {
        Diff::new(entry!(0x00cf_ae50, hkpworldlinearcaster_sdk::hkp_world_linear_caster_add_broad_phase_handle(Ptr, u32, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (this, handle, _collidable, _output) = caster(e, true);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(DISPATCH, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
args![this, handle, case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpworldmemoryviewer_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldmemoryviewer_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const STREAM_BEGIN: u32 = 0x00dd_f050;

    const STREAM_END: u32 = 0x00dd_f040;

    const STREAM_SET_FLAG: u32 = 0x00dd_f030;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn log_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    fn viewer(e: &mut Engine, log: &Log, entries: &[u32]) -> u32 {
        let (write_hook, sink_hook) = (0x0900_0002, 0x0900_0003);
        log_double(e, log, write_hook);
        log_double(e, log, sink_hook);
        for hook in [STREAM_BEGIN, STREAM_SET_FLAG, STREAM_END] {
            log_double(e, log, hook);
        }
        let this = e.mem.alloc(0x80);
        let table = e.mem.alloc(0x80);
        e.mem.set_u32(table + 0xc, write_hook);
        e.mem.set_u32(this + 0x20, table);
        let sink = object_with(e, &[(0x40, sink_hook)]);
        e.mem.set_u32(this + 0x10, sink);
        let world = world_with(e, entries);
        e.mem.set_u32(this + 0x1c, world);
        this
    }

    fn object_with(e: &mut Engine, hooks: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(slot, target) in hooks {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }

    fn world_with(e: &mut Engine, entries: &[u32]) -> u32 {
        let world = e.mem.alloc(0x80);
        let array = e.mem.alloc(0x40);
        for (i, &entry) in entries.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, entry);
        }
        e.mem.set_u32(world + 0x6c, array);
        e.mem.set_u32(world + 0x70, entries.len() as u32);
        world
    }

    #[test]
    fn each_world_entry_goes_to_the_embedded_object() {
        Diff::new(entry!(
            0x00d6_3300,
            hkpworldmemoryviewer_sdk::each_world_entry_goes_to_the_embedded_object(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let hook = 0x0900_0001 + 4 * case.word(0);
            let sink = Rc::clone(&log);
            e.register_double(hook, move |e, a| {
                sink.borrow_mut().push((hook, a.to_vec()));
                let world = e.mem.u32(a[0] - 0x18 + 0x1c);
                if a[1] == 0x11 {
                    e.mem.set_u32(world + 0x70, 2);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x80);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dump_writes_each_world_entry_and_hands_the_stream_data_on() {
        Diff::new(entry!(
            0x00d6_3370,
            hkpworldmemoryviewer_sdk::dump_writes_each_world_entry_and_hands_the_stream_data_on(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00dd_f030, 0x00dd_f040, 0x00dd_f050])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let this = viewer(e, &log, &[0x11, 0x22]);
            e.mem.set_u32(this + 0x34, 0x7000);
            e.mem.set_u32(this + 0x38, 12);
            args![this, 0xdeadu32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpworldobject_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldobject_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn object_with_properties(e: &mut Engine, entries: &[(u32, u32, u32)], room: u32) -> u32 {
        let object = e.mem.alloc(0x100);
        let data = e.mem.alloc(16 * room.max(1));
        for (i, &(key, a, b)) in entries.iter().enumerate() {
            let at = data + 16 * i as u32;
            e.mem.set_u32(at, key);
            e.mem.set_u32(at + 8, a);
            e.mem.set_u32(at + 0xc, b);
        }
        e.mem.set_u32(object + 0x78, data);
        e.mem.set_u32(object + 0x7c, entries.len() as u32);
        e.mem.set_u32(object + 0x80, room);
        object
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn log_double(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn hkp_world_object_remove_property() {
        Diff::new(entry!(
            0x00cd_2a50,
            hkpworldobject_sdk::hkp_world_object_remove_property(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let object =
                object_with_properties(e, &[(1, 10, 11), (2, 20, 21), (3, 30, 31), (4, 40, 41)], 4);
            let out = e.mem.alloc(8);
            args![object, out, 2u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_object_add_property() {
        Diff::new(entry!(
            0x00cd_2be0,
            hkpworldobject_sdk::hkp_world_object_add_property(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let allocator = e.mem.alloc(0x40);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);

            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let old = e.mem.u32(a[1]);
                let bigger = e.mem.alloc(16 * 4);
                let bytes = e.mem.bytes(old, 16 * 2);
                e.mem.write(bigger, &bytes);
                e.mem.set_u32(a[1], bigger);
                e.mem.set_u32(a[1] + 8, 0x8000_0000 | 4);
                Ret::default()
            });
            let object = object_with_properties(e, &[(1, 10, 11)], 2);
            args![object, 1u32, 99u32 + case.word(0), 98u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpworldraycaster_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldraycaster_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn monitor_stream(e: &mut Engine) -> u32 {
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
        stream
    }

    fn object_with(e: &mut Engine, log: &Log, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for &(slot, target) in slots {
            e.mem.set_u32(table + slot, target);
            let log = Rc::clone(log);
            e.register_double(target, move |_, a| {
                log.borrow_mut().push((target, a.to_vec()));
                Ret::default()
            });
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }

    fn set_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
    }

    #[test]
    fn hkp_world_ray_caster_cast_ray_group() {
        Diff::new(entry!(
            0x00cb_f950,
            hkpworldraycaster_sdk::hkp_world_ray_caster_cast_ray_group(
                Ptr, Ptr, Ptr, i32, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_f860])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let _stream = monitor_stream(e);
            let (size_hook, box_hook, cast_hook) = (0x0900_0004, 0x0900_0005, 0x0900_0006);
            let world = object_with(
                e,
                &log,
                &[(0x60, size_hook), (0x68, box_hook), (0x5c, cast_hook)],
            );
            e.register_double(size_hook, |_, _| Ret {
                eax: 0x30,
                ..Ret::default()
            });
            let boxes = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&boxes);
            e.register_double(box_hook, move |e, a| {
                let lanes: Vec<f32> = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                sink.borrow_mut().push((lanes, a[2]));
                Ret::default()
            });
            let router = e.mem.alloc(0x20);
            let stack = e.mem.alloc(0x400);
            e.mem.set_u32(router, stack);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x80);
            let rays = e.mem.alloc(0x30 * 3);
            let ray_data = [
                ([1.0, 5.0, 2.0, 0.0], [3.0, 4.0, 9.0, 0.0]),
                ([0.0, 6.0, 3.0, 1.0], [2.0, 2.0, 2.0, 2.0]),
                ([-1.0, 7.0, 0.0, 0.0], [4.0, 3.0, 5.0, 0.0]),
            ];
            for (i, (from, to)) in ray_data.iter().enumerate() {
                set_vec(e, rays + 0x30 * i as u32, *from);
                set_vec(e, rays + 0x30 * i as u32 + 0x10, *to);
            }
            let router_top_during_cast = Rc::new(RefCell::new(Vec::new()));
            let tops = Rc::clone(&router_top_during_cast);
            let results_seen = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&results_seen);
            e.register_double(cast_hook, move |e, a| {
                tops.borrow_mut().push(e.mem.u32(router));

                seen.borrow_mut().push((
                    e.mem.u32(a[2] + 4),
                    e.mem.u32(a[2] + 0xc),
                    e.mem.u32(a[1] + 0x1c),
                ));
                Ret::default()
            });
            args![
                this,
                world,
                rays,
                3i32,
                0x9000u32 + case.word(0),
                0x7000u32,
                0x20u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_ray_caster_cast_rays_from_single_point() {
        Diff::new(entry!(
            0x00cb_faa0,
            hkpworldraycaster_sdk::hkp_world_ray_caster_cast_rays_from_single_point(
                Ptr, Ptr, Ptr, u32, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let _stream = monitor_stream(e);
            let hook = 0x0900_0003;
            let world = object_with(e, &log, &[(0x5c, hook)]);
            let this = e.mem.alloc(0x80);
            let input = e.mem.alloc(0x40);
            set_vec(e, input, [1.0, 2.0, 3.0, 4.0]);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(hook, move |e, a| {
                let words: Vec<u32> = (4..8).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                sink.borrow_mut().push(words);
                Ret::default()
            });
            args![
                this,
                world,
                input,
                7u32,
                0x9000u32,
                0x1111u32 + case.word(0),
                0x2222u32,
                0x30u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpworldviewerbase_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldviewerbase_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const CONTEXT_ADD_LISTENER: u32 = 0x00cd_2470;

    const CONTEXT_REMOVE_LISTENER: u32 = 0x00cd_2210;

    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const PHYSICS_TEXT: u32 = 0x010c_b2c0;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    fn log_callees(e: &mut Engine) -> Log {
        let log: Log = Rc::default();
        for address in [
            OPERATOR_DELETE,
            CONTEXT_REMOVE_LISTENER,
            CONTEXT_ADD_LISTENER,
            REMOVE_REFERENCE,
            ADD_REFERENCE,
        ] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn contexts_named(e: &mut Engine, names: &[u32]) -> (Ptr, Vec<u32>) {
        let list = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(list, data);
        e.mem.set_u32(list + 4, names.len() as u32);
        let mut objects = Vec::new();
        for (i, &name) in names.iter().enumerate() {
            let hook = 0x0900_0100 + i as u32;
            let table = e.mem.alloc(0x10);
            e.mem.set_u32(table + 4, hook);
            e.register_double(hook, move |_, _| Ret {
                eax: name,
                ..Ret::default()
            });
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object, table);
            e.mem.set_u32(data + 4 * i as u32, object);
            objects.push(object);
        }
        (Ptr::new(list), objects)
    }

    fn register_compare(e: &mut Engine) {
        e.register_double(STRING_COMPARE, |_, a| {
            assert_eq!(a[0], PHYSICS_TEXT);
            Ret {
                eax: u32::from(a[1] != 0x1111),
                ..Ret::default()
            }
        });
    }

    #[test]
    fn hkp_world_viewer_base_construct() {
        Diff::new(entry!(0x00dd_ccb0, hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(Ptr, Ptr) -> Ptr))
    .goes_by_address(&[0x00cb_0fa0, 0x00cd_2470]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = log_callees(e);
        register_compare(e);
        let (list, _objects) = contexts_named(e, &[0x2222+case.word(0), 0x1111, 0x1111]);
        let this = e.mem.alloc(0x40);
args![this, list].to_vec()
}).run().assert_same();
    }
}
mod hkradixsort_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkradixsort_sdk;
    use engine_typed::havok::HAVOK;
    fn array(e: &mut Engine, values: &[u32]) -> u32 {
        let address = e.mem.alloc(4 * values.len() as u32);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * i as u32, *value);
        }
        address
    }

    #[test]
    fn hk_radix_sort_sort16() {
        Diff::new(entry!(
            0x00d9_fcf0,
            hkradixsort_sdk::hk_radix_sort_sort16(Ptr, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let input = [
                0xa000_0102,
                0xb000_0001,
                0xc000_0102,
                0xd000_00ff,
                0xe000_0100,
                0xf000_0001 + case.word(0),
                0x1000_ffff,
                0x2000_0000,
            ];
            let data = array(e, &input);
            let scratch = array(e, &[0xdead_beef; 8]);
            args![data, 8i32, scratch].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkreferencedobject_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkreferencedobject_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LOCK_RECORD: u32 = 0x0126_81d4;

    const LOCK_TLS_INDEX: u32 = 0x0126_81d8;

    const LOCK: u32 = 0x0900_0000;

    fn object(e: &mut Engine, size: u16, count: u16) -> (u32, Rc<RefCell<Vec<u32>>>) {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, DESTRUCTOR_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u16(object + 4, size);
        e.mem.set_u16(object + 6, count);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(DESTRUCTOR_DOUBLE, move |_, a| {
            l.borrow_mut().extend_from_slice(a);
            Ret::default()
        });
        (object, log)
    }

    const DESTRUCTOR_DOUBLE: u32 = 0x0900_0100;

    #[test]
    fn remove_reference_lock_unchecked() {
        Diff::new(entry!(
            0x00c9_03b0,
            hkreferencedobject_sdk::remove_reference_lock_unchecked(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let (obj, _log) = object(e, 0x20, 2 + case.word(0) as u16);
            args![obj].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkrootlevelcontainer_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkrootlevelcontainer_sdk;
    const REF_VARIANT_GET_CLASS: u32 = 0x00d4_77a0;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    fn container(e: &mut Engine, elements: &[(u32, u32, u32)]) -> u32 {
        let data = e.mem.alloc(0xc * elements.len().max(1) as u32);
        for (i, (name, class_name, object)) in elements.iter().enumerate() {
            let at = data + 0xc * i as u32;
            e.mem.set_u32(at, *name);
            e.mem.set_u32(at + 4, *class_name);
            e.mem.set_u32(at + 8, *object);
        }
        let this = e.mem.alloc(0xc);
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, elements.len() as u32);
        this
    }

    fn text(e: &mut Engine, s: &[u8]) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(at, s);
        at
    }

    #[test]
    fn hk_root_level_container_find_object_by_type() {
        Diff::new(entry!(0x00d4_8080, hkrootlevelcontainer_sdk::hk_root_level_container_find_object_by_type(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00d4_77a0, 0x00cb_0fa0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.register(STRING_COMPARE, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });

        e.register(REF_VARIANT_GET_CLASS, |_, _| Ret::default());
        let (n1, n2) = (text(e, b"a"), text(e, b"b"));
        let (c1, c2) = (text(e, b"Alpha"), text(e, b"Beta"));

        let this = container(
            e,
            &[(n1, c1 | 1, 0x1111), (n2, 0, 0x2222), (n2, c2, 0x3333)],
        );
        let beta = text(e, b"Beta");
args![this, beta, case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn find_by_name_compares_the_element_names() {
        Diff::new(entry!(0x00d4_8150, hkrootlevelcontainer_sdk::find_by_name_compares_the_element_names(Ptr, u32, u32) -> u32))
    .goes_by_address(&[0x00cb_0fa0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.register(STRING_COMPARE, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });

        let (n1, n2) = (text(e, b"physics"), text(e, b"graphics"));
        let this = container(
            e,
            &[(n1, 0, 0xa), (0, 0, 0xb), (n2 | 1, 0, 0xc), (n2, 0, 0xd)],
        );
        let graphics = text(e, b"graphics");
args![this, graphics, case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpworldconstraintutil_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkpworldconstraintutil_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_CONSTRAINT_INFO: u32 = 0x00cb_74d0;

    const ATOM_ADD_MODIFIER_DATA: u32 = 0x00d2_2090;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SIZE_TABLE: u32 = 0x010c_b7a8;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn atom(e: &mut Engine, kind: u16, size: u16) -> u32 {
        let atom = e.mem.alloc(0x20);
        e.mem.set_u16(atom, kind);
        e.mem.set_u16(atom + 0x10, size);
        atom
    }

    fn chain(e: &mut Engine, instance: u32, atoms: &[u32]) {
        let end = atom(e, 0x10, 0);
        for (i, &a) in atoms.iter().enumerate() {
            let next = atoms.get(i + 1).copied().unwrap_or(end);
            e.mem.set_u32(a + 0x14, next);
            let next_size = e.mem.u16(next + 0x10);
            e.mem.set_u16(a + 0x12, next_size);
        }
        e.mem.set_u32(instance + 0x10, atoms[0]);
    }

    fn instance_with_bodies(e: &mut Engine, a: u8, b: u8) -> u32 {
        let instance = e.mem.alloc(0x40);
        let body_a = e.mem.alloc(0x100);
        let body_b = e.mem.alloc(0x100);
        e.mem.set_u8(body_a + 0xd2, a);
        e.mem.set_u8(body_b + 0xd2, b);
        e.mem.set_u32(instance + 0x14, body_a);
        e.mem.set_u32(instance + 0x18, body_b);
        instance
    }

    fn log_double(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn world(e: &mut Engine, log: &Log) -> u32 {
        let owner = object_with(e, &[(0x18, OWNER_HOOK)]);
        log_double(e, log, OWNER_HOOK, 0);
        let allocator = object_with(e, &[(8, FREE_HOOK)]);
        log_double(e, log, FREE_HOOK, 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, log, MEMORY_ROUTER, router);
        for index in 0..8u32 {
            e.mem.set_u16(SIZE_TABLE + 2 * index, 0x10 * index as u16);
        }
        owner
    }

    const FREE_HOOK: u32 = 0x0900_0002;

    const OWNER_HOOK: u32 = 0x0900_0001;

    fn object_with(e: &mut Engine, hooks: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(slot, target) in hooks {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn hkp_world_constraint_util_add_modifier() {
        Diff::new(entry!(
            0x00d2_7960,
            hkpworldconstraintutil_service::hkp_world_constraint_util_add_modifier(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d2_77f0, 0x00cb_74d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let owner = world(e, &log);
            e.mem.set_u32(owner + 0xc, 1000);
            let instance = instance_with_bodies(e, 0x06, 0x03);
            let record = e.mem.alloc(0x40);
            e.mem.set_u16(record + 0x14, 0x400);
            e.mem.set_u32(instance + 0x30, record);
            let first = atom(e, 0x19, 0x30);
            let last = atom(e, 0x1c, 0x40);
            chain(e, instance, &[first, last]);
            e.mem.set_u32(record + 0xc, first);
            e.mem.set_u16(record + 0x10, 0x30);
            e.register_double(ATOM_ADD_MODIFIER_DATA, |e, a| {
                e.mem.set_u8(a[2], 0x0f);
                Ret {
                    eax: 0x1234_5610,
                    ..Ret::default()
                }
            });
            log_double(e, &log, ADD_CONSTRAINT_INFO, 0);

            let new = atom(e, 0x1a, 0x20 + case.word(0) as u16);
            args![instance, owner, new].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkrotation_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkrotation_state;
    use engine_typed::havok::HAVOK;
    const ABSOLUTE_VALUE_MASK_01017D10: u32 = 0x0101_7d10;

    const SIGN_LANES_0_2_3_010C8770: u32 = 0x010c_8770;

    const SIGN_LANES_1_TO_3_010C8780: u32 = 0x010c_8780;

    const UNIT_FIRST_LANE_010C7180: u32 = 0x010c_7180;

    #[test]
    fn hk_rotation_is_orthonormal() {
        Diff::new(
            entry!(0x00cb_2e70, hkrotation_state::hk_rotation_is_orthonormal(Ptr, u32, f32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let identity = [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ];
            let columns: [[f32; 4]; 3] = identity;

            e.map(0x010c_7000, 0x2000);
            e.mem.set_f32(UNIT_FIRST_LANE_010C7180, 1.0);
            for lane in 1..4 {
                e.mem
                    .set_u32(SIGN_LANES_1_TO_3_010C8780 + 4 * lane, 0x8000_0000);
            }
            for lane in [0, 2, 3] {
                e.mem
                    .set_u32(SIGN_LANES_0_2_3_010C8770 + 4 * lane, 0x8000_0000);
            }

            e.map(0x0101_7000, 0x1000);
            for lane in 0..4 {
                e.mem
                    .set_u32(ABSOLUTE_VALUE_MASK_01017D10 + 4 * lane, 0x7fff_ffff);
            }
            let matrix = e.mem.alloc(0x30);
            for (column, lanes) in columns.iter().enumerate() {
                for (lane, value) in lanes.iter().enumerate() {
                    e.mem
                        .set_f32(matrix + 0x10 * column as u32 + 4 * lane as u32, *value);
                }
            }
            let result = e.mem.alloc(4);

            args![matrix, result, 0.01f32 + case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkquaternion_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkquaternion_vector;
    const DOUBLE_HALF: u32 = 0x0101_1588;

    const DOUBLE_ONE: u32 = 0x0101_2070;

    const FLOAT_HALF: u32 = 0x0101_6248;

    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;

    const FLOAT_PI: u32 = 0x0102_b3c8;

    const FLOAT_THREE: u32 = 0x0101_7718;

    const FLOAT_ZERO: u32 = 0x0101_1d78;

    const IS_OK_LENGTH_TOLERANCE: u32 = 0x0101_7d00;

    const MATH_ACOS: u32 = 0x00c7_4a70;

    const REMOVE_LOWER_LIMIT: u32 = 0x010c_8760;

    const REMOVE_UPPER_LIMIT: u32 = 0x0101_6978;

    const SLERP_THRESHOLD: u32 = 0x010c_8758;

    const VECTOR_IDENTITY: u32 = 0x010c_71b0;

    const VECTOR_IS_OK4: u32 = 0x00c7_f500;

    const VECTOR_MINUS_HALF: u32 = 0x010c_71e0;

    const VECTOR_SIGN_BITS: u32 = 0x010c_4c00;

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }

    fn vec_at(e: &mut Engine, lanes: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, lanes);
        address
    }

    #[test]
    fn accepts_unit_quaternions_only() {
        Diff::new(entry!(0x00cb_24c0, hkquaternion_vector::accepts_unit_quaternions_only(Ptr, Ptr) -> Ptr))
            .goes_by_address(&[0x00c7_f500])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0020_0000);
                e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
                e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
                e.mem.set_u64(SLERP_THRESHOLD, 0.999f64.to_bits());
                e.mem.set_u64(REMOVE_LOWER_LIMIT, (-0.001f64).to_bits());
                e.mem.set_u64(REMOVE_UPPER_LIMIT, 0.001f64.to_bits());
                e.mem.set_f32(FLOAT_ZERO, 0.0);
                e.mem.set_f32(FLOAT_THREE, 3.0);
                e.mem.set_f32(FLOAT_HALF, 0.5);
                e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
                e.mem.set_f32(FLOAT_PI, std::f32::consts::PI);
                store_vec(e, VECTOR_MINUS_HALF, [-0.5; 4]);
                store_vec(e, VECTOR_IDENTITY, [0.0, 0.0, 0.0, 1.0]);
                for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_u32(VECTOR_SIGN_BITS + 4 * lane as u32, bits);
                }
                e.register(MATH_ACOS, |_, a| Ret {
                    st0: f64::from(f32::from_bits(a[0])).acos(),
                    ..Ret::default()
                });

                e.register(VECTOR_IS_OK4, |e, a| {
                    e.mem.set_u8(a[1], 1);
                    Ret::default()
                });
                e.mem.map(0x0200_0000, 0x100);
                e.mem.set_f32(IS_OK_LENGTH_TOLERANCE, 0.001);
                let result: Ptr = Ptr::new(0x0200_0000);
                let unit = vec_at(e, [0.0, 0.6, 0.0+case.word(0) as f32, 0.8]);
                args![unit, result].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_quaternion_set_slerp() {
        Diff::new(entry!(
            0x00cb_2850,
            hkquaternion_vector::hk_quaternion_set_slerp(Ptr, Ptr, Ptr, f32)
        ))
        .goes_by_address(&[
            0x00c7_4a70,
            0x00ed_2808,
            0x00ed_2795,
            0x00ed_5ae4,
            0x00ed_5abb,
            0x00ec_6040,
            0x00ec_a0a0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0020_0000);
            e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
            e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
            e.mem.set_u64(SLERP_THRESHOLD, 0.999f64.to_bits());
            e.mem.set_u64(REMOVE_LOWER_LIMIT, (-0.001f64).to_bits());
            e.mem.set_u64(REMOVE_UPPER_LIMIT, 0.001f64.to_bits());
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_THREE, 3.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
            e.mem.set_f32(FLOAT_PI, std::f32::consts::PI);
            store_vec(e, VECTOR_MINUS_HALF, [-0.5; 4]);
            store_vec(e, VECTOR_IDENTITY, [0.0, 0.0, 0.0, 1.0]);
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(VECTOR_SIGN_BITS + 4 * lane as u32, bits);
            }
            e.register(MATH_ACOS, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])).acos(),
                ..Ret::default()
            });

            let h = std::f32::consts::FRAC_1_SQRT_2;
            let from = vec_at(e, [0.0, 0.0, 0.0, 1.0]);
            let to = vec_at(e, [0.0, 0.0, h, h]);
            let out = vec_at(e, [9.0; 4]);
            args![out, from, to, 0.5f32 + case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkreferencedobject_world {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::world_utilities::hkreferencedobject_world;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const LOCK_RECORD: u32 = 0x0126_81d4;

    const LOCK_TLS_INDEX: u32 = 0x0126_81d8;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TLS_SET_VALUE: u32 = 0x00fd_f04c;

    const LOCK: u32 = 0x0900_0000;

    fn install_imports(e: &mut Engine) -> (Rc<RefCell<u32>>, CallLog) {
        let slot = Rc::new(RefCell::new(0u32));
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let (s, l) = (Rc::clone(&slot), Rc::clone(&log));
        e.register_double(TLS_GET_VALUE, move |_, a| {
            l.borrow_mut().push((TLS_GET_VALUE, a[0]));
            Ret {
                eax: *s.borrow(),
                ..Ret::default()
            }
        });
        let (s, l) = (Rc::clone(&slot), Rc::clone(&log));
        e.register_double(TLS_SET_VALUE, move |_, a| {
            l.borrow_mut().push((TLS_SET_VALUE, a[1]));
            *s.borrow_mut() = a[1];
            Ret::default()
        });
        for import in [ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION] {
            let l = Rc::clone(&log);
            e.register_double(import, move |_, a| {
                l.borrow_mut().push((import, a[0]));
                Ret::default()
            });
        }
        (slot, log)
    }

    fn object(e: &mut Engine, size: u16, count: u16) -> (u32, Rc<RefCell<Vec<u32>>>) {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, DESTRUCTOR_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u16(object + 4, size);
        e.mem.set_u16(object + 6, count);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(DESTRUCTOR_DOUBLE, move |_, a| {
            l.borrow_mut().extend_from_slice(a);
            Ret::default()
        });
        (object, log)
    }

    type CallLog = crate::Observations<(u32, u32)>;

    const DESTRUCTOR_DOUBLE: u32 = 0x0900_0100;

    fn add_references_objects(e: &mut Engine) -> (u32, u32, u32) {
        let (first, _) = object(e, 0x20, 1);
        let (second, _) = object(e, 0x20, 7);

        let array = e.mem.alloc(0x20);
        e.mem.set_u32(array, first);
        e.mem.set_u32(array + 8, second);
        (array, first, second)
    }

    #[test]
    fn add_reference_locks_only_when_enabled_and_not_owner() {
        Diff::new(entry!(
            0x00c9_0510,
            hkreferencedobject_world::add_reference_locks_only_when_enabled_and_not_owner(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let (_, _log) = install_imports(e);
            let (obj, _) = object(e, 0x20, 1 + case.word(0) as u16);
            args![obj].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_reference_destroys_the_last_reference_without_locking() {
        Diff::new(entry!(
            0x00c9_05b0,
            hkreferencedobject_world::remove_reference_destroys_the_last_reference_without_locking(
                Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let (_, _log) = install_imports(e);
            e.mem.set_u32(LOCK + 8, 1);
            let (obj, _destroyed) = object(e, 0x20, 1 + case.word(0) as u16);
            args![obj].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_references() {
        Diff::new(entry!(
            0x00c9_0670,
            hkreferencedobject_world::add_references(Ptr, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let (_, _log) = install_imports(e);
            let (array, _first, _second) = add_references_objects(e);
            args![array, 2u32 - case.word(0), 8u32].to_vec()
        })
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
fn load_bits(e: &engine_core::prelude::Engine, at: u32) -> [u32; 4] {
    std::array::from_fn(|i| e.mem.u32(at + 4 * i as u32))
}
