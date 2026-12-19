//! Differential fixtures for Havok extended mesh and constraints.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpgravitygun_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpgravitygun_agent;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const ACTIVATE: u32 = 0x00c9_c1d0;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const BASE_CONSTRUCT: u32 = 0x00e4_6660;

    const BASE_CONSTRUCT_FLAGGED: u32 = 0x00e4_66a0;

    const BASE_DESTRUCT: u32 = 0x00e4_66e0;

    const BLEND: u32 = 0x0103_0ff0;

    const CAST_RAY: u32 = 0x00c9_1f70;

    const DEFAULT_SCORE: u32 = 0x0102_1f44;

    const FOUR_TENTHS: u32 = 0x0102_90c0;

    const GET_MASS: u32 = 0x00c8_6430;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const HUNDRED: u32 = 0x0101_7a40;

    const HUNDREDTH: u32 = 0x0101_6408;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ONE: u32 = 0x0101_2070;

    const ONES: u32 = 0x010e_c7f0;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_BODY_FLOAT: u32 = 0x00ca_88e0;

    const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const STRING_ASSIGN: u32 = 0x00cb_0c10;

    const TENTH: u32 = 0x0101_ffa0;

    const TOLERANCE: u32 = 0x0101_7d00;

    fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
        for word in 0..words {
            let value = e.mem.u32(from.wrapping_add(4 * word));
            e.mem.set_u32(to.wrapping_add(4 * word), value);
        }
    }

    const ALLOCATOR: u32 = 0x00f4_0000;

    type Heard = crate::Observations<(Option<[f32; 4]>, Option<[f32; 4]>)>;

    const LISTENER: u32 = 0x00f6_0000;

    const MOTION: u32 = 0x00f5_0000;

    type Rays = crate::Observations<(Vec<f32>, Vec<u32>)>;

    struct Rig<'a> {
        e: &'a mut Engine,
        _log: Log,
        _vectors: Vectors,
        _heard: Heard,
        _rays: Rays,
        _hit: Rc<Cell<u32>>,
        _mass: Rc<Cell<f64>>,
        motion: u32,
        listener: u32,
        _allocator: u32,
        _router: u32,
    }

    type Vectors = crate::Observations<(u32, u32, [f32; 4])>;

    fn body(r: &mut Rig, position: [f32; 4]) -> u32 {
        let b = r.e.mem.alloc(0x200);
        r.e.mem.set_u32(b + 0xe0, r.motion);
        store_vec(r.e, b + 0x140, position);
        b
    }

    fn gun(r: &mut Rig, held: &[u32]) -> u32 {
        let g = r.e.mem.alloc(0x80);
        r.e.mem.set_f32(g + 0x30, 100.0);
        r.e.mem.set_f32(g + 0x34, 50.0);
        r.e.mem.set_f32(g + 0x38, 10.0);
        r.e.mem.set_f32(g + 0x3c, 20.0);
        r.e.mem.set_u32(g + 0x2c, 10);
        store_vec(r.e, g + 0x40, [2.5, 0.6, 0.0, 0.0]);
        store_vec(r.e, g + 0x50, [0.0, 1.0, 0.0, 0.0]);
        let array = r.e.mem.alloc(0x40);
        for (index, body) in held.iter().enumerate() {
            r.e.mem.set_u32(array + 4 * index as u32, *body);
        }
        r.e.mem.set_u32(g + 0x20, array);
        r.e.mem.set_u32(g + 0x24, held.len() as u32);
        r.e.mem.set_u32(g + 0x28, 8);
        let listeners = r.e.mem.alloc(8);
        r.e.mem.set_u32(listeners, r.listener);
        r.e.mem.set_u32(listeners + 4, r.listener);
        r.e.mem.set_u32(g + 0x14, listeners);
        r.e.mem.set_u32(g + 0x18, 2);
        g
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

    fn read_vec(e: &Engine, address: u32) -> Option<[f32; 4]> {
        (address != 0).then(|| load_vec(e, address))
    }

    fn transform(r: &mut Rig, direction: [f32; 4], origin: [f32; 4]) -> u32 {
        let t = r.e.mem.alloc(0x40);
        store_vec(r.e, t, direction);
        store_vec(r.e, t + 0x30, origin);
        t
    }

    fn world(r: &mut Rig, first: &[u32], second: &[u32]) -> u32 {
        let w = r.e.mem.alloc(0x40);
        for (header, bodies) in [(w + 0x28, first), (w + 0x34, second)] {
            if bodies.is_empty() {
                continue;
            }
            let array = r.e.mem.alloc(4 * bodies.len() as u32);
            for (index, body) in bodies.iter().enumerate() {
                r.e.mem.set_u32(array + 4 * index as u32, *body);
            }
            let object = r.e.mem.alloc(0x60);
            r.e.mem.set_u32(object + 0x48, array);
            r.e.mem.set_u32(object + 0x4c, bodies.len() as u32);
            let objects = r.e.mem.alloc(4);
            r.e.mem.set_u32(objects, object);
            r.e.mem.set_u32(header, objects);
            r.e.mem.set_u32(header + 4, 1);
        }
        w
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    #[test]
    fn pick_body() {
        Diff::new(entry!(0x00e4_5a60, hkpgravitygun_agent::pick_body(Ptr, Ptr, u32, Ptr) -> u32))
            .goes_by_address(&[0x00c7_f690, 0x00c8_6430, 0x00c9_1f70])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                for (address, value) in [
                    (DEFAULT_SCORE, 0.35f32),
                    (TOLERANCE, 0.001),
                    (BLEND, 0.8),
                    (0x0102_226c, 200.0),
                    (0x0101_b268, 50.0),
                    (0x0101_6410, 100.0),
                    (0x0101_84f4, 2.5),
                    (0x0101_8180, 0.6),
                    (0x0101_2068, 1.0),
                ] {
                    e.mem.set_f32(address, value);
                }
                for (address, value) in [
                    (TENTH, 0.1f64),
                    (ONE, 1.0),
                    (HALF_DOUBLE, 0.5),
                    (HUNDRED, 100.0),
                    (HUNDREDTH, 0.01),
                    (FOUR_TENTHS, 0.4),
                ] {
                    e.mem.set_f64(address, value);
                }
                for lane in 0..4 {
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |e, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        copy_words(e, a[2], a[0], 4);
                        Ret::default()
                    });
                }
                let mass = Rc::new(Cell::new(1.0f64));
                let hit = Rc::new(Cell::new(0u32));
                {
                    let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                    e.register_double(GET_MASS, move |_, a| {
                        log.borrow_mut().push((GET_MASS, a.to_vec()));
                        Ret {
                            st0: mass.get(),
                            ..Ret::default()
                        }
                    });
                }
                let rays: Rays = Rc::default();
                {
                    let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                    e.register_double(CAST_RAY, move |e, a| {
                        log.borrow_mut().push((CAST_RAY, a.to_vec()));
                        let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                        let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                            .iter()
                            .map(|offset| e.mem.u32(a[2] + offset))
                            .collect();
                        rays.borrow_mut().push((floats, words));
                        e.mem.set_u32(a[2] + 0x60, hit.get());
                        Ret::default()
                    });
                }
                let vectors: Vectors = Rc::default();
                let motion = e.mem.alloc(0x50);
                for slot in [0x40, 0x44, 0x4c] {
                    e.mem.set_u32(motion + slot, MOTION + slot);
                }
                for address in [
                    SET_LINEAR_VELOCITY,
                    MOTION + 0x40,
                    MOTION + 0x44,
                    MOTION + 0x4c,
                ] {
                    let vectors = Rc::clone(&vectors);
                    e.register_double(address, move |e, a| {
                        vectors
                            .borrow_mut()
                            .push((address, a[0], load_vec(e, a[1])));
                        Ret::default()
                    });
                }
                let heard: Heard = Rc::default();
                let listener_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
                {
                    let heard = Rc::clone(&heard);
                    e.register_double(LISTENER + 0x14, move |e, a| {
                        heard
                            .borrow_mut()
                            .push((read_vec(e, a[1]), read_vec(e, a[2])));
                        Ret::default()
                    });
                }
                let listener = e.mem.alloc(8);
                e.mem.set_u32(listener, listener_vtable);
                for address in [
                    ACTIVATE,
                    ADD_REFERENCE,
                    RELEASE_REFERENCE,
                    SET_BODY_FLOAT,
                    BASE_CONSTRUCT,
                    BASE_CONSTRUCT_FLAGGED,
                    BASE_DESTRUCT,
                    STRING_ASSIGN,
                ] {
                    log_double(e, &log, address, 0);
                }
                {
                    let log = Rc::clone(&log);
                    e.register_double(ARRAY_GROW, move |e, a| {
                        log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                        let (list, old) = (a[1], e.mem.u32(a[1]));
                        let size = e.mem.u32(list + 4);
                        let block = e.mem.alloc(0x40);
                        copy_words(e, old, block, size);
                        e.mem.set_u32(list, block);
                        e.mem.set_u32(list + 8, 0x10);
                        Ret::default()
                    });
                }
                let allocator = logging_object(e, &log, ALLOCATOR);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                {
                    let log = Rc::clone(&log);
                    e.register_double(MEMORY_ROUTER, move |_, a| {
                        log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                        Ret {
                            eax: router,
                            ..Ret::default()
                        }
                    });
                }
                let mut r = Rig {
                    e,
                    _log: log,
                    _vectors: vectors,
                    _heard: heard,
                    _rays: rays,
                    _hit: hit,
                    _mass: mass,
                    motion,
                    listener,
                    _allocator: allocator,
                    _router: router,
                };
                let b = body(&mut r, [1.0, 0.5 + case.word(0) as f32 * 0.25, 0.0, 0.0]);
                let t = transform(&mut r, [0.0; 4], [0.0; 4]);
                let g = gun(&mut r, &[]);
                let w = world(&mut r, &[b], &[]);
                args![g, t, 0u32, w].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn step_gun() {
        Diff::new(entry!(
            0x00e4_6140,
            hkpgravitygun_agent::step_gun(Ptr, f32, Ptr, Ptr, Ptr, u8, u8)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                _log: log,
                _vectors: vectors,
                _heard: heard,
                _rays: rays,
                _hit: hit,
                _mass: mass,
                motion,
                listener,
                _allocator: allocator,
                _router: router,
            };
            let a = body(&mut r, [0.0; 4]);
            let player = body(&mut r, [9.0; 4]);
            store_vec(
                r.e,
                player + 0x1b0,
                [10.0 + case.word(0) as f32 * 0.25, 0.0, 0.0, 0.0],
            );
            let t = transform(&mut r, [0.0; 4], [0.0; 4]);
            let g = gun(&mut r, &[a]);
            let w = world(&mut r, &[], &[]);
            let bits = 0.5f32.to_bits();
            args![g, bits, w, player, t, 0u32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00e4_5c90])
        .run()
        .assert_same();
    }
}
mod hkpextendedmeshshape_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpextendedmeshshape_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;

    const LANE_MASK: u32 = 0x010c_4c10;

    const TRIANGLE_RADIUS: u32 = 0x011b_153c;

    const ABS_MASK: u32 = 0x0101_7d10;

    const EMPTY_BOX_FILL: u32 = 0x0104_da48;

    const HALF_FACTORS: u32 = 0x010c_71d0;

    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    const INITIAL_HALF_EXTENTS: u32 = 0x0104_e148;

    const INITIAL_SCALING: u32 = 0x0101_2068;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TOLERANCE: u32 = 0x0101_7d00;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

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

    const SHAPE_COLLECTION_CONSTRUCT: u32 = 0x00d2_1410;

    #[test]
    fn hkp_extended_mesh_shape_construct() {
        Diff::new(entry!(0x00d5_69c0, hkpextendedmeshshape_dispatch::hkp_extended_mesh_shape_construct(Ptr, f32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
                e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
                for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
                    e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
                }

                e.mem.set_f32(EMPTY_BOX_FILL, 1.0e30);
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                    e.mem.set_f32(HALF_FACTORS + 4 * lane, 0.5);
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                e.mem.set_f32(TOLERANCE, 0.001);
                store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
                e.mem.set_f32(INITIAL_SCALING, 1.0);
                e.mem.set_f32(INITIAL_HALF_EXTENTS, 0.25 + case.word(0) as f32 * 0.25);

                let log = new_log();
                record(e, &log, SHAPE_COLLECTION_CONSTRUCT, 0);
                let this = e.mem.alloc(0x100);
                args![this, f32::from_bits(0x7f80_0001), 12u32].to_vec()
            })
            .goes_by_address(&[0x00d2_1410])
            .run()
            .assert_same();
    }
}
mod hkpgenericconstraintdata_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpgenericconstraintdata_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ATAN2: u32 = 0x00cb_ff80;

    const EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_6248;

    const MINUS_PI: u32 = 0x0101_ff58;

    const ONE: u32 = 0x0101_2070;

    const PI: u32 = 0x0101_ff40;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TABLE_A: u32 = 0x011b_5a90;

    const TWO_PI: u32 = 0x0101_ff48;

    struct Call {
        _address: u32,
        _args: Vec<u32>,
        _block: Vec<u32>,
    }

    fn new_log() -> Log {
        Rc::default()
    }

    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * n as u32, *value);
        }
    }

    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }

    type Log = Rc<RefCell<Vec<Call>>>;

    #[test]
    fn passes_the_two_axis_sums_to_the_arc_tangent() {
        Diff::new(entry!(0x00d5_0450, hkpgenericconstraintdata_dispatch::passes_the_two_axis_sums_to_the_arc_tangent(Ptr, u32) -> f64))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.mem.set_f32(HALF, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(EPSILON, 1.192_092_9e-7);
                put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
                e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
                e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
                e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
                e.mem.set_f64(ONE, 1.0);
                e.mem.set_u32(TABLE_A + 4, 1);
                e.mem.set_u32(TABLE_A + 8, 2);

                let log = new_log();
                let seen = Rc::clone(&log);
                e.register_double(ATAN2, move |_, a| {
                    seen.borrow_mut().push(Call {
                        _address: ATAN2,
                        _args: a.to_vec(),
                        _block: Vec::new(),
                    });
                    Ret {
                        st0: 0.75,
                        ..Ret::default()
                    }
                });
                let base = e.mem.alloc(0x120);

                put_floats(e, base + 0x60, &[1.0, 2.0, 3.0, 4.0]);
                put_floats(e, base + 0xa0, &[5.0, 6.0, 7.0, 8.0]);
                put_floats(e, base + 0x90, &[2.0, 3.0, 4.0, 5.0 + case.word(0) as f32 * 0.25]);
                args![base, 1u32].to_vec()
            })
            .goes_by_address(&[0x00cb_ff80])
            .run()
            .assert_same();
    }
}
mod hkpgenericconstraintdata_forward {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpgenericconstraintdata_forward;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_6248;

