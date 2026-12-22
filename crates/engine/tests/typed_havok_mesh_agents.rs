//! Differential fixtures for mesh agents, welding and shape collections.
use engine as _;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
mod hkpmidphaseviewer_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmidphaseviewer_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const DISPLAY_AABB_CONSTRUCTOR: u32 = 0x00de_1210;

    const DISPLAY_AABB_SET_EXTENTS: u32 = 0x00de_1170;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ONES: u32 = 0x010c_7170;

    const PROCESS_ID: u32 = 0x0126_9024;

    const UNSIGNED_BIAS: u32 = 0x0109_9378;

    const ZERO: u32 = 0x0101_1d78;

    struct Callback {
        this: u32,
        world: u32,
    }

    const DESTROY_SLOT: u32 = 0x0900_0101;

    const HANDLER_SLOT: u32 = 0x0900_0102;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn install_allocator(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            let asked = e.mem.u32(a[1]);
            push(&sink, vec![90, asked]);
            e.mem.set_u32(a[1], asked + 8);
            Ret {
                eax: e.mem.alloc(asked + 8),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(log);
        e.register_double(FREE_SLOT, move |_, a| {
            push(&sink, vec![91, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }

    fn log_double(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            push(&sink, row);
            Ret::default()
        });
    }

    fn object_with_slot(e: &mut Engine, slot: u32, target: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + slot, target);
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object, vtable);
        object
    }

    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }

    fn put_node(
        e: &mut Engine,
        node: u32,
        low: [u32; 3],
        low_bytes: [u8; 3],
        shift: u8,
        high: [u32; 3],
        high_bytes: [u8; 3],
    ) {
        for i in 0..3u32 {
            e.mem.set_u32(node + 4 * i, low[i as usize]);
            e.mem.set_u8(node + 0xc + i, low_bytes[i as usize]);
            e.mem.set_u32(node + 0x10 + 4 * i, high[i as usize]);
            e.mem.set_u8(node + 0x1c + i, high_bytes[i as usize]);
        }
        e.mem.set_u8(node + 0xf, shift);
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0103;

    const FREE_SLOT: u32 = 0x0900_0104;

    #[test]
    fn hkp_midphase_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_a2f0,
            hkpmidphaseviewer_agent::hkp_midphase_viewer_post_simulation_callback(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00de_1210, 0x00de_1170, 0x00c9_08c0])
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let with_nodes: bool = true;

            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            install_allocator(e, &log);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.set_global(ZERO, 0.0f32);
            e.set_global(UNSIGNED_BIAS, 4294967296.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }
            e.set_global(PROCESS_ID, 0x42u32);

            e.register_double(ARRAY_RESERVE, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    push(&sink, vec![50, a[0], a[1], a[2], a[3]]);
                    let fresh = e.mem.alloc(a[2] * a[3]);
                    let used = e.mem.u32(a[1] + 4) * a[3];
                    for byte in 0..used {
                        let value = e.mem.u8(e.mem.u32(a[1]) + byte);
                        e.mem.set_u8(fresh + byte, value);
                    }
                    e.mem.set_u32(a[1], fresh);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                }
            });
            log_double(e, DISPLAY_AABB_CONSTRUCTOR, &log, 60);
            e.register_double(DISPLAY_AABB_SET_EXTENTS, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    let mut row = vec![70, a[0]];
                    row.extend((0..4).map(|i| e.mem.u32(a[1] + 4 * i)));
                    row.extend((0..4).map(|i| e.mem.u32(a[2] + 4 * i)));
                    push(&sink, row);
                    Ret::default()
                }
            });
            e.register_double(HANDLER_SLOT, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    let size = e.mem.u32(a[1] + 4);
                    let mut row = vec![
                        80,
                        e.mem.u32(a[1] + 4),
                        e.mem.u32(a[1] + 8),
                        a[2],
                        a[3],
                        a[4],
                    ];
                    row.extend((0..size).map(|i| e.mem.u32(e.mem.u32(a[1]) + 4 * i)));
                    push(&sink, row);
                    Ret::default()
                }
            });
            log_double(e, DESTROY_SLOT, &log, 40);

            let block = e.mem.alloc(0x80);
            let this = block + 0x20;
            let old_vtable = e.mem.alloc(0x10);
            e.mem.set_u32(old_vtable, DESTROY_SLOT);
            let old = e.mem.alloc(0x80);
            e.mem.set_u32(old, old_vtable);
            e.mem.set_u32(this + 4, old);
            e.mem.set_u32(this + 8, 1);
            e.mem.set_u32(this + 0xc, 1);
            let handler = object_with_slot(e, 0x38, HANDLER_SLOT);
            e.mem.set_u32(this - 0x10, handler);

            let world = e.mem.alloc(0x100);
            let transform = e.mem.alloc(0x80);
            for (lane, value) in [1.3f32, 2.7, 3.9, 0.0].into_iter().enumerate() {
                e.mem.set_f32(transform + 0x20 + 4 * lane as u32, value);
            }
            for (lane, value) in [2.3f32, 4.7, 8.1, 5.3].into_iter().enumerate() {
                e.mem.set_f32(transform + 0x40 + 4 * lane as u32, value);
            }
            e.mem.set_u32(world + 0x78, transform);
            if with_nodes {
                let nodes = e.mem.alloc(0x40);
                put_node(
                    e,
                    nodes,
                    [100, 50, 10],
                    [3, 1, 2],
                    2,
                    [200, 100, 30],
                    [1, 2, 3],
                );
                put_node(
                    e,
                    nodes + 0x20,
                    [0xffff_fffb, 0x8000_0081, 0x0100_0001],
                    [0, 0, 0],
                    0,
                    [8, 8, 8],
                    [0, 0, 0],
                );
                let child_a = e.mem.alloc(0x60);
                e.mem.set_u16(child_a + 0x50, 2);
                e.mem.set_u32(child_a + 0x54, nodes);
                let child_b = e.mem.alloc(0x60);
                e.mem.set_u16(child_b + 0x50, 3);
                let child_c = e.mem.alloc(0x60);
                e.mem.set_u32(child_c + 0x54, nodes);
                let children_a = e.mem.alloc(8);
                e.mem.set_u32(children_a, child_a);
                e.mem.set_u32(children_a + 4, child_b);
                let entity_a = e.mem.alloc(0x60);
                e.mem.set_u32(entity_a + 0x48, children_a);
                e.mem.set_u32(entity_a + 0x4c, 2);
                let children_c = e.mem.alloc(8);
                e.mem.set_u32(children_c, child_c);
                let entity_c = e.mem.alloc(0x60);
                e.mem.set_u32(entity_c + 0x48, children_c);
                e.mem.set_u32(entity_c + 0x4c, 1);
                let first = e.mem.alloc(8);
                e.mem.set_u32(first, entity_a);
                let second = e.mem.alloc(8);
                e.mem.set_u32(second, entity_c);
                e.mem.set_u32(world + 0x28, first);
                e.mem.set_u32(world + 0x2c, 1);
                e.mem.set_u32(world + 0x34, second);
                e.mem.set_u32(world + 0x38, case.word(0));
            }
            let c = Callback { this, world };
            let _old = e.mem.u32(c.this + 4);
            args![c.this, c.world].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppaabbcastvirtualmachine_box_casts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmoppaabbcastvirtualmachine_box_casts;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree() {
        Diff::new(entry!(0x00da_71c0, hkpmoppaabbcastvirtualmachine_box_casts::hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(Ptr, Ptr, Ptr, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .control_words(super::ROUNDING_BY_THREAD)
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u8(0x0126_9b0c, 1);
                e.set_global(0x0101_2070, 1.0f64);
                e.set_global(0x0101_2060, 0.0f64);
                for lane in 0..4u32 {
                    e.mem.set_f32(0x010e_c7f0 + 4 * lane, 1.0);
                }
                let shape = e.mem.alloc(32);
                let tail = e.mem.alloc(4);
                e.mem.set_u8(tail, 1);
                e.register_double(0x0200_0100, move |_, _| shape.into_ret());
                e.register_double(0x0200_0120, move |_, _| tail.into_ret());
                e.register_double(0x0200_0140, |e, a| {
                    e.mem.set_f32(a[3] + 4, 0.37);
                    Ret::default()
                });
                let code: &[u8] = match case.word(0) {
                    0 => &[0x09u8, 5, 0x31],
                    1 => &[0x01, 3, 5, 7, 0x29, 0x00, 0x03, 0x07, 0x00, 0x09, 0x13, 0x31],
                    _ => &[0x13, 10, 5, 1, 0x00, 0x31],
                };
                let shape_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(shape_vtable + 0x14, 0x0200_0100);
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0x10, shape_vtable);
                let inner = e.mem.alloc(0x40);
                e.mem.set_u32(inner + 0x34, table);
                let code_object = e.mem.alloc(0x40);
                e.mem.set_u32(inner + 0x14, code_object);
                let holder = e.mem.alloc(0x20);
                e.mem.set_u32(holder, inner);
                e.mem.set_u32(holder + 8, 0x7777);
                let base = e.mem.alloc(0x1100);
                e.mem.write(base, code);
                e.mem.set_u32(code_object + 0x20, base);
                e.mem.set_f32(code_object + 0x1c, 3.7);
                let tail_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(tail_vtable + 4, 0x0200_0120);
                let tail_object = e.mem.alloc(0x20);
                e.mem.set_u32(tail_object, tail_vtable);
                let keys = e.mem.alloc(0x1000);
                e.mem.set_u8(keys + 0x1a0, 2);
                e.mem.set_u32(keys + 2 * 0x14 + 0x9ac, 0x0200_0140);
                let list = e.mem.alloc(0x20);
                e.mem.set_u32(list, keys);
                e.mem.set_u32(list + 0xc, tail_object - 0xc);
                let chain = e.mem.alloc(0x20);
                let chain_end = e.mem.alloc(0x20);
                e.mem.set_u32(chain, chain_end);
                e.mem.set_u32(chain_end + 0xc, 0x0800_0000);
                let top = e.mem.alloc(0x60);
                e.mem.set_u32(top + 0x30, list);
                e.mem.set_u32(top + 0x34, chain);
                e.mem.set_u32(top + 0x38, holder);
                let out = e.mem.alloc(0x10);
                e.mem.set_f32(out + 4, 1.0);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x10, code_object);
                e.mem.set_f32(this + 0x14, 1.0 / 3.7);
                e.mem.set_f32(this + 0x1c, 1.0);
                e.mem.set_f32(this + 0x20, 1.0);
                e.mem.set_u32(this + 0x24, out);
                e.mem.set_u32(this + 0x28, 0x5555);
                e.mem.set_u32(this + 0x2c, top);
                let rec = e.mem.alloc(0x40);
                let ray = e.mem.alloc(0x20);
                if case.word(0) == 1 {
                    e.mem.set_f32(rec, 0.13);
                    e.mem.set_f32(rec + 0x10, 1.71);
                    e.mem.set_f32(rec + 0x20, 2.91);
                    e.mem.set_f32(rec + 0x28, 1.37);
                    e.mem.set_f32(ray, 200.0);
                    e.mem.set_f32(ray + 4, 2.3);
                    e.mem.set_f32(ray + 8, 1.7);
                    e.mem.set_f32(ray + 0x10, 800.0);
                    e.mem.set_f32(ray + 0x14, 5.1);
                    e.mem.set_f32(ray + 0x18, -0.9);
                } else if case.word(0) == 2 {
                    e.mem.set_f32(rec + 0x14, 1.37);
                    e.mem.set_f32(rec + 0x18, 2.91);
                    e.mem.set_f32(rec + 0x28, 1.37);
                    e.mem.set_f32(ray + 4, 0.3);
                    e.mem.set_f32(ray + 8, 0.4);
                    e.mem.set_f32(ray + 0x14, 15.2);
                    e.mem.set_f32(ray + 0x18, 20.1);
                } else {
                    e.mem.set_f32(rec + 0x28, 1.37);
                }

                args![this, rec, base, ray, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_mopp_aabb_cast_virtual_machine_aabb_cast() {
        Diff::new(entry!(
            0x00da_8180,
            hkpmoppaabbcastvirtualmachine_box_casts::hkp_mopp_aabb_cast_virtual_machine_aabb_cast(
                Ptr, Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u8(0x0126_9b0c, 1);
            e.set_global(0x010d_5198, 1.52587890625e-05f64);
            e.set_global(0x0102_1928, 3.0f64);
            let shape = e.mem.alloc(32);
            let tail = e.mem.alloc(4);
            e.mem.set_u8(tail, 1);
            e.register_double(0x0200_0100, move |_, _| shape.into_ret());
            e.register_double(0x0200_0120, move |_, _| tail.into_ret());
            e.register_double(0x0200_0140, |e, a| {
                e.mem.set_f32(a[3] + 4, 0.37);
                Ret::default()
            });
            let code = &[0x09u8, 5, 0x31];
            let shape_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(shape_vtable + 0x14, 0x0200_0100);
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x10, shape_vtable);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(inner + 0x34, table);
            let code_object = e.mem.alloc(0x40);
            e.mem.set_u32(inner + 0x14, code_object);
            for (lane, v) in [0.3f32, -0.7, 1.1, 0.0].into_iter().enumerate() {
                e.mem.set_f32(code_object + 0x10 + 4 * lane as u32, v);
            }
            let holder = e.mem.alloc(0x20);
            e.mem.set_u32(holder, inner);
            e.mem.set_u32(holder + 8, 0x7777);
            let base = e.mem.alloc(0x1100);
            e.mem.write(base, code);
            e.mem.set_u32(code_object + 0x20, base);
            e.mem
                .set_f32(code_object + 0x1c, 3.7 + case.word(0) as f32 * 0.6);
            let tail_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(tail_vtable + 4, 0x0200_0120);
            let tail_object = e.mem.alloc(0x20);
            e.mem.set_u32(tail_object, tail_vtable);
            let keys = e.mem.alloc(0x1000);
            e.mem.set_u8(keys + 0x1a0, 2);
            e.mem.set_u32(keys + 2 * 0x14 + 0x9ac, 0x0200_0140);
            let list = e.mem.alloc(0x20);
            e.mem.set_u32(list, keys);
            e.mem.set_u32(list + 0xc, tail_object - 0xc);
            let chain = e.mem.alloc(0x20);
            let chain_end = e.mem.alloc(0x20);
            e.mem.set_u32(chain, chain_end);
            e.mem.set_u32(chain_end + 0xc, 0x0800_0000);
            let top = e.mem.alloc(0x60);
            for (lane, v) in [1.3f32, 2.7, -3.1, 0.0].into_iter().enumerate() {
                e.mem.set_f32(top + 4 * lane as u32, v);
            }
            for (lane, v) in [4.1f32, -1.9, 5.7, 0.0].into_iter().enumerate() {
                e.mem.set_f32(top + 0x10 + 4 * lane as u32, v);
            }
            for (lane, v) in [1.17f32, 2.31, 3.73, 0.0].into_iter().enumerate() {
                e.mem.set_f32(top + 0x20 + 4 * lane as u32, v);
            }
            e.mem.set_u32(top + 0x30, list);
            e.mem.set_u32(top + 0x34, chain);
            e.mem.set_u32(top + 0x38, holder);
            let out = e.mem.alloc(0x10);
            e.mem.set_f32(out + 4, 1.0);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x10, code_object);
            e.mem.set_f32(this + 0x14, 1.0);
            e.mem.set_f32(this + 0x1c, 1.0);
            e.mem.set_f32(this + 0x20, 1.0);
            e.mem.set_u32(this + 0x24, out);
            e.mem.set_u32(this + 0x28, 0x5555);
            e.mem.set_u32(this + 0x2c, top);

            args![this, top, out, 0x6666u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmeshweldingutility_convex_pairs {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmeshweldingutility_convex_pairs;
    const ANGLE_STEP: u32 = 0x010c_d5a8;
    const ANGLE_BASE: u32 = 0x0101_ff40;
    const VERTEX_TOLERANCE: u32 = 0x0101_7d00;
    const PERPENDICULAR_LIMIT: u32 = 0x0103_c7c8;
    const SPAN_LIMIT: u32 = 0x0102_90b8;
    const PI: u32 = 0x0102_b3c8;
    const ZERO: u32 = 0x0101_1d78;
    const THREE: u32 = 0x0101_7718;
    const HALF: u32 = 0x0101_6248;
    const ONES: u32 = 0x010e_c7f0;
    const NORMAL_SIGN_MASK: u32 = 0x010c_4c00;
    const BOX_MINIMUM_START: u32 = 0x0104_da48;
    const BOX_MAXIMUM_START: u32 = 0x0104_e148;
    const PRISM_MARGIN: u32 = 0x0101_81bc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ARRAY_RESERVE: u32 = 0x00c9_0940;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const ARRAY_INSERT: u32 = 0x00dd_ecd0;
    const SORT_RECORDS: u32 = 0x00dd_eb70;
    const RECORDS_DIFFER: u32 = 0x00dd_ce80;
    const TRIANGLE_NORMAL: u32 = 0x00dd_d620;
    const SET_FIELD: u32 = 0x00dd_cdd0;
    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    const SLOT_A: u32 = 0x0900_0011;
    const SLOT_B: u32 = 0x0900_0012;
    const SLOT_C: u32 = 0x0900_0013;
    const SLOT_D: u32 = 0x0900_0014;
    const SLOT_E: u32 = 0x0900_0015;
    const SLOT_F: u32 = 0x0900_0016;
    const SLOT_G: u32 = 0x0900_0017;
    const SLOT_H: u32 = 0x0900_0018;
    const SLOT_I: u32 = 0x0900_0019;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Lanes = [f32; 4];
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn store(e: &mut Engine, at: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(at.wrapping_add(4 * lane as u32), *value);
        }
    }
    fn set_angle_constants(e: &mut Engine) {
        e.set_global(ANGLE_STEP, f64::from_bits(0x3fca_ceea_0000_0000));
        e.set_global(ANGLE_BASE, f64::from_bits(0x4009_21fb_6000_0000));
    }
    fn new_triangle(e: &mut Engine, v0: Lanes, v1: Lanes, v2: Lanes) -> u32 {
        let t = e.mem.alloc(0x60);
        e.mem.set_u32(t + 0xc, 3);
        store(e, t + 0x20, v0);
        store(e, t + 0x30, v1);
        store(e, t + 0x40, v2);
        t
    }
    fn bits(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(at + 4 * i)).collect()
    }
    fn log_calls(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret::default()
        });
    }
    fn router_with_allocator(e: &mut Engine, free_slot: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, free_slot);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }
    fn register_reserve(e: &mut Engine) {
        e.register_double(ARRAY_RESERVE, |e, a| {
            let data = e.mem.alloc(8 * 12);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
    }
    fn angle_records(e: &mut Engine, records: &[[f32; 3]]) -> u32 {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(PI, std::f32::consts::PI);
        e.set_global(SPAN_LIMIT, f64::from_bits(0x3fe3_3333_4000_0000));
        let frees: Log = Rc::default();
        let sink = Rc::clone(&frees);
        e.register_double(SLOT_A, move |e, a| {
            let mut row = vec![a[1], a[2]];
            row.extend(bits(e, a[1], a[2] / 4));
            sink.borrow_mut().push(row);
            Ret::default()
        });
        router_with_allocator(e, SLOT_A);
        let sorts: Log = Rc::default();
        log_calls(e, SORT_RECORDS, &sorts, 1);
        register_reserve(e);
        e.register_double(RECORDS_DIFFER, |e, a| {
            let different = (e.mem.f32(a[1] + 8) - e.mem.f32(a[2] + 8)).abs() >= 0.001;
            e.mem.set_u8(a[0], u8::from(different));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(12 * records.len().max(1) as u32);
        for (i, record) in records.iter().enumerate() {
            for (j, value) in record.iter().enumerate() {
                e.mem.set_f32(data + 12 * i as u32 + 4 * j as u32, *value);
            }
        }
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, records.len() as u32);
        this
    }
    fn neighbour(e: &mut Engine, log: &Log) -> Vec<u32> {
        e.map(0x0100_0000, 0x0030_0000);
        set_angle_constants(e);
        e.set_global(PI, std::f32::consts::PI);
        e.set_global(BOX_MINIMUM_START, f32::from_bits(0x7f7f_ffee));
        e.set_global(BOX_MAXIMUM_START, f32::from_bits(0xff7f_ffee));
        e.set_global(PRISM_MARGIN, 0.05f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(VERTEX_TOLERANCE, 0.001f32);
        e.set_global(PERPENDICULAR_LIMIT, f64::from_bits(0x3fa9_9999_a000_0000));
        e.set_global(SPAN_LIMIT, f64::from_bits(0x3fe3_3333_4000_0000));
        store(e, ONES, [1.0; 4]);
        for (lane, sign) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
            .iter()
            .enumerate()
        {
            e.mem.set_u32(NORMAL_SIGN_MASK + 4 * lane as u32, *sign);
        }
        let own = new_triangle(e, [0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]);
        let other = new_triangle(e, [1.0, 0.0, 0.0, 0.0], [0.0; 4], [0.0, -1.0, 0.0, 0.0]);
        // The collection: vtable slots 0x2C and 0x30, the container at +0x10.
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x2c, SLOT_A);
        e.mem.set_u32(vtable + 0x30, SLOT_B);
        let collection = e.mem.alloc(0x40);
        e.mem.set_u32(collection, vtable);
        e.mem.set_u8(collection + 0x15, 4);
        let container_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(container_vtable + 8, SLOT_C);
        e.mem.set_u32(container_vtable + 0xc, SLOT_D);
        e.mem.set_u32(container_vtable + 0x14, SLOT_E);
        e.mem.set_u32(collection + 0x10, container_vtable);
        log_calls(e, SLOT_A, log, 1);
        log_calls(e, SLOT_B, log, 2);
        e.register_double(SLOT_C, |_, _| Ret {
            eax: 5,
            ..Ret::default()
        });
        e.register_double(SLOT_D, |_, _| Ret {
            eax: 0xffff_ffff,
            ..Ret::default()
        });
        e.register_double(SLOT_E, move |_, _| Ret {
            eax: own,
            ..Ret::default()
        });
        // The instance shape: slot 0x30 answers the box query, slot 0x10 is its collection.
        let shape_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(shape_vtable + 0x30, SLOT_F);
        e.mem.set_u32(shape_vtable + 0x10, SLOT_G);
        let shape = e.mem.alloc(0x10);
        e.mem.set_u32(shape, shape_vtable);
        let other_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(other_vtable + 0x14, SLOT_H);
        let other_container = e.mem.alloc(0x10);
        e.mem.set_u32(other_container, other_vtable);
        e.register_double(SLOT_G, move |_, _| Ret {
            eax: other_container,
            ..Ret::default()
        });
        e.register_double(SLOT_H, move |_, _| Ret {
            eax: other,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SLOT_F, move |e, a| {
            let mut row = vec![3];
            row.extend(bits(e, a[1], 8));
            sink.borrow_mut().push(row);
            let storage = e.mem.u32(a[2]);
            e.mem.set_u32(storage, 7);
            e.mem.set_u32(a[2] + 4, 1);
            Ret::default()
        });
        let instances = e.mem.alloc(8);
        let entries = e.mem.alloc(0x50);
        e.mem.set_u32(entries + 0x40, shape);
        e.mem.set_u32(instances, entries);
        e.mem.set_u32(instances + 4, 1);
        let transform = e.mem.alloc(0x40);
        // The relative transform is the identity.
        e.register_double(SET_MUL_INVERSE_MUL, |e, a| {
            store(e, a[0], [1.0, 0.0, 0.0, 0.0]);
            store(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store(e, a[0] + 0x30, [0.0; 4]);
            Ret::default()
        });
        e.register_double(TRIANGLE_NORMAL, |e, a| {
            store(e, a[3], [0.0, 0.0, 1.0, 0.0]);
            Ret::default()
        });
        e.register_double(SET_FIELD, |_, a| Ret {
            eax: (a[0] & !(0x1f << (5 * a[1]))) | (a[2] << (5 * a[1])),
            ..Ret::default()
        });
        register_reserve(e);
        router_with_allocator(e, SLOT_I);
        log_calls(e, SLOT_I, log, 20);
        let sink = Rc::clone(log);
        e.register_double(ARRAY_INSERT, move |e, a| {
            let array = a[0];
            let mut row = vec![40, a[0], a[1], a[2]];
            let record = bits(e, a[3], 3);
            row.extend(&record);
            sink.borrow_mut().push(row);
            if e.mem.u32(array) == 0 {
                let data = e.mem.alloc(8 * 12);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, 8);
            }
            let size = e.mem.u32(array + 4);
            let slot = e.mem.u32(array) + 12 * size;
            for (i, word) in record.iter().enumerate() {
                e.mem.set_u32(slot + 4 * i as u32, *word);
            }
            e.mem.set_u32(array + 4, size + 1);
            Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(ATAN2_APPROXIMATION, move |_, a| {
            let mut row = vec![30];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret {
                st0: 0.5,
                ..Ret::default()
            }
        });
        args![transform, collection, 1u32, instances, 0u32].to_vec()
    }
    #[test]
    fn hkp_mesh_welding_utility_compute_welding_info_multi_shape() {
        Diff::new(entry!(
            0x00dd_dcd0,
            hkpmeshweldingutility_convex_pairs::hkp_mesh_welding_utility_compute_welding_info_multi_shape(Ptr, Ptr, u32, Ptr, u32)
        ))
            .goes_by_address(&[0x00dd_d620, 0x00cb_22f0, 0x00dd_ced0, 0x00dd_cf60, 0x00dd_d040, 0x00dd_d5a0, 0x00dd_d940, 0x00dd_d0b0, 0x00dd_ecf0, 0x00c8_5750, 0x00dd_ed60, 0x00dd_ce10])
.allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                if case.word(0) == 2 {
                    return neighbour(e, &Rc::default());
                }
                let collection = e.mem.alloc(64);
                let vt = e.mem.alloc(64);
                let container = e.mem.alloc(32);
                e.mem.set_u32(collection, vt);
                e.mem.set_u32(collection + 16, container);
                e.mem.set_u8(collection + 21, 2);
                e.mem.set_u32(vt + 44, 0x0200_0100);
                e.mem.set_u32(container + 8, 0x0200_0110);
                e.register_double(0x0200_0100, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x0200_0110, |_, _| Ret {
                    eax: u32::MAX,
                    ..Ret::default()
                });

                args![0u32, collection, case.word(0), 0u32, 0u32].to_vec()
            })
            .goes_by_address(&[0x00dd_cdd0])
            .run()
            .assert_same();
    }

    #[test]
    fn default_welding_angle() {
        Diff::new(entry!(
            0x00dd_ed60,
            hkpmeshweldingutility_convex_pairs::default_welding_angle(Ptr) -> f32
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let rows: &[[f32; 3]] = match case.word(0) {
                0 => &[],
                1 => &[[0.13, 0.37, 1.1]],
                2 => &[
                    [0.03, 0.33, 1.1],
                    [0.1, 0.43, 1.1],
                    [0.17, 0.51, 2.3],
                    [0.11, 0.72, 4.1],
                    [0.05, 0.66, 4.1],
                ],
                _ => &[[0.1, 0.700_000_05, 1.9], [0.1, 0.700_000_05, 3.3]],
            };
            let records = angle_records(e, rows);
            e.mem.set_f32(records, 2.5);
            args![records].to_vec()
        })
        .goes_by_address(&[0x00dd_ce80, 0x00dd_eb70])
        .run()
        .assert_same();
    }
}
mod hkpmeshweldingutility_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmeshweldingutility_dispatch;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ANGLE_BASE: u32 = 0x0101_ff40;

    const ANGLE_STEP: u32 = 0x010c_d5a8;

    fn set_angle_constants(e: &mut Engine) {
        e.set_global(ANGLE_STEP, f64::from_bits(0x3fca_ceea_0000_0000));
        e.set_global(ANGLE_BASE, f64::from_bits(0x4009_21fb_6000_0000));
    }

    type Lanes = [f32; 4];

    const VERTEX_TOLERANCE: u32 = 0x0101_7d00;

    fn store(e: &mut Engine, at: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(at.wrapping_add(4 * lane as u32), *value);
        }
    }

    fn new_triangle(e: &mut Engine, v0: Lanes, v1: Lanes, v2: Lanes) -> u32 {
        let t = e.mem.alloc(0x60);
        e.mem.set_u32(t + 0xc, 3);
        store(e, t + 0x20, v0);
        store(e, t + 0x30, v1);
        store(e, t + 0x40, v2);
        t
    }

    const PERPENDICULAR_LIMIT: u32 = 0x0103_c7c8;

    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const ARRAY_INSERT: u32 = 0x00dd_ecd0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SLOT_A: u32 = 0x0900_0011;

    fn bits(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(at + 4 * i)).collect()
    }

    fn router_with_allocator(e: &mut Engine, free_slot: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, free_slot);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }

    #[test]
    fn the_angle_quantizer_finds_the_first_index_not_below_the_value() {
        Diff::new(entry!(0x00dd_ce10, hkpmeshweldingutility_dispatch::the_angle_quantizer_finds_the_first_index_not_below_the_value(f32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .control_words(super::ROUNDING_BY_THREAD)
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0x3f860a92,0x3f800000,0x3f8ccccd,0x3f000000,0x40a00000,0x7fc00000])]).setup(|e, c| {
                e.map(0x0100_0000, 0x0030_0000);

                set_angle_constants(e);
                args![c.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn same_triangle_compares_the_three_vertices_within_a_tolerance() {
        Diff::new(entry!(0x00dd_ced0, hkpmeshweldingutility_dispatch::same_triangle_compares_the_three_vertices_within_a_tolerance(Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.set_global(VERTEX_TOLERANCE, 0.001f32);
                let a = new_triangle(e, [0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]);
                let b = new_triangle(
                    e,
                    [0.0, 0.0, 0.0005, 9.0],
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                );
                e.mem.set_f32(b, case.word(0) as f32);let result = e.mem.alloc(8);
                args![result, a, b].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn nearly_perpendicular_is_an_absolute_dot_below_the_limit() {
        Diff::new(entry!(0x00dd_d040, hkpmeshweldingutility_dispatch::nearly_perpendicular_is_an_absolute_dot_below_the_limit(Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.set_global(PERPENDICULAR_LIMIT, f64::from_bits(0x3fa9_9999_a000_0000));
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let result = e.mem.alloc(8);
                store(e, a, [1.0, 0.0, 0.0, 9.0]);
                for (dot, want) in [(0.049f32, 1), (-0.049, 1), (0.06, 0), (-0.06, 0)] {
                    store(e, b, [dot, 1.0, 0.0, 9.0]);
                    assert_eq!(e.call(0x00ddd040, &args![result, a, b]).u32(), result);
                    assert_eq!(e.mem.u8(result), want, "dot {dot}");
                }
                store(e, b, [if case.word(0)==0 {f32::NAN}else{0.04}, 1.0, 0.0, 0.0]);
                args![result, a, b].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_angle_helper_passes_the_two_dot_products_to_the_atan2_approximation() {
        Diff::new(entry!(0x00dd_d5a0, hkpmeshweldingutility_dispatch::the_angle_helper_passes_the_two_dot_products_to_the_atan2_approximation(Ptr, Ptr, Ptr) -> f32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let seen: Log = Rc::default();
                let sink = Rc::clone(&seen);
                e.register_double(ATAN2_APPROXIMATION, move |_, a| {
                    sink.borrow_mut().push(a.to_vec());
                    Ret {
                        st0: 0.75,
                        ..Ret::default()
                    }
                });
                let (x, y, z) = (e.mem.alloc(16), e.mem.alloc(16), e.mem.alloc(16));
                store(e, x, [1.0, 0.0, 0.0, 5.0]);
                store(e, y, [0.0, 2.0, 0.0, 5.0]);
                store(e, z, [1.0+case.word(0) as f32, 1.0, 0.0, 5.0]);
                args![x, y, z].to_vec()
            })
            .goes_by_address(&[0x00cb_ff80])
            .run()
            .assert_same();
    }

    #[test]
    fn insertion_index_is_one_past_the_first_smaller_first_float() {
        Diff::new(entry!(0x00dd_ecf0, hkpmeshweldingutility_dispatch::insertion_index_is_one_past_the_first_smaller_first_float(Ptr, f32, f32, f32)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0x40000000,0x41100000,0x3f000000,0x40400000])]).goes_by_address(&[0x00dd_ecd0])
            .setup(|e, c| {
                let inserts: Log = Rc::default();
                let sink = Rc::clone(&inserts);
                e.register_double(ARRAY_INSERT, move |e, a| {
                    let mut row = a.to_vec();
                    row.extend(bits(e, a[3], 3));
                    sink.borrow_mut().push(row);
                    Ret::default()
                });
                let _allocator = router_with_allocator(e, SLOT_A);
                let this = e.mem.alloc(0x20);
                let data = e.mem.alloc(0x40);
                for (i, value) in [5.0f32, 3.0, 1.0].iter().enumerate() {
                    e.mem.set_f32(data + 12 * i as u32, *value);
                }
                e.mem.set_u32(this + 4, data);
                e.mem.set_u32(this + 8, 3);
                let signalling = f32::from_bits(0x7fa0_0000);
                args![this,c.word(0),signalling,7.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmidphaseviewer_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmidphaseviewer_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_VIEWER_DESTRUCTOR: u32 = 0x00dd_cc60;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_LISTENER: u32 = 0x00c9_18e0;

    const DESTROY_SLOT: u32 = 0x0900_0101;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn install_allocator(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            let asked = e.mem.u32(a[1]);
            push(&sink, vec![90, asked]);
            e.mem.set_u32(a[1], asked + 8);
            Ret {
                eax: e.mem.alloc(asked + 8),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(log);
        e.register_double(FREE_SLOT, move |_, a| {
            push(&sink, vec![91, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }

    fn log_double(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            push(&sink, row);
            Ret::default()
        });
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0103;

    const FREE_SLOT: u32 = 0x0900_0104;

    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }

    #[test]
    fn the_destructor_drops_the_listener_and_the_displays_and_resets_the_list() {
        Diff::new(entry!(0x00d6_a750, hkpmidphaseviewer_dispatch::the_destructor_drops_the_listener_and_the_displays_and_resets_the_list(Ptr)))

            .goes_by_address(&[0x00c9_18e0,0x00c8_5750,0x00dd_cc60]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                let log: Log = Rc::default();
                install_allocator(e, &log);
                log_double(e, REMOVE_LISTENER, &log, 1);
                log_double(e, BASE_VIEWER_DESTRUCTOR, &log, 2);
                log_double(e, DESTROY_SLOT, &log, 3);
                let this = e.mem.alloc(0x80);
                let world = e.mem.alloc(0x80);
                let lists = e.mem.alloc(8);
                e.mem.set_u32(lists, 0x111);
                e.mem.set_u32(lists + 4, 0x222);
                e.mem.set_u32(world + 0x6c, lists);
                e.mem.set_u32(world + 0x70, 2);
                e.mem.set_u32(this + 0x24, world);
                let data = e.mem.alloc(0x100);
                let vtable = e.mem.alloc(0x10);
                e.mem.set_u32(vtable, DESTROY_SLOT);
                e.mem.set_u32(data, vtable);
                e.mem.set_u32(data + 0x80, vtable);
                e.mem.set_u32(this + 0x2c, data);
                e.mem.set_u32(this + 0x30, 1+case.word(0));
                e.mem.set_u32(this + 0x34, 2);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmoppaabbcastvirtualmachine_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmoppaabbcastvirtualmachine_dispatch;
    use engine_typed::havok::HAVOK;
    #[test]
    fn the_record_copy_moves_vectors_floats_and_words() {
        Diff::new(entry!(
            0x00da_7180,
            hkpmoppaabbcastvirtualmachine_dispatch::the_record_copy_moves_vectors_floats_and_words(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let from = e.mem.alloc(0x40);
            let to = e.mem.alloc(0x40);
            for i in 0..8 {
                e.mem.set_f32(from + 4 * i, i as f32 + 0.5);
            }
            e.mem.set_u32(from + 0x24, 0x1111);
            e.mem.set_u32(from + 0x2c, 0x2222);
            e.mem.set_u32(from + 0x30, 0x3333);
            e.mem.set_u32(from + 0x34, 0x4444);

            e.mem.set_u32(from + 0x20, 0x7f80_0001 + case.word(0));
            e.mem.set_u32(from + 0x28, 0x7fa0_0000);
            args![to, from].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmeshweldingutility_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmeshweldingutility_geometry;
    use engine_typed::havok::HAVOK;
    #[test]
    fn run_clip() {
        Diff::new(entry!(0x00dd_d0b0, hkpmeshweldingutility_geometry::run_clip(Ptr, Ptr, Ptr, i32, Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .control_words(super::ROUNDING_BY_THREAD)
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                let result = e.mem.alloc(8);
                let planes = e.mem.alloc(64);
                let a = e.mem.alloc(16);
                let b = e.mem.alloc(16);
                let out_a = e.mem.alloc(8);
                let out_b = e.mem.alloc(8);
                for lane in 0..4u32 {
                    e.mem.set_f32(0x010e_c7f0 + 4 * lane, 1.0);
                }
                for (lane, v) in [0.7f32, -0.3, 0.4, -0.15].into_iter().enumerate() {
                    e.mem.set_f32(planes + 4 * lane as u32, v);
                }
                for (lane, v) in [-0.3f32, 0.2, 0.1, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(a + 4 * lane as u32, v);
                }
                for (lane, v) in [1.3 + case.word(0) as f32 * 0.7, 0.9, -0.7, 0.0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_f32(b + 4 * lane as u32, v);
                }
                e.mem.set_u8(result, 0xee);
                args![result, a, b, 1, planes, out_a, out_b].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkplistagent_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkplistagent_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LINEAR_CAST_BODY: u32 = 0x00d3_4810;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const WRAPPER_FLOAT: u32 = 0x0104_da48;

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    fn words(e: &Engine, addr: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(addr + 4 * i)).collect()
    }

    #[test]
    fn hkp_symmetric_agent_hkp_list_agent_linear_cast() {
        Diff::new(entry!(
            0x00d3_6e80,
            hkplistagent_link::hkp_symmetric_agent_hkp_list_agent_linear_cast(
                Ptr, u32, u32, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00d3_6960])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(WRAPPER_FLOAT, 0x7fa0_0000);
            for (lane, bits) in [0x8000_0000u32, 0, 0x8000_0000, 0].iter().enumerate() {
                e.mem.set_u32(SIGN_MASK + 4 * lane as u32, *bits);
            }
            let seen: Calls = Rc::default();
            let sink = Rc::clone(&seen);
            e.register_double(LINEAR_CAST_BODY, move |e, a| {
                let mut row = a.to_vec();
                row.extend(words(e, a[2], 0x1c));
                row.extend(words(e, a[3], 2));
                row.extend(words(e, a[3] + 0x10, 5));
                if a[4] != 0 {
                    row.extend(words(e, a[4], 2));
                    row.extend(words(e, a[4] + 0x10, 5));
                }
                sink.borrow_mut().push(row);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            let third = e.mem.alloc(0x80);
            for word in 0..0x1c {
                e.mem.set_u32(third + 4 * word, 0x100 + word + case.word(0));
            }
            args![this, 1u32, 2u32, third, 0x44u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkplistshape_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkplistshape_link;
    use engine_typed::havok::mesh_agents::HkpListShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_FINISH: u32 = 0x00c9_0670;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const AABB_SLOT: u32 = 0x0900_0013;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn log_calls(e: &mut Engine, addr: u32, log: &Log, tag: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    fn router_with_allocator(e: &mut Engine, allocator: u32) {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
    }

    fn shape(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x1c, AABB_SLOT);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }

    const SHAPE_BASE_CONSTRUCTOR: u32 = 0x00d2_1410;

    #[test]
    fn hkp_list_shape_set_shapes() {
        Diff::new(entry!(
            0x00cf_54d0,
            hkplistshape_link::hkp_list_shape_set_shapes(Ptr<HkpListShape>, Ptr, i32, Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00cf_5420])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            log_calls(e, ARRAY_RESERVE, &log, 1, 0);
            log_calls(e, ARRAY_FINISH, &log, 2, 0);
            log_calls(e, AABB_SLOT, &log, 3, 0);
            router_with_allocator(e, 0x1234);
            let (first, kept, last) = (shape(e), shape(e), shape(e));
            let this = e.mem.alloc(0x70);
            let data = e.mem.alloc(0x100);
            for entry in 0..9 {
                let at = data + 0x10 * entry;
                e.mem.set_u32(at, kept);
                e.mem.set_u32(at + 4, 0x77);
                e.mem.set_u32(at + 8, 0x88);
                e.mem.set_u32(at + 0xc, 0x99);
            }
            e.mem.set_u32(this + 0x18, data);
            e.mem.set_u32(this + 0x20, 8);
            let shapes = e.mem.alloc(0x40);
            for (i, word) in [first, 0, last].into_iter().enumerate() {
                e.mem.set_u32(shapes + 4 * i as u32, word);
            }
            let filters = e.mem.alloc(0x10);
            for (i, word) in [1u32, 2, 3].into_iter().enumerate() {
                e.mem.set_u32(filters + 4 * i as u32, word);
            }
            args![this, shapes, 2u32 + case.word(0), filters, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_list_shape_constructor() {
        Diff::new(entry!(
            0x00cf_5640,
            hkplistshape_link::hkp_list_shape_constructor(
                Ptr<HkpListShape>,
                Ptr,
                i32,
                u32,
            ) -> Ptr<HkpListShape>
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00cf_54d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d2_1410])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            log_calls(e, SHAPE_BASE_CONSTRUCTOR, &log, 1, 0);
            log_calls(e, ARRAY_FINISH, &log, 3, 0);
            log_calls(e, AABB_SLOT, &log, 4, 0);
            router_with_allocator(e, 0x1234);
            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push(vec![2, a[0], a[1], a[2], a[3]]);
                let data = e.mem.alloc(a[2] * 0x10);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let (first, second) = (shape(e), shape(e));
            let shapes = e.mem.alloc(0x10);
            e.mem.set_u32(shapes, first);
            e.mem.set_u32(shapes + 4, second);
            let this = e.mem.alloc(0x70);
            e.mem.set_u16(this + 0x24, 0x5555);
            e.mem.set_u16(this + 0x26, 0x5555);
            args![this, shapes, 1u32 + case.word(0), 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmeshweldingutility_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmeshweldingutility_link;
    use engine_typed::havok::HAVOK;
    type Lanes = [f32; 4];

    const VERTEX_TOLERANCE: u32 = 0x0101_7d00;

    fn store(e: &mut Engine, at: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(at.wrapping_add(4 * lane as u32), *value);
        }
    }

    fn new_triangle(e: &mut Engine, v0: Lanes, v1: Lanes, v2: Lanes) -> u32 {
        let t = e.mem.alloc(0x60);
        e.mem.set_u32(t + 0xc, 3);
        store(e, t + 0x20, v0);
        store(e, t + 0x30, v1);
        store(e, t + 0x40, v2);
        t
    }

    const HALF: u32 = 0x0101_6248;

    const NORMAL_SIGN_MASK: u32 = 0x010c_4c00;

    const THREE: u32 = 0x0101_7718;

    const TRIANGLE_NORMAL: u32 = 0x00dd_d620;

    const ZERO: u32 = 0x0101_1d78;

    #[test]
    fn both_points_on_a_vertex_needs_each_to_match_one() {
        Diff::new(entry!(0x00dd_cf60, hkpmeshweldingutility_link::both_points_on_a_vertex_needs_each_to_match_one(Ptr, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(VERTEX_TOLERANCE, 0.001f32);
        let t = new_triangle(e, [0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]);
        let p = e.mem.alloc(16);
        let q = e.mem.alloc(16);
        let result = e.mem.alloc(8);
        store(e, p, [1.0, 0.0, 0.0005+case.word(0) as f32, 3.0]);
        store(e, q, [0.0, 1.0, 0.0, 0.0]);
args![result, p, q, t].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_prism_has_the_triangle_planes_and_three_side_planes() {
        Diff::new(entry!(
            0x00dd_d940,
            hkpmeshweldingutility_link::the_prism_has_the_triangle_planes_and_three_side_planes(
                Ptr, Ptr, f32
            ) -> Ptr
        ))
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00dd_d620])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            for (lane, sign) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(NORMAL_SIGN_MASK + 4 * lane as u32, *sign);
            }
            e.register_double(TRIANGLE_NORMAL, |e, a| {
                store(e, a[3], [0.29, -0.57, 0.77, 0.0]);
                Ret::default()
            });

            let t = new_triangle(
                e,
                [0.13, -0.27, 0.41, 0.0],
                [1.37, 0.19, -0.63, 0.0],
                [-0.23, 1.13, 0.71, 0.0],
            );
            let out = e.mem.alloc(0x50);
            args![out, t, 0.13f32 + case.word(0) as f32 * 0.37].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkplistshape_list_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkplistshape_list_bounds;
    use engine_typed::havok::mesh_agents::HkpListShape;
    use engine_typed::havok::HAVOK;
    #[test]
    fn merge_child_bounds() {
        Diff::new(entry!(
            0x00cf_4fb0,
            hkplistshape_list_bounds::merge_child_bounds(Ptr<HkpListShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let list = e.mem.alloc(0x80);
            let children = e.mem.alloc(32);
            let table = e.mem.alloc(32);
            let out = e.mem.alloc(32);
            e.mem.set_u32(list + 0x18, children);
            e.mem.set_u32(list + 0x1c, 2);
            e.mem.set_u32(table + 0x1c, 0x0300_001c);
            for i in 0..2 {
                let child = e.mem.alloc(8);
                e.mem.set_u32(child, table);
                e.mem
                    .set_f32(child + 4, (3.0 + case.word(0) as f32) * i as f32);
                e.mem.set_u32(children + 16 * i, child);
            }
            for i in 0..4 {
                e.mem.set_f32(0x010c_71d0 + i * 4, 0.5);
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.mem.set_f32(0x010c_c3b0, 1.0e20);
            e.register_double(0x0300_001c, |e, a| {
                let v = e.mem.f32(a[0] + 4);
                let r = f32::from_bits(a[2]);
                for i in 0..4 {
                    e.mem.set_f32(a[3] + i * 4, v - r);
                    e.mem.set_f32(a[3] + 16 + i * 4, v + 1.0 + r);
                }
                Ret::default()
            });

            args![list, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_list_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00cf_5590,
            hkplistshape_list_bounds::hkp_list_shape_get_aabb_impl(
                Ptr<HkpListShape>,
                Ptr,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let list = e.mem.alloc(0x80);
            let children = e.mem.alloc(32);
            let table = e.mem.alloc(32);
            let out = e.mem.alloc(32);
            e.mem.set_u32(list + 0x18, children);
            e.mem.set_u32(list + 0x1c, 2);
            e.mem.set_u32(table + 0x1c, 0x0300_001c);
            for i in 0..2 {
                let child = e.mem.alloc(8);
                e.mem.set_u32(child, table);
                e.mem.set_f32(child + 4, 3.0 * i as f32);
                e.mem.set_u32(children + 16 * i, child);
            }
            for i in 0..4 {
                e.mem.set_f32(0x010c_71d0 + i * 4, 0.5);
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.mem.set_f32(0x010c_c3b0, 1.0e20);
            e.register_double(0x0300_001c, |e, a| {
                let v = e.mem.f32(a[0] + 4);
                let r = f32::from_bits(a[2]);
                for i in 0..4 {
                    e.mem.set_f32(a[3] + i * 4, v - r);
                    e.mem.set_f32(a[3] + 16 + i * 4, v + 1.0 + r);
                }
                Ret::default()
            });
            let transform = e.mem.alloc(64);
            args![list, transform, 0.25f32 + case.word(0) as f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppbvtreeshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmoppbvtreeshape_object;
    use engine_typed::havok::mesh_agents::HkpMoppBvTreeShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUERY_RANGE: u32 = 0x0109_1c00;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }

    type Vec4 = [f32; 4];

    fn logger(e: &mut Engine, address: u32, deref: Option<usize>) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(address, move |e, a| {
            let mut words = a.to_vec();
            if let Some(index) = deref {
                words.extend((0..16).map(|i| e.mem.u32(a[index] + 4 * i)));
            }
            log.borrow_mut().push(words);
            Ret::default()
        });
        calls
    }

    fn shape(e: &mut Engine, slot: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, CHILD_DOUBLE);
        let child = e.mem.alloc(0x20);
        e.mem.set_u32(child, vtable);
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0x14, 0x1111);
        e.mem.set_u32(shape + 0x18, 0x2222);
        e.mem.set_u32(shape + 0x1c, 0x33);
        store_vec(e, shape + 0x20, [1.3, 2.7, 3.1, 3.7]);
        e.mem.set_u32(shape + 0x34, child);
        (shape, child)
    }

    const CHILD_DOUBLE: u32 = 0x0900_0300;

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const MOPP_QUERY_AABB: u32 = 0x00dd_1da0;

    const MOPP_QUERY_LONG_RAY: u32 = 0x00dd_2df0;

    const MOPP_QUERY_RAY_BUNDLE: u32 = 0x00dd_4870;

    const RAY_LANE_MASKS: u32 = 0x010c_92e0;

    #[test]
    fn query_aabb() {
        Diff::new(entry!(
            0x00d5_4380,
            hkpmoppbvtreeshape_object::query_aabb(Ptr<HkpMoppBvTreeShape>, Ptr, u32)
        ))
        .goes_by_address(&[0x00dd_1da0])
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.mem.set_f64(QUERY_RANGE, 16777216.0);

            let (shape, _) = shape(e, 0x1c);
            let _calls = logger(e, MOPP_QUERY_AABB, Some(2));
            let aabb = e.mem.alloc(0x20);
            store_vec(e, aabb, [0.0, 5.0, -1.0, 10.0]);
            store_vec(
                e,
                aabb + 0x10,
                [1.0e9, 1.0, 100.0 + case.word(0) as f32, 3.0],
            );
            args![shape, aabb, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray_impl() {
        Diff::new(entry!(
            0x00d5_4520,
            hkpmoppbvtreeshape_object::cast_ray_impl(Ptr<HkpMoppBvTreeShape>, Ptr, u32, Ptr) -> Ptr
        ))
        .goes_by_address(&[0x00dd_2df0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.mem.set_f64(QUERY_RANGE, 16777216.0);

            let (shape, _child) = shape(e, 0x1c);
            let seen: Calls = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            let hit = Rc::new(RefCell::new(1u8));
            let hit_value = Rc::clone(&hit);
            e.register_double(MOPP_QUERY_LONG_RAY, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..12).map(|i| e.mem.u32(a[3] + 4 * i)));
                words.push(e.mem.u32(a[5] + 0x40));
                words.extend([e.mem.u32(a[0] + 0x40), e.mem.u32(a[0] + 0x44)]);
                log.borrow_mut().push(words);
                e.mem.set_u8(a[1], *hit_value.borrow());
                Ret::default()
            });
            let output = e.mem.alloc(0x50);
            e.mem.set_u32(output + 0x40, 1);
            e.mem.set_u32(output + 0x24, 9 + case.word(0));
            let result = e.mem.alloc(4);
            args![shape, result, 0x77u32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray_bundle_impl() {
        Diff::new(entry!(
            0x00d5_4610,
            hkpmoppbvtreeshape_object::cast_ray_bundle_impl(
                Ptr<HkpMoppBvTreeShape>,
                Ptr,
                u32,
                Ptr,
                u32,
            ) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.mem.set_f64(QUERY_RANGE, 16777216.0);

            let (shape, _child) = shape(e, 0x1c);
            for (lane, mask) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, mask);
            }
            let output = e.mem.alloc(0x180);
            for lane in 0..4u32 {
                e.mem.set_u32(output + 0x40 + 0x50 * lane, lane + 1);
            }
            for slot in [0x24, 0x78, 0xcc, 0x120] {
                e.mem.set_u32(output + slot, 9);
            }
            let result = e.mem.alloc(0x10);
            let depths = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&depths);
            e.register_double(MOPP_QUERY_RAY_BUNDLE, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|lane| e.mem.u32(a[5] + 0x40 + 0x50 * lane)));
                log.borrow_mut().push(words);

                e.mem.set_u32(a[1], 0x8000_0000);
                e.mem.set_u32(a[1] + 8, 0xbf80_0000);
                Ret::default()
            });
            args![shape, result, 0x77u32, output, 0x88u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00dd_4870])
        .run()
        .assert_same();
    }
}
mod hkplistshape_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkplistshape_record;
    use engine_typed::havok::mesh_agents::HkpListShape;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CALC_STATISTICS: u32 = 0x00d2_13e0;

    const BLOCK_QUERY: u32 = 0x00d0_6f80;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const SLOT_A: u32 = 0x0900_0011;

    const SLOT_B: u32 = 0x0900_0012;

    fn log_calls(e: &mut Engine, addr: u32, log: &Log, tag: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn hkp_list_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00cf_5440,
            hkplistshape_record::hkp_list_shape_calc_content_statistics(
                Ptr<HkpListShape>,
                Ptr,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d0_6f80, 0x00d2_13e0])
        .setup(|e, case| {
            let log: Log = Rc::default();
            log_calls(e, BLOCK_QUERY, &log, 1, 0xabc);
            log_calls(e, SLOT_A, &log, 2, 0);
            log_calls(e, SLOT_B, &log, 3, 0);
            log_calls(e, BASE_CALC_STATISTICS, &log, 4, 0);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x14, SLOT_A);
            e.mem.set_u32(vtable + 0xc, SLOT_B);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, vtable);
            let this = e.mem.alloc(0x70);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(data, 0x111);
            e.mem.set_u32(data + 0x10, 0x222);
            e.mem.set_u32(this + 0x18, data);
            e.mem.set_u32(this + 0x1c, 1 + case.word(0));
            e.mem.set_u32(this + 0x20, 4);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkplistagent_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkplistagent_scene;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PROCESS_ENTRIES: u32 = 0x00da_4aa0;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr.wrapping_add(4 * lane as u32), *value);
        }
    }

    type Lanes = [f32; 4];

    struct Collision<'a> {
        e: &'a mut Engine,
        router: u32,
        this: u32,
        a: u32,
        pair: u32,
        input: u32,
        manager: u32,
    }

    fn capture_process(c: &mut Collision) -> Calls {
        let seen: Calls = Rc::default();
        let sink = Rc::clone(&seen);
        let router = c.router;
        c.e.register_double(PROCESS_ENTRIES, move |e, a| {
            let mut row = a.to_vec();
            row.extend(words(e, a[1], 0x20));
            row.push(e.mem.u32(router));
            row.extend(words(e, a[3], 3));
            sink.borrow_mut().push(row);
            Ret::default()
        });
        seen
    }

    fn record(e: &mut Engine, addr: u32) -> Calls {
        let calls: Calls = Rc::default();
        let sink = Rc::clone(&calls);
        e.register_double(addr, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        calls
    }

    fn router_with_cursor(e: &mut Engine, cursor: u32) -> u32 {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, cursor);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        router
    }

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    fn words(e: &Engine, addr: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(addr + 4 * i)).collect()
    }

    const NORMAL_SIGN_MASK: u32 = 0x010c_4c00;

    #[test]
    fn hkp_list_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_69a0,
            hkplistagent_scene::hkp_list_agent_process_collision(Ptr, u32, Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00cb_22f0, 0x00c8_5750])
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00da_4aa0])
        .setup(|e, case| {
            let count: u32 = 3;

            let list = e.mem.alloc(0x600);
            let router = router_with_cursor(e, list);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x55);
            let first = e.mem.alloc(0xb0);
            let second = e.mem.alloc(0xb0);
            store(e, first + 0x40, [1.3, 2.7, 3.1, 4.3]);
            store(e, first + 0x50, [0.37, 1.13, 1.71, 0.29]);
            e.mem.set_f32(first + 0x5c, 0.83);
            store(e, second + 0x40, [1.1, -0.7, 2.3, 0.9]);
            store(e, second + 0x50, [2.1, 4.3, 6.7, 0.61]);
            e.mem.set_f32(second + 0x5c, 1.29);
            e.mem.set_f32(first + 0x9c, 2.37);
            e.mem.set_f32(first + 0xa0, 6.13);
            e.mem.set_f32(second + 0x9c, 3.19);
            e.mem.set_f32(second + 0xa0, 4.71);
            let a = e.mem.alloc(0x10);
            e.mem.set_u32(a + 8, first);
            let manager = e.mem.alloc(0x100);
            e.mem.set_u32(manager + 0x1c, count);
            let pair = e.mem.alloc(0x10);
            e.mem.set_u32(pair, manager);
            e.mem.set_u32(pair + 8, second);
            let input = e.mem.alloc(0x60);
            e.mem.set_f32(input + 0x58, 1.73);
            let mut c = Collision {
                e,
                router,
                this,
                a,
                pair,
                input,
                manager,
            };
            c.e.mem.set_u32(c.manager + 0x50, 0b101);
            let _multiplied = record(c.e, SET_MUL_INVERSE_MUL);
            let _seen = capture_process(&mut c);
            args![c.this, c.a, c.pair, c.input, 0x123u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_hkp_list_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_6d60,
            hkplistagent_scene::hkp_symmetric_agent_linear_cast_hkp_list_agent_process_collision(
                Ptr, u32, u32, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00d3_69a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let count: u32 = 0;

            let list = e.mem.alloc(0x600);
            let router = router_with_cursor(e, list);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x55);
            let first = e.mem.alloc(0xb0);
            let second = e.mem.alloc(0xb0);
            store(e, first + 0x40, [1.0, 2.0, 3.0, 4.0]);
            store(e, first + 0x50, [0.5, 1.0, 1.5, 0.25]);
            store(e, second + 0x40, [1.0; 4]);
            store(e, second + 0x50, [2.0, 4.0, 6.0, 0.5]);
            e.mem.set_f32(first + 0x9c, 2.0);
            e.mem.set_f32(first + 0xa0, 6.0);
            e.mem.set_f32(second + 0x9c, 3.0);
            e.mem.set_f32(second + 0xa0, 4.0);
            let a = e.mem.alloc(0x10);
            e.mem.set_u32(a + 8, first);
            let manager = e.mem.alloc(0x100);
            e.mem.set_u32(manager + 0x1c, count);
            let pair = e.mem.alloc(0x10);
            e.mem.set_u32(pair, manager);
            e.mem.set_u32(pair + 8, second);
            let input = e.mem.alloc(0x60);
            e.mem.set_f32(input + 0x58, 2.0);
            let mut c = Collision {
                e,
                router,
                this,
                a,
                pair,
                input,
                manager,
            };
            c.e.map(0x0100_0000, 0x0030_0000);
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .iter()
                .enumerate()
            {
                c.e.mem.set_u32(NORMAL_SIGN_MASK + 4 * lane as u32, *bits);
            }
            let out = c.e.mem.alloc(0x3100);
            let new_float = Rc::new(Cell::new(2.0f32));
            let value = Rc::clone(&new_float);
            c.e.register_double(PROCESS_ENTRIES, move |e, a| {
                let cursor = e.mem.u32(a[4]);
                store(e, cursor, [1.0, 2.0, 3.0, 0.0]);
                store(e, cursor + 0x10, [0.0, 0.0, 1.0, 2.0]);
                store(e, cursor + 0x30, [5.0, 5.0, 5.0, 1.0]);
                store(e, cursor + 0x40, [1.0, 0.0, 0.0, 0.5]);
                e.mem.set_u32(a[4], cursor + 0x60);
                e.mem.set_f32(a[4] + 0x3030, value.get());
                Ret::default()
            });
            let prepare = |c: &mut Collision, b48: u8, b49: u8| {
                c.e.mem.set_u32(out, out + 0x100);
                c.e.mem.set_f32(out + 0x3030, 1.0);
                store(c.e, out + 0x3020, [1.0, 2.0, 3.0, 4.0]);
                for (i, v) in [0x1111u16, 0x2222, 0x3333, 0x4444].iter().enumerate() {
                    c.e.mem.set_u16(out + 0x3040 + 2 * i as u32, *v);
                }
                c.e.mem.set_u8(out + 0x3048, b48);
                c.e.mem.set_u8(out + 0x3049, b49);
                c.e.mem.set_u8(out + 0x304a, 0x12);
            };
            prepare(&mut c, 2, 2);
            new_float.set(1.0 + case.word(0) as f32);
            args![c.this, c.pair, c.a, c.input, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppcachedshapemediator_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmoppcachedshapemediator_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RECORD_SIZE: u32 = 0x6c;

    struct Convex<'a> {
        e: &'a mut Engine,
        this: u32,
        shape: u32,
    }

    const FREE_SLOT: u32 = 0x0900_0408;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const SHAPE_COUNT: u32 = 0x0900_0405;

    const SHAPE_FILL: u32 = 0x0900_0406;

    fn directions(e: &mut Engine) -> u32 {
        let block = e.mem.alloc(0x40);
        for (i, d) in [[0.73f32, -0.41, 0.59, 0.0], [-0.29, 0.83, -0.37, 0.0]]
            .iter()
            .enumerate()
        {
            for (lane, v) in d.iter().enumerate() {
                e.mem.set_f32(block + 0x20 * i as u32 + 4 * lane as u32, *v);
            }
        }
        block
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }

    #[test]
    fn hkp_mopp_cached_shape_mediator_add_convex_shape() {
        Diff::new(entry!(
            0x00dd_5b00,
            hkpmoppcachedshapemediator_scene::hkp_mopp_cached_shape_mediator_add_convex_shape(
                Ptr, Ptr, u32, Ptr, i32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let vertex_count: u32 = 2;

            let log: Log = Rc::default();
            let cursor = e.mem.alloc(0x400);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, cursor);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(SHAPE_COUNT, move |_, _| Ret {
                eax: vertex_count,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SHAPE_FILL, move |e, a| {
                push(&sink, vec![1, a[1], e.mem.u32(router)]);
                for (vertex, lanes) in [[1.37f32, -0.29, 0.61, 0.53], [-0.43, 1.17, 0.31, 0.27]]
                    .iter()
                    .enumerate()
                {
                    for (lane, v) in lanes.iter().enumerate() {
                        e.mem
                            .set_f32(a[1] + 16 * vertex as u32 + 4 * lane as u32, *v);
                    }
                }
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                push(&sink, vec![2, a[0], a[1], a[2]]);
                let data = e.mem.alloc(4 * RECORD_SIZE);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            let shape = object_with_slots(e, &[(0x2c, SHAPE_COUNT), (0x30, SHAPE_FILL)]);
            let this = e.mem.alloc(0x40);
            let c = Convex { e, this, shape };
            let dirs = directions(c.e);
            args![c.this, c.shape, 0xabcu32 + case.word(0), dirs, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmalleableconstraintdata_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmalleableconstraintdata_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_JACOBIAN_ATOMS: u32 = 0x00d6_f460;

    const BUILD_JACOBIAN_ATOM_0X16: u32 = 0x00d7_2190;

    const SLOT_DOUBLE: u32 = 0x0900_0011;

    fn malleable(e: &mut Engine, wrapped: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, wrapped);
        this
    }

    fn wrapped_with_slot(e: &mut Engine, slot: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + slot, SLOT_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkp_malleable_constraint_data_build_jacobian() {
        Diff::new(entry!(
            0x00cd_f7c0,
            hkpmalleableconstraintdata_sdk::hkp_malleable_constraint_data_build_jacobian(
                Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d7_2190, 0x00d6_f460])
        .setup(|e, case| {
            let log: Log = Rc::default();
            for (addr, tag) in [(BUILD_JACOBIAN_ATOM_0X16, 1u32), (BUILD_JACOBIAN_ATOMS, 2)] {
                let sink = Rc::clone(&log);
                e.register_double(addr, move |e, a| {
                    let copy = if tag == 1 { a[1] } else { a[2] };
                    let mut row = vec![tag];
                    row.extend_from_slice(a);
                    row.push(e.mem.u32(copy));
                    row.push(e.mem.u32(copy + 0x24));
                    row.push(e.mem.u32(copy + 0x7c));
                    sink.borrow_mut().push(row);
                    Ret::default()
                });
            }
            let atoms = e.mem.alloc(0x20);
            e.register_double(SLOT_DOUBLE, move |e, a| {
                e.mem.set_u32(a[1] + 0x10, atoms);
                e.mem.set_u32(a[1] + 0x14, 0x30);
                Ret::default()
            });
            let wrapped = wrapped_with_slot(e, 0x3c);
            let this = malleable(e, wrapped);
            e.mem.set_f32(this + 0x1c, 1.3);
            let parameters = e.mem.alloc(0x80);
            e.mem.set_u32(parameters, 0xaaaa);
            e.mem.set_f32(parameters + 0x24, 7.7);
            e.mem.set_u32(parameters + 0x7c, 0xbbbb + case.word(0));
            e.mem
                .set_u16(atoms, if case.word(0) == 0 { 0x16 } else { 0x17 });
            args![this, parameters, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppagent_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmoppagent_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn three_entries_are_registered_with_their_types() {
        Diff::new(entry!(
            0x00d2_f2c0,
            hkpmoppagent_sdk::three_entries_are_registered_with_their_types(Ptr)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00cf_bbe0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let sink = Rc::clone(&log);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut row = a.to_vec();
                row.extend((0..4).map(|i| e.mem.u32(a[1] + 4 * i)));
                row.push(u32::from(e.mem.u8(a[1] + 0x10)));
                row.push(u32::from(e.mem.u8(a[1] + 0x11)));
                sink.borrow_mut().push(row);
                Ret::default()
            });
            args![0x1234u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppbvtreeshape_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmoppbvtreeshape_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn object_with_slot(e: &mut Engine, slot: u32, target: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + slot, target);
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object, vtable);
        object
    }

    const CHILD_SLOT: u32 = 0x0900_0302;

    #[test]
    fn hkp_mopp_bv_tree_shape_calc_size_for_spu() {
        Diff::new(entry!(0x00d5_4440, hkpmoppbvtreeshape_sdk::hkp_mopp_bv_tree_shape_calc_size_for_spu(Ptr, u32, u32) -> u32)).family(&HAVOK).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        let log: Log = Rc::default();
        let size = Rc::new(RefCell::new(0x80i32));
        let answer = Rc::clone(&size);
        let sink = Rc::clone(&log);
        e.register_double(CHILD_SLOT, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax: *answer.borrow() as u32,
                ..Ret::default()
            }
        });
        let child = object_with_slot(e, 0x18, CHILD_SLOT);
        let code = e.mem.alloc(0x40);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x14, code);
        e.mem.set_u32(this + 0x34, child);
args![this, 0x77u32+case.word(0), 0u32].to_vec()
}).run().assert_same();
    }
}
mod hkpmoppcachedshapemediator_shape_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmoppcachedshapemediator_shape_bounds;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_mopp_cached_shape_mediator_project_primitives() {
        Diff::new(entry!(0x00dd_5670, hkpmoppcachedshapemediator_shape_bounds::hkp_mopp_cached_shape_mediator_project_primitives(Ptr, u32, i32, Ptr, i32, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                let low = e.mem.alloc(4);
                let high = e.mem.alloc(4);
                let mediator = e.mem.alloc(32);
                let items = e.mem.alloc(60);
                let records = e.mem.alloc(0x144);
                e.mem.set_u32(mediator + 8, records);
                for (i, (a, b)) in [(-1.0, 2.0), (-5.0, 1.0), (0.0, 7.0)]
                    .into_iter()
                    .enumerate()
                {
                    let n = i as u32;
                    e.mem.set_u32(items + 4 + 20 * n, n);
                    e.mem.set_f32(records + 12 + n * 0x6c, a+case.word(0) as f32);
                    e.mem.set_f32(records + 16 + n * 0x6c, b);
                }
                args![mediator, 0u32, 1i32, items, 3i32, low, high].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_mopp_cached_shape_mediator_find_extents() {
        Diff::new(entry!(
            0x00dd_58d0,
            hkpmoppcachedshapemediator_shape_bounds::hkp_mopp_cached_shape_mediator_find_extents(
                Ptr, u32, i32, Ptr, i32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let low = e.mem.alloc(4);
            let high = e.mem.alloc(4);
            let mediator = e.mem.alloc(32);
            let items = e.mem.alloc(60);
            let records = e.mem.alloc(0x144);
            e.mem.set_u32(mediator + 8, records);
            for (i, (a, b)) in [(-1.0, 2.0), (-5.0, 1.0), (0.0, 7.0)]
                .into_iter()
                .enumerate()
            {
                let n = i as u32;
                e.mem.set_u32(items + 4 + 20 * n, n);
                e.mem.set_f32(records + 12 + n * 0x6c, a);
                e.mem
                    .set_f32(records + 16 + n * 0x6c, b + case.word(0) as f32);
            }
            args![mediator, 0u32, 1i32, items, 3i32, low, high].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppagent_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mesh_agents::hkpmoppagent_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AABB_CAST: u32 = 0x00da_8180;

    const HALF: u32 = 0x0101_6248;

    const ONES: u32 = 0x010e_c7f0;

    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const TRANSFORM_VECTOR: u32 = 0x004b_4ab0;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const SHAPE_SLOT: u32 = 0x0900_0201;

    fn log_double(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret::default()
        });
    }

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn hkp_mopp_agent_static_linear_cast() {
        Diff::new(entry!(
            0x00d2_f0d0,
            hkpmoppagent_vector::hkp_mopp_agent_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00cb_22f0, 0x004b_4ab0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00da_8180])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            e.set_global(HALF, 0.5f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }
            log_double(e, SET_MUL_INVERSE_MUL, &log, 1);
            e.register_double(SHAPE_SLOT, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    sink.borrow_mut().push(vec![2, a[0], a[1], a[2], a[3]]);
                    for (lane, v) in [0.0f32, 2.0, 4.0, 6.0].into_iter().enumerate() {
                        e.mem.set_f32(a[3] + 4 * lane as u32, v);
                    }
                    for (lane, v) in [2.0f32, 4.0, 8.0, 10.0].into_iter().enumerate() {
                        e.mem.set_f32(a[3] + 0x10 + 4 * lane as u32, v);
                    }
                    Ret::default()
                }
            });
            e.register_double(TRANSFORM_VECTOR, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    sink.borrow_mut().push(vec![3, a[0], a[1], a[2]]);
                    for (lane, v) in [10.0f32, 20.0, 30.0, 40.0].into_iter().enumerate() {
                        e.mem.set_f32(a[0] + 4 * lane as u32, v);
                    }
                    Ret::default()
                }
            });
            e.register_double(AABB_CAST, {
                let sink = Rc::clone(&log);
                move |e, a| {
                    let mut row = vec![4, a[1], a[2], a[3]];
                    row.extend((0..14).map(|i| e.mem.u32(a[1] + 4 * i)));
                    sink.borrow_mut().push(row);
                    Ret::default()
                }
            });
            let shape_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(shape_vtable + 0x1c, SHAPE_SLOT);
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape, shape_vtable);
            let body_a = e.mem.alloc(0x20);
            e.mem.set_u32(body_a, shape);
            e.mem.set_u32(body_a + 8, 0xa000);
            let body_b = e.mem.alloc(0x20);
            e.mem.set_u32(body_b + 8, 0xb000);
            let input = e.mem.alloc(0x80);
            e.mem.set_f32(input + 8, 0.25 + case.word(0) as f32);
            args![body_a, body_b, input, 0x7001u32, 0x7002u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
