//! Differential fixtures for Havok vehicle controlss.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpvehiclelinearcastbatchingmanager_agent {
    use engine_typed::havok::vehicle_controls::HkpVehicleLinearCastBatchingManager;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehiclelinearcastbatchingmanager_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ADD_JOB: u32 = 0x00d0_4b90;

    const JOB_CONSTRUCTOR: u32 = 0x00d0_5db0;

    const JOB_FLOAT_A: u32 = 0x0104_da4c;

    const JOB_FLOAT_B: u32 = 0x0101_3ea4;

    struct BuildRig {
        world: u32,
        manager: u32,
    }

    type Jobs = std::rc::Rc<std::cell::RefCell<Vec<Vec<u32>>>>;

    fn collider(e: &mut Engine, log: &Log, base: u32, casts: u32) -> u32 {
        let vtable = e.mem.alloc(0x50);
        for slot in (0..0x50).step_by(4) {
            let answer = if slot == 0x30 || slot == 0x38 {
                casts
            } else {
                0
            };
            log_double(e, log, base + slot, answer);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let collider = e.mem.alloc(0x10);
        e.mem.set_u32(collider, vtable);
        collider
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

    fn make_manager(e: &mut Engine, vehicles: &[u32], total_wheels: u16) -> u32 {
        let manager = e.mem.alloc(0x18);
        let list = e.mem.alloc(4 * vehicles.len().max(1) as u32);
        for (i, vehicle) in vehicles.iter().enumerate() {
            e.mem.set_u32(list + 4 * i as u32, *vehicle);
        }
        e.mem.set_u32(manager + 8, list);
        e.mem.set_u32(manager + 0xc, vehicles.len() as u32);
        e.mem.set_u16(manager + 0x14, total_wheels);
        manager
    }

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn vehicle(e: &mut Engine, wheels: u8, collide: u32) -> u32 {
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0x20, wheels);
        let vehicle = e.mem.alloc(0x60);
        e.mem.set_u32(vehicle + 0x1c, data);
        e.mem.set_u32(vehicle + 0x3c, collide);
        vehicle
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const VEHICLE_STEP_USING_WHEEL_COLLIDE_OUTPUT: u32 = 0x00e3_9030;

    struct StepRig {
        manager: u32,
    }

    #[test]
    fn build_and_add_cast_jobs() {
        Diff::new(entry!(
            0x00e4_30b0,
            hkpvehiclelinearcastbatchingmanager_agent::build_and_add_cast_jobs(
                Ptr<HkpVehicleLinearCastBatchingManager>,
                Ptr,
                u32,
                i32,
                Ptr,
                u32,
                u32,
            ) -> i32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vehicles: &[(u8, u32)] = &[(2, 5)];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let mut cars = Vec::new();
            let mut wheels = 0u16;
            for (i, (count, casts)) in vehicles.iter().enumerate() {
                let collide = collider(e, &log, 0x0900_0000 + 0x1000 * i as u32, *casts);
                cars.push(vehicle(e, *count, collide));
                wheels += u16::from(*count);
            }
            let manager = make_manager(e, &cars, wheels);
            let world = e.mem.alloc(0x100);
            let simulation = e.mem.alloc(0x40);
            e.mem.set_u32(world + 0x7c, simulation);
            e.mem.set_u32(world + 0x78, 0xabcd);
            e.mem.set_u32(JOB_FLOAT_A, 0x3400_0000);
            e.mem.set_u32(JOB_FLOAT_B, 0x3c23_d70a);
            log_double(e, &log, JOB_CONSTRUCTOR, 0);
            let jobs: Jobs = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let sink = std::rc::Rc::clone(&jobs);
            e.register_double(ADD_JOB, move |e, a| {
                let mut words: Vec<u32> = (0..16).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                words.insert(0, a[0]);
                words.insert(1, a[2]);
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let rig = BuildRig { world, manager };
            let buffer = e.mem.alloc(0x1000);
            args![
                rig.manager,
                rig.world,
                0u32,
                8i32,
                0x4444u32 + case.word(0),
                0u32,
                buffer
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn step_vehicles_using_cast_results() {
        Diff::new(entry!(
            0x00e4_3320,
            hkpvehiclelinearcastbatchingmanager_agent::step_vehicles_using_cast_results(
                Ptr<HkpVehicleLinearCastBatchingManager>,
                Ptr,
                u32,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vehicles: &[(u8, u32)] = &[(2, 3)];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let mut cars = Vec::new();
            let mut wheels = 0u16;
            for (i, (count, casts)) in vehicles.iter().enumerate() {
                let collide = collider(e, &log, 0x0900_0000 + 0x1000 * i as u32, *casts);
                cars.push(vehicle(e, *count, collide));
                wheels += u16::from(*count);
            }
            let manager = make_manager(e, &cars, wheels);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, 0x5000);
            e.mem.set_u32(router + 0x10, 0x7777_0000);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            log_double(e, &log, VEHICLE_STEP_USING_WHEEL_COLLIDE_OUTPUT, 0);
            log_double(e, &log, ARRAY_RESERVE, 0);
            let rig = StepRig { manager };
            let step = e.mem.alloc(0x20);
            args![rig.manager, step, 0x99u32 + case.word(0), 0x1234_56ffu32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpweldingviewer_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpweldingviewer_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_CALL: u32 = 0x00c9_18e0;

    const WORLD_VIEWER_BASE_DESTRUCT: u32 = 0x00dd_cc60;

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

    #[test]
    fn releases_every_entity_and_chains_to_the_base() {
        Diff::new(entry!(
            0x00d6_2720,
            hkpweldingviewer_dispatch::releases_every_entity_and_chains_to_the_base(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            log_callees(e, &log, &[ENTITY_CALL, WORLD_VIEWER_BASE_DESTRUCT]);
            let this = e.mem.alloc(0x40);
            let world = e.mem.alloc(0x80);
            let entities = e.mem.alloc(8);
            e.mem.set_u32(entities, 0xe1);
            e.mem.set_u32(entities + 4, 0xe2);
            e.mem.set_u32(world + 0x6c, entities);
            e.mem.set_u32(world + 0x70, 2 - case.word(0));
            e.mem.set_u32(this + 0x24, world);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaultanalogdriverinput_geometry {
    use engine_typed::havok::vehicle_controls::HkpVehicleDefaultAnalogDriverInput;
    use engine_typed::havok::vehicle_controls::HkpVehicleDriverInputAnalogStatus;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicledefaultanalogdriverinput_geometry;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn input(e: &mut Engine, log: &Log, auto_reverse: u8) -> u32 {
        let this = e.mem.alloc(0x18);
        e.mem.set_f32(this + 8, 0.5);
        e.mem.set_f32(this + 0xc, 2.0);
        e.mem.set_f32(this + 0x10, 0.125);
        e.mem.set_u8(this + 0x14, auto_reverse);
        let vtable = e.mem.alloc(0x20);
        for slot in (0x10..0x20).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let log = std::rc::Rc::clone(log);
            e.register_double(0x0900_0000 + slot, move |_, a| {
                log.borrow_mut().push((0x0900_0000 + slot, a.to_vec()));
                Ret::default()
            });
        }
        e.mem.set_u32(this, vtable);
        this
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn status(e: &mut Engine, x: f32, y: f32, handbrake: u8, reverse: u8) -> u32 {
        let status = e.mem.alloc(0x14);
        e.mem.set_f32(status + 8, x);
        e.mem.set_f32(status + 0xc, y);
        e.mem.set_u8(status + 0x10, handbrake);
        e.mem.set_u8(status + 0x11, reverse);
        status
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn calc_trying_to_reverse() {
        Diff::new(entry!(
            0x00e4_3780,
            hkpvehicledefaultanalogdriverinput_geometry::calc_trying_to_reverse(
                Ptr<HkpVehicleDefaultAnalogDriverInput>,
                Ptr,
                u32,
                Ptr,
                Ptr<HkpVehicleDriverInputAnalogStatus>,
                u32,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = input(e, &log, 0);
            let pressed = status(e, 0.0, 0.0, 0, 1 - case.word(0) as u8);
            let _released = status(e, 0.0, 0.0, 0, 0);
            let (this, instance, status) = (this, 0, pressed);

            let result = e.mem.alloc(4);
            args![this, result, 0u32, instance, status, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehiclelinearcastwheelcollide_geometry {
    use engine_typed::havok::vehicle_controls::HkpVehicleLinearCastWheelCollide;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehiclelinearcastwheelcollide_geometry;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SLOT_BASE: u32 = 0x0900_0000;

    fn collider(e: &mut Engine, log: &Log, phantoms: &[u32]) -> (u32, u32) {
        let this = object(e, log, SLOT_BASE, 0x40);
        let states = e.mem.alloc(0x60 * phantoms.len().max(1) as u32);
        for (i, phantom) in phantoms.iter().enumerate() {
            e.mem.set_u32(states + 0x60 * i as u32, *phantom);
        }
        e.mem.set_u32(this + 0x10, states);
        e.mem.set_i32(this + 0x14, phantoms.len() as i32);
        (this, states)
    }

    fn entries(e: &mut Engine, specs: &[(bool, f32)]) -> (u32, Vec<u32>) {
        let buffer = e.mem.alloc(0x28 + 0x40 * specs.len() as u32);
        let mut hits = Vec::new();
        for (i, (flag, fraction)) in specs.iter().enumerate() {
            let hit = e.mem.alloc(0x40);
            e.mem.set_f32(hit + 0x1c, *fraction);
            let entry = buffer + 0x28 + 0x40 * i as u32;
            e.mem.set_u32(entry, hit);
            e.mem.set_u32(entry + 8, u32::from(*flag));
            hits.push(hit);
        }
        (buffer, hits)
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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn object(e: &mut Engine, log: &Log, base: u32, size: u32) -> u32 {
        let vtable = e.mem.alloc(0x50);
        for slot in (0..0x50).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn determine_nearest_hit() {
        Diff::new(entry!(
            0x00e3_6250,
            hkpvehiclelinearcastwheelcollide_geometry::determine_nearest_hit(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                u32,
                Ptr,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (this, _) = collider(e, &log, &[]);
            let specs = [
                (false, 0.01),
                (true, 0.5),
                (true, 0.25),
                (true, 0.25),
                (true, f32::NAN),
                (true, 0.1),
            ];
            let (log, this, specs) = (&log, this, &specs);

            log_double(e, log, SLOT_BASE + 0x34, specs.len() as u32);
            let (buffer, _hits) = entries(e, specs);
            args![this, 0x55u32 + case.word(0), buffer].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicleraycastbatchingmanager_group {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicleraycastbatchingmanager_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const JOB_PREPARE: u32 = 0x00e5_cee0;

    const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b90;

    fn manager(e: &mut Engine, log: &Log, built: &[u32]) -> (u32, Vec<u32>, Vec<u32>) {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, built.len() as u32);
        e.mem.set_u16(this + 0x14, 4);
        let vtable = e.mem.alloc(0x100);
        for slot in [0x30u32, 0x3c, 0x40, 0x2c] {
            e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
            let sink = Rc::clone(log);
            let returns = built.to_vec();
            let mut known: Vec<u32> = Vec::new();
            e.register_double(SLOT_BASE + slot, move |_, a| {
                sink.borrow_mut().push((SLOT_BASE + slot, a.to_vec()));
                if !known.contains(&a[0]) {
                    known.push(a[0]);
                }
                let k = known.iter().position(|object| *object == a[0]).unwrap();
                Ret {
                    eax: if slot == 0x30 { returns[k] } else { 0 },
                    ..Ret::default()
                }
            });
        }
        let mut vehicles = Vec::new();
        let mut wheel_collides = Vec::new();
        for k in 0..built.len() as u32 {
            let vehicle = e.mem.alloc(0x40);
            let wheel_collide = e.mem.alloc(0x10);
            e.mem.set_u32(wheel_collide, vtable);
            e.mem.set_u32(vehicle + 0x3c, wheel_collide);
            e.mem.set_u32(array + 4 * k, vehicle);
            vehicles.push(vehicle);
            wheel_collides.push(wheel_collide);
        }
        (this, vehicles, wheel_collides)
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_BASE: u32 = 0x0900_0000;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STEP_VEHICLE_USING_OUTPUT: u32 = 0x00e3_9030;

    #[test]
    fn hkp_vehicle_ray_cast_batching_manager_build_and_add_cast_jobs() {
        Diff::new(entry!(0x00e4_2b50, hkpvehicleraycastbatchingmanager_group::hkp_vehicle_ray_cast_batching_manager_build_and_add_cast_jobs(Ptr, u32, u32, i32, u32, u32, u32) -> i32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let built: [u32; 2] = [3, 0];
let max_jobs: i32 = 2;


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let (this, _vehicles, _wheel_collides) = manager(e, &log, &built);
        let info = e.mem.alloc(0x100);
        e.mem.set_u32(info + 0x78, 0x7878);
        e.mem.set_u32(info + 0x7c, 0x7c7c);
        let buffer = e.mem.alloc(0x4000);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(JOB_PREPARE, move |_, a| {
            sink.borrow_mut().push((JOB_PREPARE, a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        let jobs = Rc::clone(&seen);
        e.register_double(JOB_QUEUE_ADD_JOB, move |e, a| {
            sink.borrow_mut().push((JOB_QUEUE_ADD_JOB, a.to_vec()));
            let mut fields = vec![
                u32::from(e.mem.u8(a[1])),
                u32::from(e.mem.u8(a[1] + 1)),
                u32::from(e.mem.u8(a[1] + 2)),
                u32::from(e.mem.u16(a[1] + 4)),
                u32::from(e.mem.u16(a[1] + 6)),
            ];
            fields.extend([0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28].map(|k| e.mem.u32(a[1] + k)));
            jobs.borrow_mut().push(fields);
            Ret::default()
        });
args![this, info, 0x55u32, max_jobs, 0x9000u32, 0x66u32+case.word(0), buffer].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_batching_manager_step_vehicles_using_cast_results() {
        Diff::new(entry!(0x00e4_2da0, hkpvehicleraycastbatchingmanager_group::hkp_vehicle_ray_cast_batching_manager_step_vehicles_using_cast_results(Ptr, u32, u32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10);
        let vehicle = e.mem.alloc(0x40);
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0x20, 2);
        e.mem.set_u32(vehicle + 0x1c, data);
        e.mem.set_u32(array, vehicle);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, 1);
        e.mem.set_u16(this + 0x14, 2);
        let vtable = e.mem.alloc(0x100);
        let wheel_collide = e.mem.alloc(0x10);
        e.mem.set_u32(wheel_collide, vtable);
        e.mem.set_u32(vehicle + 0x3c, wheel_collide);
        for slot in [0x3cu32, 0x40, 0x2c] {
            e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
            let sink = Rc::clone(&log);
            e.register_double(SLOT_BASE + slot, move |_, a| {
                sink.borrow_mut().push((SLOT_BASE + slot, a.to_vec()));
                Ret::default()
            });
        }
        let sink = Rc::clone(&log);
        e.register_double(STEP_VEHICLE_USING_OUTPUT, move |_, a| {
            sink.borrow_mut()
                .push((STEP_VEHICLE_USING_OUTPUT, a.to_vec()));
            Ret::default()
        });
        let router = e.mem.alloc(0x20);
        let top = e.mem.alloc(0x800);
        e.mem.set_u32(router, top);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let buffer = e.mem.alloc(0x400);

        let counts = buffer + 0xa0 + 0xc0;
        e.mem.set_u8(counts, 1);
        e.mem.set_u32(buffer + 0x48, 0x1111);
        e.mem.set_u32(buffer + 0x40, 0x2222);
args![this, 0x4444u32+case.word(0), 0xaabb_ccddu32, buffer].to_vec()
}).run().assert_same();
    }
}
mod hkpvehicleraycastwheelcollide_group {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicleraycastwheelcollide_group;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SLOT_BASE: u32 = 0x0900_0000;

    fn object_with_slots(e: &mut Engine, log: &Log, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(0x400);
        let table = e.mem.alloc(0x100);
        e.mem.set_u32(object, table);
        for &slot in slots {
            e.mem.set_u32(table + slot, SLOT_BASE + slot);
            log_callees(e, log, &[SLOT_BASE + slot]);
        }
        object
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    const ADD_OVERLAP_LISTENER: u32 = 0x00d0_7de0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PHANTOM_CONSTRUCT: u32 = 0x00cf_2cb0;

    fn memory(e: &mut Engine, log: &Log, block: u32) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = object_with_slots(e, log, &[4]);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SLOT_BASE + 4, move |_, a| {
            sink.borrow_mut().push((SLOT_BASE + 4, a.to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        (router, allocator)
    }

    fn vehicle(e: &mut Engine, wheels: u8) -> (u32, u32, u32) {
        let vehicle = e.mem.alloc(0x80);
        let data = e.mem.alloc(0xa0);
        let infos = e.mem.alloc(0xe0 * 4);
        e.mem.set_u8(data + 0x20, wheels);
        e.mem.set_u32(vehicle + 0x1c, data);
        e.mem.set_u32(vehicle + 0x48, infos);
        (vehicle, data, infos)
    }

    const REJECT_CHASSIS_LISTENER_DESTRUCTOR: u32 = 0x00e3_60f0;

    const REMOVE_OVERLAP_LISTENER: u32 = 0x00d0_7c80;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const NEGATIVE_ONE: u32 = 0x0101_a6b0;

    fn output_vehicle(e: &mut Engine) -> (u32, u32, u32, u32) {
        let (vehicle, data, infos) = vehicle(e, 2);
        let holder = e.mem.alloc(0x10);
        let rests = e.mem.alloc(0x100);
        e.mem.set_u32(holder + 8, rests);
        e.mem.set_f32(rests + 0x30 + 0x20, 0.25);
        e.mem.set_u32(vehicle + 0x34, holder);
        let parameters = e.mem.alloc(0x80);
        e.mem.set_f32(parameters + 0x28, 0.5);
        e.mem.set_u32(data + 0x8c, parameters);
        e.mem.set_f32(data + 0x84, 0.5);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(vehicle + 0x18, body);
        let info = infos + 0xe0;
        store_vec(e, info + 0x50, [10.0, 20.0, 30.0, 1.0]);
        store_vec(e, info + 0x60, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, info + 0x80, [0.0, -1.0, 0.0, 0.0]);
        (vehicle, data, info, body)
    }

    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_init() {
        Diff::new(entry!(
            0x00e4_1f30,
            hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_init(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let this = object_with_slots(e, &log, &[0x34]);
            e.mem.set_u32(this + 0xc, 0x66);
            let block = e.mem.alloc(0x100);
            let (_, _allocator) = memory(e, &log, block);
            let sink = Rc::clone(&log);
            e.register_double(SLOT_BASE + 0x34, move |e, a| {
                sink.borrow_mut().push((SLOT_BASE + 0x34, a.to_vec()));
                e.mem.set_u32(a[2], 0xabcd);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(PHANTOM_CONSTRUCT, move |e, a| {
                let mut logged = a.to_vec();
                logged.push(e.mem.u32(a[1]));
                sink.borrow_mut().push((PHANTOM_CONSTRUCT, logged));
                Ret {
                    eax: 0x6000,
                    ..Ret::default()
                }
            });
            log_callees(e, &log, &[ADD_OVERLAP_LISTENER]);
            let vehicle = e.mem.alloc(0x40);
            e.mem.set_u32(vehicle + 0x18, 0x8000 + case.word(0));
            args![this, vehicle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_destructor() {
        Diff::new(entry!(
            0x00e4_1fc0,
            hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_destructor(Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            log_callees(
                e,
                &log,
                &[REMOVE_REFERENCE, REJECT_CHASSIS_LISTENER_DESTRUCTOR],
            );
            let this = e.mem.alloc(0x40);
            for offset in (0..0x40).step_by(4) {
                e.mem.set_u32(this + offset, 0x6b6b_6b6b);
            }
            let mode = case.word(0);
            let mutate = mode == 4;
            let sink = Rc::clone(&log);
            e.register_double(REMOVE_OVERLAP_LISTENER, move |e, a| {
                sink.borrow_mut()
                    .push((REMOVE_OVERLAP_LISTENER, a.to_vec()));
                if mutate {
                    e.mem.set_u32(this + 0x10, 0x7000);
                }
                Ret::default()
            });
            let phantom = if mode == 3 { 0 } else { 0x6000 };
            let chassis = match mode {
                1 => 0x8011,
                2 => 0,
                _ => 0x8010,
            };
            e.mem.set_u32(this + 0x10, phantom);
            e.mem.set_u32(this + 0x20, chassis);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_calc_wheels_aabb() {
        Diff::new(entry!(0x00e4_2010, hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_calc_wheels_aabb(Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (vehicle, _data, infos) = vehicle(e, 3);
        let rays: [([f32; 4], [f32; 4]); 3] = [
            ([1.0, 5.0, 3.0+case.word(0) as f32, 9.0], [2.0, 4.0, 6.0, 0.0]),
            ([0.0, 7.0, 3.0, 1.0], [3.0, 3.0, 3.0, 3.0]),
            ([-1.0, 2.0, 2.0, 2.0], [2.0, 2.0, 10.0, 2.0]),
        ];
        for (k, (start, end)) in rays.into_iter().enumerate() {
            store_vec(e, infos + 0xe0 * k as u32 + 0x50, start);
            store_vec(e, infos + 0xe0 * k as u32 + 0x60, end);
        }
        let aabb = e.mem.alloc(0x20);
args![0u32, vehicle, aabb].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_collide_wheels() {
        Diff::new(entry!(
            0x00e4_20c0,
            hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_collide_wheels(
                Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let this = object_with_slots(e, &log, &[0x38, 0x3c, 0x40, 0x2c]);
            let (vehicle, _data, infos) = vehicle(e, 2);
            let sink = Rc::clone(&log);
            let answer = 0x1234 + case.word(0);
            e.register_double(SLOT_BASE + 0x38, move |e, a| {
                let mut logged = a.to_vec();
                logged.extend([0x10, 0x14, 0x20, 0x40].map(|k| e.mem.u32(a[2] + k)));
                sink.borrow_mut().push((SLOT_BASE + 0x38, logged));
                if a[1] == infos {
                    e.mem.set_u32(a[2] + 0x50, answer);
                }
                Ret::default()
            });
            let outputs = e.mem.alloc(0x200);
            args![this, 0u32, vehicle, outputs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_get_collision_output_from_cast_result() {
        Diff::new(entry!(0x00e4_2190, hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_get_collision_output_from_cast_result(Ptr, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (vehicle, _data, _, body) = output_vehicle(e);
        e.mem.set_f64(NEGATIVE_ONE, -1.0);
        let owner = e.mem.alloc(0x200);
        let collidable = owner + 0x20;
        e.mem.set_u8(collidable + 0x18, 1);
        e.mem.set_u8(collidable + 0x10, 0xe0);
        e.mem.set_f32(owner + 0x90, 7.5);
        store_vec(e, body + 0x140, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, body + 0x1c0, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, body + 0x1b0, [1.0, 0.0, 0.0, 0.0]);
        let cast = e.mem.alloc(0x80);
        store_vec(e, cast, [0.0, 1.0, 0.0, 9.0]);
        e.mem.set_f32(cast + 0x10, 0.5);
        for k in 0..8u32 {
            e.mem.set_u32(cast + 0x20 + 4 * k, 0x100 + k);
        }
        e.mem.set_u32(cast + 0x50, collidable);
        let output = e.mem.alloc(0x60);
        e.mem.set_u32(output + 0x1c, 0xdead);
args![0u32, vehicle, 1u32-case.word(0), cast, output].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_get_collision_output_without_hit() {
        Diff::new(entry!(0x00e4_23d0, hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_get_collision_output_without_hit(Ptr, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (vehicle, _, info, _) = output_vehicle(e);
        store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
        store_vec(e, info + 0x80, [0.0, -1.0, 2.0, 3.0]);
        let output = e.mem.alloc(0x60);
        for k in 0..0x18u32 {
            e.mem.set_u32(output + 4 * k, 0xdead);
        }
args![0u32, vehicle, 1u32-case.word(0), output].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_build_ray_cast_commands() {
        Diff::new(entry!(0x00e4_2460, hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_build_ray_cast_commands(Ptr, u32, u32, u32, u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let phantom = object_with_slots(e, &log, &[0x28]);
        e.mem.set_u32(phantom + 0xd0, 0xd0d0);
        e.mem.set_u32(phantom + 0xd4, 3);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, 0x66);
        e.mem.set_u32(this + 0x10, phantom);
        let (vehicle, _data, infos) = vehicle(e, 2);
        for k in 0..2u32 {
            store_vec(e, infos + 0xe0 * k + 0x50, [k as f32, 1.0, 2.0, 3.0]);
            store_vec(e, infos + 0xe0 * k + 0x60, [4.0, 5.0, k as f32, 6.0]);
        }
        let info = e.mem.alloc(0x40);
        e.mem.set_u32(info + 0x20, 0x99);
        let commands = e.mem.alloc(0x100);
args![this, vehicle, info, 0x55u32+case.word(0), commands, 0x1000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_clone() {
        Diff::new(entry!(0x00e4_2590, hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_clone(Ptr, u32, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let block = e.mem.alloc(0x40);
        let (_, _allocator) = memory(e, &log, block);
        log_callees(
            e,
            &log,
            &[ADD_REFERENCE, REMOVE_OVERLAP_LISTENER, ADD_OVERLAP_LISTENER],
        );
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, 0x31);
        let cell = e.mem.alloc(8);
        e.mem.set_u32(cell, 0x7000);
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, cell);
args![this, 0x8000u32+case.word(0), source].to_vec()
}).run().assert_same();
    }
}
mod hkpvehicleviewer_group {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicleviewer_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ENTITY_CALL_A: u32 = 0x00c9_1700;

    const ENTITY_CALL_B: u32 = 0x00c9_18e0;

    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_VIEWER_BASE_DESTRUCT: u32 = 0x00dd_cc60;

    fn memory(e: &mut Engine, log: &Log, top: u32) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, top);
        let allocator = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, table);
        e.mem.set_u32(table + 0x10, SLOT_BASE + 0x10);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_callees(e, log, &[SLOT_BASE + 0x10]);
        (router, allocator)
    }

    const SLOT_BASE: u32 = 0x0900_0000;

    #[test]
    fn releases_the_entities_and_the_array() {
        Diff::new(entry!(
            0x00d6_3cb0,
            hkpvehicleviewer_group::releases_the_entities_and_the_array(Ptr)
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
            let (_, _allocator) = memory(e, &log, 0);
            log_callees(
                e,
                &log,
                &[ENTITY_CALL_A, ENTITY_CALL_B, WORLD_VIEWER_BASE_DESTRUCT],
            );
            let this = e.mem.alloc(0x40);
            let world = e.mem.alloc(0x80);
            let entities = e.mem.alloc(8);
            e.mem.set_u32(entities, 0xe1);
            e.mem.set_u32(entities + 4, 0xe2);
            e.mem.set_u32(world + 0x6c, entities);
            e.mem.set_u32(world + 0x70, 2);
            e.mem.set_u32(this + 0x24, world);
            e.mem.set_u32(this + 0x30, 0x5000);
            e.mem.set_u32(this + 0x34, 3);
            e.mem.set_u32(this + 0x38, 4 - case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaultengine_numeric {
    use engine_typed::havok::vehicle_controls::HkpVehicleDefaultEngine;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicledefaultengine_numeric;
    use engine_typed::havok::HAVOK;
    #[test]
    fn calc_engine_info() {
        Diff::new(entry!(
            0x00e4_40a0,
            hkpvehicledefaultengine_numeric::calc_engine_info(
                Ptr<HkpVehicleDefaultEngine>,
                u32,
                u32,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x30);
            for (offset, value) in [
                (0x08, 8.0f32),
                (0x0c, 16.0),
                (0x10, 32.0),
                (0x14, 2.0),
                (0x18, 3.0),
                (0x1c, 0.5),
                (0x20, 2.5),
                (0x24, 0.5),
                (0x28, 1.5),
                (0x2c, 0.5),
            ] {
                e.mem.set_f32(this + offset, value);
            }
            let throttle_at = e.mem.alloc(4);
            e.mem.set_f32(throttle_at, 0.75);
            let rpm_at = e.mem.alloc(4);
            e.mem.set_f32(rpm_at, 2400.0);
            let output = e.mem.alloc(8);
            args![this, 1u32, 2u32 - case.word(0), throttle_at, rpm_at, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicleviewer_numeric {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicleviewer_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CIRCLE_ANGLE: u32 = 0x0107_8a5c;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NEGATIVE_HALVES: u32 = 0x010c_71e0;

    const PROCESS_ID: u32 = 0x0126_8fcc;

    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    fn viewer_fixture(e: &mut Engine, log: &Log) -> (u32, u32, u32, u32) {
        e.set_global(PROCESS_ID, 7u32);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.mem.set_f32(CIRCLE_ANGLE, 0.5);
        crate::store_vec(e, NEGATIVE_HALVES, [-0.5; 4]);
        let block = e.mem.alloc(0x80);
        let this = block + 0x20;
        let display = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(display, table);
        e.mem.set_u32(table + 0x24, SLOT_BASE + 0x24);
        e.mem.set_u32(this - 0x14, display);
        let sink = Rc::clone(log);
        e.register_double(SLOT_BASE + 0x24, move |e, a| {
            let mut logged = a.to_vec();
            for pointer in [a[1], a[2]] {
                logged.extend(crate::load_bits(e, pointer));
            }
            sink.borrow_mut().push((SLOT_BASE + 0x24, logged));
            Ret::default()
        });
        let vehicles = e.mem.alloc(8);
        let vehicle = e.mem.alloc(0x80);
        e.mem.set_u32(vehicles, vehicle);
        e.mem.set_u32(this + 4, vehicles);
        e.mem.set_u32(this + 8, 1);
        e.mem.set_u32(vehicle + 0x4c, 2);
        let infos = e.mem.alloc(0x400);
        e.mem.set_u32(vehicle + 0x48, infos);
        let data = e.mem.alloc(0xc0);
        e.mem.set_u32(vehicle + 0x1c, data);
        let parameters = e.mem.alloc(0x80);
        e.mem.set_u32(data + 0x8c, parameters);
        let axles = e.mem.alloc(8);
        e.mem.set_u8(axles, 2);
        e.mem.set_u32(data + 0x98, axles);
        e.mem.set_u32(data + 0x9c, 1);
        for wheel in 0..2u32 {
            let info = infos + 0xe0 * wheel;
            crate::store_vec(e, info, [1.0 + wheel as f32, 2.0, 3.0, 1.0]);
            crate::store_vec(e, info + 0x80, [0.0, -1.0, 0.0, 0.0]);
            e.mem.set_f32(info + 0xc4, 0.5);
            e.mem.set_f32(parameters + 0x28 * wheel, 2.0);
        }
        e.mem.set_u32(infos + 0xe0 + 0x24, 0x9000);
        let sink = Rc::clone(log);
        e.register_double(SET_AXIS_ANGLE, move |e, a| {
            sink.borrow_mut().push((SET_AXIS_ANGLE, a.to_vec()));
            let q = if a[2] == 0.5f32.to_bits() {
                [0.0, 0.0, 1.0, 0.0]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            };
            crate::store_vec(e, a[0], q);
            Ret::default()
        });
        let top = e.mem.alloc(0x100);
        let (router, _) = memory(e, log, top);
        (this, infos, top, router)
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_BASE: u32 = 0x0900_0000;

    fn memory(e: &mut Engine, log: &Log, top: u32) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, top);
        let allocator = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, table);
        e.mem.set_u32(table + 0x10, SLOT_BASE + 0x10);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_callees(e, log, &[SLOT_BASE + 0x10]);
        (router, allocator)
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

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn hkp_vehicle_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_3680,
            hkpvehicleviewer_numeric::hkp_vehicle_viewer_post_simulation_callback(Ptr, u32)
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
            let (this, _infos, _top, _router) = viewer_fixture(e, &log);
            args![this, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaultanalogdriverinput_scene {
    use engine_typed::havok::vehicle_controls::HkpVehicleDefaultAnalogDriverInput;
    use engine_typed::havok::vehicle_controls::HkpVehicleDriverInputAnalogStatus;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicledefaultanalogdriverinput_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn input(e: &mut Engine, log: &Log, auto_reverse: u8) -> u32 {
        let this = e.mem.alloc(0x18);
        e.mem.set_f32(this + 8, 0.5);
        e.mem.set_f32(this + 0xc, 2.0);
        e.mem.set_f32(this + 0x10, 0.125);
        e.mem.set_u8(this + 0x14, auto_reverse);
        let vtable = e.mem.alloc(0x20);
        for slot in (0x10..0x20).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let log = std::rc::Rc::clone(log);
            e.register_double(0x0900_0000 + slot, move |_, a| {
                log.borrow_mut().push((0x0900_0000 + slot, a.to_vec()));
                Ret::default()
            });
        }
        e.mem.set_u32(this, vtable);
        this
    }

    fn instance_with(e: &mut Engine, reversing: u8) -> u32 {
        let instance = e.mem.alloc(0xe0);
        e.mem.set_u8(instance + 0xcc, reversing);
        instance
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn status(e: &mut Engine, x: f32, y: f32, handbrake: u8, reverse: u8) -> u32 {
        let status = e.mem.alloc(0x14);
        e.mem.set_f32(status + 8, x);
        e.mem.set_f32(status + 0xc, y);
        e.mem.set_u8(status + 0x10, handbrake);
        e.mem.set_u8(status + 0x11, reverse);
        status
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn calc_accelerator_input() {
        Diff::new(entry!(
            0x00e4_3540,
            hkpvehicledefaultanalogdriverinput_scene::calc_accelerator_input(
                Ptr<HkpVehicleDefaultAnalogDriverInput>,
                u32,
                Ptr,
                Ptr<HkpVehicleDriverInputAnalogStatus>,
                u32,
            ) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let automatic = input(e, &log, 1);
            let _manual = input(e, &log, 0);
            let forward = instance_with(e, 0);
            let _backward = instance_with(e, 1);
            let pushed = status(e, 0.0, 0.5 - case.word(0) as f32, 0, 0);
            let _pulled = status(e, 0.0, -0.5, 0, 0);
            let _idle = status(e, 0.0, 0.0, 0, 0);
            args![automatic, 0u32, forward, pushed, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_driver_input() {
        Diff::new(entry!(
            0x00e4_35f0,
            hkpvehicledefaultanalogdriverinput_scene::calc_driver_input(
                Ptr<HkpVehicleDefaultAnalogDriverInput>,
                f32,
                Ptr,
                Ptr<HkpVehicleDriverInputAnalogStatus>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = input(e, &log, 1);
            for (slot, st0) in [(0x10u32, 0.5f64), (0x14, 0.25), (0x1c, -0.75)] {
                let log = std::rc::Rc::clone(&log);
                e.register_double(0x0900_0000 + slot, move |_, a| {
                    log.borrow_mut().push((0x0900_0000 + slot, a.to_vec()));
                    Ret {
                        st0,
                        ..Ret::default()
                    }
                });
            }
            let sink = std::rc::Rc::clone(&log);
            e.register_double(0x0900_0018, move |e, a| {
                sink.borrow_mut().push((0x0900_0018, a.to_vec()));
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let status = status(e, 0.0, 0.0, 1, 0);
            let output = e.mem.alloc(0x10);
            let instance = 0x1234u32;
            args![this, 0.5f32 + case.word(0) as f32, instance, status, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn steering_second_slope_keeps_positive_nan() {
        // GOG 00e436b0_29: FABS clears the input sign. The later FMULP
        // and FADDP keep the positive NaN on equal payloads.
        let mut e = Engine::new_untyped_for_test();
        let this = e.mem.alloc(48);
        let status = e.mem.alloc(32);
        for field in [this + 8, this + 12, this + 16, status + 8] {
            e.mem.set_u32(field, u32::MAX);
        }
        let result = hkpvehicledefaultanalogdriverinput_scene::calc_steering_input(
            &mut e,
            Ptr::new(this),
            3,
            3,
            Ptr::new(status),
            3,
        );
        assert_eq!(result.to_bits(), 0x7fff_ffff);
    }

    #[test]
    fn steering_slope_is_a_memory_operand_or_a_load() {
        // Above the input the slope is a memory operand (e43714): the quiet dead zone wins over
        // its signalling NaN. Below it FLD quiets the slope first (e43733), which then has the
        // larger significand.
        for (point, expected) in [(2.0f32, 0x7fc0_0022), (0.5, 0x7fc0_0123)] {
            for word in [
                engine_core::typed::MAIN_THREAD,
                engine_core::typed::OTHER_THREADS,
            ] {
                let mut e = Engine::new_untyped_for_test();
                let this = e.mem.alloc(48);
                let status = e.mem.alloc(32);
                e.mem.set_f32(this + 8, point);
                e.mem.set_u32(this + 12, 0x7f80_0123);
                e.mem.set_u32(this + 16, 0x7fc0_0022);
                e.mem.set_f32(status + 8, 1.0);
                engine_core::units::crt::set_x87_control_word(&mut e, word);
                let result = hkpvehicledefaultanalogdriverinput_scene::calc_steering_input(
                    &mut e,
                    Ptr::new(this),
                    3,
                    3,
                    Ptr::new(status),
                    3,
                );
                engine_core::units::crt::set_x87_control_word(
                    &mut e,
                    engine_core::typed::OTHER_THREADS,
                );
                assert_eq!(result.to_bits(), expected, "{word:#06x} {point}");
            }
        }
    }

    #[test]
    fn calc_steering_input() {
        Diff::new(entry!(
            0x00e4_36b0,
            hkpvehicledefaultanalogdriverinput_scene::calc_steering_input(
                Ptr<HkpVehicleDefaultAnalogDriverInput>,
                u32,
                u32,
                Ptr<HkpVehicleDriverInputAnalogStatus>,
                u32,
            ) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = input(e, &log, 1);
            let status = status(e, 1.0, 0.0, 0, 0);

            e.mem.set_f32(this + 8, 2.0 + case.word(0) as f32);
            e.mem.set_u32(this + 0xc, 0x7fff_ffff);
            e.mem.set_u32(this + 0x10, 0xffff_ffff);
            args![this, 0u32, 0u32, status, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaultsteering_scene {
    use engine_typed::havok::vehicle_controls::HkpVehicleDefaultSteering;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicledefaultsteering_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn calc_steering() {
        Diff::new(entry!(
            0x00e4_4010,
            hkpvehicledefaultsteering_scene::calc_steering(
                Ptr<HkpVehicleDefaultSteering>,
                f32,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = e.mem.alloc(0x18);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, 0x0900_0010);
            e.mem.set_u32(this, vtable);
            let flags = e.mem.alloc(8);
            e.mem.set_u8(flags, 1);
            e.mem.set_u8(flags + 2, 1);
            e.mem.set_u32(this + 0x10, flags);
            e.mem.set_u32(this + 0x14, 3);
            let angles = e.mem.alloc(0x10);
            for i in 0..3 {
                e.mem.set_f32(angles + 4 * i, 9.0);
            }
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + 4, angles);
            let sink = std::rc::Rc::clone(&log);
            e.register_double(0x0900_0010, move |e, a| {
                sink.borrow_mut().push((0x0900_0010, a.to_vec()));
                e.mem.set_f32(a[4], 0.75);
                Ret::default()
            });
            args![
                this,
                0.25f32 + case.word(0) as f32,
                0x1111u32,
                0x2222u32,
                output
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaultsuspension_scene {
    use engine_typed::havok::vehicle_controls::HkpVehicleDefaultSuspension;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicledefaultsuspension_scene;
    const MOTION_GET_MASS: u32 = 0x00c8_6430;

    fn rig(e: &mut Engine, speed: f32) -> (u32, u32, u32, u32, u32) {
        let this = e.mem.alloc(0x20);
        let params = e.mem.alloc(0x60);
        e.mem.set_f32(params + 0x20, 1.0);
        e.mem.set_f32(params + 0x30 + 0x20, 5.0);
        let springs = e.mem.alloc(0x18);
        e.mem.set_f32(springs, 100.0);
        e.mem.set_f32(springs + 4, 10.0);
        e.mem.set_f32(springs + 8, 20.0);
        e.mem.set_u32(this + 8, params);
        e.mem.set_u32(this + 0x14, springs);
        let body = e.mem.alloc(0x200);
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0x20, 2);
        let instance = e.mem.alloc(0x40);
        e.mem.set_u32(instance + 0x18, body);
        e.mem.set_u32(instance + 0x1c, data);
        let records = e.mem.alloc(0x100);
        e.mem.set_u32(records + 0x24, 1);
        e.mem.set_f32(records + 0x48, 0.25);
        e.mem.set_f32(records + 0x4c, speed);
        e.mem.set_f32(records + 0x50, 2.0);
        let forces = e.mem.alloc(0x10);
        e.mem.set_f32(forces + 4, 7.0);
        e.register_double(MOTION_GET_MASS, move |_, a| {
            assert_eq!(a, [body + 0xe0]);
            Ret {
                st0: 2.0,
                ..Ret::default()
            }
        });
        (this, instance, records, forces, body)
    }

    #[test]
    fn calc_suspension() {
        Diff::new(entry!(
            0x00e3_97f0,
            hkpvehicledefaultsuspension_scene::calc_suspension(
                Ptr<HkpVehicleDefaultSuspension>,
                u32,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (this, instance, records, forces, _) = rig(e, -4.0 + case.word(0) as f32);
            args![this, 0u32, instance, records, forces].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaulttransmission_scene {
    use engine_typed::havok::vehicle_controls::HkpVehicleDefaultTransmission;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicledefaulttransmission_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn transmission(e: &mut Engine, log: &Log) -> u32 {
        let this = e.mem.alloc(0x34);
        let vtable = e.mem.alloc(0x30);
        for slot in (0x0c..0x30).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let log = std::rc::Rc::clone(log);
            e.register_double(0x0900_0000 + slot, move |_, a| {
                log.borrow_mut().push((0x0900_0000 + slot, a.to_vec()));
                Ret::default()
            });
        }
        e.mem.set_u32(this, vtable);
        e.mem.set_f32(this + 8, 1000.0);
        e.mem.set_f32(this + 0xc, 3000.0);
        e.mem.set_f32(this + 0x10, 2.0);
        e.mem.set_f32(this + 0x14, 0.5);
        e.mem.set_f32(this + 0x18, 3.0);
        let gears = e.mem.alloc(0x10);
        for (i, ratio) in [0.5f32, 1.5, 2.5].iter().enumerate() {
            e.mem.set_f32(gears + 4 * i as u32, *ratio);
        }
        e.mem.set_u32(this + 0x1c, gears);
        e.mem.set_u32(this + 0x20, 3);
        let wheels = e.mem.alloc(8);
        e.mem.set_f32(wheels, 0.5);
        e.mem.set_f32(wheels + 4, 0.25);
        e.mem.set_u32(this + 0x28, wheels);
        e.mem.set_u32(this + 0x2c, 2);
        this
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn answer(e: &mut Engine, log: &Log, slot: u32, st0: f64) {
        let log = std::rc::Rc::clone(log);
        e.register_double(0x0900_0000 + slot, move |_, a| {
            log.borrow_mut().push((0x0900_0000 + slot, a.to_vec()));
            Ret {
                st0,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn calc_transmission() {
        Diff::new(entry!(
            0x00e4_3c80,
            hkpvehicledefaulttransmission_scene::calc_transmission(
                Ptr<HkpVehicleDefaultTransmission>,
                f32,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = transmission(e, &log);
            answer(e, &log, 0x10, 4.0);
            answer(e, &log, 0x14, 7.5);
            let sink = std::rc::Rc::clone(&log);
            e.register_double(0x0900_0018, move |e, a| {
                sink.borrow_mut().push((0x0900_0018, a.to_vec()));
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let torques = e.mem.alloc(8);
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(output + 8, torques);
            let instance = 0x1234u32;
            args![this, 0.25f32 + case.word(0) as f32, instance, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_transmission_rpm() {
        Diff::new(entry!(
            0x00e4_3d40,
            hkpvehicledefaulttransmission_scene::calc_transmission_rpm(
                Ptr<HkpVehicleDefaultTransmission>,
                Ptr,
                Ptr,
            ) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = transmission(e, &log);
            answer(e, &log, 0x20, 3.0 + case.word(0) as f64);

            let ratios = e.mem.alloc(0x20);
            for (i, ratio) in [0.5f32, 0.25, 1.0, 1.0, 1.0].iter().enumerate() {
                e.mem.set_f32(ratios + 4 * i as u32, *ratio);
            }
            e.mem.set_u32(this + 0x28, ratios);
            let infos = e.mem.alloc(0x500);
            for wheel in 0..5u32 {
                e.mem
                    .set_f32(infos + 0xe0 * wheel + 0xc0, (wheel + 1) as f32);
            }
            let data = e.mem.alloc(0x40);
            e.mem.set_u8(data + 0x20, 5);
            let instance = e.mem.alloc(0x60);
            e.mem.set_u32(instance + 0x1c, data);
            e.mem.set_u32(instance + 0x48, infos);
            let output = e.mem.alloc(0x20);

            let _expected = 13.0 * 60.0 / (2.0 * std::f32::consts::PI) * 3.0;
            args![this, instance, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaultvelocitydamper_scene {
    use engine_typed::havok::vehicle_controls::HkpVehicleDefaultVelocityDamper;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicledefaultvelocitydamper_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;

    #[test]
    fn apply_velocity_damping() {
        Diff::new(entry!(
            0x00e4_3ae0,
            hkpvehicledefaultvelocitydamper_scene::apply_velocity_damping(
                Ptr<HkpVehicleDefaultVelocityDamper>,
                f32,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let normal: f32 = 0.5;
            let dt: f32 = 0.25 + case.word(0) as f32;
            let spin: [f32; 4] = [1.0, 2.0, 3.0, 4.0];
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.mem.alloc(0x14);
            e.mem.set_f32(this + 8, normal);
            e.mem.set_f32(this + 0xc, 2.0);
            e.mem.set_f32(this + 0x10, 2.0);
            let body = e.mem.alloc(0x200);
            for (i, lane) in spin.iter().enumerate() {
                e.mem.set_f32(body + 0x1c0 + 4 * i as u32, *lane);
            }
            let instance = e.mem.alloc(0x40);
            e.mem.set_u32(instance + 0x18, body);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(SET_ANGULAR_VELOCITY, move |e, a| {
                let vector: [f32; 4] = std::array::from_fn(|i| e.mem.f32(a[1] + 4 * i as u32));
                sink.borrow_mut().push((a[0], vector));
                Ret::default()
            });
            args![this, dt, instance].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehiclefrictionsolver_scene {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehiclefrictionsolver_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const POW: u32 = 0x00ec_9b00;

    fn description(e: &mut Engine) -> u32 {
        let d = e.mem.alloc(0xb0);
        let set = |e: &mut Engine, index: u32, value: f32| e.mem.set_f32(d + 4 * index, value);
        set(e, 0, 3.0);
        set(e, 4, 1.0);
        set(e, 0x10, 1.0);
        set(e, 13, 1.0);
        set(e, 0x22, 2.0);
        set(e, 0x24, 1.5);
        set(e, 0x25, 2.0);
        set(e, 0x26, 4.0);
        set(e, 0x27, 4.0);
        set(e, 0x28, 8.0);
        set(e, 0x29, 0.5);
        d
    }

    #[test]
    fn hk_vehicle_friction_description_init_values() {
        Diff::new(entry!(
            0x00e5_93f0,
            hkpvehiclefrictionsolver_scene::hk_vehicle_friction_description_init_values(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let d = description(e);
            e.mem.set_f32(d, 3.0 + case.word(0) as f32);
            let p = e.mem.alloc(0x100);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(POW, move |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                let y = f64::from_bits(u64::from(a[2]) | (u64::from(a[3]) << 32));
                sink.borrow_mut().push((x, y));
                Ret {
                    st0: x.powf(y),
                    ..Ret::default()
                }
            });
            args![d, p].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehiclelinearcastbatchingmanager_scene {
    use engine_typed::havok::vehicle_controls::HkpVehicleLinearCastBatchingManager;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehiclelinearcastbatchingmanager_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn collider(e: &mut Engine, log: &Log, base: u32, casts: u32) -> u32 {
        let vtable = e.mem.alloc(0x50);
        for slot in (0..0x50).step_by(4) {
            let answer = if slot == 0x30 || slot == 0x38 {
                casts
            } else {
                0
            };
            log_double(e, log, base + slot, answer);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let collider = e.mem.alloc(0x10);
        e.mem.set_u32(collider, vtable);
        collider
    }

    fn make_manager(e: &mut Engine, vehicles: &[u32], total_wheels: u16) -> u32 {
        let manager = e.mem.alloc(0x18);
        let list = e.mem.alloc(4 * vehicles.len().max(1) as u32);
        for (i, vehicle) in vehicles.iter().enumerate() {
            e.mem.set_u32(list + 4 * i as u32, *vehicle);
        }
        e.mem.set_u32(manager + 8, list);
        e.mem.set_u32(manager + 0xc, vehicles.len() as u32);
        e.mem.set_u16(manager + 0x14, total_wheels);
        manager
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn vehicle(e: &mut Engine, wheels: u8, collide: u32) -> u32 {
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0x20, wheels);
        let vehicle = e.mem.alloc(0x60);
        e.mem.set_u32(vehicle + 0x1c, data);
        e.mem.set_u32(vehicle + 0x3c, collide);
        vehicle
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

    #[test]
    fn the_cast_total_adds_every_colliders_answer() {
        Diff::new(entry!(0x00e4_2fe0, hkpvehiclelinearcastbatchingmanager_scene::the_cast_total_adds_every_colliders_answer(Ptr<HkpVehicleLinearCastBatchingManager>) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let first = collider(e, &log, 0x0900_0000, 3);
        let second = collider(e, &log, 0x0900_1000, 4);
        let one = vehicle(e, 2, first);
        let two = vehicle(e, 2, second);
        let manager = make_manager(e, &[one, if case.word(0)==0 {two} else {one}], 4);
args![manager].to_vec()
}).run().assert_same();
    }
}
mod hkpvehiclelinearcastwheelcollide_scene {
    use engine_typed::havok::vehicle_controls::HkpVehicleLinearCastWheelCollide;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehiclelinearcastwheelcollide_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CYLINDER_SHAPE_CONSTRUCTOR: u32 = 0x00d5_7aa0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SIGN_MASK_XYZ: u32 = 0x010c_4c00;

    fn install_allocator(e: &mut Engine, log: &Log, blocks: &[u32]) -> u32 {
        let allocator = object(e, log, ALLOCATOR_BASE, 0x10);
        let blocks = blocks.to_vec();
        let sink = Rc::clone(log);
        let mut next = 0usize;
        e.register_double(ALLOCATOR_BASE + 4, move |_, a| {
            sink.borrow_mut().push((ALLOCATOR_BASE + 4, a.to_vec()));
            let block = blocks[next.min(blocks.len() - 1)];
            next += 1;
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    const ALLOCATOR_BASE: u32 = 0x0900_8000;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn object(e: &mut Engine, log: &Log, base: u32, size: u32) -> u32 {
        let vtable = e.mem.alloc(0x50);
        for slot in (0..0x50).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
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

    const SLOT_BASE: u32 = 0x0900_0000;

    fn collider(e: &mut Engine, log: &Log, phantoms: &[u32]) -> (u32, u32) {
        let this = object(e, log, SLOT_BASE, 0x40);
        let states = e.mem.alloc(0x60 * phantoms.len().max(1) as u32);
        for (i, phantom) in phantoms.iter().enumerate() {
            e.mem.set_u32(states + 0x60 * i as u32, *phantom);
        }
        e.mem.set_u32(this + 0x10, states);
        e.mem.set_i32(this + 0x14, phantoms.len() as i32);
        (this, states)
    }

    const BOUNDING_VOLUME_DATA_CONSTRUCTOR: u32 = 0x00d0_1a60;

    const COLLIDABLE_MINUS_ONE: u32 = 0x0101_2054;

    fn set_lanes(e: &mut Engine, at: u32, values: [f32; 4]) {
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *value);
        }
    }

    const GET_POINT_VELOCITY: u32 = 0x00ca_0c40;

    fn output_vehicle(e: &mut Engine, axis: [f32; 4]) -> u32 {
        let vehicle = new_instance(e, 1);
        let data = e.mem.u32(vehicle + 0x1c);
        e.mem.set_f32(data + 0x84, 2.0);
        let entry = suspension(e, vehicle, 0);
        e.mem.set_f32(entry + 0x20, 3.0);
        let record = info(e, vehicle, 0);
        set_lanes(e, record + 0x80, axis);
        vehicle
    }

    fn info(e: &Engine, instance: u32, wheel: u32) -> u32 {
        e.mem.u32(instance + 0x48) + 0xe0 * wheel
    }

    fn new_instance(e: &mut Engine, wheels: u8) -> u32 {
        let n = u32::from(wheels).max(1);
        let instance = e.mem.alloc(0x80);
        let data = e.mem.alloc(0x100);
        e.mem.set_u8(data + 0x20, wheels);
        let params = e.mem.alloc(0x28 * n);
        e.mem.set_u32(data + 0x8c, params);
        let suspension = e.mem.alloc(0x20);
        let lengths = e.mem.alloc(0x30 * n);
        e.mem.set_u32(suspension + 8, lengths);
        let info = e.mem.alloc(0xe0 * n);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(instance + 0x18, body);
        e.mem.set_u32(instance + 0x1c, data);
        e.mem.set_u32(instance + 0x34, suspension);
        e.mem.set_u32(instance + 0x48, info);
        instance
    }

    fn suspension(e: &Engine, instance: u32, wheel: u32) -> u32 {
        e.mem.u32(e.mem.u32(instance + 0x34) + 8) + 0x30 * wheel
    }

    fn params(e: &Engine, instance: u32, wheel: u32) -> u32 {
        e.mem.u32(e.mem.u32(instance + 0x1c) + 0x8c) + 0x28 * wheel
    }

    const SIGN_MASK_ALL: u32 = 0x010c_44d0;

    const CALC_AABB: u32 = 0x00d2_6230;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const ROTATION_SET: u32 = 0x00cb_2d90;

    const CALC_AABB_OF_WHEEL: u32 = 0x00e3_6700;

    const SET_AABB: u32 = 0x00cf_24a0;

    const UPDATE_WHEEL_STATE: u32 = 0x00e3_67d0;

    const COLLECTOR_DISTANCE: u32 = 0x0104_da48;

    const COLLIDABLE_CONSTRUCTOR: u32 = 0x00cd_2d80;

    const LINEAR_CAST: u32 = 0x00cf_2880;

    const ROOT_CD_POINT_ASSIGN: u32 = 0x0062_12c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const INITIAL_TOLERANCE: u32 = 0x0104_da4c;

    const LISTENER_DESTRUCTOR: u32 = 0x00e3_60f0;

    const REMOVE_OVERLAP_LISTENER: u32 = 0x00d0_7c80;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const AABB_PHANTOM_CONSTRUCTOR: u32 = 0x00cf_2cb0;

    const ADD_OVERLAP_LISTENER: u32 = 0x00d0_7de0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CREATE_WHEEL_SHAPE: u32 = 0x00e3_6120;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    #[test]
    fn create_wheel_shape() {
        Diff::new(entry!(
            0x00e3_6120,
            hkpvehiclelinearcastwheelcollide_scene::create_wheel_shape(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                f32,
                f32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for lane in 0..3 {
                e.mem.set_u32(SIGN_MASK_XYZ + 4 * lane, 0x8000_0000);
            }
            let block = e.mem.alloc(0x60);
            let _allocator = install_allocator(e, &log, &[block]);
            let sink = Rc::clone(&log);
            e.register_double(CYLINDER_SHAPE_CONSTRUCTOR, move |e, a| {
                let mut words = a.to_vec();
                for vector in [a[1], a[2]] {
                    words.extend((0..4).map(|i| e.mem.u32(vector + 4 * i)));
                }
                sink.borrow_mut().push((CYLINDER_SHAPE_CONSTRUCTOR, words));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let this = e.mem.alloc(0x40);
            args![this, 2.0f32 + case.word(0) as f32, 0.25f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_num_commands() {
        Diff::new(entry!(
            0x00e3_63a0,
            hkpvehiclelinearcastwheelcollide_scene::get_num_commands(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                u32,
            ) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let first = object(e, &log, 0x0900_1000, 0x100);
            let second = object(e, &log, 0x0900_2000, 0x100);
            e.mem.set_i32(first + 0xd4, 5);
            e.mem.set_i32(second + 0xd4, 7);
            let (this, _) = collider(e, &log, &[first, second]);
            args![this, 0xaabb_cc01u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_linear_cast_commands() {
        Diff::new(entry!(
            0x00e3_63d0,
            hkpvehiclelinearcastwheelcollide_scene::build_linear_cast_commands(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> i32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(COLLIDABLE_MINUS_ONE, 0xbf80_0000);
            log_double(e, &log, BOUNDING_VOLUME_DATA_CONSTRUCTOR, 0);
            let first = object(e, &log, 0x0900_1000, 0x100);
            let second = object(e, &log, 0x0900_2000, 0x100);
            for (phantom, collidables) in [(first, vec![0xc0u32, 0xc1]), (second, vec![0xc2])] {
                let data = e.mem.alloc(8);
                for (i, collidable) in collidables.iter().enumerate() {
                    e.mem.set_u32(data + 4 * i as u32, *collidable);
                }
                e.mem.set_u32(phantom + 0xd0, data);
                e.mem.set_i32(phantom + 0xd4, collidables.len() as i32);
            }
            let (this, states) = collider(e, &log, &[first, second]);
            for (wheel, shape) in [0x1111u32, 0x2222].iter().enumerate() {
                let state = states + 0x60 * wheel as u32;
                e.mem.set_u32(state + 4, *shape);
                set_lanes(e, state + 0x40, [1.0 + wheel as f32, 2.0, 3.0, 4.0]);
                set_lanes(e, state + 0x50, [5.0, 6.0, 7.0 + wheel as f32, 8.0]);
            }
            let records = e.mem.alloc(0xa0);
            let inputs = e.mem.alloc(0xc0);
            let outputs = 0x5000_0000u32 + case.word(0) * 16;
            args![this, 1u32, 2u32, records, inputs, outputs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_collision_output_from_cast_result() {
        Diff::new(entry!(
            0x00e3_6510,
            hkpvehiclelinearcastwheelcollide_scene::get_collision_output_from_cast_result(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
                u32,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vehicle = output_vehicle(e, [0.0, 0.0, -4.0 + case.word(0) as f32, 0.0]);
            let block = e.mem.alloc(0x200);
            let body = block + 0x100;
            let other = block + 0xe0;
            e.mem.set_u8(body + 0x18, 1);
            e.mem.set_i8(body + 0x10, -0x20);
            e.mem.set_f32(other + 0x90, 7.0);
            let cast = e.mem.alloc(0x60);
            set_lanes(e, cast, [1.0, 2.0, 3.0, 4.0]);
            set_lanes(e, cast + 0x10, [0.0, 0.0, 1.0, 0.5]);
            e.mem.set_u32(cast + 0x48, body);
            e.mem.set_u32(cast + 0x4c, 0x4242);
            let chassis = e.mem.u32(vehicle + 0x18);
            let sink = Rc::clone(&log);
            e.register_double(GET_POINT_VELOCITY, move |e, a| {
                sink.borrow_mut().push((GET_POINT_VELOCITY, a.to_vec()));
                let z = if a[0] == chassis { 5.0 } else { 1.0 };
                for (i, lane) in [0.0f32, 0.0, z, 0.0].iter().enumerate() {
                    e.mem.set_f32(a[2] + 4 * i as u32, *lane);
                }
                Ret::default()
            });
            let out = e.mem.alloc(0x60);
            let this = e.mem.alloc(0x40);
            args![this, vehicle, 0u32, cast, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_collision_output_without_hit() {
        Diff::new(entry!(
            0x00e3_6670,
            hkpvehiclelinearcastwheelcollide_scene::get_collision_output_without_hit(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
                u32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let vehicle = output_vehicle(e, [1.0, -2.0, 3.0, 9.0]);
            let record = info(e, vehicle, 0);
            set_lanes(e, record + 0x60, [1.5, 2.5, 3.5, 4.5]);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK_ALL + 4 * lane, 0x8000_0000);
            }
            let entry = suspension(e, vehicle, 0);
            e.mem.set_u32(entry + 0x20, 0x7f80_0001);
            let out = e.mem.alloc(0x60);
            e.mem.set_u32(out + 0x24, 0x99);
            e.mem.set_u32(out + 0x1c, 0x1234 + case.word(0));
            let this = e.mem.alloc(0x40);
            args![this, vehicle, 0u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aabb_of_wheel() {
        Diff::new(entry!(
            0x00e3_6700,
            hkpvehiclelinearcastwheelcollide_scene::calc_aabb_of_wheel(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
                u32,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vehicle = new_instance(e, 1);
            let wheel = params(e, vehicle, 0);
            e.mem.set_f32(wheel, 0.5);
            e.mem.set_f32(wheel + 8, 0.25);
            let entry = suspension(e, vehicle, 0);
            e.mem.set_f32(entry + 0x20, 1.5);
            let (this, _states) = collider(e, &log, &[0]);
            let sink = Rc::clone(&log);
            e.register_double(CALC_AABB, move |e, a| {
                let mut words = a.to_vec();
                for vector in [a[1], a[2]] {
                    words.extend((0..4).map(|i| e.mem.u32(vector + 4 * i)));
                }
                sink.borrow_mut().push((CALC_AABB, words));
                Ret::default()
            });
            let aabb = e.mem.alloc(0x20);
            args![this, vehicle, 0x4400u32 + case.word(0), aabb].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_wheel_state() {
        Diff::new(entry!(
            0x00e3_67d0,
            hkpvehiclelinearcastwheelcollide_scene::update_wheel_state(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vehicle = new_instance(e, 1);
            let record = info(e, vehicle, 0);
            set_lanes(e, record + 0x50, [1.0 + case.word(0) as f32, 2.0, 3.0, 4.0]);
            set_lanes(e, record + 0x80, [0.5, 1.0, 2.0, 4.0]);
            let entry = suspension(e, vehicle, 0);
            e.mem.set_f32(entry + 0x20, 2.0);
            let (this, _states) = collider(e, &log, &[0]);
            log_double(e, &log, ROTATION_SET, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            args![this, vehicle, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_before_collision_detection() {
        Diff::new(entry!(
            0x00e3_6950,
            hkpvehiclelinearcastwheelcollide_scene::update_before_collision_detection(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for address in [UPDATE_WHEEL_STATE, CALC_AABB_OF_WHEEL, SET_AABB] {
                log_double(e, &log, address, 0);
            }
            let (this, _) = collider(e, &log, &[0x11, 0x22]);
            args![this, 0x6000u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_single_wheel() {
        Diff::new(entry!(
            0x00e3_69d0,
            hkpvehiclelinearcastwheelcollide_scene::cast_single_wheel(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
                u32,
                u32,
                Ptr,
            ) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let hit_found: bool = true;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(COLLECTOR_DISTANCE, 0x7f7f_ffee);
            let (this, states) = collider(e, &log, &[0, 0x7a7a]);
            e.mem.set_u32(this + 0xc, 0xabcd);
            e.mem.set_f32(this + 0x2c, 0.125);
            e.mem.set_f32(this + 0x30, 0.5);
            let state = states + 0x60;
            e.mem.set_u32(state + 4, 0x7777);
            set_lanes(e, state + 0x50, [9.0, 8.0, 7.0, 6.0]);
            log_double(e, &log, COLLIDABLE_CONSTRUCTOR, 0);
            log_double(e, &log, ROOT_CD_POINT_ASSIGN, 0);
            let sink = Rc::clone(&log);
            e.register_double(LINEAR_CAST, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[1] + 0x1c));
                words.extend((0..4).map(|i| e.mem.u32(a[2] + 4 * i)));
                words.extend([0x10, 0x14].map(|offset| e.mem.u32(a[2] + offset)));
                words.extend([0, 4, 0x2c, 0x30].map(|offset| e.mem.u32(a[3] + offset)));
                sink.borrow_mut().push((LINEAR_CAST, words));
                if hit_found {
                    e.mem.set_u32(a[3] + 0x30, 1);
                }
                Ret::default()
            });
            let found = e.mem.alloc(8);
            e.mem.set_u8(found, 0x55);
            let hit = e.mem.alloc(0x40);
            args![this, found, 0u32, 0xff01u32 + case.word(0), hit].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_phantoms() {
        Diff::new(entry!(
            0x00e3_6ab0,
            hkpvehiclelinearcastwheelcollide_scene::get_phantoms(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let _allocator = install_allocator(e, &log, &[0]);
            let (this, _) = collider(e, &log, &[0x111, 0x222 + case.word(0)]);
            let array = e.mem.alloc(0xc);
            let data = e.mem.alloc(4);
            e.mem.set_u32(data, 0x99);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 1);
            e.mem.set_u32(array + 8, 1);
            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let array = a[1];
                let size = e.mem.u32(array + 4);
                let old = e.mem.u32(array);
                let new = e.mem.alloc(0x40);
                for i in 0..size {
                    let word = e.mem.u32(old + 4 * i);
                    e.mem.set_u32(new + 4 * i, word);
                }
                e.mem.set_u32(array, new);
                e.mem.set_u32(array + 8, 8);
                Ret::default()
            });
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destructor() {
        Diff::new(entry!(
            0x00e3_6b80,
            hkpvehiclelinearcastwheelcollide_scene::destructor(
                Ptr<HkpVehicleLinearCastWheelCollide>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let _allocator = install_allocator(e, &log, &[0]);
            for address in [
                REMOVE_REFERENCE,
                REMOVE_OVERLAP_LISTENER,
                LISTENER_DESTRUCTOR,
            ] {
                log_double(e, &log, address, 0);
            }
            let phantoms = [e.mem.alloc(0x20), e.mem.alloc(0x20)];

            e.mem.set_u16(phantoms[0] + 4, 0xe0);
            let (this, states) = collider(e, &log, &phantoms);
            e.mem.set_u32(states + 4, 0xa1);
            e.mem.set_u32(states + 0x60 + 4, 0xa2);
            e.mem.set_u16(this + 4, 0x34);
            e.mem.set_u32(this + 0x18, 2 - case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init() {
        Diff::new(entry!(
            0x00e3_6cc0,
            hkpvehiclelinearcastwheelcollide_scene::init(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let blocks = [e.mem.alloc(0xe0), e.mem.alloc(0xe0)];
            let _allocator = install_allocator(e, &log, &blocks);
            let vehicle = new_instance(e, 2 - case.word(0) as u8);
            for wheel in 0..2u32 {
                let at = params(e, vehicle, wheel);
                e.mem.set_f32(at, 0.5 + wheel as f32);
                e.mem.set_f32(at + 8, 0.25 + wheel as f32);
            }
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x18, 0x8000_0000);
            e.mem.set_u32(this + 0xc, 0xabcd);
            let states = e.mem.alloc(0xc0);
            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                e.mem.set_u32(a[1], states);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            let mut made = 0u32;
            e.register_double(CREATE_WHEEL_SHAPE, move |_, a| {
                sink.borrow_mut().push((CREATE_WHEEL_SHAPE, a.to_vec()));
                made += 1;
                Ret {
                    eax: 0x5100 + made,
                    ..Ret::default()
                }
            });
            for address in [UPDATE_WHEEL_STATE, CALC_AABB_OF_WHEEL, ADD_OVERLAP_LISTENER] {
                log_double(e, &log, address, 0);
            }
            let sink = Rc::clone(&log);
            e.register_double(AABB_PHANTOM_CONSTRUCTOR, move |_, a| {
                sink.borrow_mut()
                    .push((AABB_PHANTOM_CONSTRUCTOR, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            args![this, vehicle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clone_wheel_collide() {
        Diff::new(entry!(
            0x00e3_6e20,
            hkpvehiclelinearcastwheelcollide_scene::clone_wheel_collide(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                Ptr,
                Ptr,
            ) -> Ptr<
                HkpVehicleLinearCastWheelCollide,
            >
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(INITIAL_TOLERANCE, 0x3400_0000);
            let block = e.mem.alloc(0x34);
            let _allocator = install_allocator(e, &log, &[block]);
            for address in [ADD_REFERENCE, REMOVE_OVERLAP_LISTENER, ADD_OVERLAP_LISTENER] {
                log_double(e, &log, address, 0);
            }
            let new_states = e.mem.alloc(0xc0);
            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                e.mem.set_u32(a[1], new_states);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let (this, states) = collider(e, &log, &[0xaa, 0xbb]);
            e.mem.set_u32(states + 4, 0xc1);
            e.mem.set_u32(states + 0x60 + 4, 0xc2);
            e.mem.set_u32(this + 0xc, 0x1234);
            e.mem.set_u32(this + 0x2c, 0x7f80_0001);
            e.mem.set_u32(this + 0x30, 0x3f00_0000);
            let phantom_data = e.mem.alloc(8);
            e.mem.set_u32(phantom_data, 0x601);
            e.mem.set_u32(phantom_data + 4, 0x602);
            let phantoms = e.mem.alloc(0xc);
            e.mem.set_u32(phantoms, phantom_data);
            args![this, 0x7000u32 + case.word(0), phantoms].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehiclemanager_scene {
    use engine_typed::havok::vehicle_controls::HkpVehicleManager;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehiclemanager_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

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

    fn make_manager(e: &mut Engine, vehicles: &[u32], capacity: u32, flags: u32) -> (u32, u32) {
        let manager = e.mem.alloc(0x14);
        let data = e.mem.alloc(4 * capacity.max(vehicles.len() as u32 + 4));
        for (i, vehicle) in vehicles.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *vehicle);
        }
        e.mem.set_u32(manager + 8, data);
        e.mem.set_u32(manager + 0xc, vehicles.len() as u32);
        e.mem.set_u32(manager + 0x10, capacity | flags);
        (manager, data)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    fn vehicle(e: &mut Engine, wheels: u8, log: &Log) -> u32 {
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0x20, wheels);
        let collide_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(collide_vtable + 0x10, 0x0900_0010);
        let collide = e.mem.alloc(0x10);
        e.mem.set_u32(collide, collide_vtable);
        log_double(e, log, 0x0900_0010, 0);
        let vehicle = e.mem.alloc(0x60);
        e.mem.set_u32(vehicle + 0x1c, data);
        e.mem.set_u32(vehicle + 0x3c, collide);
        vehicle
    }

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn router(e: &mut Engine, top: u32, allocator: u32) -> u32 {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, top);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        router
    }

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const VEHICLE_STEP_USING_WHEEL_COLLIDE_OUTPUT: u32 = 0x00e3_9030;

    const VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION: u32 = 0x00e3_7940;

    #[test]
    fn remove_vehicle() {
        Diff::new(entry!(
            0x00e4_26b0,
            hkpvehiclemanager_scene::remove_vehicle(Ptr<HkpVehicleManager>, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, REMOVE_REFERENCE, 0);
            let (manager, _data) = make_manager(e, &[0x11, 0x22, 0x33], 4, 0);
            args![manager, 0x11u32 + case.word(0) * 0x11].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destruction_releases_every_vehicle_and_frees_owned_memory() {
        Diff::new(entry!(
            0x00e4_2740,
            hkpvehiclemanager_scene::destruction_releases_every_vehicle_and_frees_owned_memory(
                Ptr<HkpVehicleManager>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, REMOVE_REFERENCE, 0);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, 0x0900_0010);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            log_double(e, &log, 0x0900_0010, 0);
            router(e, 0, allocator);
            let (manager, _data) = make_manager(e, &[0x11, 0x22], 6 - case.word(0), 0x4000_0000);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn step_vehicles() {
        Diff::new(entry!(
            0x00e4_27b0,
            hkpvehiclemanager_scene::step_vehicles(Ptr<HkpVehicleManager>, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION, 0);
            log_double(e, &log, VEHICLE_STEP_USING_WHEEL_COLLIDE_OUTPUT, 0);
            log_double(e, &log, ARRAY_RESERVE, 0);
            let allocator = 0x7777_0000;
            let _router_address = router(e, 0x5000, allocator);
            let first = vehicle(e, 4, &log);
            let second = vehicle(e, 8, &log);
            let (manager, _) = make_manager(e, &[first, second], 2, 0);
            let step = e.mem.alloc(0x20);
            e.mem.set_f32(step + 8, 0.25 + case.word(0) as f32);
            args![manager, step].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpvehicledefaultbrake_vehicle_motion {
    use engine_typed::havok::vehicle_controls::HkpVehicleDefaultBrake;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_controls::hkpvehicledefaultbrake_vehicle_motion;
    use engine_typed::havok::HAVOK;
    #[test]
    fn calc_breaking_info() {
        Diff::new(entry!(
            0x00e3_98c0,
            hkpvehicledefaultbrake_vehicle_motion::calc_breaking_info(
                Ptr<HkpVehicleDefaultBrake>,
                f32,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let min_time = 0.25f32;
            let timer = 1.0f32;
            let this = e.mem.alloc(0x18);
            let properties = e.mem.alloc(0x18);
            e.mem.set_f32(properties, 100.0);
            e.mem.set_f32(properties + 4, 0.25);
            e.mem.set_u8(properties + 8, 1);
            e.mem.set_f32(properties + 0xc, 1.0);
            e.mem.set_f32(properties + 0xc + 4, 0.4);
            e.mem.set_u32(this + 8, properties);
            e.mem.set_f32(this + 0x14, min_time);
            let data = e.mem.alloc(0xa0);
            e.mem.set_u8(data + 0x20, 2);
            let parameters = e.mem.alloc(0x50);
            e.mem.set_f32(parameters, 2.0);
            e.mem.set_f32(parameters + 4, 5.0);
            e.mem.set_f32(parameters + 0x28, 1.0);
            e.mem.set_f32(parameters + 0x28 + 4, 1.0);
            e.mem.set_u32(data + 0x8c, parameters);
            let infos = e.mem.alloc(0x1c0);
            e.mem.set_f32(infos + 0xc0, 3.0);
            e.mem.set_f32(infos + 0xe0 + 0xc0, -1.0);
            let instance = e.mem.alloc(0x60);
            e.mem.set_u32(instance + 0x1c, data);
            e.mem.set_u32(instance + 0x48, infos);
            let input = e.mem.alloc(0x10);
            e.mem.set_f32(input + 4, 0.5);
            e.mem.set_u8(input + 0xc, 1);
            let torques = e.mem.alloc(8);
            let blocked = e.mem.alloc(8);
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(output, torques);
            e.mem.set_u32(output + 0xc, blocked);
            e.mem.set_f32(output + 0x18, timer);

            args![this, 0.5f32 + case.word(0) as f32, instance, input, output].to_vec()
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
