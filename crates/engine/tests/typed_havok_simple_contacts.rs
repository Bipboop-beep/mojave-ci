//! Differential fixtures for Havok contacts, shape phantoms and simulation.
use engine as _;

mod hkpsimplecollisionresponse_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimplecollisionresponse_agent;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const COLLIDE: u32 = 0x00df_5f80;

    const INIT_INFO: u32 = 0x00df_5950;

    const MATRIX_SET_MUL: u32 = 0x00cd_55b0;

    const MATRIX_TRANSPOSE: u32 = 0x00cd_4b60;

    const UNIT_VECTOR: u32 = 0x010e_c7f0;

    const HANDLER_FIRST_DOUBLE: u32 = 0x0900_7001;

    const HANDLER_SECOND_DOUBLE: u32 = 0x0900_7002;

    const HANDLER_VTABLE: u32 = 0x0900_7100;

    fn object(e: &mut Engine, size: u32, vtable_at: u32) -> u32 {
        let block = e.mem.alloc(size);
        e.mem.set_u32(block, vtable_at);
        block
    }

    fn record(e: &mut Engine, vectors: [[f32; 4]; 4]) -> u32 {
        let block = e.mem.alloc(0x80);
        for (index, vector) in vectors.into_iter().enumerate() {
            store_vec(e, block + 0x10 * (index as u32 + 1), vector);
        }
        store_vec(e, block + 0x50, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, block + 0x60, [5.0, 6.0, 7.0, 8.0]);
        store_vec(e, block + 0x70, [9.0, 10.0, 11.0, 12.0]);
        block
    }

    fn recorder(
        e: &mut Engine,
        addr: u32,
        spans: &'static [Span],
        act: impl Fn(&mut Engine, &[u32]) -> Ret + 'static,
    ) -> WordLog {
        let log: WordLog = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&log);
        e.register_double(addr, move |e, a| {
            let mut entry = a.to_vec();
            for &(index, count) in spans {
                entry.extend(words(e, a[index], count));
            }
            kept.borrow_mut().push(entry);
            act(e, a)
        });
        log
    }

    fn vtable(e: &mut Engine, at: u32, entries: &[(u32, u32)]) {
        let mut slots = vec![0u32; 0x12];
        for &(offset, target) in entries {
            slots[(offset / 4) as usize] = target;
        }
        e.put_vtable(at, &slots);
    }

    type Span = (usize, u32);

    type WordLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn words(e: &Engine, addr: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(addr + 4 * word)).collect()
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const GET_POINT_VELOCITY: u32 = 0x00df_5e80;

    const BODY_FILL_DOUBLE: u32 = 0x0900_7010;

    const BODY_FIRST_DOUBLE: u32 = 0x0900_7011;

    const BODY_SECOND_DOUBLE: u32 = 0x0900_7012;

    const BODY_VTABLE: u32 = 0x0900_7200;

    #[test]
    fn hk_simple_collision_response_solve_single_contact2() {
        Diff::new(entry!(
            0x00d9_ee50,
            hkpsimplecollisionresponse_agent::hk_simple_collision_response_solve_single_contact2(
                u32, u32, u32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cd_4b60, 0x00cd_55b0, 0x00df_5950, 0x00df_5f80])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            store_vec(e, UNIT_VECTOR, [1.0; 4]);

            e.register_double(MATRIX_TRANSPOSE, |e, a| {
                e.mem.set_f32(a[0], 7.0);
                Ret::default()
            });
            let _set_mul = recorder(e, MATRIX_SET_MUL, &[(1, 12)], |e, a| {
                e.mem.set_f32(a[0], 11.0);
                Ret::default()
            });
            let _first = recorder(
                e,
                HANDLER_FIRST_DOUBLE,
                &[(2, 24), (3, 8), (4, 24), (5, 8)],
                |e, a| {
                    store_vec(e, a[3], [1.0, 2.0, 3.0, 4.0]);
                    store_vec(e, a[3] + 0x10, [5.0, 6.0, 7.0, 8.0]);
                    store_vec(e, a[5], [9.0, 10.0, 11.0, 12.0]);
                    store_vec(e, a[5] + 0x10, [13.0, 14.0, 15.0, 16.0]);
                    Ret::default()
                },
            );
            let _init = recorder(e, INIT_INFO, &[(2, 12)], |_, _| Ret::default());
            let _collide = recorder(e, COLLIDE, &[(2, 8), (3, 8)], |_, _| Ret {
                st0: 0.25,
                ..Ret::default()
            });
            let _second = recorder(e, HANDLER_SECOND_DOUBLE, &[], |_, _| Ret::default());
            vtable(
                e,
                HANDLER_VTABLE,
                &[(0x40, HANDLER_FIRST_DOUBLE), (0x44, HANDLER_SECOND_DOUBLE)],
            );
            let handler = object(e, 8, HANDLER_VTABLE);
            let contact = e.mem.alloc(0x20);
            store_vec(e, contact, [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, contact + 0x10, [0.6, 0.0, 0.8, 0.0]);
            let body_a = e.mem.alloc(0x200);
            let body_b = e.mem.alloc(0x200);
            e.mem.set_u8(body_b + 0xe8, 5);
            let record_a = record(
                e,
                [
                    [0.5; 4],
                    [2.0, 3.0, 4.0, 0.0],
                    [2.0, 3.0, 4.0, 0.0],
                    [0.25, 0.5, 0.75, 0.0],
                ],
            );
            let record_b = record(
                e,
                [
                    [0.25; 4],
                    [1.0, 0.0, 0.0, 0.0],
                    [1.0, 1.0, 1.0, 0.0],
                    [1.0, 1.0, 1.0, 0.0],
                ],
            );
            let out = e.mem.alloc(4);
            let params = 0x1111_0000u32 + case.word(0);
            args![handler, contact, params, body_a, body_b, record_a, record_b, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_simple_collision_response_solve_single_contact() {
        Diff::new(entry!(
            0x00d9_f250,
            hkpsimplecollisionresponse_agent::hk_simple_collision_response_solve_single_contact(
                u32, f32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00df_5950, 0x00df_5f80, 0x00df_5e80])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            store_vec(e, UNIT_VECTOR, [1.0; 4]);

            let _fill = recorder(e, BODY_FILL_DOUBLE, &[], |e, a| {
                e.mem.set_f32(a[1], 33.0);
                Ret::default()
            });
            let _body_first = recorder(e, BODY_FIRST_DOUBLE, &[(1, 4)], |_, _| Ret::default());
            let _body_second = recorder(e, BODY_SECOND_DOUBLE, &[(1, 4)], |_, _| Ret::default());
            vtable(
                e,
                BODY_VTABLE,
                &[
                    (0x28, BODY_FILL_DOUBLE),
                    (0x40, BODY_FIRST_DOUBLE),
                    (0x44, BODY_SECOND_DOUBLE),
                ],
            );
            vtable(
                e,
                HANDLER_VTABLE,
                &[(0x38, HANDLER_FIRST_DOUBLE), (0x3c, HANDLER_SECOND_DOUBLE)],
            );
            let _first = recorder(
                e,
                HANDLER_FIRST_DOUBLE,
                &[(2, 24), (3, 8), (4, 24), (5, 8)],
                |_, _| Ret::default(),
            );
            let _init = recorder(e, INIT_INFO, &[(2, 12)], |_, _| Ret::default());
            let _collide = recorder(e, COLLIDE, &[], |_, _| Ret {
                st0: 0.125,
                ..Ret::default()
            });
            let _second = recorder(e, HANDLER_SECOND_DOUBLE, &[], |e, a| {
                store_vec(e, a[4], [1.0, 2.0, 3.0, 4.0]);
                store_vec(e, a[4] + 0x10, [5.0, 6.0, 7.0, 8.0]);
                store_vec(e, a[6], [9.0, 10.0, 11.0, 12.0]);
                store_vec(e, a[6] + 0x10, [13.0, 14.0, 15.0, 16.0]);
                Ret::default()
            });
            let velocity_calls = Rc::new(Cell::new(0u32));
            let counted = Rc::clone(&velocity_calls);
            let _velocity = recorder(e, GET_POINT_VELOCITY, &[(1, 8), (2, 8)], move |e, a| {
                e.mem.set_f32(a[3], 3.5 + counted.get() as f32);
                counted.set(counted.get() + 1);
                Ret::default()
            });
            let handler = object(e, 8, HANDLER_VTABLE);
            let contact = e.mem.alloc(0x20);
            store_vec(e, contact, [10.0, 20.0, 30.0, 0.0]);
            store_vec(e, contact + 0x10, [0.8, 0.6, 0.0, 0.0]);
            let body_a = object(e, 0x100, BODY_VTABLE);
            let body_b = object(e, 0x100, BODY_VTABLE);
            e.mem.set_u8(body_b + 8, 5);
            let setup = [
                (body_a, [1.0, 2.0, 3.0], [3.0, 2.0, 1.0], 1.0, 1.0),
                (body_b, [0.0, 0.0, 0.0], [2.0, 2.0, 2.0], 0.5, 0.5),
            ];
            for (body, from, to, stamp, scale) in setup {
                store_vec(e, body + 0x50, [from[0], from[1], from[2], 0.0]);
                store_vec(e, body + 0x60, [to[0], to[1], to[2], 0.0]);
                e.mem.set_f32(body + 0x5c, stamp);
                e.mem.set_f32(body + 0x6c, scale);
            }
            store_vec(e, body_a + 0xa0, [0.5, 1.0, 1.5, 0.0]);
            store_vec(e, body_b + 0xa0, [4.0, 4.0, 4.0, 0.0]);
            store_vec(e, body_a + 0xc0, [7.0, 8.0, 9.0, 0.0]);
            store_vec(e, body_b + 0xc0, [1.0, 1.0, 1.0, 0.0]);
            store_vec(e, body_a + 0xd0, [10.0, 11.0, 12.0, 13.0]);
            store_vec(e, body_a + 0xe0, [14.0, 15.0, 16.0, 17.0]);
            store_vec(e, body_b + 0xd0, [18.0, 19.0, 20.0, 21.0]);
            store_vec(e, body_b + 0xe0, [22.0, 23.0, 24.0, 25.0]);
            let out = e.mem.alloc(12);
            let params = 0x2222_0000u32;
            args![
                contact,
                1.5f32 - case.word(0) as f32,
                params,
                body_a,
                body_b,
                handler,
                out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulation_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimulation_callback;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const NO_SNAP_TIME: u32 = 0x0101_2054;

    const ABORT_FLAG: u32 = 0x0126_9200;

    const OUTPUT_INITIAL_FLOAT: u32 = 0x0104_da48;

    const PROCESS_AGENT: u32 = 0x00cf_edd0;

    const AGENT_SLOTS: u32 = 0x0900_4000;

    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn log_double(e: &mut Engine, address: u32, log: &CallLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            answer.into_ret()
        });
    }

    fn object(e: &mut Engine, slots: u32, size: u32) -> u32 {
        let table = e.mem.alloc(0x40);
        let entries: Vec<u32> = (0..16).map(|slot| slots + 4 * slot).collect();
        e.put_vtable(table, &entries);
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn hkp_simulation_snap_simulate_time_and_get_time_to_advance_to() {
        Diff::new(entry!(0x00cf_89c0, hkpsimulation_callback::hkp_simulation_snap_simulate_time_and_get_time_to_advance_to(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{
let snap: f32 = if case.word(0)==0 {-1.0}else{3.0};
let time: f32 = 3.0;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let this = e.mem.alloc(0x40);
        e.set_global(NO_SNAP_TIME, (-1.0f32).to_bits());
        e.mem.set_f32(this + 0x18, time);
        e.mem.set_f32(this + 0x20, snap);
        e.mem.set_f32(this + 0x24, 1e-4);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn process_entry() {
        Diff::new(entry!(
            0x00cf_92c0,
            hkpsimulation_callback::process_entry(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cf_edd0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let contact = case.word(0) == 0;
            let abort: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let stream = e.mem.alloc(0x200);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.set_global(PROFILE_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());

            e.set_global(ABORT_FLAG, abort);
            e.set_global(OUTPUT_INITIAL_FLOAT, 0x7f80_0004u32);
            let log: CallLog = Rc::new(RefCell::new(Vec::new()));
            e.register_double(PROCESS_AGENT, {
                let log = Rc::clone(&log);
                move |e, a| {
                    log.borrow_mut()
                        .push(vec![PROCESS_AGENT, a[0], a[1], a[2], a[3]]);
                    if contact {
                        e.mem.set_u32(a[2], a[2] + 0x40);
                    }
                    Ret::default()
                }
            });
            log_double(e, AGENT_SLOTS + 0x18, &log, 0);
            let tables = e.mem.alloc(0x1d00);
            e.mem.set_u32(tables + 0x1bf0, 0x0bad_f00d);
            let info = e.mem.alloc(0x80);
            e.mem.set_u32(info, tables);
            let agent = object(e, AGENT_SLOTS, 0x10);
            let entry = e.mem.alloc(0x20);
            e.mem.set_u8(entry + 0xc, 0xff);
            e.mem.set_u32(entry + 8, agent);
            e.mem.set_u32(entry + 0x10, 0x1111);
            e.mem.set_u32(entry + 0x14, 0x2222);
            let output = e.mem.alloc(0x3090);

            args![0x0e00_0000u32, entry, info, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimplecontactconstraintdata_contact_callbacks {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimplecontactconstraintdata_contact_callbacks;
    const DEFAULT_MAX_IMPULSE: u32 = 0x0104_da48;

    const DISABLED_CONTACT_VALUE: u32 = 0x010c_c3b0;

    const ESTIMATE_IMPULSE: u32 = 0x00df_2510;

    const FIRE_CONTACT_IMPULSE_LIMIT_BREACHED: u32 = 0x00d0_1700;

    const FIRE_CONTACT_POINT_CALLBACK: u32 = 0x00d0_0ca0;

    const FIRE_ENTITY_CONTACT_POINT_CALLBACK: u32 = 0x00cf_ff00;

    const IMPULSE_FACTOR: u32 = 0x010c_c8d8;

    const INVERSE_MASS_EPSILON: u32 = 0x0109_cc78;

    const LIMIT_TABLE: u32 = 0x010c_7948;

    const RESTITUTION_LIMIT: u32 = 0x0101_7870;

    const RESTITUTION_SCALE: u32 = 0x010c_c8d0;

    const SOLVE_SINGLE_CONTACT: u32 = 0x00d9_ee50;

    const VELOCITY_FACTOR: u32 = 0x010d_3dc0;

    #[test]
    fn hk_simple_contact_constraint_data_fire_callbacks() {
        Diff::new(entry!(0x00d9_2900, hkpsimplecontactconstraintdata_contact_callbacks::hk_simple_contact_constraint_data_fire_callbacks(Ptr, Ptr, Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(RESTITUTION_SCALE, 1.0 / 128.0);
                e.mem.set_f32(RESTITUTION_LIMIT, 0.3);
                e.mem.set_f64(INVERSE_MASS_EPSILON, 1.0);
                e.mem.set_f64(IMPULSE_FACTOR, -0.25);
                e.mem.set_f64(VELOCITY_FACTOR, -1.5);
                e.mem.set_u32(DISABLED_CONTACT_VALUE, 0x7f80_0005);
                e.mem.set_f32(DEFAULT_MAX_IMPULSE, 1000.0);
                for index in 0..4u32 {
                    e.mem.set_f32(LIMIT_TABLE + 4 * index, 10.0 * index as f32);
                }
                let count = 3u16-case.word(0) as u16;
                let owner_bits = 0x0fu8;
                e.register_double(ESTIMATE_IMPULSE, |_, _| Ret {
                    st0: 2.0,
                    ..Ret::default()
                });
                for addr in [
                    FIRE_CONTACT_POINT_CALLBACK,
                    FIRE_ENTITY_CONTACT_POINT_CALLBACK,
                    FIRE_CONTACT_IMPULSE_LIMIT_BREACHED,
                ] {
                    e.register_double(addr, |_, _| Ret::default());
                }
                e.register_double(SOLVE_SINGLE_CONTACT, |e, a| {
                    e.mem.set_u8(a[2] + 0x18, 0);
                    Ret::default()
                });
                let tolerances = e.mem.alloc(0x80);
                e.mem.set_f32(tolerances + 0x70, 1.0);
                let collision_input = e.mem.alloc(0x80);
                e.mem.set_u32(collision_input + 0x68, tolerances);
                let world = e.mem.alloc(0x100);
                e.mem.set_u32(world + 0x78, collision_input);
                let entity_a = e.mem.alloc(0x210);
                let entity_b = e.mem.alloc(0x210);
                e.mem.set_u32(entity_a + 8, world);
                e.mem.set_u16(entity_a + 0x204, 1);
                e.mem.set_f32(entity_a + 0x1ac, 1.0);
                e.mem.set_f32(entity_b + 0x1ac, 2.0);
                let owner_flags = e.mem.alloc(0x20);
                e.mem.set_u8(owner_flags + 0x12, owner_bits);
                let owner = e.mem.alloc(0x40);
                e.mem.set_u32(owner + 0x14, entity_a);
                e.mem.set_u32(owner + 0x18, entity_b);
                e.mem.set_u32(owner + 0x30, owner_flags);
                let info = e.mem.alloc(0x70);
                e.mem.set_f32(info, 2.0);
                e.mem.set_u32(info + 0x30, 0x3000);
                e.mem.set_u32(info + 0x34, 0x3400);
                e.mem.set_u32(info + 0x60, owner);
                let atom = e.mem.alloc(0x100);
                e.mem.set_u16(atom + 4, count);
                e.mem.set_u16(atom + 6, 3);
                e.mem.set_u8(atom + 0xa, 0x18);
                let data = e.mem.alloc(0x40);
                let point0 = atom + 0x30;
                let properties0 = atom + 0x90;
                let properties1 = properties0 + 0x18;
                let properties2 = properties1 + 0x18; // The first contact: active, restitution 64 / 128, its `+0xe` set for the next one.
                e.mem.set_u8(properties0 + 0xf, 1);
                e.mem.set_u8(properties0 + 0xd, 0x40);
                e.mem.set_u8(properties0 + 0xe, 1);
                e.mem.set_f32(point0 + 0x1c, 0.5);

                e.mem.set_u8(properties1 + 0xf, 0x0b);
                e.mem.set_u8(properties2 + 0xf, 0x02);

                args![data, info, atom, 0x77u32].to_vec()
            })
            .goes_by_address(&[0x00df_2510,0x00d9_2820,0x00d0_0ca0,0x00cf_ff00]).run()
            .assert_same();
    }
}
mod hkpsimpleconstraintcontactmgr_contact_event {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleconstraintcontactmgr_contact_event;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_CONTACT_POINT: u32 = 0x00d9_2df0;

    const CI_SQRT: u32 = 0x00ec_6040;

    const ENTITY_MASS_00CAC860: u32 = 0x00ca_c860;

    const ENTITY_POINT_VELOCITY: u32 = 0x00ca_0c40;

    const FILL_CONTACT_POINT_ADDED_EVENT: u32 = 0x00cf_cba0;

    const FIRE_CONTACT_POINT_ADDED: u32 = 0x00d0_1850;

    const FIRE_CONTACT_POINT_ADDED_INTERNAL: u32 = 0x00d0_0110;

    const FLOAT_ZERO: u32 = 0x0101_1d78;

    const MINUS_ONE_FIFTH: u32 = 0x010c_c8d8;

    const ONE_OVER_128: u32 = 0x010c_c8d0;

    const ONE_TWENTY_EIGHT: u32 = 0x0102_e430;

    const TINY: u32 = 0x0109_cc78;

    const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;

    const MANAGER_SLOT_14: u32 = 0x0d00_0300;

    const MANAGER_VTABLE: u32 = 0x0d00_0200;

    const OWNER_SLOT_10: u32 = 0x0d00_0100;

    const OWNER_SLOT_14: u32 = 0x0d00_0120;

    const OWNER_SLOT_C: u32 = 0x0d00_0110;

    const OWNER_VTABLE: u32 = 0x0d00_0000;

    type Seen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn manager(e: &mut Engine, count: u16) -> Manager {
        let mgr = e.mem.alloc(0x100);
        let atom = e.mem.alloc(0x400);
        let (body_a, body_b) = (e.mem.alloc(0x300), e.mem.alloc(0x300));
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner, OWNER_VTABLE);
        e.mem.set_u32(mgr, MANAGER_VTABLE);
        e.mem.set_u32(mgr + 0xc, 0x7001);
        e.mem.set_u32(mgr + 0x58, body_a);
        e.mem.set_u32(mgr + 0x5c, body_b);
        e.mem.set_u32(mgr + 0x3c, atom);
        e.mem.set_u16(atom + 2, 0x200);
        e.mem.set_u16(atom + 4, count);
        e.mem.set_u16(atom + 6, 4);
        e.mem.set_u8(atom + 0xa, 0x10);
        e.mem.set_u16(atom + 0xc, 10);
        let table = e.mem.alloc(8);
        e.mem.write(table, &[0, 1, 2, 0xff, 0xff, 0xff, 0xff, 0xff]);
        e.mem.set_u32(mgr + 0x20, table);
        e.mem.set_u32(mgr + 0x24, 3);
        e.mem.set_u32(mgr + 0x28, 8);
        Manager {
            mgr,
            body_a,
            body_b,
            owner,
            first_node: 0,
        }
    }

    fn node(e: &mut Engine, id: u32, next: u32) -> u32 {
        let node = e.mem.alloc(0x400);
        e.mem.set_u32(node + 4, id);
        e.mem.set_u32(node + 0xc, next);
        e.mem.set_i8(node + 0x10, 0x20);
        node
    }

    fn record(e: &mut Engine, seen: &Seen, address: u32, answer: Ret) {
        let seen = Rc::clone(seen);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            answer
        });
    }

    struct Manager {
        mgr: u32,
        body_a: u32,
        body_b: u32,
        owner: u32,

        first_node: u32,
    }

    const FIRE_CONTACT_POINT_REMOVED: u32 = 0x00d0_1900;

    const FIRE_CONTACT_POINT_REMOVED_INTERNAL: u32 = 0x00d0_01c0;

    const OPTIMIZE_CAPACITY: u32 = 0x00d9_2740;

    const FIRE_CONTACT_PROCESS: u32 = 0x00d0_19b0;

    const FIRE_CONTACT_PROCESS_INTERNAL: u32 = 0x00d0_0270;

    fn log_calls(e: &mut Engine, address: u32, log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }

    fn log_event(e: &mut Engine, address: u32, offsets: &'static [u32], log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut entry = vec![address, a[0], a[1]];
            entry.extend(offsets.iter().map(|offset| e.mem.u32(a[1] + offset)));
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }

    fn manager_with_atom(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x100);
        let ids = e.mem.alloc(0x20);
        e.mem.set_u8(ids + 5, 2);
        e.mem.set_u8(ids + 6, 0xff);
        let atom = e.mem.alloc(0x2100);
        e.mem.set_u16(atom + 6, 3);
        e.mem.set_u8(atom + 10, 0x10);
        e.mem.set_u32(this + 0x20, ids);
        e.mem.set_u32(this + 0x3c, atom);
        (this, atom)
    }

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkp_simple_constraint_contact_mgr_add_contact_point_impl() {
        Diff::new(entry!(0x00cf_cf80, hkpsimpleconstraintcontactmgr_contact_event::hkp_simple_constraint_contact_mgr_add_contact_point_impl(Ptr, u32, u32, Ptr, Ptr, u32, Ptr) -> u16))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let status = 0u32;
                let strength = case.word(0) as u8;

                e.map(0x0102_e000, 0x1000);
                e.map(0x0109_c000, 0x1000);
                e.map(0x010c_c000, 0x1000);
                e.map(0x0101_1000, 0x1000);
                e.set_global(ONE_TWENTY_EIGHT, 128.0f64);
                e.set_global(ONE_OVER_128, 0.0078125f64);
                e.set_global(MINUS_ONE_FIFTH, -0.2f64);
                e.set_global(TINY, 1e-10f64);
                e.set_global(FLOAT_ZERO, 0.0f32);
                let seen: Seen = Rc::new(RefCell::new(Vec::new()));
                e.put_vtable(
                    OWNER_VTABLE,
                    &[0, 0, 0, OWNER_SLOT_C, OWNER_SLOT_10, OWNER_SLOT_14],
                );
                e.put_vtable(MANAGER_VTABLE, &[0, 0, 0, 0, 0, MANAGER_SLOT_14]);
                for address in [OWNER_SLOT_10, OWNER_SLOT_C, OWNER_SLOT_14, MANAGER_SLOT_14] {
                    record(e, &seen, address, Ret::default());
                }
                let mut m = manager(e, 1);
                m.first_node = node(e, 1, 0);
                m.body_a = m.first_node + 0x20;
                e.mem.set_u32(m.mgr + 0x58, m.body_a);
                let point = e.mem.alloc(0x20);
                let properties = e.mem.alloc(0x40);
                e.mem.set_u8(properties + 0xd, strength);
                e.register_double(ALLOCATE_CONTACT_POINT, move |e, a| {
                    e.mem.set_u32(a[2], point);
                    e.mem.set_u32(a[3], properties);
                    5u32.into_ret()
                });

                e.register_double(CI_SQRT, |_, a| Ret {
                    st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
                    ..Ret::default()
                });
                record(e, &seen, UFLOAT8_ASSIGN, Ret::default());
                e.register_double(ENTITY_POINT_VELOCITY, |e, a| {
                    let value = if a[0] == e.mem.u32(a[1] + 0x100) {
                        3.0f32
                    } else {
                        1.0
                    };
                    e.mem.set_f32(a[2], value);
                    e.mem.set_f32(a[2] + 4, 0.0);
                    e.mem.set_f32(a[2] + 8, 0.0);
                    Ret::default()
                });
                record(
                    e,
                    &seen,
                    ENTITY_MASS_00CAC860,
                    Ret {
                        st0: 0.5,
                        ..Ret::default()
                    },
                );
                let fill_seen = Rc::clone(&seen);
                e.register_double(FILL_CONTACT_POINT_ADDED_EVENT, move |e, a| {
                    fill_seen
                        .borrow_mut()
                        .push((FILL_CONTACT_POINT_ADDED_EVENT, a.to_vec()));
                    e.mem.set_u32(a[0] + 0x20, status);
                    e.mem.set_u16(a[0] + 0x32, 0x77);
                    Ret::default()
                });
                for address in [FIRE_CONTACT_POINT_ADDED, FIRE_CONTACT_POINT_ADDED_INTERNAL] {
                    record(e, &seen, address, Ret::default());
                }

                e.mem.set_u32(m.body_a + 0x100, m.body_a);
                e.mem.set_u32(m.body_b + 0x100, 0);
                let contact = e.mem.alloc(0x200);

                e.mem.set_f32(contact + 0x10, 1.0);
                e.mem.set_f32(contact + 0x1c, 7.5);

                let info = e.mem.alloc(0x100);
                e.mem.set_u8(info + 0x6d, 1);
                let holder = e.mem.alloc(8);
                e.mem.set_u32(holder + 4, m.owner);
                e.mem.set_u16(m.mgr + 0x12, 0);

                e.mem.set_u32(contact + 0x100, m.body_a);

                args![m.mgr, m.first_node, 0x22u32, info, holder, 0x33u32, contact].to_vec()
            })
            .goes_by_address(&[0x00ca_c860, 0x00d9_2df0,0x00cf_d800,0x00ca_0c40,0x00cf_cba0,0x00d0_1850]).run()
            .assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_remove_contact_point_impl() {
        Diff::new(entry!(0x00cf_d320, hkpsimpleconstraintcontactmgr_contact_event::hkp_simple_constraint_contact_mgr_remove_contact_point_impl(Ptr, u16, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0102_e000, 0x1000);
                e.map(0x0109_c000, 0x1000);
                e.map(0x010c_c000, 0x1000);
                e.map(0x0101_1000, 0x1000);
                e.set_global(ONE_TWENTY_EIGHT, 128.0f64);
                e.set_global(ONE_OVER_128, 0.0078125f64);
                e.set_global(MINUS_ONE_FIFTH, -0.2f64);
                e.set_global(TINY, 1e-10f64);
                e.set_global(FLOAT_ZERO, 0.0f32);
                let seen: Seen = Rc::new(RefCell::new(Vec::new()));
                e.put_vtable(
                    OWNER_VTABLE,
                    &[0, 0, 0, OWNER_SLOT_C, OWNER_SLOT_10, OWNER_SLOT_14],
                );
                e.put_vtable(MANAGER_VTABLE, &[0, 0, 0, 0, 0, MANAGER_SLOT_14]);
                for address in [OWNER_SLOT_10, OWNER_SLOT_C, OWNER_SLOT_14, MANAGER_SLOT_14] {
                    record(e, &seen, address, Ret::default());
                }
                let m = manager(e, 1);
                record(e, &seen, FIRE_CONTACT_POINT_REMOVED, Ret::default());
                record(
                    e,
                    &seen,
                    FIRE_CONTACT_POINT_REMOVED_INTERNAL,
                    Ret::default(),
                );
                e.register_double(OPTIMIZE_CAPACITY, |_, a| a[0].into_ret());

                e.mem.set_u16(m.body_b + 0x204, 1);
                let constraint = e.mem.alloc(0x40);
                e.mem.set_u32(m.mgr + 0x38, constraint);

                args![m.mgr, case.word(0), m.owner].to_vec()
            })
            .goes_by_address(&[0x00d0_1900,0x00d0_01c0,0x00cf_d200]).run()
            .assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_process_contact_impl() {
        Diff::new(entry!(0x00cf_d470, hkpsimpleconstraintcontactmgr_contact_event::hkp_simple_constraint_contact_mgr_process_contact_impl(Ptr, Ptr, Ptr, u32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let (this, _atom) = manager_with_atom(e);
                e.mem.set_u32(this + 0xc, 0x7400);
                e.mem.set_u32(this + 0x38, 0x5150);
                let ids = e.mem.u32(this + 0x20);
                e.mem.set_u8(ids, 1);
                e.mem.set_u8(ids + 1, 0xff);

                let block_a = e.mem.alloc(0x400);
                let block_b = e.mem.alloc(0x400);
                let collidable_a = block_a + 0x40;
                let collidable_b = block_b + 0x100;
                e.mem.set_u8(collidable_a + 0x10, 0x20);
                e.mem.set_u8(collidable_b + 0x10, 0xe0);
                let body_a = collidable_a + 0x20;
                let body_b = collidable_b - 0x20;
                e.mem.set_u16(body_a + 0xaa, 7);
                e.mem.set_u16(body_b + 0xaa, 5);
                e.mem.set_u16(body_a + 0x204, 1);

                let result = e.mem.alloc(0x100);
                let object = e.mem.alloc(0x10);
                let mut slots = vec![0u32; 8];
                slots[5] = 0x0900_0014;
                e.put_vtable(0x0900_2000, &slots);
                e.mem.set_u32(object, 0x0900_2000);
                e.mem.set_u32(result + 4, object);
                e.mem.set_u32(result, result + 0x70);
                for lane in 0..8 {
                    e.mem.set_u32(result + 0x10 + 4 * lane, 0x100 + lane);
                    e.mem.set_u32(result + 0x40 + 4 * lane, 0x200 + lane);
                }
                e.mem.set_u32(result + 0x30, 0);
                e.mem.set_u32(result + 0x60, 1-case.word(0));
                let log = new_log();
                log_event(
                    e,
                    FIRE_CONTACT_PROCESS,
                    &[0, 4, 0xc, 0x10, 0x14, 0x410],
                    &log,
                );
                log_calls(e, FIRE_CONTACT_PROCESS_INTERNAL, &log);
                log_calls(e, 0x0900_0014, &log);

                args![this, collidable_a, collidable_b, 0u32, result].to_vec()
            })
            .goes_by_address(&[0x00d0_19b0,0x00d0_0270]).run()
            .assert_same();
    }

    #[test]
    fn hkp_dynamics_cp_id_mgr_get_all_used_ids() {
        Diff::new(entry!(
            0x00cf_d9f0,
            hkpsimpleconstraintcontactmgr_contact_event::hkp_dynamics_cp_id_mgr_get_all_used_ids(
                Ptr, Ptr
            )
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let table = e.mem.alloc(4);
            e.mem.set_u32(table, 0x01ff_00ff);
            let this = e.mem.alloc(12);
            e.mem.set_u32(this, table);
            e.mem.set_u32(this + 4, 4);
            let data = e.mem.alloc(8);
            let out = e.mem.alloc(12);
            e.mem.set_u32(out, data);
            let cap = if case.word(0) == 2 {
                1
            } else {
                4 + case.word(0)
            };
            e.mem.set_u32(out + 8, cap);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, 0x2000);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x00c9_0940, |e, a| {
                let array = a[1];
                let elem = a[2];
                let size = e.mem.u32(array + 4);
                let new_cap = (size * 2).max(4);
                let fresh = e.mem.alloc(new_cap * elem);
                let old = e.mem.u32(array);
                for offset in 0..size * elem {
                    let byte = e.mem.u8(old + offset);
                    e.mem.set_u8(fresh + offset, byte);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, new_cap);
                Ret::default()
            });
            args![this, out].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .run()
        .assert_same();
    }
}
mod hkpsimpleconstraintutil_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleconstraintutil_dispatch;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const KEEP_XYZ_MASK: u32 = 0x010c_bfc0;

    const ROW_X: Vec4 = [1.0, 0.0, 0.0, 0.0];

    const ROW_Y: Vec4 = [0.0, 1.0, 0.0, 0.0];

    const ROW_Z: Vec4 = [0.0, 0.0, 1.0, 0.0];

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn apply_impulse_moves_both_records_and_clears_the_fourth_lanes() {
        Diff::new(entry!(0x00df_5d20, hkpsimpleconstraintutil_dispatch::apply_impulse_moves_both_records_and_clears_the_fourth_lanes(u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                    e.mem.set_u32(KEEP_XYZ_MASK + 4 * lane, 0xffff_ffff);
                }
                e.mem.set_u32(KEEP_XYZ_MASK + 12, 0);

                let info = e.mem.alloc(0x200);
                store_vec(e, info + 0x100, ROW_X);
                store_vec(e, info + 0x110, ROW_Y);
                store_vec(e, info + 0x120, ROW_Z);
                store_vec(e, info + 0x60, [0.0, 0.0, 0.0, 2.0]);
                store_vec(e, info + 0xe0, [0.0, 0.0, 0.0, 3.0]);
                for (base, scale) in [(info + 0x30, 2.0f32), (info + 0xb0, 3.0)] {
                    store_vec(e, base, ROW_X.map(|lane| lane * scale));
                    store_vec(e, base + 0x10, ROW_Y.map(|lane| lane * scale));
                    store_vec(e, base + 0x20, ROW_Z.map(|lane| lane * scale));
                }
                let vector = e.mem.alloc(0x10);
                store_vec(e, vector, [1.0, 2.0, 3.0, 9.0]);
                let first = e.mem.alloc(0x20);
                let second = e.mem.alloc(0x20);
                for record in [first, second] {
                    store_vec(e, record, [10.0; 4]);
                    store_vec(e, record + 0x10, [1.0+case.word(0) as f32; 4]);
                }
                args![info, vector, first, second].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_simple_constraint_util_get_point_velocity() {
        Diff::new(entry!(
            0x00df_5e80,
            hkpsimpleconstraintutil_dispatch::hk_simple_constraint_util_get_point_velocity(
                u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(KEEP_XYZ_MASK + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_XYZ_MASK + 12, 0);

            let info = e.mem.alloc(0x200);
            store_vec(e, info + 0x100, [1.0, 2.0, 3.0, 10.0]);
            store_vec(e, info + 0x110, [4.0, 5.0, 6.0, 11.0]);
            store_vec(e, info + 0x120, [7.0, 8.0, 9.0, 12.0]);
            store_vec(e, info, ROW_X);
            store_vec(e, info + 0x10, ROW_Y);
            store_vec(e, info + 0x20, ROW_Z);
            store_vec(e, info + 0x80, ROW_X.map(|lane| lane * 2.0));
            store_vec(e, info + 0x90, ROW_Y.map(|lane| lane * 2.0));
            store_vec(e, info + 0xa0, ROW_Z.map(|lane| lane * 2.0));
            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            store_vec(e, first, [1.0 - case.word(0) as f32, 1.0, 1.0, 0.0]);
            store_vec(e, first + 0x10, [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, second + 0x10, [0.5, 0.0, 0.0, 0.0]);
            let out = e.mem.alloc(0x10);
            args![info, first, second, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimplecontactconstraintdata_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimplecontactconstraintdata_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_allocator(e: &mut Engine, log: &EventLog) -> u32 {
        let mut slots = vec![0u32; 8];
        slots[4] = FREE_DOUBLE;
        e.put_vtable(0x0900_0400, &slots);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, 0x0900_0400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(log);
        e.register_double(FREE_DOUBLE, move |_, a| {
            free_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const FREE_DOUBLE: u32 = 0x0900_0051;

    #[test]
    fn hkp_dynamics_cp_id_mgr_new_id() {
        Diff::new(entry!(0x00d9_3140, hkpsimplecontactconstraintdata_dispatch::hkp_dynamics_cp_id_mgr_new_id(Ptr, u8) -> i32))
            .goes_by_address(&[MEMORY_ROUTER, 0x00c9_0940])
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                let log = new_log();
                install_allocator(e, &log);
                e.register_double(0x00c9_0940, |e, a| {
                    let array = a[1];
                    let elem = a[2];
                    let size = e.mem.u32(array + 4);
                    let new_cap = (size * 2).max(4);
                    let fresh = e.mem.alloc(new_cap * elem);
                    let old = e.mem.u32(array);
                    for offset in 0..size * elem {
                        let byte = e.mem.u8(old + offset);
                        e.mem.set_u8(fresh + offset, byte);
                    }
                    e.mem.set_u32(array, fresh);
                    e.mem.set_u32(array + 8, new_cap);
                    Ret::default()
                });
                let table = e.mem.alloc(0x10);
                let (bytes, cap): ([u8; 4], u32) = match case.word(0) {
                    2 => ([1, 2, 3, 4], 0x4000_0004),
                    3 => ([1, 2, 3, 4], 0x4000_0008),
                    _ => ([1, 0xff, 5, 0xff], 0x4000_0004),
                };
                for (index, value) in bytes.into_iter().enumerate() {
                    e.mem.set_u8(table + index as u32, value);
                }
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this, table);
                e.mem.set_u32(this + 4, 4);
                e.mem.set_u32(this + 8, cap);
                args![this, 9u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpsimpleshapephantom_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleshapephantom_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }

    fn records(e: &mut Engine, uids: &[u32]) -> Vec<u32> {
        uids.iter()
            .map(|uid| {
                let record = e.mem.alloc(0x20);
                e.mem.set_u32(record + 0x14, *uid);
                record
            })
            .collect()
    }

    const CAST_RECORD_EPSILON: u32 = 0x0104_da4c;

    const TOLERANCE_SCALE: u32 = 0x0101_1588;

    const UPDATE_BROAD_PHASE: u32 = 0x00d0_7ec0;

    const FUNCTIONS: u32 = 0x0900_4000;

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn phantom_scene(e: &mut Engine, log: &EventLog) -> (u32, u32, u32, [u32; 2]) {
        e.set_global(TOLERANCE_SCALE, 0.5f64);
        e.set_global(CAST_RECORD_EPSILON, 1.0e-7f32);
        let this = e.mem.alloc(0x180);
        let world = e.mem.alloc(0x100);
        let collision_input = e.mem.alloc(0x80);
        let dispatcher = e.mem.alloc(0xa00);
        e.mem.set_u32(this + 8, world);
        e.mem.set_u32(world + 0x78, collision_input);
        e.mem.set_u32(world + 0x80, dispatcher);
        e.mem.set_u32(collision_input, dispatcher);
        for (offset, word) in [
            (4u32, 0x11u32),
            (0xc, 0x13),
            (0x10, 0x14),
            (0x14, 0x15),
            (0x70, 0x77),
        ] {
            e.mem.set_u32(collision_input + offset, word);
        }
        e.mem.set_f32(collision_input + 8, 4.0);
        for lane in 0..4u32 {
            e.mem
                .set_f32(collision_input + 0x20 + 4 * lane, 1.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x30 + 4 * lane, 5.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x40 + 4 * lane, 9.0 + lane as f32);
        }

        let shape = e.mem.alloc(0x20);
        e.put_vtable(SHAPE_VTABLE, &[0, 0, 0, 0, 0, 0, 0, GET_AABB_DOUBLE]);
        e.mem.set_u32(shape, SHAPE_VTABLE);
        e.mem.set_u32(shape + 0xc, 1);
        e.mem.set_u32(this + 0x10, shape);
        let get_aabb_log = Rc::clone(log);
        e.register_double(GET_AABB_DOUBLE, move |e, a| {
            get_aabb_log
                .borrow_mut()
                .push(vec![GET_AABB_DOUBLE, a[0], a[1], a[2]]);
            store_vec(e, a[3], [-1.0, -1.0, -1.0, 0.0]);
            store_vec(e, a[3] + 0x10, [1.0, 1.0, 1.0, 0.0]);
            Ret::default()
        });

        let mut others = [0u32; 2];
        for (index, shape_type) in [2u32, 3].into_iter().enumerate() {
            let other_shape = e.mem.alloc(0x20);
            e.mem.set_u32(other_shape + 0xc, shape_type);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other, other_shape);
            others[index] = other;
        }
        let array = pointer_array(e, &others);
        e.mem.set_u32(this + 0x160, array);
        e.mem.set_u32(this + 0x164, 2);

        e.mem.set_u8(dispatcher + 450, 1);
        e.mem.set_u8(dispatcher + 451, 2);
        for kind in 1..3u32 {
            for (slot, offset) in [(0u32, 0x9a4u32), (1, 0x9a8), (2, 0x9ac)] {
                let function = FUNCTIONS + kind * 0x10 + slot;
                e.mem.set_u32(dispatcher + kind * 20 + offset, function);
                log_calls(e, function, log, 0);
            }
        }
        (this, collision_input, dispatcher, others)
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const GET_AABB_DOUBLE: u32 = 0x0900_311c;

    const SHAPE_VTABLE: u32 = 0x0900_3100;

    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_algorithm_quick_sort_recursive_collision_detail_order_by_uid() {
        Diff::new(entry!(0x00cf_2ed0, hkpsimpleshapephantom_dispatch::hk_algorithm_quick_sort_recursive_collision_detail_order_by_uid(Ptr, i32, i32, u32)))
            .family(&HAVOK)
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let uids = [5u32, 3, 9, 3, 1, 7, 7, 0, 8, 2];
                let items = records(e, &uids);
                let array = pointer_array(e, &items);
                args![array, 0i32, 9i32-case.word(0) as i32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_set_position_and_linear_cast() {
        Diff::new(entry!(
            0x00d1_f270,
            hkpsimpleshapephantom_dispatch::hkp_simple_shape_phantom_set_position_and_linear_cast(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (this, _collision_input, _dispatcher, _others) = phantom_scene(e, &log);
            let aabb_log = Rc::clone(&log);
            e.register_double(UPDATE_BROAD_PHASE, move |e, a| {
                let mut entry = vec![UPDATE_BROAD_PHASE, a[0]];
                for vector in [a[1], a[1] + 0x10] {
                    entry.extend(load_bits(e, vector));
                }
                aabb_log.borrow_mut().push(entry);
                Ret::default()
            });
            let position = e.mem.alloc(0x10);
            store_vec(e, position, [1.0, 2.0, 3.0, 0.0]);
            let input = e.mem.alloc(0x20);
            store_vec(e, input, [4.0, 2.0, 0.0, 0.0]);
            e.mem
                .set_f32(input + 0x10, 0.75 - case.word(0) as f32 * 0.25);
            e.mem.set_f32(input + 0x14, 0.25);

            let record_log = new_log();
            for kind in 1..3u32 {
                let function = FUNCTIONS + kind * 0x10 + 2;
                let record_log = Rc::clone(&record_log);
                e.register_double(function, move |e, a| {
                    let mut entry = vec![function, a[0], a[1], a[3], a[4]];
                    entry.extend((0..0x1cu32).map(|word| e.mem.u32(a[2] + 4 * word)));
                    record_log.borrow_mut().push(entry);
                    Ret::default()
                });
            }
            args![this, position, input, 0xc0c0u32, 0x5757u32].to_vec()
        })
        .goes_by_address(&[0x00d0_7ec0])
        .run()
        .assert_same();
    }
}
mod hkpsimpleworldraycaster_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleworldraycaster_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn broad_phase(e: &mut Engine, log: &EventLog, scratch_size: u32) -> u32 {
        let table = 0x0900_3000;
        e.put_vtable(
            table,
            &(0..0x1c)
                .map(|slot| 0x0900_3100 + 4 * slot)
                .collect::<Vec<u32>>(),
        );
        for slot in [0x5cu32, 0x60, 0x68] {
            let slot_log = Rc::clone(log);
            e.register_double(0x0900_3100 + slot, move |e, a| {
                let mut entry = vec![slot];
                entry.extend_from_slice(a);
                if slot == 0x5c {
                    entry.extend((0..8).map(|word| e.mem.u32(a[1] + 4 * word)));
                }
                if slot == 0x68 {
                    entry.extend(load_bits(e, a[1]));
                    entry.extend(load_bits(e, a[1] + 0x10));
                }
                slot_log.borrow_mut().push(entry);
                Ret {
                    eax: scratch_size,
                    ..Ret::default()
                }
            });
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, table);
        object
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }

    #[test]
    fn hkp_simple_world_ray_caster_cast_ray_ov2() {
        Diff::new(entry!(
            0x00cf_ab30,
            hkpsimpleworldraycaster_dispatch::hkp_simple_world_ray_caster_cast_ray_ov2(
                Ptr, Ptr, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            profile_stream(e);
            let log: EventLog = Rc::new(RefCell::new(Vec::new()));
            let broad = broad_phase(e, &log, 0);
            let this = e.mem.alloc(0x40);
            let input = e.mem.alloc(0x30);
            let output = e.mem.alloc(0x60);
            args![
                this,
                broad,
                input,
                0x6000u32,
                0x1234u32 + case.word(0),
                output
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulation_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimulation_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIRE_POST_COLLIDE_CALLBACK: u32 = 0x00d0_14f0;

    const UPDATE_COLLISION_FILTER_ON_WORLD: u32 = 0x00c9_6ff0;

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }

    fn re_collide_setup(e: &mut Engine, stage: u32) -> (u32, u32, EventLog) {
        let world = e.mem.alloc(0x400);
        e.mem.set_u32(world + 0x180, 1);
        let this = simulation(e, world);
        e.mem.set_f32(this + 0x14, 1.0);
        e.mem.set_f32(this + 0x18, 2.0);
        e.mem.set_f32(this + 0x1c, 0.5);
        e.mem.set_u32(this + 0x28, stage);
        e.mem.set_u8(this + 0x10, 0);
        noop(e, UPDATE_COLLISION_FILTER_ON_WORLD);
        let steps: EventLog = Rc::new(RefCell::new(Vec::new()));
        let slot_log = Rc::clone(&steps);
        e.register_double(SLOT_DOUBLES + 0x34, move |e, a| {
            slot_log.borrow_mut().push(words_at(e, a[1], 4));
            Ret::default()
        });
        let callback_log = Rc::clone(&steps);
        e.register_double(FIRE_POST_COLLIDE_CALLBACK, move |e, a| {
            let mut entry = vec![a[0]];
            entry.extend(words_at(e, a[1], 4));
            callback_log.borrow_mut().push(entry);
            Ret::default()
        });
        (world, this, steps)
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const SLOT_DOUBLES: u32 = 0x0900_1000;

    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn simulation(e: &mut Engine, world: u32) -> u32 {
        let table = 0x0900_0f00;
        let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
        e.put_vtable(table, &slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 0xc, world);
        this
    }

    fn words_at(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn hkp_simulation_re_collide_after_step_failure() {
        Diff::new(entry!(0x00cf_8820, hkpsimulation_dispatch::hkp_simulation_re_collide_after_step_failure(Ptr) -> u32))

            .goes_by_address(&[0x00d0_14f0, 0x00c9_6ff0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                profile_stream(e);
                let (_world, this, _steps) = re_collide_setup(e, 3-case.word(0));
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn island_entities_are_each_asked_with_the_world_step_info() {
        Diff::new(entry!(
            0x00cf_8b00,
            hkpsimulation_dispatch::island_entities_are_each_asked_with_the_world_step_info(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x400);
            let this = simulation(e, world);
            let entity_table = 0x0900_2000;
            e.put_vtable(entity_table, &[0, 0, 0, 0x0900_2100]);
            noop(e, 0x0900_2100);
            let entities: Vec<u32> = (0..3)
                .map(|_| {
                    let entity = e.mem.alloc(0x10);
                    e.mem.set_u32(entity, entity_table);
                    entity
                })
                .collect();
            let islands: Vec<u32> = [&entities[..2], &entities[2..]]
                .iter()
                .map(|members| {
                    let island = e.mem.alloc(0x50);
                    let data = e.mem.alloc(0x10);
                    for (index, member) in members.iter().enumerate() {
                        e.mem.set_u32(data + 4 * index as u32, *member);
                    }
                    e.mem.set_u32(island + 0x38, data);
                    e.mem.set_u32(island + 0x3c, members.len() as u32);
                    island
                })
                .collect();
            let island_data = e.mem.alloc(0x10);
            e.mem.set_u32(island_data, islands[0]);
            e.mem.set_u32(island_data + 4, islands[1]);
            e.mem.set_u32(world + 0x28, island_data);
            e.mem.set_u32(world + 0x2c, 2 - case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimpleconstraintcontactmgr_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleconstraintcontactmgr_group;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn two_bodies(e: &mut Engine, count_a: u16, count_b: u16) -> (u32, u32) {
        let body_a = e.mem.alloc(0x400);
        let body_b = e.mem.alloc(0x400);
        e.mem.set_u16(body_a + 0x204, count_a);
        e.mem.set_u16(body_b + 0x204, count_b);
        (body_a, body_b)
    }

    const FIRE_CONTACT_POINT_ADDED: u32 = 0x00d0_1850;

    const FIRE_CONTACT_POINT_ADDED_INTERNAL: u32 = 0x00d0_0110;

    const SET_CONTACT_POINT_PROPERTIES: u32 = 0x00cf_d800;

    fn manager_with_atom(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x100);
        let ids = e.mem.alloc(0x20);
        e.mem.set_u8(ids + 5, 2);
        e.mem.set_u8(ids + 6, 0xff);
        let atom = e.mem.alloc(0x2100);
        e.mem.set_u16(atom + 6, 3);
        e.mem.set_u8(atom + 10, 0x10);
        e.mem.set_u32(this + 0x20, ids);
        e.mem.set_u32(this + 0x3c, atom);
        (this, atom)
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_add_toi_impl() {
        Diff::new(entry!(0x00cf_ce80, hkpsimpleconstraintcontactmgr_group::hkp_simple_constraint_contact_mgr_add_toi_impl(Ptr, u32, u32, u32, u32, f32, u32, u32, Ptr, u32) -> u32)).goes_by_address(&[0x00cf_d800,0x00d0_1850]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let (body_a, body_b) = two_bodies(e, 1, 0);
        let this = e.mem.alloc(0x80);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, 0x0900_0020);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 0xc, 0x7300);
        e.mem.set_u32(this + 0x5c, 0x1234_0000);
        e.mem.set_u32(this + 0x58, body_b ^ 0x1234_0000 ^ body_a);
        let log = new_log();
        log_calls(e, 0x0900_0020, &log);
        e.register_double(SET_CONTACT_POINT_PROPERTIES, move |_, _| Ret {
            eax: body_a,
            ..Ret::default()
        });
        log_calls(e, FIRE_CONTACT_POINT_ADDED_INTERNAL, &log);
        let answer = Rc::new(RefCell::new(0u32));
        let answer_in_double = Rc::clone(&answer);
        let event_log = new_log();
        let event_log_in_double = Rc::clone(&event_log);
        e.register_double(FIRE_CONTACT_POINT_ADDED, move |e, a| {
            let words = (0..0x34)
                .step_by(4)
                .map(|offset| e.mem.u32(a[1] + offset))
                .collect();
            event_log_in_double.borrow_mut().push(words);
            e.mem.set_u32(a[1] + 0x20, *answer_in_double.borrow());
            e.mem.set_f32(a[1] + 0x1c, 7.5);
            Ret::default()
        });
        let target = e.mem.alloc(0x10);
        e.mem.set_u32(target + 4, 0x44);
        let float_pointer = e.mem.alloc(0x10);
        e.mem.set_u32(float_pointer, 0x7f80_0001);
args![this,
                    0x11u32,
                    0x22u32,
                    0x33u32,
                    target,
                    2.5f32-case.word(0) as f32,
                    0x66u32,
                    0x77u32,
                    float_pointer,
                    0x99u32].to_vec()
}).goes_by_address(&[0x00d0_0110]).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_get_contact_point_properties() {
        Diff::new(entry!(0x00cf_d410, hkpsimpleconstraintcontactmgr_group::hkp_simple_constraint_contact_mgr_get_contact_point_properties(Ptr, u16) -> u32)).family(&HAVOK).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let (this, _) = manager_with_atom(e);
args![this, 5u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpsimplecontactconstraintinfo_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimplecontactconstraintinfo_link;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const ABS_MASK_01017D10: u32 = 0x0101_7d10;

    const AXIS_TABLE_01268370: u32 = 0x0126_8370;

    const COUPLING_SCALE_0106D508: u32 = 0x0106_d508;

    const EPSILON_010C9300: u32 = 0x010c_9300;

    const HALF_01016248: u32 = 0x0101_6248;

    const MIN_RADIUS_010959F4: u32 = 0x0109_59f4;

    const NEARLY_UNIT_010CC5D0: u32 = 0x010c_c5d0;

    const NEGATIVE_EPSILON_010C8440: u32 = 0x010c_8440;

    const NINE_TENTHS_0106B9E8: u32 = 0x0106_b9e8;

    const ONE_TENTH_0101FFA0: u32 = 0x0101_ffa0;

    const RECOVERY_LIMIT_011B6928: u32 = 0x011b_6928;

    const RECOVERY_SCALE_011B6924: u32 = 0x011b_6924;

    const SIGN_MASK_010C44D0: u32 = 0x010c_44d0;

    const THREE_01017718: u32 = 0x0101_7718;

    const UFLOAT8_TABLE_010C7948: u32 = 0x010c_7948;

    const ZERO_01011D78: u32 = 0x0101_1d78;

    const X_AXIS: Vec4 = [1.0, 0.0, 0.0, 0.0];

    const Y_AXIS: Vec4 = [0.0, 1.0, 0.0, 0.0];

    const Z_AXIS: Vec4 = [0.0, 0.0, 1.0, 0.0];

    fn atom(e: &mut Engine, points: &[(Vec4, Vec4)]) -> u32 {
        let atom = e.mem.alloc(0x200);
        e.mem.set_u16(atom + 4, points.len() as u16);
        e.mem.set_u16(atom + 6, points.len() as u16);
        e.mem.set_u8(atom + 0xa, 0x14);
        for (slot, (position, normal)) in points.iter().enumerate() {
            store_vec(e, atom + 0x30 + 0x20 * slot as u32, *position);
            store_vec(e, atom + 0x40 + 0x20 * slot as u32, *normal);
        }
        atom
    }

    fn map_constants(e: &mut Engine, axes: [Vec4; 3]) {
        let doubles: [(u32, u64); 5] = [
            (EPSILON_010C9300, 0x3e80_0000_0000_0000),
            (COUPLING_SCALE_0106D508, 0x3fef_ae14_8000_0000),
            (NEARLY_UNIT_010CC5D0, 0x3fef_ff2e_4000_0000),
            (ONE_TENTH_0101FFA0, 0x3fb9_9999_a000_0000),
            (NINE_TENTHS_0106B9E8, 0x3fec_cccc_c000_0000),
        ];
        for (address, bits) in doubles {
            e.mem.map(address, 8);
            e.mem.set_u64(address, bits);
        }
        let floats: [(u32, u32); 7] = [
            (NEGATIVE_EPSILON_010C8440, 0xb400_0000),
            (RECOVERY_SCALE_011B6924, 0x3f80_0000),
            (RECOVERY_LIMIT_011B6928, 0x3d4c_cccd),
            (ZERO_01011D78, 0),
            (THREE_01017718, 0x4040_0000),
            (HALF_01016248, 0x3f00_0000),
            (MIN_RADIUS_010959F4, 0x3586_37bd),
        ];
        for (address, bits) in floats {
            e.mem.map(address, 4);
            e.mem.set_u32(address, bits);
        }
        e.mem.map(UFLOAT8_TABLE_010C7948, 16);
        for (slot, bits) in [0, 0x3c23_d70a, 0x3ca3_d70a, 0x3cf5_c28f]
            .into_iter()
            .enumerate()
        {
            e.mem
                .set_u32(UFLOAT8_TABLE_010C7948 + 4 * slot as u32, bits);
        }
        for (address, lane) in [
            (ABS_MASK_01017D10, 0x7fff_ffff),
            (SIGN_MASK_010C44D0, 0x8000_0000),
        ] {
            e.mem.map(address, 16);
            for offset in [0, 4, 8, 12] {
                e.mem.set_u32(address + offset, lane);
            }
        }
        e.mem.map(AXIS_TABLE_01268370, 0x30);
        for (slot, axis) in axes.into_iter().enumerate() {
            store_vec(e, AXIS_TABLE_01268370 + 0x10 * slot as u32, axis);
        }
    }

    fn property(atom: u32, count: u32, slot: u32) -> u32 {
        atom + 0x30 + count * 0x20 + 0x14 * slot
    }

    fn query(e: &mut Engine) -> u32 {
        let query = e.mem.alloc(0x80);
        let (body_a, body_b) = (body(e), body(e));
        e.mem.set_f32(query + 0xc, 0.1);
        for offset in [0x18, 0x20, 0x24, 0x28] {
            e.mem.set_f32(query + offset, 1.0);
        }
        e.mem.set_u32(query + 0x30, body_a);
        e.mem.set_u32(query + 0x34, body_b);
        e.mem.set_u32(query + 0x60, 0x1234_5678);
        e.mem.set_u32(query + 0x6c, 3);
        e.mem.set_u32(query + 0x70, 4);
        query
    }

    fn body(e: &mut Engine) -> u32 {
        let body = e.mem.alloc(0x80);
        store_vec(e, body + 0x30, [1.0; 4]);
        store_vec(e, body + 0x50, X_AXIS);
        store_vec(e, body + 0x60, Y_AXIS);
        store_vec(e, body + 0x70, Z_AXIS);
        body
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn hk_simple_contact_constraint_data_build_jacobian() {
        Diff::new(entry!(
            0x00d7_2190,
            hkpsimplecontactconstraintinfo_link::hk_simple_contact_constraint_data_build_jacobian(
                Ptr, Ptr, u8, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_constants(e, [X_AXIS, Y_AXIS, Z_AXIS]);
            let query = query(e);
            let atom = atom(e, &[([1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.5])]);
            let props = property(atom, 1, 0);
            e.mem.set_f32(props + 0x10, 0.25);
            let schemas = e.mem.alloc(0x100);
            let cursor = e.mem.alloc(4);
            e.mem.set_u32(cursor, schemas);
            args![atom, query, 1u8 - case.word(0) as u8, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimpleworldraycaster_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleworldraycaster_link;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    fn ray_scene(e: &mut Engine, filter_answer: u8, shape_hit: u8) -> RayScene {
        let log: EventLog = Rc::new(RefCell::new(Vec::new()));
        let this = e.mem.alloc(0x40);

        e.put_vtable(0x0900_3300, &[0, 0x0900_3304]);
        let ray_filter = e.mem.alloc(0x10);
        e.mem.set_u32(ray_filter, 0x0900_3300);
        e.mem.set_u32(this + 8, ray_filter);
        let filter_log = Rc::clone(&log);
        e.register_double(0x0900_3304, move |e, a| {
            filter_log.borrow_mut().push(vec![4, a[0], a[2], a[3]]);
            e.mem.set_u8(a[1], filter_answer);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let shape = e.mem.alloc(0x10);
        let mut slots = vec![0u32; 9];
        slots[8] = 0x0900_3408;
        e.put_vtable(0x0900_3400, &slots);
        e.mem.set_u32(shape, 0x0900_3400);
        let shape_log = Rc::clone(&log);
        e.register_double(0x0900_3408, move |e, a| {
            shape_log.borrow_mut().push(vec![0x20, a[0], a[2], a[3]]);
            e.mem.set_u8(a[1], shape_hit);
            Ret::default()
        });

        let collidable = e.mem.alloc(0x40);
        e.mem.set_u32(collidable, shape);
        let transform = e.mem.alloc(0x40);
        e.mem.set_u32(collidable + 8, transform);
        store_vec(e, transform, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, transform + 0x10, [-1.0, 0.0, 0.0, 0.0]);
        store_vec(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, transform + 0x30, [1.0, 2.0, 3.0, 1.0]);
        let handle = collidable + 0x20;
        e.mem.set_i8(handle + 5, -0x20);

        let rays = e.mem.alloc(0x60);
        store_vec(e, rays + 0x30, [2.0, 2.0, 3.0, 0.0]);
        store_vec(e, rays + 0x40, [1.0, 5.0, 3.0, 0.0]);
        e.mem.set_u32(rays + 0x30 + 0x24, 0xf1f1);
        e.mem.set_u32(this + 4, rays);
        let output = e.mem.alloc(0x60);
        store_vec(e, output, [1.0, 0.0, 0.0, 0.0]);
        e.mem.set_f32(output + 0x10, 0.75);
        e.mem.set_u32(this + 0xc, output);
        RayScene { this, handle }
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    struct RayScene {
        this: u32,
        handle: u32,
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_simple_world_ray_caster_add_broad_phase_handle() {
        Diff::new(entry!(0x00cf_a890, hkpsimpleworldraycaster_link::hkp_simple_world_ray_caster_add_broad_phase_handle(Ptr, Ptr, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let scene = ray_scene(e, case.word(0) as u8, 1);
args![scene.this, scene.handle, 1u32].to_vec()
}).run().assert_same();
    }
}
mod hkpsimulation_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimulation_link;
    use engine_typed::havok::HAVOK;
    const FIRE_POST_SIMULATION_CALLBACK: u32 = 0x00d0_1380;

    const NO_SNAP_TIME: u32 = 0x0101_2054;

    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }

    fn simulation(e: &mut Engine, world: u32) -> u32 {
        let table = 0x0900_0f00;
        let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
        e.put_vtable(table, &slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 0xc, world);
        this
    }

    const SLOT_DOUBLES: u32 = 0x0900_1000;

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn hkp_simulation_advance_time() {
        Diff::new(entry!(0x00cf_8a40, hkpsimulation_link::hkp_simulation_advance_time(Ptr) -> u32))
            .goes_by_address(&[0x00cf_89c0, 0x00d0_1380])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                profile_stream(e);
                let world = e.mem.alloc(0x400);
                e.mem.set_u32(world + 0x168, 1);
                let this = simulation(e, world);
                e.set_global(NO_SNAP_TIME, (-1.0f32).to_bits());
                e.mem.set_f32(this + 0x18, 1.0);
                e.mem.set_f32(this + 0x20, -1.0);
                e.mem.set_f32(this + 0x24, 1e-4);
                e.mem.set_u32(this + 0x28, 3 - case.word(0));
                noop(e, FIRE_POST_SIMULATION_CALLBACK);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_constraint_query_in_set() {
        Diff::new(entry!(
            0x00cf_a6e0,
            hkpsimulation_link::hkp_constraint_query_in_set(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let room: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let stream = e.mem.alloc(0x200);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem
                .set_u32(stream + 0xc, stream + 0x20 + 0x10 + room * 12);
            e.set_global(PROFILE_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());

            let info = e.mem.alloc(0x130);
            for (offset, value) in [
                (0x10c, 2.0f32),
                (0x11c, 3.0),
                (0x110, 4.0),
                (0x120, 5.0),
                (8, 8.0),
                (0x54, 0.5),
                (0x5c, 0.25),
            ] {
                e.mem.set_f32(info + offset, value);
            }

            e.mem.set_u32(info + 4, 0x7f80_0001);
            e.mem.set_u32(info + 0x128, 0x7f80_0002);
            let step = e.mem.alloc(0x10);
            e.mem.set_u32(step + 8, 0x7f80_0003);
            e.mem.set_u32(step + 0xc, 0x1234_5678);
            let query = e.mem.alloc(0x70);
            for word in 0..0x1c {
                e.mem.set_u32(query + 4 * word, 0xdddd_dddd);
            }
            args![query, info, step, 0x55u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulation_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimulation_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const INTEGRATE_INTERNAL: u32 = 0x00cf_8da0;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn simulation(e: &mut Engine, world: u32) -> u32 {
        let table = 0x0900_0f00;
        let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
        e.put_vtable(table, &slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 0xc, world);
        this
    }

    fn words_at(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    const SLOT_DOUBLES: u32 = 0x0900_1000;

    #[test]
    fn hkp_simulation_integrate() {
        Diff::new(
            entry!(0x00cf_9340, hkpsimulation_query::hkp_simulation_integrate(Ptr, f32) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let (stage, _flag_after) = [(0u32, 0u8), (4, 1)][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            profile_stream(e);
            let world = e.mem.alloc(0x400);
            let this = simulation(e, world);
            let collision_input = e.mem.alloc(0x80);
            e.mem.set_u32(world + 0x78, collision_input);
            let object = e.mem.alloc(0x10);
            let object_table = 0x0900_2200;
            e.put_vtable(object_table, &[0, 0, 0, 0, 0x0900_2300]);
            e.mem.set_u32(object, object_table);
            e.mem.set_u32(world + 0x4c, object);
            let seen: EventLog = Rc::new(RefCell::new(Vec::new()));
            let slot_log = Rc::clone(&seen);
            e.register_double(0x0900_2300, move |e, a| {
                let mut entry = vec![a[0], a[1]];
                entry.extend(words_at(e, a[2], 4));
                slot_log.borrow_mut().push(entry);
                Ret::default()
            });
            let integrate_log = Rc::clone(&seen);
            e.register_double(INTEGRATE_INTERNAL, move |e, a| {
                let mut entry = vec![a[0]];
                entry.extend(words_at(e, a[1], 4));
                integrate_log.borrow_mut().push(entry);
                ret(stage)
            });
            e.mem.set_f32(this + 0x18, 1.0);
            e.mem.set_u8(this + 0x10, 1);
            args![this, 0.5f32 + case.word(0) as f32].to_vec()
        })
        .goes_by_address(&[0x00cf_8da0])
        .run()
        .assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::scalar_havok;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_get_shape_type_name() {
        Diff::new(entry!(0x00d4_64f0, scalar_havok::hk_get_shape_type_name(u32) -> u32))
            .family(&HAVOK)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|_, c| vec![c.word(0)])
            .run()
            .assert_same();
    }
}
mod hkpsimulation_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimulation_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const FIRE_POST_COLLIDE_CALLBACK: u32 = 0x00d0_14f0;

    const UPDATE_COLLISION_FILTER_ON_WORLD: u32 = 0x00c9_6ff0;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const SLOT_DOUBLES: u32 = 0x0900_1000;

    #[test]
    fn hkp_simulation_collide() {
        Diff::new(entry!(0x00cf_8bc0, hkpsimulation_scene::hkp_simulation_collide(Ptr) -> u32))
            .goes_by_address(&[0x00cf_8820, 0x00d0_14f0])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let stage = case.word(0);

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let stream = e.mem.alloc(0x80);
                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.set_global(PROFILE_SLOT, 3u32);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let world = e.mem.alloc(0x400);
                e.mem.set_u32(world + 0x180, 1);
                let table = 0x0900_0f00;
                let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
                e.put_vtable(table, &slots);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this, table);
                e.mem.set_u32(this + 0xc, world);
                e.mem.set_f32(this + 0x14, 1.0);
                e.mem.set_f32(this + 0x18, 2.0);
                e.mem.set_f32(this + 0x1c, 0.5);
                e.mem.set_u32(this + 0x28, stage);
                e.mem.set_u8(this + 0x10, 0);
                e.register_double(UPDATE_COLLISION_FILTER_ON_WORLD, |_, _| Ret::default());
                let events: EventLog = Rc::new(RefCell::new(Vec::new()));
                let slot_log = Rc::clone(&events);
                e.register_double(SLOT_DOUBLES + 0x34, move |e, a| {
                    let mut entry = vec![0x34];
                    entry.extend((0..4).map(|word| e.mem.u32(a[1] + 4 * word)));
                    slot_log.borrow_mut().push(entry);
                    Ret::default()
                });
                let callback_log = Rc::clone(&events);
                e.register_double(FIRE_POST_COLLIDE_CALLBACK, move |e, a| {
                    let mut entry = vec![a[0]];
                    entry.extend((0..4).map(|word| e.mem.u32(a[1] + 4 * word)));
                    callback_log.borrow_mut().push(entry);
                    Ret::default()
                });
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpshapephantom_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpshapephantom_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_PHANTOM_BP: u32 = 0x00cb_5b10;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const FIRE_PHANTOM_SHAPE_SET: u32 = 0x00d0_7bd0;

    const FIRE_WORLD_PHANTOM_SHAPE_SET: u32 = 0x00d0_08c0;

    const REMOVE_PHANTOM_BP: u32 = 0x00cb_5d00;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const WORLD_QUEUE_OPERATION: u32 = 0x00c9_1160;

    const WORLD_UNLOCK_FIRST: u32 = 0x00c9_1120;

    const WORLD_UNLOCK_SECOND: u32 = 0x00c9_1140;

    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn log_calls(e: &mut Engine, address: u32, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }

    fn shape_setting(e: &mut Engine) -> (u32, u32, CallLog) {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            WORLD_QUEUE_OPERATION,
            REMOVE_PHANTOM_BP,
            ADD_PHANTOM_BP,
            FIRE_WORLD_PHANTOM_SHAPE_SET,
            FIRE_PHANTOM_SHAPE_SET,
            WORLD_UNLOCK_FIRST,
            WORLD_UNLOCK_SECOND,
        ] {
            log_calls(e, address, &log);
        }
        let world = e.mem.alloc(0x100);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 8, world);
        e.mem.set_u32(this + 0x10, 0x4444);
        (this, world, log)
    }

    #[test]
    fn hkp_shape_phantom_set_shape() {
        Diff::new(
            entry!(0x00c9_e830, hkpshapephantom_sdk::hkp_shape_phantom_set_shape(Ptr, u32) -> bool),
        )
        .goes_by_address(&[
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            WORLD_QUEUE_OPERATION,
            REMOVE_PHANTOM_BP,
            ADD_PHANTOM_BP,
            FIRE_WORLD_PHANTOM_SHAPE_SET,
            FIRE_PHANTOM_SHAPE_SET,
            WORLD_UNLOCK_FIRST,
            WORLD_UNLOCK_SECOND,
        ])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            let (this, world, _log) = shape_setting(e);
            match case.word(0) {
                2 => {
                    e.mem.set_u32(world + 0x94, 0);
                    e.mem.set_u8(world + 0x9c, 0);
                    e.mem.set_u32(world + 0x8c, 1);
                    e.mem.set_u32(world + 0xa4, 1);
                    e.mem.set_u32(world + 0x90, 1);
                }
                3 => {
                    e.mem.set_u32(world + 0x94, 0);
                    e.mem.set_u8(world + 0x9c, 1);
                    e.mem.set_u32(world + 0x8c, 1);
                    e.mem.set_u32(world + 0xa4, 1);
                    e.mem.set_u32(world + 0x90, 1);
                }
                4 => {
                    e.mem.set_u32(world + 0x94, 0);
                    e.mem.set_u32(this + 0x10, 0);
                }
                5 => {
                    e.mem.set_u32(this + 8, 0);
                }
                _ => {
                    e.mem.set_u32(world + 0x94, 2);
                }
            }
            let seen = Rc::new(RefCell::new(Vec::new()));
            let seen_in_double = Rc::clone(&seen);
            e.register_double(WORLD_QUEUE_OPERATION, move |e, a| {
                seen_in_double.borrow_mut().push((
                    a[0],
                    e.mem.u8(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                ));
                Ret::default()
            });
            args![this, 0x5555u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimpleclosestcontactcollector_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleclosestcontactcollector_sdk;
    use engine_typed::havok::HAVOK;
    fn point(e: &mut Engine, distance_bits: u32) -> u32 {
        let point = e.mem.alloc(0x20);
        for lane in 0..8 {
            e.mem.set_u32(point + 4 * lane, 0x100 + lane);
        }
        e.mem.set_u32(point + 0x1c, distance_bits);
        point
    }

    #[test]
    fn hkp_simple_closest_contact_collector_add_cd_point() {
        Diff::new(entry!(
            0x00da_fc90,
            hkpsimpleclosestcontactcollector_sdk::hkp_simple_closest_contact_collector_add_cd_point(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let collector = e.mem.alloc(0x40);
            e.mem.set_f32(collector + 0x2c, -1.0);
            let point = point(
                e,
                if case.word(0) == 0 {
                    0x7f80_0001
                } else {
                    (-2f32).to_bits()
                },
            );
            args![collector, point].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimplecontactconstraintdata_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimplecontactconstraintdata_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BEGIN_CALLBACK_TYPE_17: u32 = 0x00d2_1f10;

    const BEGIN_CALLBACK_TYPE_18: u32 = 0x00d2_1e00;

    const BEGIN_CALLBACK_TYPE_1A: u32 = 0x00d2_1f50;

    const BEGIN_CALLBACK_TYPE_1C: u32 = 0x00d2_2160;

    const ALLOCATE_ATOM: u32 = 0x00d9_2510;

    const END_CALLBACK_TYPE_17: u32 = 0x00d2_1d10;

    const END_CALLBACK_TYPE_18: u32 = 0x00d2_1d00;

    const END_CALLBACK_TYPE_1A: u32 = 0x00d2_1fc0;

    const END_CALLBACK_TYPE_1C: u32 = 0x00d2_2260;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn log_calls(e: &mut Engine, address: u32, log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn chain(e: &mut Engine, types: &[u16]) -> (u32, Vec<u32>) {
        let this = e.mem.alloc(0x40);
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x24, owner);
        let atoms: Vec<u32> = types
            .iter()
            .map(|atom_type| {
                let atom = e.mem.alloc(0x20);
                e.mem.set_u16(atom, *atom_type);
                atom
            })
            .collect();
        for pair in atoms.windows(2) {
            e.mem.set_u32(pair[0] + 0x14, pair[1]);
        }
        e.mem.set_u32(owner + 0x10, atoms[0]);
        (this, atoms)
    }

    fn install_allocator(e: &mut Engine, log: &EventLog) -> u32 {
        let mut slots = vec![0u32; 8];
        slots[4] = FREE_DOUBLE;
        e.put_vtable(0x0900_0400, &slots);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, 0x0900_0400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(log);
        e.register_double(FREE_DOUBLE, move |_, a| {
            free_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }

    const FREE_DOUBLE: u32 = 0x0900_0051;

    #[test]
    fn hkp_simple_contact_constraint_data_collision_response_begin_callback() {
        Diff::new(entry!(0x00d9_2830, hkpsimplecontactconstraintdata_sdk::hkp_simple_contact_constraint_data_collision_response_begin_callback(Ptr, u32, u32, u32, u32, u32))).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let log = new_log();
        for address in [
            BEGIN_CALLBACK_TYPE_17,
            BEGIN_CALLBACK_TYPE_18,
            BEGIN_CALLBACK_TYPE_1A,
            BEGIN_CALLBACK_TYPE_1C,
        ] {
            log_calls(e, address, &log);
        }
        let (this, _atoms) = chain(e, &[if case.word(0)==0 {0x1c}else{0x18}, 0x19, 0x18, 0x1b, 0x17, 0x1a, 0x16]);
args![this, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constructor_allocates_the_atom_and_sizes_it_from_the_bodies() {
        Diff::new(entry!(0x00d9_2f20, hkpsimplecontactconstraintdata_sdk::the_constructor_allocates_the_atom_and_sizes_it_from_the_bodies(Ptr, u32, u32, u32) -> Ptr)).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let log = new_log();
        let atom = e.mem.alloc(0x40);
        e.mem.set_u16(atom + 2, 0x222);
        e.mem.set_u32(atom + 0x2c, 0xffff_ffff);
        let allocate_log = Rc::clone(&log);
        e.register_double(ALLOCATE_ATOM, move |_, a| {
            allocate_log.borrow_mut().push(a.to_vec());
            Ret {
                eax: atom,
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x40);
        let body_a = e.mem.alloc(0x100);
        let body_b = e.mem.alloc(0x100);
        e.mem.set_u8(body_a + 0xd1, 3);
        e.mem.set_u8(body_b + 0xd1, 5+case.word(0) as u8);
args![this, 0x7000u32, body_a, body_b].to_vec()
}).goes_by_address(&[0x00d9_2510])
.run().assert_same();
    }

    #[test]
    fn hkp_simple_contact_constraint_data_collision_response_end_callback() {
        Diff::new(entry!(0x00d9_2fd0, hkpsimplecontactconstraintdata_sdk::hkp_simple_contact_constraint_data_collision_response_end_callback(Ptr, u32, f32, u32, u32, u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let log = new_log();
        install_allocator(e, &log);
        for address in [
            END_CALLBACK_TYPE_17,
            END_CALLBACK_TYPE_18,
            END_CALLBACK_TYPE_1A,
            END_CALLBACK_TYPE_1C,
        ] {
            log_calls(e, address, &log);
        }
        let (this, _atoms) = chain(e, &[0x1c, 0x19, 0x18, 0x17, 0x1a, 0x10]);
        let signalling = if case.word(0)==0 {f32::from_bits(0x7f80_0001)}else{0.25};
args![this, 1u32, signalling, 3u32, 4u32, 5u32, 6u32].to_vec()
}).run().assert_same();
    }
}
mod hkpsimplemeshshape_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimplemeshshape_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn setup(e: &mut Engine) -> (u32, u32, EventLog) {
        let log: EventLog = Rc::new(RefCell::new(Vec::new()));
        let mut slots = vec![0u32; 8];
        slots[5] = REPORT_DOUBLE;
        e.put_vtable(COLLECTOR_VTABLE, &slots);
        let report_log = Rc::clone(&log);
        e.register_double(REPORT_DOUBLE, move |_, a| {
            let mut entry = vec![0x14];
            entry.extend_from_slice(a);
            report_log.borrow_mut().push(entry);
            Ret::default()
        });
        e.map(0x0126_8000, 0x1000);
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(4);
        let table = e.mem.alloc(0x30);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, table);
        e.mem.set_u32(table + 0x2c, 0x0900_002c);
        e.register_double(0x00fd_f044, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_002c, |_, a| Ret {
            eax: 0x100 + a[2],
            ..Ret::default()
        });
        let collector = e.mem.alloc(0x40);
        e.mem.set_u32(collector, COLLECTOR_VTABLE);
        let mesh = e.mem.alloc(0x60);
        for (data_at, data, size, capacity) in [
            (0x18u32, 0x5000u32, 3u32, 0x4000_0004u32),
            (0x24, 0x6000, 2, 8),
            (0x30, 0x7000, 5, 0x4000_0009),
        ] {
            e.mem.set_u32(mesh + data_at, data);
            e.mem.set_u32(mesh + data_at + 4, size);
            e.mem.set_u32(mesh + data_at + 8, capacity);
        }
        (mesh, collector, log)
    }

    const COLLECTOR_VTABLE: u32 = 0x0900_3000;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const REPORT_DOUBLE: u32 = 0x0900_0014;

    #[test]
    fn hkp_simple_mesh_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00e3_c4e0,
            hkpsimplemeshshape_sdk::hkp_simple_mesh_shape_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let (mesh, collector, _log) = setup(e);
            args![mesh, collector, case.word(0)].to_vec()
        })
        .family(&engine_typed::havok::HAVOK)
        .run()
        .assert_same();
    }
}
mod hkpsimpleshapephantom_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleshapephantom_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIRE_COLLIDABLE_REMOVED: u32 = 0x00ca_9520;

    const FIRE_COLLIDABLE_ADDED: u32 = 0x00ca_94c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }

    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn install_allocator(e: &mut Engine, log: &EventLog) -> u32 {
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, ALLOCATE_SLOT, 0, CHUNK_SLOT, FREE_SLOT],
        );
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocate_log = Rc::clone(log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            allocate_log.borrow_mut().push(vec![4, a[1]]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let chunk_log = Rc::clone(log);
        e.register_double(CHUNK_SLOT, move |e, a| {
            let requested = e.mem.u32(a[1]);
            chunk_log.borrow_mut().push(vec![0xc, requested]);
            e.mem.set_u32(a[1], requested + 8);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        let free_log = Rc::clone(log);
        e.register_double(FREE_SLOT, move |_, a| {
            free_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0504;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0500;

    const CHUNK_SLOT: u32 = 0x0900_050c;

    const FREE_SLOT: u32 = 0x0900_0510;

    #[test]
    fn hkp_simple_shape_phantom_is_overlapping_collidable_added() {
        Diff::new(entry!(0x00d1_f230, hkpsimpleshapephantom_sdk::hkp_simple_shape_phantom_is_overlapping_collidable_added(Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x180);
        let array = pointer_array(e, &[0x100, 0x200, 0x300]);
        e.mem.set_u32(this + 0x160, array);
        e.mem.set_u32(this + 0x164, 3);
        let result = e.mem.alloc(0x10);
args![this, result, 0x300u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_remove_overlapping_collidable() {
        Diff::new(entry!(
            0x00d1_f5a0,
            hkpsimpleshapephantom_sdk::hkp_simple_shape_phantom_remove_overlapping_collidable(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let listener_vtable = e.mem.alloc(0x10);
            e.mem.set_u32(listener_vtable + 4, 0x0900_0520);
            let listener = e.mem.alloc(0x10);
            e.mem.set_u32(listener, listener_vtable);
            let listeners = pointer_array(e, &[listener]);
            e.register_double(0x0900_0520, |_, _| Ret::default());
            let this = e.mem.alloc(0x180);
            e.mem.set_u32(this + 0x8c, listeners);
            e.mem.set_u32(this + 0x90, 1);
            let collidables: Vec<u32> = (0..4)
                .map(|_| {
                    let collidable = e.mem.alloc(0x10);
                    e.mem.set_u32(collidable, 0x7000);
                    collidable
                })
                .collect();
            let array = pointer_array(e, &collidables[..3]);
            e.mem.set_u32(this + 0x160, array);
            let size = if case.word(0) == 1 { 2 } else { 3 };
            e.mem.set_u32(this + 0x164, size);

            let blank = e.mem.alloc(0x10);
            let target = match case.word(0) {
                2 => collidables[3],
                3 => collidables[1],
                4 => collidables[2],
                _ => blank,
            };
            args![this, target].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_add_overlapping_collidable() {
        Diff::new(entry!(
            0x00d1_f690,
            hkpsimpleshapephantom_sdk::hkp_simple_shape_phantom_add_overlapping_collidable(
                Ptr, u32
            )
        ))
        .goes_by_address(&[FIRE_COLLIDABLE_ADDED, MEMORY_ROUTER, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let _allocator = install_allocator(e, &log);
            e.register_double(0x00c9_0940, |e, a| {
                let array = a[1];
                let elem = a[2];
                let size = e.mem.u32(array + 4);
                let new_cap = (size * 2).max(4);
                let fresh = e.mem.alloc(new_cap * elem);
                let old = e.mem.u32(array);
                for offset in 0..size * elem {
                    let byte = e.mem.u8(old + offset);
                    e.mem.set_u8(fresh + offset, byte);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, new_cap);
                Ret::default()
            });
            let veto = u32::from(case.word(0) < 3);
            e.register_double(FIRE_COLLIDABLE_ADDED, move |_, _| Ret {
                eax: veto,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x180);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x160, data);
            let size = match case.word(0) {
                3 => 1,
                4 => 2,
                _ => 0,
            };
            e.mem.set_u32(this + 0x164, size);
            e.mem.set_u32(this + 0x168, 0x4000_0002);
            let collidable = e.mem.alloc(0x10);
            e.mem.set_u32(collidable, 0x7000 + case.word(0));
            let blank = e.mem.alloc(0x10);
            let target = if case.word(0) >= 2 { collidable } else { blank };
            args![this, target].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimpleconstraintutil_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleconstraintutil_service;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const FLYING_COLORS_FLAG: u32 = 0x0126_a42c;

    const KEEP_XYZ_MASK: u32 = 0x010c_bfc0;

    const X87_SQRT: u32 = 0x00ec_6040;

    const ZERO: Vec4 = [0.0; 4];

    fn collide_scene(
        e: &mut Engine,
        first_linear: Vec4,
        second_linear: Vec4,
        parameters: [f32; 6],
    ) -> (u32, u32, u32, u32) {
        e.mem.set_u8(FLYING_COLORS_FLAG, 1);
        e.register_double(X87_SQRT, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
            Ret {
                st0: value.sqrt(),
                ..Ret::default()
            }
        });
        let info = e.mem.alloc(0x200);
        store_vec(e, info + 0x100, ROW_X);
        store_vec(e, info + 0x110, ROW_Y);
        store_vec(e, info + 0x120, ROW_Z);
        store_vec(e, info + 0x160, ROW_X);
        store_vec(e, info + 0x170, ROW_Y);
        store_vec(e, info + 0x180, ROW_Z);

        store_vec(e, info + 0x130, [1.0, 0.0, 0.0, 1.0]);
        store_vec(e, info + 0x140, [0.0, 1.0, 0.0, 1.0]);
        store_vec(e, info + 0x150, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, info + 0x60, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, info + 0xe0, [0.0, 0.0, 0.0, 1.0]);
        let params = e.mem.alloc(0x20);
        for (index, value) in parameters.into_iter().enumerate() {
            e.mem.set_f32(params + 4 * index as u32, value);
        }
        e.mem.set_u8(params + 0x18, 0xaa);
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x20);
        store_vec(e, first, first_linear);
        store_vec(e, second, second_linear);
        (info, params, first, second)
    }

    const ROW_X: Vec4 = [1.0, 0.0, 0.0, 0.0];

    const ROW_Y: Vec4 = [0.0, 1.0, 0.0, 0.0];

    const ROW_Z: Vec4 = [0.0, 0.0, 1.0, 0.0];

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_simple_constraint_util_collide() {
        Diff::new(entry!(0x00df_5f80, hkpsimpleconstraintutil_service::hk_simple_constraint_util_collide(u32, u32, u32, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(KEEP_XYZ_MASK + 4 * lane, 0xffff_ffff);
        }
        e.mem.set_u32(KEEP_XYZ_MASK + 12, 0);

        let (info, params, first, second) = collide_scene(
            e,
            [5.0, 1.0, 2.0, 0.0],
            ZERO,
            [2.0, 0.5+case.word(0) as f32, 10.0, 3.0, 2.0, 1.0],
        );
args![info, params, first, second].to_vec()
}).run().assert_same();
    }
}
mod hkpsimplecontactconstraintdata_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimplecontactconstraintdata_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EXPAND_ONE: u32 = 0x00d9_2690;

    const OWNER_ADD_CONSTRAINT_INFO: u32 = 0x00cb_74d0;

    const UPDATE_FATHER_OF_MOVED_ATOM: u32 = 0x00d2_75a0;

    type Seen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn hkp_simple_contact_constraint_data_allocate_contact_point() {
        Diff::new(entry!(0x00d9_2df0, hkpsimplecontactconstraintdata_service::hkp_simple_contact_constraint_data_allocate_contact_point(Ptr, Ptr, Ptr, Ptr) -> i32)).goes_by_address(&[0x00d9_2690, 0x00cb_74d0,0x00d9_3140]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{

        let count = case.word(0) as u16;

        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let data = e.mem.alloc(0x40);
        let atom = e.mem.alloc(0x400);
        e.mem.set_u16(atom + 2, 0x300);
        e.mem.set_u16(atom + 4, count);
        e.mem.set_u16(atom + 6, 4);
        e.mem.set_u8(atom + 0xa, 0x10);
        e.mem.set_u32(data + 0x28, atom);
        e.mem.set_u32(data + 0x24, 0x7777);
        let table = e.mem.alloc(8);
        e.mem.set_u8(table, 0);
        e.mem.set_u8(table + 1, 0xff);
        e.mem.set_u32(data + 0xc, table);
        e.mem.set_u32(data + 0x10, 2);
        e.mem.set_u32(data + 0x14, 8);
        let log = Rc::clone(&seen);
        e.register_double(EXPAND_ONE, move |_, a| {
            log.borrow_mut().push((EXPAND_ONE, a.to_vec()));
            a[0].into_ret()
        });
        for address in [OWNER_ADD_CONSTRAINT_INFO, UPDATE_FATHER_OF_MOVED_ATOM] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |e, a| {
                let mut words = a.to_vec();
                if address == OWNER_ADD_CONSTRAINT_INFO {
                    words.extend((0..4).map(|i| e.mem.u32(a[2] + 4 * i)));
                }
                log.borrow_mut().push((address, words));
                Ret::default()
            });
        }
        let ( _seen, data, _atom) = (seen, data, atom);
        let outputs = e.mem.alloc(8);
args![data, 0x5000u32, outputs, outputs + 4].to_vec()
}).run().assert_same();
    }
}
mod hkpsimpleshapephantom_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleshapephantom_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }

    const COPY_PROPERTIES: u32 = 0x00ca_92a0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SHAPE_PHANTOM_CONSTRUCT: u32 = 0x00c9_ea40;

    fn install_allocator(e: &mut Engine, log: &EventLog) -> u32 {
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, ALLOCATE_SLOT, 0, CHUNK_SLOT, FREE_SLOT],
        );
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocate_log = Rc::clone(log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            allocate_log.borrow_mut().push(vec![4, a[1]]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let chunk_log = Rc::clone(log);
        e.register_double(CHUNK_SLOT, move |e, a| {
            let requested = e.mem.u32(a[1]);
            chunk_log.borrow_mut().push(vec![0xc, requested]);
            e.mem.set_u32(a[1], requested + 8);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        let free_log = Rc::clone(log);
        e.register_double(FREE_SLOT, move |_, a| {
            free_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0504;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0500;

    const CHUNK_SLOT: u32 = 0x0900_050c;

    const FREE_SLOT: u32 = 0x0900_0510;

    #[test]
    fn hkp_simple_shape_phantom_clone() {
        Diff::new(entry!(0x00d1_f7e0, hkpsimpleshapephantom_service::hkp_simple_shape_phantom_clone(Ptr) -> Ptr)).goes_by_address(&[0x00ca_92a0, 0x00c8_5750,0x00d1_f730]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = new_log();
        install_allocator(e, &log);
        log_calls(e, COPY_PROPERTIES, &log, 0);


        let spare = e.mem.alloc(0x20);
        let construct_log = Rc::clone(&log);
        e.register_double(SHAPE_PHANTOM_CONSTRUCT, move |e, a| {
            construct_log
                .borrow_mut()
                .push(vec![SHAPE_PHANTOM_CONSTRUCT, a[0], a[1], a[2]]);
            e.mem.set_u32(a[0] + 0x94, 0x8000_0000);
            e.mem.set_u32(a[0] + 0x98, spare);
            e.mem.set_u32(a[0] + 0xa0, 0x4000_0008);
            Ret::default()
        });
        let this = e.mem.alloc(0x180);
        e.mem.set_u32(this + 0x10, 0xabc0);
        e.mem.set_u32(this + 0x2c, 0x1234);
        let first = pointer_array(e, &[0x11, 0x22]);
        e.mem.set_u32(this + 0x8c, first);
        e.mem.set_u32(this + 0x90, 2);
        let second = pointer_array(e, &[0x33]);
        e.mem.set_u32(this + 0x98, second);
        e.mem.set_u32(this + 0x9c, case.word(0));
args![this].to_vec()
}).run().assert_same();
    }
}
mod hkpsimpleworldraycaster_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleworldraycaster_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn broad_phase(e: &mut Engine, log: &EventLog, scratch_size: u32) -> u32 {
        let table = 0x0900_3000;
        e.put_vtable(
            table,
            &(0..0x1c)
                .map(|slot| 0x0900_3100 + 4 * slot)
                .collect::<Vec<u32>>(),
        );
        for slot in [0x5cu32, 0x60, 0x68] {
            let slot_log = Rc::clone(log);
            e.register_double(0x0900_3100 + slot, move |e, a| {
                let mut entry = vec![slot];
                entry.extend_from_slice(a);
                if slot == 0x5c {
                    entry.extend((0..8).map(|word| e.mem.u32(a[1] + 4 * word)));
                }
                if slot == 0x68 {
                    entry.extend(load_bits(e, a[1]));
                    entry.extend(load_bits(e, a[1] + 0x10));
                }
                slot_log.borrow_mut().push(entry);
                Ret {
                    eax: scratch_size,
                    ..Ret::default()
                }
            });
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, table);
        object
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_simple_world_ray_caster_cast_ray_group() {
        Diff::new(entry!(
            0x00cf_ac20,
            hkpsimpleworldraycaster_service::hkp_simple_world_ray_caster_cast_ray_group(
                Ptr, Ptr, Ptr, i32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cf_ab30])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = profile_stream(e);
            let log: EventLog = Rc::new(RefCell::new(Vec::new()));

            let broad = broad_phase(e, &log, 100);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, 0x7000);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x40);
            let rays = e.mem.alloc(0x30 * 3);
            let ends = [
                ([1.0, 5.0, 0.0, 0.0], [2.0, -1.0, 3.0, 0.0]),
                ([-4.0, 0.0, 1.0, 0.0], [0.0, 9.0, 2.0, 0.0]),
                ([0.5, 0.5, -7.0, 0.0], [1.0, 1.0, 8.0, 0.0]),
            ];
            for (index, (start, end)) in ends.into_iter().enumerate() {
                store_vec(e, rays + 0x30 * index as u32, start);
                store_vec(e, rays + 0x30 * index as u32 + 0x10, end);
            }
            let outputs = e.mem.alloc(0x60 * 3);
            args![
                this,
                broad,
                rays,
                3i32 - case.word(0) as i32,
                0x6000u32,
                outputs
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulation_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimulation_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BACK_STEP_MOTION_STATE: u32 = 0x00cf_1b10;

    const COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE: u32 = 0x00cf_9c60;

    const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;

    const RIGID_MOTION_UTIL_STEP: u32 = 0x00d2_8680;

    const WORLD_GET_CURRENT_PSI_TIME: u32 = 0x00c9_1030;

    const WORLD_GET_CURRENT_TIME: u32 = 0x00c9_1020;

    const WORLD_UNLOCK_FIRST: u32 = 0x00c9_1120;

    const WORLD_UNLOCK_SECOND: u32 = 0x00c9_1140;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn reintegrate_doubles(e: &mut Engine) {
        e.register_double(WORLD_GET_CURRENT_TIME, |_, _| Ret {
            st0: 1.0,
            ..Ret::default()
        });
        e.register_double(WORLD_GET_CURRENT_PSI_TIME, |_, _| Ret {
            st0: 2.0,
            ..Ret::default()
        });
        noop(e, BACK_STEP_MOTION_STATE);
        noop(e, COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE);
        noop(e, ENTITY_BATCH_RECALC_AABB);
        noop(e, COLLIDE_ROUTINE);
        unlock_doubles(e);
    }

    fn simulation(e: &mut Engine, world: u32) -> u32 {
        let table = 0x0900_0f00;
        let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
        e.put_vtable(table, &slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 0xc, world);
        this
    }

    fn words_at(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    const COLLIDE_ROUTINE: u32 = 0x00cf_9480;

    const SLOT_DOUBLES: u32 = 0x0900_1000;

    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }

    fn unlock_doubles(e: &mut Engine) {
        noop(e, WORLD_UNLOCK_FIRST);
        noop(e, WORLD_UNLOCK_SECOND);
    }

    const COLLISION_INPUT_PREPARE_COPY: u32 = 0x00cf_a7d0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    #[test]
    fn hkp_simulation_reintegrate_and_recollide_entities() {
        Diff::new(entry!(
            0x00cf_a470,
            hkpsimulation_service::hkp_simulation_reintegrate_and_recollide_entities(
                Ptr, u32, i32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00d2_8680,
            0x00d1_a330,
            0x00cf_9c60,
            0x00c9_1020,
            0x00c9_1030,
            0x00cf_a400,
            0x00c9_1120,
            0x00c9_1140,
            0x00cf_1b10,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x400);
            let collision_input = e.mem.alloc(0x80);
            e.mem.set_u32(world + 0x78, collision_input);
            let this = simulation(e, world);
            reintegrate_doubles(e);
            let motion_steps: EventLog = Rc::new(RefCell::new(Vec::new()));
            let motion_log = Rc::clone(&motion_steps);
            e.register_double(RIGID_MOTION_UTIL_STEP, move |e, a| {
                let mut entry = a[1..].to_vec();
                entry.extend(words_at(e, a[0], 4));
                motion_log.borrow_mut().push(entry);
                Ret::default()
            });

            let entity_array = e.mem.alloc(0x10);
            let entities: Vec<u32> = (0..2).map(|_| e.mem.alloc(0x200)).collect();
            e.mem.set_u8(entities[0] + 0xe8, 5);
            e.mem.set_u32(entity_array, entities[0]);
            e.mem.set_u32(entity_array + 4, entities[1]);

            e.mem.set_u32(world + 0x8c, 1);
            e.mem.set_u32(world + 0xa4, 1);
            e.mem.set_u32(world + 0x90, 1);
            args![this, entity_array, 2i32 - case.word(0) as i32, world, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simulation_collide_entities_discrete() {
        Diff::new(entry!(
            0x00cf_a5f0,
            hkpsimulation_service::hkp_simulation_collide_entities_discrete(
                Ptr, u32, i32, u32, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00cf_9c60, 0x00cf_a7d0, 0x00cf_a400, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x400);
            let collision_input = e.mem.alloc(0x80);
            for word in 0..0x14u32 {
                e.mem.set_u32(collision_input + 4 * word, 0x1000 + word);
            }
            e.mem.set_u32(world + 0x78, collision_input);
            let this = simulation(e, world);
            let block = 0x0123_4000u32;
            e.register_double(COLLISION_INPUT_PREPARE_COPY, move |e, a| {
                e.mem.set_u32(a[0] + 0x64, block);
                Ret::default()
            });
            noop(e, COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE);
            unlock_doubles(e);
            let seen: EventLog = Rc::new(RefCell::new(Vec::new()));
            let seen_log = Rc::clone(&seen);
            e.register_double(COLLIDE_ROUTINE, move |e, a| {
                let mut entry = a.to_vec();
                entry.push(e.mem.u32(a[3] + 0x4c));
                entry.extend(words_at(e, a[3] + 0x50, 4));
                entry.push(e.mem.u32(a[3] + 0x64));
                seen_log.borrow_mut().push(entry);
                Ret::default()
            });
            let freed: EventLog = Rc::new(RefCell::new(Vec::new()));
            let free_log = Rc::clone(&freed);
            let free_slot = 0x0900_2400;
            e.register_double(free_slot, move |_, a| {
                free_log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let allocator_table = 0x0900_2500;
            e.put_vtable(allocator_table, &[0, 0, free_slot]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, allocator_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            let step = e.mem.alloc(0x10);
            for (word, value) in [1.0f32, 2.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem.set_f32(step + 4 * word as u32, value);
            }
            args![
                this,
                0x500u32,
                4i32 - case.word(0) as i32,
                world,
                step,
                9u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulation_simulation_steps {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimulation_simulation_steps;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const APPLY_FORCES_AND_STEP: u32 = 0x00d2_8a30;

    const CHECK_MEMORY_FOR_INTEGRATION: u32 = 0x00d0_1bc0;

    const CLEANUP_DIRTY_ISLANDS: u32 = 0x00cb_55d0;

    const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;

    const FIRE_ISLAND_POST_INTEGRATE: u32 = 0x00d0_15a0;

    const FIRE_WORLD_POST_INTEGRATE: u32 = 0x00d0_1440;

    const GET_MEM_USAGE_FOR_INTEGRATION: u32 = 0x00c9_2b50;

    const MARK_ISLAND_INACTIVE: u32 = 0x00cb_5420;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SOLVER_SETUP_SOLVE: u32 = 0x00d8_8b50;

    const SOLVE_UPLOAD: u32 = 0x00d8_92d0;

    const WORLD_GET_MEMORY_WATCH_DOG: u32 = 0x00c9_3570;

    const WORLD_UNLOCK_FIRST: u32 = 0x00c9_1120;

    const WORLD_UNLOCK_SECOND: u32 = 0x00c9_1140;

    const GUARD_SLOTS: u32 = 0x0900_3000;

    fn object(e: &mut Engine, slots: u32, size: u32) -> u32 {
        let table = e.mem.alloc(0x40);
        let entries: Vec<u32> = (0..16).map(|slot| slots + 4 * slot).collect();
        e.put_vtable(table, &entries);
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    const DISPATCHER_ADD_PAIRS: u32 = 0x00cf_7080;

    const DISPATCHER_REMOVE_DUPLICATES: u32 = 0x00cf_7130;

    const DISPATCHER_REMOVE_PAIRS: u32 = 0x00cf_70f0;

    const SET_OUT_OF_MEMORY_STATE: u32 = 0x00d8_8040;

    const ALLOCATOR_SLOTS: u32 = 0x0900_2000;

    const BROAD_PHASE_SLOTS: u32 = 0x0900_1000;

    fn entities(e: &mut Engine) -> (u32, [u32; 2]) {
        let list = e.mem.alloc(8);
        let mut bodies = [0; 2];
        for (index, body) in bodies.iter_mut().enumerate() {
            *body = e.mem.alloc(0x60);
            for word in 0..8u32 {
                let value = 0x100 * (index as u32 + 1) + word;
                e.mem.set_u32(*body + 0x30 + 4 * word, value);
            }
            e.mem.set_u32(list + 4 * index as u32, *body);
        }
        e.mem.set_u32(bodies[0] + 0x30, 0x500);
        (list, bodies)
    }

    #[test]
    fn hkp_simulation_integrate_internal() {
        Diff::new(entry!(0x00cf_8da0, hkpsimulation_simulation_steps::hkp_simulation_integrate_internal(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let stream = e.mem.alloc(0x200);
                e.mem.set_u32(stream + 4, stream + 0x20);
                e.mem.set_u32(stream + 0xc, stream + 0x20);
                e.set_global(PROFILE_SLOT, 3u32);
                e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
                let enough = case.word(0);
                let watchdog = 0u32;
                let guard = object(e, GUARD_SLOTS, 0x10);
                e.register_double(GUARD_SLOTS + 0x20, move |_, _| Ret {
                    eax: enough,
                    ..Ret::default()
                });
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x18, guard);
                e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
                e.register_double(GET_MEM_USAGE_FOR_INTEGRATION, {
                    move |e, a| {
                        e.mem.set_u32(a[1], 0x999);
                        Ret::default()
                    }
                });
                e.register_double(WORLD_GET_MEMORY_WATCH_DOG, move |_, _| Ret {
                    eax: watchdog,
                    ..Ret::default()
                });
                e.register_double(APPLY_FORCES_AND_STEP, move |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });
                e.register_double(SOLVER_SETUP_SOLVE, move |_, _| Ret {
                    eax: 6,
                    ..Ret::default()
                });
                for address in [
                    SOLVE_UPLOAD,
                    CLEANUP_DIRTY_ISLANDS,
                    CHECK_MEMORY_FOR_INTEGRATION,
                    ENTITY_BATCH_RECALC_AABB,
                    MARK_ISLAND_INACTIVE,
                    FIRE_ISLAND_POST_INTEGRATE,
                    FIRE_WORLD_POST_INTEGRATE,
                    WORLD_UNLOCK_FIRST,
                    WORLD_UNLOCK_SECOND,
                ] {
                    e.register_double(address, move |_, _| Ret {
                        eax: 0,
                        ..Ret::default()
                    });
                }
                let world = e.mem.alloc(0x400);
                for (lane, value) in [1.0f32, -2.0, 4.0, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(world + 0x10 + 4 * lane as u32, value);
                }
                e.mem.set_f32(world + 0x300, 3.0);
                e.mem.set_i32(world + 0x2f4, 5);
                e.mem.set_u32(world + 0x1b8, 0x1b8);
                e.mem.set_u32(world + 0x78, 0x7878);
                e.mem.set_u32(world + 0x94, 1);
                e.mem.set_u32(world + 0x98, 7);
                e.mem.set_u32(world + 0x18c, 1);
                e.mem.set_u32(world + 0x174, 1);
                e.mem.set_u8(world + 0xd5, 1);
                e.mem.set_u8(world + 0x305, 0);
                e.mem.set_u8(world + 0x306, 1);
                e.mem.set_u8(world + 0x307, 3);
                let list = e.mem.alloc(8);
                let mut islands = [0; 2];
                for (index, island) in islands.iter_mut().enumerate() {
                    *island = e.mem.alloc(0x6c);
                    e.mem.set_u32(*island + 0xc, index as u32);
                    e.mem.set_u32(*island + 0x18, world);
                    e.mem.set_u32(*island + 0x48, 0x4800 + index as u32);
                    e.mem.set_u32(*island + 0x4c, 3 + index as u32);
                    e.mem.set_u8(*island + 0x26, 4);
                    e.mem.set_u32(list + 4 * index as u32, *island);
                }
                e.mem.set_u32(world + 0x28, list);
                e.mem.set_u32(world + 0x2c, 2);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0xc, world);
                let step = e.mem.alloc(0x10);
                for (word, value) in [1.0f32, 1.5, 0.5, 2.0].into_iter().enumerate() {
                    e.mem.set_f32(step + 4 * word as u32, value);
                }

                args![this, step].to_vec()
            })
            .goes_by_address(&[0x00cb_55d0, 0x00c9_3570, 0x00d8_8b50, 0x00d8_92d0,0x00c9_2b50,0x00c8_5750,0x00cf_8b00,0x00cf_a6e0,0x00cb_5420,0x00d0_15a0,0x00d2_8a30,0x00d1_a330,0x00d0_1440]).run()
            .assert_same();
    }

    #[test]
    fn hkp_simulation_collide_entities_broad_phase_discrete() {
        Diff::new(entry!(
            0x00cf_9c60,
            hkpsimulation_simulation_steps::hkp_simulation_collide_entities_broad_phase_discrete(
                u32, i32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let stream = e.mem.alloc(0x200);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.set_global(PROFILE_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            let available = 1u32;
            let new_pairs = 2u32 - case.word(0);
            let removed_pairs = 1u32;
            let allocator = object(e, ALLOCATOR_SLOTS, 0x10);
            e.register_double(ALLOCATOR_SLOTS + 0x24, move |_, _| Ret {
                eax: available,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR_SLOTS + 0x10, move |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let router = e.mem.alloc(0x20);
            let top = e.mem.alloc(0x1000);
            e.mem.set_u32(router, top);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let owned = e.mem.alloc(0x40);
            let broad_phase = object(e, BROAD_PHASE_SLOTS, 0x10);
            e.register_double(BROAD_PHASE_SLOTS + 0x2c, {
                move |e, a| {
                    e.mem.set_u32(a[4] + 4, new_pairs);
                    e.mem.set_u32(a[5] + 4, removed_pairs);
                    e.mem.set_u32(a[5], owned);
                    e.mem.set_u32(a[5] + 8, 8);
                    Ret::default()
                }
            });
            let world = e.mem.alloc(0x400);
            e.mem.set_u32(world + 0x33c, 4);
            e.mem.set_u32(world + 0x58, broad_phase);
            e.mem.set_u32(world + 0x64, 0x6464);
            e.mem.set_u32(world + 0x78, 0x7878);
            e.mem.set_u32(world + 0x7c, 0x7c00);
            for address in [
                ENTITY_BATCH_RECALC_AABB,
                DISPATCHER_REMOVE_DUPLICATES,
                DISPATCHER_REMOVE_PAIRS,
                DISPATCHER_ADD_PAIRS,
                SET_OUT_OF_MEMORY_STATE,
            ] {
                e.register_double(address, move |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
            }
            let (list, _) = entities(e);
            args![list, 2u32, world].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00d1_a330,
            0x00cf_7130,
            0x00cf_70f0,
            0x00cf_7080,
        ])
        .run()
        .assert_same();
    }
}
mod hkpsimpleshapephantom_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleshapephantom_state;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const CAST_RECORD_EPSILON: u32 = 0x0104_da4c;

    const TOLERANCE_SCALE: u32 = 0x0101_1588;

    const FUNCTIONS: u32 = 0x0900_4000;

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn phantom_scene(e: &mut Engine, log: &EventLog) -> (u32, u32, u32, [u32; 2]) {
        e.set_global(TOLERANCE_SCALE, 0.5f64);
        e.set_global(CAST_RECORD_EPSILON, 1.0e-7f32);
        let this = e.mem.alloc(0x180);
        let world = e.mem.alloc(0x100);
        let collision_input = e.mem.alloc(0x80);
        let dispatcher = e.mem.alloc(0xa00);
        e.mem.set_u32(this + 8, world);
        e.mem.set_u32(world + 0x78, collision_input);
        e.mem.set_u32(world + 0x80, dispatcher);
        e.mem.set_u32(collision_input, dispatcher);
        for (offset, word) in [
            (4u32, 0x11u32),
            (0xc, 0x13),
            (0x10, 0x14),
            (0x14, 0x15),
            (0x70, 0x77),
        ] {
            e.mem.set_u32(collision_input + offset, word);
        }
        e.mem.set_f32(collision_input + 8, 4.0);
        for lane in 0..4u32 {
            e.mem
                .set_f32(collision_input + 0x20 + 4 * lane, 1.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x30 + 4 * lane, 5.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x40 + 4 * lane, 9.0 + lane as f32);
        }

        let shape = e.mem.alloc(0x20);
        e.put_vtable(SHAPE_VTABLE, &[0, 0, 0, 0, 0, 0, 0, GET_AABB_DOUBLE]);
        e.mem.set_u32(shape, SHAPE_VTABLE);
        e.mem.set_u32(shape + 0xc, 1);
        e.mem.set_u32(this + 0x10, shape);
        let get_aabb_log = Rc::clone(log);
        e.register_double(GET_AABB_DOUBLE, move |e, a| {
            get_aabb_log
                .borrow_mut()
                .push(vec![GET_AABB_DOUBLE, a[0], a[1], a[2]]);
            store_vec(e, a[3], [-1.0, -1.0, -1.0, 0.0]);
            store_vec(e, a[3] + 0x10, [1.0, 1.0, 1.0, 0.0]);
            Ret::default()
        });

        let mut others = [0u32; 2];
        for (index, shape_type) in [2u32, 3].into_iter().enumerate() {
            let other_shape = e.mem.alloc(0x20);
            e.mem.set_u32(other_shape + 0xc, shape_type);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other, other_shape);
            others[index] = other;
        }
        let array = pointer_array(e, &others);
        e.mem.set_u32(this + 0x160, array);
        e.mem.set_u32(this + 0x164, 2);

        e.mem.set_u8(dispatcher + 450, 1);
        e.mem.set_u8(dispatcher + 451, 2);
        for kind in 1..3u32 {
            for (slot, offset) in [(0u32, 0x9a4u32), (1, 0x9a8), (2, 0x9ac)] {
                let function = FUNCTIONS + kind * 0x10 + slot;
                e.mem.set_u32(dispatcher + kind * 20 + offset, function);
                log_calls(e, function, log, 0);
            }
        }
        (this, collision_input, dispatcher, others)
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const GET_AABB_DOUBLE: u32 = 0x0900_311c;

    const SHAPE_VTABLE: u32 = 0x0900_3100;

    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_simple_shape_phantom_get_penetrations() {
        Diff::new(entry!(
            0x00d1_f520,
            hkpsimpleshapephantom_state::hkp_simple_shape_phantom_get_penetrations(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (this, collision_input, _, _others) = phantom_scene(e, &log);

            let collector = e.mem.alloc(0x10);
            let stop = Rc::new(std::cell::Cell::new(case.word(0) as u8));
            for kind in 1..3u32 {
                let function = FUNCTIONS + kind * 0x10;
                let function_log = Rc::clone(&log);
                let stop = Rc::clone(&stop);
                e.register_double(function, move |e, a| {
                    function_log
                        .borrow_mut()
                        .push(vec![function, a[0], a[1], a[2], a[3]]);
                    e.mem.set_u8(a[3] + 4, stop.get());
                    Ret::default()
                });
            }
            args![this, collector, collision_input].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimpleconstraintutil_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleconstraintutil_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const DETERMINANT_FLOOR: u32 = 0x010d_a2b8;

    const DIAGONAL_LIMIT: u32 = 0x010d_a2b0;

    const KEEP_XYZ_MASK: u32 = 0x010c_bfc0;

    const MASS_FLOOR: u32 = 0x010d_a2bc;

    const MINOR_FLOOR: u32 = 0x010d_a2a0;

    const MINOR_LIMIT: u32 = 0x010d_a2a8;

    const ZERO: Vec4 = [0.0; 4];

    fn body(e: &mut Engine, position: Vec4, mass: f32, word: u32) -> u32 {
        let body = e.mem.alloc(0x60);
        store_vec(e, body, position);
        store_vec(e, body + 0x10, ROW_X);
        store_vec(e, body + 0x20, ROW_Y);
        store_vec(e, body + 0x30, ROW_Z);
        store_vec(e, body + 0x40, [7.0, 8.0, 9.0, 10.0]);
        e.mem.set_f32(body + 0x4c, mass);
        e.mem.set_u32(body + 0x50, word);
        body
    }

    fn identity_rotation(e: &mut Engine) -> u32 {
        let rotation = e.mem.alloc(0x30);
        store_vec(e, rotation, ROW_X);
        store_vec(e, rotation + 0x10, ROW_Y);
        store_vec(e, rotation + 0x20, ROW_Z);
        rotation
    }

    fn real_constants(e: &mut Engine) {
        e.mem.set_u32(MASS_FLOOR, 0x2d2f_ebff);
        e.mem.set_u32(DETERMINANT_FLOOR, 0x08a6_274c);
        e.mem.set_f64(DIAGONAL_LIMIT, 1.0e-11);
        e.mem.set_f64(MINOR_LIMIT, 1.0e-22);
        e.mem.set_u32(MINOR_FLOOR, 0x1af1_c900);
    }

    const ROW_X: Vec4 = [1.0, 0.0, 0.0, 0.0];

    const ROW_Y: Vec4 = [0.0, 1.0, 0.0, 0.0];

    const ROW_Z: Vec4 = [0.0, 0.0, 1.0, 0.0];

    pub(crate) const ONES: u32 = 0x010c_7170;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_simple_constraint_util_init_info() {
        Diff::new(entry!(
            0x00df_5950,
            hkpsimpleconstraintutil_vector::hk_simple_constraint_util_init_info(u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(KEEP_XYZ_MASK + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_XYZ_MASK + 12, 0);

            real_constants(e);
            let a = body(e, ZERO, 1.0, 0xaaaa);
            let b = body(e, ZERO, 1.0 + case.word(0) as f32, 0xbbbb);
            let rotation = identity_rotation(e);
            let info = e.mem.alloc(0x200);
            args![a, b, rotation, info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimpleshapephantom_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleshapephantom_vector;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const CAST_RECORD_EPSILON: u32 = 0x0104_da4c;

    const TOLERANCE_SCALE: u32 = 0x0101_1588;

    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn phantom_scene(e: &mut Engine, log: &EventLog) -> (u32, u32, u32, [u32; 2]) {
        e.set_global(TOLERANCE_SCALE, 0.5f64);
        e.set_global(CAST_RECORD_EPSILON, 1.0e-7f32);
        let this = e.mem.alloc(0x180);
        let world = e.mem.alloc(0x100);
        let collision_input = e.mem.alloc(0x80);
        let dispatcher = e.mem.alloc(0xa00);
        e.mem.set_u32(this + 8, world);
        e.mem.set_u32(world + 0x78, collision_input);
        e.mem.set_u32(world + 0x80, dispatcher);
        e.mem.set_u32(collision_input, dispatcher);
        for (offset, word) in [
            (4u32, 0x11u32),
            (0xc, 0x13),
            (0x10, 0x14),
            (0x14, 0x15),
            (0x70, 0x77),
        ] {
            e.mem.set_u32(collision_input + offset, word);
        }
        e.mem.set_f32(collision_input + 8, 4.0);
        for lane in 0..4u32 {
            e.mem
                .set_f32(collision_input + 0x20 + 4 * lane, 1.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x30 + 4 * lane, 5.0 + lane as f32);
            e.mem
                .set_f32(collision_input + 0x40 + 4 * lane, 9.0 + lane as f32);
        }

        let shape = e.mem.alloc(0x20);
        e.put_vtable(SHAPE_VTABLE, &[0, 0, 0, 0, 0, 0, 0, GET_AABB_DOUBLE]);
        e.mem.set_u32(shape, SHAPE_VTABLE);
        e.mem.set_u32(shape + 0xc, 1);
        e.mem.set_u32(this + 0x10, shape);
        let get_aabb_log = Rc::clone(log);
        e.register_double(GET_AABB_DOUBLE, move |e, a| {
            get_aabb_log
                .borrow_mut()
                .push(vec![GET_AABB_DOUBLE, a[0], a[1], a[2]]);
            store_vec(e, a[3], [-1.0, -1.0, -1.0, 0.0]);
            store_vec(e, a[3] + 0x10, [1.0, 1.0, 1.0, 0.0]);
            Ret::default()
        });

        let mut others = [0u32; 2];
        for (index, shape_type) in [2u32, 3].into_iter().enumerate() {
            let other_shape = e.mem.alloc(0x20);
            e.mem.set_u32(other_shape + 0xc, shape_type);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other, other_shape);
            others[index] = other;
        }
        let array = pointer_array(e, &others);
        e.mem.set_u32(this + 0x160, array);
        e.mem.set_u32(this + 0x164, 2);

        e.mem.set_u8(dispatcher + 450, 1);
        e.mem.set_u8(dispatcher + 451, 2);
        for kind in 1..3u32 {
            for (slot, offset) in [(0u32, 0x9a4u32), (1, 0x9a8), (2, 0x9ac)] {
                let function = FUNCTIONS + kind * 0x10 + slot;
                e.mem.set_u32(dispatcher + kind * 20 + offset, function);
                log_calls(e, function, log, 0);
            }
        }
        (this, collision_input, dispatcher, others)
    }

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const FUNCTIONS: u32 = 0x0900_4000;

    const GET_AABB_DOUBLE: u32 = 0x0900_311c;

    const SHAPE_VTABLE: u32 = 0x0900_3100;

    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_simple_shape_phantom_get_closest_points() {
        Diff::new(entry!(
            0x00d1_f4a0,
            hkpsimpleshapephantom_vector::hkp_simple_shape_phantom_get_closest_points(
                Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (this, _collision_input, _, _others) = phantom_scene(e, &log);
            args![this, 0xc011u32 + case.word(0), 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimpleworldraycaster_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimpleworldraycaster_vector;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn broad_phase(e: &mut Engine, log: &EventLog, scratch_size: u32) -> u32 {
        let table = 0x0900_3000;
        e.put_vtable(
            table,
            &(0..0x1c)
                .map(|slot| 0x0900_3100 + 4 * slot)
                .collect::<Vec<u32>>(),
        );
        for slot in [0x5cu32, 0x60, 0x68] {
            let slot_log = Rc::clone(log);
            e.register_double(0x0900_3100 + slot, move |e, a| {
                let mut entry = vec![slot];
                entry.extend_from_slice(a);
                if slot == 0x5c {
                    entry.extend((0..8).map(|word| e.mem.u32(a[1] + 4 * word)));
                }
                if slot == 0x68 {
                    entry.extend(load_bits(e, a[1]));
                    entry.extend(load_bits(e, a[1] + 0x10));
                }
                slot_log.borrow_mut().push(entry);
                Ret {
                    eax: scratch_size,
                    ..Ret::default()
                }
            });
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, table);
        object
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_simple_world_ray_caster_cast_ray() {
        Diff::new(entry!(
            0x00cf_aa40,
            hkpsimpleworldraycaster_vector::hkp_simple_world_ray_caster_cast_ray(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = profile_stream(e);
            let log: EventLog = Rc::new(RefCell::new(Vec::new()));
            let broad = broad_phase(e, &log, 0);
            let this = e.mem.alloc(0x40);
            let input = e.mem.alloc(0x30);
            store_vec(e, input, [1.0, 2.0, 3.0, 4.0]);
            let output = e.mem.alloc(0x60);
            let filter = 0x5000 + case.word(0);
            args![this, broad, input, filter, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_world_ray_caster_cast_rays_from_single_point() {
        Diff::new(entry!(
            0x00cf_ad60,
            hkpsimpleworldraycaster_vector::hkp_simple_world_ray_caster_cast_rays_from_single_point(
                Ptr, Ptr, Ptr, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = profile_stream(e);
            let log: EventLog = Rc::new(RefCell::new(Vec::new()));
            let broad = broad_phase(e, &log, 0);
            let this = e.mem.alloc(0x40);
            let input = e.mem.alloc(0x30);
            let output = e.mem.alloc(0x60);
            args![
                this,
                broad,
                input,
                7u32 + case.word(0),
                0x6000u32,
                0x99u32,
                output
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulation_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::simple_contacts::hkpsimulation_vector;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_COLLISION_ENTRIES_SORTED: u32 = 0x00d0_8260;

    const INVALIDATE_TIM_IN_AGENT: u32 = 0x00cf_dbe0;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCTOR: u32 = 0x00a2_9680;

    const MAP_FIND_KEY: u32 = 0x00cb_18f0;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OUTPUT_INITIAL_FLOAT: u32 = 0x0104_da48;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const PASS_CALLBACK: u32 = 0x0900_8000;

    const PASS_THIS: u32 = 0x0900_8300;

    fn collidable(e: &mut Engine, owner_type: u8, word: u32) -> u32 {
        let block = e.mem.alloc(0x200);
        e.mem.set_u8(block + 0xe8, owner_type);
        e.mem.set_u32(block + 0xcc, word);
        block
    }

    fn collision_entry(e: &mut Engine, first: u32, second: u32) -> u32 {
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + 0x10, first);
        e.mem.set_u32(entry + 0x14, second);
        entry
    }

    fn logger(e: &mut Engine, addr: u32, spans: &'static [(usize, u32)]) -> EventLog {
        let log: EventLog = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&log);
        e.register_double(addr, move |e, a| {
            let mut entry = a.to_vec();
            for &(index, count) in spans {
                entry.extend(words_at(e, a[index], count));
            }
            kept.borrow_mut().push(entry);
            Ret::default()
        });
        log
    }

    fn pass_doubles(e: &mut Engine) -> u32 {
        let allocator = e.mem.alloc(0x20);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let mut slots = [0u32; 16];
        slots[4] = ALLOCATOR_FREE;
        e.put_vtable(ALLOCATOR_VTABLE, &slots);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        for addr in [
            ALLOCATOR_FREE,
            MAP_INSERT,
            MAP_CLEAR_AND_DEALLOCATE,
            MAP_DESTRUCTOR,
            INVALIDATE_TIM_IN_AGENT,
        ] {
            noop(e, addr);
        }
        allocator
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn words_at(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    const ALLOCATOR_FREE: u32 = 0x0900_8010;

    const ALLOCATOR_VTABLE: u32 = 0x0900_8100;

    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }

    const COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE: u32 = 0x00cf_9c60;

    const FIRE_ISLAND_POST_COLLIDE_CALLBACK: u32 = 0x00d0_1650;

    const PROCESS_TRACK: u32 = 0x00cf_f3c0;

    const WORLD_UNLOCK_FIRST: u32 = 0x00c9_1120;

    const WORLD_UNLOCK_SECOND: u32 = 0x00c9_1140;

    fn collide_internal_world(e: &mut Engine) -> (u32, u32, u32, Vec<u32>) {
        let world = e.mem.alloc(0x400);
        let collision_input = e.mem.alloc(0x80);
        e.mem.set_u32(collision_input, 0x1000);
        e.mem.set_u32(world + 0x78, collision_input);
        e.mem.set_f32(world + 0x300, 2.0);
        e.mem.set_u32(world + 0x2f4, 3);
        let islands: Vec<u32> = (0..2)
            .map(|index| {
                let island = e.mem.alloc(0x80);
                e.mem.set_u32(island + 0x48, 0x700 + index);
                e.mem.set_u32(island + 0x4c, 5 + index);
                island
            })
            .collect();
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, islands[0]);
        e.mem.set_u32(data + 4, islands[1]);
        e.mem.set_u32(world + 0x28, data);
        e.mem.set_u32(world + 0x2c, 2);
        let this = simulation(e, world);
        let step = e.mem.alloc(0x10);
        for (word, value) in [1.0f32, 2.0, 0.5, 2.0].into_iter().enumerate() {
            e.mem.set_f32(step + 4 * word as u32, value);
        }
        unlock_doubles(e);
        (this, step, world, islands)
    }

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }

    fn simulation(e: &mut Engine, world: u32) -> u32 {
        let table = 0x0900_0f00;
        let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
        e.put_vtable(table, &slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 0xc, world);
        this
    }

    fn unlock_doubles(e: &mut Engine) {
        noop(e, WORLD_UNLOCK_FIRST);
        noop(e, WORLD_UNLOCK_SECOND);
    }

    const SLOT_DOUBLES: u32 = 0x0900_1000;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage() {
        Diff::new(entry!(0x00cf_9480, hkpsimulation_vector::collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(u32, u32, i32, u32, u32, u32)))
            .goes_by_address(&[0x00d0_8260, 0x00cf_dbe0, 0x00cb_1a90, 0x00a2_9680, 0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let _allocator = pass_doubles(e);
                e.mem.set_f32(OUTPUT_INITIAL_FLOAT, 1.5);
                let body_a = e.mem.alloc(0x40);
                let body_b = e.mem.alloc(0x40);
                let bodies = e.mem.alloc(8);
                e.mem.set_u32(bodies, body_a);
                e.mem.set_u32(bodies + 4, body_b);

                let plain = collidable(e, 0, 0x111);
                let other = collidable(e, 0, 0);
                let typed = collidable(e, 5, 0);
                let offset = collidable(e, 0, 0);
                e.mem.set_u8(offset + 0x10, 4);
                e.mem.set_u32(offset + 4 + 0xcc, 0x222);
                let entries = [
                    collision_entry(e, plain, other),
                    collision_entry(e, plain, other),
                    collision_entry(e, typed, offset),
                ];
                let list_a = e.mem.alloc(0x20);
                for (slot, (entry, key)) in
                    [(entries[0], 100u32), (entries[1], 101)].iter().enumerate()
                {
                    e.mem.set_u32(list_a + 8 * slot as u32, *entry);
                    e.mem.set_u32(list_a + 8 * slot as u32 + 4, *key);
                }
                let list_b = e.mem.alloc(0x20);
                e.mem.set_u32(list_b, entries[2]);
                e.mem.set_u32(list_b + 4, 102);
                e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
                    let (array, size, capacity) = if a[0] == body_a + 0x10 {
                        (list_a, 2, 0x8000_0002)
                    } else {
                        (list_b, 1, 5)
                    };
                    e.mem.set_u32(a[1], array);
                    e.mem.set_u32(a[1] + 4, size);
                    e.mem.set_u32(a[1] + 8, capacity);
                    Ret::default()
                });
                let find_count = Rc::new(Cell::new(0usize));
                let counted = Rc::clone(&find_count);

                e.register_double(MAP_FIND_KEY, move |_, _| {
                    let answer = [0i32, -1, 0][counted.get()];
                    counted.set(counted.get() + 1);
                    ret(answer as u32)
                });
                let _reserved = logger(e, MAP_RESERVE, &[(0, 3)]);
                let seen: EventLog = Rc::new(RefCell::new(Vec::new()));
                let kept = Rc::clone(&seen);
                e.register_double(PASS_CALLBACK, move |e, a| {
                    let mut entry = a.to_vec();
                    entry.extend(words_at(e, a[3] + 4, 1));
                    entry.extend(words_at(e, a[3] + 0x3030, 1));
                    entry.extend(words_at(e, a[3] + 0x3050, 2));
                    kept.borrow_mut().push(entry);
                    Ret::default()
                });
                let info = e.mem.alloc(0x80);
                args![PASS_THIS, bodies, 2i32-case.word(0) as i32, info, PASS_CALLBACK, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_simulation_collide_internal() {
        Diff::new(entry!(
            0x00cf_a080,
            hkpsimulation_vector::hkp_simulation_collide_internal(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cf_9c60, 0x00cf_f3c0, 0x00d0_1650])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            profile_stream(e);
            let (this, step, world, _islands) = collide_internal_world(e);
            let collision_input = e.mem.u32(world + 0x78);
            e.mem.set_u32(world + 0x198, 1);
            e.mem.set_u32(collision_input + 0x14, 99 + case.word(0));
            noop(e, COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE);
            noop(e, FIRE_ISLAND_POST_COLLIDE_CALLBACK);
            let tracks: EventLog = Rc::new(RefCell::new(Vec::new()));
            let track_log = Rc::clone(&tracks);
            e.register_double(PROCESS_TRACK, move |e, a| {
                let mut entry = a.to_vec();
                entry.extend([e.mem.u32(a[2] + 0x60), e.mem.u32(a[2] + 0x14)]);
                track_log.borrow_mut().push(entry);
                Ret::default()
            });
            args![this, step].to_vec()
        })
        .run()
        .assert_same();
    }
}
