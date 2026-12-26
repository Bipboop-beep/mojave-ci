//! Differential fixtures for Havok solver and sphere contacts.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpsimulationisland_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsimulationisland_dispatch;
    use engine_typed::havok::island_solver::HkpSimulationIsland;
    use engine_typed::havok::HAVOK;
    fn island(e: &mut Engine) -> Ptr<HkpSimulationIsland> {
        e.new_object::<HkpSimulationIsland>()
    }

    const TIME_OF_DEACTIVATION_INITIAL: u32 = 0x0104_eb20;

    #[test]
    fn hkp_simulation_island_hkp_simulation_island() {
        Diff::new(entry!(
            0x00d0_7830,
            hkpsimulationisland_dispatch::hkp_simulation_island_hkp_simulation_island(
                Ptr<HkpSimulationIsland>,
                Ptr,
            )
                -> Ptr<
                HkpSimulationIsland,
            >
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.set_global(TIME_OF_DEACTIVATION_INITIAL, -10.0f32 + case.word(0) as f32);
            let this = island(e);

            for offset in (0..0x6c).step_by(4) {
                e.mem.set_u32(this.addr() + offset, 0xcdcd_cdcd);
            }
            let world = e.mem.alloc(0x10);
            args![this, world].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulationislandviewer_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsimulationislandviewer_dispatch;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const VIEWER_BASE_DESTRUCT: u32 = 0x00dd_cc60;

    const WORLD_LISTENER_DETACH: u32 = 0x00c9_18e0;

    const ELEMENT_DESTRUCTOR_DOUBLE: u32 = 0x0900_4000;

    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }

    fn router(e: &mut Engine) -> (u32, u32) {
        let table = 0x0900_4100;
        e.put_vtable(table, &[0, 0, 0, 0, FREE_DOUBLE]);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first, table);
        e.mem.set_u32(second, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, first);
        e.mem.set_u32(router + 0x10, second);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        noop(e, FREE_DOUBLE);
        (first, second)
    }

    const FREE_DOUBLE: u32 = 0x0900_4010;

    #[test]
    fn destructor_detaches_listeners_and_frees_the_box_arrays() {
        Diff::new(entry!(0x00d6_4ae0, hkpsimulationislandviewer_dispatch::destructor_detaches_listeners_and_frees_the_box_arrays(Ptr))).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (_, _allocator) = router(e);
                e.put_vtable(0x0900_4200, &[ELEMENT_DESTRUCTOR_DOUBLE]);
                noop(e, ELEMENT_DESTRUCTOR_DOUBLE);
                noop(e, WORLD_LISTENER_DETACH);
                noop(e, VIEWER_BASE_DESTRUCT);
                let world = e.mem.alloc(0x80);
                let listeners = e.mem.alloc(0x10);
                e.mem.set_u32(listeners, 0xa1);
                e.mem.set_u32(listeners + 4, 0xa2);
                e.mem.set_u32(world + 0x6c, listeners);
                e.mem.set_u32(world + 0x70, 2);
                let this = e.mem.alloc(0x50);
                e.mem.set_u32(this + 0x24, world);

                let boxes = e.mem.alloc(0x180);
                for index in 0..2 {
                    e.mem.set_u32(boxes + 0x80 * index, 0x0900_4200);
                }
                e.mem.set_u32(this + 0x3c, boxes);
                e.mem.set_u32(this + 0x40, 2);
                e.mem.set_u32(this + 0x44, 3-case.word(0));
                e.mem.set_u32(this + 0x38, 0x8000_0000);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpsolver_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsolver_dispatch;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    fn put(e: &mut Engine, at: u32, v: Vec4) {
        store_vec(e, at, v);
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn hk_solver_solve_stiff_spring_chain() {
        Diff::new(entry!(
            0x00d8_93a0,
            hkpsolver_dispatch::hk_solver_solve_stiff_spring_chain(u32, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let chain = e.mem.alloc(0x100);
            e.mem.set_u16(chain + 2, 1);
            e.mem.set_f32(chain + 8, 2.0);
            e.mem.set_f32(chain + 0xc, 3.0);
            put(e, chain + 0x10, [1.0, 0.0, 0.0, 0.5]);
            put(e, chain + 0x20, [0.0, 1.0, 0.0, 0.0]);
            put(e, chain + 0x30, [0.0, 0.0, 1.0, 0.0]);

            e.mem.set_f32(chain + 0x44, 4.0);
            e.mem.set_f32(chain + 0x48, 0.25);
            let _solutions = chain + 0x14 + 0x3c;
            let pairs = chain + 0x14 + 0x40;
            let bodies = e.mem.alloc(0x200);
            e.mem.set_u32(pairs, 0);
            e.mem.set_u32(pairs + 4, 0x100);
            let (body0, body1) = (bodies, bodies + 0x100);
            for (body, base) in [(body0, 1.0f32), (body1, 2.0)] {
                put(e, body + 0x10, [base, 0.0, 0.0, 0.0]);
                put(e, body + 0x20, [0.0, base, 0.0, 0.0]);
                put(e, body + 0x30, [1.0, 1.0, 1.0, 2.0]);
                put(e, body + 0x40, [0.0; 4]);
                put(e, body + 0x50, [0.0; 4]);
            }
            let info = e.mem.alloc(0x80);
            e.mem.set_f32(info + 0x40, 0.5);
            let impulses = e.mem.alloc(0x10);
            e.mem.set_f32(impulses, 1.0 + case.word(0) as f32);
            args![info, 0u32, bodies, chain, impulses].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsolvercheck_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsolvercheck_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLOCK_VALUE: u32 = 0x00e2_9910;

    const KEY_TEXT: u32 = 0x010c_3a50;

    const REPORT_ERROR: u32 = 0x00cb_1750;

    #[test]
    fn hkp_process_flying_colors() {
        Diff::new(
            entry!(0x00df_22f0, hkpsolvercheck_dispatch::hkp_process_flying_colors(Ptr) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let text: &str = "0x00000001-0x72e6eabf:2011-10-29.Physics.AB";
            let clock: u32 = case.word(0);

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            e.mem.write(KEY_TEXT, &bytes);
            let reports = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&reports);
            e.register_double(REPORT_ERROR, move |_, a| {
                sink.borrow_mut().push(a[0]);
                Ret::default()
            });
            e.register_double(CLOCK_VALUE, move |_, _| Ret {
                eax: clock,
                ..Ret::default()
            });
            let out = e.mem.alloc(4);
            e.mem.set_u8(out, 0x55);

            args![out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsphereboxagent_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsphereboxagent_dispatch;
    type Vec4 = [f32; 4];

    const ABS_MASK: u32 = 0x0101_7d10;

    const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const AGENT_VTABLE: u32 = 0x0900_6100;

    const COLLECTOR_DOUBLE: u32 = 0x0900_6004;

    const COLLECTOR_VTABLE: u32 = 0x0900_6300;

    const CREATE_DOUBLE: u32 = 0x0900_600c;

    const DESTRUCTOR_DOUBLE: u32 = 0x0900_6000;

    const OWNER_VTABLE: u32 = 0x0900_6200;

    const REMOVE_DOUBLE: u32 = 0x0900_6014;

    fn collector_object(e: &mut Engine) -> u32 {
        let block = e.mem.alloc(0xc);
        e.mem.set_u32(block, COLLECTOR_VTABLE);
        block
    }

    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }

    fn profile(e: &mut Engine) -> u32 {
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

    fn scene(e: &mut Engine, centre: [f32; 3]) -> (u32, u32) {
        inverse_position_double(e);
        let sphere_shape = e.mem.alloc(0x30);
        e.mem.set_f32(sphere_shape + 0x10, 0.5);
        let box_shape = e.mem.alloc(0x30);
        e.mem.set_f32(box_shape + 0x10, 0.25);
        store_vec(e, box_shape + 0x20, [1.0, 1.0, 1.0, 0.0]);
        let sphere_transform = transform(e, centre);
        let box_transform = transform(e, [0.0; 3]);
        let sphere = collidable(e, sphere_shape, sphere_transform);
        let cuboid = collidable(e, box_shape, box_transform);
        (sphere, cuboid)
    }

    fn collidable(e: &mut Engine, shape: u32, transform: u32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block, shape);
        e.mem.set_u32(block + 8, transform);
        block
    }

    fn inverse_position_double(e: &mut Engine) {
        e.register_double(SET_TRANSFORMED_INVERSE_POS, |e, a| {
            let origin = load_vec(e, a[1] + 0x30);
            let point = load_vec(e, a[2]);
            let offset: [f32; 3] = std::array::from_fn(|lane| point[lane] - origin[lane]);
            let local: [f32; 3] = std::array::from_fn(|axis| {
                let direction = load_vec(e, a[1] + 0x10 * axis as u32);
                direction[0] * offset[0] + direction[1] * offset[1] + direction[2] * offset[2]
            });
            store_vec(e, a[0], [local[0], local[1], local[2], 0.0]);
            Ret::default()
        });
    }

    fn transform(e: &mut Engine, translation: [f32; 3]) -> u32 {
        let block = e.mem.alloc(0x40);
        store_vec(e, block, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, block + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, block + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(
            e,
            block + 0x30,
            [translation[0], translation[1], translation[2], 0.0],
        );
        block
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn agent(e: &mut Engine, id: u16) -> (u32, u32) {
        let owner = e.mem.alloc(8);
        e.mem.set_u32(owner, OWNER_VTABLE);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, AGENT_VTABLE);
        e.mem.set_u32(this + 8, owner);
        e.mem.set_u16(this + 0xc, id);
        (this, owner)
    }

    fn input(e: &mut Engine, max_distance: f32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_f32(block + 8, max_distance);
        block
    }

    fn output(e: &mut Engine) -> (u32, u32) {
        let out = e.mem.alloc(0x3100);
        let buffer = e.mem.alloc(0x60);
        e.mem.set_u32(out, buffer);
        e.mem.set_u32(out + 4, 0xabcd);
        (out, buffer)
    }

    fn closest_args(e: &mut Engine, method: bool, distance: f32) -> Vec<u32> {
        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(NEGATE_XYZ_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATE_XYZ_MASK + 12, 0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.put_vtable(AGENT_VTABLE, &[DESTRUCTOR_DOUBLE]);
        e.put_vtable(OWNER_VTABLE, &[0, 0, 0, CREATE_DOUBLE, 0, REMOVE_DOUBLE]);
        e.put_vtable(COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);

        noop(e, COLLECTOR_DOUBLE);
        let _stream = profile(e);
        let collector = collector_object(e);

        let (sphere, cuboid) = scene(e, [distance, 0.0, 0.0]);
        let close = input(e, 2.0);
        let mut words = vec![sphere, cuboid, close, collector];
        if method {
            words.insert(0, 0x7777_0000);
        }
        words
    }

    #[test]
    fn sphere_box_closest() {
        Diff::new(entry!(
            0x00d3_c910,
            hkpsphereboxagent_dispatch::sphere_box_closest(u32, u32, u32, u32, u32)
        ))
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| closest_args(e, true, 3.0 + case.word(0) as f32))
        .run()
        .assert_same();
    }

    #[test]
    fn static_sphere_box_closest() {
        Diff::new(entry!(
            0x00d3_cc00,
            hkpsphereboxagent_dispatch::static_sphere_box_closest(u32, u32, u32, u32)
        ))
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| closest_args(e, false, 3.0 + case.word(0) as f32))
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_box_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_c440,
            hkpsphereboxagent_dispatch::hkp_sphere_box_agent_static_get_penetrations(
                u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(NEGATE_XYZ_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_u32(NEGATE_XYZ_MASK + 12, 0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.put_vtable(AGENT_VTABLE, &[DESTRUCTOR_DOUBLE]);
            e.put_vtable(OWNER_VTABLE, &[0, 0, 0, CREATE_DOUBLE, 0, REMOVE_DOUBLE]);
            e.put_vtable(COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);

            noop(e, COLLECTOR_DOUBLE);
            let _stream = profile(e);
            let collector = collector_object(e);

            let (sphere, cuboid) = scene(e, [1.5 + case.word(0) as f32, 0.0, 0.0]);
            args![sphere, cuboid, 0xdeadu32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_box_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_c5b0,
            hkpsphereboxagent_dispatch::hkp_sphere_box_agent_process_collision(
                u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(NEGATE_XYZ_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_u32(NEGATE_XYZ_MASK + 12, 0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.put_vtable(AGENT_VTABLE, &[DESTRUCTOR_DOUBLE]);
            e.put_vtable(OWNER_VTABLE, &[0, 0, 0, CREATE_DOUBLE, 0, REMOVE_DOUBLE]);
            e.put_vtable(COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);

            let _stream = profile(e);

            e.register_double(CREATE_DOUBLE, |_, _| Ret {
                eax: 0x1_0005,
                ..Ret::default()
            });
            noop(e, REMOVE_DOUBLE);
            let (sphere, cuboid) = scene(e, [3.0, 0.0, 0.0]);
            let (this, _owner) = agent(e, 0xffff);
            let (out, _buffer) = output(e);
            let close = input(e, 2.0 - case.word(0) as f32);
            args![this, sphere, cuboid, close, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpspheresphereagent_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpspheresphereagent_dispatch;
    use engine_typed::havok::HAVOK;
    fn body(e: &mut Engine, radius: f32, z: f32) -> u32 {
        let object = e.mem.alloc(16);
        let shape = e.mem.alloc(24);
        let motion = e.mem.alloc(64);
        e.mem.set_u32(object, shape);
        e.mem.set_u32(object + 8, motion);
        e.mem.set_f32(shape + 16, radius);
        for (i, v) in [0.0, 0.0, z, 1.0].into_iter().enumerate() {
            e.mem.set_f32(motion + 48 + 4 * i as u32, v);
        }
        object
    }

    fn sphere_args(e: &mut Engine, z: f32, method: bool, process: bool) -> Vec<u32> {
        e.map(0x0126_8000, 0x1000);
        let stream = e.mem.alloc(16);
        e.mem.set_u32(stream + 4, stream);
        e.mem.set_u32(stream + 12, stream);
        e.set_global(0x0126_835c, 3u32);
        e.register_double(0x00fd_f044, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        e.register(0x00ec_6040, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
            ..Ret::default()
        });
        for (i, v) in [0.25f32, 0.5, 0.75, 7.0].into_iter().enumerate() {
            e.set_global(0x0126_8370 + 4 * i as u32, v);
        }
        let (ra, rb) = if z == 1.02 { (0.5, 0.52) } else { (1., 2.) };
        let a = body(e, ra, z);
        let b = body(e, rb, 0.0);
        let input = e.mem.alloc(32);
        e.mem.set_f32(input + 8, 0.0);
        let collector = e.mem.alloc(4);
        let table = e.mem.alloc(24);
        e.mem.set_u32(collector, table);
        for off in [4, 12, 20] {
            e.mem.set_u32(table + off, 0x7100_1110 + off);
            e.register(0x7100_1110 + off, |_, _| Ret {
                eax: 11,
                ..Ret::default()
            });
        }
        let mut args = Vec::new();
        if method {
            let agent = e.mem.alloc(16);
            e.mem.set_u32(agent + 8, collector);
            e.mem.set_u16(agent + 12, if z > 3.0 { 5 } else { 0xffff });
            args.push(agent);
        }
        let target = if process {
            let out = e.mem.alloc(0x3040);
            let records = e.mem.alloc(0x100);
            e.mem.set_u32(out, records);
            e.mem.set_u32(out + 4, 0);
            out
        } else {
            collector
        };
        args.extend([a, b, input, target]);
        args
    }

    #[test]
    fn squared_reach_ties_only_at_single_precision() {
        use hkpspheresphereagent_dispatch as sphere;
        for (word, expected) in [(0x007f, 0), (0x027f, 1)] {
            for kind in 0..4 {
                let mut e = Engine::new();
                let args = sphere_args(&mut e, 1.02, true, kind == 1);
                let [agent, a, b, input, out] = std::array::from_fn(|i| Ptr::new(args[i]));
                let hits = e.mem.alloc(4);
                let slot = if kind == 1 { 12 } else { 4 };
                e.register_double(0x7100_1110 + slot, move |e, _| {
                    e.mem.set_u32(hits, e.mem.u32(hits) + 1);
                    11u32.into_ret()
                });
                let saved = engine_core::x87::control_word();
                engine_core::x87::set_control_word(word);
                match kind {
                    0 => sphere::static_penetration(&mut e, a, b, 0, out),
                    1 => sphere::process_contact_pair(&mut e, agent, a, b, input, out),
                    2 => sphere::closest_pair(&mut e, agent, a, b, input, out),
                    _ => sphere::static_closest_pair(&mut e, a, b, input, out),
                }
                engine_core::x87::set_control_word(saved);
                assert_eq!(e.mem.u32(hits), expected, "query {kind}, word {word:x}");
            }
        }
    }

    #[test]
    fn static_penetration() {
        for z in [0.0f32, 1.02, 2.0, 4.0] {
            Diff::new(entry!(
                0x00d3_f6a0,
                hkpspheresphereagent_dispatch::static_penetration(Ptr, Ptr, u32, Ptr)
            ))
            .control_words(&[0x007f, 0x027f])
            .family(&HAVOK)
            .setup(move |e, _| sphere_args(e, z, false, false))
            .run()
            .assert_same();
        }
    }

    #[test]
    fn process_contact_pair() {
        for z in [0.0f32, 1.02, 2.0, 4.0] {
            Diff::new(entry!(
                0x00d3_f780,
                hkpspheresphereagent_dispatch::process_contact_pair(Ptr, Ptr, Ptr, Ptr, Ptr)
            ))
            .control_words(&[0x007f, 0x027f])
            .family(&HAVOK)
            .setup(move |e, _| sphere_args(e, z, true, true))
            .run()
            .assert_same();
        }
    }

    #[test]
    fn closest_pair() {
        for z in [0.0f32, 1.02, 2.0, 4.0] {
            Diff::new(entry!(
                0x00d3_f980,
                hkpspheresphereagent_dispatch::closest_pair(Ptr, Ptr, Ptr, Ptr, Ptr)
            ))
            .control_words(&[0x007f, 0x027f])
            .family(&HAVOK)
            .setup(move |e, _| sphere_args(e, z, true, false))
            .run()
            .assert_same();
        }
    }

    #[test]
    fn static_closest_pair() {
        for z in [0.0f32, 1.02, 2.0, 4.0] {
            Diff::new(entry!(
                0x00d3_fb20,
                hkpspheresphereagent_dispatch::static_closest_pair(Ptr, Ptr, Ptr, Ptr)
            ))
            .control_words(&[0x007f, 0x027f])
            .family(&HAVOK)
            .setup(move |e, _| sphere_args(e, z, false, false))
            .run()
            .assert_same();
        }
    }
}
mod hkpsphereshape_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsphereshape_geometry;
    use engine_typed::havok::HAVOK;
    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x0101_6410;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const HUNDRED: u32 = 0x0101_7a40;

    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    pub(crate) const ONES: u32 = 0x010c_7170;

    const ONES_RAY_UTIL: u32 = 0x010e_c7f0;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    const THREE_VECTOR: u32 = 0x010c_71c0;

    const X87_SQRT: u32 = 0x00ec_6040;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn hkp_sphere_util_cast_ray_util() {
        Diff::new(entry!(
            0x00cd_85c0,
            hkpsphereshape_geometry::hkp_sphere_util_cast_ray_util(Ptr, f32, Ptr, Ptr) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let (radius, from, to, hit_fraction) = (
                1.0f32 + case.word(0) as f32,
                [0.0, 0.0, 5.0, 0.0],
                [0.0, 0.0, -5.0, 0.0],
                1.0,
            );

            let rays = e.mem.alloc(0x20);
            store_vec(e, rays, from);
            store_vec(e, rays + 0x10, to);
            let output = e.mem.alloc(0x50);
            e.mem.set_f32(output + 0x10, hit_fraction);
            e.mem.set_u32(output + 0x40, 2);
            let result = e.mem.alloc(8);
            args![result, radius, rays, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulationisland_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsimulationisland_group;
    use engine_typed::havok::island_solver::HkpSimulationIsland;
    use engine_typed::havok::HAVOK;
    fn island(e: &mut Engine) -> Ptr<HkpSimulationIsland> {
        e.new_object::<HkpSimulationIsland>()
    }

    fn make_array(e: &mut Engine, array: u32, capacity: u32, items: &[u32]) -> u32 {
        let words = (capacity & 0x3fff_ffff).max(items.len() as u32);
        let block = e.mem.alloc(4 * words + 4) + 4;
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, *item);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        block
    }

    #[test]
    fn remove_action_nulls_its_slot_and_flags_the_island() {
        Diff::new(entry!(
            0x00d0_7130,
            hkpsimulationisland_group::remove_action_nulls_its_slot_and_flags_the_island(
                Ptr<HkpSimulationIsland>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = island(e);
            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(second + 0xc, this.addr());
            let _block = make_array(e, this.addr() + 0x38, 4, &[first, second]);
            e.mem.set_u8(this.addr() + 0x25, 0xee);
            args![this, if case.word(0) == 0 { second } else { first }].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsolver_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsolver_group;
    use engine_typed::havok::HAVOK;
    fn body(e: &mut Engine) -> u32 {
        let body = e.mem.alloc(0x80);
        e.mem.set_f32(body + 8, 0.5);
        put(e, body + 0x10, [1.0, 2.0, 3.0, 4.0]);
        put(e, body + 0x20, [5.0, 6.0, 7.0, 8.0]);
        put(e, body + 0x40, [0.5, 0.5, 0.5, 0.5]);
        put(e, body + 0x50, [1.0, 1.0, 1.0, 1.0]);
        body
    }

    fn put(e: &mut Engine, at: u32, v: Vec4) {
        store_vec(e, at, v);
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn body_integration_follows_the_damping_byte() {
        Diff::new(entry!(
            0x00d8_92f0,
            hkpsolver_group::body_integration_follows_the_damping_byte(Ptr, Ptr, Ptr, Ptr, u8)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let gravity = e.mem.alloc(0x10);
            put(e, gravity, [0.0, -10.0, 0.0, 0.0]);
            let damping = e.mem.alloc(0x10);
            put(e, damping, [0.5, 0.25, 2.0, 1.0]);
            let input = e.mem.alloc(0x40);
            e.mem.set_f32(input + 0x30, 0.5 + case.word(0) as f32);

            let first = body(e);
            args![first, damping, gravity, input, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsolver_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsolver_link;
    use std::{cell::RefCell, rc::Rc};

    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    type Wide = [f64; 4];

    #[derive(Clone, Copy)]
    struct WideBody {
        linear: Wide,
        angular: Wide,
        moment: Wide,
        position: Wide,
        rotation: Wide,
    }

    fn put_pattern(e: &mut Engine, at: u32, seed: u32) {
        put(
            e,
            at,
            [
                pattern(seed, 0),
                pattern(seed, 1),
                pattern(seed, 2),
                pattern(seed, 3),
            ],
        );
    }

    fn wide(e: &Engine, at: u32) -> Wide {
        load_vec(e, at).map(f64::from)
    }

    fn wide_add(a: Wide, b: Wide) -> Wide {
        std::array::from_fn(|lane| a[lane] + b[lane])
    }

    fn wide_body(e: &Engine, at: u32) -> WideBody {
        WideBody {
            linear: wide(e, at + 0x10),
            angular: wide(e, at + 0x20),
            moment: wide(e, at + 0x30),
            position: wide(e, at + 0x40),
            rotation: wide(e, at + 0x50),
        }
    }

    fn wide_combine(weights: Wide, rows: [Wide; 3]) -> Wide {
        wide_add(
            wide_add(
                wide_scale(rows[0], weights[0]),
                wide_scale(rows[1], weights[1]),
            ),
            wide_scale(rows[2], weights[2]),
        )
    }

    fn wide_mul(a: Wide, b: Wide) -> Wide {
        std::array::from_fn(|lane| a[lane] * b[lane])
    }

    fn wide_scale(a: Wide, factor: f64) -> Wide {
        a.map(|lane| lane * factor)
    }

    fn wide_sub(a: Wide, b: Wide) -> Wide {
        std::array::from_fn(|lane| a[lane] - b[lane])
    }

    fn pattern(seed: u32, index: u32) -> f32 {
        ((seed * 5 + index * 3) % 4) as f32 - 1.0
    }

    fn put(e: &mut Engine, at: u32, v: Vec4) {
        store_vec(e, at, v);
    }

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    const ABS_MASK: u32 = 0x0101_7d10;

    const CONSTANT_ACCELERATION: u32 = 0x0126_7e30;

    const LARGE_VELOCITY: u32 = 0x010d_3da0;

    fn integrate_setup(e: &mut Engine) -> u32 {
        e.set_global(ABS_MASK, 0x7fff_ffffu32);
        e.set_global(ABS_MASK + 4, 0x7fff_ffffu32);
        e.set_global(ABS_MASK + 8, 0x7fff_ffffu32);
        e.set_global(ABS_MASK + 12, 0x7fff_ffffu32);
        for lane in 0..4 {
            e.mem.set_f32(LARGE_VELOCITY + 4 * lane, 1.0e6);
        }
        put(e, CONSTANT_ACCELERATION, [0.0, 0.0, -4.0, 0.0]);
        let params = e.mem.alloc(0x130);
        e.mem.set_f32(params, 1.0);
        put(e, params + 0x10, [0.0, -1.0, 0.0, 0.0]);
        e.mem.set_f32(params + 0x30, 0.5);
        e.mem.set_f32(params + 0x40, 0.5);
        e.mem.set_u32(params + 0x114, 3);
        e.mem.set_f32(params + 0x120, 1.0);

        for (index, value) in [1.0f32, 0.5, 0.5, 0.1].into_iter().enumerate() {
            e.mem.set_f32(params + 0x80 + 4 * index as u32, value);
        }
        params
    }

    #[allow(clippy::too_many_arguments)]
    fn solver_element(
        e: &mut Engine,
        element: u32,
        kind: u8,
        record: u32,
        step: f32,
        linear: Vec4,
        angular: Vec4,
        position: Vec4,
    ) {
        e.mem.set_u8(element, kind);
        e.mem.set_u32(element + 4, record);
        e.mem.set_f32(element + 8, step);
        put(e, element + 0x10, linear);
        put(e, element + 0x20, angular);
        put(e, element + 0x40, position);
        put(e, element + 0x50, [0.0; 4]);
    }

    const FN_00DF0810: u32 = 0x00df_0810;

    const FN_00DF0D30: u32 = 0x00df_0d30;

    const FN_00DF1060: u32 = 0x00df_1060;

    const FN_00DF11A0: u32 = 0x00df_11a0;

    const FN_00DF1260: u32 = 0x00df_1260;

    const FN_00DF1430: u32 = 0x00df_1430;

    const FN_00DF2040: u32 = 0x00df_2040;

    type WordLog = std::rc::Rc<std::cell::RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hk_solver_solve_ball_and_socket_chain() {
        Diff::new(entry!(
            0x00d8_9690,
            hkpsolver_link::hk_solver_solve_ball_and_socket_chain(u32, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let solver_info = e.mem.alloc(0x80);
            e.mem.set_f32(solver_info + 0x40, 2.0);
            let chain = e.mem.alloc(0x300);
            e.mem.set_u16(chain + 2, 2);
            e.mem.set_f32(chain + 8, 1.0);
            e.mem.set_f32(chain + 0xc, 3.0);
            let bodies = e.mem.alloc(0x180);
            let offsets = [0x0u32, 0x80, 0x100];
            let pairs = chain + 0x20 + 0x130 * 2;
            for (index, offset) in offsets.iter().enumerate() {
                e.mem.set_u32(pairs + 4 * index as u32, *offset);
                for (field, at) in [0x10u32, 0x20, 0x30, 0x40, 0x50].into_iter().enumerate() {
                    put_pattern(e, bodies + offset + at, 7 * index as u32 + field as u32);
                }
            }
            for link in 0..2u32 {
                for k in 0..9u32 {
                    put_pattern(e, chain + 0x10 + 0x90 * link + 0x10 * k, 3 * link + k);
                    put_pattern(
                        e,
                        chain + 0x10 + 0x90 * 2 + 0x90 * link + 0x10 * k,
                        11 + 5 * link + k,
                    );
                }
            }
            let results = e.mem.alloc(0x20);
            for slot in 0..6u32 {
                e.mem
                    .set_f32(results + 4 * slot, slot as f32 + 1.0 + case.word(0) as f32);
            }

            let links = |e: &Engine, link: u32| -> [Wide; 9] {
                std::array::from_fn(|k| wide(e, chain + 0x10 + 0x90 * link + 0x10 * k as u32))
            };
            let factors = |e: &Engine, link: u32| -> [Wide; 9] {
                std::array::from_fn(|k| {
                    wide(e, chain + 0x10 + 0x90 * 2 + 0x90 * link + 0x10 * k as u32)
                })
            };
            let mut model: Vec<WideBody> = offsets
                .iter()
                .map(|offset| wide_body(e, bodies + offset))
                .collect();
            let mut rights = [[0.0f64; 4]; 3];
            for link in 0..2usize {
                let v = links(e, link as u32);
                let w = factors(e, link as u32);
                let (a, b) = (model[link], model[link + 1]);
                let offset = wide_sub(a.position, b.position);
                let relative = wide_sub(
                    wide_sub(a.linear, a.position),
                    wide_sub(b.linear, b.position),
                );
                let angular_a = wide_sub(a.angular, a.rotation);
                let angular_b = wide_sub(b.angular, b.rotation);
                let mut residual = [0.0f64; 4];
                for (k, slot) in residual.iter_mut().take(3).enumerate() {
                    let p = wide_add(
                        wide_add(
                            wide_mul(v[3 * k + 1], a.rotation),
                            wide_mul(v[3 * k + 2], b.rotation),
                        ),
                        wide_mul(offset, v[3 * k]),
                    );
                    let q = wide_add(
                        wide_add(
                            wide_mul(v[3 * k + 1], angular_a),
                            wide_mul(v[3 * k + 2], angular_b),
                        ),
                        wide_mul(v[3 * k], relative),
                    );
                    let x = wide_add(wide_scale(p, 2.0), wide_scale(q, 3.0));
                    *slot = v[3 * k][3] - (x[0] + x[1] + x[2]);
                }
                let carried = wide_combine(rights[link], [w[0], w[1], w[2]]);
                let rest = wide_sub(residual, carried);
                rights[link + 1] = wide_combine(rest, [w[3], w[4], w[5]]);
            }
            let mut expected_results = [1.0f64, 2.0, 3.0, 4.0, 5.0, 6.0];
            let mut solution = [0.0f64; 4];
            for link in (0..2usize).rev() {
                let v = links(e, link as u32);
                let w = factors(e, link as u32);
                let correction = wide_combine(solution, [w[6], w[7], w[8]]);
                solution = wide_sub(rights[link + 1], correction);
                for component in 0..3usize {
                    let value = solution[component];
                    let moment_a = wide_scale(model[link].moment, value);
                    let moment_b = wide_scale(model[link + 1].moment, value);
                    model[link].linear = wide_add(
                        wide_scale(v[3 * component], moment_a[3]),
                        model[link].linear,
                    );
                    model[link + 1].linear = wide_sub(
                        model[link + 1].linear,
                        wide_scale(v[3 * component], moment_b[3]),
                    );
                    let angular_a = wide_add(
                        wide_mul(v[3 * component + 1], moment_a),
                        model[link].angular,
                    );
                    let angular_b = wide_add(
                        wide_mul(v[3 * component + 2], moment_b),
                        model[link + 1].angular,
                    );
                    model[link + 1].angular = angular_b;
                    model[link].angular = angular_a;
                    expected_results[3 * link + component] += value;
                }
            }
            args![solver_info, 0xdeadu32, bodies, chain, results].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn solver_integration_limits_and_advances_each_element_type() {
        Diff::new(entry!(
            0x00d8_9f80,
            hkpsolver_link::solver_integration_limits_and_advances_each_element_type(u32, i32, u32, u32, u32) -> u32
        ))
        .family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let params = integrate_setup(e);
        let block = e.mem.alloc(0x400);
        let zero = [0.0; 4];

        solver_element(e, block, 2, 1, 0.5, [0.5, 0.0, 0.0, 0.0], zero, zero);

        solver_element(
            e,
            block + 0x80,
            1,
            0,
            1.0,
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            zero,
        );

        solver_element(
            e,
            block + 0x100,
            0,
            0,
            2.0,
            [3.0e6, 0.0, 0.0, 0.0],
            zero,
            [1.0, 0.0, 0.0, 0.0],
        );
        solver_element(e, block + 0x180, 0, 0, 1.0, zero, zero, zero);

        solver_element(e, block + 0x200, 3, 0, 1.0, [5.0+case.word(0) as f32; 4], zero, zero);
        solver_element(e, block + 0x280, 1, 0, 1.0, [5.0; 4], zero, zero);
        let flag = e.mem.alloc(8);
        e.mem.set_u8(flag, 9);
args![params, 0i32, block, 0u32, flag].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_solver_solve_powered_chain() {
        Diff::new(entry!(
            0x00d8_a3a0,
            hkpsolver_link::hk_solver_solve_powered_chain(u32, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let chain = e.mem.alloc(0xc00);
            e.mem.set_u16(chain + 4, 2);
            e.mem.set_f32(chain + 0x18, 1.5);

            e.mem.set_u32(chain + 0x1c, 0x7f80_0001);
            let links = chain + 0x20;
            let seconds = chain + 0x140;
            let matrices = chain + 0x200;
            let vectors = chain + 0x980;
            let rows = chain + 0x9e0;
            let pairs = chain + 0xa20;
            let flags = chain + 0xa2c;
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 4, 2.0);
            let bodies = e.mem.alloc(0x180);
            let offsets = [0x0u32, 0x80, 0x100];
            for (index, offset) in offsets.iter().enumerate() {
                e.mem.set_u32(pairs + 4 * index as u32, *offset);
                for (field, at) in [0x10u32, 0x20, 0x30, 0x40, 0x50].into_iter().enumerate() {
                    put_pattern(e, bodies + offset + at, 7 * index as u32 + field as u32);
                }
            }
            for link in 0..2u32 {
                for k in 0..9u32 {
                    put_pattern(e, links + 0x90 * link + 0x10 * k, 3 * link + k);
                }
                for k in 0..6u32 {
                    put_pattern(e, seconds + 0x60 * link + 0x10 * k, 20 + 4 * link + k);
                }
                for k in 0..12u32 {
                    put_pattern(
                        e,
                        matrices + 0x3c0 * link + 0x180 + 0x10 * k,
                        30 + 13 * link + k,
                    );
                }
                put_pattern(e, vectors + 0x20 + 0x20 * link, 50 + link);
                put_pattern(e, vectors + 0x30 + 0x20 * link, 52 + link);
            }

            e.mem.set_u8(flags, 0x24);
            e.mem.set_u8(flags + 0x40, 0x0b);
            for (link, values) in [[3.0f32, 5.0, 7.0], [1.0, 2.0, 3.0]].iter().enumerate() {
                for (value, at) in values.iter().zip([0xc, 0x20, 0x34]) {
                    e.mem.set_f32(flags + 0x40 * link as u32 + at, *value);
                }
            }
            for (link, values) in [[0.5f32, 1.5, 2.5], [10.0, 20.0, 30.0]].iter().enumerate() {
                for (value, at) in values.iter().zip([0x1c, 0x3c, 0x5c]) {
                    e.mem.set_f32(seconds + 0x60 * link as u32 + at, *value);
                }
            }
            e.mem.set_f32(rows + 0x10, 7.0);
            e.mem.set_f32(rows + 0x10 + 8, 9.0);
            e.mem
                .set_f32(rows + 0x10 + 4 * 9, 9.0 + case.word(0) as f32);
            let results = e.mem.alloc(0x40);
            for slot in 0..12u32 {
                e.mem.set_f32(results + 4 * slot, slot as f32 + 1.0);
            }

            let context: WordLog = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&context);
            e.register_double(FN_00DF0D30, move |e, a| {
                kept.borrow_mut()
                    .push((0..12).map(|word| e.mem.u32(a[0] + 4 * word)).collect());
                Ret::default()
            });
            let outputs: WordLog = Rc::new(RefCell::new(Vec::new()));
            for (routine, found, second) in [(FN_00DF1430, 1u32, 5u32), (FN_00DF1260, 0, 9)] {
                let kept = Rc::clone(&outputs);
                let mut calls = 0;
                e.register_double(routine, move |e, a| {
                    kept.borrow_mut()
                        .push(vec![e.mem.u32(a[1]), e.mem.u32(a[2]), e.mem.u32(a[3])]);
                    if calls == 0 {
                        e.mem.set_u32(a[1], found);
                        e.mem.set_u32(a[2], second);
                    }
                    calls += 1;
                    Ret::default()
                });
            }
            for routine in [FN_00DF0810, FN_00DF11A0, FN_00DF2040, FN_00DF1060] {
                e.register_double(routine, |_, _| Ret::default());
            }
            let _model_start: Vec<WideBody> = offsets
                .iter()
                .map(|offset| wide_body(e, bodies + offset))
                .collect();
            args![0x5000_0000u32, step, bodies, chain, results].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpspheremotion_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpspheremotion_link;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const ANGULAR_VELOCITY: u32 = 0xe0;

    const CENTRE_OF_MASS: u32 = 0x60;

    const INERTIA_FLOOR: u32 = 0x010c_9300;

    const INERTIA_FLOOR_REPLACEMENT: u32 = 0x0104_da4c;

    const INVERSE_INERTIA: u32 = 0xc0;

    const LINEAR_VELOCITY: u32 = 0xd0;

    fn motion(e: &mut Engine, inverse: Vec4, centre: Vec4, linear: Vec4, angular: Vec4) -> u32 {
        let this = e.mem.alloc(0x100);
        store_vec(e, this + INVERSE_INERTIA, inverse);
        store_vec(e, this + CENTRE_OF_MASS, centre);
        store_vec(e, this + LINEAR_VELOCITY, linear);
        store_vec(e, this + ANGULAR_VELOCITY, angular);
        this
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn projected_mass_x87_operands() {
        use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
        use engine_core::x87::{control_word, set_control_word};

        // GOG 00d1e5a0. With the normal along z, the squared cross product is x².
        // FLD quiets inertia, but FADD reads inverse mass directly from memory.
        let small = 0x7fc0_0011;
        let large = 0x7fc0_0022;
        let signalling = 0x7f80_0033;
        let quieted = 0x7fc0_0033;
        let one = 1.0f32.to_bits();
        for (inertia, x, mass, expected) in [
            (small, large, 0, [large; 2]),
            (large, small, 0, [large; 2]),
            (small, one, quieted, [quieted; 2]),
            (small, one, signalling, [small; 2]),
            (signalling, small, 0, [quieted; 2]),
            (0xffc0_0011, one, small, [small; 2]),
            // The product retains extra precision until the addition at 53 bits.
            (one + 1, one + 1, 0xbf80_0003, [0, 0x2900_0000]),
        ] {
            let mut e = Engine::new_untyped_for_test();
            let this = motion(&mut e, [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
            e.mem.set_u32(this + INVERSE_INERTIA, inertia);
            e.mem.set_u32(this + INVERSE_INERTIA + 12, mass);
            let point = e.mem.alloc(16);
            store_vec(&mut e, point, [f32::from_bits(x), 0.0, 0.0, 0.0]);
            let normal = e.mem.alloc(16);
            store_vec(&mut e, normal, [0.0, 0.0, 1.0, 0.0]);
            let out = e.mem.alloc(8);
            for (word, expected) in [MAIN_THREAD, OTHER_THREADS].into_iter().zip(expected) {
                e.mem.set_u32(out + 4, 0);
                let saved = control_word();
                set_control_word(word);
                hkpspheremotion_link::hkp_sphere_motion_get_projected_point_velocity(
                    &mut e,
                    Ptr::new(this),
                    Ptr::new(point),
                    Ptr::new(normal),
                    Ptr::new(out),
                    Ptr::new(out + 4),
                );
                set_control_word(saved);
                assert_eq!(
                    e.mem.u32(out + 4),
                    expected,
                    "{word:#06x} {inertia:08x} {x:08x} {mass:08x}"
                );
            }
        }
    }

    #[test]
    fn hkp_sphere_motion_get_projected_point_velocity() {
        Diff::new(entry!(
            0x00d1_e5a0,
            hkpspheremotion_link::hkp_sphere_motion_get_projected_point_velocity(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = motion(
                e,
                [2.0, 9.0, 9.0, 0.5],
                [0.0, 1.0, 0.0, 0.0],
                [5.0, 6.0, 7.0, 0.0],
                [2.0, 3.0, 4.0, 0.0],
            );
            let point = e.mem.alloc(0x10);
            store_vec(e, point, [1.0 + case.word(0) as f32, 2.0, 3.0, 0.0]);
            let normal = e.mem.alloc(0x10);
            store_vec(e, normal, [0.0, 0.0, 1.0, 0.0]);
            let out = e.mem.alloc(0x10);
            args![this, point, normal, out, out + 4].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsphereshape_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsphereshape_link;
    use engine_typed::havok::island_solver::HkpSphereShape;
    use engine_typed::havok::HAVOK;
    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x0101_6410;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    const HALF_VECTOR: u32 = 0x010c_71d0;

    const HUNDRED: u32 = 0x0101_7a40;

    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    pub(crate) const ONES: u32 = 0x010c_7170;

    const ONES_RAY_UTIL: u32 = 0x010e_c7f0;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    const THREE_VECTOR: u32 = 0x010c_71c0;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const X87_SQRT: u32 = 0x00ec_6040;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            ret(stream)
        });
        stream
    }

    fn sphere(e: &mut Engine, radius: f32) -> Ptr<HkpSphereShape> {
        let this = e.new_object::<HkpSphereShape>();
        e.set(this, HkpSphereShape::m_radius, radius);
        this
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn hkp_sphere_shape_cast_ray_bundle_impl() {
        Diff::new(entry!(
            0x00cd_8220,
            hkpsphereshape_link::hkp_sphere_shape_cast_ray_bundle_impl(
                Ptr<HkpSphereShape>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let this = sphere(e, 1.0);
            let _stream = profile_stream(e);

            let input = e.mem.alloc(0x60);
            let from_x = [0.0, 0.0, 0.5, 0.0];
            let from_z = [5.0, 5.0, 5.0, 5.0];
            let to_z = [-5.0, 10.0, -5.0, -5.0];
            store_vec(e, input, from_x);
            store_vec(e, input + 0x20, from_z);
            store_vec(e, input + 0x30, from_x);
            store_vec(e, input + 0x50, to_z);
            let outputs = e.mem.alloc(0x140);
            for ray in 0..4u32 {
                e.mem.set_f32(outputs + 0x50 * ray + 0x10, 1.0);
            }
            let in_mask = e.mem.alloc(0x10);
            e.mem.set_u32(in_mask, u32::MAX);
            e.mem.set_u32(in_mask + 4, u32::MAX);
            e.mem
                .set_u32(in_mask + 8, if case.word(0) == 0 { u32::MAX } else { 0 });
            let result = e.mem.alloc(0x10);
            args![this, result, input, outputs, in_mask].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulationisland_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsimulationisland_record;
    use engine_typed::havok::island_solver::HkpSimulationIsland;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn island(e: &mut Engine) -> Ptr<HkpSimulationIsland> {
        e.new_object::<HkpSimulationIsland>()
    }

    fn make_array(e: &mut Engine, array: u32, capacity: u32, items: &[u32]) -> u32 {
        let words = (capacity & 0x3fff_ffff).max(items.len() as u32);
        let block = e.mem.alloc(4 * words + 4) + 4;
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, *item);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        block
    }

    const CALC_NN_STATISTICS: u32 = 0x00d9_7130;

    const CALC_NN_STATISTICS_CONTACT_MGRS_ONLY: u32 = 0x00d9_7360;

    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

    fn collector(e: &mut Engine, log: &EventLog) -> u32 {
        let mut slots = vec![0u32; 8];
        for slot in [0xc, 0x14, 0x18, 0x1c] {
            slots[slot / 4] = 0x0900_0000 + slot as u32;
            let slot_log = Rc::clone(log);
            e.register_double(0x0900_0000 + slot as u32, move |_, a| {
                let mut entry = vec![slot as u32];
                entry.extend_from_slice(a);
                slot_log.borrow_mut().push(entry);
                Ret::default()
            });
        }
        e.put_vtable(COLLECTOR_VTABLE, &slots);
        let collector = e.mem.alloc(0x40);
        e.mem.set_u32(collector, COLLECTOR_VTABLE);
        collector
    }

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

    const COLLECTOR_VTABLE: u32 = 0x0900_3000;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_growth(e: &mut Engine) -> GrowthLog {
        let log: GrowthLog = Rc::new(RefCell::new(Vec::new()));
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let grow_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            grow_log.borrow_mut().push(a.to_vec());
            let array = a[1];
            let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let block = e.mem.alloc(4 * capacity);
            for i in 0..size {
                let word = e.mem.u32(old + 4 * i);
                e.mem.set_u32(block + 4 * i, word);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log
    }

    type GrowthLog = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn merge_constraint_info_takes_the_larger_schema_and_adds_the_rest() {
        Diff::new(entry!(0x00d0_7180, hkpsimulationisland_record::merge_constraint_info_takes_the_larger_schema_and_adds_the_rest(Ptr<HkpSimulationIsland>, Ptr<HkpSimulationIsland>)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let this = island(e);
                let other = island(e);
                for (target, values) in [(this, [10, 1, 2, 3]), (other, [4+10*case.word(0) as i32, 10, 20, 30])] {
                    for (i, value) in values.iter().enumerate() {
                        e.mem.set_i32(target.addr() + 8 + 4 * i as u32, *value);
                    }
                }
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn remove_entity_moves_the_last_one_into_its_slot() {
        Diff::new(entry!(
            0x00d0_71b0,
            hkpsimulationisland_record::remove_entity_moves_the_last_one_into_its_slot(
                Ptr<HkpSimulationIsland>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = island(e);
            let entities: Vec<u32> = (0..3).map(|_| e.mem.alloc(0xe0)).collect();
            for (i, entity) in entities.iter().enumerate() {
                e.mem.set_u16(entity + 0xa8, i as u16);
                e.mem.set_u32(entity + 0xcc, this.addr());
            }
            let _block = make_array(e, this.addr() + 0x48, 4, &entities);
            e.mem.set_u8(this.addr() + 0x25, 0xfe);
            args![this, entities[case.word(0) as usize]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simulation_island_calc_content_statistics() {
        Diff::new(entry!(
            0x00d0_7210,
            hkpsimulationisland_record::hkp_simulation_island_calc_content_statistics(
                Ptr<HkpSimulationIsland>,
                Ptr,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log = new_log();
            let collector = collector(e, &log);
            log_calls(e, CALC_NN_STATISTICS_CONTACT_MGRS_ONLY, &log);
            log_calls(e, CALC_NN_STATISTICS, &log);
            e.register_double(GET_ALLOCATED_SIZE, |_, a| Ret {
                eax: 0x1000 + a[1],
                ..Ret::default()
            });
            let island = e.mem.alloc(0x80);
            let world = e.mem.alloc(0x100);
            e.mem.set_u32(world + 0x78, 0x7800);
            e.mem.set_u32(island + 0x18, world);

            let entities = e.mem.alloc(0x10);
            let entity_0 = e.mem.alloc(0x100);
            let entity_1 = e.mem.alloc(0x100);
            e.mem.set_u32(entities, entity_0);
            e.mem.set_u32(entities + 4, entity_1);
            e.mem.set_u32(island + 0x48, entities);
            e.mem.set_u32(island + 0x4c, 2);
            e.mem.set_u32(island + 0x50, 0x4000_0002);
            let masters = e.mem.alloc(0x60);
            e.mem.set_u32(entity_0 + 0xac, masters);
            e.mem.set_u16(entity_0 + 0xb0, 2);
            e.mem.set_u16(entity_0 + 0xb2, 3);
            e.mem.set_u16(entity_1 + 0xb2, 0x8001);
            let instances = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
            let data = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
            for index in 0..2 {
                e.mem
                    .set_u32(masters + 0x30 * index, instances[index as usize]);
                e.mem
                    .set_u32(instances[index as usize] + 0xc, data[index as usize]);
            }
            e.mem.set_u16(instances[0] + 4, 0x0001);
            e.mem.set_u16(instances[1] + 4, 0x8000);
            e.mem.set_u16(data[1] + 4, 0x0002);

            let actions = e.mem.alloc(0x10);
            e.mem.set_u32(actions, 0x7900);
            e.mem.set_u32(island + 0x38, actions);
            e.mem.set_u32(island + 0x3c, 1);
            e.mem.set_u32(island + 0x40, 0x8000_0001);
            args![island, collector, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simulation_island_internal_add_entity() {
        Diff::new(entry!(
            0x00d0_7420,
            hkpsimulationisland_record::hkp_simulation_island_internal_add_entity(
                Ptr<HkpSimulationIsland>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install_growth(e);
            let this = island(e);
            let existing = e.mem.alloc(0xe0);
            let _block = make_array(e, this.addr() + 0x48, 4 + case.word(0), &[existing]);
            let entity = e.mem.alloc(0xe0);
            args![this, entity].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpspherecapsuleagent_request {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpspherecapsuleagent_request;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const CLOSEST_POINT_ON_SEGMENT: u32 = 0x00d2_30e0;

    const ENDS: [Vec4; 2] = [[0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 10.0, 0.0]];

    const NEAR: Vec4 = [1.0, 2.0, 1.5, 1.0];

    fn collector(s: &mut Scene<'_>) -> u32 {
        logging_object(s.e, &s.log, COLLECTOR)
    }

    fn scene(e: &mut Engine, closest: Vec4, ends: [Vec4; 2], tolerance: f32) -> Scene<'_> {
        prime(e);
        let log = new_log();
        monitor(e, 0x100);
        let a = sphere_body(e, 1.0, [1.0, 2.0, 3.0]);
        let b = shaped_body(e, 1.0, &ends, IDENTITY);
        let input = e.mem.alloc(0x20);
        e.mem.set_f32(input + 8, tolerance);
        let _seen = vector_double(
            e,
            &log,
            CLOSEST_POINT_ON_SEGMENT,
            &[(0, 1), (1, 1), (2, 1)],
            0,
            move |e, a| store_vec(e, a[3], closest),
        );
        Scene {
            e,
            log,
            a,
            b,
            input,
        }
    }

    const COLLECTOR: u32 = 0x0910_0000;

    pub(crate) const IDENTITY: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];

    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        a: u32,
        b: u32,
        input: u32,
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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) type Seen = Rc<RefCell<Vec<Vec<Vec4>>>>;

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

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const FAR: Vec4 = [1.0, 2.0, 0.0, 1.0];

    pub(crate) fn floats(e: &Engine, at: u32) -> [f32; 8] {
        std::array::from_fn(|lane| e.mem.f32(at + 4 * lane as u32))
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    const MANAGER: u32 = 0x0900_0000;

    #[test]
    fn hkp_sphere_capsule_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_e330,
            hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_static_get_penetrations(
                Ptr, Ptr, u32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let closest: Vec4 = if case.word(0) == 0 { NEAR } else { FAR };
            let virtual_method: bool = false;

            let mut s = scene(e, closest, ENDS, 0.0);
            let collector = collector(&mut s);
            if virtual_method {
                vec![0x4000_0000, s.a, s.b, 0xcace, collector]
            } else {
                vec![s.a, s.b, 0xcace, collector]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_capsule_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d3_e850,
            hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let virtual_method: bool = true;

            let (closest, _told) = [(NEAR, true), (FAR, false)][case.word(0) as usize];
            let mut s = scene(e, closest, ENDS, 0.0);
            let collector = collector(&mut s);
            let got: crate::Observations<([f32; 8], u32, u32)> = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&got);
            s.e.register_double(COLLECTOR + 4, move |e, a| {
                let bodies = (e.mem.u32(a[1] + 0x20), e.mem.u32(a[1] + 0x24));
                copy.borrow_mut()
                    .push((floats(e, a[1]), bodies.0, bodies.1));
                Ret::default()
            });
            if virtual_method {
                vec![0x4000_0000, s.a, s.b, s.input, collector]
            } else {
                vec![s.a, s.b, s.input, collector]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_closest_points() {
        Diff::new(entry!(
            0x00d3_ebe0,
            hkpspherecapsuleagent_request::check_closest_points(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let virtual_method: bool = false;

            let (closest, _told) = [(NEAR, true), (FAR, false)][case.word(0) as usize];
            let mut s = scene(e, closest, ENDS, 0.0);
            let collector = collector(&mut s);
            let got: crate::Observations<([f32; 8], u32, u32)> = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&got);
            s.e.register_double(COLLECTOR + 4, move |e, a| {
                let bodies = (e.mem.u32(a[1] + 0x20), e.mem.u32(a[1] + 0x24));
                copy.borrow_mut()
                    .push((floats(e, a[1]), bodies.0, bodies.1));
                Ret::default()
            });
            if virtual_method {
                vec![0x4000_0000, s.a, s.b, s.input, collector]
            } else {
                vec![s.a, s.b, s.input, collector]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_capsule_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_f080,
            hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let address: u32 = 0x00d3_f080;
            let closest: Vec4 = if case.word(0) == 0 { NEAR } else { FAR };
            let id: u16 = 0xffff;
            let made: u32 = 0x42;
            let new_time: f32 = 0.5;

            let s = scene(e, closest, ENDS, 0.0);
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
            let words = if address == 0x00d3_f500 {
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
mod hkpsimulationisland_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsimulationisland_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn entity_with_records(e: &mut Engine, objects: &[(u8, u16, i8)]) -> u32 {
        let entity = e.mem.alloc(0x100);
        let records = e.mem.alloc(8 * objects.len().max(1) as u32);
        for (i, (kind, id, adjust)) in objects.iter().enumerate() {
            let block = e.mem.alloc(0x400);
            let record = block + 0x100;
            e.mem.set_u8(record + 0x10, *adjust as u8);
            let target = record.wrapping_add(*adjust as u32);
            e.mem.set_u8(target + 0xe8, *kind);
            e.mem.set_u16(target + 0xa8, *id);
            e.mem.set_u32(records + 8 * i as u32 + 4, record);
        }
        e.mem.set_u32(entity + 0x60, records);
        e.mem.set_u32(entity + 0x64, objects.len() as u32);
        entity
    }

    fn island(e: &mut Engine, entities: &[u32], slots: &[u32]) -> u32 {
        let this = e.mem.alloc(0x60);
        let entity_data = e.mem.alloc(4 * entities.len().max(1) as u32);
        for (i, entity) in entities.iter().enumerate() {
            e.mem.set_u32(entity_data + 4 * i as u32, *entity);
        }
        e.mem.set_u32(this + 0x48, entity_data);
        e.mem.set_u32(this + 0x4c, entities.len() as u32);
        let slot_data = e.mem.alloc(4 * slots.len().max(1) as u32);
        for (i, slot) in slots.iter().enumerate() {
            e.mem.set_u32(slot_data + 4 * i as u32, *slot);
        }
        e.mem.set_u32(this + 0x38, slot_data);
        e.mem.set_u32(this + 0x3c, slots.len() as u32);

        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        this
    }

    fn stop_context(e: &mut Engine, trigger: u32) -> (u32, PairLog) {
        let context = e.mem.alloc(8);
        let first = e.mem.alloc(4);
        let second = e.mem.alloc(4);
        e.mem.set_u32(context, first);
        e.mem.set_u32(first, second);
        e.mem.set_u32(second, 1);
        let log: PairLog = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(0x00d2_8030, move |e, a| {
            sink.borrow_mut().push(a.to_vec());
            if sink.borrow().len() as u32 == trigger {
                e.mem.set_u32(second, 0);
            }
            Ret::default()
        });
        (context, log)
    }

    type PairLog = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn pairs_entity_indexes_with_ids_in_the_first_pass() {
        Diff::new(entry!(
            0x00d0_74c0,
            hkpsimulationisland_sdk::pairs_entity_indexes_with_ids_in_the_first_pass(u32, u32) -> bool
        )).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let entity_zero = entity_with_records(e, &[(1, 11+case.word(0) as u16, 0x20), (5, 12, 0)]);
        let entity_one = entity_with_records(e, &[(2, 21, -0x20)]);
        let this = island(e, &[entity_zero, entity_one], &[]);
        let (context, _log) = stop_context(e, 0);
args![this, context].to_vec()
}).run().assert_same();
    }
}
mod hkpsphereboxagent_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsphereboxagent_service;
    type Vec4 = [f32; 4];

    const ABS_MASK: u32 = 0x0101_7d10;

    const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const AGENT_VTABLE: u32 = 0x0900_6100;

    const COLLECTOR_DOUBLE: u32 = 0x0900_6004;

    const COLLECTOR_VTABLE: u32 = 0x0900_6300;

    const CREATE_DOUBLE: u32 = 0x0900_600c;

    const DESTRUCTOR_DOUBLE: u32 = 0x0900_6000;

    const OWNER_VTABLE: u32 = 0x0900_6200;

    const REMOVE_DOUBLE: u32 = 0x0900_6014;

    fn profile(e: &mut Engine) -> u32 {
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

    fn scene(e: &mut Engine, centre: [f32; 3]) -> (u32, u32) {
        inverse_position_double(e);
        let sphere_shape = e.mem.alloc(0x30);
        e.mem.set_f32(sphere_shape + 0x10, 0.5);
        let box_shape = e.mem.alloc(0x30);
        e.mem.set_f32(box_shape + 0x10, 0.25);
        store_vec(e, box_shape + 0x20, [1.0, 1.0, 1.0, 0.0]);
        let sphere_transform = transform(e, centre);
        let box_transform = transform(e, [0.0; 3]);
        let sphere = collidable(e, sphere_shape, sphere_transform);
        let cuboid = collidable(e, box_shape, box_transform);
        (sphere, cuboid)
    }

    fn collidable(e: &mut Engine, shape: u32, transform: u32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block, shape);
        e.mem.set_u32(block + 8, transform);
        block
    }

    fn inverse_position_double(e: &mut Engine) {
        e.register_double(SET_TRANSFORMED_INVERSE_POS, |e, a| {
            let origin = load_vec(e, a[1] + 0x30);
            let point = load_vec(e, a[2]);
            let offset: [f32; 3] = std::array::from_fn(|lane| point[lane] - origin[lane]);
            let local: [f32; 3] = std::array::from_fn(|axis| {
                let direction = load_vec(e, a[1] + 0x10 * axis as u32);
                direction[0] * offset[0] + direction[1] * offset[1] + direction[2] * offset[2]
            });
            store_vec(e, a[0], [local[0], local[1], local[2], 0.0]);
            Ret::default()
        });
    }

    fn transform(e: &mut Engine, translation: [f32; 3]) -> u32 {
        let block = e.mem.alloc(0x40);
        store_vec(e, block, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, block + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, block + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(
            e,
            block + 0x30,
            [translation[0], translation[1], translation[2], 0.0],
        );
        block
    }

    pub(crate) const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;

    pub(crate) const THREE_F32: u32 = 0x0101_7718;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn agent(e: &mut Engine, id: u16) -> (u32, u32) {
        let owner = e.mem.alloc(8);
        e.mem.set_u32(owner, OWNER_VTABLE);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, AGENT_VTABLE);
        e.mem.set_u32(this + 8, owner);
        e.mem.set_u16(this + 0xc, id);
        (this, owner)
    }

    fn input(e: &mut Engine, max_distance: f32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_f32(block + 8, max_distance);
        block
    }

    fn output(e: &mut Engine) -> (u32, u32) {
        let out = e.mem.alloc(0x3100);
        let buffer = e.mem.alloc(0x60);
        e.mem.set_u32(out, buffer);
        e.mem.set_u32(out + 4, 0xabcd);
        (out, buffer)
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_box_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_d080,
            hkpsphereboxagent_service::hkp_symmetric_agent_linear_cast_sphere_box_agent_process_collision(u32, u32, u32, u32, u32)
        )).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(NEGATE_XYZ_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATE_XYZ_MASK + 12, 0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.put_vtable(AGENT_VTABLE, &[DESTRUCTOR_DOUBLE]);
        e.put_vtable(OWNER_VTABLE, &[0, 0, 0, CREATE_DOUBLE, 0, REMOVE_DOUBLE]);
        e.put_vtable(COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);

        profile(e);


        e.register_double(CREATE_DOUBLE, |e, a| {
            e.mem.set_f32(a[4] + 0x3030, 2.0);
            Ret {
                eax: 5,
                ..Ret::default()
            }
        });
        let (sphere, cuboid) = scene(e, [3.0-case.word(0) as f32, 0.0, 0.0]);
        let (this, _owner) = agent(e, 0xffff);
        let (out, _buffer) = output(e);
        let close = input(e, 2.0);
        e.mem.set_f32(out + 0x3030, 1.0);
        store_vec(e, out + 0x3020, [1.0, 2.0, 3.0, 4.0]);
        e.mem.set_u8(out + 0x3048, 2);
        e.mem.set_u8(out + 0x3049, 2);
        e.mem.set_u8(out + 0x304a, 0x12);
        for (index, value) in [0xa0u16, 0xa1, 0xa2, 0xa3].into_iter().enumerate() {
            e.mem.set_u16(out + 0x3040 + 2 * index as u32, value);
        }
args![this, cuboid, sphere, close, out].to_vec()
}).run().assert_same();
    }
}
fn solver_rows(
    e: &mut engine_core::prelude::Engine,
    [info, schema, bodies, impulses, out, ..]: [u32; 8],
    kind: u8,
    skip: bool,
) {
    e.mem.set_u8(0x0126_9204, 1);
    e.mem.set_f64(0x0106_d508, 0.9900000095367432);
    e.mem.set_f64(0x0101_6ff0, 1.5);
    let sizes = [
        16u8, 16, 16, 16, 255, 48, 48, 64, 64, 64, 80, 64, 32, 48, 48, 64, 48, 48, 48, 48, 112,
        112, 112, 144, 80, 32, 32, 96,
    ];
    let counts = [
        255u8, 255, 255, 255, 255, 1, 1, 1, 1, 2, 3, 1, 1, 1, 2, 3, 1, 1, 1, 1, 2, 2, 3, 4, 3, 0,
        0, 0,
    ];
    for (i, (size, count)) in (0u32..).zip(sizes.into_iter().zip(counts)) {
        e.mem.set_u8(0x011b_9414 + i, size);
        e.mem.set_u8(0x011b_9434 + i, count);
    }
    for base in [info, bodies, impulses] {
        for i in 0..80 {
            e.mem.set_f32(base + 4 * i, (i as f32 - 23.5) / 71.);
        }
    }
    e.mem.set_u32(info + 0x114, 3);
    if kind == 0 {
        return;
    }
    e.mem.set_u8(schema, 1);
    e.mem.set_u8(schema + 1, 12);
    e.mem.set_u16(schema + 6, 1);
    if !skip || matches!(kind, 2 | 3) {
        e.mem.set_u32(schema + 8, out);
    }
    let mut row = schema + 16;
    for command in [kind, 5] {
        let size = u32::from(sizes[usize::from(command)]);
        for i in 0..size / 4 {
            e.mem.set_f32(row + i * 4, (i as f32 + 1.) / 41.);
        }
        e.mem.set_u8(row, command);
        match command {
            2 => e.mem.set_u32(row + 4, size),
            3 => e.mem.set_u32(row + 4, 2),
            22 => e.mem.set_u32(row + 0x68, out + 256),
            23 => e.mem.set_u32(row + 0x8c, out + 256),
            24 => e.mem.set_u32(row + 0x44, out + 256),
            26 => e.mem.set_u32(row + 16, u32::from(skip)),
            _ => (),
        }
        row += size;
    }
    e.mem.set_u32(row, 0);
}

const ROW_KINDS: &[u32] = &[
    0, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
];

mod solver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::solver;
    use engine_typed::havok::HAVOK;
    fn buffers(e: &mut Engine) -> [u32; 8] {
        e.map(0x0100_0000, 0x0030_0000);
        for (p, n) in [
            (0x0101_2068, 1.),
            (0x0101_6248, 0.5),
            (0x0101_7718, 3.),
            (0x0104_da48, f32::MAX),
            (0x0104_e148, -f32::MAX),
            (0x0104_da4c, f32::EPSILON),
            (0x0107_18c0, 0.00001),
            (0x0104_f498, 1.4),
        ] {
            e.mem.set_f32(p, n);
        }
        for i in 0..4 {
            e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
        }
        e.mem.set_f32(0x0109_59f4, 1e-6);
        e.mem.set_f64(0x0102_17d0, 65535.);
        e.mem.set_f32(0x010c_d644, f32::from_bits(0x5a0e_1bca));
        e.mem.set_f32(0x010d_4080, f32::from_bits(0x3780_0080));
        for i in 0..4 {
            e.mem.set_f32(0x010c_7170 + 4 * i, 1.);
            e.mem
                .set_f32(0x011b_6de0 + 4 * i, f32::from_bits(0x3780_0080));
            e.mem.set_f32(0x010c_71c0 + 4 * i, 3.);
            e.mem.set_f32(0x010c_71d0 + 4 * i, 0.5);
            e.mem
                .set_u32(0x010c_4c10 + 4 * i, if i < 3 { u32::MAX } else { 0 });
        }
        let stream = e.mem.alloc(64);
        e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
        std::array::from_fn(|_| e.mem.alloc(0x1800))
    }

    #[test]
    fn solver_solve_step_jacobians() {
        Diff::new(entry!(
            0x00d8_aac0,
            solver::solve_step_jacobians(u32, u32, u32, u32)
        ))
        .family_with_doubles(&HAVOK)
        .ignore_calls(&[
            0x005d_bf20,
            0x00c7_f750,
            0x00c6_ccc0,
            0x00c6_cce0,
            0x0089_1060,
            0x0068_15c0,
            0x004a_3c90,
            0x00d9_21d0,
            0x00d9_21c0,
        ])
        .control_words(&[0x007f, 0x027f])
        .inputs(&[engine_core::typed::diff::Input::Of(super::ROW_KINDS)])
        .setup(|e, case| {
            let buf = buffers(e);
            let [a, b, c, d, ..] = buf;
            super::solver_rows(e, buf, case.word(0) as u8, false);
            args![a, b, c, d].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn solver_solve_by_steps() {
        Diff::new(entry!(0x00d8_fb70,solver::solve_by_steps(u32, u32, u32, u32, u32, u32) -> u32))
            .family_with_doubles(&HAVOK)
            .ignore_calls(&[
                0x005d_bf20,
                0x00c7_f750,
                0x00c6_ccc0,
                0x00c6_cce0,
                0x0089_1060,
                0x0068_15c0,
                0x004a_3c90,
                0x00d9_21d0,
                0x00d9_21c0,
            ])
            .control_words(&[0x007f, 0x027f])
            .inputs(&[
                engine_core::typed::diff::Input::Of(super::ROW_KINDS),
                engine_core::typed::diff::Input::Flag,
            ])
            .setup(|e, case| {
                let buf = buffers(e);
                let [a, b, c, d, ..] = buf;
                super::solver_rows(e, buf, case.word(0) as u8, case.word(1) != 0);
                args![a, 2u32, case.word(1), b, c, d].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod solver_output {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::solver_output;
    use engine_typed::havok::HAVOK;
    fn buffers(e: &mut Engine) -> [u32; 8] {
        e.map(0x0100_0000, 0x0030_0000);
        for (p, n) in [
            (0x0101_2068, 1.),
            (0x0101_6248, 0.5),
            (0x0101_7718, 3.),
            (0x0104_da48, f32::MAX),
            (0x0104_e148, -f32::MAX),
            (0x0104_da4c, f32::EPSILON),
            (0x0107_18c0, 0.00001),
            (0x0104_f498, 1.4),
        ] {
            e.mem.set_f32(p, n);
        }
        for i in 0..4 {
            e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
        }
        e.mem.set_f32(0x0109_59f4, 1e-6);
        e.mem.set_f64(0x0102_17d0, 65535.);
        e.mem.set_f32(0x010c_d644, f32::from_bits(0x5a0e_1bca));
        e.mem.set_f32(0x010d_4080, f32::from_bits(0x3780_0080));
        for i in 0..4 {
            e.mem.set_f32(0x010c_7170 + 4 * i, 1.);
            e.mem
                .set_f32(0x011b_6de0 + 4 * i, f32::from_bits(0x3780_0080));
            e.mem.set_f32(0x010c_71c0 + 4 * i, 3.);
            e.mem.set_f32(0x010c_71d0 + 4 * i, 0.5);
            e.mem
                .set_u32(0x010c_4c10 + 4 * i, if i < 3 { u32::MAX } else { 0 });
        }
        let stream = e.mem.alloc(64);
        e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
        std::array::from_fn(|_| e.mem.alloc(0x1800))
    }

    #[test]
    fn solver_output_export_rows() {
        Diff::new(entry!(
            0x00de_f570,
            solver_output::export_rows(u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .control_words(&[0x007f, 0x027f])
        .inputs(&[
            engine_core::typed::diff::Input::Of(super::ROW_KINDS),
            engine_core::typed::diff::Input::Flag,
        ])
        .setup(|e, case| {
            let buf = buffers(e);
            let [a, b, c, d, ..] = buf;
            super::solver_rows(e, buf, case.word(0) as u8, case.word(1) != 0);
            args![a, d, b, c].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpspherecapsuleagent_triangle {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpspherecapsuleagent_triangle;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const CLOSEST_POINT_ON_SEGMENT: u32 = 0x00d2_30e0;

    const ENDS: [Vec4; 2] = [[0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 10.0, 0.0]];

    pub(crate) const IDENTITY: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];

    const NEAR: Vec4 = [1.0, 2.0, 1.5, 1.0];

    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + room);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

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

    #[test]
    fn sphere_capsule_contact() {
        Diff::new(entry!(0x00d3_e530, hkpspherecapsuleagent_triangle::sphere_capsule_contact(Ptr, Ptr, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let tolerance = case.word(0) as f32;
                let ends = ENDS;
                let closest = NEAR;
                e.set_global(ZERO_F32, 0.0f32);
                e.set_global(THREE_F32, 3.0f32);
                e.set_global(HALF_F32, 0.5f32);
                for lane in 0..4u32 {
                    e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                    let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                    e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
                }
                let log = new_log();
                let (_stream, _records) = monitor(e, 0x100);
                let a = sphere_body(e, 1.0, [1.0, 2.0, 3.0]);
                let b = shaped_body(e, 1.0, &ends, IDENTITY);
                let input = e.mem.alloc(0x20);
                e.mem.set_f32(input + 8, tolerance);
                let _seen = vector_double(
                    e,
                    &log,
                    CLOSEST_POINT_ON_SEGMENT,
                    &[(0, 1), (1, 1), (2, 1)],
                    0,
                    move |e, a| store_vec(e, a[3], closest),
                );
                let out = e.mem.alloc(0x20);
                args![a, b, input, out].to_vec()
            }).run()
            .assert_same();
    }
}
mod hkpspherecapsuleagent_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpspherecapsuleagent_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    const REGISTER_AGENT: u32 = 0x00cf_bbe0;

    #[test]
    fn registration_adds_the_symmetric_then_the_direct_entry() {
        Diff::new(entry!(
            0x00d3_ef70,
            hkpspherecapsuleagent_utility::registration_adds_the_symmetric_then_the_direct_entry(
                Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            for lane in 0..4u32 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                let sign = if lane < 3 { 0x8000_0000 } else { 0 };
                e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
            }

            let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|n| e.mem.u32(a[1] + 4 * n)));
                words.extend([0x10, 0x11].map(|at| u32::from(e.mem.u8(a[1] + at))));
                copy.borrow_mut().push(words);
                Ret::default()
            });
            args![0xd15bu32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsimulationislandviewer_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsimulationislandviewer_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const DISPLAY_AABB_CONSTRUCT: u32 = 0x00de_1210;

    const DISPLAY_AABB_SET_EXTENTS: u32 = 0x00de_1170;

    const LARGEST_NEGATIVE: u32 = 0x0104_e148;

    const LARGEST_POSITIVE: u32 = 0x0104_da48;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const VIEWER_PROCESS_TAG: u32 = 0x0126_8fdc;

    const DRAW_DOUBLE: u32 = 0x0900_4038;

    const ENTITY_AABB_DOUBLE: u32 = 0x0900_403c;

    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn entity(e: &mut Engine, active: bool, x: f32) -> u32 {
        let entity = e.mem.alloc(0x40);
        e.mem.set_u32(entity + 0x10, u32::from(active));
        e.mem.set_f32(entity + 0x24, x);
        entity
    }

    fn island(e: &mut Engine, entities: &[u32]) -> u32 {
        let island = e.mem.alloc(0x60);
        let data = e.mem.alloc(0x10);
        for (index, entity) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entity);
        }
        e.mem.set_u32(island + 0x48, data);
        e.mem.set_u32(island + 0x4c, entities.len() as u32);
        island
    }

    fn island_array(e: &mut Engine, islands: &[u32]) -> u32 {
        let data = e.mem.alloc(0x10);
        for (index, island) in islands.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *island);
        }
        data
    }

    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }

    fn router(e: &mut Engine) -> (u32, u32) {
        let table = 0x0900_4100;
        e.put_vtable(table, &[0, 0, 0, 0, FREE_DOUBLE]);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first, table);
        e.mem.set_u32(second, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, first);
        e.mem.set_u32(router + 0x10, second);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        noop(e, FREE_DOUBLE);
        (first, second)
    }

    const FREE_DOUBLE: u32 = 0x0900_4010;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn hkp_simulation_island_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_4c00,
            hkpsimulationislandviewer_vector::hkp_simulation_island_viewer_post_simulation_callback(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let stream = e.mem.alloc(0x40);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.set_global(PROFILE_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.set_global(LARGEST_NEGATIVE, (-3.0e38f32).to_bits());
            e.set_global(LARGEST_POSITIVE, 3.0e38f32.to_bits());
            e.set_global(VIEWER_PROCESS_TAG, 0x55u32);
            let (_wide_allocator, _narrow_allocator) = router(e);

            e.register_double(ARRAY_RESERVE, |e, a| {
                let data = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            noop(e, DISPLAY_AABB_CONSTRUCT);
            let extents: EventLog = Rc::new(RefCell::new(Vec::new()));
            let extents_log = Rc::clone(&extents);
            e.register_double(DISPLAY_AABB_SET_EXTENTS, move |e, a| {
                let mut entry = vec![a[0]];
                entry.extend((0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)));
                entry.extend((0..4).map(|lane| e.mem.u32(a[2] + 4 * lane)));
                extents_log.borrow_mut().push(entry);
                Ret::default()
            });

            e.register_double(ENTITY_AABB_DOUBLE, |e, a| {
                let x = e.mem.f32(a[1]);
                for lane in 0..4 {
                    e.mem.set_f32(a[2] + 4 * lane, x);
                    e.mem.set_f32(a[2] + 0x10 + 4 * lane, x + 2.0);
                }
                Ret::default()
            });
            let bounds_object = e.mem.alloc(0x10);
            e.put_vtable(0x0900_4300, &[0; 16]);
            e.mem.set_u32(0x0900_4300 + 0x3c, ENTITY_AABB_DOUBLE);
            e.mem.set_u32(bounds_object, 0x0900_4300);
            let drawn: EventLog = Rc::new(RefCell::new(Vec::new()));
            let drawn_log = Rc::clone(&drawn);
            e.register_double(DRAW_DOUBLE, move |e, a| {
                let mut entry = vec![a[0], a[2], a[3], a[4]];
                let (data, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
                entry.extend((0..size).map(|index| e.mem.u32(data + 4 * index)));
                drawn_log.borrow_mut().push(entry);
                Ret::default()
            });
            let process = e.mem.alloc(0x10);
            e.put_vtable(0x0900_4400, &[0; 16]);
            e.mem.set_u32(0x0900_4400 + 0x38, DRAW_DOUBLE);
            e.mem.set_u32(process, 0x0900_4400);
            let block = e.mem.alloc(0x40);
            let this = block + 0x20;
            e.mem.set_u32(this - 0x10, process);
            e.mem.set_u8(this + 4, 1);
            e.mem.set_u8(this + 5, 1);
            let world = e.mem.alloc(0x80);
            e.mem.set_u32(world + 0x58, bounds_object);
            let low = entity(e, true, 1.0);
            let high = entity(e, true, 5.0);
            let first = [low, high];
            let ignored = entity(e, false, 100.0);
            let negative = entity(e, true, -2.0);
            let active = [island(e, &[first[0], ignored, first[1]]), island(e, &[])];
            let inactive = [island(e, &[negative])];
            let active_data = island_array(e, &active);
            e.mem.set_u32(world + 0x28, active_data);
            e.mem.set_u32(world + 0x2c, 2);
            let inactive_data = island_array(e, &inactive);
            e.mem.set_u32(world + 0x34, inactive_data);
            e.mem.set_u32(world + 0x38, 1 - case.word(0));
            args![this, world].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsolver_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsolver_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    fn put(e: &mut Engine, at: u32, v: Vec4) {
        store_vec(e, at, v);
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }

    #[test]
    fn solver_elements_are_cleared_by_type() {
        Diff::new(entry!(
            0x00d8_9ed0,
            hkpsolver_vector::solver_elements_are_cleared_by_type(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let info = e.mem.alloc(0x40);
            put(e, info + 0x10, [1.0, 2.0, 3.0, 4.0]);
            let block = e.mem.alloc(0x400);

            for (index, kind) in [0u8, 0, 1, 2, 3, 0].into_iter().enumerate() {
                let element = block + 0x80 * index as u32;
                e.mem.set_u8(element, kind);
                e.mem.set_f32(element + 8, 2.0);
                put(e, element + 0x10, [1.0; 4]);
                put(e, element + 0x40, [9.0 + case.word(0) as f32; 4]);
                put(e, element + 0x50, [9.0; 4]);
            }
            args![info, block, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpsolvergettoivelocities_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpsolvergettoivelocities_vector;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const COMMAND_SIZES: u32 = 0x011b_9414;

    const NEGATIVE: Vec4 = [0.0, -1.0, 0.0, 0.0];

    const POSITIVE: Vec4 = [0.0, 1.0, 0.0, 0.0];

    const SIZES: [u8; 28] = [
        16, 16, 16, 16, 255, 48, 48, 64, 64, 64, 80, 64, 32, 48, 48, 64, 48, 48, 48, 48, 112, 112,
        112, 144, 80, 32, 32, 96,
    ];

    const ZERO: Vec4 = [0.0; 4];

    fn bodies(e: &mut Engine) -> u32 {
        let base = e.mem.alloc(0x100);
        store_vec(e, base + 0x10, [0.0, 3.0, 0.0, 0.0]);
        store_vec(e, base + 0x20, [0.0, 5.0, 0.0, 0.0]);
        store_vec(e, base + 0x80 + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + 0x80 + 0x20, [0.0, 0.0, 7.0, 0.0]);
        base
    }

    fn put_command(e: &mut Engine, at: u32, kind: u8, linear: Vec4, first: Vec4, second: Vec4) {
        store_vec(e, at, linear);
        store_vec(e, at + 0x10, first);
        store_vec(e, at + 0x20, second);
        e.mem.set_u8(at, kind);
    }

    fn schema(e: &mut Engine, size: u32) -> u32 {
        let schema = e.mem.alloc(0x10 + size);
        e.mem.set_u16(schema + 4, 0);
        e.mem.set_u16(schema + 6, 1);
        schema
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hk_solve_get_toi_violating_constraint_velocity() {
        Diff::new(entry!(0x00d9_f6f0, hkpsolvergettoivelocities_vector::hk_solve_get_toi_violating_constraint_velocity(u32, u32, u32, i32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x011b_9000, 0x1000);

                for (index, size) in SIZES.into_iter().enumerate() {
                    e.mem.set_u8(COMMAND_SIZES + index as u32, size);
                }

                let base = bodies(e);
                let schema = schema(e, 0x180);
                let commands = schema + 0x10;

                put_command(e, commands, 5, POSITIVE, POSITIVE, [0.0, 0.0, 1.0, 0.0]);

                put_command(e, commands + 0x30, 0x10, NEGATIVE, ZERO, ZERO);
                put_command(e, commands + 0x60, 0x11, POSITIVE, ZERO, ZERO);

                put_command(e, commands + 0x90, 7, POSITIVE, ZERO, ZERO);

                e.mem.set_u8(commands + 0xd0, 3);
                e.mem.set_u8(commands + 0xe0, 3);
                e.mem.set_u8(commands + 0xf0, 2);
                e.mem.set_u32(commands + 0xf4, 0x10);

                put_command(e, commands + 0x100, 0x14, POSITIVE, ZERO, ZERO);
                put_command(e, commands + 0x130, 0, NEGATIVE, ZERO, ZERO);
                e.mem.set_u8(commands + 0x170, 0);
                let out = e.mem.alloc(0x40);
                args![0u32, schema, base, 8i32-case.word(0) as i32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpspheremotion_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::island_solver::hkpspheremotion_vector;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ANGULAR_VELOCITY: u32 = 0xe0;

    const CENTRE_OF_MASS: u32 = 0x60;

    const INERTIA_FLOOR: u32 = 0x010c_9300;

    const INERTIA_FLOOR_REPLACEMENT: u32 = 0x0104_da4c;

    const INVERSE_INERTIA: u32 = 0xc0;

    const LINEAR_VELOCITY: u32 = 0xd0;

    fn dirty_matrix(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(0x30);
        for lane in 0..12 {
            e.mem.set_u32(out + 4 * lane, 0xdead_beef);
        }
        out
    }

    fn plain_motion(e: &mut Engine, inverse: Vec4) -> u32 {
        motion(e, inverse, [0.0; 4], [0.0; 4], [0.0; 4])
    }

    fn motion(e: &mut Engine, inverse: Vec4, centre: Vec4, linear: Vec4, angular: Vec4) -> u32 {
        let this = e.mem.alloc(0x100);
        store_vec(e, this + INVERSE_INERTIA, inverse);
        store_vec(e, this + CENTRE_OF_MASS, centre);
        store_vec(e, this + LINEAR_VELOCITY, linear);
        store_vec(e, this + ANGULAR_VELOCITY, angular);
        this
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn diagonal_input(e: &mut Engine, values: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 0x14 * lane as u32, value);
        }
        at
    }

    const APPLY_FORCE_SLOT: u32 = 0x50;

    fn recording_slot(e: &mut Engine, this: u32, slot: u32) -> Seen {
        let target = 0x0900_0021;
        let mut slots = vec![0; 0x20];
        slots[(slot / 4) as usize] = target;
        e.put_vtable(0x0110_0000, &slots);
        e.mem.set_u32(this, 0x0110_0000);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(target, move |e, a| {
            let local = load_vec(e, a[1]);
            log.borrow_mut().push((a.to_vec(), local));
            Ret::default()
        });
        seen
    }

    type Seen = Rc<RefCell<Vec<(Vec<u32>, Vec4)>>>;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    const APPLY_TORQUE_SLOT: u32 = 0x54;

    #[test]
    fn hkp_sphere_motion_get_inertia_local() {
        Diff::new(entry!(
            0x00d1_e1d0,
            hkpspheremotion_vector::hkp_sphere_motion_get_inertia_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let out = dirty_matrix(e);
            let this = plain_motion(e, [4.0 + case.word(0) as f32, 0.0, 0.0, 0.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_get_inertia_world() {
        Diff::new(entry!(
            0x00d1_e230,
            hkpspheremotion_vector::hkp_sphere_motion_get_inertia_world(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let out = dirty_matrix(e);
            let this = plain_motion(e, [0.5 + case.word(0) as f32, 0.0, 0.0, 0.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_set_inertia_local() {
        Diff::new(entry!(
            0x00d1_e290,
            hkpspheremotion_vector::hkp_sphere_motion_set_inertia_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = plain_motion(e, [9.0; 4]);
            let inertia = diagonal_input(e, [1.0 + case.word(0) as f32, 4.0, 2.0]);
            args![this, inertia].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_get_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_e390,
            hkpspheremotion_vector::hkp_sphere_motion_get_inertia_inv_local(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let out = dirty_matrix(e);
            let this = plain_motion(e, [2.5 + case.word(0) as f32, 0.0, 0.0, 0.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_get_inertia_inv_world() {
        Diff::new(entry!(
            0x00d1_e3d0,
            hkpspheremotion_vector::hkp_sphere_motion_get_inertia_inv_world(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let out = dirty_matrix(e);
            let this = plain_motion(e, [-3.0 + case.word(0) as f32, 7.0, 7.0, 7.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_apply_point_impulse() {
        Diff::new(entry!(
            0x00d1_e410,
            hkpspheremotion_vector::hkp_sphere_motion_apply_point_impulse(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = motion(
                e,
                [2.0, 3.0, 4.0, 0.5],
                [1.0, 2.0, 3.0, 0.0],
                [10.0, 20.0, 30.0, 40.0],
                [1.0, 1.0, 1.0, 1.0],
            );
            let impulse = e.mem.alloc(0x10);
            store_vec(e, impulse, [1.0 + case.word(0) as f32, 2.0, 3.0, 4.0]);
            let point = e.mem.alloc(0x10);
            store_vec(e, point, [4.0, 6.0, 8.0, 9.0]);
            args![this, impulse, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_apply_force_ov2() {
        Diff::new(entry!(
            0x00d1_e520,
            hkpspheremotion_vector::hkp_sphere_motion_apply_force_ov2(Ptr, f32, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = plain_motion(e, [1.0; 4]);
            let _seen = recording_slot(e, this, APPLY_FORCE_SLOT);
            let force = e.mem.alloc(0x10);
            store_vec(e, force, [2.0, 4.0, 6.0, 8.0]);
            let point = e.mem.alloc(0x10);
            args![this, 0.5f32 + case.word(0) as f32, force, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_motion_apply_torque() {
        Diff::new(entry!(
            0x00d1_e560,
            hkpspheremotion_vector::hkp_sphere_motion_apply_torque(Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(INERTIA_FLOOR, f64::from(f32::EPSILON));
            e.set_global(INERTIA_FLOOR_REPLACEMENT, f32::EPSILON);

            let this = plain_motion(e, [1.0; 4]);
            let _seen = recording_slot(e, this, APPLY_TORQUE_SLOT);
            let torque = e.mem.alloc(0x10);
            store_vec(e, torque, [1.0, -2.0, 4.0, 0.0]);
            args![this, 2.0f32 - case.word(0) as f32, torque].to_vec()
        })
        .run()
        .assert_same();
    }
}
