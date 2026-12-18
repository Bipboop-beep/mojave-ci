//! Differential fixtures for Havok spring, storage and sphere contacts.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpspringaction_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpspringaction_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

    const MINIMUM_LENGTH: u32 = 0x0101_7d00;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const APPLY_FORCE: u32 = 0x0900_0058;

    type Applied = crate::Observations<(Vec<u32>, Vec4, Vec4)>;

    struct Spring<'a> {
        e: &'a mut Engine,
        log: Log,
        this: u32,
        entity_a: u32,
        entity_b: u32,
        step: u32,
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

    fn world(s: &mut Spring, address: u32, points: [Vec4; 2]) {
        let log = Rc::clone(&s.log);
        let (transform_a, transform_b) = (s.entity_a + 0xf0, s.entity_b + 0xf0);
        s.e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let point = if a[1] == transform_a {
                points[0]
            } else {
                assert_eq!(a[1], transform_b);
                points[1]
            };
            store_vec(e, a[0], point);
            Ret::default()
        });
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

    const POINT_VELOCITY: u32 = 0x00ca_0c40;

    fn velocities(s: &mut Spring, velocities: [Vec4; 2]) {
        let log = Rc::clone(&s.log);
        let entity_a = s.entity_a;
        s.e.register_double(POINT_VELOCITY, move |e, a| {
            log.borrow_mut().push((POINT_VELOCITY, a.to_vec()));
            let velocity = if a[0] == entity_a {
                velocities[0]
            } else {
                velocities[1]
            };
            store_vec(e, a[2], velocity);
            Ret::default()
        });
    }

    #[test]
    fn hkp_spring_action_set_positions_in_body_space() {
        Diff::new(entry!(
            0x00d4_d410,
            hkpspringaction_agent::hkp_spring_action_set_positions_in_body_space(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x58, APPLY_FORCE);
            let entity = |e: &mut Engine| {
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entity + 0xe0, vtable);
                entity
            };
            let entity_a = entity(e);
            let entity_b = entity(e);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x18, entity_a);
            e.mem.set_u32(this + 0x1c, entity_b);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.5);
            e.mem.set_f32(MINIMUM_LENGTH, 0.001);
            log_double(e, &log, ENTITY_ACTIVATE, 0);
            let applied: Applied = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&applied);
            e.register_double(APPLY_FORCE, move |e, a| {
                copy.borrow_mut()
                    .push((a.to_vec(), load_vec(e, a[2]), load_vec(e, a[3])));
                Ret::default()
            });
            let mut s = Spring {
                e,
                log,
                this,
                entity_a,
                entity_b,
                step,
            };
            let pivot_a = s.e.mem.alloc(0x10);
            let pivot_b = s.e.mem.alloc(0x10);
            store_vec(s.e, pivot_a, [0.5, 0.25, 7.0, 1.0]);
            store_vec(s.e, pivot_b, [8.0, 9.0, 10.0, 2.0]);
            world(
                &mut s,
                SET_TRANSFORMED_POS,
                [
                    [1.0, 2.0, 3.0, 1.0],
                    [4.0, 6.0 + case.word(0) as f32, 3.0, 1.0],
                ],
            );
            args![s.this, pivot_a, pivot_b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_spring_action_apply_action() {
        Diff::new(entry!(
            0x00d4_d530,
            hkpspringaction_agent::hkp_spring_action_apply_action(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x58, APPLY_FORCE);
            let entity = |e: &mut Engine| {
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entity + 0xe0, vtable);
                entity
            };
            let entity_a = entity(e);
            let entity_b = entity(e);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x18, entity_a);
            e.mem.set_u32(this + 0x1c, entity_b);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.5 + case.word(0) as f32);
            e.mem.set_f32(MINIMUM_LENGTH, 0.001);
            log_double(e, &log, ENTITY_ACTIVATE, 0);
            let applied: Applied = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&applied);
            e.register_double(APPLY_FORCE, move |e, a| {
                copy.borrow_mut()
                    .push((a.to_vec(), load_vec(e, a[2]), load_vec(e, a[3])));
                Ret::default()
            });
            let mut s = Spring {
                e,
                log,
                this,
                entity_a,
                entity_b,
                step,
            };
            let this = s.this;
            let (world_b, rest, flags) = ([0.0, 0.0, 0.0005, 0.0], 1.0f32, (1u8, 1u8));
            s.e.mem.set_f32(this + 0x50, rest);
            s.e.mem.set_f32(this + 0x54, 10.0);
            s.e.mem.set_f32(this + 0x58, 2.0);
            s.e.mem.set_u8(this + 0x5c, flags.0);
            s.e.mem.set_u8(this + 0x5d, flags.1);
            world(&mut s, SET_TRANSFORMED_POS, [[0.0, 0.0, 0.0, 0.0], world_b]);
            velocities(&mut s, [[0.0, 0.0, 0.5, 0.0], [0.0, 0.0, 1.0, 0.0]]);
            let step = s.step;
            args![this, step].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpstiffspringchaindata_chain_jacobian {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpstiffspringchaindata_chain_jacobian;
    const CHAIN_JACOBIAN: u32 = 0x00dd_1180;

    const JACOBIAN_CURSOR: u32 = 0x00dd_13b0;

    const LINK_JACOBIAN: u32 = 0x00dc_f720;

    const LOAD_ACCUMULATORS: u32 = 0x00dc_ee70;

    const PREPARE_PASS: u32 = 0x00d6_f2b0;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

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
    fn hkp_stiff_spring_chain_data_build_jacobian() {
        Diff::new(entry!(
            0x00e3_b0f0,
            hkpstiffspringchaindata_chain_jacobian::hkp_stiff_spring_chain_data_build_jacobian(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let router = e.mem.alloc(32);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(PREPARE_PASS, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(JACOBIAN_CURSOR, |_, _| Ret {
                eax: 0x9000,
                ..Ret::default()
            });
            e.register_double(LOAD_ACCUMULATORS, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(LINK_JACOBIAN, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(CHAIN_JACOBIAN, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let translations = &[[0.0f32; 4], [0.0, 3.0, 0.0, 0.5], [0.0, 3.0, 0.0, 0.5]];
            let links = &[
                ([4.0f32, 0.0, 0.0, 0.0], [0.0f32; 4], 7.0f32),
                ([1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, 0.0], 2.5),
            ];
            e.register_double(SET_TRANSFORMED_POS, |e, a| {
                let p = load_vec(e, a[2]);
                let q = load_vec(e, a[1] + 0x30);
                let moved = std::array::from_fn(|i| p[i] + q[i]);
                store_vec(e, a[0], moved);
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            let array = e.mem.alloc(0x30 * links.len().max(1) as u32);
            for (i, (first, second, distance)) in links.iter().enumerate() {
                let link = array + 0x30 * i as u32;
                store_vec(e, link, *first);
                store_vec(e, link + 0x10, *second);
                e.mem.set_f32(link + 0x20, *distance);
            }
            e.mem.set_u32(this + 0x18, array);
            e.mem.set_f32(this + 0x24, 0.5);
            e.mem.set_f32(this + 0x28, 0.25);
            e.mem.set_u32(this + 0x2c, 0x7f80_0001);
            let bodies: Vec<u32> = translations
                .iter()
                .enumerate()
                .map(|(i, translation)| {
                    let body = e.mem.alloc(0x130);
                    e.mem.set_u32(body + 0xa4, 100 + i as u32);
                    store_vec(e, body + 0x120, *translation);
                    body
                })
                .collect();
            let list = e.mem.alloc(4 * bodies.len() as u32);
            for (i, body) in bodies.iter().enumerate() {
                e.mem.set_u32(list + 4 * i as u32, *body);
            }
            let instance_body = e.mem.alloc(0xb0);
            e.mem.set_u32(instance_body + 0xa4, 40);
            let instance = e.mem.alloc(0x50);
            e.mem.set_u32(instance + 0x14, instance_body);
            e.mem.set_u32(instance + 0x38, list);
            e.mem.set_u32(instance + 0x3c, bodies.len() as u32);
            let input = e.mem.alloc(0x90);
            for i in 0..0x20 {
                e.mem.set_u32(input + 4 * i, 0x1000 + case.word(0) + i);
            }
            e.mem.set_u32(input + 0x30, 1000);
            e.mem.set_u32(input + 0x60, instance);
            e.mem.set_u32(input + 0x64, 7);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output, 0x5000);

            args![this, input, output].to_vec()
        })
        .goes_by_address(&[
            0x00d6_f2b0,
            0x00dd_13b0,
            0x00c8_5750,
            0x00c7_f640,
            0x00dc_ee70,
            0x00dc_f720,
            0x00dd_1180,
        ])
        .run()
        .assert_same();
    }
}
mod hkpsymmetricagentlinearcast_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpsymmetricagentlinearcast_collection;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const NEGATE_MASK: u32 = 0x010c_4c00;

    fn contact_point(e: &mut Engine) -> u32 {
        let point = e.mem.alloc(0x30);
        store_vec(e, point, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, point + 0x10, [0.5, 0.25, 2.0, 3.0]);
        e.mem.set_u32(point + 0x20, 7);
        e.mem.set_u32(point + 0x24, 8);
        point
    }

    fn inner_collector(e: &mut Engine, status: u32) -> (u32, Received) {
        let received: Received = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&received);
        e.register_double(INNER_SLOT_DOUBLE, move |e, a| {
            let words = std::array::from_fn(|index| e.mem.u32(a[1] + 4 * index as u32));
            sink.borrow_mut().push((a[1], words));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, INNER_SLOT_DOUBLE);
        let inner = e.mem.alloc(0x20);
        e.mem.set_u32(inner, vtable);
        e.mem.set_u32(inner + 4, status);
        (inner, received)
    }

    const INNER_SLOT_DOUBLE: u32 = 0x0900_0004;

    type Received = crate::Observations<(u32, [u32; 10])>;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn hkp_symmetric_agent_flip_collector_add_cd_point() {
        Diff::new(entry!(
            0x00da_7070,
            hkpsymmetricagentlinearcast_collection::hkp_symmetric_agent_flip_collector_add_cd_point(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4u32 {
                let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                e.mem.set_u32(NEGATE_MASK + 4 * lane, sign);
            }

            let (inner, _received) = inner_collector(e, 0x7fa0_0001 + case.word(0));
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, inner);
            let point = contact_point(e);
            args![this, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_flip_cast_collector_add_cd_point() {
        Diff::new(entry!(0x00da_70e0, hkpsymmetricagentlinearcast_collection::hkp_symmetric_agent_flip_cast_collector_add_cd_point(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                    e.mem.set_u32(NEGATE_MASK + 4 * lane, sign);
                }

                let (inner, _received) = inner_collector(e, 0x1234);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x20, inner);
                store_vec(e, this + 0x10, [10.0+case.word(0) as f32, 20.0, 30.0, 40.0]);
                let point = contact_point(e);
                args![this, point].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpstiffspringchaindata_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpstiffspringchaindata_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ATOM_INIT: u32 = 0x00d2_1ce0;

    const COINCIDENT_DIRECTION: u32 = 0x0126_8370;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const FREE_DOUBLE: u32 = 0x0900_0001;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn the_loaded_object_constructor_runs_the_atom_init_twice_when_the_flag_is_set() {
        Diff::new(entry!(0x00e3_b060, hkpstiffspringchaindata_dispatch::the_loaded_object_constructor_runs_the_atom_init_twice_when_the_flag_is_set(Ptr, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                store_vec(e, COINCIDENT_DIRECTION, [0.0, 0.0, 1.0, 0.0]);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [FREE_DOUBLE, ATOM_INIT, ARRAY_RESERVE_MORE] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x14, 0x1234+case.word(0));
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpstorageextendedmeshshape_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpstorageextendedmeshshape_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const BASE_DESTRUCT: u32 = 0x00d5_6e00;

    const BASE_LOAD_CONSTRUCT: u32 = 0x00d5_6f10;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RECALC_AABB_EXTENTS: u32 = 0x00d5_5950;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SHAPES_STORAGE_LOADED: u32 = 0x00d4_9c40;

    const SHAPES_SUBPART_DESTRUCT: u32 = 0x00d5_6800;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0b80;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    const ALLOCATE_DOUBLE: u32 = 0x0900_0021;

    const ALLOCATE_SIZED_DOUBLE: u32 = 0x0900_0022;

    const FREE_DOUBLE: u32 = 0x0900_0023;

    const LOADED_PATTERN: u32 = 0x1234_5678;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let block = e.mem.alloc(capacity.wrapping_mul(element).max(4));
        if size > 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(block, &bytes);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }

    fn shape_with_subparts(e: &mut Engine, owned: bool) -> (u32, u32, u32) {
        let object = e.mem.alloc(0x120);
        let triangles = e.mem.alloc(8);
        e.mem.set_u32(triangles, 0x100);
        e.mem.set_u32(triangles + 4, 0x200);
        let shapes = e.mem.alloc(4);
        e.mem.set_u32(shapes, 0x300);
        let flag = if owned { 0 } else { 0x8000_0000 };
        array(e, object + 0xf0, triangles, 2, flag | 2);
        array(e, object + 0xfc, shapes, 1, flag | 1);
        e.mem.set_u32(object + 0xc0, 0x5000);
        e.mem.set_u32(object + 0xc4, 2);
        (object, triangles, shapes)
    }

    fn array(e: &mut Engine, at: u32, data: u32, size: u32, capacity_word: u32) {
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, size);
        e.mem.set_u32(at + 8, capacity_word);
    }

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    fn loaded_shape(e: &mut Engine) -> (u32, [u32; 2], u32, u32) {
        let object = e.mem.alloc(0x120);
        let subparts = e.mem.alloc(0xc0);
        e.mem.set_u32(object + 0xb4, subparts);
        e.mem.set_u32(object + 0xb8, 2);
        let storages = [e.mem.alloc(0x68), e.mem.alloc(0x68)];
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, storages[0]);
        e.mem.set_u32(list + 4, storages[1]);
        e.mem.set_u32(object + 0xf0, list);
        for (i, storage) in storages.iter().enumerate() {
            for (offset, value) in [
                (8, 0x1111),
                (0x14, 0x2222),
                (0x20, 0x3333),
                (0x2c, 0x4444),
                (0x38, 0x5555),
                (0x5c, 0x6666),
                (0x44, 0x7777),
                (0x50, 0x8888),
            ] {
                e.mem.set_u32(storage + offset, value + i as u32);
            }
        }

        e.mem.set_u32(storages[1] + 0x54, 1);

        e.mem.set_u8(subparts + 0x48, 1);
        e.mem.set_u8(subparts + 1, 1);
        e.mem.set_u8(subparts + 0x60 + 0x48, 3);
        e.mem.set_u8(subparts + 0x60 + 1, 2);
        let shape_subparts = e.mem.alloc(0x40);
        e.mem.set_u32(object + 0xc0, shape_subparts);
        e.mem.set_u32(object + 0xc4, 1);
        let shape_storage = e.mem.alloc(0x2c);
        let shape_list = e.mem.alloc(4);
        e.mem.set_u32(shape_list, shape_storage);
        e.mem.set_u32(object + 0xfc, shape_list);
        for (offset, value) in [(8, 0xaaa), (0x20, 0xbbb), (0x14, 0xccc)] {
            e.mem.set_u32(shape_storage + offset, value);
        }
        e.mem.set_u8(shape_subparts + 1, 1);
        (object, storages, subparts, shape_subparts)
    }

    #[test]
    fn the_shape_destructor_releases_the_pointers_and_subparts_and_frees_the_arrays() {
        Diff::new(entry!(0x00d4_9cb0, hkpstorageextendedmeshshape_dispatch::the_shape_destructor_releases_the_pointers_and_subparts_and_frees_the_arrays(Ptr)))

            .goes_by_address(&[0x00d5_6800,0x00c8_5750,0x00d5_6e00]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });

                let (object, _triangles, _shapes) = shape_with_subparts(e, case.word(0)==0);
                args![object].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_loading_constructor_without_the_flag_only_sets_the_vtables() {
        Diff::new(entry!(0x00d4_a180, hkpstorageextendedmeshshape_dispatch::the_loading_constructor_without_the_flag_only_sets_the_vtables(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00d5_6f10]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00d4_a170, 0x00d4_9c40])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let (_log, _) = (log, allocator);
                let (object, _, _subparts, _) = loaded_shape(e);
                args![object, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_triangle_storage_destructor_frees_the_arrays_and_destroys_the_names() {
        Diff::new(entry!(0x00d4_af60, hkpstorageextendedmeshshape_dispatch::the_triangle_storage_destructor_frees_the_arrays_and_destroys_the_names(Ptr)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00cb_0c00])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });

                let this = e.mem.alloc(0x68);
                let arrays: [(u32, u32, u32); 8] = [
                    (0x5c, 2, 2),
                    (0x50, 3, 8),
                    (0x44, 4, 12),
                    (0x38, 5, 1),
                    (0x2c, 6, 4),
                    (0x20, 7, 2),
                    (0x14, 8, 1),
                    (8, 9, 16),
                ];
                for (at, capacity, _) in arrays {
                    array(e, this + at, 0x1000 * at+case.word(0), 2, capacity);
                }
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpstoragesampledheightfieldshape_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpstoragesampledheightfieldshape_geometry;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const CELL_BIAS: u32 = 0x011b_1bd0;

    const LARGE_F32: u32 = 0x0104_da48;

    const ONE_F32: u32 = 0x0101_2068;

    const ONE_F64: u32 = 0x0101_2070;

    const LARGE: f32 = 3.0e30;

    fn height_field(e: &mut Engine, flip: u8) -> (u32, crate::Observations<(u32, u32)>) {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let asked_log = Rc::clone(&asked);
        e.register_double(HEIGHT_SLOT_DOUBLE, move |_, a| {
            asked_log.borrow_mut().push((a[1], a[2]));
            Ret {
                st0: surface(a[1], a[2]),
                ..Ret::default()
            }
        });
        e.register_double(FLAG_SLOT_DOUBLE, move |e, a| {
            e.mem.set_u8(a[1], flip);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x34, HEIGHT_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x38, FLAG_SLOT_DOUBLE);
        let field = e.mem.alloc(0x80);
        e.mem.set_u32(field, vtable);
        e.mem.set_u32(field + 0x10, 4);
        e.mem.set_u32(field + 0x14, 4);
        for lane in 0..4 {
            e.mem.set_f32(field + 0x20 + 4 * lane, 1.0);
            e.mem.set_f32(field + 0x30 + 4 * lane, 1.0);
        }
        (field, asked)
    }

    const FLAG_SLOT_DOUBLE: u32 = 0x0900_0038;

    const HEIGHT_SLOT_DOUBLE: u32 = 0x0900_0034;

    fn surface(column: u32, row: u32) -> f64 {
        f64::from(2 * column + 3 * row) + f64::from(column * row) / 4.0
    }

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn hkp_storage_sampled_height_field_shape_collide_spheres() {
        Diff::new(entry!(0x00d4_9850, hkpstoragesampledheightfieldshape_geometry::hkp_storage_sampled_height_field_shape_collide_spheres(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(ONE_F32, 1.0f32);
        e.set_global(LARGE_F32, LARGE);
        e.set_global(ONE_F64, 1.0f64);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4 {
            e.set_global(CELL_BIAS + 4 * lane, 196608.0f32);
        }

        let (field, _asked) = height_field(e, 0);
let (field,position,) = (field, [1.25+case.word(0) as f32, 5.0, 1.5],);

        let sphere = e.mem.alloc(0x10);
        for (lane, value) in position.into_iter().enumerate() {
            e.mem.set_f32(sphere + 4 * lane as u32, value);
        }
        e.mem.set_f32(sphere + 0xc, 0.5);
        let input = e.mem.alloc(8);
        e.mem.set_u32(input, sphere);
        e.mem.set_u32(input + 4, 1);
        let output = e.mem.alloc(0x10);
args![field, input, output].to_vec()
}).run().assert_same();
    }
}
mod hkpstorageextendedmeshshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpstorageextendedmeshshape_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const BASE_DESTRUCT: u32 = 0x00d5_6e00;

    const BASE_LOAD_CONSTRUCT: u32 = 0x00d5_6f10;

    const FLOAT_VERTEX_FORMAT: u32 = 0x0126_8c8c;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OPEN_SHAPES_SUBPART: u32 = 0x00d5_6880;

    const RECALC_AABB_EXTENTS: u32 = 0x00d5_5950;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SHAPES_CHILD_COUNT: u32 = 0x00d5_5520;

    const SHAPES_STORAGE_LOADED: u32 = 0x00d4_9c40;

    const SHAPES_SUBPART_DESTRUCT: u32 = 0x00d5_6800;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0b80;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    const ALLOCATE_DOUBLE: u32 = 0x0900_0021;

    const ALLOCATE_SIZED_DOUBLE: u32 = 0x0900_0022;

    const FREE_DOUBLE: u32 = 0x0900_0023;

    const LOADED_PATTERN: u32 = 0x1234_5678;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let block = e.mem.alloc(capacity.wrapping_mul(element).max(4));
        if size > 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(block, &bytes);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }

    fn shapes_scene(e: &mut Engine, log: &Log) -> (u32, u32) {
        let object = e.mem.alloc(0x120);
        e.mem.set_u32(object + 0xc4, 3);
        e.mem.set_u32(object + 0xe0, 10);
        empty(e, object + 0xfc);
        let dest = e.mem.alloc(0x40);
        e.register_double(OPEN_SHAPES_SUBPART, move |_, _| Ret {
            eax: dest,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(0x00d4_ad60, move |_, a| {
            sink.borrow_mut().push((0x00d4_ad60, a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SHAPES_CHILD_COUNT, move |_, a| {
            sink.borrow_mut().push((SHAPES_CHILD_COUNT, a.to_vec()));
            Ret {
                eax: 6,
                ..Ret::default()
            }
        });
        (object, dest)
    }

    fn shapes_source(e: &mut Engine) -> u32 {
        let src = e.mem.alloc(0x40);
        let materials = e.mem.alloc(8);
        e.mem.write(materials, &[9, 8, 7, 6]);
        e.mem.set_u8(src + 1, 1);
        e.mem.set_u32(src + 4, materials);
        e.mem.set_u16(src + 8, 0);
        e.mem.set_u32(src + 0x18, 3);
        let vertices = e.mem.alloc(0x18);
        for (i, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
            e.mem.set_f32(vertices + 4 * i as u32, *v);
        }
        e.mem.set_u16(src + 2, 12);
        e.mem.set_u16(src + 0xa, 2);
        e.mem.set_u32(src + 0xc, vertices);
        e.mem.set_u32(src + 0x10, FLOAT_VERTEX_FORMAT);
        src
    }

    fn array(e: &mut Engine, at: u32, data: u32, size: u32, capacity_word: u32) {
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, size);
        e.mem.set_u32(at + 8, capacity_word);
    }

    fn empty(e: &mut Engine, at: u32) {
        array(e, at, 0, 0, 0x8000_0000);
    }

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    const MEMORY_SET: u32 = 0x00cb_1280;

    const OPEN_TRIANGLES_SUBPART: u32 = 0x00d5_62f0;

    const TRIANGLES_CHILD_COUNT: u32 = 0x00d5_6160;

    fn triangle_source(e: &mut Engine, kind: u8, stride: u32, indices: &[u8]) -> u32 {
        let src = e.mem.alloc(0x60);
        let positions = e.mem.alloc(0x18);
        for (i, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
            e.mem.set_f32(positions + 4 * i as u32, *v);
        }
        e.mem.set_u32(src + 0x18, positions);
        e.mem.set_u32(src + 0x1c, 12);
        e.mem.set_u32(src + 0x20, 2);
        let index_data = e.mem.alloc(indices.len() as u32 + 4);
        e.mem.write(index_data, indices);
        e.mem.set_u32(src + 0x40, index_data);
        e.mem.set_u32(src + 0x44, stride);
        e.mem.set_u32(src + 0x14, 2);
        e.mem.set_u8(src + 0x48, kind);
        e.mem.set_u8(src + 0x49, 0x77);
        let materials = e.mem.alloc(8);
        e.mem.write(materials, &[5, 6, 7, 8]);
        e.mem.set_u8(src + 1, 1);
        e.mem.set_u32(src + 4, materials);
        e.mem.set_u16(src + 8, 0);
        let vertices = e.mem.alloc(0x18);
        for (i, v) in [7.0f32, 8.0, 9.0, 10.0, 11.0, 12.0].iter().enumerate() {
            e.mem.set_f32(vertices + 4 * i as u32, *v);
        }
        e.mem.set_u16(src + 2, 12);
        e.mem.set_u16(src + 0xa, 2);
        e.mem.set_u32(src + 0xc, vertices);
        e.mem.set_u32(src + 0x10, FLOAT_VERTEX_FORMAT);
        src
    }

    fn triangles_scene(e: &mut Engine, log: &Log) -> (u32, u32) {
        let object = e.mem.alloc(0x120);
        e.mem.set_u32(object + 0xb8, 3);
        e.mem.set_u32(object + 0xe0, 10);
        empty(e, object + 0xf0);
        let dest = e.mem.alloc(0x60);
        e.register_double(OPEN_TRIANGLES_SUBPART, move |_, _| Ret {
            eax: dest,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(MEMORY_SET, move |e, a| {
            sink.borrow_mut().push((MEMORY_SET, a.to_vec()));
            e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
            Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(TRIANGLES_CHILD_COUNT, move |_, a| {
            sink.borrow_mut().push((TRIANGLES_CHILD_COUNT, a.to_vec()));
            Ret {
                eax: 6,
                ..Ret::default()
            }
        });
        (object, dest)
    }

    const BASE_CONSTRUCT: u32 = 0x00d5_69c0;

    #[test]
    fn hkp_storage_extended_mesh_shape_add_shapes_subpart() {
        Diff::new(entry!(0x00d4_9dc0, hkpstorageextendedmeshshape_object::hkp_storage_extended_mesh_shape_add_shapes_subpart(Ptr, Ptr) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d4_ad60,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00d5_6880, 0x00d5_5950, 0x00d5_5520])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let (log, _) = (log, allocator);
                let (object, _dest) = shapes_scene(e, &log);
                let src = shapes_source(e); e.mem.set_u16(src+8,case.word(0) as u16);
                args![object, src].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_storage_extended_mesh_shape_add_triangles_subpart() {
        Diff::new(entry!(0x00d4_a2b0, hkpstorageextendedmeshshape_object::hkp_storage_extended_mesh_shape_add_triangles_subpart(Ptr, Ptr)))

            .goes_by_address(&[0x00d4_abf0,0x00c8_5750,0x00d4_aef0,0x00c9_0940,0x00c9_08c0,0x00d4_9c20]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00d5_62f0, 0x00cb_1280, 0x00d5_5950, 0x00d5_6160])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let (log, _) = (log, allocator);
                let (object, _dest) = triangles_scene(e, &log);
                let src = triangle_source(e, 1, 3, &[0, 1, 2, 3, 4, 5]);
                e.mem.set_u32(src + 0x30, 0x3030+case.word(0));
                args![object, src].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_storage_extended_mesh_shape_construct_copy() {
        Diff::new(entry!(0x00d4_aa70, hkpstorageextendedmeshshape_object::hkp_storage_extended_mesh_shape_construct_copy(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00d4_a2b0,0x00d4_9dc0,0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00d5_5950])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });

                let src = e.mem.alloc(0x120);
                let object = e.mem.alloc(0x120);
                e.register_double(BASE_CONSTRUCT, {
                    let sink = Rc::clone(&log);
                    move |_, a| {
                        sink.borrow_mut().push((BASE_CONSTRUCT, a.to_vec()));
                        Ret::default()
                    }
                });
                for address in [0x00d4_a2b0, 0x00d4_9dc0] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                e.mem.set_u32(src + 0xe4, 0x7f80_0001);
                e.mem.set_u32(src + 0xb0, 0x4321);
                for (i, v) in [1.0f32, 2.0, 3.0, 4.0].iter().enumerate() {
                    e.mem.set_f32(src + 0x80 + 4 * i as u32, *v);
                }
                e.mem.set_u32(src + 8, 0x88);
                e.mem.set_u8(src + 0x14, 0x14);
                e.mem.set_u32(src + 0xb4, 0x6000);
                e.mem.set_u32(src + 0xb8, 2);
                e.mem.set_u32(src + 0xc0, 0x7000);
                e.mem.set_u32(src + 0xc4, 1);
                let values = e.mem.alloc(8);
                e.mem.write(values, &[1, 0, 2, 0, 3, 0]);
                array(e, src + 0xcc, values, 3, 3);
                e.mem.set_u8(src + 0xd8, 0xd8+case.word(0) as u8);

                let old = e.mem.alloc(8);
                array(e, object + 0xcc, old, 0, 2);
                args![object, src].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_common_part_copy_makes_the_reference_array_equal_to_the_sources() {
        Diff::new(entry!(0x00d4_ad60, hkpstorageextendedmeshshape_object::the_common_part_copy_makes_the_reference_array_equal_to_the_sources(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(ZERO_F32, LOADED_PATTERN);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_DOUBLE);
                e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_DOUBLE,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    STRING_PTR_CONSTRUCT,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCT,
                    RECALC_AABB_EXTENTS,
                    BASE_DESTRUCT,
                    SHAPES_SUBPART_DESTRUCT,
                    SHAPES_STORAGE_LOADED,
                    BASE_LOAD_CONSTRUCT,
                ] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_DOUBLE, move |e, a| {
                    sink.borrow_mut().push((ALLOCATE_SIZED_DOUBLE, a.to_vec()));
                    let granted = e.mem.u32(a[1]) + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let capacity = ((e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2).max(4);
                    grow(e, a[1], capacity, a[2]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    grow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let (_log, _) = (log, allocator);
                let src = e.mem.alloc(0x40);
                let dest = e.mem.alloc(0x40);
                for i in 0..0x10u32 {
                    e.mem.set_u32(src + 4 * i, 0x100 + i);
                }
                let source_list = e.mem.alloc(8);
                e.mem.set_u32(source_list, 0xa1);
                e.mem.set_u32(source_list + 4, 0xa2);
                array(e, src + 0x14, source_list, 2, 2);
                let dest_list = e.mem.alloc(12);
                for (i, p) in [0xb1u32+case.word(0), 0xb2, 0xb3].iter().enumerate() {
                    e.mem.set_u32(dest_list + 4 * i as u32, *p);
                }
                array(e, dest + 0x14, dest_list, 3, 3);
                args![dest, src].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpspheretriangleagent_request {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpspheretriangleagent_request;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const BUILD_TRIANGLE_CACHE: u32 = 0x00cd_7160;

    const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;

    const WELD_SLOT: u32 = 0x40;

    const COLLECTOR: u32 = 0x0910_0000;

    const FACE: Hit = Hit {
        direction: [0.0, 0.6, 0.8, 0.0],
        distance: 1.0,
        answer: 0,
        kind: 0,
        indices: [0, 0],
    };

    struct Hit {
        direction: Vec4,
        distance: f32,
        answer: u32,
        kind: u8,
        indices: [u16; 2],
    }

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    fn scene(e: &mut Engine, hit: Hit, tolerance: f32) -> Scene<'_> {
        prime(e);
        let log = new_log();
        monitor(e, 0x100);
        let a = sphere_body(e, 1.0, [4.0, 5.0, 6.0]);
        let b = shaped_body(e, 0.5, &TRIANGLE, TURN);
        let vtable = e.mem.alloc(0x44);
        e.mem.set_u32(vtable + WELD_SLOT, WELD);
        let shape = e.mem.u32(b);
        e.mem.set_u32(shape, vtable);
        let input = e.mem.alloc(0x20);
        e.mem.set_f32(input + 8, tolerance);
        vector_double(
            e,
            &log,
            CLOSEST_POINT_TRIANGLE,
            &[(0, 1), (1, 3)],
            hit.answer,
            move |e, a| {
                store_vec(e, a[3], hit.direction);
                e.mem.set_f32(a[3] + 0x10, hit.distance);
                if a[4] != 0 {
                    e.mem.set_u8(a[4], hit.kind);
                    e.mem.set_u16(a[4] + 2, hit.indices[0]);
                    e.mem.set_u16(a[4] + 4, hit.indices[1]);
                }
            },
        );
        log_double(e, &log, BUILD_TRIANGLE_CACHE, 0);
        Scene {
            e,
            log,
            a,
            b,
            input,
        }
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        a: u32,
        b: u32,
        input: u32,
    }

    const TRIANGLE: [Vec4; 3] = [
        [0.0, 0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0, 0.0],
        [0.0, 2.0, 0.0, 0.0],
    ];

    pub(crate) const TURN: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];

    const WELD: u32 = 0x0930_0040;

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

    pub(crate) fn prime(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }
    }

    pub(crate) fn shaped_body(
        e: &mut Engine,
        radius: f32,
        points: &[Vec4],
        rows: [Vec4; 4],
    ) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        for (n, point) in points.iter().enumerate() {
            store_vec(e, shape + 0x20 + 0x10 * n as u32, *point);
        }
        let motion = e.mem.alloc(0x40);
        for (row, value) in rows.into_iter().enumerate() {
            store_vec(e, motion + 0x10 * row as u32, value);
        }
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }

    pub(crate) fn sphere_body(e: &mut Engine, radius: f32, centre: [f32; 3]) -> u32 {
        let rows = [
            IDENTITY[0],
            IDENTITY[1],
            IDENTITY[2],
            [centre[0], centre[1], centre[2], 1.0],
        ];
        shaped_body(e, radius, &[], rows)
    }

    pub(crate) fn vector_double(
        e: &mut Engine,
        log: &Log,
        address: u32,
        pointers: &'static [(usize, u32)],
        eax: u32,
        after: impl Fn(&mut Engine, &[u32]) + 'static,
    ) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let vectors = pointers
                .iter()
                .flat_map(|&(index, count)| (0..count).map(move |n| (index, n)))
                .map(|(index, n)| load_vec(e, a[index] + 0x10 * n))
                .collect();
            copy.borrow_mut().push(vectors);
            after(e, a);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }

    pub(crate) const IDENTITY: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];

    pub(crate) type Seen = Rc<RefCell<Vec<Vec<Vec4>>>>;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const EDGE: Hit = Hit {
        kind: 2,
        indices: [1, 2],
        answer: 1,
        ..FACE
    };

    fn point_collector(s: &mut Scene<'_>) -> (u32, Points) {
        let collector = logging_object(s.e, &s.log, COLLECTOR);
        let got: Points = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&got);
        s.e.register_double(COLLECTOR + 4, move |e, a| {
            let bodies = (e.mem.u32(a[1] + 0x20), e.mem.u32(a[1] + 0x24));
            copy.borrow_mut()
                .push((floats(e, a[1]), bodies.0, bodies.1));
            Ret::default()
        });
        (collector, got)
    }

    fn weld_double(s: &mut Scene<'_>, answer: u32, changed: Vec4) {
        s.e.register_double(WELD, move |e, a| {
            store_vec(e, a[7], changed);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    type Points = crate::Observations<([f32; 8], u32, u32)>;

    pub(crate) fn floats(e: &Engine, at: u32) -> [f32; 8] {
        std::array::from_fn(|lane| e.mem.f32(at + 4 * lane as u32))
    }

    const MANAGER: u32 = 0x0900_0000;

    #[test]
    fn hkp_sphere_triangle_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d3_d2a0,
            hkpspheretriangleagent_request::hkp_sphere_triangle_agent_get_penetrations(
                Ptr, Ptr, Ptr, u32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00cd_7850])
        .setup(|e, case| {
            let distance: f32 = 1.0 + case.word(0) as f32;
            let virtual_method: bool = true;

            let s = scene(e, Hit { distance, ..FACE }, 0.0);
            let collector = logging_object(s.e, &s.log, COLLECTOR);
            let this = s.e.mem.alloc(0x40);
            if virtual_method {
                vec![this, s.a, s.b, 0xcace, collector]
            } else {
                vec![s.a, s.b, 0xcace, collector]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_penetration() {
        Diff::new(entry!(
            0x00d3_d3e0,
            hkpspheretriangleagent_request::check_penetration(Ptr, Ptr, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00cd_7850])
        .setup(|e, case| {
            let distance: f32 = 1.0 + case.word(0) as f32;
            let virtual_method: bool = false;

            let s = scene(e, Hit { distance, ..FACE }, 0.0);
            let collector = logging_object(s.e, &s.log, COLLECTOR);
            let this = s.e.mem.alloc(0x40);
            if virtual_method {
                vec![this, s.a, s.b, 0xcace, collector]
            } else {
                vec![s.a, s.b, 0xcace, collector]
            }
        })
        .goes_by_address(&[0x00cd_7160])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_triangle_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d3_d6b0,
            hkpspheretriangleagent_request::hkp_sphere_triangle_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00cd_7850])
        .setup(|e, case| {
            let address: u32 = 0x00d3_d6b0;
            let hit: Hit = if case.word(0) == 0 { EDGE } else { FACE };
            let input_word: u32 = 1;
            let answer: u32 = 0;

            let mut s = scene(e, hit, 0.0);
            s.e.mem.set_u32(s.input + 4, input_word);
            weld_double(&mut s, answer, [0.0, 0.0, 1.0, 9.0]);
            let (collector, _got) = point_collector(&mut s);
            if address == 0x00d3_d6b0 {
                let this = s.e.mem.alloc(0x40);
                vec![this, s.a, s.b, s.input, collector]
            } else {
                vec![s.a, s.b, s.input, collector]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn run_closest() {
        Diff::new(entry!(
            0x00d3_d8c0,
            hkpspheretriangleagent_request::run_closest(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00cd_7850])
        .setup(|e, case| {
            let address: u32 = 0x00d3_d8c0;
            let hit: Hit = if case.word(0) == 0 { FACE } else { EDGE };
            let input_word: u32 = 1;
            let answer: u32 = 0;

            let mut s = scene(e, hit, 0.0);
            s.e.mem.set_u32(s.input + 4, input_word);
            weld_double(&mut s, answer, [0.0, 0.0, 1.0, 9.0]);
            let (collector, _got) = point_collector(&mut s);
            if address == 0x00d3_d6b0 {
                let this = s.e.mem.alloc(0x40);
                vec![this, s.a, s.b, s.input, collector]
            } else {
                vec![s.a, s.b, s.input, collector]
            }
        })
        .goes_by_address(&[0x00cd_7160])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_triangle_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_dd90,
            hkpspheretriangleagent_request::hkp_sphere_triangle_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00cd_7850])
        .setup(|e, case| {
            let address: u32 = 0x00d3_dd90;
            let hit: Hit = if case.word(0) == 0 { FACE } else { EDGE };
            let id: u16 = 0xffff;
            let made: u32 = 0x42;
            let weld: u32 = 2;
            let new_time: f32 = 0.5;

            let mut s = scene(e, hit, 0.0);
            weld_double(&mut s, weld, [0.0, 0.0, 1.0, 9.0]);
            let manager = logging_object(s.e, &s.log, MANAGER);
            let log = Rc::clone(&s.log);
            s.e.register_double(MANAGER + 0xc, move |e, a| {
                log.borrow_mut().push((MANAGER + 0xc, a.to_vec()));
                e.mem.set_f32(a[4] + 0x3030, new_time);
                Ret {
                    eax: made,
                    ..Ret::default()
                }
            });
            let this = s.e.mem.alloc(0x40);
            s.e.mem.set_u32(this + 8, manager);
            s.e.mem.set_u16(this + 0xc, id);
            let output = s.e.mem.alloc(0x3100);
            let free = s.e.mem.alloc(0x100);
            s.e.mem.set_u32(output, free);
            s.e.mem.set_u32(output + 4, 0x7777);
            s.e.mem.set_f32(output + 0x3030, 0.5);
            s.e.mem.set_u8(output + 0x3048, 1);
            s.e.mem.set_u8(output + 0x3049, 2);
            s.e.mem.set_u8(output + 0x304a, 0x12);
            for n in 0..4 {
                s.e.mem.set_u16(output + 0x3040 + 2 * n, 10 + n as u16);
            }
            store_vec(s.e, output + 0x3020, [1.0, 2.0, 3.0, 4.0]);
            let words = if address == 0x00d3_e150 {
                [this, s.b, s.a, s.input, output]
            } else {
                [this, s.a, s.b, s.input, output]
            };
            words.to_vec()
        })
        .run()
        .assert_same();
    }
}
mod scalar {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::scalar;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    #[test]
    fn hkp_stiff_spring_constraint_data_get_runtime_info() {
        Diff::new(entry!(
            0x00d4_f090,
            scalar::hkp_stiff_spring_constraint_data_get_runtime_info(Ptr, u8, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
        .run()
        .assert_same();
    }
}
mod hkpswepttransformdisplayviewer_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpswepttransformdisplayviewer_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const DISPLAY_TAG: u32 = 0x0126_8fd0;

    const RECORD_FROM_QUATERNION: u32 = 0x00cb_2d90;

    fn install_rotation_double(e: &mut Engine) {
        e.register_double(RECORD_FROM_QUATERNION, |e, a| {
            for lane in 0..4u32 {
                let quaternion = e.mem.f32(a[1] + 4 * lane);
                for column in 0..3u32 {
                    e.mem.set_f32(
                        a[0] + 0x10 * column + 4 * lane,
                        quaternion * (column + 1) as f32,
                    );
                }
                e.mem.set_f32(a[0] + 0x30 + 4 * lane, 99.0);
            }
            Ret::default()
        });
    }

    fn make_body(e: &mut Engine, key: u32, shape: u32) -> u32 {
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(body + 8, key);
        e.mem.set_u32(body + 0x10, shape);
        for lane in 0..4 {
            e.mem.set_f32(body + 0x130 + 4 * lane, 100.0 + lane as f32);
            e.mem.set_f32(body + 0x140 + 4 * lane, 200.0 + lane as f32);
            e.mem.set_f32(body + 0x150 + 4 * lane, 1.0 + lane as f32);
            e.mem.set_f32(body + 0x160 + 4 * lane, 5.0 + lane as f32);
            e.mem.set_f32(body + 0x170 + 4 * lane, 2.0 + lane as f32);
        }
        body
    }

    fn make_viewer(e: &mut Engine) -> (u32, Log) {
        let log = new_log();
        let handler = logging_object(e, &log, HANDLER_BASE);
        let viewer = e.mem.alloc(0x80);
        e.mem.set_u32(viewer + 0x18, handler);
        e.set_global(DISPLAY_TAG, TAG);
        (viewer, log)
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

    fn record_shown(e: &mut Engine) -> Rc<RefCell<Vec<Shown>>> {
        let shown = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&shown);
        e.register_double(HANDLER_BASE + 0x10, move |e, a| {
            let floats = std::array::from_fn(|lane| e.mem.f32(a[1] + 4 * lane as u32));
            sink.borrow_mut().push((a[2], a[3], floats));
            Ret::default()
        });
        shown
    }

    const HANDLER_BASE: u32 = 0x0900_0000;

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    type Shown = (u32, u32, [f32; 16]);

    const TAG: u32 = 0x77;

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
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

    fn install_records(e: &mut Engine, viewer: u32, records: &[u32]) {
        let data = e.mem.alloc(0x40);
        for (position, record) in records.iter().enumerate() {
            e.mem.set_u32(data + 4 * position as u32, *record);
        }
        e.mem.set_u32(viewer + 0x30, data);
        e.mem.set_u32(viewer + 0x34, records.len() as u32);
        e.mem.set_u32(viewer + 0x38, 0x10);
    }

    fn make_record(e: &mut Engine, key: u32, ids: &[u32]) -> u32 {
        let record = e.mem.alloc(0x10);
        e.mem.set_u32(record, key);
        let data = e.mem.alloc(0x40);
        for (position, id) in ids.iter().enumerate() {
            e.mem.set_u32(data + 4 * position as u32, *id);
        }
        e.mem.set_u32(record + 4, data);
        e.mem.set_u32(record + 8, ids.len() as u32);
        e.mem.set_u32(record + 0xc, 0x10);
        record
    }

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ATTRIBUTE_END_A: u32 = 0x0126_8fd8;

    const ATTRIBUTE_END_B: u32 = 0x0126_8fd4;

    const BUILDER_CONSTRUCT: u32 = 0x00dd_fb80;

    const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_0f90;

    const ENVIRONMENT_CONSTRUCT: u32 = 0x00dd_fb70;

    const LOGGER: u32 = 0x0126_8360;

    const STRING_APPEND: u32 = 0x00cc_01c0;

    const STRING_BUFFER_CONSTRUCT: u32 = 0x00cb_1600;

    const STRING_BUFFER_DESTRUCT: u32 = 0x00cc_00e0;

    fn install_display_world(e: &mut Engine, geometry_fields: &[(u32, u32)]) -> (Log, Vec<u32>) {
        let log = new_log();
        for address in [
            ENVIRONMENT_CONSTRUCT,
            BUILDER_CONSTRUCT,
            STRING_BUFFER_CONSTRUCT,
            STRING_APPEND,
            STRING_BUFFER_DESTRUCT,
        ] {
            log_double(e, &log, address, 0);
        }
        let geometries: Vec<u32> = geometry_fields
            .iter()
            .enumerate()
            .map(|(position, (kind, word))| {
                let slot = GEOMETRY_BASE + 0x10 * position as u32;
                log_double(e, &log, slot, 0);
                let vtable = e.mem.alloc(8);
                e.mem.set_u32(vtable, slot);
                let geometry = e.mem.alloc(0x60);
                e.mem.set_u32(geometry, vtable);
                e.mem.set_u32(geometry + 8, *word);
                e.mem.set_u32(geometry + 0x50, *kind);
                geometry
            })
            .collect();
        let found = geometries.clone();
        let build_log = Rc::clone(&log);
        e.register_double(BUILD_DISPLAY_GEOMETRIES, move |e, a| {
            build_log
                .borrow_mut()
                .push((BUILD_DISPLAY_GEOMETRIES, a.to_vec()));
            let data = e.mem.alloc(0x40);
            for (position, geometry) in found.iter().enumerate() {
                e.mem.set_u32(data + 4 * position as u32, *geometry);
            }
            e.mem.set_u32(a[2], data);
            e.mem.set_u32(a[2] + 4, found.len() as u32);
            e.mem.set_u32(a[2] + 8, 0x10);
            Ret::default()
        });
        let logger = logging_object(e, &log, LOGGER_BASE);
        e.mem.set_u32(LOGGER, logger);
        let allocator = logging_object(e, &log, ALLOCATOR_BASE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_double(e, &log, MEMORY_ROUTER, router);
        e.mem.set_u32(ATTRIBUTE_END_A, 0xa0a0);
        e.mem.set_u32(ATTRIBUTE_END_B, 0xb0b0);
        (log, geometries)
    }

    const ALLOCATOR_BASE: u32 = 0x0900_1000;

    const GEOMETRY_BASE: u32 = 0x0900_3000;

    const LOGGER_BASE: u32 = 0x0900_2000;

    #[test]
    fn hkp_swept_transform_display_viewer_post_simulation_callback() {
        Diff::new(entry!(0x00d6_3e40, hkpswepttransformdisplayviewer_scene::hkp_swept_transform_display_viewer_post_simulation_callback(Ptr, Ptr))).goes_by_address(&[0x00cb_2d90]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (viewer, _) = make_viewer(e);
        install_rotation_double(e);
        let _shown = record_shown(e);
        let (_stream, _records) = monitor(e, 0x60);
        let bodies = [
            make_body(e, 1, 0),
            make_body(e, 2, 0),
            make_body(e, 3, 0),
        ];
        let island = |e: &mut Engine, members: &[u32]| {
            let island = e.mem.alloc(0x80);
            let data = e.mem.alloc(0x20);
            for (position, member) in members.iter().enumerate() {
                e.mem.set_u32(data + 4 * position as u32, *member);
            }
            e.mem.set_u32(island + 0x48, data);
            e.mem.set_u32(island + 0x4c, members.len() as u32);
            island
        };
        let islands = [
            island(e, &bodies[..1]),
            island(e, &[]),
            island(e, &bodies[1..]),
        ];
        let world = e.mem.alloc(0x40);
        let list = e.mem.alloc(0x10);
        for (position, island) in islands.iter().enumerate() {
            e.mem.set_u32(list + 4 * position as u32, *island);
        }
        e.mem.set_u32(world + 0x28, list);
        e.mem.set_u32(world + 0x2c, 3-case.word(0));
args![viewer + 0x2c, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn show_transforms_builds_both_poses_and_hands_them_to_the_handler() {
        Diff::new(entry!(0x00d6_4020, hkpswepttransformdisplayviewer_scene::show_transforms_builds_both_poses_and_hands_them_to_the_handler(Ptr, Ptr))).goes_by_address(&[0x00cb_2d90]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (viewer, _) = make_viewer(e);
        install_rotation_double(e);
        let _shown = record_shown(e);
        let body = make_body(e, 1-case.word(0), 0);
        let this = viewer + 0x2c;
args![this, body].to_vec()
}).run().assert_same();
    }

    #[test]
    fn removing_a_body_drops_both_ids_and_moves_the_last_id_into_the_hole() {
        Diff::new(entry!(0x00d6_4120, hkpswepttransformdisplayviewer_scene::removing_a_body_drops_both_ids_and_moves_the_last_id_into_the_hole(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (viewer, _log) = make_viewer(e);
        let body = make_body(e, 7, 0x1234);
        let (first, second) = (body + 0x11, body + 0x12);
        let other = make_record(e, 99, &[]);
        let mine = make_record(e, 7, &[first, 0x500+case.word(0), second]);
        install_records(e, viewer, &[other, mine]);
        let this = viewer + 0x28;
args![this, body].to_vec()
}).run().assert_same();
    }

    #[test]
    fn clearing_a_record_drops_each_id_and_empties_it() {
        Diff::new(entry!(
            0x00d6_41f0,
            hkpswepttransformdisplayviewer_scene::clearing_a_record_drops_each_id_and_empties_it(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (viewer, _log) = make_viewer(e);
            let router = e.mem.alloc(0x20);
            let router_calls = new_log();
            log_double(e, &router_calls, MEMORY_ROUTER, router);
            let first = make_record(e, 1, &[0x10, 0x20, 0x30]);
            let second = make_record(e, 2, &[0x40]);
            install_records(e, viewer, &[first, second]);
            args![viewer, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_swept_transform_display_viewer_entity_added_callback() {
        Diff::new(entry!(0x00d6_42c0, hkpswepttransformdisplayviewer_scene::hkp_swept_transform_display_viewer_entity_added_callback(Ptr, Ptr))).goes_by_address(&[0x00d6_3ff0,0x00dd_fb70,0x00dd_fb80,0x00cb_1600,0x00cc_01c0,0x00cc_00e0,0x00c8_5750,0x00cb_2d90]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00de_0f90])
.setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (viewer, _handler_log) = make_viewer(e);
        install_rotation_double(e);
        let shown_poses = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&shown_poses);
        e.register_double(HANDLER_BASE + 4, move |e, a| {
            let floats: [f32; 16] = std::array::from_fn(|lane| e.mem.f32(a[2] + 4 * lane as u32));
            sink.borrow_mut().push((a.to_vec(), floats));
            Ret::default()
        });


        let (_log, _geometries) = install_display_world(e, &[(6, 0), (1, 0), (6, 5)]);
        let body = make_body(e, 7, 0x1234);
        let mine = make_record(e, 7, &[0x500+case.word(0)]);
        install_records(e, viewer, &[mine]);
        let this = viewer + 0x28;
args![this, body].to_vec()
}).run().assert_same();
    }
}
mod hkptoicontactpointviewer_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkptoicontactpointviewer_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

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

    const HANDLER_BASE: u32 = 0x0900_0000;

    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    fn world_with_items(e: &mut Engine, items: &[u32]) -> u32 {
        let world = e.mem.alloc(0x80);
        let data = e.mem.alloc(0x20);
        for (position, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * position as u32, *item);
        }
        e.mem.set_u32(world + 0x6c, data);
        e.mem.set_u32(world + 0x70, items.len() as u32);
        world
    }

    const ARROW_HEAD_MINUS: u32 = 0x010c_69c0;

    const ARROW_HEAD_PLUS: u32 = 0x010c_69c4;

    const ARROW_HEAD_START: u32 = 0x0101_9de0;

    const ARROW_MINIMUM: u32 = 0x0104_da4c;

    const ONES_VECTOR: u32 = 0x010e_c7f0;

    const TAG: u32 = 0x66;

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

    fn record_lines(e: &mut Engine) -> Rc<RefCell<Vec<Line>>> {
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&lines);
        e.register_double(HANDLER_BASE + 0x24, move |e, a| {
            let from = load_vec(e, a[1]);
            let to = load_vec(e, a[2]);
            sink.borrow_mut().push((from, to, [a[3], a[4], a[5]]));
            Ret::default()
        });
        lines
    }

    fn vector_at(e: &mut Engine, value: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        store_vec(e, at, value);
        at
    }

    type Line = ([f32; 4], [f32; 4], [u32; 3]);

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
    fn hkp_toi_contact_point_viewer_init() {
        Diff::new(entry!(
            0x00d6_8310,
            hkptoicontactpointviewer_scene::hkp_toi_contact_point_viewer_init(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let object = logging_object(e, &log, HANDLER_BASE);
            let world = world_with_items(e, &[0xa1, 0xa2, 0xa3 + case.word(0)]);

            let this = e.mem.alloc(0x40);
            let vtable = e.mem.u32(object);
            e.mem.set_u32(this + 0x18, vtable);
            e.mem.set_u32(this + 0x1c, world);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_destructor_removes_each_item_and_runs_the_base_destructor() {
        Diff::new(entry!(0x00d6_8350, hkptoicontactpointviewer_scene::the_destructor_removes_each_item_and_runs_the_base_destructor(Ptr))).goes_by_address(&[0x00dd_cc60]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00d6_82a0])
.setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, 0x00d6_82a0, 0);
        log_double(e, &log, 0x00dd_cc60, 0);
        let world = world_with_items(e, &[0xa1, 0xa2+case.word(0)]);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x24, world);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_toi_contact_point_viewer_display_arrow() {
        Diff::new(entry!(
            0x00d6_83b0,
            hkptoicontactpointviewer_scene::hk_toi_contact_point_viewer_display_arrow(
                Ptr, Ptr, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let direction: [f32; 4] = [1. + case.word(0) as f32, 0., 0., 0.];
            let start: [f32; 4] = [0.; 4];
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ARROW_MINIMUM, 1.1920929e-7f32);
            e.set_global(ARROW_HEAD_START, 0.85f32);
            e.set_global(ARROW_HEAD_PLUS, 0.15f32);
            e.set_global(ARROW_HEAD_MINUS, -0.15f32);
            for lane in 0..4 {
                e.set_global(ONES_VECTOR + 4 * lane, 1.0f32);
            }
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);

            let log = new_log();
            let handler = logging_object(e, &log, HANDLER_BASE);
            let _lines = record_lines(e);
            let (_stream, _records) = monitor(e, 0x60);
            let direction = vector_at(e, direction);
            let start = vector_at(e, start);
            args![handler, direction, start, 0xff00_ff00u32, 0x31u32, TAG].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpspheretriangleagent_triangle_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpspheretriangleagent_triangle_contact;
    #[test]
    fn find_triangle_contact() {
        Diff::new(entry!(0x00d3_d520, hkpspheretriangleagent_triangle_contact::find_triangle_contact(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x00cd_7850])
.setup(|e,case| {
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                for body in [a, b] {
                    let shape = e.mem.alloc(0x60);
                    let matrix = e.mem.alloc(0x40);
                    e.mem.set_u32(body, shape);
                    e.mem.set_u32(body + 8, matrix);
                    e.mem
                        .set_f32(shape + 0x10, if body == a { 1.0 } else { 0.5 });
                    for i in 0..3u32 {
                        e.mem.set_f32(matrix + 20 * i, 1.0);
                        e.mem.set_f32(shape + 0x20 + 20 * i, 1.0);
                    }
                }
                let input = e.mem.alloc(16);
                e.mem.set_f32(input + 8, 0.1);
                let out = e.mem.alloc(32);
                e.register_double(0x00cd_7850, |e, a| {
                    e.mem.set_f32(a[3] + 4, 0.6);
                    e.mem.set_f32(a[3] + 8, 0.8);
                    e.mem.set_f32(a[3] + 16, 1.0);
                    0u32.into_ret()
                });
                args![a, b, input, 0x5555u32+case.word(0), out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpspheretriangleagent_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpspheretriangleagent_utility;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    fn registrar(e: &mut Engine, address: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|n| e.mem.u32(a[1] + 4 * n)));
            words.extend([0x10, 0x11].map(|at| u32::from(e.mem.u8(a[1] + at))));
            copy.borrow_mut().push(words);
            Ret::default()
        });
        seen
    }

    #[test]
    fn the_direct_entry_is_filled() {
        Diff::new(entry!(0x00d3_dbe0, hkpspheretriangleagent_utility::the_direct_entry_is_filled(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }

        let entry = e.mem.alloc(0x14);
e.mem.set_u32(entry,case.word(0));args![entry].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_symmetric_entry_is_filled() {
        Diff::new(entry!(0x00d3_dc10, hkpspheretriangleagent_utility::the_symmetric_entry_is_filled(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }

        let entry = e.mem.alloc(0x14);
e.mem.set_u32(entry,case.word(0));args![entry].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registration_adds_the_symmetric_then_the_direct_entry() {
        Diff::new(entry!(
            0x00d3_dc40,
            hkpspheretriangleagent_utility::registration_adds_the_symmetric_then_the_direct_entry(
                Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let registrar_at: u32 = 0x00cf_bbe0;

            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            for lane in 0..4u32 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
            }

            let _seen = registrar(e, registrar_at);
            args![0xd15bu32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d3_dc10, 0x00d3_dbe0])
        .run()
        .assert_same();
    }

    #[test]
    fn the_other_registration_adds_the_same_entries() {
        Diff::new(entry!(
            0x00d3_dca0,
            hkpspheretriangleagent_utility::the_other_registration_adds_the_same_entries(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let registrar_at: u32 = 0x00cf_bcc0;
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            for lane in 0..4u32 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
            }

            let _seen = registrar(e, registrar_at);
            args![0xd15bu32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d3_dc10, 0x00d3_dbe0])
        .run()
        .assert_same();
    }
}
mod hkpspringaction_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpspringaction_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

    const MINIMUM_LENGTH: u32 = 0x0101_7d00;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const APPLY_FORCE: u32 = 0x0900_0058;

    type Applied = crate::Observations<(Vec<u32>, Vec4, Vec4)>;

    struct Spring<'a> {
        e: &'a mut Engine,
        log: Log,
        this: u32,
        entity_a: u32,
        entity_b: u32,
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

    fn world(s: &mut Spring, address: u32, points: [Vec4; 2]) {
        let log = Rc::clone(&s.log);
        let (transform_a, transform_b) = (s.entity_a + 0xf0, s.entity_b + 0xf0);
        s.e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let point = if a[1] == transform_a {
                points[0]
            } else {
                assert_eq!(a[1], transform_b);
                points[1]
            };
            store_vec(e, a[0], point);
            Ret::default()
        });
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
    fn world_space_pivots_go_into_each_entitys_space() {
        Diff::new(entry!(
            0x00d4_d390,
            hkpspringaction_utility::world_space_pivots_go_into_each_entitys_space(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_f690])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x58, APPLY_FORCE);
            let entity = |e: &mut Engine| {
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(entity + 0xe0, vtable);
                entity
            };
            let entity_a = entity(e);
            let entity_b = entity(e);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x18, entity_a);
            e.mem.set_u32(this + 0x1c, entity_b);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.5);
            e.mem.set_f32(MINIMUM_LENGTH, 0.001);
            log_double(e, &log, ENTITY_ACTIVATE, 0);
            let applied: Applied = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&applied);
            e.register_double(APPLY_FORCE, move |e, a| {
                copy.borrow_mut()
                    .push((a.to_vec(), load_vec(e, a[2]), load_vec(e, a[3])));
                Ret::default()
            });
            let mut s = Spring {
                e,
                log,
                this,
                entity_a,
                entity_b,
            };
            let pivot_a = s.e.mem.alloc(0x10);
            let pivot_b = s.e.mem.alloc(0x10);
            store_vec(s.e, pivot_a, [1.0, 2.0, 3.0, 0.0]);
            store_vec(s.e, pivot_b, [4.0, 6.0, 3.0, 0.0]);
            world(
                &mut s,
                SET_TRANSFORMED_INVERSE_POS,
                [[0.5 + case.word(0) as f32; 4], [0.25; 4]],
            );
            args![s.this, pivot_a, pivot_b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpstiffspringdrawer_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpstiffspringdrawer_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const DRAW_PIVOTS: u32 = 0x00de_44c0;
    const DRAW_ARROW: u32 = 0x00e1_0d50;

    const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;

    const SET_DISPLAY_HANDLER: u32 = 0x00e1_0a10;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const UPDATE_COMMON_PARAMETERS: u32 = 0x00de_47e0;

    fn scene(e: &mut Engine, length: f32, a: [f32; 4], b: [f32; 4]) -> (u32, u32, u32) {
        let drawer = e.mem.alloc(0x100);
        let data = e.mem.alloc(0x60);
        let constraint = e.mem.alloc(0x20);
        e.mem.set_u32(constraint + 0xc, data);
        e.mem.set_f32(data + 0x44, length);
        store_vec(e, data + 0x30, b);
        store_vec(e, data + 0x20, a);
        let display = e.mem.alloc(0x10);
        e.mem.set_u32(display, DISPLAY_VTABLE);
        (drawer, constraint, display)
    }

    fn setup(e: &mut Engine) -> EventLog {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        let log: EventLog = Rc::new(RefCell::new(Vec::new()));
        for address in [
            SET_DISPLAY_HANDLER,
            UPDATE_COMMON_PARAMETERS,
            DRAW_PIVOTS,
            DRAW_ARROW,
            RGB_FROM_FLOATS,
        ] {
            let double_log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                let mut entry = vec![address];
                entry.extend_from_slice(a);
                double_log.borrow_mut().push(entry);
                Ret {
                    eax: COLOR,
                    ..Ret::default()
                }
            });
        }
        let transform_log = Rc::clone(&log);
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            transform_log
                .borrow_mut()
                .push(vec![SET_TRANSFORMED_POS, a[0], a[2]]);
            let position = load_vec(e, a[2]);
            store_vec(e, a[0], position);
            Ret::default()
        });
        e.put_vtable(
            DISPLAY_VTABLE,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, DRAW_LINE_DOUBLE],
        );
        let line_log = Rc::clone(&log);
        e.register_double(DRAW_LINE_DOUBLE, move |e, a| {
            let mut entry = vec![DRAW_LINE_DOUBLE, a[0]];
            for vector in [a[1], a[2]] {
                entry.extend((0..4).map(|lane| e.mem.u32(vector + 4 * lane)));
            }
            entry.extend_from_slice(&a[3..]);
            line_log.borrow_mut().push(entry);
            Ret::default()
        });
        log
    }

    const COLOR: u32 = 0x1234_abcd;

    const DISPLAY_VTABLE: u32 = 0x0900_3000;

    const DRAW_LINE_DOUBLE: u32 = 0x0900_0024;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_stiff_spring_drawer_draw_constraint() {
        Diff::new(entry!(
            0x00de_7580,
            hkpstiffspringdrawer_vector::hkp_stiff_spring_drawer_draw_constraint(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00e1_0a10, 0x00de_47e0, 0x00c7_f640, 0x00de_44c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00de_4530])
        .setup(|e, case| {
            let _log = setup(e);
            let a = [1.0 + case.word(0) as f32, 2.0, 3.0, 4.0];
            let b = [4.0, 6.0, 15.0, 4.5];
            let (drawer, constraint, display) = scene(e, 2.6, a, b);
            args![drawer, constraint, display, 77u32, 88u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpstoragesampledheightfieldshape_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::springs_and_storage::hkpstoragesampledheightfieldshape_vector;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE: u32 = 0x0040_1000;

    const CELL_BIAS: u32 = 0x011b_1bd0;

    const LARGE_F32: u32 = 0x0104_da48;

    const ONE_F32: u32 = 0x0101_2068;

    const ONE_F64: u32 = 0x0101_2070;

    const LARGE: f32 = 3.0e30;

    type HeightQueries = Rc<RefCell<Vec<(u32, u32)>>>;

    fn height_field(e: &mut Engine, flip: u8) -> (u32, HeightQueries) {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let asked_log = Rc::clone(&asked);
        e.register_double(HEIGHT_SLOT_DOUBLE, move |_, a| {
            asked_log.borrow_mut().push((a[1], a[2]));
            Ret {
                st0: surface(a[1], a[2]),
                ..Ret::default()
            }
        });
        e.register_double(FLAG_SLOT_DOUBLE, move |e, a| {
            e.mem.set_u8(a[1], flip);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x34, HEIGHT_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x38, FLAG_SLOT_DOUBLE);
        let field = e.mem.alloc(0x80);
        e.mem.set_u32(field, vtable);
        e.mem.set_u32(field + 0x10, 4);
        e.mem.set_u32(field + 0x14, 4);
        for lane in 0..4 {
            e.mem.set_f32(field + 0x20 + 4 * lane, 1.0);
            e.mem.set_f32(field + 0x30 + 4 * lane, 1.0);
        }
        (field, asked)
    }

    const FLAG_SLOT_DOUBLE: u32 = 0x0900_0038;

    const HEIGHT_SLOT_DOUBLE: u32 = 0x0900_0034;

    fn surface(column: u32, row: u32) -> f64 {
        f64::from(2 * column + 3 * row) + f64::from(column * row) / 4.0
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn constructor_copies_the_source_and_samples_its_heights() {
        Diff::new(entry!(0x00d4_9750, hkpstoragesampledheightfieldshape_vector::constructor_copies_the_source_and_samples_its_heights(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x0040_1000])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(ONE_F32, 1.0f32);
                e.set_global(LARGE_F32, LARGE);
                e.set_global(ONE_F64, 1.0f64);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                for lane in 0..4 {
                    e.set_global(CELL_BIAS + 4 * lane, 196608.0f32);
                }

                let (source, _asked) = height_field(e, 1);
                e.mem.set_u32(source + 0x10, 3);
                e.mem.set_u32(source + 0x14, 2);
                e.mem.set_u32(source + 0x18, 0x7fa0_0000);
                for lane in 0..16 {
                    e.mem.set_u8(source + 0x20 + lane, lane as u8 + 1);
                    e.mem.set_u8(source + 0x50 + lane, 0x80 + case.word(0) as u8 + lane as u8);
                }
                let requests = Rc::new(RefCell::new(Vec::new()));
                let request_log = Rc::clone(&requests);
                let storage = e.mem.alloc(0x40);
                e.register_double(ALLOCATE, move |_, a| {
                    request_log.borrow_mut().push(a[0]);
                    Ret {
                        eax: storage,
                        ..Ret::default()
                    }
                });
                let this = e.mem.alloc(0x80);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}