    const LINEAR_BILATERAL: u32 = 0x00dc_f280;

    const MINUS_PI: u32 = 0x0101_ff58;

    const ONE: u32 = 0x0101_2070;

    const PI: u32 = 0x0101_ff40;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TABLE_A: u32 = 0x011b_5a90;

    const TWO_PI: u32 = 0x0101_ff48;

    fn new_log() -> Log {
        Rc::default()
    }

    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * n as u32, *value);
        }
    }

    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }

    fn rig(e: &mut Engine, ops: &[u32], floats: &[f32]) -> Rig {
        let ops_address = e.mem.alloc(4 * ops.len() as u32 + 4);
        put_words(e, ops_address, ops);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, ops_address);
        let float_values = e.mem.alloc(0x100);
        put_floats(e, float_values, floats);
        let floats_cell = e.mem.alloc(4);
        e.mem.set_u32(floats_cell, float_values);
        let schema = e.mem.alloc(0x60);
        let motors = e.mem.alloc(0x40);
        e.mem.set_u32(schema + 0x34, motors);
        let data = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x40);
        let info = e.mem.alloc(0x100);
        e.mem.set_u32(info + 0x64, table);
        let extra = e.mem.alloc(8);
        e.mem.set_u32(extra, 0x77);
        Rig {
            _ops: ops_address,
            cursor,
            floats: floats_cell,
            float_values,
            schema,
            data,
            info,
            extra,
            table,
            motors,
        }
    }

    fn watch(e: &mut Engine, log: &Log, address: u32, words: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let block = (0..words).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            log.borrow_mut().push(Call {
                _address: address,
                _args: a.to_vec(),
                _block: block,
            });
            Ret::default()
        });
    }

    struct Call {
        _address: u32,
        _args: Vec<u32>,
        _block: Vec<u32>,
    }

    type Log = Rc<RefCell<Vec<Call>>>;

    struct Rig {
        _ops: u32,
        cursor: u32,
        floats: u32,
        float_values: u32,
        schema: u32,
        data: u32,
        info: u32,
        extra: u32,
        table: u32,
        motors: u32,
    }

    const LINEAR_FRICTION: u32 = 0x00dc_f100;

    const ANGULAR_BILATERAL: u32 = 0x00dc_ee80;

    fn bits(values: &[f32]) -> Vec<u32> {
        values.iter().map(|value| value.to_bits()).collect()
    }

    fn watch_and_write(e: &mut Engine, log: &Log, address: u32, words: u32, rewrite: Vec<u32>) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let block = (0..words).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            log.borrow_mut().push(Call {
                _address: address,
                _args: a.to_vec(),
                _block: block,
            });
            for (n, word) in rewrite.iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * n as u32, *word);
            }
            Ret::default()
        });
    }

    const BLOCK_BUILD: u32 = 0x00d6_cb30;

    const LINEAR_LIMIT: u32 = 0x00dc_fa30;

    const CALC_MOTOR_DATA: u32 = 0x00dc_fff0;

    const FLOAT_TO_INT: u32 = 0x00ec_62c0;

    const LINEAR_MOTOR_BEGIN: u32 = 0x00dd_0260;

    const LINEAR_MOTOR_COMMIT: u32 = 0x00dd_03c0;

    fn motor_rig(e: &mut Engine, ops: &[u32], motor: u32, previous: f32, turns: f32) -> Rig {
        e.register_double(FLOAT_TO_INT, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        let r = rig(e, ops, &[1.0, previous, turns, 9.9]);
        e.mem.set_u32(r.motors + 4, motor);

        e.mem.set_u32(r.data + 0xb8, 1);
        put_words(e, r.table + 8, &[0xaaaa, 0xbbbb]);
        r
    }

    #[test]
    fn set_linear_friction_w() {
        Diff::new(entry!(
            0x00d5_05c0,
            hkpgenericconstraintdata_forward::set_linear_friction_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_FRICTION, 10);

            let r = rig(e, &[0x15, 3], &[]);
            e.mem.set_u32(r.float_values, 0x7f80_0001);
            put_floats(e, r.data, &[5.0, 6.0, 7.0, 8.0, 1.0, 2.0, 3.0, 4.0]);
            put_floats(
                e,
                r.data + 0x50,
                &[9.0, 10.0, 11.0, 12.0 + case.word(0) as f32 * 0.25],
            );
            e.mem.set_u32(r.data + 0xb8, 2);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_f100])
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_pivots_and_register_block_1() {
        Diff::new(entry!(
            0x00d5_0d00,
            hkpgenericconstraintdata_forward::builds_the_pivots_and_register_block_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_BILATERAL, 12);
            let r = rig(e, &[6, 2], &[]);
            let pivots: Vec<f32> = (1..=8).map(|n| n as f32).collect();
            put_floats(e, r.data, &pivots);
            put_floats(
                e,
                r.data + 0x40,
                &[9.0, 10.0, 11.0, 12.0 + case.word(0) as f32 * 0.25],
            );

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_f280])
        .run()
        .assert_same();
    }

    #[test]
    fn builds_two_blocks_the_second_from_the_first_call_1() {
        Diff::new(entry!(
            0x00d5_0d60,
            hkpgenericconstraintdata_forward::builds_two_blocks_the_second_from_the_first_call_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch_and_write(
                e,
                &log,
                ANGULAR_BILATERAL,
                12,
                bits(&[100.0, 101.0, 102.0, 103.0]),
            );
            let r = rig(e, &[0xc, 1], &[]);

            put_floats(e, r.data + 0x70, &[1.0, 2.0, 3.0, 4.0]);
            put_floats(e, r.data + 0x60, &[5.0, 6.0, 7.0, 8.0]);
            put_floats(
                e,
                r.data + 0x90,
                &[9.0, 10.0, 11.0, 12.0 + case.word(0) as f32 * 0.25],
            );

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_ee80])
        .run()
        .assert_same();
    }

    #[test]
    fn scales_the_cross_product_and_adds_the_dot_1() {
        Diff::new(entry!(
            0x00d5_0ec0,
            hkpgenericconstraintdata_forward::scales_the_cross_product_and_adds_the_dot_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, BLOCK_BUILD, 8);
            let r = rig(e, &[0x12, 0], &[0.25, 0.75]);
            put_floats(e, r.data + 0x50, &[1.0, 2.0, 3.0, 0.0]);
            put_floats(
                e,
                r.data + 0x80,
                &[4.0, 5.0, 6.0 + case.word(0) as f32 * 0.25, 0.0],
            );

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00d6_cb30])
        .run()
        .assert_same();
    }

    #[test]
    fn set_linear_limit_w() {
        Diff::new(entry!(
            0x00d5_1100,
            hkpgenericconstraintdata_forward::set_linear_limit_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_LIMIT, 14);
            let r = rig(e, &[0x10, 1], &[0.5, 0.25, 7.0, 8.0]);
            let pivots: Vec<f32> = (1..=8).map(|n| n as f32).collect();
            put_floats(e, r.data, &pivots);
            put_floats(
                e,
                r.data + 0x30,
                &[21.0, 22.0, 23.0, 24.0 + case.word(0) as f32 * 0.25],
            );

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_fa30])
        .run()
        .assert_same();
    }

    #[test]
    fn set_linear_motor_w() {
        Diff::new(entry!(
            0x00d5_1270,
            hkpgenericconstraintdata_forward::set_linear_motor_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_MOTOR_COMMIT, 0);
            let calc_log = Rc::clone(&log);
            e.register_double(CALC_MOTOR_DATA, move |e, a| {
                let block = (0..6).map(|n| e.mem.u32(a[1] + 4 * n)).collect();
                calc_log.borrow_mut().push(Call {
                    _address: CALC_MOTOR_DATA,
                    _args: a.to_vec(),
                    _block: block,
                });
                Ret::default()
            });
            e.register_double(LINEAR_MOTOR_BEGIN, {
                let log = Rc::clone(&log);
                move |e, a| {
                    let block = (0..4).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
                    log.borrow_mut().push(Call {
                        _address: LINEAR_MOTOR_BEGIN,
                        _args: a.to_vec(),
                        _block: block,
                    });
                    e.mem.set_u32(a[4], 0x1234);
                    Ret::default()
                }
            });
            let r = motor_rig(e, &[0xf, 2], 0x5000, 0.0, 0.0);
            put_floats(e, r.data, &[4.0, 6.0, 8.0, 1.0, 1.0, 2.0, 3.0, 1.0]);

            put_floats(
                e,
                r.data + 0x40,
                &[1.0, 2.0, 3.0, 4.0 + case.word(0) as f32 * 0.25],
            );

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dd_0260, 0x00dc_fff0, 0x00dd_03c0])
        .goes_by_address(&[0x00ec_62c0])
        .run()
        .assert_same();
    }
}
mod hkpgenericconstraintdata_generic_constraints {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpgenericconstraintdata_generic_constraints;
    const LINEAR_BILATERAL: u32 = 0x00dc_f280;

