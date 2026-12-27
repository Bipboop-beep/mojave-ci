//! Differential fixtures for collision detection, contacts and shape queries.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
trait FloatDiff {
    fn havok_float(self) -> Self;
}
impl FloatDiff for engine_core::typed::diff::Diff {
    fn havok_float(self) -> Self {
        self.family(&engine_typed::havok::HAVOK)
            .control_words(ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .max_calls(2000)
    }
}

mod hkpheightfieldagent_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpheightfieldagent_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const AGENT: u32 = 0x0970_0000;

    const ALLOCATOR: u32 = 0x0950_0000;

    const COLLECTOR: u32 = 0x0920_0000;

    const MANAGER: u32 = 0x0930_0000;

    const MOVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];

    const ROWS_A: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];

    const ROWS_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];

    type Requests = Rc<RefCell<Vec<Vec<u32>>>>;

    const SHAPE_A: u32 = 0x0900_0000;

    const SHAPE_B: u32 = 0x0910_0000;

    const SPHERES: [Vec4; 3] = [
        [1.0, 2.0, 3.0, 0.5],
        [4.0, 5.0, 6.0, 0.25],
        [7.0, 8.0, 9.0, 0.125],
    ];

    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        body_a: u32,
        body_b: u32,
        input: u32,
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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const CAST_COLLECTOR: u32 = 0x0940_0000;

    fn capture(e: &mut Engine, address: u32, eax: u32, blocks: &'static [(usize, u32)]) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let words = blocks
                .iter()
                .map(|&(index, len)| (0..len / 4).map(|n| e.mem.u32(a[index] + 4 * n)).collect())
                .collect();
            sink.borrow_mut().push((a.to_vec(), words));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }

    type Seen = crate::Observations<(Vec<u32>, Vec<Vec<u32>>)>;

    #[test]
    fn hkp_height_field_agent_cleanup() {
        Diff::new(entry!(
            0x00d3_1770,
            hkpheightfieldagent_agent::hkp_height_field_agent_cleanup(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let distances: &[f32] = &[];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
            };
            let this = logging_object(s.e, &s.log, AGENT);
            let manager = logging_object(s.e, &s.log, MANAGER);
            let ids = s.e.mem.alloc(8);
            for (n, id) in [5u16, 0xffff, 7].into_iter().enumerate() {
                s.e.mem.set_u16(ids + 2 * n as u32, id);
            }
            s.e.mem.set_u32(this + 8, manager);
            s.e.mem.set_u32(this + 0xc, ids);
            s.e.mem.set_u32(this + 0x10, 3);
            args![this, 0x55u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_height_field_ray_forwarding_collector_add_ray_hit() {
        Diff::new(entry!(
            0x00d3_2270,
            hkpheightfieldagent_agent::hk_height_field_ray_forwarding_collector_add_ray_hit(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let distances: &[f32] = &[];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
            };
            let cast = logging_object(s.e, &s.log, CAST_COLLECTOR);
            let _contacts = capture(s.e, CAST_COLLECTOR + 4, 0, &[(1, 0x28)]);
            let this = s.e.mem.alloc(0x50);
            store_vec(s.e, this + 0x10, [1.0, 2.0, 3.0, 0.0]);
            s.e.mem.set_f32(this + 0x20, 0.5);
            store_vec(s.e, this + 0x30, [10.0, 20.0, 30.0, 0.0]);
            s.e.mem.set_u32(this + 0x40, s.body_a);
            s.e.mem.set_u32(this + 0x44, cast);
            let hit = s.e.mem.alloc(0x20);
            store_vec(s.e, hit, [1.0, 0.0, 0.0, 0.0]);
            s.e.mem.set_f32(hit + 0x10, 0.5);

            s.e.mem.set_f32(this + 4, 1.0);
            s.e.mem.set_f32(cast + 4, 0.75 + case.word(0) as f32);
            args![this, s.body_b, hit].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_height_field_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_24e0,
            hkpheightfieldagent_agent::hkp_height_field_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let distances: &[f32] = &[0.5 + case.word(0) as f32];

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                e,
                log,
                body_a: bodies[0],
                body_b: bodies[1],
                input,
            };
            let manager = logging_object(s.e, &s.log, MANAGER);
            capture(s.e, MANAGER + 0xc, 0xffff, &[]);
            let this = s.e.mem.alloc(0x20);
            let ids = s.e.mem.alloc(8);
            s.e.mem.set_u16(ids, 0xffff);
            s.e.mem.set_u32(this + 8, manager);
            s.e.mem.set_u32(this + 0xc, ids);
            s.e.mem.set_u32(this + 0x10, 1);
            let area = s.e.mem.alloc(0x100);
            let output = s.e.mem.alloc(0x10);
            s.e.mem.set_u32(output, area);
            args![this, s.body_a, s.body_b, s.input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgsk_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgsk_callback;
    use engine_typed::havok::HAVOK;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_HIT_RECORD: u32 = 0x009c_1aa0;

    const EDGE_TOLERANCE: u32 = 0x0101_6978;

    const HALF: u32 = 0x0101_6248;

    const LINEAR_CAST_BOUND_LIMIT: u32 = 0x010d_51a8;

    const LINEAR_CAST_STALL_LIMIT: u32 = 0x0109_cc78;

    const LINEAR_CAST_START_DISTANCE: u32 = 0x010d_51b0;

    const MINUS_ONE: u32 = 0x0101_2054;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn ld(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    const ORIGIN: Vec4 = [0.0; 4];

    const SPHERE_CENTRE: Vec4 = [10.0, 0.0, 0.0, 0.0];

    fn copy_double(e: &mut Engine) -> Copies {
        let log: Copies = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(COPY_HIT_RECORD, move |e, a| {
            sink.borrow_mut()
                .push((a[0], a[1], e.mem.f32(a[1] + 0x10), e.mem.u32(a[1] + 0x4c)));
            Ret::default()
        });
        log
    }

    fn make_ray(e: &mut Engine, start: Vec4, end: Vec4) -> u32 {
        let at = e.mem.alloc(0x20);
        st(e, at, start);
        st(e, at + 0x10, end);
        at
    }

    fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(MONITOR_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + room);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }

    fn record(e: &mut Engine, fraction: f32) -> u32 {
        let at = e.mem.alloc(0x60);
        st(e, at, SENTINEL);
        e.mem.set_f32(at + 0x10, fraction);
        at
    }

    fn sphere(e: &mut Engine, radius: f32, supports: &[Vec4]) -> (u32, Directions) {
        shape(e, 1, radius, SPHERE_CENTRE, supports)
    }

    type Copies = Rc<RefCell<Vec<(u32, u32, f32, u32)>>>;

    type Directions = Rc<RefCell<Vec<Vec4>>>;

    const SENTINEL: Vec4 = [9.0; 4];

    fn shape(
        e: &mut Engine,
        tag: u32,
        radius: f32,
        first: Vec4,
        supports: &[Vec4],
    ) -> (u32, Directions) {
        let table = e.mem.alloc(0x40);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        e.mem.set_f32(object + 0x10, radius);
        let ids_code = 0x00ee_0000 + tag * 0x10;
        let support_code = ids_code + 4;
        e.mem.set_u32(table + 0x3c, ids_code);
        e.mem.set_u32(table + 0x38, support_code);
        e.register_double(ids_code, move |e, a| {
            st(e, a[3], first);
            Ret::default()
        });
        let directions: Directions = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&directions);
        let supports = supports.to_vec();
        let next = Cell::new(0usize);
        e.register_double(support_code, move |e, a| {
            sink.borrow_mut().push(ld(e, a[1]));
            let at = next.get().min(supports.len() - 1);
            next.set(next.get() + 1);
            st(e, a[2], supports[at]);
            Ret::default()
        });
        (object, directions)
    }

    #[test]
    fn hkp_gsk_cast_ray() {
        Diff::new(
            entry!(0x00da_ac40, hkpgsk_callback::hkp_gsk_cast_ray(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for i in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            }
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f64(EDGE_TOLERANCE, 0.001);
            e.mem.set_f64(LINEAR_CAST_BOUND_LIMIT, 1e14);
            e.mem.set_f32(LINEAR_CAST_START_DISTANCE, 1e7);
            e.mem.set_f64(LINEAR_CAST_STALL_LIMIT, 1e-10);

            monitor(e, 0);
            copy_double(e);
            let (shape_a, _) = sphere(e, 1.0, &[SPHERE_CENTRE]);
            let ray = make_ray(e, ORIGIN, [20.0, 0.0, 0.0, 0.0]);
            let hit = record(e, 1.0 + case.word(0) as f32);
            let this = e.mem.alloc(0x200);
            let found = e.mem.alloc(4);
            args![this, found, shape_a, ray, hit].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgskmanifoldutil_contact_features {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskmanifoldutil_contact_features;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkgsk_manifold_remove_point() {
        Diff::new(entry!(
            0x00da_e220,
            hkpgskmanifoldutil_contact_features::hkgsk_manifold_remove_point(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let manifold = e.mem.alloc(128);
            e.mem.set_u8(manifold, 2);
            e.mem.set_u8(manifold + 1, 2);
            e.mem.set_u8(manifold + 2, 1);
            e.mem.set_u8(manifold + 4, 1);
            e.mem.set_u8(manifold + 5, 1);
            e.mem.set_u8(manifold + 8, 16);
            e.mem.set_u8(manifold + 9, 48);
            e.mem.set_u16(manifold + 14, 11);
            e.mem.set_u16(manifold + 18, 33 + case.word(0) as u16);
            args![manifold].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgskagentutil_contact_queries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskagentutil_contact_queries;
    #[test]
    fn hkgsk_agent_util_process_collision_no_tim() {
        Diff::new(entry!(
            0x00db_4180,
            hkpgskagentutil_contact_queries::hkgsk_agent_util_process_collision_no_tim(
                Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let a = e.mem.alloc(32);
            let b = e.mem.alloc(32);
            let input = e.mem.alloc(128);
            let out = e.mem.alloc(0x3100);
            let vt = e.mem.alloc(128);
            let motion = e.mem.alloc(0x100);
            for i in 0..4 {
                e.mem.set_f32(motion + 20 * i, 1.0);
            }
            let enter_block = case.word(0) == 2;
            let shape_a = e.mem.alloc(64);
            let shape_b = e.mem.alloc(64);
            for shape in [shape_a, shape_b] {
                e.mem.set_u32(shape, vt);
                e.mem.set_u32(shape + 0xc, 1);
            }
            e.mem
                .set_f32(shape_a + 16, if enter_block { 1.0 } else { 0.125 });
            e.mem.set_f32(
                shape_b + 16,
                if enter_block {
                    f32::from_bits(0x3380_0000)
                } else {
                    0.125
                },
            );
            e.mem.set_u32(a, shape_a);
            e.mem.set_u32(a + 8, motion);
            e.mem.set_u32(b, shape_b);
            e.mem.set_u32(b + 8, motion);
            e.mem.set_f32(
                input + 8,
                if enter_block {
                    f32::from_bits(0x3380_0000)
                } else {
                    0.5
                },
            );
            let limits = e.mem.alloc(16);
            e.mem.set_u32(input + 0x60, limits);
            e.mem.set_u32(out, out + 0x100);
            e.mem.set_u32(out + 0x3080, 0);
            let collision = e.mem.alloc(128);
            let contact = e.mem.alloc(64);
            let simplex = e.mem.alloc(64);
            let manifold = e.mem.alloc(128);
            let closest = e.mem.alloc(64);
            e.mem.set_u32(collision, a);
            e.mem.set_u32(collision + 4, b);
            e.mem.set_u32(collision + 12, input);
            e.mem.set_u8(contact + 11, 0x1f);
            e.mem.set_u8(manifold, 1);
            e.mem.set_u8(manifold + 1, 1);
            e.mem.set_u8(manifold + 2, 1);
            e.mem.set_u32(vt + 0x3c, 0x0200_003c);
            e.register_double(0x0200_003c, |_, _| Ret::default());
            e.register_double(0x00da_bca0, move |e, a| {
                if enter_block {
                    e.mem.set_f32(a[2] + 0xc, 0.25);
                    e.mem.set_u32(a[2], 0x3e99_999a);
                    Ret {
                        eax: 0,
                        ..Ret::default()
                    }
                } else {
                    Ret {
                        eax: 1,
                        ..Ret::default()
                    }
                }
            });
            e.register_double(0x00da_d640, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00da_d4d0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00da_e3a0, |e, a| {
                let stored = e.mem.u32(a[1] + 0x11c);
                e.mem.set_u32(a[3] + 0x40, stored);
                Ret::default()
            });

            args![
                collision,
                case.word(0),
                contact,
                simplex,
                manifold,
                closest,
                out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgskbaseagent_contact_queries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskbaseagent_contact_queries;
    #[test]
    fn hkp_gsk_base_agent_get_closest_point() {
        Diff::new(entry!(
            0x00da_c7f0,
            hkpgskbaseagent_contact_queries::hkp_gsk_base_agent_get_closest_point(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let a = e.mem.alloc(32);
            let b = e.mem.alloc(32);
            let input = e.mem.alloc(128);

            let out = e.mem.alloc(0x3100);
            let vt = e.mem.alloc(128);
            let motion = e.mem.alloc(0x100);
            for i in 0..4 {
                e.mem.set_f32(motion + 20 * i, 1.0);
            }
            for body in [a, b] {
                let shape = e.mem.alloc(64);
                e.mem.set_u32(shape, vt);
                e.mem.set_f32(shape + 16, 0.125);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(body + 8, motion);
            }
            // The converted distance is 0.5 and both radii are 0.125.
            e.mem
                .set_f32(input + 8, [0.125, 0.25, 0.5][case.word(0) as usize]);
            let agent = e.mem.alloc(96);
            let found = e.mem.alloc(4);
            e.mem.set_u8(agent + 20, 1);
            e.mem.set_u8(agent + 21, 1);
            e.mem.set_u32(vt + 0x3c, 0x0200_0100);
            e.register_double(0x00da_9880, |e, a| {
                e.mem.set_f32(a[2] + 8, 1.0);
                e.mem.set_f32(a[2] + 0x20, 0.5);
                Ret::default()
            });
            e.register_double(0x0200_0100, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00cb_22f0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00da_ad40, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00da_9790, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![agent, found, a, b, input, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpheightfieldagent_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpheightfieldagent_conversion;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const ALLOCATOR: u32 = 0x0950_0000;

    const COLLECTOR: u32 = 0x0920_0000;

    const MOVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];

    const ROWS_A: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];

    const ROWS_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];

    type Requests = Rc<RefCell<Vec<Vec<u32>>>>;

    const SHAPE_A: u32 = 0x0900_0000;

    const SHAPE_B: u32 = 0x0910_0000;

    const SPHERES: [Vec4; 3] = [
        [1.0, 2.0, 3.0, 0.5],
        [4.0, 5.0, 6.0, 0.25],
        [7.0, 8.0, 9.0, 0.125],
    ];

    struct Scene {
        body_a: u32,
        body_b: u32,
        input: u32,
        collector: u32,
        router: u32,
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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    fn capture(e: &mut Engine, address: u32, eax: u32, blocks: &'static [(usize, u32)]) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let words = blocks
                .iter()
                .map(|&(index, len)| (0..len / 4).map(|n| e.mem.u32(a[index] + 4 * n)).collect())
                .collect();
            sink.borrow_mut().push((a.to_vec(), words));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }

    type Seen = crate::Observations<(Vec<u32>, Vec<Vec<u32>>)>;

    const MANAGER: u32 = 0x0930_0000;

    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    #[test]
    fn hkp_height_field_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_17d0,
            hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_penetrations(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let distances: &[f32] = &[0.5, case.word(0) as f32 - 1.0, -2.0];
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                router,
            };
            args![s.body_a, s.body_b, s.input, s.collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_height_field_agent_static_get_closest_points() {
        const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
        const LOCAL_SPHERES: [Vec4; 3] = [
            [-10.0, 2.5, 3.75, 1.0],
            [4.0, 5.0, 6.0, 0.7],
            [7.125, 8.25, 9.375, 1.0],
        ];
        Diff::new(entry!(
            0x00d3_19e0,
            hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_closest_points(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let eps = f32::from_bits(0x3300_0000);
            let distances: &[f32] = &[eps, 3.0, [-eps, 0.3, 1.0][case.word(0) as usize]];
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in LOCAL_SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                router,
            };
            let _contacts = capture(e, COLLECTOR + 4, 0, &[(1, 0x28)]);
            args![s.body_a, s.body_b, s.input, s.collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_height_field_agent_static_linear_cast() {
        Diff::new(entry!(
            0x00d3_1d30,
            hkpheightfieldagent_conversion::hkp_height_field_agent_static_linear_cast(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let distances: &[f32] = &[5.0, 5.0 + case.word(0) as f32];
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            monitor(e, 0x400);
            let stack = e.mem.alloc(0x1000);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                for (row, value) in MOVE.into_iter().enumerate() {
                    store_vec(e, a[0] + 0x10 * row as u32, value);
                }
                Ret::default()
            });
            let spheres = e.mem.alloc(0x40);
            for (n, sphere) in SPHERES.into_iter().enumerate() {
                store_vec(e, spheres + 0x10 * n as u32, sphere);
            }
            let shape_a = logging_object(e, &log, SHAPE_A);
            log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
            log_double(e, &log, SHAPE_A + 0x30, spheres);
            let shape_b = logging_object(e, &log, SHAPE_B);
            let requests: Requests = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&requests);
            let answers = distances.to_vec();
            e.register_double(SHAPE_B + 0x2c, move |e, a| {
                let request = vec![
                    e.mem.u32(a[1]),
                    e.mem.u32(a[1] + 4),
                    e.mem.u32(a[1] + 8),
                    a[2],
                ];
                sink.borrow_mut().push(request);
                for (n, distance) in answers.iter().enumerate() {
                    store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                }
                Ret::default()
            });
            let collector = logging_object(e, &log, COLLECTOR);
            let mut bodies = [0u32; 2];
            for (body, (shape, rows)) in bodies
                .iter_mut()
                .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
            {
                let motion = e.mem.alloc(0x40);
                for (row, value) in rows.into_iter().enumerate() {
                    store_vec(e, motion + 0x10 * row as u32, value);
                }
                *body = e.mem.alloc(0x10);
                e.mem.set_u32(*body, shape);
                e.mem.set_u32(*body + 8, motion);
            }
            let input = e.mem.alloc(0x100);
            e.mem.set_f32(input + 8, 1.0);
            store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
            e.mem.set_f32(input + 0x60, 3.0);
            let s = Scene {
                body_a: bodies[0],
                body_b: bodies[1],
                input,
                collector,
                router,
            };
            let _casts = capture(e, SHAPE_B + 0x30, 0, &[(1, 0x38), (3, 0x48)]);
            args![s.body_a, s.body_b, s.input, 0x7777u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_sizes_the_id_array_for_the_spheres() {
        Diff::new(
            entry!(0x00d3_2060, hkpheightfieldagent_conversion::constructor_sizes_the_id_array_for_the_spheres(Ptr, Ptr, u32, u32, u32) -> Ptr),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let distances: &[f32] = &[0.5, 0.5, 0.5];
                e.map(0x0100_0000, 0x0030_0000);
                let log = new_log();
                monitor(e, 0x400);
                let stack = e.mem.alloc(0x1000);
                let allocator = logging_object(e, &log, ALLOCATOR);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router, stack);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
                    for (row, value) in MOVE.into_iter().enumerate() {
                        store_vec(e, a[0] + 0x10 * row as u32, value);
                    }
                    Ret::default()
                });
                let spheres = e.mem.alloc(0x40);
                for (n, sphere) in SPHERES.into_iter().enumerate() {
                    store_vec(e, spheres + 0x10 * n as u32, sphere);
                }
                let shape_a = logging_object(e, &log, SHAPE_A);
                log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
                log_double(e, &log, SHAPE_A + 0x30, spheres);
                let shape_b = logging_object(e, &log, SHAPE_B);
                let requests: Requests = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&requests);
                let answers = distances.to_vec();
                e.register_double(SHAPE_B + 0x2c, move |e, a| {
                    let request = vec![
                        e.mem.u32(a[1]),
                        e.mem.u32(a[1] + 4),
                        e.mem.u32(a[1] + 8),
                        a[2],
                    ];
                    sink.borrow_mut().push(request);
                    for (n, distance) in answers.iter().enumerate() {
                        store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
                    }
                    Ret::default()
                });
                let collector = logging_object(e, &log, COLLECTOR);
                let mut bodies = [0u32; 2];
                for (body, (shape, rows)) in bodies
                    .iter_mut()
                    .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
                {
                    let motion = e.mem.alloc(0x40);
                    for (row, value) in rows.into_iter().enumerate() {
                        store_vec(e, motion + 0x10 * row as u32, value);
                    }
                    *body = e.mem.alloc(0x10);
                    e.mem.set_u32(*body, shape);
                    e.mem.set_u32(*body + 8, motion);
                }
                let input = e.mem.alloc(0x100);
                e.mem.set_f32(input + 8, 1.0);
                store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
                e.mem.set_f32(input + 0x60, 3.0);
                let s = Scene {
                    body_a: bodies[0],
                    body_b: bodies[1],
                    input,
                    collector,
                    router,
                };
                let data = e.mem.alloc(0x10);
                let reserved = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&reserved);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    sink.borrow_mut().push(a.to_vec());
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let this = e.mem.alloc(0x30);
                for offset in (0..0x30).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                let _allocator = e.mem.u32(s.router + 0x10);
                args![this, s.body_a, 0x1111u32+case.word(0), 0x2222u32, MANAGER].to_vec()
            }).run()
            .assert_same();
    }
}
mod hkpgsk_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgsk_dispatch;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const BIG_FLOAT: u32 = 0x0104_da48;

    const HALF: u32 = 0x0101_6248;

    const MASK_TABLE: u32 = 0x010c_b438;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    const BASE: Vec4 = [0.0, 0.0, 0.0, 0.0];

    const RIGHT: Vec4 = [1.0, 0.0, 0.0, 0.0];

    const UP: Vec4 = [0.0, 1.0, 0.0, 0.0];

    fn constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
    }

    fn triangle(e: &mut Engine, at: u32, p0: Vec4, p1: Vec4, p2: Vec4) {
        st(e, at, p0);
        st(e, at + 0x10, p1);
        st(e, at + 0x20, p2);
    }

    #[test]
    fn find_closest_triangle_backup() {
        Diff::new(entry!(0x00da_8390, hkpgsk_dispatch::find_closest_triangle_backup(Ptr, Ptr, Ptr) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                constants(e);
                let v = e.mem.alloc(0x40);
                triangle(e, v, BASE, RIGHT, UP);
                st(e, v + 0x30, [0.0, 0.0, 1.0, 0.0]);
                let point = e.mem.alloc(0x10);
                st(e, point, [0.25, 0.25, -1.0, 0.0]);
                let w = e.mem.alloc(0x10);
                for i in 0..3 {
                    e.mem.set_f32(w + 4 * i, 1.0+case.word(0) as f32);
                }
                args![v, point, w].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_gsk_check_triangle_boundaries() {
        Diff::new(entry!(0x00da_8500, hkpgsk_dispatch::hkp_gsk_check_triangle_boundaries(Ptr, Ptr, Ptr, i32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                constants(e);
                let this = e.mem.alloc(0x200);
                let tri = e.mem.alloc(0x80);
                triangle(e, tri, BASE, RIGHT, UP);
                let q = e.mem.alloc(0x10);

                st(e, q, [-1.0, 0.5, 0.0, 0.0]);
                args![this, q, tri, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpgsk_geometry {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_typed::havok::gsk_contacts::hkpgsk_geometry;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const BIG_FLOAT: u32 = 0x0104_da48;

    const EDGE_TOLERANCE: u32 = 0x0101_6978;

    const FEATURE_TOLERANCE: u32 = 0x010d_51c4;

    const HALF: u32 = 0x0101_6248;

    const MASK_TABLE: u32 = 0x010c_b438;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const POINT_TOLERANCE: u32 = 0x0101_7b70;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    const ZERO_VECTOR: u32 = 0x010c_7160;

    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    fn image_constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
            e.mem.set_f32(ZERO_VECTOR + 4 * i, 0.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_f32(FEATURE_TOLERANCE, 1e-6);
        e.mem.set_f64(EDGE_TOLERANCE, 0.001);
        e.mem.set_f64(POINT_TOLERANCE, 1000.0);
    }

    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(0x10);
        st(e, at, v);
        at
    }

    const LINEAR_CAST_BOUND_LIMIT: u32 = 0x010d_51a8;

    const LINEAR_CAST_STALL_LIMIT: u32 = 0x0109_cc78;

    const LINEAR_CAST_START_DISTANCE: u32 = 0x010d_51b0;

    fn ld(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    const ORIGIN: Vec4 = [0.0; 4];

    const SPHERE_CENTRE: Vec4 = [10.0, 0.0, 0.0, 0.0];

    fn make_ray(e: &mut Engine, start: Vec4, end: Vec4) -> u32 {
        let at = e.mem.alloc(0x20);
        st(e, at, start);
        st(e, at + 0x10, end);
        at
    }

    fn record(e: &mut Engine, fraction: f32) -> u32 {
        let at = e.mem.alloc(0x60);
        st(e, at, SENTINEL);
        e.mem.set_f32(at + 0x10, fraction);
        at
    }

    fn sphere(e: &mut Engine, radius: f32, supports: &[Vec4]) -> (u32, Directions) {
        shape(e, 1, radius, SPHERE_CENTRE, supports)
    }

    type Directions = Rc<RefCell<Vec<Vec4>>>;

    const SENTINEL: Vec4 = [9.0; 4];

    fn shape(
        e: &mut Engine,
        tag: u32,
        radius: f32,
        first: Vec4,
        supports: &[Vec4],
    ) -> (u32, Directions) {
        let table = e.mem.alloc(0x40);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        e.mem.set_f32(object + 0x10, radius);
        let ids_code = 0x00ee_0000 + tag * 0x10;
        let support_code = ids_code + 4;
        e.mem.set_u32(table + 0x3c, ids_code);
        e.mem.set_u32(table + 0x38, support_code);
        e.register_double(ids_code, move |e, a| {
            st(e, a[3], first);
            Ret::default()
        });
        let directions: Directions = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&directions);
        let supports = supports.to_vec();
        let next = Cell::new(0usize);
        e.register_double(support_code, move |e, a| {
            sink.borrow_mut().push(ld(e, a[1]));
            let at = next.get().min(supports.len() - 1);
            next.set(next.get() + 1);
            st(e, a[2], supports[at]);
            Ret::default()
        });
        (object, directions)
    }

    #[test]
    fn hk_gsk_recalc_contact_internal() {
        engine_core::typed::diff::Diff::new(entry!(
            0x00da_8a00,
            hkpgsk_geometry::hk_gsk_recalc_contact_internal(Ptr, Ptr, u32, u32, Ptr, Ptr, Ptr)
        ))
        .havok_float()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            image_constants(e);
            let (sides, reference) = if case.word(0) == 2 {
                (
                    (
                        &[[
                            f32::from_bits(0x3f80_0001),
                            f32::from_bits(0x41fc_db0f),
                            f32::from_bits(0x3c00_0000),
                            0.0,
                        ]],
                        &[[0.0; 4]],
                    ),
                    [1.0, 0.0, 0.0, 0.0],
                )
            } else {
                (
                    (&[[2.0 + case.word(0) as f32, 0.0, 0.0, 0.0]], &[[0.0; 4]]),
                    [1.0, 0.0, 0.0, 0.0],
                )
            };

            let a = e.mem.alloc(0x40);
            for (i, v) in sides.0.iter().enumerate() {
                st(e, a + 0x10 * i as u32, *v);
            }
            let b = e.mem.alloc(0x40);
            for (i, v) in sides.1.iter().enumerate() {
                st(e, b + 0x10 * i as u32, *v);
            }
            let reference = vector(e, reference);
            let point = e.mem.alloc(0x10);
            let normal = e.mem.alloc(0x10);
            st(e, point, [9.0; 4]);
            st(e, normal, [8.0; 4]);
            let counts = [sides.0.len() as u32, sides.1.len() as u32];
            args![a, b, counts[0], counts[1], reference, point, normal].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gsk_linear_cast_triangle_scale() {
        let mut e = Engine::new_untyped_for_test();
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_f64(EDGE_TOLERANCE, 0.001);
        e.mem.set_f64(LINEAR_CAST_BOUND_LIMIT, 1e14);
        e.mem.set_f32(LINEAR_CAST_START_DISTANCE, 1e7);
        let this = e.mem.alloc(0x200);
        let (shape, _) = sphere(&mut e, 1.0, &[SPHERE_CENTRE]);
        let support = e.mem.u32(e.mem.u32(shape) + 0x38);
        // The cast starts with one B vertex. Supply the four-vertex case at dispatch.
        e.register_double(support, move |e, a| {
            st(e, a[2], SPHERE_CENTRE);
            e.mem.set_u32(this + 4, 4);
            Ret::default()
        });
        let ray = make_ray(&mut e, ORIGIN, [20.0, 0.0, 0.0, 0.0]);
        let result = record(&mut e, 1.0);
        let found = e.mem.alloc(4);
        super::check_triangle_scale(
            &mut e,
            this,
            0x00da_9b30,
            &[this, found, shape, 0, 0, ray, result],
        );
    }

    #[test]
    fn hkp_gsk_linear_cast() {
        engine_core::typed::diff::Diff::new(entry!(
            0x00da_9b30,
            hkpgsk_geometry::hkp_gsk_linear_cast(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .havok_float()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for i in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            }
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            e.mem
                .set_f64(EDGE_TOLERANCE, f64::from_bits(0x3f50_624d_e000_0000));
            e.mem.set_f64(LINEAR_CAST_BOUND_LIMIT, 1e14);
            e.mem.set_f32(LINEAR_CAST_START_DISTANCE, 1e7);
            e.mem.set_f64(LINEAR_CAST_STALL_LIMIT, 1e-10);

            let (shape_a, _directions) = if case.word(0) == 4 {
                sphere(e, 1.0, &[[10.3, 0.0, 0.0, 0.0]])
            } else {
                sphere(e, 1.0, &[SPHERE_CENTRE])
            };
            let this = e.mem.alloc(0x200);
            let shape_b = match case.word(0) {
                2 => {
                    let (second, _) = shape(e, 2, 0.5, ORIGIN, &[[2.0, 0.0, 0.0, 0.0]]);
                    second
                }
                4 => {
                    let (second, _) = shape(
                        e,
                        2,
                        f32::from_bits(0x3380_0000),
                        ORIGIN,
                        &[[2.1, 0.3, 0.0, 0.0]],
                    );
                    second
                }
                _ => 0,
            };
            let ray = if case.word(0) == 4 {
                make_ray(e, ORIGIN, [20.3, 0.7, 0.0, 0.0])
            } else {
                let y = if case.word(0) == 3 { 20.0 } else { 0.0 };
                make_ray(e, ORIGIN, [20.0, y, 0.0, 0.0])
            };
            let result = record(e, 1.0);
            let (this, shapes, ray, result) = (this, (shape_a, shape_b), ray, result);

            let found = e.mem.alloc(4);
            e.mem.set_u8(found, 0xff);
            let transform = e.mem.alloc(0x40);
            for i in 0..4u32 {
                let mut row = ORIGIN;
                row[i as usize] = if case.word(0) == 1 { 2.0 } else { 1.0 };
                st(e, transform + 0x10 * i, row);
            }
            args![this, found, shapes.0, shapes.1, transform, ray, result].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkphavoksnapshot_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkphavoksnapshot_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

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

    fn memory(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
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
        e.register_double(ALLOC_DOUBLE, move |e, a| {
            sink.borrow_mut().push((ALLOC_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        log_double(e, log, FREE_DOUBLE, 0);
        allocator
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    const ALLOC_DOUBLE: u32 = 0x0900_0021;

    const FREE_DOUBLE: u32 = 0x0900_0022;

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
    fn the_list_destructor_destroys_its_items_and_frees_an_owned_block() {
        Diff::new(entry!(0x00cc_0ae0, hkphavoksnapshot_geometry::the_list_destructor_destroys_its_items_and_frees_an_owned_block(Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{

        let cases = [
            (3u32, 0x10u32, true),
            (3, 0x8000_0010, false),
            (0, 0x10, true),
        ];
        let (size, capacity, _freed) = cases[case.word(0) as usize];

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let _allocator = memory(e, &log);
            let first = logging_object(e, &log, 0x00e2_0000);
            let second = logging_object(e, &log, 0x00e3_0000);
            let data = e.mem.alloc(0x40);
            for (index, item) in [first, 0, second].into_iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, item);
            }
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0xc, size);
            e.mem.set_u32(this + 0x10, capacity);
args![this].to_vec()
}).run().assert_same();
    }
}
mod hkpiterativelinearcastagent_linear_queries {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_typed::havok::gsk_contacts::hkpiterativelinearcastagent_linear_queries;
    #[test]
    fn hkp_iterative_linear_cast_agent_linear_cast() {
        engine_core::typed::diff::Diff::new(entry!(
            0x00da_f540,
            hkpiterativelinearcastagent_linear_queries::hkp_iterative_linear_cast_agent_linear_cast(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .havok_float()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let mode = case.word(0);
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x0104_da48, f32::MAX);
            e.mem.set_f64(0x0101_2060, 0.0);
            let body = e.mem.alloc(32);
            let other = e.mem.alloc(32);
            let motion = e.mem.alloc(0xb0);
            e.mem.set_u32(body + 8, motion);
            let input = e.mem.alloc(128);
            let output = e.mem.alloc(64);
            let out_vt = e.mem.alloc(16);
            e.mem.set_u32(output, out_vt);
            e.mem.set_u32(out_vt + 4, 0x0200_0200);
            e.mem.set_f32(output + 4, 1.0);
            let list = e.mem.alloc(16);
            e.mem.set_u32(input + 0x68, list);
            if mode >= 2 {
                e.mem.set_f32(input + 8, 1.0);
                e.mem.set_f32(input + 0x50, 0.7);
                e.mem.set_f32(input + 0x54, 0.3);
                e.mem.set_f32(input + 0x60, 0.1);
                e.mem.set_f32(input + 0x64, f32::from_bits(0x3380_0000));
                if mode == 2 {
                    e.mem.set_f32(list, 0.5);
                    e.mem.set_u32(list + 4, 0);
                } else {
                    e.mem.set_f32(list, 0.1);
                    e.mem.set_u32(list + 4, 2);
                }
            } else {
                e.mem.set_f32(input + 8, 1.5);
                e.mem.set_f32(input + 0x64, 2.25);
            }
            let calls = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let counter = std::rc::Rc::clone(&calls);
            e.register_double(0x0200_0140, move |e, a| {
                let n = counter.get();
                counter.set(n + 1);
                if mode >= 2 {
                    let record = a[3];
                    e.mem.set_u8(record + 8, 1);
                    e.mem.set_f32(record + 0x10, 0.3);
                    e.mem.set_f32(record + 0x14, 0.7);
                    e.mem.set_f32(record + 0x20, -1.0);
                    let dist = match n {
                        0 => 0.3f32,
                        1 => 0.15f32,
                        _ => 0.05f32,
                    };
                    e.mem.set_f32(record + 0x2c, dist);
                }
                Ret {
                    eax: 0,
                    ..Ret::default()
                }
            });
            e.register_double(0x0200_0200, move |e, a| {
                let hit = a[0];
                e.mem.set_u32(output + 0x20, e.mem.u32(hit + 0x1c));
                e.mem.set_u32(output + 0x24, calls.get());
                Ret::default()
            });
            let agent = e.mem.alloc(32);
            let vt = e.mem.alloc(32);
            e.mem.set_u32(agent, vt);
            e.mem.set_u32(vt + 16, 0x0200_0140);
            let early_out = if mode >= 2 { 0 } else { mode };
            args![agent, body, other, input, output, early_out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_iterative_linear_cast_agent_static_linear_cast() {
        engine_core::typed::diff::Diff::new(entry!(0x00da_f8e0, hkpiterativelinearcastagent_linear_queries::hkp_iterative_linear_cast_agent_static_linear_cast(Ptr, Ptr, Ptr, Ptr, Ptr))).havok_float()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])]).setup(|e,case| {
                let mode = case.word(0);
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0104_da48, f32::MAX);
                e.mem.set_f64(0x0101_2060, 0.0);
                let body = e.mem.alloc(32);
                let other = e.mem.alloc(32);
                let motion = e.mem.alloc(0xb0);
                e.mem.set_u32(body + 8, motion);
                let input = e.mem.alloc(128);
                let output = e.mem.alloc(64);
                let out_vt = e.mem.alloc(16);
                e.mem.set_u32(output, out_vt);
                e.mem.set_u32(out_vt + 4, 0x0200_0200);
                e.mem.set_f32(output + 4, 1.0);
                let list = e.mem.alloc(16);
                e.mem.set_u32(input + 0x68, list);
                if mode >= 2 {
                    e.mem.set_f32(input + 8, 1.0);
                    e.mem.set_f32(input + 0x50, 0.7);
                    e.mem.set_f32(input + 0x54, 0.3);
                    e.mem.set_f32(input + 0x60, 0.1);
                    e.mem.set_f32(input + 0x64, f32::from_bits(0x3380_0000));
                    if mode == 2 {
                        e.mem.set_f32(list, 0.5);
                        e.mem.set_u32(list + 4, 0);
                    } else {
                        e.mem.set_f32(list, 0.1);
                        e.mem.set_u32(list + 4, 2);
                    }
                } else {
                    e.mem.set_f32(input + 8, 1.5);
                    e.mem.set_f32(input + 0x64, 2.25);
                }
                let calls = std::rc::Rc::new(std::cell::Cell::new(0u32));
                let counter = std::rc::Rc::clone(&calls);
                e.register_double(0x0200_0140, move |e, a| {
                    let n = counter.get();
                    counter.set(n + 1);
                    if mode >= 2 {
                        let record = a[3];
                        e.mem.set_u8(record + 8, 1);
                        e.mem.set_f32(record + 0x10, 0.3);
                        e.mem.set_f32(record + 0x14, 0.7);
                        e.mem.set_f32(record + 0x20, -1.0);
                        let dist = match n {
                            0 => 0.3f32,
                            1 => 0.15f32,
                            _ => 0.05f32,
                        };
                        e.mem.set_f32(record + 0x2c, dist);
                    }
                    Ret {
                        eax: 0,
                        ..Ret::default()
                    }
                });
                e.register_double(0x0200_0200, move |e, a| {
                    let hit = a[0];
                    e.mem.set_u32(output + 0x20, e.mem.u32(hit + 0x1c));
                    e.mem.set_u32(output + 0x24, calls.get());
                    Ret::default()
                });
                let dispatcher = e.mem.alloc(0x1000);
                let shape = e.mem.alloc(32);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(other, shape);
                e.mem.set_u32(input, dispatcher);
                e.mem.set_u32(dispatcher + 0x9a8, 0x0200_0140);
                let early_out = if mode >= 2 { 0 } else { mode };
                args![body, other, input, output, early_out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpgsk_link {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgsk_link;
    use engine_typed::havok::HAVOK;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;

    const BIG_FLOAT: u32 = 0x0104_da48;

    const EDGE_TOLERANCE: u32 = 0x0101_6978;

    const FEATURE_TOLERANCE: u32 = 0x010d_51c4;

    const HALF: u32 = 0x0101_6248;

    const MASK_TABLE: u32 = 0x010c_b438;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const POINT_TOLERANCE: u32 = 0x0101_7b70;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    const ZERO_VECTOR: u32 = 0x010c_7160;

    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    fn image_constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
            e.mem.set_f32(ZERO_VECTOR + 4 * i, 0.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_f32(FEATURE_TOLERANCE, 1e-6);
        e.mem.set_f64(EDGE_TOLERANCE, 0.001);
        e.mem.set_f64(POINT_TOLERANCE, 1000.0);
    }

    fn triangle_at(e: &mut Engine) -> u32 {
        let t = e.mem.alloc(0x40);
        st(e, t, [0.0, 0.0, 0.0, 0.0]);
        st(e, t + 0x10, [1.0, 0.0, 0.0, 0.0]);
        st(e, t + 0x20, [0.0, 1.0, 0.0, 0.0]);
        t
    }

    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(0x10);
        st(e, at, v);
        at
    }

    const CLOSEST_LINE_SEG_LINE_SEG: u32 = 0x00d2_2e40;

    fn segment(e: &mut Engine, from: Vec4, to: Vec4) -> u32 {
        let at = e.mem.alloc(0x20);
        st(e, at, from);
        st(e, at + 0x10, to);
        at
    }

    fn segment_double(e: &mut Engine, distances: Vec<f32>) -> SegmentLog {
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        let next = Cell::new(0usize);
        e.register_double(CLOSEST_LINE_SEG_LINE_SEG, move |e, a| {
            sink.borrow_mut()
                .push((a.to_vec(), ld(e, a[1]), ld(e, a[3])));
            let distance = distances[next.get() % distances.len()];
            next.set(next.get() + 1);
            e.mem.set_f32(a[4] + 0x20, distance);
            Ret::default()
        });
        log
    }

    type SegmentLog = Rc<RefCell<Vec<(Vec<u32>, Vec4, Vec4)>>>;

    fn simplex(e: &mut Engine) -> (u32, u32) {
        let s = e.mem.alloc(0x80);
        st(e, s, [0.0; 4]);
        st(e, s + 0x10, [2.0, 0.0, 0.0, 0.0]);
        st(e, s + 0x40, [0.5, 0.5, 0.5, 0.5]);
        st(e, s + 0x50, [0.75, 0.75, 0.75, 0.75]);
        let count = e.mem.alloc(0x10);
        e.mem.set_u32(count, 2);
        (s, count)
    }

    const BASE: Vec4 = [0.0, 0.0, 0.0, 0.0];

    const RIGHT: Vec4 = [1.0, 0.0, 0.0, 0.0];

    const UP: Vec4 = [0.0, 1.0, 0.0, 0.0];

    fn constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
    }

    fn triangle(e: &mut Engine, at: u32, p0: Vec4, p1: Vec4, p2: Vec4) {
        st(e, at, p0);
        st(e, at + 0x10, p1);
        st(e, at + 0x20, p2);
    }

    fn ld(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    const CALCULATE_PENETRATION_DEPTH: u32 = 0x00df_aac0;

    const PENETRATION_TOLERANCE: u32 = 0x0101_41cc;

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    fn identity_rows(e: &mut Engine, at: u32, translation: Vec4) {
        st(e, at, [1.0, 0.0, 0.0, 0.0]);
        st(e, at + 0x10, [0.0, 1.0, 0.0, 0.0]);
        st(e, at + 0x20, [0.0, 0.0, 1.0, 0.0]);
        st(e, at + 0x30, translation);
    }

    #[test]
    fn the_plane_helper_faces_the_normal_toward_the_reference_and_measures_the_point() {
        Diff::new(entry!(0x00da_8700, hkpgsk_link::the_plane_helper_faces_the_normal_toward_the_reference_and_measures_the_point(Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        image_constants(e);
        let triangle = triangle_at(e);
        let point = vector(e, [0.25, 0.25, 2.0, 0.0]);
        let normal = e.mem.alloc(0x10);
        let distance = e.mem.alloc(0x10);
        let up = vector(e, [0.0, 0.0, 1.0-2.0*case.word(0) as f32, 0.0]);
args![triangle, normal, up, distance, point].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_segment_helper_uses_the_reference_for_a_small_cross_product() {
        Diff::new(entry!(
            0x00da_8820,
            hkpgsk_link::the_segment_helper_uses_the_reference_for_a_small_cross_product(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            image_constants(e);
            e.mem
                .set_f64(EDGE_TOLERANCE, f64::from_bits(0x3f50_624d_e000_0000));
            e.register_double(CLOSEST_LINE_SEG_LINE_SEG, |e, a| {
                st(e, a[4], [4.0, 5.0, 6.0, 7.0]);
                Ret::default()
            });
            let (a, b, reference) = if case.word(0) == 2 {
                (
                    segment(e, [0.1, 0.2, 0.3, 0.0], [1.3, 0.7, 0.9, 0.0]),
                    segment(e, [0.2, 0.3, 1.1, 0.0], [0.4, 1.7, 1.3, 0.0]),
                    vector(e, [0.3, 0.9, 0.2, 0.0]),
                )
            } else {
                (
                    segment(e, [0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]),
                    segment(e, [0.0, 0.0, 1.0, 0.0], [0.0, 1.0, 1.0, 0.0]),
                    vector(e, [0.0, 1.0, 0.0, 0.0]),
                )
            };
            let normal = e.mem.alloc(0x10);
            e.mem.set_f32(normal, case.word(0) as f32);
            let closest = e.mem.alloc(0x10);
            args![b, normal, a, reference, closest].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn segment_reduction_builds_a_perpendicular_when_the_point_is_between_the_ends() {
        Diff::new(entry!(0x00da_9210, hkpgsk_link::segment_reduction_builds_a_perpendicular_when_the_point_is_between_the_ends(Ptr, Ptr, u32, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let (s, count) = simplex(e);
        let out = e.mem.alloc(0x10);
        let point = vector(e, [1.0+case.word(0) as f32, 1.0, 0.0, 0.0]);
args![s, count, 1u32, out, point].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_gsk_process_edge_triangle() {
        engine_core::typed::diff::Diff::new(entry!(0x00da_9340, hkpgsk_link::hkp_gsk_process_edge_triangle(Ptr, Ptr, Ptr, Ptr, Ptr, u8, u32) -> u32)).havok_float()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                constants(e);
                let this = e.mem.alloc(0x200);
                let s = e.mem.alloc(0x80);
                let tri = e.mem.alloc(0x80);
                let ca = e.mem.alloc(8);
                let cb = ca + 4;
                e.mem.set_u32(ca, 3);
                e.mem.set_u32(cb, 3);
                triangle(e, tri, BASE, RIGHT, UP);
                if case.word(0) == 2 {
                    st(e, this + 0x120, [0.0, 0.0, 1.0, 0.0]);
                    st(e, this + 0x160, [1.0, 3.0, 1.0, 0.0]);
                    st(e, s, [0.0, 0.0, 1.0, 0.0]);
                    st(e, s + 0x10, [-f32::from_bits(0x3e99_999c), -0.1, 1.0, 0.0]);
                    args![this, s, tri, ca, cb, 0u32, 0u32].to_vec()
                } else {
                    st(e, s, [0.25, 0.25, 1.0, 0.0]);
                    st(e, s + 0x10, [0.25, 0.25, -1.0, 0.0]);
                    args![this, s, tri, ca, cb, case.word(0), 0u32].to_vec()
                }
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_gsk_reduce_dimension_extended() {
        Diff::new(entry!(
            0x00da_98f0,
            hkpgsk_link::hkp_gsk_reduce_dimension_extended(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            constants(e);
            let _log = segment_double(e, vec![1.0]);
            let this = e.mem.alloc(0x200);
            e.mem.set_u32(this, 1);
            e.mem.set_u32(this + 4, 3);
            st(e, this + 0x20, [0.25 + case.word(0) as f32, 0.25, 0.0, 0.0]);
            triangle(e, this + 0xa0, BASE, RIGHT, UP);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gsk_handle_penetration() {
        Diff::new(entry!(
            0x00da_a7e0,
            hkpgsk_link::hkp_gsk_handle_penetration(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            constants(e);
            e.mem.set_f32(PENETRATION_TOLERANCE, 1e-4);
            let calls: Calls = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&calls);
            let hit = Rc::new(Cell::new(true));
            let hit_flag = Rc::clone(&hit);
            let diff = Rc::new(RefCell::new(BASE));
            let diff_sink = Rc::clone(&diff);
            e.register_double(CALCULATE_PENETRATION_DEPTH, move |e, a| {
                sink.borrow_mut().push(a.to_vec());
                *diff_sink.borrow_mut() = ld(e, a[6]);
                st(e, a[8], [0.0, 1.0, 0.0, 0.0]);
                Ret {
                    eax: u32::from(hit_flag.get()),
                    ..Ret::default()
                }
            });
            let this = e.mem.alloc(0x200);
            let m = e.mem.alloc(0x40);
            identity_rows(e, m, [10.0, 20.0, 30.0, 0.0]);
            e.mem.set_u32(this, 1);
            e.mem.set_u32(this + 4, 1);
            st(e, this + 0x20, [3.0, 3.0, 3.0, 0.0]);
            st(e, this + 0xa0, [1.0, 1.0, 1.0, 0.0]);
            args![this, 0x111u32 + case.word(0), 0x222u32, m].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgskbaseagent_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskbaseagent_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GSK_INIT_OTHER: u32 = 0x00da_fcd0;

    const GSK_INIT_TYPE_3: u32 = 0x00da_fe70;

    const GSK_REFRESH_CACHE: u32 = 0x00da_9790;

    const GSK_SOLVE: u32 = 0x00da_ad40;

    const MINUS_ONE: u32 = 0x0101_2054;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const ZERO_LIMIT: u32 = 0x0101_1d78;

    fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (i, lane) in value.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    const COLLECTOR_SLOT_4: u32 = 0x0900_0004;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const SHAPE_VERTEX_CONVERSION: u32 = 0x0900_003c;

    fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    fn agent(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u8(this + 0x14, 2);
        e.mem.set_u8(this + 0x15, 3);
        e.mem.set_u8(this + 0x16, 0x53);
        this
    }

    const GSK_CLOSEST_POINTS: u32 = 0x00da_9880;

    const ROTATE_VECTOR: u32 = 0x00c7_f700;

    fn lanes(e: &Engine, at: u32) -> [f32; 4] {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    #[test]
    fn hkp_gsk_base_agent_calc_separating_normal() {
        Diff::new(entry!(
            0x00da_c020,
            hkpgskbaseagent_link::hkp_gsk_base_agent_calc_separating_normal(
                Ptr, Ptr, u32, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let solver_ret: u32 = 5;
            let distance: f32 = 0.5;
            let cache_changed: bool = false;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(ZERO_LIMIT, 0.0);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let stream = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(MONITOR_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
                sink.borrow_mut()
                    .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
                let rows = [
                    [1.0f32, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.5, 0.0, 0.0, 0.0],
                ];
                for (i, row) in rows.into_iter().enumerate() {
                    set_lanes(e, a[0] + 0x10 * i as u32, row);
                }
                Ret::default()
            });
            for init in [GSK_INIT_TYPE_3, GSK_INIT_OTHER] {
                let sink = Rc::clone(&log);
                e.register_double(init, move |e, a| {
                    sink.borrow_mut().push((init, a.to_vec()));
                    e.mem.set_u8(a[0] + 8, 2);
                    e.mem.set_u8(a[0] + 9, 3);
                    e.mem.set_u8(a[0] + 0xa, 0x53);
                    Ret::default()
                });
            }
            log_double(e, &log, GSK_REFRESH_CACHE, 0);
            log_double(e, &log, SHAPE_VERTEX_CONVERSION, 0);
            let sink = Rc::clone(&log);
            e.register_double(GSK_SOLVE, move |e, a| {
                sink.borrow_mut().push((GSK_SOLVE, a.to_vec()));
                set_lanes(e, a[4], [1.0, 2.0, 3.0, distance]);
                e.mem.set_u32(a[0] + 0x14, u32::from(cache_changed));
                Ret {
                    eax: solver_ret,
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x3c, SHAPE_VERTEX_CONVERSION);
            let make_body = |e: &mut Engine, radius: f32, motion: u32| {
                let shape = e.mem.alloc(0x40);
                e.mem.set_u32(shape, vtable);
                e.mem.set_f32(shape + 0x10, radius);
                e.mem.set_u32(shape + 0xc, 1);
                let body = e.mem.alloc(0x40);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(body + 8, motion);
                body
            };
            let motion_a = e.mem.alloc(0x40);
            for (i, row) in [
                [1.0f32, 0.0, 0.0, 0.0],
                [0.0, 2.0, 0.0, 0.0],
                [0.0, 0.0, 3.0, 0.0],
            ]
            .into_iter()
            .enumerate()
            {
                set_lanes(e, motion_a + 0x10 * i as u32, row);
            }
            let motion_b = e.mem.alloc(0x40);
            let a = make_body(e, 0.1, motion_a);
            let b = make_body(e, 0.2, motion_b);
            let collector_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(collector_vtable + 4, COLLECTOR_SLOT_4);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, collector_vtable);
            log_double(e, &log, COLLECTOR_SLOT_4, 0);
            let (_log, a, b, _) = (log, a, b, collector);
            let gsk = e.mem.alloc(0x40);
            let out = e.mem.alloc(0x20);
            e.mem.set_u32(out + 0xc, 0x7777 + case.word(0));
            args![a, b, 0u32, gsk, out].to_vec()
        })
        .run()
        .assert_same();
    }

    fn penetration_case(e: &mut Engine, mode: u32) -> (Log, u32, u32, u32, u32) {
        let (solver_ret, distance, cache_changed, radius_a, radius_b) = match mode {
            0 => (1, 0.5, true, 0.1, 0.2),
            1 => (0, 0.5, false, 0.1, 0.2),
            2 => (0, 0.2, true, 0.1, 0.2),
            3 => (0, f32::NAN, false, 0.1, 0.2),
            _ => (0, 1.0, false, 0.2, 0.8),
        };

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(ZERO_LIMIT, 0.0);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let stream = e.mem.alloc(0x40);
        let records = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.set_global(MONITOR_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
            sink.borrow_mut()
                .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
            let rows = [
                [1.0f32, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.5, 0.0, 0.0, 0.0],
            ];
            for (i, row) in rows.into_iter().enumerate() {
                set_lanes(e, a[0] + 0x10 * i as u32, row);
            }
            Ret::default()
        });
        for init in [GSK_INIT_TYPE_3, GSK_INIT_OTHER] {
            let sink = Rc::clone(&log);
            e.register_double(init, move |e, a| {
                sink.borrow_mut().push((init, a.to_vec()));
                e.mem.set_u8(a[0] + 8, 2);
                e.mem.set_u8(a[0] + 9, 3);
                e.mem.set_u8(a[0] + 0xa, 0x53);
                Ret::default()
            });
        }
        log_double(e, &log, GSK_REFRESH_CACHE, 0);
        log_double(e, &log, SHAPE_VERTEX_CONVERSION, 0);
        let sink = Rc::clone(&log);
        e.register_double(GSK_SOLVE, move |e, a| {
            sink.borrow_mut().push((GSK_SOLVE, a.to_vec()));
            set_lanes(e, a[4], [1.0, 2.0, 3.0, distance]);
            e.mem.set_u32(a[0] + 0x14, u32::from(cache_changed));
            Ret {
                eax: solver_ret,
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x3c, SHAPE_VERTEX_CONVERSION);
        let make_body = |e: &mut Engine, radius: f32, motion: u32| {
            let shape = e.mem.alloc(0x40);
            e.mem.set_u32(shape, vtable);
            e.mem.set_f32(shape + 0x10, radius);
            e.mem.set_u32(shape + 0xc, 1);
            let body = e.mem.alloc(0x40);
            e.mem.set_u32(body, shape);
            e.mem.set_u32(body + 8, motion);
            body
        };
        let motion_a = e.mem.alloc(0x40);
        for (i, row) in [
            [1.0f32, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 3.0, 0.0],
        ]
        .into_iter()
        .enumerate()
        {
            set_lanes(e, motion_a + 0x10 * i as u32, row);
        }
        let motion_b = e.mem.alloc(0x40);
        let a = make_body(e, radius_a, motion_a);
        let b = make_body(e, radius_b, motion_b);
        let collector_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(collector_vtable + 4, COLLECTOR_SLOT_4);
        let collector = e.mem.alloc(0x10);
        e.mem.set_u32(collector, collector_vtable);
        log_double(e, &log, COLLECTOR_SLOT_4, 0);
        let this = agent(e);
        set_lanes(e, this + 0x20, [9.0 + mode as f32; 4]);
        (log, this, a, b, collector)
    }

    #[test]
    fn hkp_gsk_base_agent_get_penetrations() {
        Diff::new(entry!(
            0x00da_c0b0,
            hkpgskbaseagent_link::hkp_gsk_base_agent_get_penetrations(Ptr, Ptr, Ptr, u32, Ptr)
        ))
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let (_, this, a, b, collector) = penetration_case(e, case.word(0));
            args![this, a, b, 0u32, collector].to_vec()
        })
        .run()
        .assert_same();

        // Independent hardware expectations for the touching case. A matching
        // mistake on the two sides of the comparison must still fail.
        for (word, bits, reports) in [
            (0x007f, 0, 0),
            (0x027f, 0xb280_0000, 1),
            (0x047f, 0xb380_0000, 1),
            (0x087f, 0, 0),
            (0x0c7f, 0xb380_0000, 1),
        ] {
            let mut e = Engine::new();
            let (log, this, a, b, collector) = penetration_case(&mut e, 4);
            let saved = engine_core::x87::control_word();
            engine_core::x87::set_control_word(word);
            hkpgskbaseagent_link::hkp_gsk_base_agent_get_penetrations(
                &mut e,
                Ptr::new(this),
                Ptr::new(a),
                Ptr::new(b),
                0,
                Ptr::new(collector),
            );
            engine_core::x87::set_control_word(saved);
            let calls = log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == COLLECTOR_SLOT_4)
                .count();
            assert_eq!(e.mem.u32(this + 0x2c), bits, "gap at {word:04x}");
            assert_eq!(calls, reports, "collector at {word:04x}");
        }
    }

    #[test]
    fn hkp_gsk_base_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00da_c2b0,
            hkpgskbaseagent_link::hkp_gsk_base_agent_static_get_penetrations(Ptr, Ptr, u32, Ptr)
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let (solver_ret, distance, radius_a, radius_b) = match case.word(0) {
                2 => (0u32, 1.0f32, 0.2f32, 0.8f32),
                w => (w, 0.5f32, 0.1f32, 0.2f32),
            };
            let cache_changed: bool = false;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(ZERO_LIMIT, 0.0);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let stream = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(MONITOR_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
                sink.borrow_mut()
                    .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
                let rows = [
                    [1.0f32, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.5, 0.0, 0.0, 0.0],
                ];
                for (i, row) in rows.into_iter().enumerate() {
                    set_lanes(e, a[0] + 0x10 * i as u32, row);
                }
                Ret::default()
            });
            for init in [GSK_INIT_TYPE_3, GSK_INIT_OTHER] {
                let sink = Rc::clone(&log);
                e.register_double(init, move |e, a| {
                    sink.borrow_mut().push((init, a.to_vec()));
                    e.mem.set_u8(a[0] + 8, 2);
                    e.mem.set_u8(a[0] + 9, 3);
                    e.mem.set_u8(a[0] + 0xa, 0x53);
                    Ret::default()
                });
            }
            log_double(e, &log, GSK_REFRESH_CACHE, 0);
            log_double(e, &log, SHAPE_VERTEX_CONVERSION, 0);
            let sink = Rc::clone(&log);
            e.register_double(GSK_SOLVE, move |e, a| {
                sink.borrow_mut().push((GSK_SOLVE, a.to_vec()));
                set_lanes(e, a[4], [1.0, 2.0, 3.0, distance]);
                e.mem.set_u32(a[0] + 0x14, u32::from(cache_changed));
                Ret {
                    eax: solver_ret,
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x3c, SHAPE_VERTEX_CONVERSION);
            let make_body = |e: &mut Engine, radius: f32, motion: u32| {
                let shape = e.mem.alloc(0x40);
                e.mem.set_u32(shape, vtable);
                e.mem.set_f32(shape + 0x10, radius);
                e.mem.set_u32(shape + 0xc, 1);
                let body = e.mem.alloc(0x40);
                e.mem.set_u32(body, shape);
                e.mem.set_u32(body + 8, motion);
                body
            };
            let motion_a = e.mem.alloc(0x40);
            for (i, row) in [
                [1.0f32, 0.0, 0.0, 0.0],
                [0.0, 2.0, 0.0, 0.0],
                [0.0, 0.0, 3.0, 0.0],
            ]
            .into_iter()
            .enumerate()
            {
                set_lanes(e, motion_a + 0x10 * i as u32, row);
            }
            let motion_b = e.mem.alloc(0x40);
            let a = make_body(e, radius_a, motion_a);
            let b = make_body(e, radius_b, motion_b);
            let collector_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(collector_vtable + 4, COLLECTOR_SLOT_4);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, collector_vtable);
            log_double(e, &log, COLLECTOR_SLOT_4, 0);
            let (_log, a, b, collector) = (log, a, b, collector);
            args![a, b, 0u32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gsk_base_agent_static_get_closest_points() {
        Diff::new(entry!(
            0x00da_c450,
            hkpgskbaseagent_link::hkp_gsk_base_agent_static_get_closest_points(Ptr, Ptr, Ptr, Ptr)
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let touching = case.word(0) == 2;
            let solver_result: u32 = if touching { 0 } else { case.word(0) };

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let stream = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(MONITOR_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, |e, a| {
                let rows = [
                    [1.0f32, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 0.0],
                ];
                for (i, row) in rows.into_iter().enumerate() {
                    set_lanes(e, a[0] + 0x10 * i as u32, row);
                }
                Ret::default()
            });

            e.register_double(GSK_INIT_OTHER, |e, a| {
                e.mem.set_u8(a[0] + 8, 1);
                e.mem.set_u8(a[0] + 9, 1);
                e.mem.set_u8(a[0] + 0xa, 0);
                Ret::default()
            });
            log_double(e, &log, GSK_SOLVE, solver_result);
            e.register_double(GSK_CLOSEST_POINTS, move |e, a| {
                set_lanes(e, a[2], [0.0, 0.0, 1.0, 0.0]);
                set_lanes(e, a[2] + 0x10, [1.3, 2.7, 3.1, 0.0]);
                e.mem.set_f32(a[2] + 0x20, if touching { 1.0 } else { 0.5 });
                Ret::default()
            });
            e.register_double(ROTATE_VECTOR, |e, a| {
                let v = lanes(e, a[2]);
                set_lanes(e, a[0], v);
                Ret::default()
            });

            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x3c, 0x0900_003c);
            log_double(e, &log, 0x0900_003c, 0);
            let make_shape = |e: &mut Engine, radius: f32| {
                let shape = e.mem.alloc(0x40);
                e.mem.set_u32(shape, vtable);
                e.mem.set_f32(shape + 0x10, radius);
                e.mem.set_u32(shape + 0xc, 1);
                shape
            };
            let shape_a = make_shape(e, if touching { 0.2 } else { 0.1 });
            let shape_b = make_shape(e, if touching { 0.8 } else { 0.2 });
            let motion_a = e.mem.alloc(0x40);
            let motion_b = e.mem.alloc(0x40);
            for (i, row) in [
                [1.0f32, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [10.0, 0.0, 0.0, 0.0],
            ]
            .into_iter()
            .enumerate()
            {
                set_lanes(e, motion_b + 0x10 * i as u32, row);
            }
            let a = e.mem.alloc(0x20);
            e.mem.set_u32(a, shape_a);
            e.mem.set_u32(a + 8, motion_a);
            let b = e.mem.alloc(0x20);
            e.mem.set_u32(b, shape_b);
            e.mem.set_u32(b + 8, motion_b);
            let input = e.mem.alloc(0x20);
            e.mem.set_f32(input + 8, 1.0);

            let collector_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(collector_vtable + 4, 0x0900_0004);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, collector_vtable);
            let sink = Rc::clone(&log);
            e.register_double(0x0900_0004, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..16).map(|i| e.mem.u32(a[1] + 4 * i)));
                sink.borrow_mut().push((0x0900_0004, words));
                Ret::default()
            });
            let (_log, a, b, input, collector) = (log, a, b, input, collector);
            args![a, b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgskcache_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskcache_link;
    use engine_typed::havok::gsk_contacts::HkpGskCache;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;

    const SLOT_DIMENSIONS: u32 = 0x2c;

    const SLOT_SUPPORTING_VERTEX: u32 = 0x38;

    const PERMUTATION: [[f32; 3]; 3] = [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];

    const SHAPE_A_CONVERT: u32 = 0x0900_a03c;

    const SHAPE_A_DIMENSIONS: u32 = 0x0900_a02c;

    const SHAPE_A_SUPPORT: u32 = 0x0900_a038;

    const SHAPE_B_CONVERT: u32 = 0x0900_b03c;

    const SHAPE_B_DIMENSIONS: u32 = 0x0900_b02c;

    const SHAPE_B_SUPPORT: u32 = 0x0900_b038;

    type Seen = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn shape(
        e: &mut Engine,
        slots: [u32; 3],
        name: &'static str,
        vertex: [f32; 3],
        (support, support_id): ([f32; 3], u32),
        dimensions: u32,
        seen: &Seen,
    ) -> Ptr {
        let log = seen.clone();
        e.register_double(slots[1], move |e, a| {
            log.borrow_mut().push((name, vec![a[1], a[2]]));
            for (i, v) in vertex.into_iter().enumerate() {
                e.mem.set_f32(a[3] + 4 * i as u32, v);
            }
            e.mem.set_u32(a[3] + 12, 0x11);
            Ret::default()
        });
        let log = seen.clone();
        e.register_double(slots[0], move |e, a| {
            let direction: Vec<u32> = (0..3).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            log.borrow_mut().push((name, direction));
            for (i, v) in support.into_iter().enumerate() {
                e.mem.set_f32(a[2] + 4 * i as u32, v);
            }
            e.mem.set_u32(a[2] + 12, support_id);
            Ret::default()
        });
        e.register_double(slots[2], move |_, _| Ret {
            eax: dimensions,
            ..Ret::default()
        });
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + SLOT_SUPPORTING_VERTEX, slots[0]);
        e.mem.set_u32(table + SLOT_CONVERT_VERTEX_IDS, slots[1]);
        e.mem.set_u32(table + SLOT_DIMENSIONS, slots[2]);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        Ptr::new(object)
    }

    fn transform(e: &mut Engine, rows: [[f32; 3]; 3], translation: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x40);
        for (i, row) in rows.into_iter().enumerate() {
            for (j, v) in row.into_iter().enumerate() {
                e.mem.set_f32(at + 16 * i as u32 + 4 * j as u32, v);
            }
        }
        for (j, v) in translation.into_iter().enumerate() {
            e.mem.set_f32(at + 0x30 + 4 * j as u32, v);
        }
        e.mem.set_f32(at + 0x3c, 1.0);
        Ptr::new(at)
    }

    #[test]
    fn hkp_gsk_cache_init() {
        Diff::new(entry!(
            0x00da_fcd0,
            hkpgskcache_link::hkp_gsk_cache_init(Ptr<HkpGskCache>, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let seen: Seen = Rc::new(RefCell::new(vec![]));
            let a = shape(
                e,
                [SHAPE_A_SUPPORT, SHAPE_A_CONVERT, SHAPE_A_DIMENSIONS],
                "a",
                [1.0, 2.0, 3.0],
                ([7.0, 8.0, 9.0], 0x22),
                2,
                &seen,
            );
            let b = shape(
                e,
                [SHAPE_B_SUPPORT, SHAPE_B_CONVERT, SHAPE_B_DIMENSIONS],
                "b",
                [4.0, 5.0, 6.0],
                ([0.0, 0.0, 0.0], 0x33),
                5,
                &seen,
            );
            let matrix = transform(e, PERMUTATION, [10.0 + case.word(0) as f32, 20.0, 30.0]);
            let cache: Ptr<HkpGskCache> = e.new_object();
            args![cache, a, b, matrix].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpgskmanifoldutil_manifold {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskmanifoldutil_manifold;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkgsk_manifold_cleanup() {
        Diff::new(entry!(
            0x00da_d640,
            hkpgskmanifoldutil_manifold::hkgsk_manifold_cleanup(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let manifold = e.mem.alloc(0x30);
            let owner = e.mem.alloc(8);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(table + 0x14, 0x0900_0004);
            e.mem.set_u8(manifold + 2, 2);
            e.mem.set_u16(manifold + 6, 43);
            e.mem.set_u16(manifold + 14, 0xffff);
            e.register_double(0x0900_0004, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![manifold, owner, 7u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn vertex_against_vertex() {
        Diff::new(entry!(0x00da_d6a0, hkpgskmanifoldutil_manifold::vertex_against_vertex(Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                }
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                let simplex = e.mem.alloc(0x20);
                let base = e.mem.alloc(0x140);
                let out = e.mem.alloc(0x50);
                e.mem.set_u8(simplex, 1);
                e.mem.set_u8(simplex + 1, 1);
                e.mem.set_u8(simplex + 5, 16);
                e.mem.set_u8(simplex + 6, 32);
                e.mem.set_f32(base + 4, 0.25);
                e.mem.set_f32(base + 16, 1.0);
                e.mem.set_f32(base + 32, -1.0);
                e.mem.set_f32(base + 0x104, 1.0);
                e.mem.set_f32(base + 0x11c, 4.0+case.word(0) as f32);
                args![simplex, base, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn vertex_against_edge() {
        engine_core::typed::diff::Diff::new(entry!(0x00da_d720, hkpgskmanifoldutil_manifold::vertex_against_edge(Ptr, Ptr, Ptr) -> u64)).havok_float()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                }
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                let simplex = e.mem.alloc(0x20);
                let base = e.mem.alloc(0x140);
                let out = e.mem.alloc(0x50);
                e.mem.set_u8(simplex, 1);
                e.mem.set_u8(simplex + 1, 2);
                e.mem.set_u8(simplex + 5, 16);
                e.mem.set_u8(simplex + 6, 32);
                if case.word(0) == 2 {
                    e.mem.set_f32(base + 8, f32::from_bits(0x3f7f_ffff));
                    e.mem.set_f32(base + 16, 1.5);
                    e.mem.set_f32(base + 32, -1.5);
                    e.mem.set_f32(base + 0x104, 1.0);
                    e.mem.set_f32(base + 0x11c, f32::from_bits(0x3f7f_fffe));
                } else {
                    e.mem.set_f32(base + 4, 0.25);
                    e.mem.set_f32(base + 16, 1.0);
                    e.mem.set_f32(base + 32, -1.0);
                    e.mem.set_f32(base + 0x104, 1.0);
                    e.mem.set_f32(base + 0x11c, 4.0 + case.word(0) as f32);
                }
                args![simplex, base, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn edge_against_vertex() {
        engine_core::typed::diff::Diff::new(entry!(0x00da_d860, hkpgskmanifoldutil_manifold::edge_against_vertex(Ptr, Ptr, Ptr) -> u64)).havok_float()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                }
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                let simplex = e.mem.alloc(0x20);
                let base = e.mem.alloc(0x140);
                let out = e.mem.alloc(0x50);
                e.mem.set_u8(simplex, 2);
                e.mem.set_u8(simplex + 1, 1);
                if case.word(0) == 2 {
                    e.mem.set_u8(simplex + 4, 16);
                    e.mem.set_u8(simplex + 5, 32);
                    e.mem.set_u8(simplex + 6, 0);
                    e.mem.set_f32(base + 8, f32::from_bits(0x3f7f_ffff));
                    e.mem.set_f32(base + 16, 1.5);
                    e.mem.set_f32(base + 32, -1.5);
                    e.mem.set_f32(base + 0x104, 1.0);
                    e.mem.set_f32(base + 0x11c, f32::from_bits(0x3f7f_fffe));
                } else {
                    e.mem.set_u8(simplex + 5, 16);
                    e.mem.set_u8(simplex + 6, 32);
                    e.mem.set_f32(base + 4, 0.25);
                    e.mem.set_f32(base + 16, 1.0);
                    e.mem.set_f32(base + 32, -1.0);
                    e.mem.set_f32(base + 0x104, 1.0);
                    e.mem.set_f32(base + 0x11c, 4.0 + case.word(0) as f32);
                }
                args![simplex, base, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn dispatch_simplex_by_vertex_counts() {
        engine_core::typed::diff::Diff::new(entry!(0x00da_d990, hkpgskmanifoldutil_manifold::dispatch_simplex_by_vertex_counts(Ptr, Ptr, Ptr) -> u32)).havok_float()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                for i in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                    e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
                }
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                let simplex = e.mem.alloc(0x20);
                let base = e.mem.alloc(0x140);
                let out = e.mem.alloc(0x50);
                if case.word(0) == 2 {
                    e.mem.set_u8(simplex, 1);
                    e.mem.set_u8(simplex + 1, 2);
                    e.mem.set_u8(simplex + 5, 16);
                    e.mem.set_u8(simplex + 6, 32);
                    e.mem.set_f32(base + 8, f32::from_bits(0x3f7f_ffff));
                    e.mem.set_f32(base + 16, 1.5);
                    e.mem.set_f32(base + 32, -1.5);
                    e.mem.set_f32(base + 0x104, 1.0);
                    e.mem.set_f32(base + 0x11c, f32::from_bits(0x3f7f_fffe));
                } else {
                    e.mem.set_u8(simplex, 1);
                    e.mem.set_u8(simplex + 1, 1);
                    e.mem.set_u8(simplex + 5, 16);
                    e.mem.set_u8(simplex + 6, 32);
                    e.mem.set_f32(base + 4, 0.25);
                    e.mem.set_f32(base + 16, 1.0);
                    e.mem.set_f32(base + 32, -1.0);
                    e.mem.set_f32(base + 0x104, 1.0);
                    e.mem.set_f32(base + 0x11c, 4.0 + case.word(0) as f32);
                }
                args![base, out, simplex].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpgsk_numeric {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_typed::havok::gsk_contacts::hkpgsk_numeric;
    const ABS_MASK: u32 = 0x0101_7d10;

    const BIG_FLOAT: u32 = 0x0104_da48;

    const FEATURE_TOLERANCE: u32 = 0x010d_51c4;

    const HALF: u32 = 0x0101_6248;

    const MASK_TABLE: u32 = 0x010c_b438;

    const MINUS_ONE: u32 = 0x0101_2054;

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    const BASE: Vec4 = [0.0, 0.0, 0.0, 0.0];

    fn feature_setup(e: &mut Engine) -> (u32, u32) {
        constants(e);
        e.mem.set_f32(FEATURE_TOLERANCE, 1e-6);
        let this = e.mem.alloc(0x200);
        e.mem.set_u32(this + 8, 4);
        e.mem.set_u32(this + 0xc, 4);
        let m = e.mem.alloc(0x40);
        identity_rows(e, m, BASE);
        (this, m)
    }

    fn shapes(e: &mut Engine, support_a: Vec4, support_b: Vec4) -> (u32, u32) {
        let mut make = |address: u32, vertex: Vec4| {
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x38, address);
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape, table);
            e.register_double(address, move |e, a| {
                st(e, a[2], vertex);
                Ret::default()
            });
            shape
        };
        let a = make(0x00ee_0001, support_a);
        let b = make(0x00ee_0002, support_b);
        (a, b)
    }

    fn constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
    }

    fn identity_rows(e: &mut Engine, at: u32, translation: Vec4) {
        st(e, at, [1.0, 0.0, 0.0, 0.0]);
        st(e, at + 0x10, [0.0, 1.0, 0.0, 0.0]);
        st(e, at + 0x20, [0.0, 0.0, 1.0, 0.0]);
        st(e, at + 0x30, translation);
    }

    #[test]
    fn hkp_gsk_get_closest_feature_triangle_scale() {
        let mut e = Engine::new_untyped_for_test();
        e.map(0x0100_0000, 0x0030_0000);
        let (this, transform) = feature_setup(&mut e);
        let (a, b) = shapes(&mut e, BASE, BASE);
        let result = e.mem.alloc(0x10);
        e.mem.set_u32(this, 1);
        e.mem.set_u32(this + 4, 4);
        e.mem.set_u32(this + 0x10, 1);
        super::check_triangle_scale(&mut e, this, 0x00da_ad40, &[this, a, b, transform, result]);
    }

    #[test]
    fn hkp_gsk_get_closest_feature() {
        engine_core::typed::diff::Diff::new(entry!(0x00da_ad40, hkpgsk_numeric::hkp_gsk_get_closest_feature(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),).havok_float()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, m) = feature_setup(e);
                let (point, support_a, support_b) = match case.word(0) {
                    2 => ([1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], BASE),
                    3 => ([1.0, 1.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0], BASE),
                    4 => (
                        [1.3, 0.7, 0.9, 0.0],
                        [2.1, 1.3, 0.9, 0.0],
                        [0.2, 0.1, 0.3, 0.0],
                    ),
                    _ => (BASE, BASE, BASE),
                };
                let (shape_a, shape_b) = shapes(e, support_a, support_b);
                let result = e.mem.alloc(0x10);
                e.mem.set_u32(this, 1);
                let segment = case.word(0)==3;
                e.mem.set_u32(this + 4, if segment {2} else {1});
                if case.word(0)<2 {
                    e.mem.set_u32(this + 0x10, 1+case.word(0));
                }
                st(e,this+0x20,point);
                if segment {
                    st(e,this+0xe0,BASE);
                    st(e,this+0xf0,[2.0,0.0,0.0,0.0]);
                } else if case.word(0) == 4 {
                    st(e, this + 0xe0, support_b);
                }
                args![this, shape_a, shape_b, m, result].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::scalar_havok;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    #[test]
    fn hkp_hinge_constraint_data_set_body_to_notify() {
        Diff::new(
        entry!(0x00cb_e1b0, scalar_havok::hkp_hinge_constraint_data_set_body_to_notify(Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .allow_nan_payloads()
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
    .run()
    .assert_same();
    }

    #[test]
    fn hkp_hinge_constraint_data_get_runtime_info() {
        Diff::new(entry!(
            0x00cb_e1e0,
            scalar_havok::hkp_hinge_constraint_data_get_runtime_info(Ptr, u8, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0), record(e, c.word(0))])
        .run()
        .assert_same();
    }
}
mod hkpgskfagent_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskfagent_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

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

    const GSK_AGENT_UTIL_PROCESS_COLLISION_NO_TIM: u32 = 0x00db_4180;

    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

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

    fn motion(
        e: &mut Engine,
        weight: f32,
        now: [f32; 3],
        before: [f32; 3],
        angular: [f32; 2],
    ) -> u32 {
        let motion = e.mem.alloc(0xb0);
        e.mem.set_f32(motion + 0x5c, weight);
        for (lane, (a, b)) in now.into_iter().zip(before).enumerate() {
            e.mem.set_f32(motion + 0x40 + 4 * lane as u32, a);
            e.mem.set_f32(motion + 0x50 + 4 * lane as u32, b);
        }
        e.mem.set_f32(motion + 0x9c, angular[0]);
        e.mem.set_f32(motion + 0xa0, angular[1]);
        motion
    }

    const GSK_MANIFOLD_REMOVE_POINT: u32 = 0x00da_e220;

    #[test]
    fn hkp_gskf_agent_process_collision() {
        Diff::new(entry!(
            0x00da_cd50,
            hkpgskfagent_scene::hkp_gskf_agent_process_collision(Ptr, u32, u32, u32, u32)
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let last_time: f32 = 6.0;
            let tolerance: f32 = 0.5;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (_stream, _records) = monitor(e, 0x100);
            let log = new_log();
            log_double(e, &log, TRANSFORM_SET_MUL_INVERSE_MUL, 0);
            log_double(e, &log, GSK_AGENT_UTIL_PROCESS_COLLISION_NO_TIM, 0);
            let fractional = case.word(0) == 2;
            let motion_a = if fractional {
                motion(e, 0.7, [1.3, 2.7, 3.1], [0.2, 0.3, 0.4], [1.3, 0.9])
            } else {
                motion(e, 2.0, [1.0, 2.0, 3.0], [0.0; 3], [1.0, 1.0])
            };
            let motion_b = if fractional {
                motion(e, 0.3, [0.4, 0.5, 0.6], [0.9, 0.1, 0.2], [0.6, 1.1])
            } else {
                motion(e, 0.0, [0.0; 3], [0.0; 3], [0.0; 2])
            };
            let body_a = e.mem.alloc(0x10);
            e.mem.set_u32(body_a + 8, motion_a);
            let body_b = e.mem.alloc(0x10);
            e.mem.set_u32(body_b + 8, motion_b);
            let this = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x18, last_time);
            e.mem
                .set_f32(this + 0x20, if fractional { 0.7 } else { 1.0 });
            e.mem
                .set_f32(this + 0x2c, if fractional { 10.3 } else { 10.0 });
            let input = e.mem.alloc(0x60);
            e.mem.set_f32(input + 8, tolerance);
            e.mem.set_f32(input + 0x50, 5.0);
            e.mem.set_f32(input + 0x54, 7.0);
            e.mem
                .set_f32(input + 0x58, if fractional { 1.0 / 3.0 } else { 1.0 });
            args![this, body_a, body_b, input, 0x7000u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gskf_agent_remove_point() {
        Diff::new(entry!(
            0x00da_e340,
            hkpgskfagent_scene::hkp_gskf_agent_remove_point(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            log_double(e, &log, GSK_MANIFOLD_REMOVE_POINT, 0);
            let manifold = e.mem.alloc(0x80);
            e.mem.set_u8(manifold, 2);
            e.mem.set_u8(manifold + 1, 1);
            e.mem.set_u8(manifold + 2, 3);
            for (word, value) in [0x10, 0x11, 0x20, 0x21, 0x30, 0x31, 0xa0, 0xa1, 0xa2]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(manifold + 4 + 4 * word as u32, value);
            }
            args![manifold, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkphingeconstraintdata_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkphingeconstraintdata_scene;
    use engine_typed::havok::HAVOK;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    fn set_constants(e: &mut Engine) {
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn hkp_hinge_constraint_data_set_in_body_space() {
        Diff::new(entry!(
            0x00cb_e400,
            hkphingeconstraintdata_scene::hkp_hinge_constraint_data_set_in_body_space(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            set_constants(e);
            let this = e.mem.alloc(0x100);
            let [pivot_a, pivot_b, axis_a, axis_b] = [0; 4].map(|_| e.mem.alloc(0x10));
            store_vec(e, pivot_a, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, pivot_b, [5.0, 6.0, 7.0, 8.0]);
            store_vec(e, axis_a, [0.0, 0.0, 2.0, 0.5]);
            store_vec(e, axis_b, [3.0 + case.word(0) as f32, 2.0, 1.0, 0.0]);
            args![this, pivot_a, pivot_b, axis_a, axis_b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpkdtreecollidableraycaster_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpkdtreecollidableraycaster_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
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

    const MINUS_ONE_F32: u32 = 0x0101_2054;

    const ONE_F32: u32 = 0x0101_2068;

    fn candidate(e: &mut Engine, log: &Log) -> (u32, u32) {
        let object = logging_object(e, log, OBJECT);
        let transform = e.mem.alloc(0x40);
        for (n, row) in ROWS.iter().enumerate() {
            store_vec(e, transform + 0x10 * n as u32, *row);
        }
        store_vec(e, transform + 0x30, TRANSLATION);
        let candidate = e.mem.alloc(0x10);
        e.mem.set_u32(candidate, object);
        e.mem.set_u32(candidate + 8, transform);
        (candidate, object)
    }

    fn setup(e: &mut Engine, log: &Log, filter_object: u32, other: u32) -> Setup {
        constants(e);
        let (candidate, _) = candidate(e, log);
        let ray = e.mem.alloc(0x30);
        store_vec(e, ray, [11.0, 22.0, 33.0, 0.0]);
        store_vec(e, ray + 0x10, [21.0, 32.0, 43.0, 0.0]);
        e.mem.set_u32(ray + 0x24, 0xf11f);
        let hit = e.mem.alloc(0x60);
        store_vec(e, hit, [1.0, 2.0, 3.0, 0.0]);
        e.mem.set_f32(hit + 0x10, 0.5);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 4, ray);
        e.mem.set_u32(this + 8, filter_object);
        e.mem.set_u32(this + 0xc, 0x77);
        e.mem.set_u32(this + 0x10, hit);
        e.mem.set_u32(this + 0x14, other);
        let result = e.mem.alloc(4);
        e.mem.set_u8(result, 0xee);
        Setup {
            this,
            candidate,
            result,
        }
    }

    const OBJECT: u32 = 0x0900_0000;

    const ROWS: [Vec4; 3] = [
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
    ];

    struct Setup {
        this: u32,
        candidate: u32,
        result: u32,
    }

    const TRANSLATION: Vec4 = [1.0, 2.0, 3.0, 0.0];

    fn constants(e: &mut Engine) {
        e.mem.set_f32(ONE_F32, 1.0);
        e.mem.set_f32(MINUS_ONE_F32, -1.0);
        for lane in 0..4 {
            e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
        }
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

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    fn bundle_setup(e: &mut Engine, log: &Log, filter_object: u32, held: [f32; 4]) -> Setup {
        constants(e);
        let (candidate, _) = candidate(e, log);
        let rays = e.mem.alloc(0xc0);
        for i in 0..4u32 {
            let f = i as f32;
            store_vec(e, rays + 0x30 * i, [f + 1.0, f + 10.0, f + 20.0, 0.0]);
            store_vec(
                e,
                rays + 0x30 * i + 0x10,
                [f + 100.0, f + 200.0, f + 300.0, 0.0],
            );
        }
        e.mem.set_u32(rays + 0x24, 0xf11f);
        let hits = e.mem.alloc(0x180);
        for (i, fraction) in held.into_iter().enumerate() {
            e.mem.set_f32(hits + 0x60 * i as u32 + 0x10, fraction);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 4, rays);
        e.mem.set_u32(this + 8, filter_object);
        e.mem.set_u32(this + 0xc, 0x77);
        e.mem.set_u32(this + 0x10, hits);
        Setup {
            this,
            candidate,
            result: 0,
        }
    }

    fn lane_vector(e: &mut Engine, signs: [u32; 4]) -> u32 {
        let mask = e.mem.alloc(0x10);
        store_bits(e, mask, signs);
        mask
    }

    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn hkp_kd_tree_collidable_raycaster_add_mid_phase_hit() {
        Diff::new(entry!(0x00d9_7a40, hkpkdtreecollidableraycaster_scene::hkp_kd_tree_collidable_raycaster_add_mid_phase_hit(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,3])]).setup(|e,case|{
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            let mode = case.word(0);
            let filter = if mode == 3 {
                let f = logging_object(e, &log, 0x0910_0000);
                e.register_double(0x0910_0004, |e, a| {
                    e.mem.set_u8(a[1], 1);
                    a[1].into_ret()
                });
                f
            } else {
                0
            };
            let s = setup(e, &log, filter, 0);
            if mode < 2 {
                e.mem.set_u32(s.candidate, 0);
            } else {
                e.register_double(OBJECT + 0x20, |e, a| {
                    e.mem.set_u8(a[1], 1);
                    Ret::default()
                });
            }
            args![s.this, s.result, s.candidate].to_vec()
        }).run().assert_same();
    }

    #[test]
    fn hk_kd_tree_collidable_ray_bundle_caster_add_mid_phase_hit() {
        Diff::new(entry!(0x00d9_7c90, hkpkdtreecollidableraycaster_scene::hk_kd_tree_collidable_ray_bundle_caster_add_mid_phase_hit(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2])]).setup(|e,case|{
            e.map(0x0100_0000, 0x0030_0000);
            let log = new_log();
            let mode = case.word(0);
            let s = bundle_setup(e, &log, 0, [1.0; 4]);
            if mode < 2 {
                e.mem.set_u32(s.candidate, 0);
            } else {
                e.register_double(OBJECT + 0x28, |e, a| {
                    for hit in 0..4u32 {
                        let rec = a[3] + 0x50 * hit;
                        store_vec(e, rec, [0.25, -0.5, 0.75, 0.0]);
                        e.mem.set_f32(rec + 0x10, 0.375);
                        for word in 0..12u32 {
                            e.mem.set_u32(rec + 0x14 + 4 * word, 0x200 + hit * 0x10 + word);
                        }
                    }
                    Ret::default()
                });
            }
            let mask = lane_vector(e, [if mode == 1 { 0 } else { u32::MAX }; 4]);
            args![s.this, s.candidate, mask].to_vec()
        }).run().assert_same();
    }
}
mod hkpgskbaseagent_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskbaseagent_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MINUS_ONE: u32 = 0x0101_2054;

    fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (i, lane) in value.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    const GSK_INIT_OTHER: u32 = 0x00da_fcd0;

    const GSK_INIT_TYPE_3: u32 = 0x00da_fe70;

    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    fn body(e: &mut Engine, shape_type: u32, motion: u32, parent: u32, value: f32) -> u32 {
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, shape_type);
        let b = e.mem.alloc(0x60);
        e.mem.set_u32(b, shape);
        e.mem.set_u32(b + 8, motion);
        e.mem.set_u32(b + 0xc, parent);
        e.mem.set_f32(b + 0x4c, value);
        b
    }

    #[test]
    fn stores_the_constant_and_clears_sixteen_bytes() {
        Diff::new(entry!(
            0x00da_beb0,
            hkpgskbaseagent_sdk::stores_the_constant_and_clears_sixteen_bytes(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0101_2000, 0x1000);
            e.set_global(0x0101_2054, 0.25f32);
            let this = e.mem.alloc(0x40);
            e.mem.write(this, &[0x55; 0x40]);
            args![this, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gsk_base_agent_warp_time() {
        Diff::new(entry!(
            0x00da_bed0,
            hkpgskbaseagent_sdk::hkp_gsk_base_agent_warp_time(Ptr, f32, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(MINUS_ONE, -1.0);
            let this = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x18, 2.5);
            set_lanes(e, this + 0x20, [1.0, 2.0, 3.0, 4.0]);
            args![this, 2.5f32 + case.word(0) as f32, 7.0f32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gsk_base_agent_hkp_gsk_base_agent() {
        Diff::new(entry!(0x00da_bf10, hkpgskbaseagent_sdk::hkp_gsk_base_agent_hkp_gsk_base_agent(Ptr, Ptr, Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        e.mem.set_f32(MINUS_ONE, -1.0);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        log_double(e, &log, TRANSFORM_SET_MUL_INVERSE_MUL, 0);
        log_double(e, &log, GSK_INIT_TYPE_3, 0);
        log_double(e, &log, GSK_INIT_OTHER, 0);
        let root_a = body(e, 1, 0x100, 0, 5.0);
        let a = body(e, 1, 0x1000, root_a, 99.0);
        let root_b = body(e, 1, 0x200, 0, 2.0);
        let b = body(e, 3, 0x2000, root_b, 99.0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x20, 0xdead);
args![this, a, b, 0x77u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpgskfagent_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpgskfagent_sdk;
    use engine_typed::havok::HAVOK;
    fn object_with_ids_00dacb20(e: &mut Engine, ids: &[u16]) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u8(object + 0x32, ids.len() as u8);
        for (index, id) in ids.iter().enumerate() {
            let at = object + 0x34 + 8 * index as u32;
            e.mem.set_u8(at, 0x55);
            e.mem.set_u8(at + 1, 0x55);
            e.mem.set_u16(at + 2, *id);
        }
        object
    }

    #[test]
    fn answers_the_count_when_the_id_is_missing() {
        Diff::new(entry!(0x00da_cb20, hkpgskfagent_sdk::answers_the_count_when_the_id_is_missing(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let object = object_with_ids_00dacb20(e, &[10, 20, 30]);
args![object, 99u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_id_in_the_first_free_entry() {
        Diff::new(entry!(0x00da_cb60, hkpgskfagent_sdk::stores_the_id_in_the_first_free_entry(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let object = object_with_ids_00dacb20(e, &[10, 0xffff, 0xffff]);
args![object, 0x7_0042u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn clears_the_two_bytes_of_the_entry_with_the_id() {
        Diff::new(entry!(0x00da_cba0, hkpgskfagent_sdk::clears_the_two_bytes_of_the_entry_with_the_id(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let object = object_with_ids_00dacb20(e, &[10, 20, 30]);
args![object, 30u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpgsk_service {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_typed::havok::gsk_contacts::hkpgsk_service;
    const ABS_MASK: u32 = 0x0101_7d10;

    const BIG_FLOAT: u32 = 0x0104_da48;

    const HALF: u32 = 0x0101_6248;

    const MASK_TABLE: u32 = 0x010c_b438;

    const MINUS_ONE: u32 = 0x0101_2054;

    const NEAR_ZERO: u32 = 0x010c_6090;

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const TIE_FACTOR: u32 = 0x0102_90f8;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    const BASE: Vec4 = [0.0, 0.0, 0.0, 0.0];

    const RIGHT: Vec4 = [1.0, 0.0, 0.0, 0.0];

    const UP: Vec4 = [0.0, 1.0, 0.0, 0.0];

    fn constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
    }

    fn triangle(e: &mut Engine, at: u32, p0: Vec4, p1: Vec4, p2: Vec4) {
        st(e, at, p0);
        st(e, at + 0x10, p1);
        st(e, at + 0x20, p2);
    }

    #[test]
    fn find_closest_triangle() {
        engine_core::typed::diff::Diff::new(
            entry!(0x00da_8fb0, hkpgsk_service::find_closest_triangle(Ptr, Ptr, f32) -> i32),
        )
        .havok_float()
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            constants(e);
            e.mem.set_f32(NEAR_ZERO, f32::from_bits(0x3586_37be));
            e.mem
                .set_f64(TIE_FACTOR, f64::from_bits(0x3ff1_9999_a000_0000));
            let tri = e.mem.alloc(0x40);
            let point = e.mem.alloc(0x10);
            if case.word(0) == 2 {
                triangle(e, tri, BASE, [1.1, 0.0, 0.0, 0.0], [0.0, 1.3, 0.0, 0.0]);
                st(e, tri + 0x30, [0.0, 0.0, 1.7, 0.0]);
                st(e, point, [0.3, 0.7, 2.9, 0.0]);
                args![tri, point, 0.6f32.to_bits()].to_vec()
            } else {
                triangle(e, tri, BASE, RIGHT, UP);
                st(e, tri + 0x30, [0.0, 0.0, 1.0, 0.0]);
                let one = 1.0f32.to_bits();
                st(e, point, [case.word(0) as f32, 0.0, 1.0, 0.0]);
                args![tri, point, one].to_vec()
            }
        })
        .run()
        .assert_same();
    }
}
mod hkphavoksnapshot_snapshot_encoding {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkphavoksnapshot_snapshot_encoding;
    #[test]
    fn hkp_havok_snapshot_save_under_root_level() {
        Diff::new(entry!(0x00cc_0bc0, hkphavoksnapshot_snapshot_encoding::hkp_havok_snapshot_save_under_root_level(Ptr, u32, u32, u32, u32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])])
            .setup(|e,case| {
                let router = e.mem.alloc(32);
                let data = e.mem.alloc(12);
                let out = e.mem.alloc(4);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x00c9_0940, move |e, a| {
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, 0x8000_0001);
                    Ret::default()
                });
                e.register_double(0x00cc_0b50, |e, a| {
                    e.mem.set_u8(a[0], 1);
                    a[0].into_ret()
                });
                e.register_double(0x00cb_0a60, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00cb_0c00, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00cb_0c10, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d4_6d40, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d4_7770, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d4_77a0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![out, 0x1111u32+case.word(0), 0x2222u32, 3u32, 1u32, 0u32].to_vec()
            }).run()
            .assert_same();
    }
}
mod hkpheightfieldagent_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkpheightfieldagent_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const REGISTER_AGENT: u32 = 0x00cf_bbe0;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const ALLOCATOR: u32 = 0x0950_0000;

    const COLLECTOR: u32 = 0x0920_0000;

    const MOVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];

    const ROWS_A: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];

    const ROWS_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];

    type Requests = Rc<RefCell<Vec<Vec<u32>>>>;

    const SHAPE_A: u32 = 0x0900_0000;

    const SHAPE_B: u32 = 0x0910_0000;

    const SPHERES: [Vec4; 3] = [
        [1.0, 2.0, 3.0, 0.5],
        [4.0, 5.0, 6.0, 0.25],
        [7.0, 8.0, 9.0, 0.125],
    ];

    fn capture(e: &mut Engine, address: u32, eax: u32, blocks: &'static [(usize, u32)]) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let words = blocks
                .iter()
                .map(|&(index, len)| (0..len / 4).map(|n| e.mem.u32(a[index] + 4 * n)).collect())
                .collect();
            sink.borrow_mut().push((a.to_vec(), words));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    type Seen = crate::Observations<(Vec<u32>, Vec<Vec<u32>>)>;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn registration_builds_the_agent_entries_for_the_height_field_pair() {
        Diff::new(entry!(0x00d3_21e0, hkpheightfieldagent_utility::registration_builds_the_agent_entries_for_the_height_field_pair(Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])])
            .setup(|e,case|{

        let distances: &[f32] = &[];


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        monitor(e, 0x400);
        let stack = e.mem.alloc(0x1000);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            for (row, value) in MOVE.into_iter().enumerate() {
                store_vec(e, a[0] + 0x10 * row as u32, value);
            }
            Ret::default()
        });
        let spheres = e.mem.alloc(0x40);
        for (n, sphere) in SPHERES.into_iter().enumerate() {
            store_vec(e, spheres + 0x10 * n as u32, sphere);
        }
        let shape_a = logging_object(e, &log, SHAPE_A);
        log_double(e, &log, SHAPE_A + 0x2c, distances.len() as u32);
        log_double(e, &log, SHAPE_A + 0x30, spheres);
        let shape_b = logging_object(e, &log, SHAPE_B);
        let requests: Requests = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&requests);
        let answers = distances.to_vec();
        e.register_double(SHAPE_B + 0x2c, move |e, a| {
            let request = vec![
                e.mem.u32(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
                a[2],
            ];
            sink.borrow_mut().push(request);
            for (n, distance) in answers.iter().enumerate() {
                store_vec(e, a[2] + 0x10 * n as u32, [1.0, 0.0, 0.0, *distance]);
            }
            Ret::default()
        });
        logging_object(e, &log, COLLECTOR);
        let mut bodies = [0u32; 2];
        for (body, (shape, rows)) in bodies
            .iter_mut()
            .zip([(shape_a, ROWS_A), (shape_b, ROWS_B)])
        {
            let motion = e.mem.alloc(0x40);
            for (row, value) in rows.into_iter().enumerate() {
                store_vec(e, motion + 0x10 * row as u32, value);
            }
            *body = e.mem.alloc(0x10);
            e.mem.set_u32(*body, shape);
            e.mem.set_u32(*body + 8, motion);
        }
        let input = e.mem.alloc(0x100);
        e.mem.set_f32(input + 8, 1.0);
        store_vec(e, input + 0x50, [4.0, 8.0, 16.0, 2.0]);
        e.mem.set_f32(input + 0x60, 3.0);

        let _seen = capture(e, REGISTER_AGENT, 0, &[(1, 0x14)]);
args![0xd15bu32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkphingeconstraintdata_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::gsk_contacts::hkphingeconstraintdata_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ZERO_F32: u32 = 0x0101_1d78;

    const THREE_F32: u32 = 0x0101_7718;

    const HALF_F32: u32 = 0x0101_6248;

    pub(crate) const ROTATE_VECTOR: u32 = 0x004b_4ab0;

    pub(crate) const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn set_constants(e: &mut Engine) {
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
    }

    fn vector_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|lane| e.mem.u32(a[2] + 4 * lane)));
            log.borrow_mut().push((address, words));
            Ret::default()
        });
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn the_unnamed_setter_rotates_the_axis_and_the_two_built() {
        Diff::new(entry!(
            0x00cb_e240,
            hkphingeconstraintdata_utility::the_unnamed_setter_rotates_the_axis_and_the_two_built(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            set_constants(e);
            let log = new_log();
            vector_double(e, &log, ROTATE_VECTOR);
            vector_double(e, &log, SET_TRANSFORMED_INVERSE_POS);
            let this = e.mem.alloc(0x100);
            let axis = e.mem.alloc(0x10);
            store_vec(e, axis, [0.0, 0.0, 2.0, 0.0]);
            let pivot = e.mem.alloc(0x10);
            let (transform_a, transform_b) = (0x1000u32 + case.word(0), 0x2000u32);
            args![this, transform_a, transform_b, pivot, axis].to_vec()
        })
        .run()
        .assert_same();
    }
}

fn check_triangle_scale(e: &mut engine_core::Engine, this: u32, caller: u32, args: &[u32]) {
    use engine_core::prelude::*;
    let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = std::rc::Rc::clone(&calls);
    e.register_double(0x00da_8fb0, move |_, a| {
        seen.borrow_mut().push(a.to_vec());
        Ret {
            eax: u32::MAX,
            ..Ret::default()
        }
    });
    e.call(caller, args);
    assert_eq!(
        *calls.borrow(),
        [vec![this + 0xa0, this + 0x20, 1.0f32.to_bits()]]
    );
}
