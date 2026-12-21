//! Differential fixtures for phantoms and physics contexts.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpphysicssystem_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicssystem_callback;
    const BODIES: u32 = 0x08;

    const CONSTRAINTS: u32 = 0x14;

    const ACTIONS: u32 = 0x20;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const ALLOCATE: u32 = 0x0900_0104;

    const ALLOCATE_GRANT: u32 = 0x0900_010c;

    const FREE: u32 = 0x0900_0110;

    fn fill_array(e: &mut Engine, array: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(4 * (items.len() as u32 + 4));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn physics_system_remove_rigid_body() {
        Diff::new(entry!(
            0x00d0_6130,
            hkpphysicssystem_callback::physics_system_remove_rigid_body(Ptr, i32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let array: u32 = BODIES;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xa1, 0xa2, 0xa3], 4);
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            args![system, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_remove_constraint() {
        Diff::new(entry!(
            0x00d0_61b0,
            hkpphysicssystem_callback::physics_system_remove_constraint(Ptr, i32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let array: u32 = CONSTRAINTS;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xa1, 0xa2, 0xa3], 4);
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            args![system, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_remove_action() {
        Diff::new(entry!(
            0x00d0_61f0,
            hkpphysicssystem_callback::physics_system_remove_action(Ptr, i32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let array: u32 = ACTIONS;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xa1, 0xa2, 0xa3], 4);
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            args![system, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpplaneshape_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpplaneshape_callback;
    use engine_typed::havok::HAVOK;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ABSOLUTE_MASK: u32 = 0x0101_7d10;

    const CENTRE: u32 = 0x20;

    const HALF_EXTENTS: u32 = 0x30;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const ONES: u32 = 0x010e_c7f0;

    const PLANE: u32 = 0x10;

    fn collector_with_early_out(e: &mut Engine, early_out: f32) -> (u32, u32) {
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable, 0x0900_0400);
        let collector = e.mem.alloc(0x10);
        e.mem.set_u32(collector, vtable);
        e.mem.set_f32(collector + 4, early_out);
        let seen = e.mem.alloc(0x50);
        e.register_double(0x0900_0400, move |e, a| {
            for word in 0..0x14 {
                let value = e.mem.u32(a[2] + 4 * word);
                e.mem.set_u32(seen + 4 * word, value);
            }
            Ret::default()
        });
        (collector, seen)
    }

    fn plane_shape(e: &mut Engine) -> u32 {
        let shape = e.mem.alloc(0x40);
        set_vec(e, shape + PLANE, [0.0, 1.0, 0.0, 0.0]);
        set_vec(e, shape + CENTRE, [0.0; 4]);
        set_vec(e, shape + HALF_EXTENTS, [10.0, 10.0, 10.0, 0.0]);
        shape
    }

    fn set_vec(e: &mut Engine, address: u32, v: Vec4) {
        store_vec(e, address, v);
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn plane_shape_cast_sphere() {
        Diff::new(entry!(
            0x00d5_5000,
            hkpplaneshape_callback::plane_shape_cast_sphere(Ptr, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(&[0x007f, 0x027f])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            let (x, start, end, radius, limit) = match case.word(0) {
                0 => (1., 2., -1., 0.5, -1.),
                1 => (1., 2., -1., 0.5, 3.),
                2 => (1., 2., 1., 0.5, 0.),
                3 => (1., 2., -1., 0.5, 4.),
                4 => (1., 0.25, -1., 0.5, 0.),
                5 => (11., 2., -1., 0.5, 0.),
                _ => (1., 0.06, -2.3, 0., 0.),
            };
            let from: Vec4 = [x, start, 0.0, 0.0];
            let to: Vec4 = [x, end, 0.0, 0.0];
            for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            let shape = plane_shape(e);
            let input = e.mem.alloc(0x40);
            set_vec(e, input, from);
            set_vec(e, input + 0x10, to);
            e.mem.set_f32(input + 0x30, radius);
            e.mem.set_f32(input + 0x34, limit);
            let (collector, _seen) = collector_with_early_out(e, 1.0);
            args![shape, input, 0x1234u32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn plane_casts_round_the_span_before_division() {
        for (word, expected) in [(0x007f, 0x3cd0_456d), (0x027f, 0x3cd0_456c)] {
            let mut e = Engine::new();
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
            }
            let stream = e.mem.alloc(0x40);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            let shape = Ptr::new(plane_shape(&mut e));
            let input = e.mem.alloc(0x40);
            let output = e.mem.alloc(0x50);
            let flag = e.mem.alloc(4);
            let (collector, seen) = collector_with_early_out(&mut e, 1.0);
            set_vec(&mut e, input, [1., 0.06, 0., 0.]);
            set_vec(&mut e, input + 16, [1., -2.3, 0., 0.]);
            let saved = engine_core::x87::control_word();
            engine_core::x87::set_control_word(word);
            hkpplaneshape_callback::plane_shape_cast_sphere(
                &mut e, shape, input, 0x1234, collector,
            );
            hkpplaneshape_callback::plane_shape_cast_ray_impl(&mut e, shape, flag, input, output);
            engine_core::x87::set_control_word(saved);
            assert_eq!(e.mem.u32(seen + 16), expected);
            assert_eq!(e.mem.u32(output + 16), expected);
        }
    }

    #[test]
    fn plane_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00d5_52f0,
            hkpplaneshape_callback::plane_shape_cast_ray_impl(Ptr, u32, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(&[0x007f, 0x027f])
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let (start, end) = [(3., -1.), (-3., -1.), (0.06, -2.3)][case.word(0) as usize];
            let from: Vec4 = [1.0, start, 0.0, 0.0];
            let to: Vec4 = [1.0, end, 0.0, 0.0];

            for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            let shape = plane_shape(e);
            let stream = e.mem.alloc(0x40);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 3);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let input = e.mem.alloc(0x40);
            set_vec(e, input, from);
            set_vec(e, input + 0x10, to);
            let output = e.mem.alloc(0x50);
            e.mem.set_u32(output + 0x40, 2);
            let flag = e.mem.alloc(8);
            e.mem.set_u8(flag, 0xaa);
            args![shape, flag, input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphantom_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphantom_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LISTENER_SLOT: u32 = 0x0900_0010;

    fn listener_with_slot(e: &mut Engine, offset: u32, handler: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + offset, handler);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, vtable);
        listener
    }

    fn make_list(e: &mut Engine, phantom: u32, offset: u32, entries: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * entries.len().max(1) as u32 + 8);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 + 4 * index as u32, *entry);
        }

        e.mem.set_u32(phantom + offset, data + 4);
        e.mem.set_i32(phantom + offset + 4, entries.len() as i32);
        e.mem.set_u32(phantom + offset + 8, entries.len() as u32);
        data
    }

    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const BOUNDING_LOWER_CLAMP: u32 = 0x0126_7e30;

    const BOUNDING_UPPER_CLAMP: u32 = 0x011b_6d70;

    type Vec4 = [f32; 4];

    fn quantizing_phantom(e: &mut Engine) -> (u32, u32) {
        let phantom = e.mem.alloc(0xa4);
        let world = e.mem.alloc(0x400);
        let input = e.mem.alloc(0x60);
        e.mem.set_u32(phantom + 8, world);
        e.mem.set_u32(world + 0x78, input);
        set_vec(e, input + 0x20, [1.0; 4]);
        set_vec(e, input + 0x30, [0.0; 4]);
        set_vec(e, input + 0x40, [2.0; 4]);
        set_vec(e, BOUNDING_UPPER_CLAMP, [1.0e9; 4]);
        set_vec(e, BOUNDING_LOWER_CLAMP, [0.0; 4]);
        (phantom, world)
    }

    fn set_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn the_unnamed_listener_call_does_not_sweep_nulls() {
        Diff::new(entry!(
            0x00d0_7910,
            hkpphantom_dispatch::the_unnamed_listener_call_does_not_sweep_nulls(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            record(e, &log, LISTENER_SLOT + 0x100, 0);
            let first = listener_with_slot(e, 0x10, LISTENER_SLOT + 0x100);
            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x98, &[0, first][case.word(0) as usize..]);
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_set_bounding_volume_data() {
        Diff::new(entry!(
            0x00d0_7950,
            hkpphantom_dispatch::hkp_phantom_set_bounding_volume_data(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (phantom, _) = quantizing_phantom(e);
            let aabb = e.mem.alloc(0x20);

            set_vec(e, aabb, [1.25, 2.5, -10.0, 150_994_944.0]);
            set_vec(
                e,
                aabb + 0x10,
                [
                    3.0,
                    2.5,
                    if case.word(0) == 0 { 1.0e12 } else { 0.25 },
                    150_994_976.0,
                ],
            );
            e.mem.set_u32(phantom + 0x4c, 0xffff_ffff);
            args![phantom, aabb].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_remove_null_overlap_listeners() {
        Diff::new(entry!(
            0x00d0_7a90,
            hkpphantom_dispatch::hkp_phantom_remove_null_overlap_listeners(Ptr)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let phantom = e.mem.alloc(0xa4);
            make_list(
                e,
                phantom,
                0x8c,
                &[1, 0, 2, 0, 0, 3][..6 - case.word(0) as usize],
            );
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn null_phantom_listeners_are_swept_out() {
        Diff::new(entry!(
            0x00d0_7af0,
            hkpphantom_dispatch::null_phantom_listeners_are_swept_out(Ptr)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x98, &[0, 5, 0][case.word(0) as usize..]);
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphysicssystem_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicssystem_dispatch;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ALLOCATE: u32 = 0x0900_0104;

    const ALLOCATE_GRANT: u32 = 0x0900_010c;

    const FREE: u32 = 0x0900_0110;

    const ACTIONS: u32 = 0x20;

    const BODIES: u32 = 0x08;

    const CONSTRAINTS: u32 = 0x14;

    const PHANTOMS: u32 = 0x2c;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn fill_array(e: &mut Engine, array: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(4 * (items.len() as u32 + 4));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn physics_system_remove_all() {
        Diff::new(entry!(
            0x00d0_6090,
            hkpphysicssystem_dispatch::physics_system_remove_all(Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + BODIES, &[0x11, 0, 0x12], 4);
            fill_array(e, system + PHANTOMS, &[0x21], 4);
            fill_array(e, system + CONSTRAINTS, &[0, 0x31], 4);
            fill_array(
                e,
                system + ACTIONS,
                &[0x41, 0x42][..1 + case.word(0) as usize],
                4,
            );
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            args![system].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphantomdisplayviewer_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphantomdisplayviewer_geometry;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const DISPLAY_AABB_CONSTRUCT: u32 = 0x00de_1210;

    const DISPLAY_AABB_SET_EXTENTS: u32 = 0x00de_1170;

    const HANDLER_WORD_A: u32 = 0x0126_8ff0;

    const HANDLER_WORD_B: u32 = 0x0126_8ff4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn list_with(s: &mut Scene<'_>, entries: &[u32], capacity: u32) {
        let data = s.e.mem.alloc(0x40);
        for (index, entry) in entries.iter().enumerate() {
            s.e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        s.e.mem.set_u32(s.listener + 4, data);
        s.e.mem.set_u32(s.listener + 8, entries.len() as u32);
        s.e.mem.set_u32(s.listener + 0xc, capacity);
    }

    fn shown_item(e: &mut Engine, owner: u32) -> u32 {
        let item = e.mem.alloc(0x40);
        e.mem.set_u32(item + 0x18, owner);
        item
    }

    fn step_scene<'a>(e: &'a mut Engine, phantoms: u32) -> StepScene<'a> {
        let s = scene(e);
        s.e.set_global(PROFILE_SLOT, 3u32);
        let records = s.e.mem.alloc(0x30);
        let stream = s.e.mem.alloc(0x10);
        s.e.mem.set_u32(stream + 4, records);
        s.e.mem.set_u32(stream + 0xc, records);
        s.e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let table = s.e.mem.alloc(0x40);
        s.e.mem.set_u32(table + 0x18, SLOT_GET_AABB);
        let step = s.e.mem.alloc(0x200);
        let list = s.e.mem.alloc(0x40);
        for index in 0..phantoms {
            let object = s.e.mem.alloc(0x20);
            s.e.mem.set_u32(object, table);
            s.e.mem.set_u32(object + 8, index);
            s.e.mem.set_u32(list + 4 * index, object);
        }
        s.e.mem.set_u32(step + 0x110, list);
        s.e.mem.set_u32(step + 0x114, phantoms);
        let sink = Rc::clone(&s.log);
        s.e.register_double(SLOT_GET_AABB, move |e, a| {
            sink.borrow_mut().push((SLOT_GET_AABB, a.to_vec()));
            let index = e.mem.u32(a[0] + 8) as f32;
            for lane in 0..4 {
                e.mem.set_f32(a[1] + 4 * lane, index);
                e.mem.set_f32(a[1] + 0x10 + 4 * lane, index + 1.0);
            }
            Ret::default()
        });
        let box_table = s.e.mem.alloc(0x10);
        s.e.mem.set_u32(box_table, SLOT_BOX_DESTRUCT);
        let sink = Rc::clone(&s.log);
        s.e.register_double(DISPLAY_AABB_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((DISPLAY_AABB_CONSTRUCT, a.to_vec()));
            e.mem.set_u32(a[0], box_table);
            Ret::default()
        });
        let sink = Rc::clone(&s.log);
        s.e.register_double(DISPLAY_AABB_SET_EXTENTS, move |e, a| {
            sink.borrow_mut().push((
                DISPLAY_AABB_SET_EXTENTS,
                vec![a[0], e.mem.f32(a[1]).to_bits(), e.mem.f32(a[2]).to_bits()],
            ));
            Ret::default()
        });
        let sink = Rc::clone(&s.log);
        s.e.register_double(SLOT_UPDATE_ALL, move |e, a| {
            sink.borrow_mut().push((
                SLOT_UPDATE_ALL,
                vec![a[0], e.mem.u32(a[1]), e.mem.u32(a[1] + 4), a[2], a[3], a[4]],
            ));
            Ret::default()
        });
        for address in [SLOT_SHOW, SLOT_BOX_DESTRUCT] {
            record(s.e, &s.log, address, 0);
        }
        let top = s.e.mem.u32(s.router);
        StepScene { s, step, top }
    }

    const SLOT_BOX_DESTRUCT: u32 = 0x0900_050a;

    const SLOT_GET_AABB: u32 = 0x0900_0507;

    const SLOT_SHOW: u32 = 0x0900_0508;

    const SLOT_UPDATE_ALL: u32 = 0x0900_0509;

    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        listener: u32,

        router: u32,
    }

    struct StepScene<'a> {
        s: Scene<'a>,
        step: u32,

        top: u32,
    }

    fn record(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    fn scene<'a>(e: &'a mut Engine) -> Scene<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        e.set_global(HANDLER_WORD_A, WORD_A);
        e.set_global(HANDLER_WORD_B, WORD_B);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x10, SLOT_FREE);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, table);
        let router = e.mem.alloc(0x20);
        let stack = e.mem.alloc(0x4000);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let handler_table = e.mem.alloc(0x80);
        e.mem.set_u32(handler_table + 4, SLOT_ADD_GEOMETRIES);
        e.mem.set_u32(handler_table + 0xc, SLOT_SET_COLOUR);
        e.mem.set_u32(handler_table + 0x10, SLOT_SHOW);
        e.mem.set_u32(handler_table + 0x38, SLOT_UPDATE_ALL);
        let handler = e.mem.alloc(8);
        e.mem.set_u32(handler, handler_table);
        let listener = e.mem.alloc(0x40) + 0x20;
        e.mem.set_u32(listener - 0x10, handler);
        e.mem.set_u32(listener - 0x14, handler);
        record(e, &log, SLOT_FREE, 0);
        Scene {
            e,
            log,
            listener,

            router,
        }
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_ADD_GEOMETRIES: u32 = 0x0900_0502;

    const SLOT_FREE: u32 = 0x0900_0504;

    const SLOT_SET_COLOUR: u32 = 0x0900_0503;

    const WORD_A: u32 = 0x1234;

    const WORD_B: u32 = 0x5678;

    #[test]
    fn hkp_phantom_display_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_67b0,
            hkpphantomdisplayviewer_geometry::hkp_phantom_display_viewer_post_simulation_callback(
                Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let mut t = step_scene(e, 3);
            let first = shown_item(t.s.e, 0x71);
            let second = shown_item(t.s.e, 0x72);
            list_with(&mut t.s, &[first, second][..1 + case.word(0) as usize], 4);
            let (listener, _top) = (t.s.listener, t.top);
            args![listener, t.step].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00de_1210, 0x00de_1170])
        .run()
        .assert_same();
    }
}
mod hkpphysicsdata_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicsdata_geometry;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const LOAD_CONTACT_POINTS: u32 = 0x00dc_e7b0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REGISTER_ALL_AGENTS: u32 = 0x00cb_fd20;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const WORLD_ADD_PHYSICS_SYSTEM: u32 = 0x00c9_7f80;

    const WORLD_CINFO_CONSTRUCT: u32 = 0x00c9_0b80;

    const WORLD_CONSTRUCT: u32 = 0x00c9_5a80;

    const WORLD_UPDATE_COLLISION_FILTER: u32 = 0x00c9_6ff0;

    fn world_rig<'a>(e: &'a mut Engine, stored_info: u32) -> WorldRig<'a> {
        let f = fixture(e);
        let world = f.e.mem.alloc(0x100);
        f.e.mem.set_u32(world + 0x80, 0xd15);
        let block_log = Rc::clone(&f.log);
        f.e.register_double(WORLD_CONSTRUCT, move |_, a| {
            block_log.borrow_mut().push((WORLD_CONSTRUCT, a.to_vec()));
            Ret {
                eax: world,
                ..Ret::default()
            }
        });
        let info_log = Rc::clone(&f.log);
        f.e.register_double(WORLD_CINFO_CONSTRUCT, move |e, a| {
            info_log
                .borrow_mut()
                .push((WORLD_CINFO_CONSTRUCT, a.to_vec()));
            e.mem.set_u32(a[0] + 0x6c, 0x61);
            e.mem.set_u32(a[0] + 0x5c, 0x62);
            e.mem.set_u32(a[0] + 0x58, 0x63);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        for address in [
            REGISTER_ALL_AGENTS,
            WORLD_ADD_PHYSICS_SYSTEM,
            WORLD_UPDATE_COLLISION_FILTER,
            REMOVE_REFERENCE,
        ] {
            record(f.e, &f.log, address, 0);
        }
        let options_log = Rc::clone(&f.log);
        f.e.register_double(LOAD_CONTACT_POINTS, move |e, a| {
            let bytes = e.mem.bytes(a[0], 12);
            let mut seen = vec![a[1], a[2]];
            seen.extend(bytes.iter().map(|b| u32::from(*b)));
            options_log.borrow_mut().push((LOAD_CONTACT_POINTS, seen));
            Ret::default()
        });
        let table = f.e.mem.alloc(0x40);
        f.e.mem.set_u32(table + 0x10, SYSTEM_SAVES);
        let systems: Vec<u32> = (0..2)
            .map(|_| {
                let system = f.e.mem.alloc(0x40);
                f.e.mem.set_u32(system, table);
                system
            })
            .collect();
        let saving = systems[0];
        f.e.register_double(SYSTEM_SAVES, move |e, a| {
            e.mem.set_u8(a[1], u8::from(a[0] == saving));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let this = f.e.mem.alloc(0x20);
        f.e.mem.set_u32(this + 8, stored_info);
        let data = f.e.mem.alloc(8);
        f.e.mem.set_u32(data, systems[0]);
        f.e.mem.set_u32(data + 4, systems[1]);
        f.e.mem.set_u32(this + 0xc, data);
        f.e.mem.set_u32(this + 0x10, 2);
        WorldRig { f, this, world }
    }

    const SYSTEM_SAVES: u32 = 0x0900_0105;

    struct WorldRig<'a> {
        f: Fixture<'a>,
        this: u32,
        world: u32,
    }

    fn fixture<'a>(e: &'a mut Engine) -> Fixture<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 4, SLOT_ALLOCATE);
        e.mem.set_u32(table + 0x10, SLOT_FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_ALLOCATE, move |e, a| {
            sink.borrow_mut().push((SLOT_ALLOCATE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        record(e, &log, SLOT_FREE, 0);

        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let (old, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
            let room = e.mem.alloc(64);
            for index in 0..size {
                let value = e.mem.u32(old + 4 * index);
                e.mem.set_u32(room + 4 * index, value);
            }
            e.mem.set_u32(a[1], room);
            e.mem.set_u32(a[1] + 8, 16);
            Ret::default()
        });
        Fixture { e, log }
    }

    fn record(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    struct Fixture<'a> {
        e: &'a mut Engine,
        log: Log,
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_ALLOCATE: u32 = 0x0900_0101;

    const SLOT_FREE: u32 = 0x0900_0102;

    #[test]
    fn hkp_physics_data_create_world() {
        Diff::new(entry!(
            0x00d4_c0c0,
            hkpphysicsdata_geometry::hkp_physics_data_create_world(Ptr, u8) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00c9_5a80])
        .setup(|e, case| {
            let rig = world_rig(e, 0);
            let cinfo = rig.f.e.mem.alloc(0x100);
            rig.f.e.mem.set_u32(cinfo + 0x58, 0x7777);
            rig.f.e.mem.set_u32(rig.this + 8, cinfo);
            let (this, _world) = (rig.this, rig.world);
            args![this, case.word(0)].to_vec()
        })
        .goes_by_address(&[
            0x00c9_0b80,
            0x00c8_5750,
            0x00cb_fd20,
            0x00c9_7f80,
            0x00dc_e7b0,
            0x00c9_6ff0,
        ])
        .run()
        .assert_same();
    }
}
mod hkpplaneshape_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpplaneshape_group;
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const ONES: u32 = 0x010e_c7f0;

    const VECTOR_SET_MUL3: u32 = 0x00c7_f750;

    fn collector_with_early_out(e: &mut Engine, early_out: f32) -> (u32, u32) {
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable, 0x0900_0400);
        let collector = e.mem.alloc(0x10);
        e.mem.set_u32(collector, vtable);
        e.mem.set_f32(collector + 4, early_out);
        let seen = e.mem.alloc(0x50);
        e.register_double(0x0900_0400, move |e, a| {
            for word in 0..0x14 {
                let value = e.mem.u32(a[2] + 4 * word);
                e.mem.set_u32(seen + 4 * word, value);
            }
            Ret::default()
        });
        (collector, seen)
    }

    #[test]
    fn plane_shape_cast_ray_with_collector_impl() {
        Diff::new(entry!(
            0x00d5_4f90,
            hkpplaneshape_group::plane_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let hit = [0u8, 1u8][case.word(0) as usize];

            for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x20, 0x0900_0410);
            let shape = e.mem.alloc(0x40);
            e.mem.set_u32(shape, vtable);
            let outputs = e.mem.alloc(0x10);
            e.register_double(0x0900_0410, move |e, a| {
                e.mem.set_u8(a[1], hit);
                e.mem.set_u32(outputs, a[3]);

                Ret::default()
            });
            e.register(VECTOR_SET_MUL3, |_, _| Ret::default());
            let (collector, _seen) = collector_with_early_out(e, 0.75);
            let body = e.mem.alloc(0x10);
            e.mem.set_u32(body + 8, 0x7000);
            args![shape, 0x6000u32, body, collector].to_vec()
        })
        .goes_by_address(&[0x00c7_f750])
        .run()
        .assert_same();
    }
}
mod hkpphysicssystem_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicssystem_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACTIONS: u32 = 0x20;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const BODIES: u32 = 0x08;

    const CONSTRAINTS: u32 = 0x14;

    const CONSTRAINT_CLONE: u32 = 0x00cf_3fa0;

    const CONSTRAINT_IS_CONSTRAINED_TO_WORLD: u32 = 0x00cf_2fb0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PHANTOMS: u32 = 0x2c;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0b80;

    const ACTION_CLONE: u32 = 0x0900_0310;

    const ACTION_ENTITIES: u32 = 0x0900_0308;

    const ACTION_PHANTOMS: u32 = 0x0900_030c;

    const ALLOCATE: u32 = 0x0900_0104;

    const ALLOCATE_GRANT: u32 = 0x0900_010c;

    const BODY_CLONE: u32 = 0x0900_0300;

    const FREE: u32 = 0x0900_0110;

    const PHANTOM_CLONE: u32 = 0x0900_0304;

    fn fill_array(e: &mut Engine, array: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(4 * (items.len() as u32 + 4));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
    }

    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, function) in slots {
            e.mem.set_u32(vtable + slot, *function);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn physics_system_clone() {
        Diff::new(entry!(
            0x00d0_6720,
            hkpphysicssystem_link::physics_system_clone(Ptr) -> Ptr
        ))
        .goes_by_address(&[
            0x00cb_0c30,
            0x00cf_2fb0,
            0x00cf_3fa0,
            0x00c8_5750,
            0x00d0_65e0,
            0x00c9_08c0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            e.register(STRING_PTR_CONSTRUCT, |_, _| Ret::default());
            e.register(STRING_PTR_ASSIGN, |_, _| Ret::default());
            e.register(ARRAY_RESERVE, |e, a| {
                let data = e.mem.alloc(4 * a[2]);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            e.register(BODY_CLONE, |_, a| Ret {
                eax: a[0] + 1,
                ..Ret::default()
            });
            e.register(PHANTOM_CLONE, |_, a| Ret {
                eax: a[0] + 2,
                ..Ret::default()
            });
            e.register(CONSTRAINT_IS_CONSTRAINED_TO_WORLD, |e, a| {
                let to_world = e.mem.u8(a[0] + 0x1c);
                e.mem.set_u8(a[1], to_world);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            e.register(CONSTRAINT_CLONE, |_, a| Ret {
                eax: a[0] + 0x100,
                ..Ret::default()
            });
            e.register(ACTION_ENTITIES, |e, a| {
                let data = e.mem.alloc(8);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 4, 2);
                e.mem.set_u32(a[1] + 8, 2);
                let first = e.mem.u32(a[0] + 0x10);
                let second = e.mem.u32(a[0] + 0x14);
                e.mem.set_u32(data, first);
                e.mem.set_u32(data + 4, second);
                Ret::default()
            });
            e.register(ACTION_PHANTOMS, |e, a| {
                let data = e.mem.alloc(4);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 4, 1);
                e.mem.set_u32(a[1] + 8, 1);
                let phantom = e.mem.u32(a[0] + 0x18);
                e.mem.set_u32(data, phantom);
                Ret::default()
            });
            let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(ACTION_CLONE, move |e, a| {
                let read = |array: u32| -> Vec<u32> {
                    let data = e.mem.u32(array);
                    (0..e.mem.u32(array + 4))
                        .map(|index| e.mem.u32(data + 4 * index))
                        .collect()
                };
                log.borrow_mut().push(read(a[1]));
                log.borrow_mut().push(read(a[2]));
                Ret {
                    eax: 0x7777,
                    ..Ret::default()
                }
            });
            let system = e.mem.alloc(0x44);
            let body_vtable = [(0x18, BODY_CLONE)];
            let first = object_with(e, &body_vtable);
            let second = object_with(e, &body_vtable);
            let object = object_with(e, &[(0x2c, PHANTOM_CLONE)]);
            let constraint_a = e.mem.alloc(0x40);
            e.mem.set_u32(constraint_a + 0x14, second);
            e.mem.set_u32(constraint_a + 0x18, first);
            let constraint_b = e.mem.alloc(0x40);
            e.mem.set_u32(constraint_b + 0x14, first);
            e.mem.set_u32(constraint_b + 0x18, second);
            e.mem.set_u8(constraint_b + 0x1c, 1);
            let action = object_with(
                e,
                &[
                    (0x10, ACTION_ENTITIES),
                    (0x14, ACTION_PHANTOMS),
                    (0x1c, ACTION_CLONE),
                ],
            );
            e.mem.set_u32(action + 0x10, second);
            e.mem.set_u32(action + 0x14, first);
            e.mem.set_u32(action + 0x18, object);
            fill_array(e, system + BODIES, &[first, second], 2);
            fill_array(e, system + PHANTOMS, &[object], 1);
            fill_array(e, system + CONSTRAINTS, &[constraint_a, constraint_b], 2);
            fill_array(e, system + ACTIONS, &[0, action], 2);
            e.mem.set_u32(system + 0x3c, 0xabcd);
            e.mem.set_u8(system + 0x40, 9 + case.word(0) as u8);
            args![system].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphysicscontext_listener {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicscontext_listener;
    #[test]
    fn announce_phantom() {
        for owner in [0u32, 0x5000] {
            Diff::new(entry!(
                0x00cd_1f70,
                hkpphysicscontext_listener::announce_phantom(Ptr, u32)
            ))
            .goes_by_address(&[ANNOUNCE_OBJECT])
            .setup(move |e, _| {
                let base = e.mem.alloc(0x70);
                e.mem.set_u32(base + 0xc, owner);
                e.register_double(ANNOUNCE_OBJECT, |_, _| Ret::default());
                args![base + 0x60u32, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }

    #[test]
    fn announce_entity() {
        for owner in [0u32, 0x5000] {
            Diff::new(entry!(
                0x00cd_1f30,
                hkpphysicscontext_listener::announce_entity(Ptr, u32)
            ))
            .goes_by_address(&[ANNOUNCE_OBJECT])
            .setup(move |e, _| {
                let base = e.mem.alloc(0x70);
                e.mem.set_u32(base + 0xc, owner);
                e.register_double(ANNOUNCE_OBJECT, |_, _| Ret::default());
                args![base + 0x5cu32, 0x4000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }

    const ADD_ACTION_LISTENER: u32 = 0x00c9_37a0;

    const ADD_CONSTRAINT_LISTENER: u32 = 0x00c9_37e0;

    const ADD_DELETION_LISTENER: u32 = 0x00c9_3a60;

    const ADD_ENTITY_LISTENER: u32 = 0x00c9_3820;

    const ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;

    const ANNOUNCE_OBJECT: u32 = 0x00cd_1330;

    const GET_WORLD_RECORD: u32 = 0x00c9_1c50;

    const LOCK_WORLD: u32 = 0x00c9_1180;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const RELEASE: u32 = 0x00c9_05b0;

    const REMOVE_ACTION_LISTENER: u32 = 0x00c9_1700;

    const REMOVE_CONSTRAINT_LISTENER: u32 = 0x00c9_1750;

    const REMOVE_DELETION_LISTENER: u32 = 0x00c9_1a70;

    const REMOVE_ENTITY_LISTENER: u32 = 0x00c9_17a0;

    const REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;

    const RESERVE_MORE: u32 = 0x00c9_0940;

    const UNLOCK_WORLD: u32 = 0x00c9_1190;

    const VIEWER_REGISTRATIONS: [u32; 19] = [
        0x00d6_ad40,
        0x00d6_a850,
        0x00d6_a180,
        0x00d6_9a00,
        0x00d6_8e40,
        0x00d6_88d0,
        0x00d6_8800,
        0x00d6_86f0,
        0x00d6_7e10,
        0x00d6_78c0,
        0x00d6_6c90,
        0x00d6_6af0,
        0x00d6_5950,
        0x00d6_51c0,
        0x00d6_4630,
        0x00d6_3da0,
        0x00d6_3400,
        0x00d6_3000,
        0x00d6_2e60,
    ];

    const WITHDRAW_OBJECT: u32 = 0x00cd_10a0;

    const WORLD_LISTENER_TABLES: u32 = 0x00c9_29e0;

    const WORLD_RECORD_CONSTRUCTOR: u32 = 0x00c9_0b80;

    const FREE_SLOT: u32 = 0x0900_0750;

    struct Fx<'a> {
        e: &'a mut Engine,
        this: u32,

        owner: u32,
        world: u32,
        tables: u32,
        allocator: u32,
    }

    const LISTENER_ADDED: u32 = 0x0900_0710;

    const LISTENER_REMOVED: u32 = 0x0900_0720;

    const OUTSIDE: [u32; 23] = [
        OPERATOR_DELETE,
        RELEASE,
        REMOVE_ENTITY_LISTENER,
        REMOVE_PHANTOM_LISTENER,
        REMOVE_ACTION_LISTENER,
        REMOVE_CONSTRAINT_LISTENER,
        ADD_ENTITY_LISTENER,
        ADD_PHANTOM_LISTENER,
        ADD_ACTION_LISTENER,
        ADD_CONSTRAINT_LISTENER,
        REMOVE_DELETION_LISTENER,
        ADD_DELETION_LISTENER,
        LOCK_WORLD,
        UNLOCK_WORLD,
        GET_WORLD_RECORD,
        WORLD_RECORD_CONSTRUCTOR,
        ANNOUNCE_OBJECT,
        WITHDRAW_OBJECT,
        LISTENER_ADDED,
        CONTEXT_LISTENER_ADDED,
        CONTEXT_LISTENER_REMOVED,
        RECORD_DESTRUCTOR,
        FREE_SLOT,
    ];

    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        table
    }

    const CONTEXT_LISTENER_ADDED: u32 = 0x0900_0730;

    const CONTEXT_LISTENER_REMOVED: u32 = 0x0900_0731;

    const RECORD_DESTRUCTOR: u32 = 0x0900_0740;

    const KIND_PLAIN: u32 = 0x0900_0760;

    const KIND_SPECIAL: u32 = 0x0900_0761;

    const UNHOOK_WORLD: u32 = 0x00cd_2080;

    const REMOVE_WORLD: u32 = 0x00cd_2260;

    const HOOK_WORLD: u32 = 0x00cd_22f0;

    const DESTROY_PROCESS_CONTEXT: u32 = 0x00cd_27f0;

    fn context_fixture(e: &mut Engine) -> Fx<'_> {
        for address in OUTSIDE {
            e.register_double(address, |_, _| Ret::default());
        }
        for kind in 1..4 {
            e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
        }
        for kind in 0..4 {
            e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
        }
        for address in VIEWER_REGISTRATIONS {
            e.register_double(address, |_, _| Ret::default());
        }
        let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, free_table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(RESERVE_MORE, |e, a| {
            let (array, element_size) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let fresh = e.mem.alloc(capacity * element_size);
            let old = e.mem.u32(array);
            for word in 0..size * element_size / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(fresh + 4 * word, value);
            }
            e.mem.set_u32(array, fresh);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, owner);
        for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
            let table = vtable_with(
                e,
                &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
            );
            e.mem.set_u32(this + offset, table);
        }
        let world = e.mem.alloc(0x10);
        let tables = e.mem.alloc(0x40);
        e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
            eax: tables,
            ..Ret::default()
        });
        Fx {
            e,
            this,
            owner,
            world,
            tables,
            allocator,
        }
    }
    #[test]
    fn hkp_physics_context_register_all_physics_processes() {
        Diff::new(entry!(
            0x00cd_1ed0,
            hkpphysicscontext_listener::hkp_physics_context_register_all_physics_processes()
        ))
        .goes_by_address(&VIEWER_REGISTRATIONS)
        .max_calls(2000)
        .setup(|e, _| {
            for address in VIEWER_REGISTRATIONS {
                e.register_double(address, |_, _| Ret::default());
            }
            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_constraint_thunks_skip_constraints_whose_data_answers_eleven() {
        Diff::new(entry!(
            0x00cd_1fb0,
            hkpphysicscontext_listener::the_constraint_thunks_skip_constraints_whose_data_answers_eleven(Ptr, u32)
        ))
            .goes_by_address(&[0x00cd_1330])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let f = context_fixture(e);
                f.e.register_double(KIND_PLAIN, |_, _| Ret {
                    eax: 5,
                    ..Ret::default()
                });
                f.e.register_double(KIND_SPECIAL, |_, _| Ret {
                    eax: 0xb,
                    ..Ret::default()
                });
                let plain_table = vtable_with(f.e, &[(0x20, KIND_PLAIN)]);
                let special_table = vtable_with(f.e, &[(0x20, KIND_SPECIAL)]);
                let (plain_data, special_data) = (f.e.mem.alloc(0x10), f.e.mem.alloc(0x10));
                f.e.mem.set_u32(plain_data, plain_table);
                f.e.mem.set_u32(special_data, special_table);
                let (plain, special, _bare) = (
                    f.e.mem.alloc(0x20),
                    f.e.mem.alloc(0x20),
                    f.e.mem.alloc(0x20),
                );
                f.e.mem.set_u32(plain + 0xc, plain_data);
                f.e.mem.set_u32(special + 0xc, special_data);
                let (sub, _owner) = (f.this + 0x64, f.owner);
                args![sub, if case.word(0) == 0 { plain } else { special }].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_action_thunks_pass_the_object_on_through_the_owner() {
        Diff::new(entry!(
            0x00cd_2020,
            hkpphysicscontext_listener::the_action_thunks_pass_the_object_on_through_the_owner(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00cd_1330])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let f = context_fixture(e);
            let (this, _owner, object) = (f.this, f.owner, 0x5000u32 + case.word(0));
            args![this + 0x68, object].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn unhooking_a_world_removes_its_record_and_tells_the_listeners() {
        Diff::new(entry!(
            0x00cd_2080,
            hkpphysicscontext_listener::unhooking_a_world_removes_its_record_and_tells_the_listeners(Ptr, u32)
        ))
            .goes_by_address(&[
                0x00c9_17a0,
                0x00c9_17f0,
                0x00c9_1700,
                0x00c9_1750,
                0x00cd_10a0,
                0x00c9_29e0,
            ])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let mut f = context_fixture(e);
                let (this, world, _owner, _tables) = (f.this, f.world, f.owner, f.tables);
                f.set_array(this + 0x6c, &[0x111, world, 0x333]);
                let _records = f.add_records();
                f.fill_tables([
                    &[0xe1, 0xe2][..1 + case.word(0) as usize],
                    &[0xf1],
                    &[],
                    &[0xc1, 0xc2, 0xc3],
                ]);
                args![this, world].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn removing_a_world_tells_the_listeners_and_unhooks_it() {
        Diff::new(entry!(
            0x00cd_2260,
            hkpphysicscontext_listener::removing_a_world_tells_the_listeners_and_unhooks_it(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c9_1a70, 0x00cd_2080])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let mut f = context_fixture(e);
            f.e.register_double(UNHOOK_WORLD, |_, _| Ret::default());
            let (this, world) = (f.this, f.world);
            let _listeners = f.add_context_listeners();
            f.set_array(
                this + 0x6c,
                &[0x111, world, 0x333][..1 + 2 * case.word(0) as usize],
            );
            args![this, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hooking_a_world_appends_and_announces_a_record() {
        Diff::new(entry!(
            0x00cd_22f0,
            hkpphysicscontext_listener::hooking_a_world_appends_and_announces_a_record(Ptr, u32)
        ))
        .goes_by_address(&[
            0x00c9_1180,
            0x00c9_3820,
            0x00c9_3860,
            0x00c9_37a0,
            0x00c9_37e0,
            0x00c8_5750,
            0x00c9_0b80,
            0x00c9_1c50,
            0x00cd_1330,
            0x00c9_29e0,
            0x00c9_1190,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let mut f = context_fixture(e);
            let (this, world, _owner, _tables) = (f.this, f.world, f.owner, f.tables);
            let _records = f.add_records();
            f.fill_tables([
                &[0xe1],
                &[],
                &[0xa1, 0xa2][..1 + case.word(0) as usize],
                &[],
            ]);
            args![this, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_listener_is_added_once_growing_the_array_when_it_is_full() {
        Diff::new(entry!(
            0x00cd_2470,
            hkpphysicscontext_listener::a_listener_is_added_once_growing_the_array_when_it_is_full(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let mut f = context_fixture(e);
            let (this, _allocator) = (f.this, f.allocator);
            f.set_array(this + 0x84, &[10]);
            f.e.mem.set_u32(this + 0x8c, 1);
            args![this, 10u32 + 10 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn switching_the_process_context_unhooks_and_hooks_every_world() {
        Diff::new(entry!(
            0x00cd_24d0,
            hkpphysicscontext_listener::switching_the_process_context_unhooks_and_hooks_every_world(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00cd_2080, 0x00cd_22f0])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let (before, after, _unhooked, _hooked) = [
                (1u32, 1u32, true, true),
                (1, 0, true, false),
                (0, 1, false, true),
                (0, 0, false, false),
            ][case.word(0) as usize];

            let mut f = context_fixture(e);
            f.e.register_double(UNHOOK_WORLD, |_, _| Ret::default());
            f.e.register_double(HOOK_WORLD, |_, _| Ret::default());
            let this = f.this;
            f.set_array(this + 0x6c, &[0x111, 0x222]);
            f.e.mem.set_u32(this + 0xc, before);
            args![this + 8, after].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn adding_a_world_hooks_the_deletion_listener_and_tells_the_listeners() {
        Diff::new(entry!(
            0x00cd_2530,
            hkpphysicscontext_listener::adding_a_world_hooks_the_deletion_listener_and_tells_the_listeners(Ptr, u32)
        ))
            .goes_by_address(&[0x00c9_3a60, 0x00c8_5750, 0x00cd_22f0])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let mut f = context_fixture(e);
                f.e.register_double(HOOK_WORLD, |_, _| Ret::default());
                let (this, world, _allocator) = (f.this, f.world, f.allocator);
                let _listeners = f.add_context_listeners();
                f.set_array(this + 0x6c, &[0x111][..case.word(0) as usize]);
                args![this, world].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_destructor_removes_the_worlds_and_frees_owned_arrays() {
        Diff::new(entry!(
            0x00cd_2690,
            hkpphysicscontext_listener::the_destructor_removes_the_worlds_and_frees_owned_arrays(
                Ptr
            )
        ))
        .goes_by_address(&[0x00cd_2260, 0x00c8_5750, 0x00cd_27f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let mut f = context_fixture(e);
            f.e.register_double(REMOVE_WORLD, |_, _| Ret::default());
            f.e.register_double(DESTROY_PROCESS_CONTEXT, |_, _| Ret::default());
            let (this, _allocator) = (f.this, f.allocator);
            f.add_context_listeners();
            f.set_array(
                this + 0x6c,
                &[0x111, 0x222, 0x333][..2 + case.word(0) as usize],
            );
            let _records = f.add_records();
            let _listeners_data = f.e.mem.u32(this + 0x84);
            let _worlds_data = f.e.mem.u32(this + 0x6c);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    impl Fx<'_> {
        fn add_context_listeners(&mut self) -> [u32; 2] {
            let table = vtable_with(
                self.e,
                &[(4, CONTEXT_LISTENER_ADDED), (8, CONTEXT_LISTENER_REMOVED)],
            );
            let listeners = [self.e.mem.alloc(0x10), self.e.mem.alloc(0x10)];
            for listener in listeners {
                self.e.mem.set_u32(listener, table);
            }
            self.set_array(self.this + 0x84, &listeners);
            listeners
        }
        fn add_records(&mut self) -> u32 {
            let table = vtable_with(self.e, &[(0, RECORD_DESTRUCTOR)]);
            let records = self.e.mem.alloc(4 * 0xf0);
            for record in 0..3u32 {
                let at = records + record * 0xf0;
                for word in 1..0x3c {
                    self.e
                        .mem
                        .set_u32(at + 4 * word, 0x1000 * (record + 1) + word);
                }
                self.e.mem.set_u32(at, table);
            }
            self.e.mem.set_u32(self.this + 0x78, records);
            self.e.mem.set_u32(self.this + 0x7c, 3);
            self.e.mem.set_u32(self.this + 0x80, 4);
            records
        }
        fn fill_tables(&mut self, items: [&[u32]; 4]) {
            for (data_at, entries) in [0x08, 0x2c, 0x20, 0x14].into_iter().zip(items) {
                self.set_array(self.tables + data_at, entries);
            }
        }
        fn set_array(&mut self, base: u32, items: &[u32]) {
            let data = self.e.mem.alloc(4 * items.len() as u32 + 16);
            for (index, item) in items.iter().enumerate() {
                self.e.mem.set_u32(data + 4 * index as u32, *item);
            }
            self.e.mem.set_u32(base, data);
            self.e.mem.set_u32(base + 4, items.len() as u32);
            self.e.mem.set_u32(base + 8, items.len() as u32 + 4);
        }
    }
}

mod hkpphysicssystemwithcontacts_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicssystemwithcontacts_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONTACTS: u32 = 0x44;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SYSTEM_COPY: u32 = 0x00d0_6290;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const SLOT_ALLOCATE_BYTES: u32 = 0x0900_0201;

    const SLOT_FREE: u32 = 0x0900_0202;

    fn record(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    fn set_contacts(e: &mut Engine, system: u32, words: &[u32], capacity_word: u32) -> u32 {
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *word);
        }
        e.mem.set_u32(system + CONTACTS, data);
        e.mem.set_u32(system + CONTACTS + 4, words.len() as u32);
        e.mem.set_u32(system + CONTACTS + 8, capacity_word);
        data
    }

    #[test]
    fn assignment_copies_the_words_into_storage_that_is_large_enough() {
        Diff::new(entry!(
            0x00dc_ebd0,
            hkpphysicssystemwithcontacts_object::assignment_copies_the_words_into_storage_that_is_large_enough(Ptr, Ptr)
        ))
            .goes_by_address(&[0x00d0_6290, 0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                let given: u32 = 64;

                let log: Log = Rc::default();
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0xc, SLOT_ALLOCATE_BYTES);
                e.mem.set_u32(table + 0x10, SLOT_FREE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, table);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(SLOT_ALLOCATE_BYTES, move |e, a| {
                    sink.borrow_mut()
                        .push((SLOT_ALLOCATE_BYTES, vec![a[0], e.mem.u32(a[1])]));
                    e.mem.set_u32(a[1], given);
                    Ret {
                        eax: e.mem.alloc(given),
                        ..Ret::default()
                    }
                });
                record(e, &log, SLOT_FREE, 0);
                let (log, _) = (log, allocator);
                record(e, &log, SYSTEM_COPY, 0);
                let this = e.mem.alloc(0x60);
                let source = e.mem.alloc(0x60);
                let _own = set_contacts(e, this, &[9, 9, 9, 9], 4);
                set_contacts(e, source, &[1, 2, 3][..2 + case.word(0) as usize], 3);
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpphysicscontext_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicscontext_query;
    const ADD_ACTION_LISTENER: u32 = 0x00c9_37a0;

    const ADD_CONSTRAINT_LISTENER: u32 = 0x00c9_37e0;

    const ADD_DELETION_LISTENER: u32 = 0x00c9_3a60;

    const ADD_ENTITY_LISTENER: u32 = 0x00c9_3820;

    const ADD_PHANTOM_LISTENER: u32 = 0x00c9_3860;

    const ANNOUNCE_OBJECT: u32 = 0x00cd_1330;

    const GET_WORLD_RECORD: u32 = 0x00c9_1c50;

    const LOCK_WORLD: u32 = 0x00c9_1180;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const RELEASE: u32 = 0x00c9_05b0;

    const REMOVE_ACTION_LISTENER: u32 = 0x00c9_1700;

    const REMOVE_CONSTRAINT_LISTENER: u32 = 0x00c9_1750;

    const REMOVE_DELETION_LISTENER: u32 = 0x00c9_1a70;

    const REMOVE_ENTITY_LISTENER: u32 = 0x00c9_17a0;

    const REMOVE_PHANTOM_LISTENER: u32 = 0x00c9_17f0;

    const RESERVE_MORE: u32 = 0x00c9_0940;

    const UNLOCK_WORLD: u32 = 0x00c9_1190;

    const VIEWER_REGISTRATIONS: [u32; 19] = [
        0x00d6_ad40,
        0x00d6_a850,
        0x00d6_a180,
        0x00d6_9a00,
        0x00d6_8e40,
        0x00d6_88d0,
        0x00d6_8800,
        0x00d6_86f0,
        0x00d6_7e10,
        0x00d6_78c0,
        0x00d6_6c90,
        0x00d6_6af0,
        0x00d6_5950,
        0x00d6_51c0,
        0x00d6_4630,
        0x00d6_3da0,
        0x00d6_3400,
        0x00d6_3000,
        0x00d6_2e60,
    ];

    const WITHDRAW_OBJECT: u32 = 0x00cd_10a0;

    const WORLD_LISTENER_TABLES: u32 = 0x00c9_29e0;

    const WORLD_RECORD_CONSTRUCTOR: u32 = 0x00c9_0b80;

    const FREE_SLOT: u32 = 0x0900_0750;

    struct Fx {
        this: u32,
    }

    const LISTENER_ADDED: u32 = 0x0900_0710;

    const LISTENER_REMOVED: u32 = 0x0900_0720;

    const OUTSIDE: [u32; 23] = [
        OPERATOR_DELETE,
        RELEASE,
        REMOVE_ENTITY_LISTENER,
        REMOVE_PHANTOM_LISTENER,
        REMOVE_ACTION_LISTENER,
        REMOVE_CONSTRAINT_LISTENER,
        ADD_ENTITY_LISTENER,
        ADD_PHANTOM_LISTENER,
        ADD_ACTION_LISTENER,
        ADD_CONSTRAINT_LISTENER,
        REMOVE_DELETION_LISTENER,
        ADD_DELETION_LISTENER,
        LOCK_WORLD,
        UNLOCK_WORLD,
        GET_WORLD_RECORD,
        WORLD_RECORD_CONSTRUCTOR,
        ANNOUNCE_OBJECT,
        WITHDRAW_OBJECT,
        LISTENER_ADDED,
        CONTEXT_LISTENER_ADDED,
        CONTEXT_LISTENER_REMOVED,
        RECORD_DESTRUCTOR,
        FREE_SLOT,
    ];

    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        table
    }

    const CONTEXT_LISTENER_ADDED: u32 = 0x0900_0730;

    const CONTEXT_LISTENER_REMOVED: u32 = 0x0900_0731;

    const RECORD_DESTRUCTOR: u32 = 0x0900_0740;

    #[test]
    fn a_listener_is_removed_by_moving_the_last_one_into_its_place() {
        Diff::new(entry!(
            0x00cd_2210,
            hkpphysicscontext_query::a_listener_is_removed_by_moving_the_last_one_into_its_place(
                Ptr, u32
            )
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            for address in OUTSIDE {
                e.register_double(address, |_, _| Ret::default());
            }
            for kind in 1..4 {
                e.register_double(LISTENER_ADDED + kind, |_, _| Ret::default());
            }
            for kind in 0..4 {
                e.register_double(LISTENER_REMOVED + kind, |_, _| Ret::default());
            }
            for address in VIEWER_REGISTRATIONS {
                e.register_double(address, |_, _| Ret::default());
            }
            let free_table = vtable_with(e, &[(0x10, FREE_SLOT)]);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, free_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(RESERVE_MORE, |e, a| {
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(4);
                let fresh = e.mem.alloc(capacity * element_size);
                let old = e.mem.u32(array);
                for word in 0..size * element_size / 4 {
                    let value = e.mem.u32(old + 4 * word);
                    e.mem.set_u32(fresh + 4 * word, value);
                }
                e.mem.set_u32(array, fresh);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let this = e.mem.alloc(0x100);
            let owner = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, owner);
            for (kind, offset) in [(0, 0x5c), (1, 0x60), (2, 0x68), (3, 0x64)] {
                let table = vtable_with(
                    e,
                    &[(4, LISTENER_ADDED + kind), (8, LISTENER_REMOVED + kind)],
                );
                e.mem.set_u32(this + offset, table);
            }
            let tables = e.mem.alloc(0x40);
            e.register_double(WORLD_LISTENER_TABLES, move |_, _| Ret {
                eax: tables,
                ..Ret::default()
            });
            let f = Fx { this };
            let this = f.this;
            let (target, _expected) = [
                (10u32, vec![30, 20]),
                (20, vec![10, 30]),
                (30, vec![10, 20]),
                (99, vec![10, 20, 30]),
            ][case.word(0) as usize]
                .clone();
            let items = [10u32, 20, 30];
            let data = e.mem.alloc(28);
            for (index, item) in items.into_iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, item);
            }
            e.mem.set_u32(this + 0x84, data);
            e.mem.set_u32(this + 0x88, 3);
            e.mem.set_u32(this + 0x8c, 7);
            args![this, target].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphantomdisplayviewer_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphantomdisplayviewer_scene;
    use std::rc::Rc;
    const BUILDER_CONSTRUCT: u32 = 0x00dd_fb80;

    const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_0f90;

    const ENVIRONMENT_CONSTRUCT: u32 = 0x00dd_fb70;

    const ERROR_REPORTER: u32 = 0x0126_8360;

    const ERROR_STREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const HANDLER_WORD_A: u32 = 0x0126_8ff0;

    const HANDLER_WORD_B: u32 = 0x0126_8ff4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SHOWN_TYPES: u32 = 0x0126_8fec;

    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_ADD_GEOMETRIES: u32 = 0x0900_0502;

    const SLOT_FREE: u32 = 0x0900_0504;

    const SLOT_SET_COLOUR: u32 = 0x0900_0503;

    const SLOT_SHOW: u32 = 0x0900_0508;

    const SLOT_UPDATE_ALL: u32 = 0x0900_0509;

    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        listener: u32,
    }

    const WORD_A: u32 = 0x1234;

    const WORD_B: u32 = 0x5678;

    fn builder_doubles(s: &mut Scene, geometries: Vec<u32>) {
        for address in [
            ENVIRONMENT_CONSTRUCT,
            BUILDER_CONSTRUCT,
            ERROR_STREAM_CONSTRUCT,
            STREAM_WRITE_TEXT,
            STREAM_DESTRUCT,
            SLOT_ADD_GEOMETRIES,
            SLOT_SET_COLOUR,
            SLOT_GEOMETRY_DESTRUCT,
            SLOT_REPORT,
        ] {
            record(s.e, &s.log, address, 0);
        }
        let sink = Rc::clone(&s.log);
        s.e.register_double(BUILD_DISPLAY_GEOMETRIES, move |e, a| {
            sink.borrow_mut()
                .push((BUILD_DISPLAY_GEOMETRIES, a.to_vec()));
            let block = e.mem.alloc(0x40);
            for (index, geometry) in geometries.iter().enumerate() {
                e.mem.set_u32(block + 4 * index as u32, *geometry);
            }
            e.mem.set_u32(a[2], block);
            e.mem.set_u32(a[2] + 4, geometries.len() as u32);
            e.mem.set_u32(a[2] + 8, geometries.len() as u32 + 4);
            Ret::default()
        });
        let table = s.e.mem.alloc(0x10);
        s.e.mem.set_u32(table + 0xc, SLOT_REPORT);
        let reporter = s.e.mem.alloc(8);
        s.e.mem.set_u32(reporter, table);
        s.e.set_global(ERROR_REPORTER, reporter);
        let types = s.e.mem.alloc(0x20);
        let data = s.e.mem.alloc(0x10);
        s.e.mem.set_u32(data, 7);
        s.e.mem.set_u32(data + 4, 9);
        s.e.mem.set_u32(types + 8, data);
        s.e.mem.set_u32(types + 0xc, 2);
        s.e.set_global(SHOWN_TYPES, types);
    }

    fn geometry(e: &mut Engine, kind: u32, flag: u32) -> u32 {
        let table = e.mem.alloc(0x10);
        e.mem.set_u32(table, SLOT_GEOMETRY_DESTRUCT);
        let geometry = e.mem.alloc(0x60);
        e.mem.set_u32(geometry, table);
        e.mem.set_u32(geometry + 0x50, kind);
        e.mem.set_u32(geometry + 8, flag);
        geometry
    }

    fn list_with(s: &mut Scene, entries: &[u32], capacity: u32) {
        let data = s.e.mem.alloc(0x40);
        for (index, entry) in entries.iter().enumerate() {
            s.e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        s.e.mem.set_u32(s.listener + 4, data);
        s.e.mem.set_u32(s.listener + 8, entries.len() as u32);
        s.e.mem.set_u32(s.listener + 0xc, capacity);
    }

    fn phantom(e: &mut Engine, log: &Log, kind: u32, shape: u32) -> u32 {
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x14, SLOT_GET_TYPE);
        e.mem.set_u32(table + 0x18, SLOT_GET_AABB);
        let phantom = e.mem.alloc(0x40);
        e.mem.set_u32(phantom, table);
        e.mem.set_u32(phantom + 0x10, shape);
        e.mem.set_u32(phantom + 0x18, 0x4242);
        record(e, log, SLOT_GET_TYPE, kind);
        phantom
    }

    fn record(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    const SLOT_GEOMETRY_DESTRUCT: u32 = 0x0900_0505;

    const SLOT_GET_AABB: u32 = 0x0900_0507;

    const SLOT_GET_TYPE: u32 = 0x0900_0501;

    const SLOT_REPORT: u32 = 0x0900_0506;

    #[test]
    fn hkp_phantom_display_viewer_phantom_added_callback() {
        Diff::new(entry!(
            0x00d6_6530,
            hkpphantomdisplayviewer_scene::hkp_phantom_display_viewer_phantom_added_callback(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00de_0f90, 0x00dd_fb70, 0x00dd_fb80, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            e.set_global(HANDLER_WORD_A, WORD_A);
            e.set_global(HANDLER_WORD_B, WORD_B);
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x10, SLOT_FREE);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, table);
            let router = e.mem.alloc(0x20);
            let stack = e.mem.alloc(0x4000);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let handler_table = e.mem.alloc(0x80);
            e.mem.set_u32(handler_table + 4, SLOT_ADD_GEOMETRIES);
            e.mem.set_u32(handler_table + 0xc, SLOT_SET_COLOUR);
            e.mem.set_u32(handler_table + 0x10, SLOT_SHOW);
            e.mem.set_u32(handler_table + 0x38, SLOT_UPDATE_ALL);
            let handler = e.mem.alloc(8);
            e.mem.set_u32(handler, handler_table);
            let listener = e.mem.alloc(0x40) + 0x20;
            e.mem.set_u32(listener - 0x10, handler);
            e.mem.set_u32(listener - 0x14, handler);
            record(e, &log, SLOT_FREE, 0);
            let mut s = Scene { e, log, listener };
            let first = geometry(s.e, 3, 1);
            let second = geometry(s.e, 6, 5);
            builder_doubles(&mut s, vec![first, second]);
            let shape = s.e.mem.alloc(0x10);
            let p = phantom(s.e, &s.log, case.word(0), shape);
            list_with(&mut s, &[], 4);
            args![s.listener - 4, p].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphysicsdata_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicsdata_scene;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ENTITY_IS_ACTIVE: u32 = 0x00c9_bff0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const SYSTEM_ADD_ACTION: u32 = 0x00d0_6590;

    const SYSTEM_ADD_CONSTRAINT: u32 = 0x00d0_6540;

    const SYSTEM_ADD_PHANTOM: u32 = 0x00d0_64f0;

    const SYSTEM_ADD_RIGID_BODY: u32 = 0x00d0_64a0;

    const SYSTEM_CONSTRUCT: u32 = 0x00d0_65e0;

    const SYSTEM_REMOVE_ACTION: u32 = 0x00d0_61f0;

    const SYSTEM_REMOVE_CONSTRAINT: u32 = 0x00d0_61b0;

    const SYSTEM_REMOVE_RIGID_BODY: u32 = 0x00d0_6130;

    struct Fixture<'a> {
        e: &'a mut Engine,
        log: Log,
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_ALLOCATE: u32 = 0x0900_0101;

    const SLOT_FREE: u32 = 0x0900_0102;

    fn active_entities(f: &mut Fixture, active: Vec<u32>) {
        let sink = Rc::clone(&f.log);
        f.e.register_double(ENTITY_IS_ACTIVE, move |e, a| {
            sink.borrow_mut().push((ENTITY_IS_ACTIVE, vec![a[0]]));
            e.mem.set_u8(a[1], u8::from(active.contains(&a[0])));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }

    fn record(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    fn system_model(f: &mut Fixture) {
        let table = f.e.mem.alloc(0x40);
        f.e.mem.set_u32(table, SYSTEM_DESTRUCT);
        record(f.e, &f.log, SYSTEM_DESTRUCT, 0);
        let sink = Rc::clone(&f.log);
        f.e.register_double(SYSTEM_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((SYSTEM_CONSTRUCT, a.to_vec()));
            e.mem.set_u32(a[0], table);
            e.mem.set_u32(a[0] + 0x3c, 0x5eed);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        for (address, array) in [
            (SYSTEM_ADD_RIGID_BODY, 8),
            (SYSTEM_ADD_ACTION, 0x20),
            (SYSTEM_ADD_CONSTRAINT, 0x14),
            (SYSTEM_ADD_PHANTOM, 0x2c),
        ] {
            let sink = Rc::clone(&f.log);
            f.e.register_double(address, move |e, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                push_word(e, a[0] + array, a[1]);
                Ret::default()
            });
        }
        for (address, array) in [
            (SYSTEM_REMOVE_RIGID_BODY, 8),
            (SYSTEM_REMOVE_ACTION, 0x20),
            (SYSTEM_REMOVE_CONSTRAINT, 0x14),
        ] {
            let sink = Rc::clone(&f.log);
            f.e.register_double(address, move |e, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                remove_word(e, a[0] + array, a[1]);
                Ret::default()
            });
        }
        let sink = Rc::clone(&f.log);
        f.e.register_double(STRING_PTR_ASSIGN, move |e, a| {
            sink.borrow_mut()
                .push((STRING_PTR_ASSIGN, vec![a[0] - 0x38, a[1]]));
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
    }

    fn system_with(e: &mut Engine, bodies: &[u32]) -> u32 {
        let system = e.mem.alloc(0x100);
        for body in bodies {
            push_word(e, system + 8, *body);
        }
        system
    }

    const SYSTEM_DESTRUCT: u32 = 0x0900_0103;

    fn push_word(e: &mut Engine, array: u32, word: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let fresh = e.mem.alloc(4 * (size + 1));
        for index in 0..size {
            let value = e.mem.u32(old + 4 * index);
            e.mem.set_u32(fresh + 4 * index, value);
        }
        e.mem.set_u32(fresh + 4 * size, word);
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 4, size + 1);
    }

    fn remove_word(e: &mut Engine, array: u32, index: u32) {
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        for position in index..size - 1 {
            let next = e.mem.u32(data + 4 * (position + 1));
            e.mem.set_u32(data + 4 * position, next);
        }
        e.mem.set_u32(array + 4, size - 1);
    }

    const STR_CASECMP: u32 = 0x00cb_0fe0;

    fn named_entry(e: &mut Engine, name: &[u8], flag: u32) -> u32 {
        let text = e.mem.alloc(32);
        e.mem.set_cstr(text, name);
        let entry = e.mem.alloc(0x50);
        e.mem.set_u32(entry + 0x38, text | flag);
        entry
    }

    fn unnamed_entry(e: &mut Engine) -> u32 {
        let entry = e.mem.alloc(0x50);
        e.mem.set_u32(entry + 0x38, 1);
        entry
    }

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const MOTION_FIXED: u8 = 5;

    const MOTION_KEYFRAMED: u8 = 4;

    fn action(f: &mut Fixture, entities: &[u32]) -> u32 {
        let block = f.e.mem.alloc(4 * entities.len() as u32 + 4);
        for (index, entity) in entities.iter().enumerate() {
            f.e.mem.set_u32(block + 4 * index as u32, *entity);
        }
        let table = f.e.mem.alloc(0x40);
        f.e.mem.set_u32(table + 0x10, ACTION_ENTITIES);
        let action = f.e.mem.alloc(0x20);
        f.e.mem.set_u32(action, table);
        f.e.mem.set_u32(action + 8, block);
        f.e.mem.set_u32(action + 0xc, entities.len() as u32);
        action
    }

    fn constraint(e: &mut Engine, a: u32, b: u32) -> u32 {
        let constraint = e.mem.alloc(0x20);
        e.mem.set_u32(constraint + 0x14, a);
        e.mem.set_u32(constraint + 0x18, b);
        constraint
    }

    fn entity(e: &mut Engine, motion: u8, island: u32) -> u32 {
        let entity = e.mem.alloc(0x100);
        e.mem.set_u8(entity + 0xe8, motion);
        e.mem.set_u32(entity + 0xcc, island);
        entity
    }

    fn splitting(f: &mut Fixture, active: Vec<u32>) {
        system_model(f);
        active_entities(f, active);
        f.e.register_double(ACTION_ENTITIES, move |e, a| {
            let (data, count) = (e.mem.u32(a[0] + 8), e.mem.u32(a[0] + 0xc));
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, count);
            e.mem.set_u32(a[1] + 8, count);
            Ret::default()
        });
    }

    const ACTION_ENTITIES: u32 = 0x0900_0104;

    #[test]
    fn try_move_entity() {
        Diff::new(entry!(
            0x00d4_bf70,
            hkpphysicsdata_scene::try_move_entity(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_bff0, 0x00d0_64a0, 0x00d0_6130])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 4, SLOT_ALLOCATE);
            e.mem.set_u32(table + 0x10, SLOT_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SLOT_ALLOCATE, move |e, a| {
                sink.borrow_mut().push((SLOT_ALLOCATE, a.to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            record(e, &log, SLOT_FREE, 0);

            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let (old, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
                let room = e.mem.alloc(64);
                for index in 0..size {
                    let value = e.mem.u32(old + 4 * index);
                    e.mem.set_u32(room + 4 * index, value);
                }
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, 16);
                Ret::default()
            });
            let mut f = Fixture { e, log };
            system_model(&mut f);
            active_entities(&mut f, vec![0x22]);
            let source = system_with(f.e, &[0x11, 0x22]);
            let destination = system_with(f.e, &[0x33]);
            let entity = match case.word(0) {
                0 => 0x22u32,
                1 => 0x23,
                2 => 0x33,
                _ => 0x11,
            };
            args![destination, source, entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn find_by_name_ignores_case_and_unnamed_entries() {
        Diff::new(entry!(
            0x00d4_c000,
            hkpphysicsdata_scene::find_by_name_ignores_case_and_unnamed_entries(Ptr, u32) -> u32
        ))
        .goes_by_address(&[0x00cb_0fe0])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 4, SLOT_ALLOCATE);
            e.mem.set_u32(table + 0x10, SLOT_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SLOT_ALLOCATE, move |e, a| {
                sink.borrow_mut().push((SLOT_ALLOCATE, a.to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            record(e, &log, SLOT_FREE, 0);

            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let (old, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
                let room = e.mem.alloc(64);
                for index in 0..size {
                    let value = e.mem.u32(old + 4 * index);
                    e.mem.set_u32(room + 4 * index, value);
                }
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, 16);
                Ret::default()
            });
            let f = Fixture { e, log };
            let casecmp_log = Rc::clone(&f.log);
            f.e.register_double(STR_CASECMP, move |e, a| {
                casecmp_log.borrow_mut().push((STR_CASECMP, a.to_vec()));
                let (left, right) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: u32::from(!left.eq_ignore_ascii_case(&right)),
                    ..Ret::default()
                }
            });
            let unnamed = unnamed_entry(f.e);
            let first = named_entry(e, b"Fixed Rigid Bodies", 1);
            let second = named_entry(e, b"Constrained System", 0);
            let data = e.mem.alloc(16);
            for (index, entry) in [unnamed, first, second].iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, *entry);
            }
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0xc, data);
            e.mem.set_u32(this + 0x10, 3);
            let wanted = e.mem.alloc(32);
            e.mem.set_cstr(
                wanted,
                if case.word(0) == 0 {
                    b"CONSTRAINED system"
                } else {
                    b"absent"
                },
            );
            args![this, wanted].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_physics_data_destruct() {
        Diff::new(entry!(
            0x00d4_c250,
            hkpphysicsdata_scene::hkp_physics_data_destruct(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 4, SLOT_ALLOCATE);
            e.mem.set_u32(table + 0x10, SLOT_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SLOT_ALLOCATE, move |e, a| {
                sink.borrow_mut().push((SLOT_ALLOCATE, a.to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            record(e, &log, SLOT_FREE, 0);

            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let (old, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
                let room = e.mem.alloc(64);
                for index in 0..size {
                    let value = e.mem.u32(old + 4 * index);
                    e.mem.set_u32(room + 4 * index, value);
                }
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, 16);
                Ret::default()
            });
            let f = Fixture { e, log };
            record(f.e, &f.log, REMOVE_REFERENCE, 0);
            let this = f.e.mem.alloc(0x20);
            let data = f.e.mem.alloc(16);
            f.e.mem.set_u32(data, 0xa1);
            f.e.mem.set_u32(data + 4, 0xa2);
            f.e.mem.set_u32(this + 8, 0xc1);
            f.e.mem.set_u32(this + 0xc, data);
            f.e.mem.set_u32(this + 0x10, 1 + case.word(0));
            f.e.mem.set_u32(this + 0x14, 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_physics_data_split_physics_systems() {
        Diff::new(entry!(
            0x00d4_c3b0,
            hkpphysicsdata_scene::hkp_physics_data_split_physics_systems(Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00cb_0c10,
            0x00c8_5750,
            0x00d0_65e0,
            0x00c9_bff0,
            0x00d0_64a0,
            0x00d0_6130,
            0x00d0_6540,
            0x00d4_bf70,
            0x00d0_61b0,
            0x00d0_6590,
            0x00d0_61f0,
            0x00c9_0940,
            0x00d0_64f0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 4, SLOT_ALLOCATE);
            e.mem.set_u32(table + 0x10, SLOT_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SLOT_ALLOCATE, move |e, a| {
                sink.borrow_mut().push((SLOT_ALLOCATE, a.to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            record(e, &log, SLOT_FREE, 0);

            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let (old, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
                let room = e.mem.alloc(64);
                for index in 0..size {
                    let value = e.mem.u32(old + 4 * index);
                    e.mem.set_u32(room + 4 * index, value);
                }
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, 16);
                Ret::default()
            });
            let mut f = Fixture { e, log };
            splitting(&mut f, vec![]);
            let b1 = entity(f.e, 1, 1);
            let b2 = entity(f.e, 1, 1);
            let b3 = entity(f.e, 1, 1);
            let b4 = entity(f.e, 1, 1);
            let b5 = entity(f.e, 1, 0);
            let b6 = entity(f.e, MOTION_FIXED, 1);
            let b7 = entity(f.e, MOTION_KEYFRAMED, 1);
            active_entities(&mut f, vec![b1]);
            let c1 = constraint(f.e, b1, b2);
            let c2 = constraint(f.e, b3, b2);
            let a1 = action(&mut f, &[b3, b4]);
            let phantom = 0x9999u32;
            let source = system_with(f.e, &[b1, b2, b3, b4, b5, b6, b7]);
            push_word(f.e, source + 0x14, c1);
            push_word(f.e, source + 0x14, c2);
            push_word(f.e, source + 0x20, a1);
            if case.word(0) != 0 {
                push_word(f.e, source + 0x2c, phantom);
            }
            let output = f.e.mem.alloc(0x40);
            args![source, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphantom_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphantom_sdk;
    use engine_typed::havok::HAVOK;
    fn make_list(e: &mut Engine, phantom: u32, offset: u32, entries: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * entries.len().max(1) as u32 + 8);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 + 4 * index as u32, *entry);
        }

        e.mem.set_u32(phantom + offset, data + 4);
        e.mem.set_i32(phantom + offset + 4, entries.len() as i32);
        e.mem.set_u32(phantom + offset + 8, entries.len() as u32);
        data
    }

    #[test]
    fn remove_listener_shifts_the_rest_down() {
        Diff::new(entry!(
            0x00d0_7c10,
            hkpphantom_sdk::remove_listener_shifts_the_rest_down(Ptr, u32)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x98, &[7, 8, 9]);
            args![phantom, 8u32 + 2 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_remove_phantom_overlap_listener() {
        Diff::new(entry!(
            0x00d0_7c80,
            hkpphantom_sdk::hkp_phantom_remove_phantom_overlap_listener(Ptr, u32)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x8c, &[7, 8, 9]);
            args![phantom, 8u32 + 2 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphysicssystem_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicssystem_sdk;
    const ACTIONS: u32 = 0x20;

    const BODIES: u32 = 0x08;

    const CONSTRAINTS: u32 = 0x14;

    const DONT_DEALLOCATE: u32 = 0x8000_0000;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PHANTOMS: u32 = 0x2c;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;

    const ALLOCATE: u32 = 0x0900_0104;

    const ALLOCATE_GRANT: u32 = 0x0900_010c;

    const FREE: u32 = 0x0900_0110;

    fn fill_array(e: &mut Engine, array: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(4 * (items.len() as u32 + 4));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn assignment_copies_the_arrays_the_name_and_the_trailing_fields() {
        Diff::new(entry!(
            0x00d0_6290,
            hkpphysicssystem_sdk::assignment_copies_the_arrays_the_name_and_the_trailing_fields(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00cb_0c30, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            let other = e.mem.alloc(0x44);

            fill_array(e, system + BODIES, &[], 8);
            let _kept = e.mem.u32(system + BODIES);
            fill_array(e, other + BODIES, &[1, 2], 2);
            fill_array(e, other + PHANTOMS, &[3, 4, 5], 3);
            fill_array(e, other + CONSTRAINTS, &[6], 1);
            fill_array(e, other + ACTIONS, &[7, 8], 2);
            e.mem.set_u32(system + PHANTOMS + 8, DONT_DEALLOCATE);
            e.mem.set_u32(system + CONSTRAINTS + 8, DONT_DEALLOCATE);
            fill_array(e, system + ACTIONS, &[9], 1);
            let _old_actions = e.mem.u32(system + ACTIONS);
            e.mem.set_u32(other + 0x3c, 0x1234_5678);
            e.mem.set_u8(other + 0x40, 7 + case.word(0) as u8);
            e.register(STRING_PTR_ASSIGN, |_, _| Ret::default());
            args![system, other].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphantom_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphantom_service;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LISTENER_SLOT: u32 = 0x0900_0010;

    fn listener_object(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, LISTENER_SLOT);
        e.mem.set_u32(vtable + 8, LISTENER_SLOT + 0x100);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, vtable);
        listener
    }

    fn make_list(e: &mut Engine, phantom: u32, offset: u32, entries: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * entries.len().max(1) as u32 + 8);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 + 4 * index as u32, *entry);
        }

        e.mem.set_u32(phantom + offset, data + 4);
        e.mem.set_i32(phantom + offset + 4, entries.len() as i32);
        e.mem.set_u32(phantom + offset + 8, entries.len() as u32);
        data
    }

    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn listener_with_slot(e: &mut Engine, offset: u32, handler: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + offset, handler);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, vtable);
        listener
    }

    #[test]
    fn hkp_phantom_fire_phantom_removed() {
        Diff::new(entry!(
            0x00d0_7b50,
            hkpphantom_service::hkp_phantom_fire_phantom_removed(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            record(e, &log, LISTENER_SLOT, 0);
            record(e, &log, LISTENER_SLOT + 0x100, 0);
            let first = listener_object(e);
            let second = listener_object(e);
            let phantom = e.mem.alloc(0xa4);
            make_list(
                e,
                phantom,
                0x98,
                &[first, 0, second][..1 + 2 * case.word(0) as usize],
            );
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_fire_phantom_added() {
        Diff::new(entry!(
            0x00d0_7b90,
            hkpphantom_service::hkp_phantom_fire_phantom_added(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            record(e, &log, LISTENER_SLOT, 0);
            record(e, &log, LISTENER_SLOT + 0x100, 0);
            let first = listener_object(e);
            let second = listener_object(e);
            let phantom = e.mem.alloc(0xa4);
            make_list(
                e,
                phantom,
                0x98,
                &[first, 0, second][..1 + 2 * case.word(0) as usize],
            );
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_fire_phantom_shape_set() {
        Diff::new(entry!(
            0x00d0_7bd0,
            hkpphantom_service::hkp_phantom_fire_phantom_shape_set(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let listener = listener_with_slot(e, 0xc, LISTENER_SLOT + 0x200);
            record(e, &log, LISTENER_SLOT + 0x200, 0);
            let phantom = e.mem.alloc(0xa4);
            make_list(
                e,
                phantom,
                0x98,
                &[0, listener, 0][..2 + case.word(0) as usize],
            );
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_update_broad_phase() {
        Diff::new(entry!(
            0x00d0_7ec0,
            hkpphantom_service::hkp_phantom_update_broad_phase(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let phantom = e.mem.alloc(0xa4);
            let aabb = e.mem.alloc(0x20);
            e.mem.set_f32(aabb + 0x10, case.word(0) as f32);
            if case.word(0) != 0 {
                let world = e.mem.alloc(0x400);
                let queue = e.mem.alloc(0x40);
                e.mem.set_u32(phantom + 8, world);
                e.mem.set_u32(world + 0x88, queue);
                let records = e.mem.alloc(0x14);
                e.mem.set_u32(queue, records);
                e.mem.set_u32(queue + 8, 1);
                e.mem.set_u32(queue + 0xc, world);
                let router = e.mem.alloc(0x20);
                let allocator = e.mem.alloc(8);
                let vtable = e.mem.alloc(8);
                e.mem.set_u32(router + 0x10, allocator);
                e.mem.set_u32(allocator, vtable);
                e.mem.set_u32(vtable + 4, 0x0900_7610);
                e.register_double(0x0900_7610, |e, a| e.mem.alloc(a[1]).into_ret());
                let lock_record = e.mem.alloc(0x30);
                e.mem.set_u32(lock_record + 0xc, 1);
                e.mem.set_u32(0x0126_81d4, lock_record);
                e.mem.set_u32(0x0126_81d8, 2);
                e.mem.set_u32(0x0126_8108, 1);
                e.register_double(0x00fd_f044, move |_, a| {
                    if a[0] == 2 { 0x23df_4554u32 } else { router }.into_ret()
                });
                // Either the world lock or the phantom lock defers the update.
                let lock = if case.word(0) == 1 { 0x94 } else { 0x98 };
                e.mem.set_u32(world + lock, 1);
            }
            args![phantom, aabb].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpphysicssystem_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpphysicssystem_service;
    const BODIES: u32 = 0x08;

    const CONSTRAINTS: u32 = 0x14;

    const CONSTRAINT_TRANSFORM: u32 = 0x00cf_30f0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PHANTOMS: u32 = 0x2c;

    const RIGID_BODY_SET_TRANSFORM: u32 = 0x00ca_8890;

    const TRANSFORM_MUL_EQ: u32 = 0x00cb_23e0;

    const ALLOCATE: u32 = 0x0900_0104;

    const ALLOCATE_GRANT: u32 = 0x0900_010c;

    const FREE: u32 = 0x0900_0110;

    fn fill_array(e: &mut Engine, array: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(4 * (items.len() as u32 + 4));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
    }

    fn phantom(e: &mut Engine, kind: u32, base: f32) -> u32 {
        let object = object_with(e, &[(0x14, 0x0900_0200)]);
        e.register_double(0x0900_0200, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        for word in 0..16 {
            e.mem.set_f32(object + 0xb0 + 4 * word, base + word as f32);
        }
        object
    }

    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, function) in slots {
            e.mem.set_u32(vtable + slot, *function);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn physics_system_transform() {
        Diff::new(entry!(
            0x00d0_5f60,
            hkpphysicssystem_service::physics_system_transform(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00ca_8890, 0x00cf_30f0, 0x00cb_23e0, 0x00d0_5df0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            let bodies = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
            fill_array(e, system + BODIES, &bodies, 2);
            let constraint = e.mem.alloc(0x20);
            fill_array(e, system + CONSTRAINTS, &[constraint], 1);
            let object = phantom(e, 5, case.word(0) as f32);
            fill_array(e, system + PHANTOMS, &[object], 1);
            let transform = e.mem.alloc(0x40);
            e.register(TRANSFORM_MUL_EQ, |_, _| Ret::default());
            e.register(RIGID_BODY_SET_TRANSFORM, |_, _| Ret::default());
            e.register(CONSTRAINT_TRANSFORM, |_, _| Ret::default());
            args![system, transform].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpplaneshape_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::physics_context::hkpplaneshape_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const ABSOLUTE_MASK: u32 = 0x0101_7d10;

    const CENTRE: u32 = 0x20;

    const HALF_EXTENTS: u32 = 0x30;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const ONES: u32 = 0x010e_c7f0;

    const PLANE: u32 = 0x10;

    fn plane_shape(e: &mut Engine) -> u32 {
        let shape = e.mem.alloc(0x40);
        set_vec(e, shape + PLANE, [0.0, 1.0, 0.0, 0.0]);
        set_vec(e, shape + CENTRE, [0.0; 4]);
        set_vec(e, shape + HALF_EXTENTS, [10.0, 10.0, 10.0, 0.0]);
        shape
    }

    fn set_vec(e: &mut Engine, address: u32, v: Vec4) {
        store_vec(e, address, v);
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn plane_shape_collide_spheres() {
        Diff::new(entry!(
            0x00d5_5160,
            hkpplaneshape_vector::plane_shape_collide_spheres(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            let shape = plane_shape(e);
            e.mem.set_f32(shape + 0x1c, 1.0);
            let data = e.mem.alloc(0x20);
            set_vec(e, data, [3.0, 5.0, 7.0, 0.5]);
            set_vec(e, data + 0x10, [0.0, -2.0, 0.0, 1.0]);
            let spheres = e.mem.alloc(8);
            e.mem.set_u32(spheres, data);
            e.mem.set_u32(spheres + 4, 1 + case.word(0));
            let output = e.mem.alloc(0x20);
            args![shape, spheres, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
