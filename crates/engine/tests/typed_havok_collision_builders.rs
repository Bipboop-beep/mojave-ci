//! Differential fixtures for Havok collision and constraint building.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const MAX_FLOAT_BITS: u64 = 0x47ef_fffd_c000_0000;
const LIMIT_SCALE_BITS: u64 = 0x3fa9_9999_a000_0000;
const TINY_BITS: u64 = 0x3c9c_d2b2_a000_0000;

fn fill_6b(e: &mut engine_core::Engine, addr: u32, len: u32) {
    let mut off = 0u32;
    while off + 4 <= len {
        e.mem.set_u32(addr + off, 0x6b6b_6b6b);
        off += 4;
    }
    while off < len {
        e.mem.set_u8(addr + off, 0x6b);
        off += 1;
    }
}
mod hkpboxshape_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpboxshape_agent;
    use engine_typed::havok::collision_builders::HkpBoxShape;
    use engine_typed::havok::HAVOK;
    const CORNER_SIGNS: u32 = 0x010c_7030;
    const HALF_EXTENTS: u32 = 0x20;
    const MINUS_ONE: u32 = 0x0101_2054;
    const SIGN_MASK: u32 = 0x010c_44d0;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    const SIGNS: [[f32; 4]; 8] = [
        [1.0, 1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0, 1.0],
        [-1.0, -1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0, 1.0],
        [-1.0, 1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0, 1.0],
        [-1.0, -1.0, -1.0, 1.0],
    ];

    fn the_box(e: &mut Engine) -> Ptr<HkpBoxShape> {
        let this = e.new_object::<HkpBoxShape>();
        store_vec(e, this.addr() + HALF_EXTENTS, [1.0, 2.0, 3.0, 4.0]);
        e.set(this, HkpBoxShape::m_radius, 0.5);
        this
    }

    fn vector_at(e: &mut Engine, v: Vec4) -> Ptr {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        Ptr::new(address)
    }

    #[test]
    fn hkp_box_shape_get_supporting_vertex_impl() {
        Diff::new(entry!(
            0x00c9_dc40,
            hkpboxshape_agent::hkp_box_shape_get_supporting_vertex_impl(Ptr<HkpBoxShape>, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            let out = e.mem.alloc(16);

            let direction = vector_at(
                e,
                [0, 1, 2, 3].map(|lane| {
                    if case.word(0) & (1 << lane) != 0 {
                        -1.0
                    } else {
                        1.0
                    }
                }),
            );
            args![this, direction, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bounding_volume_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbvagent_agent;
    use engine_typed::havok::collision_builders::hkpbvagent_forward;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const CREATE_BV: u32 = 0x0920_0100;
    const CREATE_CHILD: u32 = 0x0920_0000;
    const FIRST: u32 = 0x0900_0000;

    struct Fixture {
        log: Log,
        this: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
        output: u32,
    }
    fn fixture(e: &mut Engine) -> Fixture {
        let log = new_log();
        monitor(e, 0x100);
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, first);
        let bv_shape = shape(e, TYPE_BV, 0, 0);
        let child_shape = shape(e, TYPE_CHILD, 0, 0);
        let shape_a = shape(e, 5, bv_shape, child_shape);
        let shape_b = shape(e, TYPE_OTHER, 0, 0);
        let body_a = body(e, shape_a, 0x1234);
        let body_b = body(e, shape_b, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, CREATE_CHILD, second);
        log_double(e, &log, CREATE_BV, first);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
        set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
        set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
        set_entry(e, dispatcher, 3, 0, CREATE_BV);
        for slot in [4, 8, 0xc] {
            log_double(e, &log, STATIC_BV + slot, 0);
            log_double(e, &log, STATIC_CHILD + slot, 0);
            set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
            set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
        }
        let output = e.mem.alloc(0x3100);
        e.mem.set_u32(output + 4, 0xabc0);
        Fixture {
            log,
            this,
            body_a,
            body_b,
            input,
            output,
        }
    }

    const SECOND: u32 = 0x0910_0000;
    const STATIC_BV: u32 = 0x0920_0200;
    const STATIC_CHILD: u32 = 0x0920_0300;
    const THIS: u32 = 0x0930_0000;
    const TYPE_BV: u32 = 2;
    const TYPE_CHILD: u32 = 3;
    const TYPE_OTHER: u32 = 7;

    fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }

    fn input(e: &mut Engine) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x1000);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(input, dispatcher);
        (input, dispatcher)
    }

    fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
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

    fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn set_entry(e: &mut Engine, dispatcher: u32, index: u8, slot: u32, function: u32) {
        e.mem.set_u32(
            dispatcher + 0x9a0 + u32::from(index) * 0x14 + slot,
            function,
        );
    }

    fn set_matrix(e: &mut Engine, dispatcher: u32, offset: u32, types: (u32, u32), index: u8) {
        e.mem
            .set_u8(dispatcher + offset + (types.0 << 5) + types.1, index);
    }

    fn shape(e: &mut Engine, shape_type: u32, bv: u32, child: u32) -> u32 {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, shape_type);
        e.mem.set_u32(shape + 0x10, bv);
        e.mem.set_u32(shape + 0x18, child);
        shape
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn probe(
        e: &mut Engine,
        log: &Log,
        address: u32,
        body_index: usize,
        flag: Option<(usize, u32)>,
    ) -> Bodies {
        let bodies: Bodies = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&bodies);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let words = (0..4)
                .map(|word| e.mem.u32(a[body_index] + 4 * word))
                .collect::<Vec<u32>>();
            seen.borrow_mut().push(words);
            if let Some((index, offset)) = flag {
                e.mem.set_u8(a[index] + offset, 1);
            }
            Ret::default()
        });
        bodies
    }

    type Bodies = Rc<RefCell<Vec<Vec<u32>>>>;

    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    const REGISTER_AGENT: u32 = 0x00cf_bbe0;

    #[test]
    fn constructor_makes_the_first_agent_for_the_bounding_volume() {
        Diff::new(entry!(
            0x00d4_53d0,
            hkpbvagent_agent::constructor_makes_the_first_agent_for_the_bounding_volume(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,0x77])])
        .setup(|e, case| {



        e.map(0x0100_0000, 0x0030_0000);

        let f = fixture(e);
        let _bodies = probe(e, &f.log, CREATE_BV, 0, None);
        let agent = e.mem.alloc(0x14);
        e.mem.set_u32(agent + 0x10, 0x99);
args![agent, f.body_a, f.body_b, f.input, case.word(0)].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_process_collision() {
        Diff::new(entry!(
            0x00d4_54c0,
            hkpbvagent_agent::hkp_bv_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let f = fixture(e);
            let _check = probe(
                e,
                &f.log,
                FIRST + 0xc,
                1,
                (case.word(0) != 0).then_some((4, 4)),
            );
            let _bodies = probe(e, &f.log, SECOND + 0x18, 1, None);
            args![f.this, f.body_a, f.body_b, f.input, f.output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_linear_cast() {
        Diff::new(entry!(
            0x00d4_5660,
            hkpbvagent_agent::hkp_bv_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let f = fixture(e);
            let seen: Bodies = Rc::new(RefCell::new(Vec::new()));
            let copies = Rc::clone(&seen);
            let log = Rc::clone(&f.log);
            let hit = case.word(0) != 0;
            e.register_double(FIRST + 0x14, move |e, a| {
                log.borrow_mut().push((FIRST + 0x14, a.to_vec()));
                copies.borrow_mut().push(words(e, a[4], 12));

                if hit {
                    e.mem.set_u8(a[4] + 8, 1);
                }
                Ret::default()
            });
            args![f.this, f.body_a, f.body_b, f.input, 0xc1u32, 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_linear_cast_goes_through_the_static_table() {
        Diff::new(entry!(
            0x00d4_5800,
            hkpbvagent_agent::static_linear_cast_goes_through_the_static_table(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let f = fixture(e);
            let _bv = probe(
                e,
                &f.log,
                STATIC_BV + 0xc,
                0,
                (case.word(0) != 0).then_some((3, 8)),
            );
            let _child = probe(e, &f.log, STATIC_CHILD + 0xc, 0, None);
            args![f.body_a, f.body_b, f.input, 0xc1u32, 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registration_hands_the_dispatcher_both_entries() {
        Diff::new(entry!(
            0x00d4_5f80,
            hkpbvagent_agent::registration_hands_the_dispatcher_both_entries(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x0777_0000, 0x0123_4000])])
        .goes_by_address(&[0x00cf_bbe0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Bodies = Rc::new(RefCell::new(Vec::new()));
            let copies = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend_from_slice(a);
                copies.borrow_mut().push(entry);
                Ret::default()
            });
            args![case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn hkp_bv_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d4_5970,
            hkpbvagent_forward::hkp_bv_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let second_slot = 0x10;
            e.map(0x0100_0000, 0x0030_0000);

            let f = fixture(e);
            probe(
                e,
                &f.log,
                FIRST + 0xc,
                1,
                (case.word(0) != 0).then_some((4, 4)),
            );
            let _bodies = probe(e, &f.log, SECOND + second_slot, 1, None);
            args![f.this, f.body_a, f.body_b, f.input, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_point_queries_use_their_table_slots_1() {
        Diff::new(entry!(
            0x00d4_5af0,
            hkpbvagent_forward::static_point_queries_use_their_table_slots_1(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let second_slot = 8;
            e.map(0x0100_0000, 0x0030_0000);

            let f = fixture(e);
            probe(
                e,
                &f.log,
                STATIC_BV + 4,
                0,
                (case.word(0) != 0).then_some((3, 4)),
            );
            let _child = probe(e, &f.log, STATIC_CHILD + second_slot, 0, None);
            args![f.body_a, f.body_b, f.input, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d4_5c50,
            hkpbvagent_forward::hkp_bv_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let second_slot = 0xc;
            e.map(0x0100_0000, 0x0030_0000);

            let f = fixture(e);
            probe(
                e,
                &f.log,
                FIRST + 0xc,
                1,
                (case.word(0) != 0).then_some((4, 4)),
            );
            let _bodies = probe(e, &f.log, SECOND + second_slot, 1, None);
            args![f.this, f.body_a, f.body_b, f.input, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_point_queries_use_their_table_slots_2() {
        Diff::new(entry!(
            0x00d4_5dd0,
            hkpbvagent_forward::static_point_queries_use_their_table_slots_2(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let second_slot = 4;
            e.map(0x0100_0000, 0x0030_0000);

            let f = fixture(e);
            probe(
                e,
                &f.log,
                STATIC_BV + 4,
                0,
                (case.word(0) != 0).then_some((3, 4)),
            );
            let _child = probe(e, &f.log, STATIC_CHILD + second_slot, 0, None);
            args![f.body_a, f.body_b, f.input, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpbroadphaseviewer_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbroadphaseviewer_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_DESTRUCT: u32 = 0x00dd_cc60;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_LISTENER: u32 = 0x00c9_18e0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const SLOT_DESTRUCT: u32 = 0x0900_0405;
    const SLOT_FREE: u32 = 0x0900_0402;

    #[test]
    fn the_destructor_unregisters_destroys_and_frees() {
        Diff::new(entry!(
            0x00d6_ac40,
            hkpbroadphaseviewer_dispatch::the_destructor_unregisters_destroys_and_frees(Ptr)
        ))
        .goes_by_address(&[0x00c9_18e0, 0x00c8_5750, 0x00dd_cc60])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            for address in [REMOVE_LISTENER, BASE_DESTRUCT, SLOT_DESTRUCT, SLOT_FREE] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let free_table = e.mem.alloc(0x40);
            e.mem.set_u32(free_table + 0x10, SLOT_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, free_table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let world = e.mem.alloc(0x80);
            let list = e.mem.alloc(0x10);
            e.mem.set_u32(list, 0xa000);
            e.mem.set_u32(list + 4, 0xa001);
            e.mem.set_u32(world + 0x6c, list);
            e.mem.set_u32(world + 0x70, 2);
            let element_table = e.mem.alloc(0x10);
            e.mem.set_u32(element_table, SLOT_DESTRUCT);
            let boxes = e.mem.alloc(0x200);
            for i in 0..3 {
                e.mem.set_u32(boxes + 0x80 * i, element_table);
            }
            let viewer = e.mem.alloc(0x80);
            e.mem.set_u32(viewer + 0x24, world);
            e.mem.set_u32(viewer + 0x2c, boxes);
            e.mem.set_u32(viewer + 0x30, case.word(0));
            e.mem.set_u32(viewer + 0x34, 5);
            args![viewer].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpboxshape_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpboxshape_geometry;
    use engine_typed::havok::collision_builders::HkpBoxShape;
    use engine_typed::havok::HAVOK;
    const CORNER_SIGNS: u32 = 0x010c_7030;
    const HALF_EXTENTS: u32 = 0x20;
    const MINUS_ONE: u32 = 0x0101_2054;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    const SIGNS: [[f32; 4]; 8] = [
        [1.0, 1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0, 1.0],
        [-1.0, -1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0, 1.0],
        [-1.0, 1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0, 1.0],
        [-1.0, -1.0, -1.0, 1.0],
    ];

    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }

    fn the_box(e: &mut Engine) -> Ptr<HkpBoxShape> {
        let this = e.new_object::<HkpBoxShape>();
        store_vec(e, this.addr() + HALF_EXTENTS, [1.3, 2.1, 2.7, 3.3]);
        e.set(this, HkpBoxShape::m_radius, 0.3);
        this
    }

    #[test]
    fn hkp_box_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00c9_de40,
            hkpboxshape_geometry::hkp_box_shape_cast_ray_impl(
                Ptr<HkpBoxShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let (from, to, hit_fraction) = (
                [-3.37, 0.7, -0.4, 0.0],
                [4.13, -0.9, 1.3, 0.0],
                case.word(0) as f32 * 0.25,
            );

            let this = the_box(e);
            let _stream = profile_stream(e);
            let input = e.mem.alloc(0x30);
            crate::fill_6b(e, input, 0x30);
            store_vec(e, input, from);
            store_vec(e, input + 0x10, to);
            let output = e.mem.alloc(0x50);
            crate::fill_6b(e, output, 0x50);
            e.mem.set_f32(output + 0x10, hit_fraction);
            e.mem.set_u32(output + 0x40, 3);
            let result = e.mem.alloc(8);
            crate::fill_6b(e, result, 8);
            args![this, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpbreakableconstraintdata_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbreakableconstraintdata_group;
    use std::rc::Rc;
    const BUILD_ATOMS: u32 = 0x00d6_f2b0;
    const X87_SQRT: u32 = 0x00ec_6040;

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

    const REMOVE_WHEN_BROKEN: u32 = 0x24;
    const REVERT_VELOCITY: u32 = 0x25;
    const RUNTIME_COUNT: u32 = 0x1e;
    const RUNTIME_OFFSET: u32 = 0x1c;
    const THRESHOLD: u32 = 0x20;
    const WRAPPED: u32 = 0x18;

    fn data(e: &mut Engine, wrapped: u32, count: u16, threshold: f32, options: [u8; 2]) -> u32 {
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data + WRAPPED, wrapped);
        e.mem.set_u16(data + RUNTIME_OFFSET, 0x40);
        e.mem.set_u16(data + RUNTIME_COUNT, count);
        e.mem.set_f32(data + THRESHOLD, threshold);
        e.mem.set_u8(data + REMOVE_WHEN_BROKEN, options[0]);
        e.mem.set_u8(data + REVERT_VELOCITY, options[1]);
        data
    }

    const WORLD_REMOVE_CONSTRAINT: u32 = 0x00c9_7e80;

    fn params(e: &mut Engine) -> Params {
        let params = e.mem.alloc(0x80);
        let runtime = e.mem.alloc(0x100);
        let world = e.mem.alloc(0x20);
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 8, world);
        let instance = e.mem.alloc(0x40);
        e.mem.set_u32(instance + 0x14, owner);
        let body_a = e.mem.alloc(0x40);
        let body_b = e.mem.alloc(0x40);
        for word in 0..12 {
            e.mem.set_f32(body_a + 0x10 + 4 * word, 1.0 + word as f32);
            e.mem.set_f32(body_b + 0x10 + 4 * word, 100.0 + word as f32);
        }
        e.mem.set_u32(params + 0x30, body_a);
        e.mem.set_u32(params + 0x34, body_b);
        e.mem.set_u32(params + 0x60, instance);
        e.mem.set_u32(params + 0x64, runtime);
        Params { params, runtime }
    }

    struct Params {
        params: u32,
        runtime: u32,
    }

    const SET_BROKEN: u32 = 0x00d4_e020;

    fn callback_setup(
        e: &mut Engine,
        log: &Log,
        results: &[f32],
        threshold: f32,
        revert: u8,
    ) -> (u32, Params) {
        log_callees(e, log, &[SET_BROKEN]);
        let p = params(e);
        for (i, value) in results.iter().enumerate() {
            e.mem.set_f32(p.runtime + 8 * i as u32, *value);
            e.mem.set_f32(p.runtime + 8 * i as u32 + 4, 55.0);
        }
        let this = data(e, 0, results.len() as u16, threshold, [0, revert]);
        (this, p)
    }

    #[test]
    fn hkp_breakable_constraint_data_build_jacobian() {
        Diff::new(entry!(
            0x00d4_e0f0,
            hkpbreakableconstraintdata_group::hkp_breakable_constraint_data_build_jacobian(
                Ptr, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d4_de30, 0x00c9_7e80])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: x.sqrt(),
                    ..Ret::default()
                }
            });
            let log = Rc::default();
            log_callees(e, &log, &[BUILD_ATOMS]);
            let p = params(e);
            let sink = Rc::clone(&log);
            e.register_double(WORLD_REMOVE_CONSTRAINT, move |e, a| {
                let slot = e.mem.u32(a[1]);
                sink.borrow_mut()
                    .push((WORLD_REMOVE_CONSTRAINT, vec![a[0], slot, a[2]]));
                Ret::default()
            });
            let this = data(e, 0, 0, 1.0, [case.word(0) as u8, 0]);
            e.mem.set_u8(p.runtime + 0x40, 1);
            args![this, p.params, 0x3333u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_breakable_constraint_data_build_jacobian_callback() {
        Diff::new(entry!(
            0x00d4_e1e0,
            hkpbreakableconstraintdata_group::hkp_breakable_constraint_data_build_jacobian_callback(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d4_e020])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[4, 5, 6, 7])])
        .goes_by_address(&[X87_SQRT])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(0x0101_1d78, 0.0f32);
            for lane in 0..4 {
                e.mem.set_f32(0x010e_c7f0 + 4 * lane, 1.0);
            }
            e.register_double(X87_SQRT, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: x.sqrt(),
                    ..Ret::default()
                }
            });
            let log = Rc::default();
            let (this, p) = if case.word(0) == 7 {
                let (this, p) = callback_setup(e, &log, &[1.3, 2.7, 0.6, 1.9, 0.4], 1.7, 1);
                for word in 0..12u32 {
                    e.mem
                        .set_f32(p.runtime + 0x44 + 4 * word, 0.3 + 0.7 * word as f32);
                }
                (this, p)
            } else {
                callback_setup(e, &log, &[3.0, 4.0], case.word(0) as f32, 0)
            };
            args![this, p.params].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpbroadphaseborder_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbroadphaseborder_group;
    use std::rc::Rc;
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

    const ARRAY_FREE: u32 = 0x00c9_0740;
    const ENTITY_LESS: u32 = 0x00d0_b5d0;
    const SLOT_ENTITY: u32 = 0x0900_0302;

    fn collected(e: &mut Engine, values: &[u32]) -> (u32, u32) {
        let border = object_with_slots(e, 0, &[(0xc, SLOT_ENTITY)]);
        let listener = border + 0x10;
        let array = array_of(e, values);
        e.mem.set_u32(listener + 0x28, array);
        e.mem.set_u32(listener + 0x2c, values.len() as u32);
        (border, array)
    }

    fn array_of(e: &mut Engine, values: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * values.len() as u32 + 4);
        for (i, value) in values.iter().enumerate() {
            let entity = e.mem.alloc(0xd8);
            e.mem.set_u32(entity + 0xd4, *value);
            e.mem.set_u32(array + 4 * i as u32, entity);
        }
        array
    }

    fn object_with_slots(e: &mut Engine, base: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(offset, target) in slots {
            e.mem.set_u32(table + offset, target);
        }
        let object = if base == 0 { e.mem.alloc(0x80) } else { base };
        e.mem.set_u32(object, table);
        object
    }

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    fn overlap_event(e: &mut Engine, kind: u8, delta: i8) -> (u32, u32) {
        let collidable = e.mem.alloc(0x40) + 0x20;
        e.mem.set_u8(collidable + 0x18, kind);
        e.mem.set_u8(collidable + 0x10, delta as u8);
        let event = e.mem.alloc(0x10);
        e.mem.set_u32(event + 4, collidable);
        (event, collidable)
    }

    const AABB_PHANTOM_CONSTRUCT: u32 = 0x00cf_2cb0;
    const ADD_OVERLAP_LISTENER: u32 = 0x00d0_7de0;
    const ADD_PHANTOM: u32 = 0x00c9_36a0;
    const ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const ADD_WORLD_DELETION_LISTENER: u32 = 0x00c9_3a60;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn memory(e: &mut Engine, log: &Log) -> u32 {
        let sink = Rc::clone(log);
        e.register_double(SLOT_ALLOCATE, move |e, a| {
            sink.borrow_mut().push((SLOT_ALLOCATE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(0x100),
                ..Ret::default()
            }
        });
        let allocator = object_with_slots(e, 0, &[(4, SLOT_ALLOCATE)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }

    const SLOT_ALLOCATE: u32 = 0x0900_0303;
    const ZERO_F32: u32 = 0x0101_1d78;

    #[test]
    fn collected_entities_are_sorted_handled_and_freed() {
        Diff::new(entry!(
            0x00d0_b630,
            hkpbroadphaseborder_group::collected_entities_are_sorted_handled_and_freed(Ptr, u32)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::default();
            log_callees(e, &log, &[SLOT_ENTITY, ARRAY_FREE]);
            let (border, _array) = collected(e, &[30, 10, 20][..case.word(0) as usize]);
            args![border + 0x10, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn an_overlap_of_a_non_body_collidable_is_ignored() {
        Diff::new(entry!(
            0x00d0_b6a0,
            hkpbroadphaseborder_group::an_overlap_of_a_non_body_collidable_is_ignored(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::default();
            log_callees(e, &log, &[SLOT_ENTITY]);
            let border = object_with_slots(e, 0, &[(0xc, SLOT_ENTITY)]);
            let (event, collidable) = overlap_event(e, case.word(0) as u8, -8);
            let listener = border + 0xc;
            let queue = e.mem.alloc(8);
            e.mem.set_u8(listener + 0x28, case.word(1) as u8);
            e.mem.set_u32(listener + 0x2c, queue);
            e.mem.set_u32(listener + 0x34, 2);
            let router = e.mem.alloc(0x20);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            e.register_double(ADD_REFERENCE, move |e, a| {
                assert_eq!(a[0], collidable - 8);
                assert_eq!(e.mem.u32(queue), a[0]);
                assert_eq!(e.mem.u32(listener + 0x30), 1);
                Ret::default()
            });
            args![border + 0xc, event].to_vec()
        })
        .goes_by_address(&[MEMORY_ROUTER, ADD_REFERENCE])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_broad_phase_border_construct() {
        Diff::new(entry!(
            0x00d0_b710,
            hkpbroadphaseborder_group::hkp_broad_phase_border_construct(Ptr, u32, u32, u8) -> Ptr
        ))
        .goes_by_address(&[
            0x00c9_3a60,
            0x00c9_3920,
            0x00c8_5750,
            0x00cf_2cb0,
            0x00d0_7de0,
            0x00c9_36a0,
        ])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::default();
            let alt_world = e.mem.alloc(0x340);
            for (offset, word) in [(0x310, 21), (0x314, 22), (0x318, 23), (0x31c, 24)] {
                e.mem.set_u32(alt_world + offset, word);
            }
            for (offset, word) in [(0x320, 31), (0x324, 32), (0x328, 33), (0x32c, 34)] {
                e.mem.set_u32(alt_world + offset, word);
            }
            log_callees(
                e,
                &log,
                &[
                    ADD_REFERENCE,
                    ADD_POST_SIMULATION_LISTENER,
                    ADD_OVERLAP_LISTENER,
                    ADD_PHANTOM,
                ],
            );
            let sink = Rc::clone(&log);
            let rewrite_world = case.word(0) == 2;
            e.register_double(ADD_WORLD_DELETION_LISTENER, move |e, a| {
                sink.borrow_mut()
                    .push((ADD_WORLD_DELETION_LISTENER, a.to_vec()));
                if rewrite_world {
                    // `a[1]` is `border + 8`; rewrite `border + 0x14` (world) after the call.
                    e.mem.set_u32(a[1] + 0xc, alt_world);
                }
                Ret::default()
            });
            let _allocator = memory(e, &log);
            let sink = Rc::clone(&log);
            e.register_double(AABB_PHANTOM_CONSTRUCT, move |e, a| {
                let aabb: Vec<u32> = (0..8).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
                sink.borrow_mut()
                    .push((AABB_PHANTOM_CONSTRUCT, [vec![a[0], a[2]], aabb].concat()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.mem.set_u32(ZERO_F32, 0x1234_5678);
            let world = e.mem.alloc(0x340);

            for (offset, word) in [(0x310, 1), (0x314, 2), (0x318, 3), (0x31c, 4)] {
                e.mem.set_u32(world + offset, word);
            }
            for (offset, word) in [(0x320, 11), (0x324, 12), (0x328, 13), (0x32c, 14)] {
                e.mem.set_u32(world + offset, word);
            }
            let border = e.mem.alloc(0x80);
            args![border, world, 2u32, case.word(0) as u8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn quick_sort_recursive_entities() {
        Diff::new(entry!(
            0x00e1_0760,
            hkpbroadphaseborder_group::quick_sort_recursive_entities(u32, i32, i32, u32)
        ))
        .family(&engine_typed::havok::HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[2, 5, 11])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let values = [9, 3, 7, 3, 1, 8, 2, 6, 5, 4, 0, 7];
            let array = array_of(e, &values);
            args![array, 0u32, case.word(0), ENTITY_LESS].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpbuildjacobianfromatoms_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbuildjacobianfromatoms_link;
    use engine_typed::havok::HAVOK;
    type Vec4 = [f32; 4];

    const ATOM_SCALE_TABLE: u32 = 0x010c_7948;
    const AXIS_TABLE: u32 = 0x0126_8370;
    const EPSILON: u32 = 0x010c_9300;
    const MAX_FLOAT: u32 = 0x0104_e138;
    const ROTATE_ANGULAR: u32 = 0x004b_4ab0;

    fn scene(e: &mut Engine, limit: f32, kind: u8) -> Scene {
        let atom = e.mem.alloc(0x10);
        e.mem.set_u8(atom + 3, kind);
        e.mem.set_f32(atom + 4, limit);
        e.mem.set_f32(ATOM_SCALE_TABLE + 4 * u32::from(kind), 0.3);
        let (body_a, body_b) = (e.mem.alloc(0x100), e.mem.alloc(0x100));
        store_vec(e, body_a + 0x30, [1.3, 1.1, 0.9, 0.7]);
        store_vec(e, body_b + 0x30, [2.3, 1.9, 1.7, 0.4]);
        for body in [body_a, body_b] {
            store_vec(e, body + 0x50, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, body + 0x60, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, body + 0x70, [0.0, 0.0, 1.0, 0.0]);
        }
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 0x20, 2.3);
        e.mem.set_f32(info + 0x24, 1.7);
        e.mem.set_u32(info + 0x30, body_a);
        e.mem.set_u32(info + 0x34, body_b);

        e.mem.set_f32(body_a + 0x44, 1.1);
        e.mem.set_f32(body_b + 0x40, 1.3);
        let (a, b) = (e.mem.alloc(0x40), e.mem.alloc(0x40));
        store_vec(e, a + 0x30, [0.2, 0.5, -0.3, 0.0]);
        store_vec(e, b + 0x30, [1.3, -0.7, 0.4, 0.0]);
        let records = e.mem.alloc(0x200);
        for word in 0..0x80u32 {
            e.mem.set_u32(records + 4 * word, 0x4000_0000);
        }
        let cursor = e.mem.alloc(8);
        e.mem.set_u32(cursor, records);
        Scene {
            atom,
            info,
            a,
            b,
            cursor,
        }
    }

    struct Scene {
        atom: u32,
        info: u32,
        a: u32,
        b: u32,
        cursor: u32,
    }

    fn identity_body(e: &mut Engine) -> u32 {
        let base = e.mem.alloc(0x40);
        store_vec(e, base, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, base + 0x30, [0.0, 0.0, 0.0, 0.0]);
        base
    }

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn the_atom_supplies_the_limit_and_the_scale_of_three_records() {
        Diff::new(entry!(
            0x00d6_ced0,
            hkpbuildjacobianfromatoms_link::the_atom_supplies_the_limit_and_the_scale_of_three_records(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1])])
        .goes_by_address(&[0x00d6_c630])
        .setup(|e, case| {


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, 1.1920929e-7f64);
        e.set_global(MAX_FLOAT, f64::from_bits(crate::MAX_FLOAT_BITS));
        for (i, axis) in [
            [1.0f32, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]
        .into_iter()
        .enumerate()
        {
            for (lane, value) in axis.into_iter().enumerate() {
                e.mem
                    .set_f32(AXIS_TABLE + 16 * i as u32 + 4 * lane as u32, value);
            }
        }

        e.register(ROTATE_ANGULAR, |e, a| {
            for (lane, value) in [1.3f32, -0.7, 0.4, 0.0].into_iter().enumerate() {
                e.mem.set_f32(a[0] + 4 * lane as u32, value);
            }
            Ret::default()
        });

        let limit = if case.word(0) == 0 {
            0.7
        } else {
            f64::from_bits(crate::MAX_FLOAT_BITS) as f32
        };
        let s = scene(e, limit, 3);
args![s.atom, s.info, s.a, s.b, s.cursor].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn hk_solver_build_jacobian_from_atoms_not_contact() {
        Diff::new(entry!(
            0x00d6_f460,
            hkpbuildjacobianfromatoms_link::hk_solver_build_jacobian_from_atoms_not_contact(
                Ptr, u32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 0x1111_1111, 0x14])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, f64::from_bits(0x3e80_0000_0000_0000));
            e.set_global(0x0104_da4c, f32::EPSILON);
            e.set_global(0x0101_1d78, 0.0f32);
            e.set_global(0x0101_6248, 0.5f32);
            e.set_global(0x0101_7718, 3.0f32);
            for lane in 0..4u32 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            }
            for axis in 0..3u32 {
                let mut vector = [0.0f32; 4];
                vector[axis as usize] = 1.0;
                store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
            }

            let info = e.mem.alloc(0x80);
            e.mem.set_f32(info + 8, 1.7);
            e.mem.set_f32(info + 0x24, 5.1);
            e.mem.set_u32(info + 0x60, case.word(0));
            e.mem.set_u32(info + 0x64, 0x2222_2222);
            e.mem.set_u32(info + 0x6c, 0x3333_3333);
            e.mem.set_u32(info + 0x70, 0x4444_4444);
            let (body_b, body_a) = (identity_body(e), identity_body(e));
            let records = e.mem.alloc(0x100);
            e.mem.set_f32(records, 2.0);
            e.mem.set_f32(records + 0x10, 2.0);
            let cursor = e.mem.alloc(8);
            e.mem.set_u32(cursor, records);
            if case.word(0) == 0x14 {
                let phys_a = e.mem.alloc(0x80);
                let phys_b = e.mem.alloc(0x80);
                store_vec(e, phys_a + 0x30, [1.3, 1.1, 0.9, 0.7]);
                store_vec(e, phys_a + 0x40, [0.1, 0.2, 0.3, 0.0]);
                store_vec(e, phys_b + 0x30, [2.3, 1.9, 1.7, 0.4]);
                store_vec(e, phys_b + 0x40, [-0.2, 0.4, -0.1, 0.0]);
                for body in [phys_a, phys_b] {
                    store_vec(e, body + 0x50, [1.0, 0.0, 0.0, 0.0]);
                    store_vec(e, body + 0x60, [0.0, 1.0, 0.0, 0.0]);
                    store_vec(e, body + 0x70, [0.0, 0.0, 1.0, 0.0]);
                }
                store_vec(e, body_a + 0x30, [0.3, 1.1, -0.4, 0.0]);
                store_vec(e, body_b + 0x30, [-0.2, 0.5, 0.7, 0.0]);
                e.mem.set_u32(info + 0x30, phys_a);
                e.mem.set_u32(info + 0x34, phys_b);
                e.mem.set_u32(info + 0x38, body_b);
                e.mem.set_u32(info + 0x3c, body_a);
                let atom = e.mem.alloc(0x40);
                e.mem.set_u16(atom, 0x14);
                store_vec(e, atom + 0x10, [3.4, 1.7, 0.9, 0.0]);
                store_vec(e, atom + 0x20, [0.6, -4.1, -0.3, 0.0]);
                e.mem.set_f32(atom + 0x30, 1.3);
                e.mem.set_f32(atom + 0x34, 2.3);
                args![atom, 0x40u32, info, cursor].to_vec()
            } else {
                e.mem.set_u32(info + 0x38, body_b);
                e.mem.set_u32(info + 0x3c, body_a);
                let atom = e.mem.alloc(0x90);
                e.mem.set_u16(atom, 2);
                args![atom, 0x90u32, info, cursor].to_vec()
            }
        })
        .run()
        .assert_same();
    }
}
mod hkpbuildjacobianfromatoms_manifold {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbuildjacobianfromatoms_manifold;
    use engine_typed::havok::HAVOK;
    #[test]
    fn begin_angular_motor() {
        Diff::new(entry!(
            0x00d6_cc80,
            hkpbuildjacobianfromatoms_manifold::begin_angular_motor(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
            }
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f64(0x010c_9300, 1.1920928955078125e-7);
            let info = e.mem.alloc(0x60);
            let record = e.mem.alloc(0x30);
            let axis = e.mem.alloc(16);
            let out = e.mem.alloc(4);
            e.mem.set_f32(axis, case.word(0) as f32 + 0.3);
            e.mem.set_f32(axis + 4, -0.7);
            e.mem.set_f32(axis + 8, 0.4);
            for offset in [0x30, 0x34] {
                let body = e.mem.alloc(0x90);
                e.mem.set_u32(info + offset, body);
                e.mem.set_f32(body + 0x30, 2.3);
                e.mem.set_f32(body + 0x34, 1.7);
                e.mem.set_f32(body + 0x38, 0.9);
                for i in 0..3 {
                    e.mem.set_f32(body + 0x50 + i * 20, 1.0);
                }
            }
            args![info, record, axis, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk1d_angular_velocity_motor_begin_jacobian() {
        Diff::new(entry!(
            0x00d6_cd70,
            hkpbuildjacobianfromatoms_manifold::hk1d_angular_velocity_motor_begin_jacobian(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
            }
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f64(0x010c_9300, 1.1920928955078125e-7);
            let info = e.mem.alloc(0x60);
            let record = e.mem.alloc(0x30);
            let axis = e.mem.alloc(16);
            let out = e.mem.alloc(4);
            e.mem.set_f32(axis, case.word(0) as f32 + 0.3);
            e.mem.set_f32(axis + 4, -0.7);
            e.mem.set_f32(axis + 8, 0.4);
            for offset in [0x30, 0x34] {
                let body = e.mem.alloc(0x90);
                e.mem.set_u32(info + offset, body);
                e.mem.set_f32(body + 0x30, 2.3);
                e.mem.set_f32(body + 0x34, 1.7);
                e.mem.set_f32(body + 0x38, 0.9);
                for i in 0..3 {
                    e.mem.set_f32(body + 0x50 + i * 20, 1.0);
                }
            }
            args![axis, info, record, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_linear_bilateral_input() {
        Diff::new(entry!(
            0x00d6_d220,
            hkpbuildjacobianfromatoms_manifold::build_linear_bilateral_input(
                Ptr, Ptr, u32, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let atom = e.mem.alloc(0x20);
            let bodies = e.mem.alloc(0x80);
            let other = e.mem.alloc(0x80);
            e.mem.set_u8(atom + 2, case.word(0) as u8);
            e.mem.set_f32(atom + 4, 0.625);
            e.mem.set_f32(bodies + 0x14, 1.0);
            e.mem.set_f32(other + 0x30, 3.0);
            e.register_double(0x00dc_f880, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![atom, bodies, 11u32, other, 13u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_linear_limit_input() {
        Diff::new(entry!(
            0x00d6_d280,
            hkpbuildjacobianfromatoms_manifold::build_linear_limit_input(Ptr, Ptr, u32, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let atom = e.mem.alloc(0x20);
            let bodies = e.mem.alloc(0x80);
            let other = e.mem.alloc(0x80);
            e.mem.set_u8(atom + 2, case.word(0) as u8);
            e.mem.set_f32(atom + 4, 0.625);
            e.mem.set_f32(bodies + 0x14, 1.0);
            e.mem.set_f32(other + 0x30, 3.0);
            e.register_double(0x00dc_fa30, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![atom, bodies, 11u32, other, 13u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpboxshape_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpboxshape_record;
    use engine_typed::havok::collision_builders::HkpBoxShape;
    use engine_typed::havok::HAVOK;
    const CORNER_SIGNS: u32 = 0x010c_7030;
    const HALF_EXTENTS: u32 = 0x20;
    const MINUS_ONE: u32 = 0x0101_2054;
    const SIGN_MASK: u32 = 0x010c_44d0;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    const SIGNS: [[f32; 4]; 8] = [
        [1.0, 1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0, 1.0],
        [-1.0, -1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0, 1.0],
        [-1.0, 1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0, 1.0],
        [-1.0, -1.0, -1.0, 1.0],
    ];

    fn the_box(e: &mut Engine) -> Ptr<HkpBoxShape> {
        let this = e.new_object::<HkpBoxShape>();
        store_vec(e, this.addr() + HALF_EXTENTS, [1.0, 2.0, 3.0, 4.0]);
        e.set(this, HkpBoxShape::m_radius, 0.5);
        this
    }

    #[test]
    fn hkp_box_shape_convert_vertex_ids_to_vertices_impl() {
        Diff::new(entry!(
            0x00c9_dcd0,
            hkpboxshape_record::hkp_box_shape_convert_vertex_ids_to_vertices_impl(
                Ptr<HkpBoxShape>,
                Ptr,
                i32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 5, 7])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            let ids = e.mem.alloc(8);
            e.mem.set_u16(ids, case.word(0) as u16);
            e.mem.set_u16(ids + 2, 0);
            let out = e.mem.alloc(32);
            args![this, ids, 2i32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_shape_get_collision_spheres_impl() {
        Diff::new(entry!(
            0x00c9_dd30,
            hkpboxshape_record::hkp_box_shape_get_collision_spheres_impl(
                Ptr<HkpBoxShape>,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            e.mem
                .set_f32(this.addr() + 0x10, case.word(0) as f32 * 0.25);
            let out = e.mem.alloc(0x80);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpbroadphaseviewer_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbroadphaseviewer_scene;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const DISPLAY_AABB_CONSTRUCT: u32 = 0x00de_1210;
    const DISPLAY_AABB_SET_EXTENTS: u32 = 0x00de_1170;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PROCESS_ID: u32 = 0x0126_9028;

    struct Fixture {
        listener: u32,
        step: u32,
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const SLOT_CHUNK: u32 = 0x0900_0401;
    const SLOT_DISPLAY: u32 = 0x0900_0404;
    const SLOT_FILL: u32 = 0x0900_0403;
    const SLOT_FREE: u32 = 0x0900_0402;

    #[test]
    fn hkp_broadphase_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_a9b0,
            hkpbroadphaseviewer_scene::hkp_broadphase_viewer_post_simulation_callback(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00de_1210, 0x00de_1170])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x8000_0000, 0x8000_0002])])
        .setup(|e, case| {
            let chunk: u32 = 0x8000;
            let count: u32 = 3;

            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            let records = e.mem.alloc(0x30);
            let stream = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(PROFILE_SLOT, 5u32);
            e.set_global(PROCESS_ID, 0x77u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.register_double(SLOT_CHUNK, move |e, a| {
                e.mem.set_u32(a[1], chunk);
                Ret {
                    eax: e.mem.alloc(0x2000),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(SLOT_FREE, move |_, a| {
                sink.borrow_mut().push((SLOT_FREE, a.to_vec()));
                Ret::default()
            });
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0xc, SLOT_CHUNK);
            e.mem.set_u32(table + 0x10, SLOT_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, table);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            e.register_double(SLOT_FILL, move |e, a| {
                let data = e.mem.u32(a[1]);
                for i in 0..count {
                    let at = data + 0x20 * i;
                    for lane in 0..3 {
                        e.mem.set_f32(at + 4 * lane, (i + lane) as f32);
                        e.mem.set_f32(at + 0x10 + 4 * lane, (i + lane + 10) as f32);
                    }
                }
                e.mem.set_u32(a[1] + 4, count);
                Ret::default()
            });
            let fill_table = e.mem.alloc(0x80);
            e.mem.set_u32(fill_table + 0x38, SLOT_FILL);
            let filler = e.mem.alloc(0x10);
            e.mem.set_u32(filler, fill_table);
            let step = e.mem.alloc(0x80);
            e.mem.set_u32(step + 0x58, filler);

            let sink = Rc::clone(&log);
            e.register_double(SLOT_DISPLAY, move |e, a| {
                let size = e.mem.u32(a[1] + 4);
                let list = e.mem.u32(a[1]);
                let mut words = vec![a[2], a[3], a[4], size];
                words.extend((0..size).map(|i| e.mem.u32(list + 4 * i)));
                sink.borrow_mut().push((SLOT_DISPLAY, words));
                Ret::default()
            });
            let handler_table = e.mem.alloc(0x80);
            e.mem.set_u32(handler_table + 0x38, SLOT_DISPLAY);
            let handler = e.mem.alloc(0x10);
            e.mem.set_u32(handler, handler_table);
            let viewer = e.mem.alloc(0x100);
            let listener = viewer + 0x40;
            e.mem.set_u32(listener - 0x10, handler);

            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                let block = e.mem.alloc(a[2] * a[3] + 4);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            for address in [DISPLAY_AABB_CONSTRUCT, DISPLAY_AABB_SET_EXTENTS] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |e, a| {
                    let mut words = a.to_vec();
                    if address == DISPLAY_AABB_SET_EXTENTS {
                        words.extend((0..3).map(|lane| e.mem.u32(a[1] + 4 * lane)));
                        words.extend((0..3).map(|lane| e.mem.u32(a[2] + 4 * lane)));
                    }
                    sink.borrow_mut().push((address, words));
                    Ret::default()
                });
            }
            let f = Fixture { listener, step };
            e.mem.set_u32(f.listener + 0xc, case.word(0));
            args![f.listener, f.step].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpbuildjacobianfromatoms_spatial {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbuildjacobianfromatoms_spatial;
    use engine_typed::havok::HAVOK;
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    const ANGLE_OFFSET_TABLE: u32 = 0x010d_33d8;
    const ANGLE_SCALE_TABLE: u32 = 0x010d_33e0;
    const AXIS_SIGN_TABLE: u32 = 0x010d_33e4;
    const AXIS_TABLE: u32 = 0x0126_8370;
    const EPSILON: u32 = 0x010c_9300;
    const HALF: u32 = 0x0101_1588;
    const LIMIT_SCALE: u32 = 0x0103_c7c8;
    const MINUS_ONE: u32 = 0x0101_a6b0;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const NEXT_AXIS_TABLE: u32 = 0x010d_33c1;
    const PI: u32 = 0x0101_ff40;
    const SIGN_MASK_XYZ: u32 = 0x010c_4c00;
    const SMALL_FLOAT: u32 = 0x0104_da4c;
    const TINY: u32 = 0x010d_33d0;
    const TWO_PI: u32 = 0x0101_ff48;

    fn cell(e: &mut Engine, value: u32) -> u32 {
        let address = e.mem.alloc(8);
        e.mem.set_u32(address, value);
        address
    }

    fn info(e: &mut Engine) -> u32 {
        let first = body(e, [1.3, 1.1, 0.9], [0.1, 0.2, 0.3, 0.0]);
        let second = body(e, [2.3, 1.9, 1.7], [-0.2, 0.4, -0.1, 0.0]);
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 4, 0.3);
        e.mem.set_f32(info + 8, 1.7);
        e.mem.set_f32(info + 0x20, 2.3);
        e.mem.set_f32(info + 0x24, 5.1);
        e.mem.set_u32(info + 0x30, first);
        e.mem.set_u32(info + 0x34, second);
        info
    }

    fn spring_points() -> [Vec4; 4] {
        [
            [0.3, 1.1, -0.4, 0.0],
            [-0.2, 0.5, 0.7, 0.0],
            [3.4, 1.7, 0.9, 0.0],
            [0.6, -4.1, -0.3, 0.0],
        ]
    }

    fn body(e: &mut Engine, inverse: [f32; 3], position: Vec4) -> u32 {
        let body = e.mem.alloc(0x80);
        store_vec(e, body + 0x30, [inverse[0], inverse[1], inverse[2], 0.7]);
        store_vec(e, body + 0x40, position);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, body + 0x50 + 0x10 * axis, row);
        }
        body
    }

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    const SIGN_MASK: u32 = 0x010c_44d0;
    const MAX_FLOAT: u32 = 0x0104_e138;

    #[test]
    fn the_length_record_of_three_blocks_matches_the_one_block_form() {
        Diff::new(entry!(
            0x00d6_e6b0,
            hkpbuildjacobianfromatoms_spatial::the_length_record_of_three_blocks_matches_the_one_block_form(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1,2])])
        .setup(|e, case| {


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, f64::from_bits(crate::TINY_BITS));
        e.set_global(LIMIT_SCALE, f64::from_bits(crate::LIMIT_SCALE_BITS));
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let points = spring_points();
        let info = info(e);
        let block = e.mem.alloc(0x50);
        for (index, point) in points.into_iter().enumerate() {
            store_vec(e, block + 0x10 * index as u32, point);
        }
        e.mem.set_f32(block + 0x40, case.word(0) as f32 + 0.3);
        e.mem.set_f32(block + 0x44, 2.3);
        let record = e.mem.alloc(0x80);
        e.mem.set_f32(record, 2.0);
        let cursor = cell(e, record);
        e.call(0x00d6_e300, &args![block, info, cursor]);
        let _expected: Vec<u32> = (0..0x10).map(|n| e.mem.u32(record + 4 * n)).collect();
        let first = e.mem.alloc(0x40);
        store_vec(e, first + 0x10, points[2]);
        store_vec(e, first + 0x20, points[3]);
        e.mem.set_f32(first + 0x30, 1.3);
        e.mem.set_f32(first + 0x34, 2.3);
        let second = e.mem.alloc(0x40);
        store_vec(e, second + 0x30, points[0]);
        let third = e.mem.alloc(0x40);
        store_vec(e, third + 0x30, points[1]);
        let other = e.mem.alloc(0x80);
        e.mem.set_f32(other, 2.0);
        let other_cursor = cell(e, other);
args![Ptr::<()>::new(first),
            Ptr::<()>::new(second),
            Ptr::<()>::new(info),
            Ptr::<()>::new(third),
            Ptr::<()>::new(other_cursor)].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn both_header_records_hold_the_ids_the_value_and_the_flag() {
        Diff::new(entry!(
            0x00d6_ea30,
            hkpbuildjacobianfromatoms_spatial::both_header_records_hold_the_ids_the_value_and_the_flag(Ptr, Ptr, f32, u8)
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,7])])
        .setup(|e, case| {


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(MAX_FLOAT, f64::from_bits(crate::MAX_FLOAT_BITS));
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }

        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x60, 0xaa);
        e.mem.set_u32(info + 0x6c, 0x1111_2222);
        e.mem.set_u32(info + 0x70, 0x3333_4444);
            let record = e.mem.alloc(0x20);
            e.mem.set_f32(record, 2.0);
            let cursor = cell(e, record);
args![Ptr::<()>::new(info), Ptr::<()>::new(cursor), 1.5f32, case.word(0) as u8].to_vec()
})
.run()
        .assert_same();
    }
}
mod hkpbuildjacobianfromatoms_sweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_builders::hkpbuildjacobianfromatoms_sweep;
    use engine_typed::havok::HAVOK;
    use std::rc::Rc;
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    const AXIS_TABLE: u32 = 0x0126_8370;
    const BUILD_CONTACT_JACOBIAN: u32 = 0x00d7_2190;
    const BUILD_NOT_CONTACT_JACOBIAN: u32 = 0x00d6_f460;
    const EPSILON: u32 = 0x010c_9300;
    const MAX_FLOAT: u32 = 0x0104_e138;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn cell(e: &mut Engine, value: u32) -> u32 {
        let address = e.mem.alloc(8);
        e.mem.set_u32(address, value);
        address
    }

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    const SIGN_MASK: u32 = 0x010c_44d0;
    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
    const ROTATE_ANGULAR: u32 = 0x004b_4ab0;

    fn counter_double(e: &mut Engine) {
        e.register_double(INTERLOCKED_EXCHANGE_ADD, |e, a| {
            let old = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], old + a[1]);
            Ret {
                eax: old,
                ..Ret::default()
            }
        });
    }

    fn spin_body(e: &mut Engine, position: Vec4, inverse: Vec4, angular: Vec4) -> u32 {
        let body = e.mem.alloc(0x80);
        store_vec(e, body + 0x20, angular);
        store_vec(e, body + 0x30, inverse);
        store_vec(e, body + 0x40, position);
        store_vec(e, body + 0x50, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, body + 0x60, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, body + 0x70, [0.0, 0.0, 1.0, 0.0]);
        body
    }

    fn spin_info(e: &mut Engine, spin: bool) -> u32 {
        let first = spin_body(e, [0.1, 0.2, 0.3, 0.0], [1.3, 1.1, 0.9, 0.7], [0.0; 4]);
        let angular = if spin {
            [0.3, -0.7, 1.1, 0.0]
        } else {
            [0.0; 4]
        };
        let second = spin_body(e, [-0.2, 0.4, -0.1, 0.0], [2.3, 1.9, 1.7, 0.4], angular);
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 0x20, 2.3);
        e.mem.set_f32(info + 0x24, 5.1);
        e.mem.set_u32(info + 0x30, first);
        e.mem.set_u32(info + 0x34, second);
        info
    }

    fn info(e: &mut Engine) -> u32 {
        let first = body(e, [1.3, 1.1, 0.9], [0.1, 0.2, 0.3, 0.0]);
        let second = body(e, [2.3, 1.9, 1.7], [-0.2, 0.4, -0.1, 0.0]);
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 4, 0.3);
        e.mem.set_f32(info + 8, 1.7);
        e.mem.set_f32(info + 0x20, 2.3);
        e.mem.set_f32(info + 0x24, 5.1);
        e.mem.set_u32(info + 0x30, first);
        e.mem.set_u32(info + 0x34, second);
        info
    }

    fn point(e: &mut Engine, value: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, value);
        address
    }

    fn rotate_double(e: &mut Engine) {
        e.register_double(ROTATE_ANGULAR, |e, a| {
            let vector = load_vec(e, a[2]);
            store_vec(e, a[0], vector);
            Ret::default()
        });
    }

    fn body(e: &mut Engine, inverse: [f32; 3], position: Vec4) -> u32 {
        let body = e.mem.alloc(0x80);
        store_vec(e, body + 0x30, [inverse[0], inverse[1], inverse[2], 0.7]);
        store_vec(e, body + 0x40, position);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, body + 0x50 + 0x10 * axis, row);
        }
        body
    }

    fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    const ANGLE_OFFSET_TABLE: u32 = 0x010d_33d8;
    const ANGLE_SCALE_TABLE: u32 = 0x010d_33e0;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const AXIS_SIGN_TABLE: u32 = 0x010d_33e4;
    const HALF: u32 = 0x0101_1588;
    const LIMIT_SCALE: u32 = 0x0103_c7c8;
    const MINUS_ONE: u32 = 0x0101_a6b0;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const NEXT_AXIS_TABLE: u32 = 0x010d_33c1;
    const PI: u32 = 0x0101_ff40;
    const SIGN_MASK_XYZ: u32 = 0x010c_4c00;
    const SMALL_FLOAT: u32 = 0x0104_da4c;
    const TINY: u32 = 0x010d_33d0;
    const TWO_PI: u32 = 0x0101_ff48;

    fn atan2_double(e: &mut Engine, log: &Log, angle: f64) {
        let sink = Rc::clone(log);
        e.register_double(ATAN2_APPROXIMATION, move |_, a| {
            sink.borrow_mut().push((ATAN2_APPROXIMATION, a.to_vec()));
            Ret {
                st0: angle,
                ..Ret::default()
            }
        });
    }

    fn identity(e: &mut Engine) -> u32 {
        let rows = e.mem.alloc(0x30);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, rows + 0x10 * axis, row);
        }
        rows
    }

    const X87_SQRT: u32 = 0x00ec_6040;
    const ANGULAR_FRICTION: u32 = 0x00dc_efb0;
    const CALC_MOTOR_DATA: u32 = 0x00dc_fff0;

    fn motor_atom(e: &mut Engine) -> u32 {
        let atom = e.mem.alloc(0x60);
        e.mem.set_u8(atom + 2, 1);
        e.mem.set_u8(atom + 3, 0);
        e.mem.set_u16(atom + 4, 0x10);
        e.mem.set_u16(atom + 6, 0x14);
        e.mem.set_f32(atom + 0xc, 3.3);
        e.mem.set_u32(atom + 0x10, 0xabc);
        atom
    }

    fn motor_double(e: &mut Engine, log: &Log, out: [f32; 6]) {
        let sink = Rc::clone(log);
        e.register_double(CALC_MOTOR_DATA, move |e, a| {
            let mut words = vec![a[0]];
            words.extend((0..6).map(|n| e.mem.u32(a[1] + 4 * n)));
            sink.borrow_mut().push((CALC_MOTOR_DATA, words));
            for (index, value) in out.into_iter().enumerate() {
                e.mem.set_f32(a[2] + 4 * index as u32, value);
            }
            Ret::default()
        });
    }

    const SET_MUL_MAT3_MAT3: u32 = 0x00cd_5530;
    const LINEAR_FRICTION: u32 = 0x00dc_f100;

    fn spring_points() -> [Vec4; 4] {
        [
            [0.3, 1.1, -0.4, 0.0],
            [-0.2, 0.5, 0.7, 0.0],
            [3.4, 1.7, 0.9, 0.0],
            [0.6, -4.1, -0.3, 0.0],
        ]
    }

    fn modifier_atom(e: &mut Engine, kind: u16) -> (u32, u32) {
        let node = e.mem.alloc(0x100);
        e.mem.set_u16(node, kind);
        let atom = e.mem.alloc(0x80);
        e.mem.set_u16(atom + 0x12, 0x1234);
        e.mem.set_u32(atom + 0x14, node);
        (atom, node)
    }

    const PUSH_VECTOR_PAIR: u32 = 0x00dc_ed90;
    const SCALE_ROWS: u32 = 0x00cd_4c70;
    const SET_CENTER_OF_MASS: u32 = 0x00dc_ee10;
    const SET_CROSS_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;
    const SET_MUL3: u32 = 0x00c7_f750;
    const SET_MUL_INVERSE: u32 = 0x00cd_5610;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    fn copy_vec(e: &mut Engine, from: u32, to: u32) {
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, word);
        }
    }

    const ADD_VELOCITY: u32 = 0x00dc_edd0;
    const COPY_BODY_DATA: u32 = 0x00d7_2030;
    const LINEAR_VELOCITY_BEGIN: u32 = 0x00dd_0260;
    const LINEAR_VELOCITY_COMMIT: u32 = 0x00dd_03c0;

    fn spy(e: &mut Engine, address: u32, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    fn solver_globals(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, f64::from_bits(crate::TINY_BITS));
        e.set_global(LIMIT_SCALE, f64::from_bits(crate::LIMIT_SCALE_BITS));
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);
    }

    fn axis_globals(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(MAX_FLOAT, f64::from_bits(crate::MAX_FLOAT_BITS));
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
    }

    #[test]
    fn limit_records_add_the_rotation_error_and_tag_the_limit() {
        Diff::new(entry!(
            0x00d6_c630,
            hkpbuildjacobianfromatoms_sweep::limit_records_add_the_rotation_error_and_tag_the_limit(
                Ptr, Ptr, Ptr, Ptr, f32, f32
            )
        ))
        .goes_by_address(&[0x004b_4ab0])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            axis_globals(e);

            rotate_double(e);
            counter_double(e);
            let info = spin_info(e, true);
            e.mem.set_f32(info + 0x50, 1.0);
            e.mem.set_u32(info + 0x60, 0x1234);
            let list = e.mem.alloc(0x20);
            e.mem.set_u32(info + 0x68, list);
            let a = point(e, [case.word(0) as f32 + 0.3, -0.7, 0.4, 0.0]);
            let b = point(e, [3.3, 1.1, -0.6, 0.0]);
            let record = e.mem.alloc(0x90);
            for word in 0..0x24u32 {
                e.mem.set_u32(record + 4 * word, 0x4000_0000);
            }
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(info),
                Ptr::<()>::new(a),
                Ptr::<()>::new(b),
                Ptr::<()>::new(cursor),
                if case.word(0) == 0 {
                    f64::from_bits(crate::MAX_FLOAT_BITS) as f32
                } else {
                    0.7
                },
                4.3
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn plain_axis_records_carry_the_axis_the_angular_terms_and_the_mass() {
        Diff::new(entry!(
            0x00d6_c970,
            hkpbuildjacobianfromatoms_sweep::plain_axis_records_carry_the_axis_the_angular_terms_and_the_mass(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1,2])])
        .setup(|e, case| {


        axis_globals(e);

        let info = spin_info(e, false);
        let a = point(e, [case.word(0) as f32 + 0.3, -0.7, 0.4, 0.0]);
        let b = point(e, [3.3, 1.1, -0.6, 0.0]);
        let record = e.mem.alloc(0x90);
args![Ptr::<()>::new(a),
            Ptr::<()>::new(b),
            Ptr::<()>::new(info),
            Ptr::<()>::new(record)].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn the_angular_record_scales_the_motor_terms() {
        Diff::new(entry!(
            0x00d6_cb30,
            hkpbuildjacobianfromatoms_sweep::the_angular_record_scales_the_motor_terms(
                Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case| {
            axis_globals(e);

            let info = spin_info(e, false);
            e.mem.set_f32(info + 8, 1.7);
            let input = e.mem.alloc(0x40);
            store_vec(e, input, [1.3, -0.7, 0.4, 0.0]);
            e.mem.set_f32(input + 0x10, case.word(0) as f32 + 0.3);
            e.mem.set_f32(input + 0x14, 3.7);
            e.mem.set_f32(input + 0x18, 4.3);
            e.mem.set_f32(input + 0x1c, 0.7);
            let record = e.mem.alloc(0x40);
            e.mem.set_f32(record, 2.0);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(input),
                Ptr::<()>::new(info),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk1d_angular_velocity_motor_commit_jacobian() {
        Diff::new(entry!(
            0x00d6_ce70,
            hkpbuildjacobianfromatoms_sweep::hk1d_angular_velocity_motor_commit_jacobian(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            axis_globals(e);

            let block = e.mem.alloc(0x40);
            for (index, value) in [2.3f32, 7.1, 3.7, 4.3, 8.9, 9.3].into_iter().enumerate() {
                e.mem.set_f32(block + 4 * index as u32, value);
            }
            let record = e.mem.alloc(0x40);
            let state = if case.word(0) == 0 {
                e.mem.alloc(0x10)
            } else {
                record + 0x1c
            };
            e.mem.set_f32(state + 4, (case.word(0) as f32 + 1.0) * 0.3);
            e.mem.set_f32(state + 8, 10.7);
            let begin = e.mem.alloc(0x40);
            e.mem.set_f32(record, 2.0);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(block),
                Ptr::<()>::new(state),
                Ptr::<()>::new(begin),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_angular_limit_record_wraps_the_angle_into_the_limit() {
        Diff::new(entry!(
            0x00d6_d2e0,
            hkpbuildjacobianfromatoms_sweep::the_angular_limit_record_wraps_the_angle_into_the_limit(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1])])
        .setup(|e, case| {

        let angle = [0.7f64,5.3][case.word(0) as usize];

        solver_globals(e);

            let log = Log::default();
            atan2_double(e, &log, angle);
            let info = e.mem.alloc(0x80);
            e.mem.set_f32(info + 0x40, 2.3);
            let limits = e.mem.alloc(0x20);
            e.mem.set_f32(limits + 4, 1.3);
            e.mem.set_u32(info + 0x64, limits);
            let atom = e.mem.alloc(0x20);
            e.mem.set_u8(atom + 2, 1);
            e.mem.set_f32(atom + 4, 0.3);
            e.mem.set_f32(atom + 8, 0.7);
            e.mem.set_f32(atom + 0xc, 3.1);
            let (rows_a, rows_b) = (identity(e), identity(e));
            let record = e.mem.alloc(0x40);
args![Ptr::<()>::new(atom),
                Ptr::<()>::new(record),
                Ptr::<()>::new(info),
                Ptr::<()>::new(rows_a),
                Ptr::<()>::new(rows_b)].to_vec()
})
.family_with_doubles(&engine_typed::havok::HAVOK)
.run()
        .assert_same();
    }

    #[test]
    fn the_summed_axis_record_normalises_the_sum_or_keeps_the_second_axis() {
        Diff::new(entry!(
            0x00d6_d450,
            hkpbuildjacobianfromatoms_sweep::the_summed_axis_record_normalises_the_sum_or_keeps_the_second_axis(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1])])
        .setup(|e, case| {

        let second_axis = [[1.3f32,0.7,-0.4],[-1.0,0.0,0.0]][case.word(0) as usize];

        solver_globals(e);

            let log = Log::default();
            atan2_double(e, &log, 0.53);
            let info = e.mem.alloc(0x80);
            e.mem.set_f32(info + 0x40, 2.3);
            let atom = e.mem.alloc(0x20);
            e.mem.set_u8(atom + 3, 0);
            e.mem.set_u8(atom + 4, 1);
            e.mem.set_f32(atom + 8, 0.3);
            e.mem.set_f32(atom + 0xc, 0.7);
            e.mem.set_f32(atom + 0x10, 4.3);
            let (base_a, base_b) = (identity(e), identity(e));
            store_vec(
                e,
                base_b,
                [second_axis[0], second_axis[1], second_axis[2], 0.0],
            );
            let record = e.mem.alloc(0x40);
args![Ptr::<()>::new(base_a),
                Ptr::<()>::new(atom),
                Ptr::<()>::new(record),
                Ptr::<()>::new(info),
                Ptr::<()>::new(base_b)].to_vec()
})
.family_with_doubles(&engine_typed::havok::HAVOK)
.run()
        .assert_same();
    }

    #[test]
    fn the_two_axis_record_scales_the_angle_and_signs_the_axis() {
        Diff::new(entry!(
            0x00d6_d5d0,
            hkpbuildjacobianfromatoms_sweep::the_two_axis_record_scales_the_angle_and_signs_the_axis(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1])])
        .goes_by_address(&[X87_SQRT])
        .setup(|e, case| {

        let parallel = case.word(0)!=0;

        solver_globals(e);

        let log = Log::default();
        atan2_double(e, &log, 2.3);
        e.register_double(X87_SQRT, |_, a| {
            let mut next = 0;
            Ret {
                st0: f64::take(a, &mut next).sqrt(),
                ..Ret::default()
            }
        });
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 0x40, 2.3);
        e.mem.set_f32(info + 0xc, 0.7);
        let limits = e.mem.alloc(0x20);
        e.mem.set_f32(limits + 4, -3.3);
        e.mem.set_f32(limits + 8, 4.7);
        e.mem.set_u32(info + 0x64, limits);
        let atom = e.mem.alloc(0x20);
        e.mem.set_u8(atom + 3, 0);
        e.mem.set_u8(atom + 4, if parallel { 0 } else { 1 });
        e.mem.set_u8(atom + 5, 1);
        e.mem.set_f32(atom + 8, 0.3);
        e.mem.set_f32(atom + 0xc, 0.7);
        e.mem.set_f32(atom + 0x10, 4.3);
        let (rows_a, rows_b) = (identity(e), identity(e));
        let record = e.mem.alloc(0x40);
        let ( _log, [atom, record, info, rows_a, rows_b]) = (log, [atom, record, info, rows_a, rows_b]);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(record),
            Ptr::<()>::new(info),
            Ptr::<()>::new(rows_a),
            Ptr::<()>::new(rows_b)].to_vec()
})
.goes_by_address(&[0x00cb_ff80])
.run()
        .assert_same();
    }

    #[test]
    fn the_limit_variant_lowers_the_bound_by_the_angle_overshoot() {
        Diff::new(entry!(
            0x00d6_d720,
            hkpbuildjacobianfromatoms_sweep::the_limit_variant_lowers_the_bound_by_the_angle_overshoot(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ))
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1])])
        .goes_by_address(&[X87_SQRT])
        .setup(|e, case| {

        let parallel = case.word(0)!=0;

        solver_globals(e);

        let log = Log::default();
        atan2_double(e, &log, 2.3);
        e.register_double(X87_SQRT, |_, a| {
            let mut next = 0;
            Ret {
                st0: f64::take(a, &mut next).sqrt(),
                ..Ret::default()
            }
        });
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 0x40, 2.3);
        e.mem.set_f32(info + 0xc, 0.7);
        let limits = e.mem.alloc(0x20);
        e.mem.set_f32(limits + 4, -3.3);
        e.mem.set_f32(limits + 8, 4.7);
        e.mem.set_u32(info + 0x64, limits);
        let atom = e.mem.alloc(0x20);
        e.mem.set_u8(atom + 3, 0);
        e.mem.set_u8(atom + 4, if parallel { 0 } else { 1 });
        e.mem.set_u8(atom + 5, 1);
        e.mem.set_u8(atom + 6, 8);
        e.mem.set_f32(atom + 8, 0.3);
        e.mem.set_f32(atom + 0xc, 0.7);
        e.mem.set_f32(atom + 0x10, 4.3);
        let (rows_a, rows_b) = (identity(e), identity(e));
        let record = e.mem.alloc(0x40);
        let ( _, [atom, record, info, rows_a, rows_b]) = (log, [atom, record, info, rows_a, rows_b]);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(record),
            Ptr::<()>::new(info),
            Ptr::<()>::new(rows_a),
            Ptr::<()>::new(rows_b)].to_vec()
})
.goes_by_address(&[0x00cb_ff80])
.run()
        .assert_same();
    }

    #[test]
    fn friction_calls_the_builder_for_a_nonzero_value_and_otherwise_writes_a_record() {
        Diff::new(entry!(
            0x00d6_d990,
            hkpbuildjacobianfromatoms_sweep::friction_calls_the_builder_for_a_nonzero_value_and_otherwise_writes_a_record(Ptr, Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00dc_efb0])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1])])
        .setup(|e, case| {


        axis_globals(e);

        let log: Log = Rc::default();
        let sink = Rc::clone(&log);
        e.register_double(ANGULAR_FRICTION, move |e, a| {
            let mut words = a[1..3].to_vec();
            words.extend((0..4).map(|n| e.mem.u32(a[0] + 4 * n)));
            sink.borrow_mut().push((a[0], words));
            Ret::default()
        });
        let atom = e.mem.alloc(0x10);
        e.mem.set_u8(atom + 2, case.word(0) as u8);
        e.mem.set_u8(atom + 3, 1);
        e.mem.set_u8(atom + 4, 6);
        e.mem.set_f32(atom + 8, 0.3);
        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x64, 0xabcd);
        let record = e.mem.alloc(0x20);
        e.mem.set_f32(record, 2.0);
        let cursor = cell(e, record);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(cursor),
            Ptr::<()>::new(info),
            0x4000_0000].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn build_jacobian_from_ang_motor_atom() {
        Diff::new(entry!(
            0x00d6_da00,
            hkpbuildjacobianfromatoms_sweep::build_jacobian_from_ang_motor_atom(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00dc_fff0])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            solver_globals(e);

            let log = Log::default();
            atan2_double(e, &log, if case.word(0) == 0 { -0.73 } else { 0.73 });
            motor_double(e, &log, [5.3, 7.1, 2.3, 4.7, 8.9, 9.3]);
            let info = info(e);
            let limits = e.mem.alloc(0x40);
            e.mem.set_u32(limits, 0x1111);
            e.mem.set_u32(limits + 4, 0x2222);
            e.mem.set_u32(info + 0x64, limits);
            let atom = motor_atom(e);
            let (rows_a, rows_b) = (identity(e), identity(e));
            let record = e.mem.alloc(0x80);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(info),
                Ptr::<()>::new(atom),
                Ptr::<()>::new(rows_a),
                Ptr::<()>::new(rows_b),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00cb_ff80])
        .run()
        .assert_same();
    }

    #[test]
    fn build_jacobian_from_ragdoll_motor_atom() {
        Diff::new(entry!(
            0x00d6_dd60,
            hkpbuildjacobianfromatoms_sweep::build_jacobian_from_ragdoll_motor_atom(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00cd_5530, 0x00dc_fff0])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            solver_globals(e);

            let log = Log::default();
            atan2_double(e, &log, 0.53);
            motor_double(e, &log, [5.3, 7.1, 2.3, 4.7, 8.9, 9.3]);

            e.register_double(SET_MUL_MAT3_MAT3, |e, a| {
                for axis in 0..3u32 {
                    let mut row = [0.0f32; 4];
                    row[axis as usize] = 1.0;
                    store_vec(e, a[0] + 0x10 * axis, row);
                }
                Ret::default()
            });
            let info = info(e);
            let limits = e.mem.alloc(0x80);
            e.mem.set_u32(info + 0x64, limits);
            let atom = e.mem.alloc(0x60);
            e.mem.set_u8(atom + 2, case.word(0) as u8);
            e.mem.set_u16(atom + 4, 0x20);
            e.mem.set_u16(atom + 6, 0x30);
            e.mem.set_u32(atom + 0x40, 0xaaa);
            e.mem.set_u32(atom + 0x48, 0xbbb);
            let (rows_a, rows_b) = (identity(e), identity(e));
            let record = e.mem.alloc(0x100);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(atom),
                Ptr::<()>::new(info),
                Ptr::<()>::new(rows_a),
                Ptr::<()>::new(rows_b),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00cb_ff80])
        .run()
        .assert_same();
    }

    #[test]
    fn the_friction_atom_passes_a_block_or_appends_the_placeholder() {
        Diff::new(entry!(
            0x00d6_e280,
            hkpbuildjacobianfromatoms_sweep::the_friction_atom_passes_a_block_or_appends_the_placeholder(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00dc_f100])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,1])])
        .setup(|e, case| {


        solver_globals(e);

        let log = Log::default();
        let sink = Rc::clone(&log);
        e.register_double(LINEAR_FRICTION, move |e, a| {
            let mut words = vec![a[1], a[2]];
            words.extend((0..10).map(|n| e.mem.u32(a[0] + 4 * n)));
            sink.borrow_mut().push((LINEAR_FRICTION, words));
            Ret::default()
        });
        let bodies = e.mem.alloc(0x40);
        store_vec(e, bodies + 0x30, [1.0, 2.0, 3.0, 4.0]);
        let rows = e.mem.alloc(0x40);
        store_vec(e, rows + 0x10, [5.0, 6.0, 7.0, 8.0]);
        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x64, 0x7777);
        let atom = e.mem.alloc(0x10);
        e.mem.set_u8(atom + 2, case.word(0) as u8);
        e.mem.set_u8(atom + 3, 1);
        e.mem.set_f32(atom + 4, 0.3);
        let record = e.mem.alloc(0x20);
        e.mem.set_f32(record, 2.0);
        let cursor = cell(e, record);
args![Ptr::<()>::new(atom),
            Ptr::<()>::new(info),
            Ptr::<()>::new(cursor),
            Ptr::<()>::new(rows),
            Ptr::<()>::new(bodies)].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn the_length_record_holds_the_directions_arms_and_the_stretch() {
        Diff::new(entry!(
            0x00d6_e300,
            hkpbuildjacobianfromatoms_sweep::the_length_record_holds_the_directions_arms_and_the_stretch(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[1,2])])
        .setup(|e, case| {


        solver_globals(e);
e.mem.set_f32(ANGLE_SCALE_TABLE+4,case.word(0) as f32 + 0.3);

        let points = spring_points();
        let info = info(e);
        let block = e.mem.alloc(0x50);
        for (index, point) in points.into_iter().enumerate() {
            store_vec(e, block + 0x10 * index as u32, point);
        }
        e.mem.set_f32(block + 0x40, 1.3);
        e.mem.set_f32(block + 0x44, 2.3);
        let record = e.mem.alloc(0x80);
        e.mem.set_f32(record, 2.0);
        let cursor = cell(e, record);
args![Ptr::<()>::new(block), Ptr::<()>::new(info), Ptr::<()>::new(cursor)].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn the_lowering_modifier_scales_the_info_copy_and_caps_the_node_entries() {
        Diff::new(entry!(
            0x00d6_ea70,
            hkpbuildjacobianfromatoms_sweep::the_lowering_modifier_scales_the_info_copy_and_caps_the_node_entries(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d7_2190])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 2, 4, 5])])
        .goes_by_address(&[0x00d6_f460])
        .setup(|e, case| {

        let kind = [0x16u16, 0x10, 0x17][case.word(0) as usize];

        solver_globals(e);

            let log = Log::default();
            for callee in [BUILD_CONTACT_JACOBIAN, BUILD_NOT_CONTACT_JACOBIAN] {
                let sink = Rc::clone(&log);
                e.register_double(callee, move |e, a| {
                    let copy = if callee == BUILD_CONTACT_JACOBIAN {
                        a[1]
                    } else {
                        a[2]
                    };
                    let mut words = a.to_vec();
                    words.extend([0x24, 0x40, 0x44].map(|offset| e.mem.u32(copy + offset)));
                    sink.borrow_mut().push((callee, words));
                    Ret::default()
                });
            }
            let info = e.mem.alloc(0x80);
            for (offset, value) in [
                (0, 2.3f32),
                (4, 3.7),
                (0x24, 5.1),
                (0x40, 7.3),
                (0x44, 11.7),
            ] {
                e.mem.set_f32(info + offset, value);
            }
            let (atom, child) = modifier_atom(e, kind);
            let node = if kind == 0x17 {
                let node = e.mem.alloc(0x100);
                e.mem.set_u16(node, 0x16);
                e.mem.set_u32(child + 0x14, node);
                node
            } else {
                child
            };
            e.mem.set_f32(atom + 0x20, 0.3);
            e.mem.set_f32(atom + 0x24, 0.7);
            e.mem.set_u16(node + 4, case.word(1) as u16);
            e.mem.set_u16(node + 6, 1);
            e.mem.set_u8(node + 0xa, 0x20);
            e.mem.set_f32(node + 0x4c, 1.3);
            e.mem.set_f32(node + 0x6c, 10.7);
            e.mem.set_f32(node + 0x60, 100.0);
            e.mem.set_f32(node + 0x80, 5.3);
            for entry in 2..case.word(1) {
                e.mem.set_f32(node + 0x4c + entry * 0x20, entry as f32 + 0.3);
                e.mem.set_f32(node + 0x60 + entry * 0x20, 100.0);
            }
            let record = e.mem.alloc(0x40);
            let cursor = cell(e, record + 0x10);
args![Ptr::<()>::new(info), Ptr::<()>::new(atom), Ptr::<()>::new(cursor)].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn the_scaling_modifier_wraps_the_jacobian_between_two_vector_records() {
        Diff::new(entry!(
            0x00d6_ecb0,
            hkpbuildjacobianfromatoms_sweep::the_scaling_modifier_wraps_the_jacobian_between_two_vector_records(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d7_1f90,0x00dc_ed90,0x00d7_2190])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,2])])
        .setup(|e, case| {


        solver_globals(e);

        let log = Log::default();
        let sink = Rc::clone(&log);
        e.register_double(PUSH_VECTOR_PAIR, move |e, a| {
            let mut words = a.to_vec();
            for pointer in &a[..2] {
                words.extend((0..4).map(|n| e.mem.u32(pointer + 4 * n)));
            }
            sink.borrow_mut().push((PUSH_VECTOR_PAIR, words));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(BUILD_CONTACT_JACOBIAN, move |e, a| {
            let mut words = a.to_vec();
            words.extend([e.mem.u32(a[1] + 0x30), e.mem.u32(a[1] + 0x34)]);
            sink.borrow_mut().push((BUILD_CONTACT_JACOBIAN, words));
            Ret::default()
        });
        let info = e.mem.alloc(0x80);
        let body_a = e.mem.alloc(0x80);
        let body_b = e.mem.alloc(0x80);
        store_vec(e, body_a + 0x30, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, body_b + 0x30, [5.0, 6.0, 7.0, 8.0]);
        e.mem.set_u32(info + 0x30, body_a);
        e.mem.set_u32(info + 0x34, body_b);
        let (atom, _node) = modifier_atom(e, 0x16);
        e.mem.set_u16(atom + 0x12, 0x0207);
        store_vec(e, atom + 0x20, [case.word(0) as f32;4]);
        store_vec(e, atom + 0x30, [3.0; 4]);
        let cursor = cell(e, 0x5000);
args![Ptr::<()>::new(atom), Ptr::<()>::new(info), Ptr::<()>::new(cursor)].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn build_jacobian_from_center_of_mass_changer_modifier() {
        Diff::new(entry!(
            0x00d6_edf0,
            hkpbuildjacobianfromatoms_sweep::build_jacobian_from_center_of_mass_changer_modifier(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[
            0x00c7_f700,
            0x00d7_1f90,
            0x00cd_4cc0,
            0x00cd_5610,
            0x00cd_4c70,
            0x00c7_f750,
            0x00dc_ee10,
            0x00d6_f460,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            solver_globals(e);

            let log = Log::default();
            e.register_double(SET_ROTATED_DIR, |e, a| {
                copy_vec(e, a[2], a[0]);
                Ret::default()
            });
            e.register_double(SET_CROSS_SKEW_SYMMETRIC, |e, a| {
                let source = load_vec(e, a[1]);
                for row in 0..3 {
                    store_vec(e, a[0] + 0x10 * row, [source[row as usize]; 4]);
                }
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SET_MUL_INVERSE, move |e, a| {
                sink.borrow_mut().push((SET_MUL_INVERSE, a.to_vec()));
                for row in 0..3 {
                    copy_vec(e, a[1] + 0x10 * row, a[0] + 0x10 * row);
                }
                Ret::default()
            });
            e.register_double(SCALE_ROWS, |e, a| {
                let factor = e.mem.f32(a[1]);
                for row in 0..3 {
                    let scaled = load_vec(e, a[0] + 0x10 * row).map(|lane| lane * factor);
                    store_vec(e, a[0] + 0x10 * row, scaled);
                }
                Ret::default()
            });
            e.register_double(SET_MUL3, |e, a| {
                copy_vec(e, a[1], a[0]);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SET_CENTER_OF_MASS, move |e, a| {
                let mut words = a.to_vec();
                words.extend(a[..2].iter().map(|matrix| e.mem.u32(*matrix)));
                sink.borrow_mut().push((SET_CENTER_OF_MASS, words));
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(BUILD_NOT_CONTACT_JACOBIAN, move |e, a| {
                let mut words = a.to_vec();
                for buffer in [e.mem.u32(a[2] + 0x30), e.mem.u32(a[2] + 0x34)] {
                    words.push(buffer);
                    for offset in [0x10, 0x40] {
                        words.extend((0..4).map(|n| e.mem.u32(buffer + offset + 4 * n)));
                    }
                }
                sink.borrow_mut().push((BUILD_NOT_CONTACT_JACOBIAN, words));
                Ret::default()
            });
            let info = e.mem.alloc(0x80);
            let body_a = e.mem.alloc(0x80);
            let body_b = e.mem.alloc(0x80);
            store_vec(e, body_a + 0x10, [10.0; 4]);
            store_vec(e, body_b + 0x10, [20.0; 4]);
            e.mem.set_u32(info + 0x30, body_a);
            e.mem.set_u32(info + 0x34, body_b);
            e.mem.set_u32(info + 0x38, 0x1111);
            e.mem.set_u32(info + 0x3c, 0x2222);
            let (atom, _node) = modifier_atom(e, 0x10);
            store_vec(e, atom + 0x20, [case.word(0) as f32, 2.0, 3.0, 0.0]);
            store_vec(e, atom + 0x30, [4.0, 5.0, 6.0, 0.0]);
            let cursor = cell(e, 0x6000);
            args![
                Ptr::<()>::new(atom),
                Ptr::<()>::new(info),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_jacobian_from_moving_surface_modifier() {
        Diff::new(entry!(
            0x00d6_f0c0,
            hkpbuildjacobianfromatoms_sweep::build_jacobian_from_moving_surface_modifier(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d7_2030, 0x00dc_edd0, 0x00d7_2190])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let second_body = case.word(0) == 0;

            solver_globals(e);

            let log = Log::default();
            e.register_double(COPY_BODY_DATA, |e, a| {
                for word in 0..0x20 {
                    let value = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, value);
                }
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ADD_VELOCITY, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|n| e.mem.u32(a[0] + 4 * n)));
                sink.borrow_mut().push((ADD_VELOCITY, words));
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(BUILD_CONTACT_JACOBIAN, move |e, a| {
                let mut words = a.to_vec();
                words.extend([e.mem.u32(a[1] + 0x30), e.mem.u32(a[1] + 0x34)]);
                sink.borrow_mut().push((BUILD_CONTACT_JACOBIAN, words));
                Ret::default()
            });
            let info = e.mem.alloc(0x80);
            let body_a = e.mem.alloc(0x80);
            let body_b = e.mem.alloc(0x80);
            store_vec(e, body_a + 0x10, [10.0; 4]);
            store_vec(e, body_b + 0x10, [20.0; 4]);
            e.mem.set_u32(info + 0x30, body_a);
            e.mem.set_u32(info + 0x34, body_b);
            e.mem.set_u32(info + 0x60, 0x1234_5678);
            e.mem.set_u32(info + 0x6c, u32::from(!second_body));
            let (atom, node) = modifier_atom(e, 0x16);
            store_vec(e, atom + 0x20, [1.0, 2.0, 3.0, 4.0]);
            e.mem.set_u16(node + 6, 1);
            e.mem.set_u8(node + 0xa, 3);
            store_vec(e, node + 0x40, [0.0, 1.0, 0.0, 0.0]);
            let record = e.mem.alloc(0x40);
            let cursor = cell(e, record + 0x10);
            args![
                Ptr::<()>::new(atom),
                Ptr::<()>::new(info),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn both_header_records_hold_the_ids_the_value_and_the_flag() {
        Diff::new(entry!(
            0x00d6_f2b0,
            hkpbuildjacobianfromatoms_sweep::both_header_records_hold_the_ids_the_value_and_the_flag(Ptr, Ptr, f32, u8)
        ))
        .family(&HAVOK)
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0,7])])
        .setup(|e, case| {


        axis_globals(e);

        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x60, 0xaa);
        e.mem.set_u32(info + 0x6c, 0x1111_2222);
        e.mem.set_u32(info + 0x70, 0x3333_4444);

            let record = e.mem.alloc(0x20);
            e.mem.set_f32(record, 2.0);
            let cursor = cell(e, record);
args![Ptr::<()>::new(info), Ptr::<()>::new(cursor), 1.5, case.word(0) as u8].to_vec()
})
.run()
        .assert_same();
    }

    #[test]
    fn build_jacobian_from_lin_motor_atom() {
        Diff::new(entry!(
            0x00d6_f300,
            hkpbuildjacobianfromatoms_sweep::build_jacobian_from_lin_motor_atom(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00dd_0260, 0x00dc_fff0, 0x00dd_03c0])
        .control_words(crate::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            solver_globals(e);

            let log = Log::default();
            let sink = Rc::clone(&log);
            e.register_double(LINEAR_VELOCITY_BEGIN, move |e, a| {
                sink.borrow_mut().push((LINEAR_VELOCITY_BEGIN, a.to_vec()));
                let seen = [e.mem.u32(a[4] + 8), e.mem.u32(a[4] + 0xc)];
                sink.borrow_mut().push((0, seen.to_vec()));
                e.mem.set_f32(a[4], 0.125);
                Ret::default()
            });
            motor_double(e, &log, [5.3, 7.1, 2.3, 4.7, 8.9, 9.3]);
            spy(e, LINEAR_VELOCITY_COMMIT, &log);
            let info = e.mem.alloc(0x80);
            let limits = e.mem.alloc(0x40);
            e.mem.set_u32(limits, 0x1111);
            e.mem.set_u32(limits + 4, 0x2222);
            e.mem.set_u32(info + 0x64, limits);
            let first = e.mem.alloc(0x40);
            store_vec(e, first + 0x30, [4.3, -0.7, 0.4, 0.0]);
            let second = e.mem.alloc(0x40);
            store_vec(e, second + 0x30, [1.1, 0.5, -0.3, 0.0]);
            store_vec(e, second + 0x10, [1.3, 0.2, 0.4, 0.0]);
            let atom = e.mem.alloc(0x20);
            e.mem.set_u8(atom + 2, case.word(0) as u8);
            e.mem.set_u8(atom + 3, 1);
            e.mem.set_u16(atom + 4, 0x10);
            e.mem.set_u16(atom + 6, 0x14);
            e.mem.set_f32(atom + 8, 2.7);
            e.mem.set_u32(atom + 0xc, 0xbeef);
            let record = e.mem.alloc(0x40);
            e.mem.set_f32(record, 2.0);
            let cursor = cell(e, record);
            args![
                Ptr::<()>::new(atom),
                Ptr::<()>::new(info),
                Ptr::<()>::new(first),
                Ptr::<()>::new(second),
                Ptr::<()>::new(cursor)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
