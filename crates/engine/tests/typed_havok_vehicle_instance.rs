//! Differential fixtures for Havok vehicle instances.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpvehicleinstance_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_instance::hkpvehicleinstance_group;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn object_with_slots(e: &mut Engine, log: &Log, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(0x40);
        install_vtable(e, log, object, slots);
        object
    }

    fn slot_double(e: &mut Engine, log: &Log, slot: u32, eax: u32) {
        let sink = Rc::clone(log);
        let address = SLOT_BASE + slot;
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    fn vehicle(e: &mut Engine, wheels: u8) -> (u32, u32) {
        let this = e.mem.alloc(0x100);
        let data = e.mem.alloc(0x1a0);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x18, body);
        e.mem.set_u32(this + 0x1c, data);
        e.mem.set_u8(data + 0x20, wheels);
        (this, data)
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_BASE: u32 = 0x0900_0000;

    fn install_vtable(e: &mut Engine, log: &Log, at: u32, slots: &[u32]) {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(at, vtable);
        for &slot in slots {
            e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
            slot_double(e, log, slot, 0);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

    fn vector_double(e: &mut Engine, log: &Log, address: u32, index: usize) {
        let sink = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut logged = a[..index].to_vec();
            logged.extend(load_bits(e, a[index]));
            logged.extend_from_slice(&a[index + 1..]);
            sink.borrow_mut().push((address, logged));
            Ret::default()
        });
    }

    fn wheel_fixture(e: &mut Engine, log: &Log) -> (u32, u32, u32, u32, u32) {
        let (this, data) = vehicle(e, 1);
        let body = e.mem.u32(this + 0x18);
        let info = e.mem.alloc(0xe0);
        let entry = e.mem.alloc(0x28);
        let table = e.mem.alloc(8);
        let flags = e.mem.alloc(8);
        e.mem.set_u32(this + 0x48, info);
        e.mem.set_u32(this + 0xa0, flags);
        e.mem.set_u32(data + 0x8c, entry);
        e.mem.set_u32(data + 0x98, table);
        e.mem.set_u8(table, 2);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(0x0104_da4c, 1.192_092_9e-7f32);
        install_vtable(e, log, body + 0xe0, &[0x50]);
        log_callees(e, log, &[ENTITY_ACTIVATE]);
        (this, data, body, info, entry)
    }

    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }

    const MOTION_GET_MASS: u32 = 0x00c8_6430;

    const BUILD_ACCUMULATORS: u32 = 0x00d2_9830;

    const BUILD_AXLE_BASIS: u32 = 0x00d7_2030;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    fn vector_writer(e: &mut Engine, log: &Log, address: u32, value: Vec4) {
        let sink = Rc::clone(log);
        e.register_double(address, move |e, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            store_vec(e, a[0], value);
            Ret::default()
        });
    }

    const NEGATIVE_HALVES: u32 = 0x010c_71e0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn array_reserve(e: &mut Engine, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let buffer = e.mem.alloc(a[2].max(1) * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn memory(e: &mut Engine, log: &Log) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        e.put_vtable(
            0x0920_0000,
            &[0, ALLOCATOR_TAKE, 0, ALLOCATOR_EXACT, ALLOCATOR_FREE],
        );
        e.mem.set_u32(allocator, 0x0920_0000);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_TAKE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_EXACT, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        log_callees(e, log, &[ALLOCATOR_FREE]);
        (router, allocator)
    }

    const ALLOCATOR_EXACT: u32 = 0x0910_000c;

    const ALLOCATOR_FREE: u32 = 0x0910_0010;

    const ALLOCATOR_TAKE: u32 = 0x0910_0004;

    fn install_components(e: &mut Engine, log: &Log, this: u32) -> [u32; 7] {
        [0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38].map(|offset| {
            let component = object_with_slots(e, log, &[0xc]);
            e.mem.set_u32(this + offset, component);
            component
        })
    }

    const RECORD_ASSIGN: u32 = 0x00e3_9300;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;

    #[test]
    fn hkp_vehicle_instance_apply_suspension_forces_at_wheel() {
        Diff::new(entry!(
            0x00e3_71d0,
            hkpvehicleinstance_group::hkp_vehicle_instance_apply_suspension_forces_at_wheel(
                Ptr, f32, u32, f32
            )
        ))
        .goes_by_address(&[0x00c9_c1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, _body, info, _) = wheel_fixture(e, &log);
            vector_double(e, &log, SLOT_BASE + 0x50, 1);
            store_vec(e, info + 0x10, [0.0, 0.0, 1.0, 0.0]);
            args![this, 2.0f32 + case.word(0) as f32, 0u32, 3.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_get_axle_params_from_wheel() {
        Diff::new(entry!(
            0x00e3_7350,
            hkpvehicleinstance_group::hkp_vehicle_instance_get_axle_params_from_wheel(
                Ptr, u32, f32, f32, f32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, _, info, entry) = wheel_fixture(e, &log);
            store_vec(e, info, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, info + 0x10, [0.0, 1.0, 0.0, 0.0]);
            e.mem.set_f32(info + 0x20, 4.0);
            store_vec(e, info + 0xa0, [1.0, 0.0, 0.0, 0.0]);
            for (offset, value) in [(0xc, 3.0f32), (0x10, 5.0), (0x14, 7.0), (0x18, 11.0)] {
                e.mem.set_f32(entry + offset, value);
            }
            let flags = e.mem.u32(this + 0xa0);
            e.mem.set_u8(flags, 1);
            let output = e.mem.alloc(0x60);
            args![
                this,
                0u32,
                0.125f32 + case.word(0) as f32,
                0.25f32,
                2.0f32,
                output
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_per_wheel_behavior() {
        Diff::new(entry!(
            0x00e3_75a0,
            hkpvehicleinstance_group::hkp_vehicle_instance_per_wheel_behavior(
                Ptr, f32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00e3_71d0, 0x00e3_7350])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, body, info, entry) = wheel_fixture(e, &log);
            let ground = e.mem.alloc(0x1c0);
            install_vtable(e, &log, ground + 0xe0, &[0x50]);
            vector_double(e, &log, SLOT_BASE + 0x50, 1);
            e.register(MOTION_GET_MASS, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            store_vec(e, body + 0x1b0, [3.0, 4.0, 0.0, 0.0]);
            store_vec(e, info, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, info + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, info + 0xa0, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(info + 0x20, 4.0);
            e.mem.set_u32(info + 0x24, ground);
            e.mem.set_f32(entry + 0x18, 2.0);
            let forces = e.mem.alloc(8);
            e.mem.set_f32(forces, 0.5);
            let forces_ref = e.mem.alloc(8);
            e.mem.set_u32(forces_ref, forces);
            let inputs = e.mem.alloc(8);
            e.mem.set_f32(inputs, 0.25);
            let inputs_ref = e.mem.alloc(8);
            e.mem.set_u32(inputs_ref, inputs);
            let grounds = e.mem.alloc(8);
            let output = e.mem.alloc(0x60);
            args![
                this,
                1.0f32 + case.word(0) as f32,
                forces_ref,
                inputs_ref,
                grounds,
                output
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_prepare_friction_solver_params() {
        Diff::new(entry!(
            0x00e3_7740,
            hkpvehicleinstance_group::hkp_vehicle_instance_prepare_friction_solver_params(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00d2_9830, 0x00d7_2030, 0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            let sink = Rc::clone(&log);
            e.register_double(BUILD_ACCUMULATORS, move |e, a| {
                let mut logged = a.to_vec();
                logged.push(e.mem.u32(a[1]));
                sink.borrow_mut().push((BUILD_ACCUMULATORS, logged));
                Ret::default()
            });
            log_callees(e, &log, &[BUILD_AXLE_BASIS]);
            vector_double(e, &log, SET_ROTATED_DIR, 2);
            store_vec(e, body + 0x140, [5.0, 6.0, 7.0, 2.0]);
            store_vec(e, body + 0x130, [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, body + 0x180, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, data + 0x180, [9.0; 4]);
            let output = e.mem.alloc(0x180);
            args![this, 0x1234u32 + case.word(0), output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn speed_conversions_round_the_quotient() {
        let mut e = Engine::new();
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(0x0101_7b70, 1000.0);
        e.mem.set_f64(0x0101_2640, 3600.0);
        e.mem.set_f64(0x010e_b828, f64::from(1609.3f32));
        let (this, _) = vehicle(&mut e, 0);
        let velocity = e.mem.u32(this + 0x18) + 0x1b0;
        for (word, km, miles) in [
            (0x007f, 0x4066_6667, 0x422a_0306),
            (0x027f, 0x4066_6666, 0x422a_0305),
        ] {
            let saved = engine_core::x87::control_word();
            engine_core::x87::set_control_word(word);
            store_vec(&mut e, velocity, [1., 0., 0., 0.]);
            let kmph =
                hkpvehicleinstance_group::hkp_vehicle_instance_calc_kmph(&mut e, Ptr::new(this));
            store_vec(&mut e, velocity, [19., 0., 0., 0.]);
            let mph =
                hkpvehicleinstance_group::hkp_vehicle_instance_calc_mph(&mut e, Ptr::new(this));
            engine_core::x87::set_control_word(saved);
            assert_eq!((kmph.to_bits(), mph.to_bits()), (km, miles));
        }
    }

    #[test]
    fn hkp_vehicle_instance_calc_kmph() {
        Diff::new(entry!(0x00e3_7820, hkpvehicleinstance_group::hkp_vehicle_instance_calc_kmph(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });

        let (this, _) = vehicle(e, 0);
        let body = e.mem.u32(this + 0x18);
        store_vec(e, body + 0x1b0, if case.word(0) == 0 { [3., 4., 0., 0.] } else { [1., 0., 0., 0.] });
        e.mem.set_f64(0x0101_7b70, 1000.0);
        e.mem.set_f64(0x0101_2640, 3600.0);
args![this].to_vec()
}).control_words(&[0x007f, 0x027f]).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_calc_mph() {
        Diff::new(entry!(0x00e3_7880, hkpvehicleinstance_group::hkp_vehicle_instance_calc_mph(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });

        let (this, _) = vehicle(e, 0);
        let body = e.mem.u32(this + 0x18);
        store_vec(e, body + 0x1b0, if case.word(0) == 0 { [3., 4., 0., 0.] } else { [19., 0., 0., 0.] });
        e.mem.set_f64(0x0101_2640, 3600.0);
        e.mem.set_f64(0x010e_b828, f64::from(1609.3f32));
args![this].to_vec()
}).control_words(&[0x007f, 0x027f]).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_update_before_collision_detection() {
        Diff::new(entry!(
            0x00e3_7940,
            hkpvehicleinstance_group::hkp_vehicle_instance_update_before_collision_detection(Ptr)
        ))
        .goes_by_address(&[0x00c7_f700, 0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, _body, _info, entry) = wheel_fixture(e, &log);
            let tracker = e.mem.alloc(0x10);
            let entries = e.mem.alloc(0x30);
            e.mem.set_u32(tracker + 8, entries);
            e.mem.set_u32(this + 0x34, tracker);
            e.mem.set_f32(entries + 0x20, 1.5);
            e.mem.set_f32(entry, 0.5);
            let wheel_collide = object_with_slots(e, &log, &[0x18]);
            e.mem.set_u32(this + 0x3c, wheel_collide);
            vector_writer(e, &log, SET_ROTATED_DIR, [0.0, 1.0, 0.0, 0.0]);
            vector_writer(
                e,
                &log,
                SET_TRANSFORMED_POS,
                [10.0, 20.0 + case.word(0) as f32, 30.0, 1.0],
            );
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_update_wheels() {
        Diff::new(entry!(
            0x00e3_7aa0,
            hkpvehicleinstance_group::hkp_vehicle_instance_update_wheels(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data, _body, _info, _) = wheel_fixture(e, &log);
            let tracker = e.mem.alloc(0x10);
            let entries = e.mem.alloc(0x30);
            e.mem.set_u32(tracker + 8, entries);
            e.mem.set_u32(this + 0x34, tracker);
            let scales = e.mem.alloc(8);
            e.mem.set_f32(scales, 2.0);
            e.mem.set_u32(this + 0xc0, scales);
            store_vec(e, entries + 0x10, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, data + 0x50, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f64(0x0101_1588, 0.5);
            store_vec(e, NEGATIVE_HALVES, [-0.5; 4]);
            vector_double(e, &log, SET_ROTATED_DIR, 2);
            let source = e.mem.alloc(0x60);
            store_vec(e, source, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, source + 0x10, [5.0, 6.0, 7.0, 8.0]);
            e.mem.set_f32(source + 0x20, 1.5);
            e.mem.set_u32(source + 0x24, 0xaaaa);
            e.mem.set_u32(source + 0x28, 0x1111);
            e.mem.set_u32(source + 0x44, 0x2222);
            e.mem.set_f32(source + 0x48, 0.75 + case.word(0) as f32);
            args![this, 0u32, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_get_axle_params() {
        Diff::new(entry!(
            0x00e3_7d60,
            hkpvehicleinstance_group::hkp_vehicle_instance_get_axle_params(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data, _, _, _) = wheel_fixture(e, &log);
            e.mem.set_i32(data + 0x9c, 1);
            let grounds = e.mem.alloc(8);
            let accumulators = e.mem.alloc(0x80);
            e.mem.write(accumulators, &[0xff; 0x80]);
            let bases = e.mem.alloc(0x80);
            let axles = e.mem.alloc(0x60);
            store_vec(e, axles + 0x10, [3.0 + case.word(0) as f32, 0.0, 0.0, 0.0]);
            store_vec(e, axles + 0x20, [0.0, 0.0, 2.0, 0.0]);
            args![this, 0u32, grounds, accumulators, bases, axles].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn combines_the_columns_and_calls_the_motion() {
        Diff::new(entry!(
            0x00e3_80c0,
            hkpvehicleinstance_group::combines_the_columns_and_calls_the_motion(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            install_vtable(e, &log, body + 0xe0, &[0x44, 0x40]);
            vector_double(e, &log, SLOT_BASE + 0x44, 1);
            store_vec(e, body + 0xf0, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, body + 0x100, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, body + 0x110, [0.0, 0.0, 1.0, 0.0]);
            let vector = e.mem.alloc(0x40);
            store_vec(e, vector + 0x20, [1.0, 2.0 + case.word(0) as f32, 3.0, 0.0]);
            args![this, vector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_apply_results_to_wheel_info() {
        Diff::new(entry!(
            0x00e3_8310,
            hkpvehicleinstance_group::hkp_vehicle_instance_apply_results_to_wheel_info(
                Ptr, f32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, body, info, entry) = wheel_fixture(e, &log);
            vector_writer(e, &log, SET_ROTATED_DIR, [1.0, 0.0, 0.0, 0.0]);
            for (k, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(this + 0x54 + 4 * k as u32, value);
            }
            store_vec(e, body + 0x1b0, [2.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(entry, 1.5);
            e.mem.set_f32(info + 0xc4, 0.25);
            let axle_grounds = e.mem.alloc(8);
            let axle_records = e.mem.alloc(0x60);
            args![
                this,
                0.5f32 + case.word(0) as f32,
                axle_grounds,
                axle_records
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_calc_current_position_and_rotation() {
        Diff::new(entry!(
            0x00e3_84e0,
            hkpvehicleinstance_group::hkp_vehicle_instance_calc_current_position_and_rotation(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2450, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 1);
            let info = e.mem.alloc(0xe0);
            e.mem.set_u32(this + 0x48, info);
            log_callees(e, &log, &[0x00cb_2450, 0x00c6_6320]);
            e.mem.set_f32(info + 0xc4, 0.5);
            e.mem.set_f32(info + 0x70, 2.0);
            store_vec(e, info + 0x80, [1.0, 1.0, 1.0, 0.0]);
            let frame = e.mem.alloc(0x180);
            store_vec(e, frame + 0xf0, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, frame + 0x100, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, frame + 0x110, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, frame + 0x120, [10.0, 20.0, 30.0, 1.0]);
            let entries = e.mem.alloc(0x10);
            let array = e.mem.alloc(0x30);
            e.mem.set_u32(entries + 8, array);
            store_vec(e, array, [1.0 + case.word(0) as f32, 2.0, 3.0, 0.0]);
            let position = e.mem.alloc(0x10);
            let rotation = e.mem.alloc(0x10);
            args![this, frame, entries, 0u32, position, rotation].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_simulate_vehicle() {
        Diff::new(entry!(
            0x00e3_85e0,
            hkpvehicleinstance_group::hkp_vehicle_instance_simulate_vehicle(
                Ptr, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00c9_c1d0,
            0x00e3_75a0,
            0x00e3_7d60,
            0x00e3_7740,
            0x00e3_76e0,
            0x00e3_8080,
            0x00e3_80c0,
            0x00e3_8310,
            0x00e3_8140,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            install_vtable(e, &log, body + 0xe0, &[0x5c, 0x60, 0x44, 0x40]);
            let observer = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x44, observer);
            log_callees(
                e,
                &log,
                &[
                    ENTITY_ACTIVATE,
                    BUILD_ACCUMULATORS,
                    BUILD_AXLE_BASIS,
                    SET_ROTATED_DIR,
                    0x00e5_9a40,
                ],
            );
            let step_info = e.mem.alloc(0x10);
            e.mem.set_f32(step_info + 8, 0.125 + case.word(0) as f32);
            let vectors = e.mem.alloc(0x20);
            let forces_ref = e.mem.alloc(8);
            let inputs_ref = e.mem.alloc(8);
            args![this, step_info, vectors, forces_ref, inputs_ref].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn round_trips_the_wheel_flags_and_the_float() {
        Diff::new(entry!(
            0x00e3_8a30,
            hkpvehicleinstance_group::round_trips_the_wheel_flags_and_the_float(Ptr, f32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let (_, _allocator) = memory(e, &log);
            array_reserve(e, &log);
            let component = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x30, component);
            let flags = e.mem.alloc(8);
            e.mem.write(flags, &[5, 6]);
            e.mem.set_u32(this + 0xa0, flags);
            e.mem.set_u32(this + 0xa4, 2);
            e.mem.set_f32(this + 0xac, 1.5);
            let target = e.mem.alloc(0x40);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                let bytes = e.mem.u32(a[4] + 0xc);
                sink.borrow_mut()
                    .push((a.to_vec(), e.mem.bytes(bytes, 2), e.mem.f32(a[4] + 0x18)));
                e.mem.write(bytes, &[8, 9]);
                e.mem.set_f32(a[4] + 0x18, 3.5);
                Ret::default()
            });
            args![this, 0.5f32 + case.word(0) as f32, 0x66u32, target].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn round_trips_the_wheel_floats() {
        Diff::new(entry!(
            0x00e3_8d50,
            hkpvehicleinstance_group::round_trips_the_wheel_floats(Ptr, f32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let (_, _allocator) = memory(e, &log);
            array_reserve(e, &log);
            let component = object_with_slots(e, &log, &[0x0c]);
            e.mem.set_u32(this + 0x24, component);
            let floats = e.mem.alloc(8);
            e.mem.set_f32(floats, 1.5);
            e.mem.set_f32(floats + 4, 2.5);
            e.mem.set_u32(this + 0xc0, floats);
            e.mem.set_u32(this + 0xc4, 2);
            e.mem.set_f32(this + 0xbc, 0.75);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                let local = a[4];
                let copy = e.mem.u32(local + 4);
                sink.borrow_mut().push((
                    a.to_vec(),
                    e.mem.f32(local),
                    e.mem.f32(copy),
                    e.mem.f32(copy + 4),
                ));
                e.mem.set_f32(local, 9.0);
                e.mem.set_f32(copy, 7.0);
                Ret::default()
            });
            args![this, 0.25f32 + case.word(0) as f32, 0x66u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_update_components() {
        Diff::new(entry!(
            0x00e3_8e60,
            hkpvehicleinstance_group::hkp_vehicle_instance_update_components(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00e3_7aa0,
            0x00e3_6f60,
            0x00e3_8d50,
            0x00e3_6fa0,
            0x00e3_7020,
            0x00e3_8a30,
            0x00e3_71a0,
            0x00e3_7080,
            0x00e3_9400,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, _, _, entry) = wheel_fixture(e, &log);
            let (router, _) = memory(e, &log);
            array_reserve(e, &log);
            let components = install_components(e, &log, this);
            let top = e.mem.alloc(0x100);
            e.mem.set_f32(top, 1.0);
            e.mem.set_u32(router, top);

            let tracker = components[5];
            let entries = e.mem.alloc(0x30);
            e.mem.set_u32(tracker + 8, entries);
            store_vec(e, entries + 0x10, [0.0, 0.0, 1.0, 0.0]);
            e.mem.set_f64(0x0101_1588, 0.5);
            store_vec(e, NEGATIVE_HALVES, [-0.5; 4]);
            log_callees(e, &log, &[SET_ROTATED_DIR]);
            let scales = e.mem.alloc(8);
            e.mem.set_f32(scales, 2.0);
            e.mem.set_u32(this + 0xc0, scales);
            e.mem.set_u32(this + 0xc4, 1);
            e.mem.set_u32(this + 0xa4, 1);
            e.mem.set_f32(entry, 2.0);
            let result_component = components[4];
            let sink = Rc::clone(&log);
            let during = Rc::new(RefCell::new(0u32));
            let seen_top = Rc::clone(&during);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                sink.borrow_mut().push((SLOT_BASE + 0xc, a.to_vec()));
                if a[0] == result_component {
                    let floats = e.mem.u32(a[4]);
                    e.mem.set_f32(floats, 3.0);
                    *seen_top.borrow_mut() = e.mem.u32(router);
                }
                Ret::default()
            });
            let step_info = e.mem.alloc(0x10);
            e.mem.set_f32(step_info + 8, 0.5 + case.word(0) as f32);
            let wheel_source = e.mem.alloc(0x60);
            let vectors = e.mem.alloc(0x20);
            let inputs_ref = e.mem.alloc(8);
            e.mem.set_u32(inputs_ref, 0x77);
            let outputs = e.mem.alloc(8);
            let outputs_ref = e.mem.alloc(8);
            e.mem.set_u32(outputs_ref, outputs);
            args![
                this,
                step_info,
                wheel_source,
                vectors,
                inputs_ref,
                outputs_ref
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_step_vehicle_using_wheel_collide_output() {
        Diff::new(entry!(
            0x00e3_9030,
            hkpvehicleinstance_group::hkp_vehicle_instance_step_vehicle_using_wheel_collide_output(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00e3_8e60, 0x00e3_85e0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            memory(e, &log);
            array_reserve(e, &log);
            let _components = install_components(e, &log, this);
            install_vtable(e, &log, body + 0xe0, &[0x5c, 0x60, 0x44, 0x40]);
            log_callees(
                e,
                &log,
                &[
                    ENTITY_ACTIVATE,
                    BUILD_ACCUMULATORS,
                    BUILD_AXLE_BASIS,
                    SET_ROTATED_DIR,
                    0x00e5_9a40,
                ],
            );
            let step_info = e.mem.alloc(0x10);
            e.mem.set_f32(step_info + 8, 0.25 + case.word(0) as f32);
            let collision = e.mem.alloc(0x60);
            let _frame = e.next_stack_local(0xc4);
            args![this, step_info, collision].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_step_vehicle() {
        Diff::new(entry!(
            0x00e3_9190,
            hkpvehicleinstance_group::hkp_vehicle_instance_step_vehicle(Ptr, u32)
        ))
        .goes_by_address(&[0x00e3_7940, 0x00c8_5750, 0x00e3_9030])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            let (router, _) = memory(e, &log);
            e.mem.set_u32(router, 0x2000);
            array_reserve(e, &log);
            install_components(e, &log, this);
            let wheel_collide = object_with_slots(e, &log, &[0x10, 0x18]);
            e.mem.set_u32(this + 0x3c, wheel_collide);
            install_vtable(e, &log, body + 0xe0, &[0x5c, 0x60, 0x44, 0x40]);
            log_callees(
                e,
                &log,
                &[
                    ENTITY_ACTIVATE,
                    BUILD_ACCUMULATORS,
                    BUILD_AXLE_BASIS,
                    SET_ROTATED_DIR,
                    0x00e5_9a40,
                ],
            );
            let step_info = e.mem.alloc(0x10);
            e.mem.set_f32(step_info + 8, 0.25 + case.word(0) as f32);
            args![this, step_info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_instance_state() {
        Diff::new(entry!(0x00e3_9480, hkpvehicleinstance_group::copies_the_instance_state(Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00e3_9300, 0x00cb_0c30]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let (_, _allocator) = memory(e, &log);
        array_reserve(e, &log);
        log_callees(e, &log, &[STRING_PTR_ASSIGN, RECORD_ASSIGN]);
        let source = e.mem.alloc(0x100);
        let this = e.mem.alloc(0x100);
        e.mem.set_u16(source + 4, 0x1111);
        e.mem.set_u16(source + 6, 0x2222);
        for (k, offset) in [8u32, 0xc, 0x10].into_iter().enumerate() {
            e.mem.set_u32(source + offset, 0x100 + k as u32);
        }
        for k in 0..12u32 {
            e.mem.set_u32(source + 0x18 + 4 * k, 0x200 + k);
        }
        let records = e.mem.alloc(0x1c0);
        e.mem.set_u32(records + 0xe0, 0xabcd);
        e.mem.set_u32(records + 0xe0 + 0xdc, 0xdcba);
        e.mem.set_u32(source + 0x48, records);
        e.mem.set_u32(source + 0x4c, 2);
        e.mem.set_u32(source + 0x50, 2);
        for k in 0..0x12u32 {
            e.mem.set_u32(source + 0x54 + 4 * k, 0x300 + k);
        }
        e.mem.set_u32(source + 0x9c, 0x9c9c);
        let flags = e.mem.alloc(8);
        e.mem.write(flags, &[7, 8, 9]);
        e.mem.set_u32(source + 0xa0, flags);
        e.mem.set_u32(source + 0xa4, 3);
        for (offset, value) in [
            (0xac, 1.5f32),
            (0xb4, 2.5),
            (0xb8, 3.5),
            (0xbc, 4.5),
            (0xd0, 6.5),
        ] {
            e.mem.set_f32(source + offset, value);
        }
        e.mem.set_u8(source + 0xb0, 4);
        let floats = e.mem.alloc(8);
        e.mem.set_f32(floats, 1.25);
        e.mem.set_f32(floats + 4, 2.25);
        e.mem.set_u32(source + 0xc0, floats);
        e.mem.set_u32(source + 0xc4, 2);
        e.mem.write(source + 0xcc, &[1, 2, 3+case.word(0) as u8]);
        let own = e.mem.alloc(0xe0);
        e.mem.set_u32(this + 0x48, own);
        e.mem.set_u32(this + 0x4c, 1);
        e.mem.set_u32(this + 0x50, 1);
args![this, source].to_vec()
}).run().assert_same();
    }
}
mod hkpvehicleinstance_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_instance::hkpvehicleinstance_numeric;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const SLOT_BASE: u32 = 0x0900_0000;

    fn install_vtable(e: &mut Engine, log: &Log, at: u32, slots: &[u32]) {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(at, vtable);
        for &slot in slots {
            e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
            slot_double(e, log, slot, 0);
        }
    }

    fn vector_double(e: &mut Engine, log: &Log, address: u32, index: usize) {
        let sink = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut logged = a[..index].to_vec();
            logged.extend(crate::load_bits(e, a[index]));
            logged.extend_from_slice(&a[index + 1..]);
            sink.borrow_mut().push((address, logged));
            Ret::default()
        });
    }

    fn vehicle(e: &mut Engine, wheels: u8) -> (u32, u32) {
        let this = e.mem.alloc(0x100);
        let data = e.mem.alloc(0x1a0);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x18, body);
        e.mem.set_u32(this + 0x1c, data);
        e.mem.set_u8(data + 0x20, wheels);
        (this, data)
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn slot_double(e: &mut Engine, log: &Log, slot: u32, eax: u32) {
        let sink = Rc::clone(log);
        let address = SLOT_BASE + slot;
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    const ABS_MASK: u32 = 0x0101_7d10;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const BODY_SET_INERTIA: u32 = 0x00ca_8920;

    const BODY_SET_MASS: u32 = 0x00ca_88c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MOTION_GET_MASS: u32 = 0x00c8_6430;

    fn array_reserve(e: &mut Engine, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let buffer = e.mem.alloc(a[2].max(1) * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    fn memory(e: &mut Engine, log: &Log) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        e.put_vtable(
            0x0920_0000,
            &[0, ALLOCATOR_TAKE, 0, ALLOCATOR_EXACT, ALLOCATOR_FREE],
        );
        e.mem.set_u32(allocator, 0x0920_0000);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_TAKE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_EXACT, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        log_callees(e, log, &[ALLOCATOR_FREE]);
        (router, allocator)
    }

    fn object_with_slots(e: &mut Engine, log: &Log, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(0x40);
        install_vtable(e, log, object, slots);
        object
    }

    const ALLOCATOR_EXACT: u32 = 0x0910_000c;

    const ALLOCATOR_FREE: u32 = 0x0910_0010;

    const ALLOCATOR_TAKE: u32 = 0x0910_0004;

    #[test]
    fn clamps_the_velocities_to_the_limit() {
        Diff::new(entry!(
            0x00e3_8140,
            hkpvehicleinstance_numeric::clamps_the_velocities_to_the_limit(Ptr, f32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data) = vehicle(e, 0);
            e.mem.set_i32(data + 0x9c, 1);
            e.mem.set_f64(0x0102_0758, 10.0);
            crate::store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
            let ground = e.mem.alloc(0x200);
            install_vtable(e, &log, ground + 0xe0, &[0x44, 0x40]);
            vector_double(e, &log, SLOT_BASE + 0x44, 1);
            vector_double(e, &log, SLOT_BASE + 0x40, 1);
            let bodies = e.mem.alloc(8);
            e.mem.set_u32(bodies, ground);
            let accumulator = e.mem.alloc(0x80);
            crate::store_vec(e, accumulator + 0x50, [1.0, 0.0, 0.0, 0.0]);
            crate::store_vec(e, accumulator + 0x60, [0.0, 1.0, 0.0, 0.0]);
            crate::store_vec(e, accumulator + 0x70, [0.0, 0.0, 1.0, 0.0]);
            crate::store_vec(e, accumulator + 0x20, [1.0, 2.0, 3.0, 0.0]);
            crate::store_vec(e, accumulator + 0x10, [100.0, -100.0, 1.0, 0.0]);
            let records = e.mem.alloc(0x60);
            e.mem.set_u32(records + 0x30, accumulator);
            args![this, 0.5f32 + case.word(0) as f32, records, bodies].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_init() {
        Diff::new(entry!(
            0x00e3_87e0,
            hkpvehicleinstance_numeric::hkp_vehicle_instance_init(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data) = vehicle(e, 2);
            let _body = e.mem.u32(this + 0x18);
            let (_, _allocator) = memory(e, &log);
            array_reserve(e, &log);
            install_vtable(e, &log, data, &[0xc]);
            let wheel_collide = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x3c, wheel_collide);
            e.mem.set_u32(this + 0x34, 0x4000);
            crate::store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            crate::store_vec(e, data + 0x30, [-1.0, 2.0, -3.0, 0.0]);
            for offset in [0x74, 0x78, 0x7c] {
                e.mem.set_f32(data + offset, 1.0);
            }
            e.register_double(MOTION_GET_MASS, |_, _| Ret {
                st0: 2.0,
                ..Ret::default()
            });
            log_callees(e, &log, &[BODY_SET_MASS]);
            let sink = Rc::clone(&log);
            e.register_double(BODY_SET_INERTIA, move |e, a| {
                let mut logged = a.to_vec();
                logged.extend((0..12).map(|k| e.mem.u32(a[1] + 4 * k)));
                sink.borrow_mut().push((BODY_SET_INERTIA, logged));
                Ret::default()
            });
            for offset in [0xac, 0xb4, 0xb8, 0xbc, 0xd0] {
                e.mem.set_f32(this + offset, 5.0 + case.word(0) as f32);
            }
            e.mem.write(this + 0xcc, &[9, 9, 9]);
            args![this].to_vec()
        })
        .goes_by_address(&[
            0x00c8_6430,
            0x00c8_5750,
            0x00c9_08c0,
            0x00e3_70b0,
            0x00ca_88c0,
            0x00ca_8920,
        ])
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