    const ANGULAR_BILATERAL: u32 = 0x00dc_ee80;

    const LINEAR_LIMIT: u32 = 0x00dc_fa30;

    const FOUR_VECTOR_BUILD: u32 = 0x00dc_fec0;

    const ANGULAR_FRICTION: u32 = 0x00dc_efb0;

    const LINEAR_FRICTION: u32 = 0x00dc_f100;

    const EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_6248;

    const MINUS_PI: u32 = 0x0101_ff58;

    const ONE: u32 = 0x0101_2070;

    const PI: u32 = 0x0101_ff40;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TABLE_A: u32 = 0x011b_5a90;

    const TWO_PI: u32 = 0x0101_ff48;

    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }

    fn scheme(e: &mut Engine, ops: &[u32], floats: &[f32], objects: &[u32]) -> Scheme {
        let ops_address = e.mem.alloc(4 * ops.len() as u32 + 4);
        put_words(e, ops_address, ops);
        let float_values = e.mem.alloc(0x200);
        put_floats(e, float_values, floats);
        let object_list = e.mem.alloc(4 * objects.len() as u32 + 4);
        put_words(e, object_list, objects);
        let schema = e.mem.alloc(0x60);
        e.mem.set_u32(schema + 0x10, float_values);
        e.mem.set_u32(schema + 0x1c, ops_address);
        e.mem.set_u32(schema + 0x28, object_list);
        let motors = e.mem.alloc(0x40);
        e.mem.set_u32(schema + 0x34, motors);
        let info = e.mem.alloc(0x100);
        let matrix_a = e.mem.alloc(0x30);
        let matrix_b = e.mem.alloc(0x30);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(info + 0x38, matrix_a);
        e.mem.set_u32(info + 0x3c, matrix_b);
        e.mem.set_u32(info + 0x64, table);
        Scheme {
            schema,
            info,
            matrix_a,
            matrix_b,
        }
    }

    struct Scheme {
        matrix_a: u32,
        matrix_b: u32,
        schema: u32,
        info: u32,
    }

    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * n as u32, *value);
        }
    }

    const ATAN2: u32 = 0x00cb_ff80;

    const BLOCK_BUILD: u32 = 0x00d6_cb30;

    fn rig(e: &mut Engine, ops: &[u32], floats: &[f32]) -> Rig {
        let ops_address = e.mem.alloc(4 * ops.len() as u32 + 4);
        put_words(e, ops_address, ops);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, ops_address);
        let float_values = e.mem.alloc(0x100);
        put_floats(e, float_values, floats);
        let floats_cell = e.mem.alloc(4);
        e.mem.set_u32(floats_cell, float_values);
        let schema = e.mem.alloc(0x60);
        let motors = e.mem.alloc(0x40);
        e.mem.set_u32(schema + 0x34, motors);
        let data = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x40);
        let info = e.mem.alloc(0x100);
        e.mem.set_u32(info + 0x64, table);
        let extra = e.mem.alloc(8);
        e.mem.set_u32(extra, 0x77);
        Rig {
            cursor,
            floats: floats_cell,
            schema,
            data,
            info,
            extra,
            table,
            motors,
        }
    }

    struct Rig {
        cursor: u32,
        floats: u32,
        schema: u32,
        data: u32,
        info: u32,
        extra: u32,
        table: u32,
        motors: u32,
    }

    const ANGULAR_MOTOR_BEGIN: u32 = 0x00d6_cd70;

    const ANGULAR_MOTOR_COMMIT: u32 = 0x00d6_ce70;

    const CALC_MOTOR_DATA: u32 = 0x00dc_fff0;

    const FLOAT_TO_INT: u32 = 0x00ec_62c0;

    fn motor_rig(e: &mut Engine, ops: &[u32], motor: u32, previous: f32, turns: f32) -> Rig {
        e.register_double(FLOAT_TO_INT, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        let r = rig(e, ops, &[1.0, previous, turns, 9.9]);
        e.mem.set_u32(r.motors + 4, motor);

        e.mem.set_u32(r.data + 0xb8, 1);
        put_words(e, r.table + 8, &[0xaaaa, 0xbbbb]);
        r
    }

    #[test]
    fn hatch_scheme() {
        Diff::new(entry!(
            0x00d5_0640,
            hkpgenericconstraintdata_generic_constraints::hatch_scheme(Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);
            e.register_double(SET_TRANSFORMED_POS, |_, _| Ret::default());
            for address in [
                LINEAR_BILATERAL,
                ANGULAR_BILATERAL,
                LINEAR_LIMIT,
                FOUR_VECTOR_BUILD,
                ANGULAR_FRICTION,
                LINEAR_FRICTION,
                BLOCK_BUILD,
                FLOAT_TO_INT,
                ATAN2,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            let ops = [
                1, 2, 10, 11, 6, 0, 7, 0xc, 0, 0xd, 0xe, 0, 0xf, 0, 0x10, 0, 0x11, 0, 0x12, 0,
                0x13, 0, 0, 0x14, 0, 0x15, 0, 0,
            ];
            let s = scheme(e, &ops, &[0.0; 40], &[]);
            put_floats(
                e,
                s.matrix_a,
                &[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            );
            put_floats(
                e,
                s.matrix_b,
                &[
                    0.0,
                    1.0,
                    0.0,
                    0.0,
                    1.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    1.0 + case.word(0) as f32 * 0.25,
                    0.0,
                ],
            );

            args![0x5000u32, s.schema, s.info, 0u32].to_vec()
        })
        .goes_by_address(&[
            0x00c7_f640,
            0x00dc_f280,
            0x00dc_ee80,
            0x00cb_ff80,
            0x00dc_fa30,
            0x00d5_0450,
            0x00d6_cb30,
            0x00dc_fec0,
            0x00dc_efb0,
            0x00dc_f100,
        ])
        .goes_by_address(&[0x00d5_0d00, 0x00d5_03c0, 0x00d5_0d60, 0x00d5_0e10, 0x00d5_1410, 0x00d5_1270, 0x00d5_1100, 0x00d5_1170, 0x00d5_0ec0, 0x00d5_1060, 0x00d5_1390, 0x00d5_05c0])
        .run()
        .assert_same();
    }

    #[test]
    fn angular_limit() {
        Diff::new(entry!(
            0x00d5_1170,
            hkpgenericconstraintdata_generic_constraints::angular_limit(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);
            let angle = 0.25f32;
            let limit = 0.5f32;
            e.register_double(BLOCK_BUILD, |_, _| Ret::default());
            e.register_double(ATAN2, move |_, _| Ret {
                st0: f64::from(angle),
                ..Ret::default()
            });
            let r = rig(e, &[0x11, 0], &[0.25, 0.75, limit, 0.0]);
            put_floats(
                e,
                r.data + 0x50,
                &[1.0, 2.0, 3.0, 4.0 + case.word(0) as f32 * 0.25],
            );

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00d5_0450, 0x00d6_cb30])
        .run()
        .assert_same();
    }

    #[test]
    fn set_angular_motor_w() {
        Diff::new(entry!(
            0x00d5_1410,
            hkpgenericconstraintdata_generic_constraints::set_angular_motor_w(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);
            let motor = 0x1234u32;
            let previous = 0.1f32;
            let turns = 1.0f32;
            e.register_double(ANGULAR_MOTOR_BEGIN, |_, _| Ret::default());
            e.register_double(ANGULAR_MOTOR_COMMIT, |_, _| Ret::default());
            e.register_double(CALC_MOTOR_DATA, |_, _| Ret::default());
            e.register_double(ATAN2, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            let r = motor_rig(e, &[0xe, 1], motor, previous, turns);

            put_floats(e, r.data + 0x60, &[1.0, 2.0, 0.0, 0.0]);
            put_floats(e, r.data + 0xa0, &[3.0, 4.0, 0.0, 0.0]);
            put_floats(
                e,
                r.data + 0x90,
                &[5.0, 6.0 + case.word(0) as f32 * 0.25, 0.0, 0.0],
            );

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00cb_ff80, 0x00d6_cd70, 0x00dc_fff0, 0x00d6_ce70])
        .goes_by_address(&[0x00ec_62c0])
        .run()
        .assert_same();
    }
}
mod hkpfirstpersongun_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpfirstpersongun_geometry;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EPSILON: u32 = 0x0104_da4c;

    const TIME_FACTOR: u32 = 0x0101_1598;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const COLLIDABLE_CONSTRUCTOR: u32 = 0x00cd_2d80;

    const LARGE_DISTANCE: u32 = 0x0104_da48;

    const LINEAR_CAST: u32 = 0x00c9_2430;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SPHERE_CONSTRUCTOR: u32 = 0x00cd_8160;

    fn install(
        e: &mut Engine,
        sphere: u32,
        hit: Option<(Vec4, Vec4, u32, u32)>,
    ) -> Rc<RefCell<Seen>> {
        let seen = Rc::new(RefCell::new(Seen::default()));
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0004, move |_, a| {
            assert_eq!(a[1], 0x20);
            Ret {
                eax: sphere,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&seen);
        e.register_double(SPHERE_CONSTRUCTOR, move |_, a| {
            assert_eq!(a[0], sphere);
            sink.borrow_mut().sphere_radius = a[1];
            Ret::default()
        });
        let sink = Rc::clone(&seen);
        e.register_double(COLLIDABLE_CONSTRUCTOR, move |e, a| {
            assert_eq!(a[1], sphere);
            assert_eq!(a[3], 0);
            sink.borrow_mut().transform = (0..4).map(|v| load_vec(e, a[2] + 0x10 * v)).collect();
            Ret::default()
        });
        let sink = Rc::clone(&seen);
        e.register_double(LINEAR_CAST, move |e, a| {
            let mut seen = sink.borrow_mut();
            seen.input = load_vec(e, a[2]);
            seen.tolerances = (e.mem.u32(a[2] + 0x10), e.mem.u32(a[2] + 0x14));
            seen.collector_words = (e.mem.u32(a[3]), e.mem.u32(a[3] + 4));
            assert_eq!(e.mem.u32(a[3] + 0x30), 0);
            assert_eq!(a[4], 0);
            if let Some((point, normal, body, key)) = hit {
                store_vec(e, a[3] + 0x10, point);
                store_vec(e, a[3] + 0x20, normal);
                e.mem.set_u32(a[3] + 0x30, 1);
                e.mem.set_u32(a[3] + 0x58, body);
                e.mem.set_u32(a[3] + 0x5c, key);
            }
            Ret::default()
        });
        let sink = Rc::clone(&seen);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            sink.borrow_mut().released.push(a[0]);
            Ret::default()
        });
        e.set_global(EPSILON, f32::from_bits(0x3400_0000));
        e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
        seen
    }

    #[derive(Default)]
    struct Seen {
        sphere_radius: u32,
        transform: Vec<Vec4>,
        input: Vec4,
        tolerances: (u32, u32),
        collector_words: (u32, u32),
        released: Vec<u32>,
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    #[test]
    fn hkp_first_person_gun_calc_velocity_to_target() {
        Diff::new(entry!(
            0x00e4_63d0,
            hkpfirstpersongun_geometry::hkp_first_person_gun_calc_velocity_to_target(
                Ptr, Ptr, Ptr, f32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (target, gravity, speed) = (
                [10.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, -10.0, 0.0],
                20.0f32 + case.word(0) as f32 * 0.25,
            );

            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(TIME_FACTOR, -0.5f64);
            let start = e.mem.alloc(0x10);
            let target_at = e.mem.alloc(0x10);
            store_vec(e, target_at, target);
            let gravity_at = e.mem.alloc(0x10);
            store_vec(e, gravity_at, gravity);
            let out = e.mem.alloc(0x10);
            args![start, target_at, gravity_at, speed, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_first_person_gun_sweep_sphere() {
        Diff::new(entry!(0x00e4_64e0, hkpfirstpersongun_geometry::hkp_first_person_gun_sweep_sphere(Ptr, Ptr, f32, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let body = e.mem.alloc(0x40) + 0x20;
        e.mem.set_u8(body + 0x18, 1);
        e.mem.set_u8(body + 0x10, (-0x20i8) as u8);
        let sphere = e.mem.alloc(0x20);
        let _seen = install(
            e,
            sphere,
            Some(([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], body, 0x77)),
        );
        let out = e.mem.alloc(0x30);


        let from = e.mem.alloc(0x10);
        store_vec(e, from, [1.0, 2.0, 3.0, 1.0]);
        let to = e.mem.alloc(0x10);
        store_vec(e, to, [4.0, 5.0, 6.0, 1.0]);
args![0x5000u32, from, 0.25f32 + case.word(0) as f32 * 0.25, to, out].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cd_2d80,0x00c9_2430]).goes_by_address(&[0x00cd_8160])
.run().assert_same();
    }
}
mod hkpgravitygun_movement {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpgravitygun_movement;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const ACTIVATE: u32 = 0x00c9_c1d0;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const BASE_CONSTRUCT: u32 = 0x00e4_6660;

    const BASE_CONSTRUCT_FLAGGED: u32 = 0x00e4_66a0;

    const BASE_DESTRUCT: u32 = 0x00e4_66e0;

    const BLEND: u32 = 0x0103_0ff0;

    const CAST_RAY: u32 = 0x00c9_1f70;

    const DEFAULT_SCORE: u32 = 0x0102_1f44;

    const FOUR_TENTHS: u32 = 0x0102_90c0;

    const GET_MASS: u32 = 0x00c8_6430;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const HUNDRED: u32 = 0x0101_7a40;

    const HUNDREDTH: u32 = 0x0101_6408;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ONE: u32 = 0x0101_2070;

    const ONES: u32 = 0x010e_c7f0;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_BODY_FLOAT: u32 = 0x00ca_88e0;

    const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const STRING_ASSIGN: u32 = 0x00cb_0c10;

    const TENTH: u32 = 0x0101_ffa0;

    const TOLERANCE: u32 = 0x0101_7d00;

    fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
        for word in 0..words {
            let value = e.mem.u32(from.wrapping_add(4 * word));
            e.mem.set_u32(to.wrapping_add(4 * word), value);
        }
    }

    const ALLOCATOR: u32 = 0x00f4_0000;

    type Heard = crate::Observations<(Option<[f32; 4]>, Option<[f32; 4]>)>;

    const LISTENER: u32 = 0x00f6_0000;

    const MOTION: u32 = 0x00f5_0000;

    type Rays = crate::Observations<(Vec<f32>, Vec<u32>)>;

    struct Rig<'a> {
        e: &'a mut Engine,
        _log: Log,
        _vectors: Vectors,
        _heard: Heard,
        _rays: Rays,
        _hit: Rc<Cell<u32>>,
        _mass: Rc<Cell<f64>>,
        motion: u32,
        listener: u32,
        _allocator: u32,
        _router: u32,
    }

    type Vectors = crate::Observations<(u32, u32, [f32; 4])>;

    fn body(r: &mut Rig, position: [f32; 4]) -> u32 {
        let b = r.e.mem.alloc(0x200);
        r.e.mem.set_u32(b + 0xe0, r.motion);
        store_vec(r.e, b + 0x140, position);
        b
    }

    fn gun(r: &mut Rig, held: &[u32]) -> u32 {
        let g = r.e.mem.alloc(0x80);
        r.e.mem.set_f32(g + 0x30, 100.0);
        r.e.mem.set_f32(g + 0x34, 50.0);
        r.e.mem.set_f32(g + 0x38, 10.0);
        r.e.mem.set_f32(g + 0x3c, 20.0);
        r.e.mem.set_u32(g + 0x2c, 10);
        store_vec(r.e, g + 0x40, [2.5, 0.6, 0.0, 0.0]);
        store_vec(r.e, g + 0x50, [0.0, 1.0, 0.0, 0.0]);
        let array = r.e.mem.alloc(0x40);
        for (index, body) in held.iter().enumerate() {
            r.e.mem.set_u32(array + 4 * index as u32, *body);
        }
        r.e.mem.set_u32(g + 0x20, array);
        r.e.mem.set_u32(g + 0x24, held.len() as u32);
        r.e.mem.set_u32(g + 0x28, 8);
        let listeners = r.e.mem.alloc(8);
        r.e.mem.set_u32(listeners, r.listener);
        r.e.mem.set_u32(listeners + 4, r.listener);
        r.e.mem.set_u32(g + 0x14, listeners);
        r.e.mem.set_u32(g + 0x18, 2);
        g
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

    fn read_vec(e: &Engine, address: u32) -> Option<[f32; 4]> {
        (address != 0).then(|| load_vec(e, address))
    }

    fn transform(r: &mut Rig, direction: [f32; 4], origin: [f32; 4]) -> u32 {
        let t = r.e.mem.alloc(0x40);
        store_vec(r.e, t, direction);
        store_vec(r.e, t + 0x30, origin);
        t
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    fn world(r: &mut Rig, first: &[u32], second: &[u32]) -> u32 {
        let w = r.e.mem.alloc(0x40);
        for (header, bodies) in [(w + 0x28, first), (w + 0x34, second)] {
            if bodies.is_empty() {
                continue;
            }
            let array = r.e.mem.alloc(4 * bodies.len() as u32);
            for (index, body) in bodies.iter().enumerate() {
                r.e.mem.set_u32(array + 4 * index as u32, *body);
            }
            let object = r.e.mem.alloc(0x60);
            r.e.mem.set_u32(object + 0x48, array);
            r.e.mem.set_u32(object + 0x4c, bodies.len() as u32);
            let objects = r.e.mem.alloc(4);
            r.e.mem.set_u32(objects, object);
            r.e.mem.set_u32(header, objects);
            r.e.mem.set_u32(header + 4, 1);
        }
        w
    }

    #[test]
    fn step_targets_move_a_held_body_toward_its_slot() {
        Diff::new(entry!(
            0x00e4_5c90,
            hkpgravitygun_movement::step_targets_move_a_held_body_toward_its_slot(
                Ptr, f32, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c7_f640, 0x00c9_c1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                _log: log,
                _vectors: vectors,
                _heard: heard,
                _rays: rays,
                _hit: hit,
                _mass: mass,
                motion,
                listener,
                _allocator: allocator,
                _router: router,
            };
            let b = body(&mut r, [1.0, 1.0, 1.0, 0.0]);
            let c = body(&mut r, [0.0, 3.0, 0.0, 0.0]);
            store_vec(r.e, c + 0x1b0, [1.0, 1.0, 1.0, 0.0]);
            let player = body(&mut r, [0.0; 4]);
            store_vec(r.e, player + 0x1b0, [10.0, 0.0, 0.0, 0.0]);
            let t = transform(&mut r, [0.0; 4], [0.0; 4]);
            let g = gun(&mut r, &[b, c]);
            args![
                Ptr::<()>::new(g),
                0.5 + case.word(0) as f32 * 0.25,
                Ptr::<()>::new(t),
                Ptr::<()>::new(player)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn release_slot_removes_a_held_body_and_scales_its_float() {
        Diff::new(entry!(0x00e4_5e60, hkpgravitygun_movement::release_slot_removes_a_held_body_and_scales_its_float(Ptr, i32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        for (address, value) in [
            (DEFAULT_SCORE, 0.35f32),
            (TOLERANCE, 0.001),
            (BLEND, 0.8),
            (0x0102_226c, 200.0),
            (0x0101_b268, 50.0),
            (0x0101_6410, 100.0),
            (0x0101_84f4, 2.5),
            (0x0101_8180, 0.6),
            (0x0101_2068, 1.0),
        ] {
            e.mem.set_f32(address, value);
        }
        for (address, value) in [
            (TENTH, 0.1f64),
            (ONE, 1.0),
            (HALF_DOUBLE, 0.5),
            (HUNDRED, 100.0),
            (HUNDREDTH, 0.01),
            (FOUR_TENTHS, 0.4),
        ] {
            e.mem.set_f64(address, value);
        }
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
            let log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));
                copy_words(e, a[2], a[0], 4);
                Ret::default()
            });
        }
        let mass = Rc::new(Cell::new(1.0f64));
        let hit = Rc::new(Cell::new(0u32));
        {
            let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
            e.register_double(GET_MASS, move |_, a| {
                log.borrow_mut().push((GET_MASS, a.to_vec()));
                Ret {
                    st0: mass.get(),
                    ..Ret::default()
                }
            });
        }
        let rays: Rays = Rc::default();
        {
            let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
            e.register_double(CAST_RAY, move |e, a| {
                log.borrow_mut().push((CAST_RAY, a.to_vec()));
                let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                    .iter()
                    .map(|offset| e.mem.u32(a[2] + offset))
                    .collect();
                rays.borrow_mut().push((floats, words));
                e.mem.set_u32(a[2] + 0x60, hit.get());
                Ret::default()
            });
        }
        let vectors: Vectors = Rc::default();
        let motion = e.mem.alloc(0x50);
        for slot in [0x40, 0x44, 0x4c] {
            e.mem.set_u32(motion + slot, MOTION + slot);
        }
        for address in [
            SET_LINEAR_VELOCITY,
            MOTION + 0x40,
            MOTION + 0x44,
            MOTION + 0x4c,
        ] {
            let vectors = Rc::clone(&vectors);
            e.register_double(address, move |e, a| {
                vectors
                    .borrow_mut()
                    .push((address, a[0], load_vec(e, a[1])));
                Ret::default()
            });
        }
        let heard: Heard = Rc::default();
        let listener_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
        {
            let heard = Rc::clone(&heard);
            e.register_double(LISTENER + 0x14, move |e, a| {
                heard
                    .borrow_mut()
                    .push((read_vec(e, a[1]), read_vec(e, a[2])));
                Ret::default()
            });
        }
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, listener_vtable);
        for address in [
            ACTIVATE,
            ADD_REFERENCE,
            RELEASE_REFERENCE,
            SET_BODY_FLOAT,
            BASE_CONSTRUCT,
            BASE_CONSTRUCT_FLAGGED,
            BASE_DESTRUCT,
            STRING_ASSIGN,
        ] {
            log_double(e, &log, address, 0);
        }
        {
            let log = Rc::clone(&log);
            e.register_double(ARRAY_GROW, move |e, a| {
                log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                let (list, old) = (a[1], e.mem.u32(a[1]));
                let size = e.mem.u32(list + 4);
                let block = e.mem.alloc(0x40);
                copy_words(e, old, block, size);
                e.mem.set_u32(list, block);
                e.mem.set_u32(list + 8, 0x10);
                Ret::default()
            });
        }
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        {
            let log = Rc::clone(&log);
            e.register_double(MEMORY_ROUTER, move |_, a| {
                log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                Ret {
                    eax: router,
                    ..Ret::default()
                }
            });
        }
        let mut r = Rig { e, _log: log,
            _vectors: vectors,
            _heard: heard,
            _rays: rays,
            _hit: hit,
            _mass: mass,
            motion,
            listener,
            _allocator: allocator,
            _router: router,
        };
        let (a, b, c) = (
            body(&mut r, [0.0; 4]),
            body(&mut r, [0.0; 4]),
            body(&mut r, [0.0; 4]),
        );
        r.e.mem.set_f32(b + 0x1ac, 3.0 + case.word(0) as f32 * 0.25);
        let g = gun(&mut r, &[a, b, c]);
args![Ptr::<()>::new(g), 1].to_vec()
}).goes_by_address(&[0x00ca_88e0])
.run().assert_same();
    }

    #[test]
    fn gravity_gun_push() {
        Diff::new(entry!(
            0x00e4_5ee0,
            hkpgravitygun_movement::gravity_gun_push(Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e4_5e60, 0x0056_16d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                _log: log,
                _vectors: vectors,
                _heard: heard,
                _rays: rays,
                _hit: hit,
                _mass: mass,
                motion,
                listener,
                _allocator: allocator,
                _router: router,
            };
            let a = body(&mut r, [0.0; 4]);
            let player = body(&mut r, [0.0; 4]);
            store_vec(r.e, player + 0x1b0, [1.0, 2.0, 3.0, 0.0]);
            let t = transform(
                &mut r,
                [2.0, 3.0, 4.0 + case.word(0) as f32 * 0.25, 0.0],
                [0.0; 4],
            );
            let g = gun(&mut r, &[a]);
            let w = world(&mut r, &[], &[]);
            let (gun_ptr, t_ptr) = (Ptr::<()>::new(g), Ptr::<()>::new(t));
            args![gun_ptr, t_ptr, Ptr::<()>::new(player), Ptr::<()>::new(w)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reset() {
        Diff::new(entry!(0x00e4_5fc0, hkpgravitygun_movement::reset(Ptr, u32)))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                for (address, value) in [
                    (DEFAULT_SCORE, 0.35f32),
                    (TOLERANCE, 0.001),
                    (BLEND, 0.8),
                    (0x0102_226c, 200.0),
                    (0x0101_b268, 50.0),
                    (0x0101_6410, 100.0),
                    (0x0101_84f4, 2.5),
                    (0x0101_8180, 0.6),
                    (0x0101_2068, 1.0),
                ] {
                    e.mem.set_f32(address, value);
                }
                for (address, value) in [
                    (TENTH, 0.1f64),
                    (ONE, 1.0),
                    (HALF_DOUBLE, 0.5),
                    (HUNDRED, 100.0),
                    (HUNDREDTH, 0.01),
                    (FOUR_TENTHS, 0.4),
                ] {
                    e.mem.set_f64(address, value);
                }
                for lane in 0..4 {
                    e.mem
                        .set_f32(ONES + 4 * lane, 1.0 + case.word(0) as f32 * 0.25);
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |e, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        copy_words(e, a[2], a[0], 4);
                        Ret::default()
                    });
                }
                let mass = Rc::new(Cell::new(1.0f64));
                let hit = Rc::new(Cell::new(0u32));
                {
                    let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                    e.register_double(GET_MASS, move |_, a| {
                        log.borrow_mut().push((GET_MASS, a.to_vec()));
                        Ret {
                            st0: mass.get(),
                            ..Ret::default()
                        }
                    });
                }
                let rays: Rays = Rc::default();
                {
                    let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                    e.register_double(CAST_RAY, move |e, a| {
                        log.borrow_mut().push((CAST_RAY, a.to_vec()));
                        let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                        let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                            .iter()
                            .map(|offset| e.mem.u32(a[2] + offset))
                            .collect();
                        rays.borrow_mut().push((floats, words));
                        e.mem.set_u32(a[2] + 0x60, hit.get());
                        Ret::default()
                    });
                }
                let vectors: Vectors = Rc::default();
                let motion = e.mem.alloc(0x50);
                for slot in [0x40, 0x44, 0x4c] {
                    e.mem.set_u32(motion + slot, MOTION + slot);
                }
                for address in [
                    SET_LINEAR_VELOCITY,
                    MOTION + 0x40,
                    MOTION + 0x44,
                    MOTION + 0x4c,
                ] {
                    let vectors = Rc::clone(&vectors);
                    e.register_double(address, move |e, a| {
                        vectors
                            .borrow_mut()
                            .push((address, a[0], load_vec(e, a[1])));
                        Ret::default()
                    });
                }
                let heard: Heard = Rc::default();
                let listener_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
                {
                    let heard = Rc::clone(&heard);
                    e.register_double(LISTENER + 0x14, move |e, a| {
                        heard
                            .borrow_mut()
                            .push((read_vec(e, a[1]), read_vec(e, a[2])));
                        Ret::default()
                    });
                }
                let listener = e.mem.alloc(8);
                e.mem.set_u32(listener, listener_vtable);
                for address in [
                    ACTIVATE,
                    ADD_REFERENCE,
                    RELEASE_REFERENCE,
                    SET_BODY_FLOAT,
                    BASE_CONSTRUCT,
                    BASE_CONSTRUCT_FLAGGED,
                    BASE_DESTRUCT,
                    STRING_ASSIGN,
                ] {
                    log_double(e, &log, address, 0);
                }
                {
                    let log = Rc::clone(&log);
                    e.register_double(ARRAY_GROW, move |e, a| {
                        log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                        let (list, old) = (a[1], e.mem.u32(a[1]));
                        let size = e.mem.u32(list + 4);
                        let block = e.mem.alloc(0x40);
                        copy_words(e, old, block, size);
                        e.mem.set_u32(list, block);
                        e.mem.set_u32(list + 8, 0x10);
                        Ret::default()
                    });
                }
                let allocator = logging_object(e, &log, ALLOCATOR);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                {
                    let log = Rc::clone(&log);
                    e.register_double(MEMORY_ROUTER, move |_, a| {
                        log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                        Ret {
                            eax: router,
                            ..Ret::default()
                        }
                    });
                }
                let mut r = Rig {
                    e,
                    _log: log,
                    _vectors: vectors,
                    _heard: heard,
                    _rays: rays,
                    _hit: hit,
                    _mass: mass,
                    motion,
                    listener,
                    _allocator: allocator,
                    _router: router,
                };
                let (a, b) = (body(&mut r, [0.0; 4]), body(&mut r, [0.0; 4]));
                let g = gun(&mut r, &[a, b]);
                args![Ptr::<()>::new(g), 0].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn gravity_gun_pull() {
        Diff::new(entry!(
            0x00e4_6080,
            hkpgravitygun_movement::gravity_gun_pull(Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e4_5a60, 0x00e4_6000])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            for (address, value) in [
                (DEFAULT_SCORE, 0.35f32),
                (TOLERANCE, 0.001),
                (BLEND, 0.8),
                (0x0102_226c, 200.0),
                (0x0101_b268, 50.0),
                (0x0101_6410, 100.0),
                (0x0101_84f4, 2.5),
                (0x0101_8180, 0.6),
                (0x0101_2068, 1.0),
            ] {
                e.mem.set_f32(address, value);
            }
            for (address, value) in [
                (TENTH, 0.1f64),
                (ONE, 1.0),
                (HALF_DOUBLE, 0.5),
                (HUNDRED, 100.0),
                (HUNDREDTH, 0.01),
                (FOUR_TENTHS, 0.4),
            ] {
                e.mem.set_f64(address, value);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                let log = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    log.borrow_mut().push((address, a.to_vec()));
                    copy_words(e, a[2], a[0], 4);
                    Ret::default()
                });
            }
            let mass = Rc::new(Cell::new(1.0f64));
            let hit = Rc::new(Cell::new(0u32));
            {
                let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                e.register_double(GET_MASS, move |_, a| {
                    log.borrow_mut().push((GET_MASS, a.to_vec()));
                    Ret {
                        st0: mass.get(),
                        ..Ret::default()
                    }
                });
            }
            let rays: Rays = Rc::default();
            {
                let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                e.register_double(CAST_RAY, move |e, a| {
                    log.borrow_mut().push((CAST_RAY, a.to_vec()));
                    let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                    let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                        .iter()
                        .map(|offset| e.mem.u32(a[2] + offset))
                        .collect();
                    rays.borrow_mut().push((floats, words));
                    e.mem.set_u32(a[2] + 0x60, hit.get());
                    Ret::default()
                });
            }
            let vectors: Vectors = Rc::default();
            let motion = e.mem.alloc(0x50);
            for slot in [0x40, 0x44, 0x4c] {
                e.mem.set_u32(motion + slot, MOTION + slot);
            }
            for address in [
                SET_LINEAR_VELOCITY,
                MOTION + 0x40,
                MOTION + 0x44,
                MOTION + 0x4c,
            ] {
                let vectors = Rc::clone(&vectors);
                e.register_double(address, move |e, a| {
                    vectors
                        .borrow_mut()
                        .push((address, a[0], load_vec(e, a[1])));
                    Ret::default()
                });
            }
            let heard: Heard = Rc::default();
            let listener_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
            {
                let heard = Rc::clone(&heard);
                e.register_double(LISTENER + 0x14, move |e, a| {
                    heard
                        .borrow_mut()
                        .push((read_vec(e, a[1]), read_vec(e, a[2])));
                    Ret::default()
                });
            }
            let listener = e.mem.alloc(8);
            e.mem.set_u32(listener, listener_vtable);
            for address in [
                ACTIVATE,
                ADD_REFERENCE,
                RELEASE_REFERENCE,
                SET_BODY_FLOAT,
                BASE_CONSTRUCT,
                BASE_CONSTRUCT_FLAGGED,
                BASE_DESTRUCT,
                STRING_ASSIGN,
            ] {
                log_double(e, &log, address, 0);
            }
            {
                let log = Rc::clone(&log);
                e.register_double(ARRAY_GROW, move |e, a| {
                    log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                    let (list, old) = (a[1], e.mem.u32(a[1]));
                    let size = e.mem.u32(list + 4);
                    let block = e.mem.alloc(0x40);
                    copy_words(e, old, block, size);
                    e.mem.set_u32(list, block);
                    e.mem.set_u32(list + 8, 0x10);
                    Ret::default()
                });
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            {
                let log = Rc::clone(&log);
                e.register_double(MEMORY_ROUTER, move |_, a| {
                    log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                    Ret {
                        eax: router,
                        ..Ret::default()
                    }
                });
            }
            let mut r = Rig {
                e,
                _log: log,
                _vectors: vectors,
                _heard: heard,
                _rays: rays,
                _hit: hit,
                _mass: mass,
                motion,
                listener,
                _allocator: allocator,
                _router: router,
            };
            let b = body(&mut r, [1.0, 0.5, 0.0, 0.0]);
            let player = body(&mut r, [9.0; 4]);
            let t = transform(&mut r, [2.0, 3.0, 4.0, 0.0], [0.0; 4]);
            let g = gun(&mut r, &[]);
            let w = world(&mut r, &[b], &[]);
            let (t_ptr, p_ptr, w_ptr) =
                (Ptr::<()>::new(t), Ptr::<()>::new(player), Ptr::<()>::new(w));
            r.e.mem.set_f32(b + 0x1ac, 0.5 + case.word(0) as f32 * 0.25);
            args![Ptr::<()>::new(g), t_ptr, p_ptr, w_ptr].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gravity_gun() {
        Diff::new(entry!(0x00e4_6260, hkpgravitygun_movement::hkp_gravity_gun(Ptr) -> Ptr))
            .goes_by_address(&[0x00e4_6660])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);

                let log = new_log();
                for (address, value) in [
                    (DEFAULT_SCORE, 0.35f32),
                    (TOLERANCE, 0.001),
                    (BLEND, 0.8),
                    (0x0102_226c, 200.0),
                    (0x0101_b268, 50.0),
                    (0x0101_6410, 100.0),
                    (0x0101_84f4, 2.5),
                    (0x0101_8180, 0.6),
                    (0x0101_2068, 1.0),
                ] {
                    e.mem.set_f32(address, value);
                }
                for (address, value) in [
                    (TENTH, 0.1f64),
                    (ONE, 1.0),
                    (HALF_DOUBLE, 0.5),
                    (HUNDRED, 100.0),
                    (HUNDREDTH, 0.01),
                    (FOUR_TENTHS, 0.4),
                ] {
                    e.mem.set_f64(address, value);
                }
                for lane in 0..4 {
                    e.mem
                        .set_f32(ONES + 4 * lane, 1.0 + case.word(0) as f32 * 0.25);
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                for address in [SET_TRANSFORMED_POS, SET_TRANSFORMED_INVERSE_POS] {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |e, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        copy_words(e, a[2], a[0], 4);
                        Ret::default()
                    });
                }
                let mass = Rc::new(Cell::new(1.0f64));
                let hit = Rc::new(Cell::new(0u32));
                {
                    let (log, mass) = (Rc::clone(&log), Rc::clone(&mass));
                    e.register_double(GET_MASS, move |_, a| {
                        log.borrow_mut().push((GET_MASS, a.to_vec()));
                        Ret {
                            st0: mass.get(),
                            ..Ret::default()
                        }
                    });
                }
                let rays: Rays = Rc::default();
                {
                    let (log, rays, hit) = (Rc::clone(&log), Rc::clone(&rays), Rc::clone(&hit));
                    e.register_double(CAST_RAY, move |e, a| {
                        log.borrow_mut().push((CAST_RAY, a.to_vec()));
                        let floats = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                        let words = [0u32, 4, 0x20, 0x24, 0x30, 0x50]
                            .iter()
                            .map(|offset| e.mem.u32(a[2] + offset))
                            .collect();
                        rays.borrow_mut().push((floats, words));
                        e.mem.set_u32(a[2] + 0x60, hit.get());
                        Ret::default()
                    });
                }
                let vectors: Vectors = Rc::default();
                let motion = e.mem.alloc(0x50);
                for slot in [0x40, 0x44, 0x4c] {
                    e.mem.set_u32(motion + slot, MOTION + slot);
                }
                for address in [
                    SET_LINEAR_VELOCITY,
                    MOTION + 0x40,
                    MOTION + 0x44,
                    MOTION + 0x4c,
                ] {
                    let vectors = Rc::clone(&vectors);
                    e.register_double(address, move |e, a| {
                        vectors
                            .borrow_mut()
                            .push((address, a[0], load_vec(e, a[1])));
                        Ret::default()
                    });
                }
                let heard: Heard = Rc::default();
                let listener_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(listener_vtable + 0x14, LISTENER + 0x14);
                {
                    let heard = Rc::clone(&heard);
                    e.register_double(LISTENER + 0x14, move |e, a| {
                        heard
                            .borrow_mut()
                            .push((read_vec(e, a[1]), read_vec(e, a[2])));
                        Ret::default()
                    });
                }
                let listener = e.mem.alloc(8);
                e.mem.set_u32(listener, listener_vtable);
                for address in [
                    ACTIVATE,
                    ADD_REFERENCE,
                    RELEASE_REFERENCE,
                    SET_BODY_FLOAT,
                    BASE_CONSTRUCT,
                    BASE_CONSTRUCT_FLAGGED,
                    BASE_DESTRUCT,
                    STRING_ASSIGN,
                ] {
                    log_double(e, &log, address, 0);
                }
                {
                    let log = Rc::clone(&log);
                    e.register_double(ARRAY_GROW, move |e, a| {
                        log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                        let (list, old) = (a[1], e.mem.u32(a[1]));
                        let size = e.mem.u32(list + 4);
                        let block = e.mem.alloc(0x40);
                        copy_words(e, old, block, size);
                        e.mem.set_u32(list, block);
                        e.mem.set_u32(list + 8, 0x10);
                        Ret::default()
                    });
                }
                let allocator = logging_object(e, &log, ALLOCATOR);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                {
                    let log = Rc::clone(&log);
                    e.register_double(MEMORY_ROUTER, move |_, a| {
                        log.borrow_mut().push((MEMORY_ROUTER, a.to_vec()));
                        Ret {
                            eax: router,
                            ..Ret::default()
                        }
                    });
                }
                let r = Rig {
                    e,
                    _log: log,
                    _vectors: vectors,
                    _heard: heard,
                    _rays: rays,
                    _hit: hit,
                    _mass: mass,
                    motion,
                    listener,
                    _allocator: allocator,
                    _router: router,
                };
                let t = r.e.mem.alloc(0x80);
                r.e.mem.set_u32(0x0102_226c, 0x7f80_0001);
                args![Ptr::<()>::new(t)].to_vec()
            })
            .goes_by_address(&[0x00cb_0c10])
            .run()
            .assert_same();
    }
}
mod hkpextendedmeshshape_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpextendedmeshshape_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;

    const EMPTY_BOX_FILL: u32 = 0x0104_da48;

    const HALF_FACTORS: u32 = 0x010c_71d0;

    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    const INITIAL_HALF_EXTENTS: u32 = 0x0104_e148;

    const INITIAL_SCALING: u32 = 0x0101_2068;

    const LANE_MASK: u32 = 0x010c_4c10;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TOLERANCE: u32 = 0x0101_7d00;

    const TRIANGLE_RADIUS: u32 = 0x011b_153c;

    fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type CallLog = crate::Observations<(u32, Vec<u32>)>;

    const ARRAY_UTIL_RESERVE: u32 = 0x00c9_08c0;

    const MATRIX_IS_APPROXIMATELY_EQUAL: u32 = 0x00cd_4e00;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUATERNION_SET: u32 = 0x00cb_26e0;

    const REFERENCED_OBJECT_ADD: u32 = 0x00c9_0510;

    const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;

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

    fn reserve_double(e: &mut Engine, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(ARRAY_UTIL_RESERVE, move |e, a| {
            log.borrow_mut().push((ARRAY_UTIL_RESERVE, a.to_vec()));
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            let block = e.mem.alloc(capacity * element);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }

    fn router(e: &mut Engine, log: &CallLog) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOC_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SIZED_ALLOC_DOUBLE, move |e, a| {
            let wanted = e.mem.u32(a[1]);
            sink.borrow_mut().push((SIZED_ALLOC_DOUBLE, vec![wanted]));
            e.mem.set_u32(a[1], wanted + 4);
            Ret {
                eax: e.mem.alloc(wanted + 4),
                ..Ret::default()
            }
        });
        record(e, log, FREE_DOUBLE, 0);
        allocator
    }

    fn shape_list(e: &mut Engine, children: &[u32]) -> u32 {
        let list = e.mem.alloc(4 * children.len() as u32 + 4);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *child);
        }
        list
    }

    const FREE_DOUBLE: u32 = 0x0900_0510;

    const SIZED_ALLOC_DOUBLE: u32 = 0x0900_0500;

    #[test]
    fn shapes_subpart_construct() {
        Diff::new(entry!(0x00d5_6660, hkpextendedmeshshape_query::shapes_subpart_construct(Ptr, u32, i32, u32) -> Ptr)).goes_by_address(&[0x00cb_26e0,0x00c8_5750,0x00c9_08c0,0x00cd_4e00]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
        e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
        for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
            e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
        }

        e.mem.set_f32(EMPTY_BOX_FILL, 1.0e30);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(HALF_FACTORS + 4 * lane, 0.5);
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_f32(TOLERANCE, 0.001);
        store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(INITIAL_SCALING, 1.0);
        e.mem.set_f32(INITIAL_HALF_EXTENTS, 0.25);

        let log = new_log();
        router(e, &log);
        reserve_double(e, &log);
        record(e, &log, QUATERNION_SET, 0);
        record(e, &log, REFERENCED_OBJECT_ADD, 0);
        record(e, &log, REFERENCED_OBJECT_RELEASE, 0);
        let child = e.mem.alloc(0x10);
        let shapes = shape_list(e, &[child]);
        let transform = e.mem.alloc(0x40);
        store_vec(e, transform + 0x30, [0.0, 0.0, 2.0, 5.0 + case.word(0) as f32 * 0.25]);
        let (is_identity, _expected) = [(1u8, 0x3f00_0001u32), (0, 0x3f00_0003)][0];
            e.register_double(MATRIX_IS_APPROXIMATELY_EQUAL, move |e, a| {



                e.mem.set_u8(a[1], is_identity);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let this = e.mem.alloc(0x40);
args![this, shapes, 1i32, transform].to_vec()
}).run().assert_same();
    }
}
mod hkpfirstpersongun_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpfirstpersongun_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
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

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_DESTRUCTOR: u32 = 0x00cb_0c00;

    #[test]
    fn hkp_first_person_gun_destructor() {
        Diff::new(entry!(
            0x00e4_66e0,
            hkpfirstpersongun_scene::hkp_first_person_gun_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_0c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let allocator = logging_object(e, &log, 0x0900_0000);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            log_double(e, &log, REMOVE_REFERENCE, 0);
            log_double(e, &log, STRING_DESTRUCTOR, 0);
            let this = e.mem.alloc(0x30);
            let listeners = e.mem.alloc(8);
            e.mem.set_u32(listeners, 0xa1);
            e.mem.set_u32(listeners + 4, 0xa2);
            e.mem.set_u32(this + 0x14, listeners);
            e.mem.set_u32(this + 0x18, 2 - case.word(0));
            e.mem.set_u32(this + 0x1c, 3);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgenericconstraintdata_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpgenericconstraintdata_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_6248;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MINUS_PI: u32 = 0x0101_ff58;

    const ONE: u32 = 0x0101_2070;

    const PI: u32 = 0x0101_ff40;

    const RELEASE_OBJECT: u32 = 0x00c9_05b0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TABLE_A: u32 = 0x011b_5a90;

    const TWO_PI: u32 = 0x0101_ff48;

    fn new_log() -> Log {
        Rc::default()
    }

    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }

    fn router(e: &mut Engine) -> Log {
        let log = new_log();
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
        watch(e, &log, FREE_DOUBLE, 0);
        log
    }

    fn watch(e: &mut Engine, log: &Log, address: u32, words: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let block = (0..words).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            log.borrow_mut().push(Call {
                _address: address,
                _args: a.to_vec(),
                _block: block,
            });
            Ret::default()
        });
    }

    struct Call {
        _address: u32,
        _args: Vec<u32>,
        _block: Vec<u32>,
    }

    const FREE_DOUBLE: u32 = 0x0900_0031;

    type Log = Rc<RefCell<Vec<Call>>>;

    #[test]
    fn releases_the_objects_and_empties_the_member() {
        Diff::new(entry!(
            0x00d5_0c50,
            hkpgenericconstraintdata_service::releases_the_objects_and_empties_the_member(Ptr)
        ))
        .goes_by_address(&[0x00d5_1620])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let _frees = router(e);
            let log = new_log();
            watch(e, &log, RELEASE_OBJECT, 0);
            let this = e.mem.alloc(0x60);
            let list = e.mem.alloc(8);
            put_words(e, list, &[0xa1, 0xa2]);

            put_words(e, this + 0x4c, &[list, 2 - case.word(0), 0x8000_0002]);
            put_words(e, this + 0x18 + 0x1c, &[0x3000, 1, 2]);

            e.mem.set_u32(this + 0x30, 0x8000_0000);
            e.mem.set_u32(this + 0x48, 0x8000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgenericconstraintdata_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::extended_mesh_and_constraints::hkpgenericconstraintdata_state;
    use engine_typed::havok::HAVOK;
    const EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_6248;

    const MINUS_PI: u32 = 0x0101_ff58;

    const ONE: u32 = 0x0101_2070;

    const PI: u32 = 0x0101_ff40;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TABLE_A: u32 = 0x011b_5a90;

    const TWO_PI: u32 = 0x0101_ff48;

    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }

    #[test]
    fn copies_vectors_into_the_slots_from_start() {
        Diff::new(entry!(
            0x00d5_0570,
            hkpgenericconstraintdata_state::copies_vectors_into_the_slots_from_start(
                Ptr, i32, i32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let this = e.mem.alloc(0x60);
            let array = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x28, array);
            let source = e.mem.alloc(0x40);
            put_words(e, source, &(1..=8).collect::<Vec<u32>>());
            args![this, 1i32, 2i32 - case.word(0) as i32, source].to_vec()
        })
        .run()
        .assert_same();
    }
}
