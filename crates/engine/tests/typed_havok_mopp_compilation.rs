//! Differential fixtures for Havok mopp compilation.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
const HAVOK_WORDS: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

mod hkpmoppraybundlevirtualmachine_bundle_walk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk;
    use engine_typed::havok::mopp_compilation::HkpMoppRayBundleVirtualMachine;
    use engine_typed::havok::HAVOK;
    #[test]
    fn query_ray_on_tree() {
        Diff::new(entry!(
            0x00dd_3210,
            hkpmoppraybundlevirtualmachine_bundle_walk::query_ray_on_tree(
                Ptr<HkpMoppRayBundleVirtualMachine>,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u8(0x0126_9cbe, 1);
            let machine = e.mem.alloc(0xe0);
            let state = e.mem.alloc(128);
            let code = e.mem.alloc(64);
            let block = e.mem.alloc(512);
            e.mem
                .write(code, &[5u8, 2, 0xff, 0xff, 9, 3 + case.word(0) as u8, 0]);
            args![machine, state, code, block, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppearlyexitobbvirtualmachine_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppearlyexitobbvirtualmachine_callback;
    use engine_typed::havok::HAVOK;
    const IDENTITY: [[f32; 4]; 3] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];

    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (i, lane) in v.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *lane);
        }
    }

    #[test]
    fn generate() {
        Diff::new(entry!(
            0x00e6_45b0,
            hkpmoppearlyexitobbvirtualmachine_callback::generate(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let half: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            let rows: [[f32; 4]; 3] = IDENTITY;
            let translation: [f32; 4] = [10.0, 20.0, 30.0, 0.0];
            let radius: f32 = 0.5;
            let scale: f32 = 16384.0;
            let origin: [f32; 3] = [1.0, 2.0, 3.0 + case.word(0) as f32 * 0.25];
            let this = e.mem.alloc(0x80);
            let object = e.mem.alloc(0x40);
            e.mem.set_f32(object + 0x1c, scale);
            for (i, lane) in origin.iter().enumerate() {
                e.mem.set_f32(object + 0x10 + 4 * i as u32, *lane);
            }
            e.mem.set_u32(this + 0x44, object);
            let half_at = e.mem.alloc(0x10);
            put(e, half_at, half);
            let transform = e.mem.alloc(0x40);
            for (i, row) in rows.iter().enumerate() {
                put(e, transform + 0x10 * i as u32, *row);
            }
            put(e, transform + 0x30, translation);
            let radius_at = e.mem.alloc(4);
            e.mem.set_f32(radius_at, radius);
            let query = e.mem.alloc(0x48);
            for i in 0..18 {
                e.mem.set_u32(query + 4 * i, 0xdead_beef);
            }
            args![this, half_at, transform, radius_at, query].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmotion_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmotion_callback;
    const MOTION_STATE_CONSTRUCT: u32 = 0x00cf_2410;

    #[test]
    fn construct() {
        Diff::new(entry!(0x00c8_6530, hkpmotion_callback::construct(Ptr, Ptr, u32, u8) -> Ptr))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let first_value: f32 = 37.9 + case.word(0) as f32;
                let use_class: u8 = 1;
                let this = e.mem.alloc(0x130);
                for offset in (0..0x130).step_by(4) {
                    e.mem.set_u32(this + offset, 0xdead_beef);
                }
                let first = e.mem.alloc(0x10);
                e.mem.set_f32(first, first_value);
                e.register(MOTION_STATE_CONSTRUCT, |_, _| Ret::default());

                args![this, first, 0x1234u32, use_class].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmotoraction_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmotoraction_callback;
    const HALF: u32 = 0x0101_6248;

    const THREE: u32 = 0x0101_7718;

    const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;

    const ZERO: u32 = 0x0101_1d78;

    fn map_constants(e: &mut Engine) {
        for (address, value) in [(ZERO, 0.0f32), (THREE, 3.0), (HALF, 0.5)] {
            e.map(address, 4);
            e.mem.set_f32(address, value);
        }
    }

    fn set_vector(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (index, lane) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, lane);
        }
    }

    #[test]
    fn hkp_motor_action_hkp_motor_action() {
        Diff::new(entry!(0x00d4_d720, hkpmotoraction_callback::hkp_motor_action_hkp_motor_action(Ptr, u32, Ptr, u32, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let axis: [f32; 4] = [3.0, 0.0, 4.0 + case.word(0) as f32 * 0.25, 0.0];


        map_constants(e);
        e.register_double(UNARY_ACTION_CONSTRUCT, |_, _| Ret::default());

        let this = e.mem.alloc(0x40);
        let source = e.mem.alloc(0x10);
        set_vector(e, source, axis);
args![this, 0x1234u32, source, 0x7f80_0001u32, 2.5f32.to_bits()].to_vec()
})
.run().assert_same();
    }
}
mod hkpmousespringaction_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmousespringaction_collection;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COLLECTOR_CONSTANT: u32 = 0x0104_da48;

    const COLLIDABLE_CONSTANT: u32 = 0x0101_2054;

    const DAMPING_DEFAULT: u32 = 0x0101_6248;

    const ELASTICITY_DEFAULT: u32 = 0x0101_7870;

    const LIMIT_DEFAULT: u32 = 0x0101_ffc0;

    const MAX_FORCE_DEFAULT: u32 = 0x0101_b2d0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;

    const STRING_ASSIGN: u32 = 0x00cb_0c10;

    const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;

    const ARRAY_ALLOC: u32 = 0x0900_0033;

    const ARRAY_FREE: u32 = 0x0900_0034;

    const BLOCK_ALLOC: u32 = 0x0900_0031;

    const BLOCK_FREE: u32 = 0x0900_0032;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(super) fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    fn vectors(e: &mut Engine) -> (u32, u32) {
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        set_words(
            e,
            first,
            &[1.0f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits(), 4],
        );
        set_words(
            e,
            second,
            &[5.0f32.to_bits(), 6.0f32.to_bits(), 7.0f32.to_bits(), 8],
        );
        (first, second)
    }

    fn set_words(e: &mut Engine, address: u32, words: &[u32]) {
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(address + 4 * index as u32, *word);
        }
    }

    #[test]
    fn hkp_mouse_spring_action_hkp_mouse_spring_action_ov2() {
        Diff::new(entry!(0x00cb_b560, hkpmousespringaction_collection::hkp_mouse_spring_action_hkp_mouse_spring_action_ov2(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(DAMPING_DEFAULT, 0.5f32);
                e.set_global(ELASTICITY_DEFAULT, 0.3f32);
                e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
                e.set_global(LIMIT_DEFAULT, 0.95f32);
                e.set_global(COLLECTOR_CONSTANT, 3.5f32);
                e.set_global(COLLIDABLE_CONSTANT, -1.0f32 + case.word(0) as f32 * 0.25);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
                e.mem.set_u32(vtable + 8, BLOCK_FREE);
                e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
                e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(BLOCK_ALLOC, move |e, a| {
                    sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(ARRAY_ALLOC, move |e, a| {
                    let requested = e.mem.u32(a[1]);
                    sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

                    e.mem.set_u32(a[1], requested + 6);
                    Ret {
                        eax: e.mem.alloc(requested + 8),
                        ..Ret::default()
                    }
                });
                for address in [BLOCK_FREE, ARRAY_FREE] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a[1..].to_vec()));
                        Ret::default()
                    });
                }
                log_callees(
                    e,
                    &log,
                    &[UNARY_ACTION_CONSTRUCT, STRING_ASSIGN, SPHERE_CONSTRUCT],
                );
                let action = e.mem.alloc(0x60);
                let (_log, action) = (log, action);
                let (first, second) = vectors(e);
                let entity = e.mem.alloc(0x20);
                args![
                    action,
                    first,
                    second,
                    0.25f32.to_bits(),
                    0x7f80_0001u32,
                    0.75f32.to_bits(),
                    entity,
                    0u32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmoppdefaultsplitter_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppdefaultsplitter_dispatch;
    use engine_typed::havok::HAVOK;
    fn node_with_key(e: &mut Engine, key: f32) -> u32 {
        let node = e.mem.alloc(0x80);
        e.mem.set_f32(node + 0xc, key);
        node
    }

    fn queue(e: &mut Engine, size: u32) -> u32 {
        let queue = e.mem.alloc(0x10);
        let array = e.mem.alloc(size * 4);
        e.mem.set_u32(queue + 4, size);
        e.mem.set_u32(queue + 8, array);
        queue
    }

    const M_PROPERTIES: u32 = 0x0900_0705;

    fn items(e: &mut Engine, array: u32, count: u32, third: u32) -> u32 {
        let at = e.mem.alloc(0x10);
        e.mem.set_u32(at, array);
        e.mem.set_u32(at + 4, count);
        e.mem.set_u32(at + 8, third);
        at
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    fn state(e: &mut Engine, depth: u32, directions: u32) -> u32 {
        let state = e.mem.alloc(0x60);
        e.mem.set_u32(state, depth);
        e.mem.set_u32(state + 4, directions);
        e.mem.set_f32(state + 8, 0.0);
        e.mem.set_f32(state + 0xc, 4.0);
        e.mem.set_f32(state + 0x10, 0.5);
        e.mem.set_u32(state + 0x14, 7);
        e.mem.set_f32(state + 0x1c, 0.25);
        e.mem.set_u32(state + 0x34, 3);
        state
    }

    #[test]
    fn inserting_keeps_the_queue_in_descending_key_order() {
        Diff::new(entry!(
            0x00e0_9670,
            hkpmoppdefaultsplitter_dispatch::inserting_keeps_the_queue_in_descending_key_order(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let queue = queue(e, 8);
            let nodes: Vec<u32> = [5.0f32, 1.0, 3.0]
                .iter()
                .map(|key| node_with_key(e, *key))
                .collect();
            args![queue, nodes[c.word(0) as usize]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn taking_off_removes_the_nodes_below_the_key_from_the_end() {
        Diff::new(entry!(0x00e0_97a0, hkpmoppdefaultsplitter_dispatch::taking_off_removes_the_nodes_below_the_key_from_the_end(Ptr, f32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let queue = queue(e, 8);
                let nodes: Vec<u32> = [5.0f32, 3.0, 1.0]
                    .iter()
                    .map(|key| node_with_key(e, *key))
                    .collect();
                for node in &nodes {
                    e.call(0x00e09670, &args![queue, *node]);
                }
                args![queue, 4.0f32 + case.word(0) as f32 * 0.25].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn properties_give_the_ranges_of_the_keys_and_of_each_property() {
        Diff::new(entry!(0x00e0_98b0, hkpmoppdefaultsplitter_dispatch::properties_give_the_ranges_of_the_keys_and_of_each_property(Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register_double(M_PROPERTIES, |e, a| {
                    let key = e.mem.u32(a[1]);
                    e.mem.set_u32(a[2], key * 2);
                    e.mem.set_u32(a[2] + 4, key + 1);
                    Ret {
                        eax: 2,
                        ..Ret::default()
                    }
                });
                let mediator = object(e, &[(0x24, M_PROPERTIES)]);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x28, mediator);
                let array = e.mem.alloc(0x40);
                for (i, key) in [7u32+case.word(0), 3, 9].iter().enumerate() {
                    e.mem.set_u32(array + 0x14 * i as u32, *key);
                }
                let description = items(e, array, 3, 0);
                let output = e.mem.alloc(0x40);
                args![this, description, output].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn without_a_node_the_axes_are_in_order_and_the_values_zero() {
        Diff::new(entry!(0x00e0_9970, hkpmoppdefaultsplitter_dispatch::without_a_node_the_axes_are_in_order_and_the_values_zero(Ptr, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = e.mem.alloc(0x40);
                let axes = e.mem.alloc(0x10);
                let values = e.mem.alloc(0x10);
                e.mem.set_f32(values, 5.0 + case.word(0) as f32 * 0.25);
                args![this, 0u32, axes, values].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_size_cost_is_the_fourth_power_of_the_scaled_distance() {
        Diff::new(entry!(0x00e0_a6c0, hkpmoppdefaultsplitter_dispatch::the_size_cost_is_the_fourth_power_of_the_scaled_distance(Ptr, Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let settings = e.mem.alloc(0x40);
                e.mem.set_f32(settings + 0x10, 2.0 + case.word(0) as f32 * 0.25);

                let at_depth = state(e, 3, 2);
                args![settings, at_depth].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmousepickingviewer_dispatch {
    use super::hkpmousespringaction_collection::log_callees;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmousepickingviewer_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ADD_ACTION: u32 = 0x00c9_7370;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const SPRING_CONSTRUCT: u32 = 0x00cb_b560;

    const SPRING_FIRST_FLOAT: u32 = 0x0101_6248;

    const SPRING_SECOND_FLOAT: u32 = 0x0101_7870;

    const SPRING_SET_MAX_FORCE: u32 = 0x00cb_b1b0;

    const SPRING_THIRD_FLOAT: u32 = 0x0101_ffc0;

    #[test]
    fn hkp_mouse_picking_viewer_pick_object() {
        Diff::new(entry!(0x00d6_6d00, hkpmousepickingviewer_dispatch::hkp_mouse_picking_viewer_pick_object(Ptr, Ptr, u32, u32, Ptr) -> Ptr)).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.set_global(SPRING_FIRST_FLOAT, 0.5f32);
                e.set_global(SPRING_SECOND_FLOAT, 0.3f32);
                e.set_global(SPRING_THIRD_FLOAT, 0.95f32);
                let log = new_log();
                log_callees(
                    e,
                    &log,
                    &[
                        SET_TRANSFORMED_INVERSE_POS,
                        SPRING_SET_MAX_FORCE,
                        ADD_ACTION,
                    ],
                );
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, 0x0900_0041);
                e.register_double(0x0900_0041, |e, a| {
                    assert_eq!(a[1], 0x60);
                    Ret {
                        eax: e.mem.alloc(0x60),
                        ..Ret::default()
                    }
                });
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(SPRING_CONSTRUCT, move |e, a| {
                    sink.borrow_mut().push((SPRING_CONSTRUCT, a.to_vec()));
                    assert_eq!(e.mem.u16(a[0] + 4), 0x60);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let viewer = e.mem.alloc(0x40);
                e.mem.set_f32(viewer + 0x30, 100.0 + case.word(0) as f32 * 0.25);
                let handle = e.mem.alloc(0x40);
                let entity = e.mem.alloc(0x100);
                e.mem.set_u8(handle + 0x18, 1);
                e.mem
                    .set_u8(handle + 0x10, (entity.wrapping_sub(handle)) as u8);
                e.mem.set_u32(entity + 8, 0x7777);
                let position = e.mem.alloc(0x10);
                let (_log, viewer, handle, _entity, position) =
                    (log, viewer, handle, entity, position);
                let result = e.mem.alloc(4);
                args![viewer, result, handle, 0xdeadu32, position].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmoppkdopgeometriesvirtualmachine_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppkdopgeometriesvirtualmachine_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SAVED_K_DOP_SIZE: u32 = 0x70;

    fn rig<'a>(e: &'a mut Engine) -> Rig<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa110c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = e.mem.u32(a[1] + 8);
            e.mem.set_u32(a[1] + 8, capacity + 4);
            Ret::default()
        });
        let code = e.mem.alloc(0x400);
        let kdops = e.mem.alloc(SAVED_K_DOP_SIZE * 16);
        let data = e.mem.alloc(0x400);
        let this = e.mem.alloc(0x100);
        let state = e.mem.alloc(0x20);
        e.mem.set_f32(this + 0x10, SCALE);
        e.mem.set_u32(this + 0x34, data);
        e.mem.set_u32(this + 0x3c, 4);
        let array = this + 0x34;
        let mut rig = Rig {
            e,
            log,
            this,
            state,
            code,
            kdops,
            _array: array,
        };
        rig.reset();

        rig
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    // Fixture state for the k-DOP machine.
    impl Rig<'_> {
        fn reset(&mut self) {
            let t = self.this;
            for axis in 0..13 {
                self.e.mem.set_f32(t + 0x44 + 8 * axis, -1000.0);
                self.e.mem.set_f32(t + 0x48 + 8 * axis, 1000.0);
            }
            self.e.mem.set_u32(t + 0x40, self.kdops);
            self.e.mem.set_u32(t + 0x38, 0);
            self.e.mem.set_u32(t + 0x30, 0xffff_ffff);
            for offset in [0xac, 0xb4, 0xb8, 0xbc, 0xc0] {
                self.e.mem.set_u32(t + offset, 0);
            }
            self.e.mem.set_u8(t + 0xb0, 0);
        }
    }
    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,
        this: u32,
        state: u32,
        code: u32,
        kdops: u32,
        _array: u32,
    }

    const SCALE: f32 = 0.5;

    const ERROR_REPORTER: u32 = 0x0126_8360;

    const ERR_STREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;

    #[test]
    fn hkp_mopp_k_dop_geometries_virtual_machine_add_hit() {
        Diff::new(entry!(0x00e6_5080, hkpmoppkdopgeometriesvirtualmachine_geometry::hkp_mopp_k_dop_geometries_virtual_machine_add_hit(Ptr, u32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let r = rig(e);
        let t = r.this;
        r.e.mem.set_u8(t + 0xb8, 1);
        r.e.mem.set_u32(t + 0xbc, 9);
args![t, 7u32+case.word(0), 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse() {
        Diff::new(entry!(0x00e6_5140, hkpmoppkdopgeometriesvirtualmachine_geometry::hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let r = rig(e);
        r.e.mem.write(r.code, &[if case.word(0)==0 {0x08} else {0xff}]);
        let code = r.code;
        for address in [ERR_STREAM_CONSTRUCT, OSTREAM_WRITE_TEXT, OSTREAM_DESTRUCT] {
            let sink = Rc::clone(&r.log);
            r.e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let sink = Rc::clone(&r.log);
        r.e.register_double(0x0900_000c, move |e, a| {
            sink.borrow_mut().push((0x0900_000c, a.to_vec()));

            e.mem.set_u8(code, 0x30);
            Ret {
eax: 0,
                ..Ret::default()
            }
        });
        let vtable = r.e.mem.alloc(0x20);
        r.e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        let reporter = r.e.mem.alloc(0x10);
        r.e.mem.set_u32(reporter, vtable);
        r.e.set_global(ERROR_REPORTER, reporter);
        let (t, s, c) = (r.this, r.state, r.code);
args![t, s, c].to_vec()
}).run().assert_same();
    }
}
mod hkpmountedballgun_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmountedballgun_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_ENTITY: u32 = 0x00c9_14d0;

    const BODY_INFO_CONSTRUCT: u32 = 0x00cf_5ea0;

    const BULLET_MASS: u32 = 0x28;

    const BULLET_VALUE: u32 = 0x2c;

    const CALC_VELOCITY: u32 = 0x00e4_63d0;

    const CONSTANT_BODY_A: u32 = 0x0101_3ea4;

    const CONSTANT_BODY_B: u32 = 0x0102_31a8;

    const CONSTANT_RADIUS: u32 = 0x0101_df44;

    const LISTENERS: u32 = 0x14;

    const LISTENER_COUNT: u32 = 0x18;

    const MAX_BULLETS: u32 = 0x30;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MUZZLE_SPEED: u32 = 0x24;

    const MUZZLE_VECTOR: u32 = 0x60;

    const QUEUE: u32 = 0x50;

    const QUEUE_SET_CAPACITY: u32 = 0x00e4_5460;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    const REMOVE_ENTITY: u32 = 0x00c9_1620;

    const RIGID_BODY_CONSTRUCT: u32 = 0x00ca_8c90;

    const SET_SHAPE_MASS_PROPERTIES: u32 = 0x00cf_07a0;

    const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;

    const SPHERE_RADIUS: u32 = 0x20;

    const SWEEP_RADIUS: u32 = 0x0101_81bc;

    const SWEEP_SPHERE: u32 = 0x00e4_64e0;

    const TARGET_DISTANCE: u32 = 0x0102_226c;

    fn fire_setup<'a>(e: &'a mut Engine, bodies: &[u32], max: u32, sweep_result: u32) -> Fire<'a> {
        let (e, log) = logging_engine(e);
        log_callees(
            e,
            &log,
            &[
                BODY_INFO_CONSTRUCT,
                REMOVE_ENTITY,
                ADD_ENTITY,
                RELEASE_REFERENCE,
                QUEUE_SET_CAPACITY,
                LISTENER_ADDED,
                LISTENER_REMOVED,
            ],
        );
        e.set_global(TARGET_DISTANCE, 200.0f32);
        e.set_global(CONSTANT_RADIUS, 0.5f32);
        e.set_global(CONSTANT_BODY_A, 0.25f32);
        e.set_global(CONSTANT_BODY_B, 0.75f32);
        e.set_global(SWEEP_RADIUS, 0.125f32);
        let built = Rc::new(RefCell::new(Built::default()));
        let sink = Rc::clone(&log);
        e.register_double(SET_SHAPE_MASS_PROPERTIES, move |e, a| {
            sink.borrow_mut()
                .push((SET_SHAPE_MASS_PROPERTIES, a.to_vec()));

            e.mem.set_u32(a[2] + 0x90, 0x1111_1111);
            e.mem.set_u32(a[2] + 0x94, 0x2222_2222);
            e.mem.set_u32(a[2] + 0x98, 0x3333_3333);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SPHERE_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((SPHERE_CONSTRUCT, a.to_vec()));
            assert_eq!(e.mem.u16(a[0] + 4), 0x20);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(SWEEP_SPHERE, move |e, a| {
            let mut words = a.to_vec();
            words.extend(bits(load_vec(e, a[1])));
            words.extend(bits(load_vec(e, a[3])));
            sink.borrow_mut().push((SWEEP_SPHERE, words));
            store_vec(e, a[4], SWEEP_HIT);
            Ret {
                eax: sweep_result,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(CALC_VELOCITY, move |e, a| {
            let mut words = a.to_vec();
            words.extend(bits(load_vec(e, a[0])));
            words.extend(bits(load_vec(e, a[1])));
            sink.borrow_mut().push((CALC_VELOCITY, words));
            store_vec(e, a[4], VELOCITY);
            Ret::default()
        });
        let seen = Rc::clone(&built);
        e.register_double(RIGID_BODY_CONSTRUCT, move |e, a| {
            let info = a[1];
            let mut built = seen.borrow_mut();
            built.shape = e.mem.u32(info + 4);
            built.position = bits(load_vec(e, info + 0x10));
            built.velocity = bits(load_vec(e, info + 0x30));
            built.words = [0x90, 0x94, 0x98, 0xa0, 0xa4, 0xb0]
                .map(|offset| e.mem.u32(info + offset))
                .to_vec();
            built
                .words
                .extend([e.mem.u8(info + 0xb4), e.mem.u8(info + 0xb7)].map(u32::from));
            assert_eq!(e.mem.u16(a[0] + 4), 0x220);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(LISTENER_FIRED, move |e, a| {
            let mut words = vec![a[0], a[1]];
            words.extend(bits(load_vec(e, a[2])));
            sink.borrow_mut().push((LISTENER_FIRED, words));
            Ret::default()
        });
        let gun = e.mem.alloc(0x70);
        let listener_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(listener_vtable + 0xc, LISTENER_ADDED);
        e.mem.set_u32(listener_vtable + 0x10, LISTENER_REMOVED);
        e.mem.set_u32(listener_vtable + 0x14, LISTENER_FIRED);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, listener_vtable);
        let listeners = e.mem.alloc(8);
        e.mem.set_u32(listeners, listener);
        e.mem.set_u32(gun + LISTENERS, listeners);
        e.mem.set_u32(gun + LISTENER_COUNT, 1);
        let queue = e.mem.alloc(0x14);
        let data = e.mem.alloc(8);
        e.mem.set_u32(queue, data);
        e.mem.set_u32(queue + 4, 2);
        e.mem.set_u32(queue + 0xc, bodies.len() as u32 % 2);
        e.mem.set_u32(queue + 0x10, bodies.len() as u32);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *body);
        }
        e.mem.set_u32(gun + QUEUE, queue);
        e.mem.set_f32(gun + SPHERE_RADIUS, 2.0);
        e.mem.set_f32(gun + MUZZLE_SPEED, 10.0);
        e.mem.set_f32(gun + BULLET_MASS, 3.0);
        e.mem.set_u32(gun + BULLET_VALUE, 0x4000_0001);
        e.mem.set_u32(gun + MAX_BULLETS, max);
        store_vec(e, gun + MUZZLE_VECTOR, [1.0, 2.0, 3.0, 4.0]);
        let matrix = e.mem.alloc(0x40);
        store_vec(e, matrix, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, matrix + 0x30, [10.0, 20.0, 30.0, 0.0]);
        let world = e.mem.alloc(0x40);
        Fire {
            e,
            _log: log,
            _built: built,
            gun,
            queue,
            matrix,
            world,
        }
    }

    #[derive(Default)]
    struct Built {
        shape: u32,
        position: [u32; 4],
        velocity: [u32; 4],
        words: Vec<u32>,
    }

    struct Fire<'a> {
        e: &'a mut Engine,
        _log: Log,
        _built: Rc<RefCell<Built>>,
        gun: u32,
        queue: u32,
        matrix: u32,
        world: u32,
    }

    const LISTENER_ADDED: u32 = 0x0900_0013;

    const LISTENER_FIRED: u32 = 0x0900_0015;

    const LISTENER_REMOVED: u32 = 0x0900_0014;

    const SWEEP_HIT: [f32; 4] = [5.0, 6.0, 7.0, 8.0];

    const VELOCITY: [f32; 4] = [9.0, 8.0, 7.0, 6.0];

    fn bits(vector: Vec4) -> [u32; 4] {
        vector.map(f32::to_bits)
    }

    use super::hkpmousespringaction_collection::log_callees;

    fn logging_engine(e: &mut Engine) -> (&mut Engine, Log) {
        let e = engine(e);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOC_DOUBLE, move |e, a| {
            sink.borrow_mut().push((ALLOC_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        log_callees(e, &log, &[FREE_SLOT_DOUBLE]);
        (e, log)
    }

    const ALLOC_DOUBLE: u32 = 0x0900_0012;

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn engine(e: &mut Engine) -> &mut Engine {
        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e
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

    #[test]
    fn hkp_mounted_ball_gun_fire_gun() {
        Diff::new(entry!(
            0x00e4_51b0,
            hkpmountedballgun_geometry::hkp_mounted_ball_gun_fire_gun(Ptr, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let f = fire_setup(e, &[], 1 + case.word(0), 1);
            let oldest = f.e.mem.alloc(0x20);
            f.e.mem.set_u32(oldest + 8, 0x7777);
            let data = f.e.mem.u32(f.queue);
            f.e.mem.set_u32(data, oldest);
            f.e.mem.set_u32(f.queue + 0xc, 1);
            f.e.mem.set_u32(f.queue + 0x10, 1);
            args![f.gun, f.world, f.matrix].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmousespringaction_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmousespringaction_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COLLECTOR_CONSTANT: u32 = 0x0104_da48;

    const COLLIDABLE_CONSTANT: u32 = 0x0101_2054;

    const DAMPING_DEFAULT: u32 = 0x0101_6248;

    const ELASTICITY_DEFAULT: u32 = 0x0101_7870;

    const LIMIT_DEFAULT: u32 = 0x0101_ffc0;

    const MAX_FORCE_DEFAULT: u32 = 0x0101_b2d0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ARRAY_ALLOC: u32 = 0x0900_0033;

    const ARRAY_FREE: u32 = 0x0900_0034;

    const BLOCK_ALLOC: u32 = 0x0900_0031;

    const BLOCK_FREE: u32 = 0x0900_0032;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    use super::hkpmousespringaction_collection::log_callees;

    const STRING_ASSIGN: u32 = 0x00cb_0c10;

    const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;

    fn set_words(e: &mut Engine, address: u32, words: &[u32]) {
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(address + 4 * index as u32, *word);
        }
    }

    fn word_array(e: &mut Engine, values: &[u32]) -> u32 {
        let array = e.mem.alloc(8);
        let data = e.mem.alloc(4 * values.len() as u32 + 4);
        set_words(e, data, values);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, values.len() as u32);
        array
    }

    #[test]
    fn hkp_mouse_spring_action_clone() {
        Diff::new(entry!(0x00cb_b790, hkpmousespringaction_group::hkp_mouse_spring_action_clone(Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(DAMPING_DEFAULT, 0.5f32);
        e.set_global(ELASTICITY_DEFAULT, 0.3f32);
        e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
        e.set_global(LIMIT_DEFAULT, 0.95f32);
        e.set_global(COLLECTOR_CONSTANT, 3.5f32);
        e.set_global(COLLIDABLE_CONSTANT, -1.0f32);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
        e.mem.set_u32(vtable + 8, BLOCK_FREE);
        e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(BLOCK_ALLOC, move |e, a| {
            sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_ALLOC, move |e, a| {
            let requested = e.mem.u32(a[1]);
            sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

            e.mem.set_u32(a[1], requested + 6);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        for address in [BLOCK_FREE, ARRAY_FREE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        log_callees(e, &log, &[UNARY_ACTION_CONSTRUCT, STRING_ASSIGN]);
        let action = e.mem.alloc(0x60);
        set_words(e, action + 0x20, &[1, 2, 3, 4, 5, 6, 7, 8]);
        e.mem.set_f32(action + 0x40, 0.25);
        e.mem.set_u32(action + 0x44, 0x7f80_0002);
        e.mem.set_f32(action + 0x48, 8.0);
        e.mem.set_f32(action + 0x4c, 9.0 + case.word(0) as f32 * 0.25);
        e.mem.set_u32(action + 0x10, 0xabcd);
        e.mem.set_u32(action + 0x50, 0x42);
        let data = e.mem.alloc(16);
        set_words(e, data, &[11, 22]);
        e.mem.set_u32(action + 0x54, data);
        e.mem.set_u32(action + 0x58, 2);
        e.mem.set_u32(action + 0x5c, 2);
        let first = word_array(e, &[0x1234]);
        let second = word_array(e, &[]);
        let first_data = e.mem.u32(first);
        e.mem.set_u32(first_data, 0x1234);
args![action, first, second].to_vec()
}).run().assert_same();
    }
}
mod hkpmoppcompiler_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppcompiler_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ASSEMBLER_CONSTRUCTOR: u32 = 0x00e0_90c0;

    const ASSEMBLER_DESTRUCTOR: u32 = 0x00e0_9450;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const GENERATOR_CONSTRUCTOR: u32 = 0x00e0_65f0;

    const GENERATOR_DESTRUCTOR: u32 = 0x00e0_6650;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00ec_61c0;

    const SETTINGS_COPY: u32 = 0x00dd_5170;

    const SETTINGS_RESET: u32 = 0x00dd_5150;

    const SPLITTER_CONSTRUCTOR: u32 = 0x00e0_9ba0;

    const SPLITTER_DESTRUCTOR: u32 = 0x00e0_9bd0;

    const ALLOCATE_SLOT: u32 = 0x0900_0601;

    const ASSEMBLER_BLOCK: u32 = 0x0900_0607;

    const ASSEMBLER_FINISH: u32 = 0x0900_0608;

    const ASSEMBLER_KIND: u32 = 0x0900_0606;

    const DIRECTIONS: u32 = 0x0abc_0040;

    const FREE_SLOT: u32 = 0x0900_0602;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }

    const GENERATOR_COMPILE_CODE: u32 = 0x00e0_64f0;

    const REQUIRED_SIZE: u32 = 0x00dd_4b80;

    const SPLITTER_BUILD_TREE: u32 = 0x00e0_a550;

    fn mediator(e: &mut Engine, log: &Log, count: u32) -> u32 {
        mediator_with(e, log, count, MEDIATOR_ACCEPT)
    }

    const MEDIATOR_ACCEPT: u32 = 0x0900_0604;

    fn mediator_with(e: &mut Engine, log: &Log, count: u32, set_directions: u32) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, set_directions);
        e.mem.set_u32(vtable + 0x10, MEDIATOR_COUNT);
        e.mem.set_u32(vtable + 0x14, MEDIATOR_SCRATCH);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        e.register_double(MEDIATOR_COUNT, move |_, _| Ret {
            eax: count,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(MEDIATOR_ACCEPT, move |_, a| {
            let mut row = vec![11];
            row.extend_from_slice(&a[1..]);
            push(&sink, row);
            Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(MEDIATOR_SCRATCH, move |_, a| {
            push(&sink, vec![12, a[1]]);
            Ret::default()
        });
        object
    }

    const MEDIATOR_COUNT: u32 = 0x0900_0603;

    const MEDIATOR_SCRATCH: u32 = 0x0900_0605;

    #[test]
    fn the_command_word_reads_and_writes_big_endian_at_one_to_four() {
        Diff::new(entry!(0x00dd_4bb0, hkpmoppcompiler_link::the_command_word_reads_and_writes_big_endian_at_one_to_four(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            push(&sink, vec![1, a[1]]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(FREE_SLOT, move |_, a| {
            push(&sink, vec![2, a[1], a[2]]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(EASY_ALLOC, move |e, a| {
            push(&sink, vec![3, a[0], a[1]]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(EASY_FREE, move |_, a| {
            push(&sink, vec![4, a[0], a[1]]);
            Ret::default()
        });
        e.register_double(MEM_SET, move |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, move |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE, move |e, a| {
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(GENERATOR_CONSTRUCTOR, move |_, a| {
            push(&sink, vec![5, a[1]]);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register_double(SETTINGS_RESET, |_, _| Ret::default());
        let sink = Rc::clone(&log);
        e.register_double(SETTINGS_COPY, move |_, a| {
            push(&sink, vec![6, a[1]]);
            Ret::default()
        });
        let assembler_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(assembler_vtable + 0xc, ASSEMBLER_KIND);
        e.mem.set_u32(assembler_vtable + 0x10, ASSEMBLER_BLOCK);
        e.mem.set_u32(assembler_vtable + 0x18, ASSEMBLER_FINISH);
        e.register_double(ASSEMBLER_CONSTRUCTOR, move |e, a| {
            e.mem.set_u32(a[0], assembler_vtable);
            e.mem.set_u32(a[0] + 0x40, DIRECTIONS);
            Ret::default()
        });

        let sink = Rc::clone(&log);
        e.register_double(ASSEMBLER_KIND, move |_, a| {
            push(&sink, vec![17, a.len() as u32]);
            Ret {
                eax: 0xd,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ASSEMBLER_BLOCK, move |e, a| {
            push(&sink, vec![18, a.len() as u32]);
            Ret {
                eax: e.mem.u32(a[0] + 0x40),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ASSEMBLER_FINISH, move |_, a| {
            push(&sink, vec![7, a[1], a[2]]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ASSEMBLER_DESTRUCTOR, move |_, _| {
            push(&sink, vec![8]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(GENERATOR_DESTRUCTOR, move |_, _| {
            push(&sink, vec![9]);
            Ret::default()
        });
        e.register_double(SPLITTER_CONSTRUCTOR, |_, _| Ret::default());
        let sink = Rc::clone(&log);
        e.register_double(SPLITTER_DESTRUCTOR, move |_, _| {
            push(&sink, vec![10]);
            Ret::default()
        });
        let ( _log, _allocator) = (log, allocator);
        let at = e.mem.alloc(8);
        for (i, byte) in [0xaau8, 0x12+case.word(0) as u8, 0x34, 0x56, 0x78, 0xbb].iter().enumerate() {
            e.mem.set_u8(at + i as u32, *byte);
        }
args![at].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_compiler_compile() {
        Diff::new(entry!(0x00dd_4cb0, hkpmoppcompiler_link::hkp_mopp_compiler_compile(Ptr, Ptr, u32, i32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            push(&sink, vec![1, a[1]]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(FREE_SLOT, move |_, a| {
            push(&sink, vec![2, a[1], a[2]]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(EASY_ALLOC, move |e, a| {
            push(&sink, vec![3, a[0], a[1]]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(EASY_FREE, move |_, a| {
            push(&sink, vec![4, a[0], a[1]]);
            Ret::default()
        });
        e.register_double(MEM_SET, move |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, move |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE, move |e, a| {
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(GENERATOR_CONSTRUCTOR, move |_, a| {
            push(&sink, vec![5, a[1]]);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register_double(SETTINGS_RESET, |_, _| Ret::default());
        let sink = Rc::clone(&log);
        e.register_double(SETTINGS_COPY, move |_, a| {
            push(&sink, vec![6, a[1]]);
            Ret::default()
        });
        let assembler_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(assembler_vtable + 0xc, ASSEMBLER_KIND);
        e.mem.set_u32(assembler_vtable + 0x10, ASSEMBLER_BLOCK);
        e.mem.set_u32(assembler_vtable + 0x18, ASSEMBLER_FINISH);
        e.register_double(ASSEMBLER_CONSTRUCTOR, move |e, a| {
            e.mem.set_u32(a[0], assembler_vtable);
            e.mem.set_u32(a[0] + 0x40, DIRECTIONS);
            Ret::default()
        });

        let sink = Rc::clone(&log);
        e.register_double(ASSEMBLER_KIND, move |_, a| {
            push(&sink, vec![17, a.len() as u32]);
            Ret {
                eax: 0xd,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ASSEMBLER_BLOCK, move |e, a| {
            push(&sink, vec![18, a.len() as u32]);
            Ret {
                eax: e.mem.u32(a[0] + 0x40),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ASSEMBLER_FINISH, move |_, a| {
            push(&sink, vec![7, a[1], a[2]]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ASSEMBLER_DESTRUCTOR, move |_, _| {
            push(&sink, vec![8]);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(GENERATOR_DESTRUCTOR, move |_, _| {
            push(&sink, vec![9]);
            Ret::default()
        });
        e.register_double(SPLITTER_CONSTRUCTOR, |_, _| Ret::default());
        let sink = Rc::clone(&log);
        e.register_double(SPLITTER_DESTRUCTOR, move |_, _| {
            push(&sink, vec![10]);
            Ret::default()
        });
        let ( log, _allocator) = (log, allocator);
        let p = mediator(e, &log, 4);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0xc, 3);
        e.mem.set_u8(this + 0x1c, 0);
        e.register_double(REQUIRED_SIZE, |_, _| Ret {
            eax: 0x200,
            ..Ret::default()
        });
        let buffer = e.mem.alloc(0x400);
        let code = e.mem.alloc(0x40);
        let root = 0x7777u32;
        let pool: Rc<RefCell<Vec<u32>>> = Rc::default();
        let seen = Rc::clone(&pool);
        let sink = Rc::clone(&log);
        e.register_double(SPLITTER_BUILD_TREE, move |e, a| {
            push(&sink, vec![13, a[1], a[4]]);
            *seen.borrow_mut() = (0..3).map(|i| e.mem.u32(a[5] + 4 * i)).collect();
            Ret {
                eax: root,
                ..Ret::default()
            }
        });
        e.register_double(GENERATOR_COMPILE_CODE, move |_, _| Ret {
            eax: code,
            ..Ret::default()
        });
args![this, p, buffer, 0x400u32-case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkpmoppdefaultsplitter_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppdefaultsplitter_link;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn items(e: &mut Engine, array: u32, count: u32, third: u32) -> u32 {
        let at = e.mem.alloc(0x10);
        e.mem.set_u32(at, array);
        e.mem.set_u32(at + 4, count);
        e.mem.set_u32(at + 8, third);
        at
    }

    fn primitives(e: &mut Engine, count: u32) -> u32 {
        let at = e.mem.alloc(0x14 * count + 0x14);
        for i in 0..count {
            e.mem.set_u32(at + 0x14 * i, 10 * (i + 1));
            e.mem.set_u32(at + 0x14 * i + 4, i);
        }
        at
    }

    fn queue(e: &mut Engine, size: u32) -> u32 {
        let queue = e.mem.alloc(0x10);
        let array = e.mem.alloc(size * 4);
        e.mem.set_u32(queue + 4, size);
        e.mem.set_u32(queue + 8, array);
        queue
    }

    fn settings(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x40);
        for (offset, value) in [
            (8, 1.0f32),
            (0xc, 1.0),
            (0x10, 1.0),
            (0x14, 1.0),
            (0x18, 0.0),
            (0x1c, 1.0),
        ] {
            e.mem.set_f32(at + offset, value);
        }
        at
    }

    const FLOAT_TO_INT: u32 = 0x00cb_fef0;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn balancing_node(e: &mut Engine, cut_axis: u32) -> u32 {
        let descriptor = e.mem.alloc(0x40);
        e.mem.set_u32(descriptor + 0x14, cut_axis);
        let node = e.mem.alloc(0x80);
        e.mem.set_u32(node + 0x60, descriptor);
        e.mem.set_f32(node + 0x10, 1.0);
        e.mem.set_f32(node + 0x18, 3.0);
        e.mem.set_f32(node + 0x20, 2.0);
        node
    }

    fn balancing_rig(e: &mut Engine, log: &Log) -> (u32, u32) {
        let rows = vec![(0.0f32, 0.0f32); 12];
        let mediator = mediator(e, log, 0, Rc::new(vec![rows; 3]));
        let this = e.mem.alloc(0x40);
        let descriptors = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x28, mediator);
        e.mem.set_u32(this + 0x34, descriptors);
        (this, descriptors)
    }

    fn id(e: &Engine, at: u32) -> u32 {
        e.mem.u32(at)
    }

    fn mediator(e: &mut Engine, log: &Log, count: u32, table: Table) -> u32 {
        e.register_double(M_COUNT, move |_, _| Ret {
            eax: count,
            ..Ret::default()
        });
        for (target, row_kind, write) in [(M_PROJECT, 0x18, true), (M_EXTENTS, 0x1c, false)] {
            let sink = Rc::clone(log);
            let table = Rc::clone(&table);
            e.register_double(target, move |e, a| {
                let (axis, primitives, count) = (a[2], a[3], a[4] as i32);
                push(&sink, vec![row_kind, a[1], axis, primitives, count as u32]);
                let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
                for i in 0..count.max(0) as u32 {
                    let primitive = primitives + 0x14 * i;
                    let index = e.mem.u32(primitive + 4) as usize;
                    let (l, h) = table[axis as usize][index];
                    if write {
                        e.mem.set_f32(primitive + 8, l);
                        e.mem.set_f32(primitive + 0xc, h);
                    }
                    low = low.min(l);
                    high = high.max(h);
                }
                e.mem.set_f32(a[5], low);
                e.mem.set_f32(a[6], high);
                Ret::default()
            });
        }
        let sink = Rc::clone(log);
        e.register_double(M_SPLIT, move |e, a| {
            let lanes: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
            let mut row = vec![0x20, a[1], a[3], a[4], a[5]];
            row.extend(lanes);
            push(&sink, row);
            for i in 0..5 {
                let value = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[5] + 4 * i, value);
            }
            Ret::default()
        });
        e.register_double(M_PROPERTIES, |e, a| {
            e.mem.set_u32(a[2], 0);
            Ret {
                eax: 1,
                ..Ret::default()
            }
        });
        object(
            e,
            &[
                (0x10, M_COUNT),
                (0x18, M_PROJECT),
                (0x1c, M_EXTENTS),
                (0x20, M_SPLIT),
                (0x24, M_PROPERTIES),
            ],
        )
    }

    const M_COUNT: u32 = 0x0900_0701;

    const M_EXTENTS: u32 = 0x0900_0703;

    const M_PROJECT: u32 = 0x0900_0702;

    const M_PROPERTIES: u32 = 0x0900_0705;

    const M_SPLIT: u32 = 0x0900_0704;

    type Table = Rc<Vec<Vec<(f32, f32)>>>;

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn tree(e: &mut Engine, count: u32, flag: u8) -> Tree {
        let log: Log = Rc::default();
        let allocations: Log = Rc::default();
        let rows: Vec<(f32, f32)> = (0..count)
            .map(|i| (3.0 * i as f32, 3.0 * i as f32 + 2.0))
            .collect();
        let mediator = mediator(e, &log, count, Rc::new(vec![rows; 3]));
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&allocations);
        e.register_double(EASY_ALLOC, move |e, a| {
            let block = e.mem.alloc(a[1]);
            push(&sink, vec![1, a[0], a[1], block]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&allocations);
        e.register_double(EASY_FREE, move |_, a| {
            push(&sink, vec![2, a[0], a[1]]);
            Ret::default()
        });
        let descriptors = e.mem.alloc(0x80);
        for axis in 0..3 {
            e.mem.set_u32(descriptors + 0x20 * axis + 0x14, axis);
        }
        e.register_double(A_KINDS, |_, _| Ret {
            eax: 3,
            ..Ret::default()
        });
        e.register_double(A_ARRAY, move |_, _| Ret {
            eax: descriptors,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(A_FINISH, move |_, a| {
            push(&sink, vec![0x30, a[1], a[2], a[3]]);
            Ret::default()
        });
        let assembler = object(e, &[(0xc, A_KINDS), (0x10, A_ARRAY), (0x14, A_FINISH)]);
        let settings = settings(e);
        let compiler = e.mem.alloc(0x40);
        e.mem.set_u32(compiler + 8, 4);
        e.mem.set_u32(compiler + 0xc, 4);
        e.mem.set_u32(compiler + 0x10, 1);
        e.mem.set_u8(compiler + 0x14, flag);
        let array = primitives(e, count);
        let nodes = e.mem.alloc(0x7c * 0x1000 + 0x100);
        let leaves = e.mem.alloc(0x64 * 0x1000 + 0x100);
        let pool = e.mem.alloc(0x10);
        e.mem.set_u32(pool, array);
        e.mem.set_u32(pool + 4, nodes);
        e.mem.set_u32(pool + 8, leaves);
        let this = e.mem.alloc(0x40);
        e.call(0x00e09ba0, &args![this]);
        Tree {
            this,
            mediator,
            settings,
            assembler,
            compiler,
            pool,
            array,
            descriptors,
            _log: log,
            _allocations: allocations,
        }
    }

    fn wire(e: &mut Engine, t: &Tree, free_leaves: u32) -> u32 {
        let leaf = e.mem.alloc(0x80);
        e.mem.set_u32(t.this + 0x18, leaf);
        e.mem.set_u32(t.this + 0x1c, free_leaves);
        e.mem.set_u32(t.this + 0x28, t.mediator);
        e.mem.set_u32(t.this + 0x24, t.assembler);
        e.mem.set_u32(t.this + 0x8, t.compiler);
        e.mem.set_u32(t.this + 0x34, t.descriptors);
        leaf
    }

    const A_ARRAY: u32 = 0x0900_0711;

    const A_FINISH: u32 = 0x0900_0712;

    const A_KINDS: u32 = 0x0900_0710;

    struct Tree {
        this: u32,
        mediator: u32,
        settings: u32,
        assembler: u32,
        compiler: u32,
        pool: u32,
        array: u32,
        descriptors: u32,
        _log: Log,
        _allocations: Log,
    }

    fn record(e: &Engine, at: u32) -> Vec<u32> {
        (0..5).map(|i| e.mem.u32(at + 4 * i)).collect()
    }

    fn state(e: &mut Engine, depth: u32, directions: u32) -> u32 {
        let state = e.mem.alloc(0x60);
        e.mem.set_u32(state, depth);
        e.mem.set_u32(state + 4, directions);
        e.mem.set_f32(state + 8, 0.0);
        e.mem.set_f32(state + 0xc, 4.0);
        e.mem.set_f32(state + 0x10, 0.5);
        e.mem.set_u32(state + 0x14, 7);
        e.mem.set_f32(state + 0x1c, 0.25);
        e.mem.set_u32(state + 0x34, 3);
        state
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-5 * b.abs().max(1e-3)
    }

    fn polynomial(q: f32, scale: f32) -> f32 {
        let s = (q * q) as f64;
        let s2 = s * s;
        let a = 3.0 * s2 + f64::from(2.9f32) * s;
        ((a + 1500.0 * s2 * s2) as f32) * scale
    }

    fn cell(e: &mut Engine, value: u32) -> u32 {
        let at = e.mem.alloc(4);
        e.mem.set_u32(at, value);
        at
    }

    fn records(e: &mut Engine, count: u32) -> u32 {
        let at = e.mem.alloc(0x14 * count + 0x14);
        for i in 0..count {
            e.mem.set_u32(at + 0x14 * i, i);
            for word in 1..5 {
                e.mem.set_u32(at + 0x14 * i + 4 * word, 100 * i + word);
            }
        }
        at
    }

    const SORT_PRIMITIVES: u32 = 0x00e0_ab60;

    #[test]
    fn a_cut_is_found_between_two_separate_primitives() {
        Diff::new(entry!(
            0x00e0_9be0,
            hkpmoppdefaultsplitter_link::a_cut_is_found_between_two_separate_primitives(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            let compiler = e.mem.alloc(0x40);
            e.mem.set_u32(compiler + 8, 4);
            e.mem.set_u32(compiler + 0xc, 4);
            let queue = queue(e, 8);
            let settings = settings(e);
            e.mem.set_u32(this + 8, compiler);
            e.mem.set_u32(this + 0xc, queue);
            e.mem.set_u32(this + 0x20, settings);
            e.mem.set_u32(this + 0x38, 2);
            let descriptor = e.mem.alloc(0x40);
            e.mem.set_f32(descriptor + 0x10, 0.5);
            let array = primitives(e, 2);

            for (i, (low, high)) in [(0.0f32, 1.0f32), (2.0, 3.0)].iter().enumerate() {
                e.mem.set_f32(array + 0x14 * i as u32 + 8, *low);
                e.mem.set_f32(array + 0x14 * i as u32 + 0xc, *high);
            }
            let description = items(e, array, 2, 0);
            let range = e.mem.alloc(8);
            e.mem.set_f32(range + 4, 4.0 + case.word(0) as f32 * 0.25);
            let best = e.mem.alloc(0x80);
            e.mem.set_f32(best + 0x6c, 1.0e6);
            args![this, best, descriptor, description, range, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn splitting_keeps_the_records_in_place_when_they_are_in_their_halves() {
        Diff::new(entry!(0x00e0_a0b0, hkpmoppdefaultsplitter_link::splitting_keeps_the_records_in_place_when_they_are_in_their_halves(Ptr, Ptr, Ptr, u32, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let log: Log = Rc::default();
        let (this, _descriptors) = balancing_rig(e, &log);
        e.register_double(FLOAT_TO_INT, |_, a| Ret {
            eax: f32::from_bits(a[0]) as i32 as u32,
            ..Ret::default()
        });
        let node = balancing_node(e, 0);

        e.mem.set_f32(node + 0x64, 5.0);
        e.mem.set_f32(node + 0x68, 6.0);


        let r = primitives(e, 3);
        let at = |i: u32| r + 0x14 * i;
        for (i, (low, high)) in [(0.0f32, 1.0f32), (7.0, 9.0), (5.5, 5.8 + case.word(0) as f32 * 0.25)]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(at(i as u32) + 8, *low);
            e.mem.set_f32(at(i as u32) + 0xc, *high);
        }
        let _before: Vec<u32> = (0..3).map(|i| id(e, at(i))).collect();
        let description = items(e, r, 3, 0);
        let left = e.mem.alloc(0x10);
        let right = e.mem.alloc(0x10);
args![this, description, node, 0u32, left, right].to_vec()
})
.run().assert_same();
    }

    #[test]
    fn a_single_primitive_becomes_a_leaf_of_its_parent() {
        Diff::new(entry!(0x00e0_a270, hkpmoppdefaultsplitter_link::a_single_primitive_becomes_a_leaf_of_its_parent(Ptr, u32, Ptr, u32, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let t = tree(e, 1, 0);
        let _leaf = wire(e, &t, 2);
        let description = items(e, t.array, 1, 0);
args![t.this, 0x40u32+case.word(0), description, 0u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_default_splitter_build_tree() {
        Diff::new(entry!(0x00e0_a550, hkpmoppdefaultsplitter_link::hkp_mopp_default_splitter_build_tree(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let t = tree(e, 1, case.word(0) as u8);
args![t.this,
                    t.mediator,
                    t.settings,
                    t.assembler,
                    t.compiler,
                    t.pool].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_side_costs_are_zero_on_their_own_side_of_the_middle() {
        Diff::new(entry!(
            0x00e0_a750,
            hkpmoppdefaultsplitter_link::the_side_costs_are_zero_on_their_own_side_of_the_middle(Ptr, Ptr) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .control_words(crate::HAVOK_WORDS)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let settings = settings(e);
            e.mem.set_f32(settings + 0x14, 2.0);
            let record = state(e, 3, 2);
            let key = [3.0, 3.0, 2.37, 1.71, 2.0][case.word(0) as usize];
            e.mem.set_f32(record + 0x20, key);
            if case.word(0) == 2 {
                e.mem.set_u32(record, 1);
                e.mem.set_f32(settings + 0x1c, 0.73);
            }
            e.mem.set_f32(record + 0x38, 3.0 + case.word(0) as f32 * 0.25);
            args![settings, record].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_side_costs_are_zero_on_their_own_side_of_the_middle_ov2() {
        Diff::new(entry!(
            0x00e0_a850,
            hkpmoppdefaultsplitter_link::the_side_costs_are_zero_on_their_own_side_of_the_middle_ov2(Ptr, Ptr) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .control_words(crate::HAVOK_WORDS)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let settings = settings(e);
            e.mem.set_f32(settings + 0x14, 2.0);
            let record = state(e, 3, 2);
            e.mem.set_f32(record + 0x20, 3.0);
            let key = [3.0, 3.0, 1.63, 1.17, 2.0][case.word(0) as usize];
            e.mem.set_f32(record + 0x38, key);
            e.mem.set_f32(settings + 0x14, 2.0 + case.word(0) as f32 * 0.25);
            let above = e.call(0x00e0_a750, &args![settings, record]).f32();
            assert!(close(above, polynomial(0.5, 2.0 + case.word(0) as f32 * 0.25)));
            args![settings, record].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn case_0_rotates_four_records() {
        Diff::new(entry!(
            0x00e0_a950,
            hkpmoppdefaultsplitter_link::case_0_rotates_four_records(
                Ptr, u32, Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            let r = records(e, 8);
            let at = |i: u32| r + 0x14 * i;
            let _before: Vec<Vec<u32>> = (0..8).map(|i| record(e, at(i))).collect();
            let (a, b, c, d) = (
                cell(e, at(0)),
                cell(e, at(3)),
                cell(e, at(5)),
                cell(e, at(6)),
            );
            let (count_a, count_b) = (cell(e, 5 - case.word(0)), cell(e, 5));
            args![this, 0u32, 0u32, 0u32, count_a, count_b, a, b, c, d].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn balancing_does_nothing_without_a_tail_and_otherwise_projects_the_widest_other_axis() {
        Diff::new(entry!(0x00e0_acb0, hkpmoppdefaultsplitter_link::balancing_does_nothing_without_a_tail_and_otherwise_projects_the_widest_other_axis(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let log: Log = Rc::default();
        let (this, _descriptors) = balancing_rig(e, &log);
        let sorts: Log = Rc::default();
        let sink = Rc::clone(&sorts);
        e.register_double(SORT_PRIMITIVES, move |_, a| {
            push(&sink, a[..4].to_vec());
            Ret::default()
        });
        let node = balancing_node(e, 0);
        let r = primitives(e, 9);
        let at = |i: u32| r + 0x14 * i;

        let (base, middle, c, d_copy, d, end) = (
            cell(e, at(0)),
            cell(e, at(1)),
            cell(e, at(2+case.word(0))),
            cell(e, at(8)),
            cell(e, at(8)),
            cell(e, at(8)),
        );
args![this, base, middle, c, d_copy, d, end, node].to_vec()
}).run().assert_same();
    }
}
mod hkpmoppobbvirtualmachine_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppobbvirtualmachine_link;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const LICENSE_FLAG: u32 = 0x0126_9cbc;

    const SIGN_MASK: u32 = 0x010c_44d0;

    #[test]
    fn hkp_mopp_obb_virtual_machine_query_obb() {
        Diff::new(entry!(
            0x00dd_1bf0,
            hkpmoppobbvirtualmachine_link::hkp_mopp_obb_virtual_machine_query_obb(
                Ptr, Ptr, Ptr, Ptr, f32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let first_code_byte: u8 = 0x00;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_u8(LICENSE_FLAG, 1);
            let code = e.mem.alloc(0x40);
            e.mem.write(code, &[first_code_byte, 0, 0, 0, 0, 0]);
            let mopp = e.mem.alloc(0x40);
            e.mem.set_u32(mopp + 0x20, code);
            e.mem.set_f32(mopp + 0x1c, 2.0);
            let this = e.mem.alloc(0x40);
            let (this, mopp) = (this, mopp);
            e.mem.set_u32(ABS_MASK, 0x7fff_ffff);
            e.mem.set_u32(ABS_MASK + 4, 0x7fff_ffff);
            e.mem.set_u32(ABS_MASK + 8, 0x7fff_ffff);
            e.mem.set_u32(ABS_MASK + 12, 0x7fff_ffff);
            for i in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            }
            for (i, v) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
                e.mem.set_f32(mopp + 0x10 + 4 * i as u32, v);
            }
            let matrix = e.mem.alloc(0x40);
            for row in 0..3u32 {
                e.mem.set_f32(matrix + 0x10 * row + 4 * row, 1.0);
            }
            for (i, v) in [10.0f32, 20.0, 30.0].into_iter().enumerate() {
                e.mem.set_f32(matrix + 0x30 + 4 * i as u32, v);
            }
            let vector = e.mem.alloc(0x10);
            for i in 0..3 {
                e.mem.set_f32(vector + 4 * i, 1.0);
            }
            let output = e.mem.alloc(0x20);
            args![
                this,
                mopp,
                matrix,
                vector,
                0.5f32 + case.word(0) as f32 * 0.25,
                output
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmousespringaction_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmousespringaction_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CI_SQRT: u32 = 0x00ec_6040;

    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

    const ENTITY_GET_MOTION: u32 = 0x00ca_86c0;

    const ENTITY_POINT_QUERY: u32 = 0x00ca_0c40;

    const INVERT_EPSILON: u32 = 0x0106_c288;

    const MATRIX_INVERT: u32 = 0x00cd_4f10;

    const MATRIX_SET_CROSS_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;

    const MATRIX_SET_MUL: u32 = 0x00cd_55b0;

    const MATRIX_SUB: u32 = 0x00cd_5180;

    const MOTION_GET_MASS: u32 = 0x00c8_6430;

    const NEGATION_MASK: u32 = 0x010c_44d0;

    const RIGID_BODY_SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;

    const RIGID_BODY_SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;

    const VECTOR_SET_MUL3: u32 = 0x00c7_f750;

    const VECTOR_SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const CALLBACK: u32 = 0x0c00_0200;

    const MOTION_IMPULSE: u32 = 0x0c00_0110;

    const MOTION_INERTIA: u32 = 0x0c00_0100;

    const MOTION_VTABLE: u32 = 0x0c00_0000;

    struct Scene {
        seen: Seen,
        action: u32,
        _entity: u32,
        step: u32,
    }

    type Seen = crate::Observations<(u32, Vec<u32>, Vec<f32>)>;

    fn watch(e: &mut Engine, seen: &Seen, address: u32, at: Option<usize>, answer: Ret) {
        let seen = Rc::clone(seen);
        e.register_double(address, move |e, a| {
            let floats = at
                .map(|i| (0..4).map(|lane| e.mem.f32(a[i] + 4 * lane)).collect())
                .unwrap_or_default();
            seen.borrow_mut().push((address, a.to_vec(), floats));
            answer
        });
    }

    #[test]
    fn hkp_mouse_spring_action_apply_action() {
        Diff::new(entry!(
            0x00cb_b1e0,
            hkpmousespringaction_numeric::hkp_mouse_spring_action_apply_action(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .control_words(crate::HAVOK_WORDS)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let invert_answer: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            let seen: Seen = Rc::new(RefCell::new(Vec::new()));
            let entity = e.mem.alloc(0x300);
            let action = e.mem.alloc(0x80);
            let step = e.mem.alloc(0x20);
            e.mem.set_u32(action + 0x18, entity);
            e.mem.set_f32(action + 0x40, 2.0);
            e.mem.set_f32(action + 0x44, 0.5);
            e.mem
                .set_f32(action + 0x48, if case.word(0) == 0 { 1.0 } else { 0.73 });
            e.mem.set_f32(action + 0x4c, 0.5);
            for (lane, value) in [0.5f32, 0.5, 0.5, 0.0].into_iter().enumerate() {
                e.mem.set_f32(action + 0x30 + 4 * lane as u32, value);
            }
            e.mem.set_f32(step + 8, 0.5);
            e.mem.set_f32(step + 0xc, 2.0);
            for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(entity + 0x1b0 + 4 * lane as u32, value);
            }
            e.mem.set_f32(entity + 0xe0 + 0xcc, 0.5);
            e.mem.set_u32(entity + 0xe0, MOTION_VTABLE);
            e.put_vtable(MOTION_VTABLE, &[0; 0x15]);
            e.mem.set_u32(MOTION_VTABLE + 0x28, MOTION_INERTIA);
            e.mem.set_u32(MOTION_VTABLE + 0x50, MOTION_IMPULSE);
            e.mem.set_u32(INVERT_EPSILON, 0x33d6_bf95);
            for lane in 0..4 {
                e.mem.set_u32(NEGATION_MASK + 4 * lane, 0x8000_0000);
            }
            watch(e, &seen, MOTION_INERTIA, None, Ret::default());
            watch(e, &seen, MOTION_IMPULSE, Some(1), Ret::default());
            watch(e, &seen, ENTITY_GET_MOTION, None, Ret::default());
            watch(
                e,
                &seen,
                MATRIX_SET_CROSS_SKEW_SYMMETRIC,
                None,
                Ret::default(),
            );
            watch(e, &seen, MATRIX_SET_MUL, None, Ret::default());
            watch(e, &seen, MATRIX_SUB, Some(0), Ret::default());
            watch(
                e,
                &seen,
                MATRIX_INVERT,
                None,
                Ret {
                    eax: invert_answer,
                    ..Ret::default()
                },
            );
            watch(
                e,
                &seen,
                RIGID_BODY_SET_LINEAR_VELOCITY,
                Some(1),
                Ret::default(),
            );
            watch(
                e,
                &seen,
                RIGID_BODY_SET_ANGULAR_VELOCITY,
                Some(1),
                Ret::default(),
            );
            watch(e, &seen, ENTITY_ACTIVATE, None, Ret::default());
            watch(
                e,
                &seen,
                MOTION_GET_MASS,
                None,
                Ret {
                    st0: 2.0,
                    ..Ret::default()
                },
            );
            let sqrt_seen = Rc::clone(&seen);
            e.register_double(CI_SQRT, move |_, a| {
                sqrt_seen
                    .borrow_mut()
                    .push((CI_SQRT, a.to_vec(), Vec::new()));
                Ret {
                    st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
                    ..Ret::default()
                }
            });
            e.register_double(VECTOR_SET_TRANSFORMED_POS, |e, a| {
                for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register_double(ENTITY_POINT_QUERY, |e, a| {
                for lane in 0..3 {
                    e.mem.set_f32(a[2] + 4 * lane, 9.0);
                }
                e.mem.set_f32(a[2] + 12, 0.0);
                Ret::default()
            });
            let direction_seen = Rc::clone(&seen);
            let variation = case.word(0);
            e.register_double(VECTOR_SET_MUL3, move |e, a| {
                let floats = (0..4).map(|lane| e.mem.f32(a[2] + 4 * lane)).collect();
                direction_seen
                    .borrow_mut()
                    .push((VECTOR_SET_MUL3, a.to_vec(), floats));

                for (lane, value) in [3.0f32, 4.0 + variation as f32 * 0.25, 0.0, 0.0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            let s = Scene {
                seen,
                action,
                _entity: entity,
                step,
            };
            let callbacks = e.mem.alloc(8);
            e.mem.set_u32(callbacks, CALLBACK);
            e.mem.set_u32(s.action + 0x54, callbacks);
            e.mem.set_u32(s.action + 0x58, 1);
            // Compare the callback's impulse even though its argument points into a temporary frame.
            let impulse = e.mem.alloc(16);
            let callback_seen = Rc::clone(&s.seen);
            e.register_double(CALLBACK, move |e, a| {
                for offset in (0..16).step_by(4) {
                    let bits = e.mem.u32(a[2] + offset);
                    e.mem.set_u32(impulse + offset, bits);
                }
                let floats = (0..4).map(|lane| e.mem.f32(a[2] + 4 * lane)).collect();
                callback_seen
                    .borrow_mut()
                    .push((CALLBACK, a.to_vec(), floats));
                Ret::default()
            });
            args![s.action, s.step].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppcodegenerator_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppcodegenerator_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00cb_1280;

    const ALLOCATE_SLOT: u32 = 0x0900_0501;

    const FREE_SLOT: u32 = 0x0900_0502;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }

    #[test]
    fn hkp_mopp_code_generator_compile_code() {
        Diff::new(entry!(0x00e0_64f0, hkpmoppcodegenerator_object::hkp_mopp_code_generator_compile_code(Ptr) -> Ptr)).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let log: Log = Rc::default();
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_SLOT);
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    push(&sink, vec![1, a[1]]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(FREE_SLOT, move |_, a| {
                    push(&sink, vec![2, a[1], a[2]]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(EASY_ALLOC, move |e, a| {
                    push(&sink, vec![3, a[0], a[1]]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let sink = Rc::clone(&log);
                e.register_double(EASY_FREE, move |_, a| {
                    push(&sink, vec![4, a[0], a[1]]);
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(MEM_SET, move |e, a| {
                    push(&sink, vec![5, a[1], a[2]]);
                    for i in 0..a[2] {
                        e.mem.set_u8(a[0] + i, a[1] as u8);
                    }
                    Ret::default()
                });
                let sink = Rc::clone(&log);
                e.register_double(MEM_COPY, move |e, a| {
                    push(&sink, vec![6, a[2]]);
                    for i in 0..a[2] {
                        let byte = e.mem.u8(a[1] + i);
                        e.mem.set_u8(a[0] + i, byte);
                    }
                    Ret::default()
                });

                let reserves: Log = Rc::default();
                let sink = Rc::clone(&reserves);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    push(&sink, a.to_vec());
                    let data = e.mem.alloc(a[2]);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let this = e.mem.alloc(0x40);
                let buffer = e.mem.alloc(0x40);
                for i in 0..5 {
                    e.mem.set_u8(buffer + 0x3b + i, 1 + i as u8);
                }
                e.mem.set_u32(this + 8, 0x40);
                e.mem.set_u32(this + 0xc, 5-case.word(0));
                e.mem.set_u32(this + 0x10, buffer);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmotion_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmotion_object;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_motion_set_mass() {
        Diff::new(entry!(
            0x00c8_6330,
            hkpmotion_object::hkp_motion_set_mass(Ptr, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, 0x0900_0001);
            e.register_double(0x0900_0001, |_, _| Ret::default());
            let motion = e.mem.alloc(0x130);
            e.mem.set_u32(motion, vtable);

            args![motion, (4.0f32 + case.word(0) as f32).to_bits()].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmotoraction_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmotoraction_object;
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

    const UNNAMED_004B4AB0: u32 = 0x004b_4ab0;

    fn set_vector(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (index, lane) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, lane);
        }
    }

    #[test]
    fn hkp_motor_action_apply_action() {
        Diff::new(entry!(
            0x00d4_d860,
            hkpmotoraction_object::hkp_motor_action_apply_action(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x14, 0x0900_0003);
            e.mem.set_u32(vtable + 0x60, 0x0900_0004);
            e.register(0x0900_0003, |e, a| {
                for (row, scale) in [2.0f32, 3.0, 4.0].into_iter().enumerate() {
                    for lane in 0..4u32 {
                        let value = if lane == row as u32 { scale } else { 0.0 };
                        e.mem.set_f32(a[1] + 0x10 * row as u32 + 4 * lane, value);
                    }
                }
                Ret::default()
            });
            e.register(UNNAMED_004B4AB0, |e, a| {
                for (lane, value) in [3.0f32, 5.0, 7.0, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register_double(ENTITY_ACTIVATE, |_, _| Ret::default());
            let body = e.mem.alloc(0x200);
            e.mem.set_u32(body + 0xe0, vtable);
            for row in 0..3u32 {
                e.mem.set_f32(body + 0xf0 + 0x10 * row + 4 * row, 1.0);
            }
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x18, body);
            set_vector(e, this + 0x20, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(this + 0x30, 10.0);
            e.mem.set_f32(this + 0x34, 0.5);
            e.mem.set_u8(this + 0x38, 1);
            let step = e.mem.alloc(0x10);
            e.mem.set_f32(step + 8, 0.016 + case.word(0) as f32 * 0.25);

            use std::cell::RefCell;
            use std::rc::Rc;
            type Observations = Rc<RefCell<Vec<(u32, [f32; 4])>>>;
            let seen: Observations = Rc::new(RefCell::new(vec![]));
            let seen_in_double = Rc::clone(&seen);
            e.register_double(0x0900_0004, move |e, a| {
                let lanes = std::array::from_fn(|lane| e.mem.f32(a[2] + 4 * lane as u32));
                seen_in_double.borrow_mut().push((a[1], lanes));
                Ret::default()
            });
            args![this, step].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppraybundlevirtualmachine_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_query;
    use engine_typed::havok::HAVOK;
    const ALL_BITS: u32 = 0x010c_e1c0;

    const FLOAT_16: u32 = 0x0101_e57c;

    const FLOAT_2: u32 = 0x0101_62c0;

    const FLOAT_255: u32 = 0x0102_3cd8;

    const FLOAT_4: u32 = 0x0101_e570;

    const FLOAT_510: u32 = 0x010d_7ba0;

    const FLOAT_8: u32 = 0x0102_918c;

    const INIT_FLAG: u32 = 0x0126_9cbe;

    const ONES: u32 = 0x010c_7170;

    const ONE_FLOAT: u32 = 0x0101_2068;

    const RAY_LANE_MASKS: u32 = 0x010c_92e0;

    const SCALE_DOUBLE: u32 = 0x010d_5198;

    const SIGN_BITS: u32 = 0x010c_44d0;

    fn splat(word: u32) -> Lanes {
        [word; 4]
    }

    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }

    type Lanes = [u32; 4];

    fn put(e: &mut Engine, address: u32, v: [f32; 4]) {
        for (i, x) in v.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *x);
        }
    }

    #[test]
    fn ascending_count_needs_half_of_the_active_rays() {
        Diff::new(entry!(0x00dd_3120, hkpmoppraybundlevirtualmachine_query::ascending_count_needs_half_of_the_active_rays(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        for (address, value) in [
            (ONE_FLOAT, 1.0),
            (FLOAT_255, 255.0),
            (FLOAT_510, 510.0),
            (FLOAT_2, 2.0),
            (FLOAT_4, 4.0),
            (FLOAT_8, 8.0),
            (FLOAT_16, 16.0),
        ] {
            e.mem.set_f32(address, value);
        }
        e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
        st(e, ALL_BITS, splat(u32::MAX));
        st(e, ONES, splat(1.0f32.to_bits()));
        st(e, SIGN_BITS, splat(0x8000_0000));
        for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
            e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
        }
        e.mem.set_u8(INIT_FLAG, 1);

        let (starts, ends, mask) = (0x0100_1000, 0x0100_1010, 0x0100_1020);
        put(e, ends, [10.0; 4]);
        st(e, mask, splat(u32::MAX));
        let (values, _expected) = [
            ([1.0, 2.0, 3.0, 4.0], 0xf),
            ([20.0, 2.0, 30.0, 40.0], 0),
            ([20.0, 2.0, 3.0, 40.0 + case.word(0) as f32 * 0.25], 0xf),
        ][0];
            put(e, starts, values);
args![starts, mask, ends].to_vec()
}).run().assert_same();
    }
}
mod hkpmoppearlyexitobbvirtualmachine_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppearlyexitobbvirtualmachine_scene;
    const LICENSE_CHECK: u32 = 0x00df_22f0;

    struct Rig<'a> {
        e: &'a mut Engine,
        this: u32,
        _query: u32,
        _code: u32,
    }

    #[test]
    fn the_obb_query_answers_its_result_pointer() {
        Diff::new(entry!(0x00e6_47e0, hkpmoppearlyexitobbvirtualmachine_scene::the_obb_query_answers_its_result_pointer(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let code: &[u8] = &[];

        e.map(0x0100_0000, 0x0030_0000);
        let this = e.mem.alloc(0x80);
        let query = e.mem.alloc(0x48);
        let at = e.mem.alloc(0x100);
        e.mem.write(at, code);
        let r = Rig { e, this,
            _query: query,
            _code: at,
        };

        r.e.register_double(LICENSE_CHECK, |_, _| Ret::default());
        let result = r.e.mem.alloc(4);
        r.e.mem.set_u8(result, 9+case.word(0) as u8);

args![r.this, result, 0u32, 0u32, 0u32, 0u32].to_vec()
}).run().assert_same();
    }
}
mod hkpmoppmodifyvirtualmachine_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppmodifyvirtualmachine_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ERROR_REPORTER: u32 = 0x0126_8360;

    const ERR_STREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const LICENSE_FLAG: u32 = 0x0126_efbc;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;

    const HIT_DOUBLE: u32 = 0x0900_0010;

    type Hit = (u32, u32, Vec<u32>);

    const RANGE_DOUBLE: u32 = 0x0900_0020;

    struct Rig<'a> {
        e: &'a mut Engine,
        _hits: Rc<RefCell<Vec<Hit>>>,
        _ranges: Rc<RefCell<Vec<u32>>>,
        this: u32,
        state: u32,
        code: u32,
        out: u32,
    }

    fn aabb_setup(r: &mut Rig, first_code_bytes: &[u8]) -> (u32, u32) {
        let mopp = r.e.mem.u32(r.this + 0x30);
        for (i, origin) in [10.0f32, 20.0, 30.0].into_iter().enumerate() {
            r.e.mem.set_f32(mopp + 0x10 + 4 * i as u32, origin);
        }
        r.e.mem.set_f32(mopp + 0x1c, 2.0);
        r.e.mem.write(r.code, first_code_bytes);
        let aabb = r.e.mem.alloc(0x20);
        for (i, value) in [8.5f32, 21.25, 30.5, 0.0, 12.25, 22.75, 33.25]
            .into_iter()
            .enumerate()
        {
            r.e.mem.set_f32(aabb + 4 * i as u32, value);
        }
        (mopp, aabb)
    }

    #[test]
    fn hkp_mopp_modify_virtual_machine_query_modication_points_recursive() {
        Diff::new(entry!(0x00e6_6950, hkpmoppmodifyvirtualmachine_scene::hkp_mopp_modify_virtual_machine_query_modication_points_recursive(Ptr, Ptr, Ptr, Ptr, i32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u8(LICENSE_FLAG, 1);
        let hits: Rc<RefCell<Vec<Hit>>> = Rc::new(RefCell::new(Vec::new()));
        let ranges = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&hits);
        e.register_double(HIT_DOUBLE, move |e, a| {
            let record = (0..16).map(|i| e.mem.u32(a[3] - 0x34 + 4 * i)).collect();
            sink.borrow_mut().push((a[2], a[3], record));
            e.mem.set_u8(a[1], u8::from(a[2] & 1 != 0));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&ranges);
        e.register_double(RANGE_DOUBLE, move |_, a| {
            sink.borrow_mut().push(a[1]);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, HIT_DOUBLE);
        e.mem.set_u32(vtable + 8, RANGE_DOUBLE);
        let collector = e.mem.alloc(0x10);
        e.mem.set_u32(collector, vtable);
        let code = e.mem.alloc(0x1000);
        let mopp = e.mem.alloc(0x40);
        e.mem.set_u32(mopp + 0x20, code);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x30, mopp);
        e.mem.set_u32(this + 0x44, collector);
        e.mem.set_u32(this + 0x48, 0xffff_ffff);
        let state = e.mem.alloc(0x40);
        let out = e.mem.alloc(4);
        let r = Rig { e, _hits: hits,
            _ranges: ranges,
            this,
            state,
            code,
            out,
        };
        r.e.mem.write(r.code, &[0x08]);
        let code = r.code;
        let log: crate::Observations<(u32, Vec<u32>)> = Rc::new(RefCell::new(Vec::new()));
        for address in [ERR_STREAM_CONSTRUCT, OSTREAM_WRITE_TEXT, OSTREAM_DESTRUCT] {
            let sink = Rc::clone(&log);
            r.e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let sink = Rc::clone(&log);
        r.e.register_double(0x0900_000c, move |e, a| {
            sink.borrow_mut().push((0x0900_000c, a.to_vec()));

            e.mem.set_u8(code, 0x00);
            Ret {
                eax: 0u32,
                ..Ret::default()
            }
        });
        let vtable = r.e.mem.alloc(0x20);
        r.e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        let reporter = r.e.mem.alloc(0x10);
        r.e.mem.set_u32(reporter, vtable);
        r.e.set_global(ERROR_REPORTER, reporter);
        r.e.mem.set_u8(r.this + 0x40, 3-case.word(0) as u8);
        let (t, o, s, c) = (r.this, r.out, r.state, r.code);
args![t, o, s, c, 0i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_modify_virtual_machine_query_aabb() {
        Diff::new(entry!(
            0x00e6_7230,
            hkpmoppmodifyvirtualmachine_scene::hkp_mopp_modify_virtual_machine_query_aabb(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u8(LICENSE_FLAG, 1);
            let hits: Rc<RefCell<Vec<Hit>>> = Rc::new(RefCell::new(Vec::new()));
            let ranges = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&hits);
            e.register_double(HIT_DOUBLE, move |e, a| {
                let record = (0..16).map(|i| e.mem.u32(a[3] - 0x34 + 4 * i)).collect();
                sink.borrow_mut().push((a[2], a[3], record));
                e.mem.set_u8(a[1], u8::from(a[2] & 1 != 0));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&ranges);
            e.register_double(RANGE_DOUBLE, move |_, a| {
                sink.borrow_mut().push(a[1]);
                Ret::default()
            });
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, HIT_DOUBLE);
            e.mem.set_u32(vtable + 8, RANGE_DOUBLE);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, vtable);
            let code = e.mem.alloc(0x1000);
            let mopp = e.mem.alloc(0x40);
            e.mem.set_u32(mopp + 0x20, code);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x30, mopp);
            e.mem.set_u32(this + 0x44, collector);
            e.mem.set_u32(this + 0x48, 0xffff_ffff);
            let state = e.mem.alloc(0x40);
            let out = e.mem.alloc(4);
            let mut r = Rig {
                e,
                _hits: hits,
                _ranges: ranges,
                this,
                state,
                code,
                out,
            };

            let (mopp, aabb) = aabb_setup(&mut r, &[0x31 + case.word(0) as u8]);
            let t = r.this;
            let collector = r.e.mem.u32(t + 0x44);

            args![t, mopp, aabb, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppspherevirtualmachine_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppspherevirtualmachine_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const LICENSE_FLAG: u32 = 0x0126_efbb;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    struct Rig<'a> {
        e: &'a mut Engine,
        _log: Log,
        this: u32,
        state: u32,
        code: u32,
        array: u32,
    }

    #[test]
    fn hkp_mopp_sphere_virtual_machine_query_sphere_on_tree() {
        Diff::new(entry!(
            0x00e6_4870,
            hkpmoppspherevirtualmachine_scene::hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(
                Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u8(LICENSE_FLAG, 1);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, 0xa110c);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let capacity = e.mem.u32(a[1] + 8);
                e.mem.set_u32(a[1] + 8, capacity + 4);
                Ret::default()
            });
            let code = e.mem.alloc(0x400);
            let array = e.mem.alloc(0x10);
            let data = e.mem.alloc(0x400);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 4);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this, array);
            let state = e.mem.alloc(0x40);
            let r = Rig {
                e,
                _log: log,
                this,
                state,
                code,
                array,
            };
            r.e.mem.set_u32(r.array + 4, 4);
            r.e.mem.write(r.code, &[0x31 + case.word(0) as u8]);
            let (t, s, c) = (r.this, r.state, r.code);
            args![t, s, c].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppdefaultsplitter_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppdefaultsplitter_sdk;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_mopp_default_splitter_release_node() {
        Diff::new(entry!(
            0x00e0_a070,
            hkpmoppdefaultsplitter_sdk::hkp_mopp_default_splitter_release_node(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            let _plain = e.mem.alloc(0x80);
            let leaf = e.mem.alloc(0x80);
            e.mem.set_u8(leaf + 4, 1 + case.word(0) as u8);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmopplongrayvirtualmachine_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmopplongrayvirtualmachine_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUERY_RAY_ON_TREE: u32 = 0x00dd_1f30;

    fn rig(e: &mut Engine, opcode: u8) -> (u32, u32, u32, Seen) {
        let this = e.mem.alloc(0x80);
        let tree = e.mem.alloc(0x40);
        let code = e.mem.alloc(8);
        e.mem.set_u8(code, opcode);
        e.mem.set_u32(tree + 0x20, code);
        e.mem.set_f32(tree + 0x1c, 4.0);
        for i in 0..4u32 {
            e.mem.set_f32(tree + 0x10 + 4 * i, 1.0 + i as f32);
        }
        let ray = e.mem.alloc(0x30);
        for i in 0..8u32 {
            e.mem.set_f32(ray + 4 * i, 3.0 + i as f32);
        }
        e.mem.set_u32(ray + 0x20, 0xaaaa);
        e.mem.set_u32(ray + 0x24, 0xbbbb);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(QUERY_RAY_ON_TREE, move |e, a| {
            let mut words = vec![a[0], a[2], a[4]];
            words.extend((0..8).map(|i| e.mem.u32(a[1] + 4 * i)));
            let segment: Vec<f32> = (0..8).map(|i| e.mem.f32(a[3] + 4 * i)).collect();
            let scale = e.mem.f32(a[1] + 0x14);
            e.mem.set_u8(a[0] + 0x50, 7);
            log.borrow_mut().push((words, segment, scale));
            Ret::default()
        });
        (this, tree, ray, seen)
    }

    type Seen = Rc<RefCell<Vec<(Vec<u32>, Vec<f32>, f32)>>>;

    #[test]
    fn long_ray_query_fills_the_machine_and_reports_the_hit() {
        Diff::new(entry!(0x00dd_2df0, hkpmopplongrayvirtualmachine_sdk::long_ray_query_fills_the_machine_and_reports_the_hit(Ptr, Ptr, u32, Ptr, Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (this, tree, ray, _seen) = rig(e, 0x0d);
        let out = e.mem.alloc(4);
        let extra = 0x5555u32;
args![this, out, 0x77u32+case.word(0), tree, ray, extra].to_vec()
})
.run().assert_same();
    }
}
mod hkpmoppraybundlevirtualmachine_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_sdk;
    use engine_typed::havok::HAVOK;
    const ALL_BITS: u32 = 0x010c_e1c0;

    const FLOAT_16: u32 = 0x0101_e57c;

    const FLOAT_2: u32 = 0x0101_62c0;

    const FLOAT_255: u32 = 0x0102_3cd8;

    const FLOAT_4: u32 = 0x0101_e570;

    const FLOAT_510: u32 = 0x010d_7ba0;

    const FLOAT_8: u32 = 0x0102_918c;

    const INIT_FLAG: u32 = 0x0126_9cbe;

    const ONES: u32 = 0x010c_7170;

    const ONE_FLOAT: u32 = 0x0101_2068;

    const RAY_LANE_MASKS: u32 = 0x010c_92e0;

    const SCALE_DOUBLE: u32 = 0x010d_5198;

    const SIGN_BITS: u32 = 0x010c_44d0;

    fn splat(word: u32) -> Lanes {
        [word; 4]
    }

    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }

    type Lanes = [u32; 4];

    #[test]
    fn copies_of_the_state_and_the_block() {
        Diff::new(entry!(
            0x00dd_4a50,
            hkpmoppraybundlevirtualmachine_sdk::copies_of_the_state_and_the_block(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (address, value) in [
                (ONE_FLOAT, 1.0),
                (FLOAT_255, 255.0),
                (FLOAT_510, 510.0),
                (FLOAT_2, 2.0),
                (FLOAT_4, 4.0),
                (FLOAT_8, 8.0),
                (FLOAT_16, 16.0),
            ] {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
            st(e, ALL_BITS, splat(u32::MAX));
            st(e, ONES, splat(1.0f32.to_bits()));
            st(e, SIGN_BITS, splat(0x8000_0000));
            for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
            }
            e.mem.set_u8(INIT_FLAG, 1);

            let (source, dest) = (0x0100_2000, 0x0100_2100);
            for i in 0..0x70 {
                e.mem.set_u8(source + i, i as u8 + 1 + case.word(0) as u8);
            }
            args![dest, source].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmotion_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmotion_sdk;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_motion_get_mass() {
        Diff::new(entry!(0x00c8_6430, hkpmotion_sdk::hkp_motion_get_mass(Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let motion = e.mem.alloc(0x130);
                e.mem
                    .set_f32(motion + 0xcc, 4.0 + case.word(0) as f32 * 0.25);
                args![motion].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_motion_apply_linear_impulse() {
        Diff::new(entry!(
            0x00c8_64f0,
            hkpmotion_sdk::hkp_motion_apply_linear_impulse(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let motion = e.mem.alloc(0x130);
            let impulse = e.mem.alloc(0x10);
            e.mem.set_f32(motion + 0xcc, 0.5);
            for (lane, value) in [2.0f32, -4.0, 6.0, 8.0].into_iter().enumerate() {
                e.mem.set_f32(impulse + 4 * lane as u32, value);
                e.mem.set_f32(
                    motion + 0xd0 + 4 * lane as u32,
                    1.0 + case.word(0) as f32 * 0.25,
                );
            }
            args![motion, impulse].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmotorbuildjacobian_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmotorbuildjacobian_sdk;
    use engine_typed::havok::HAVOK;
    const EPSILON: u32 = 0x010c_9300;

    fn input_of(e: &mut Engine, values: [f32; 6], block: [f32; 3]) -> u32 {
        let input = e.mem.alloc(0x20);
        set_floats(e, input, &values);
        let info = e.mem.alloc(0x20);
        e.mem.set_f32(info, block[0]);
        e.mem.set_f32(info + 0xc, block[1]);
        e.mem.set_f32(info + 0x10, block[2]);
        e.mem.set_u32(input + 4, info);
        input
    }

    fn motor_of(e: &mut Engine, kind: u8, floats: [f32; 5], flag: u8) -> u32 {
        let motor = e.mem.alloc(0x40);
        e.mem.set_u8(motor + 8, kind);
        set_floats(e, motor + 0xc, &floats[..4]);
        e.mem.set_f32(motor + 0x20, floats[4]);
        if flag != 0 {
            e.mem.set_u8(motor + 0x1c, flag);
        }
        motor
    }

    fn set_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }

    #[test]
    fn hk_calc_motor_data() {
        Diff::new(entry!(
            0x00dc_fff0,
            hkpmotorbuildjacobian_sdk::hk_calc_motor_data(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .control_words(crate::HAVOK_WORDS)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            e.map(0x010c_9000, 0x1000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));

            let motor = motor_of(e, 1, [0.0, 0.5, 2.0, 0.25, 2.0], 0);
            e.mem.set_f32(motor + 0x1c, 0.25);

            let input = input_of(
                e,
                [0.0, 0.0, 0.0, 1.0, 3.0, 8.0],
                [0.0, 2.0, 10.0 + case.word(0) as f32 * 0.25],
            );
            let (motor, input) = match case.word(0) {
                2 => (
                    motor_of(e, 2, [0.37, 0.91, 0.15, 0.31, 0.0], 1),
                    input_of(e, [0.0, 0.0, 0.0, 0.0, 1.0, 16_777_216.0], [0.0, 0.0, 3.0]),
                ),
                3 => (
                    motor_of(e, 3, [0.37, 0.91, 0.15, 0.31, 0.0], 0),
                    input_of(e, [1.31, 0.0, 0.0, 0.0, 0.37, 0.91], [0.79, 0.0, 0.0]),
                ),
                4 => (motor_of(e, 2, [0.37, 0.91, 0.15, 0.31, 0.0], 0), input),
                5 => {
                    e.mem.set_f32(motor + 0x1c, 0.19);
                    e.mem.set_f32(motor + 0x20, 0.13);
                    (
                        motor,
                        input_of(e, [0.0, 0.0, 0.0, 0.41, 0.67, 1.23], [0.0, 0.71, 1.17]),
                    )
                }
                _ => (motor, input),
            };
            let output = e.mem.alloc(0x20);
            args![motor, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk1d_linear_velocity_motor_commit_jacobian() {
        Diff::new(entry!(
            0x00dd_03c0,
            hkpmotorbuildjacobian_sdk::hk1d_linear_velocity_motor_commit_jacobian(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010c_9000, 0x1000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));

            let block = e.mem.alloc(0x20);
            set_floats(e, block, &[2.0, 3.0, 5.0, 7.0, 11.0, 13.0]);
            let state = e.mem.alloc(0x10);
            set_floats(e, state, &[0.0, 0.5, 4.0]);
            let begin = e.mem.alloc(0x20);
            let record = e.mem.alloc(0x60);
            e.mem.set_f32(record, 1.0 + case.word(0) as f32 * 0.25);
            let cursor = e.mem.alloc(4);
            e.mem.set_u32(cursor, record);
            args![block, state, begin, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppshapemediator_shape_bounds {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppshapemediator_shape_bounds;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_mopp_shape_mediator_project_primitives() {
        Diff::new(entry!(
            0x00dd_52d0,
            hkpmoppshapemediator_shape_bounds::hkp_mopp_shape_mediator_project_primitives(
                Ptr, Ptr, u32, Ptr, i32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let mediator = e.mem.alloc(32);
            let items = e.mem.alloc(60);
            let table = e.mem.alloc(32);
            let container = e.mem.alloc(8);
            e.mem.set_u32(container, table);
            e.mem.set_u32(mediator + 8, container);
            e.mem.set_u32(mediator + 12, 3);
            let low = e.mem.alloc(4);
            let high = e.mem.alloc(4);
            e.map(0x0100_0000, 0x0030_0000);
            let direction = e.mem.alloc(16);
            e.mem.set_f32(direction, 1.0);
            let shape = e.mem.alloc(8);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(shape, vt);
            e.mem.set_u32(vt + 12, 0x0300_0024);
            e.mem.set_u32(table + 20, 0x0300_0020);
            e.mem.set_u32(items + 20, 1);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.register_double(0x0300_0020, move |_, a| {
                if a[1] == 0 { shape } else { 0u32 }.into_ret()
            });
            let variation = case.word(0);
            e.register_double(0x0300_0024, move |e, a| {
                (2.0 * e.mem.f32(a[1]) + 3.0 + variation as f32 * 0.25).into_ret()
            });
            args![mediator, direction, 0u32, items, 2i32, low, high].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mopp_shape_mediator_find_extents() {
        Diff::new(entry!(
            0x00dd_5440,
            hkpmoppshapemediator_shape_bounds::hkp_mopp_shape_mediator_find_extents(
                Ptr, Ptr, u32, Ptr, i32, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let mediator = e.mem.alloc(32);
            let items = e.mem.alloc(60);
            let table = e.mem.alloc(32);
            let container = e.mem.alloc(8);
            e.mem.set_u32(container, table);
            e.mem.set_u32(mediator + 8, container);
            e.mem.set_u32(mediator + 12, 3);
            let low = e.mem.alloc(4);
            let high = e.mem.alloc(4);
            e.map(0x0100_0000, 0x0030_0000);
            let direction = e.mem.alloc(16);
            e.mem.set_f32(direction, 1.0);
            let shape = e.mem.alloc(8);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(shape, vt);
            e.mem.set_u32(vt + 12, 0x0300_0024);
            e.mem.set_u32(table + 20, 0x0300_0020);
            e.mem.set_u32(items + 20, 1);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
            }
            e.register_double(0x0300_0020, move |_, a| {
                if a[1] == 0 { shape } else { 0u32 }.into_ret()
            });
            let variation = case.word(0);
            e.register_double(0x0300_0024, move |e, a| {
                (2.0 * e.mem.f32(a[1]) + 3.0 + variation as f32 * 0.25).into_ret()
            });
            args![mediator, direction, 0u32, items, 2i32, low, high].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppraybundlevirtualmachine_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_state;
    use engine_typed::havok::HAVOK;
    const ALL_BITS: u32 = 0x010c_e1c0;

    const FLOAT_16: u32 = 0x0101_e57c;

    const FLOAT_2: u32 = 0x0101_62c0;

    const FLOAT_255: u32 = 0x0102_3cd8;

    const FLOAT_4: u32 = 0x0101_e570;

    const FLOAT_510: u32 = 0x010d_7ba0;

    const FLOAT_8: u32 = 0x0102_918c;

    const INIT_FLAG: u32 = 0x0126_9cbe;

    const ONES: u32 = 0x010c_7170;

    const ONE_FLOAT: u32 = 0x0101_2068;

    const RAY_LANE_MASKS: u32 = 0x010c_92e0;

    const SCALE_DOUBLE: u32 = 0x010d_5198;

    const SIGN_BITS: u32 = 0x010c_44d0;

    fn splat(word: u32) -> Lanes {
        [word; 4]
    }

    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }

    type Lanes = [u32; 4];

    #[test]
    fn copies_of_the_state_and_the_block() {
        Diff::new(entry!(
            0x00dd_4a90,
            hkpmoppraybundlevirtualmachine_state::copies_of_the_state_and_the_block(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (address, value) in [
                (ONE_FLOAT, 1.0),
                (FLOAT_255, 255.0),
                (FLOAT_510, 510.0),
                (FLOAT_2, 2.0),
                (FLOAT_4, 4.0),
                (FLOAT_8, 8.0),
                (FLOAT_16, 16.0),
            ] {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
            st(e, ALL_BITS, splat(u32::MAX));
            st(e, ONES, splat(1.0f32.to_bits()));
            st(e, SIGN_BITS, splat(0x8000_0000));
            for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
            }
            e.mem.set_u8(INIT_FLAG, 1);

            let (source, dest) = (0x0100_2000, 0x0100_2100);
            for i in 0..0x70 {
                e.mem.set_u8(source + i, i as u8 + 1 + case.word(0) as u8);
            }
            e.call(0x00dd_4a50, &args![dest, source]);
            for i in 0..0x38 {
                let expected = if (0x14..0x20).contains(&i) {
                    0
                } else {
                    i as u8 + 1 + case.word(0) as u8
                };
                assert_eq!(e.mem.u8(dest + i), expected, "state byte {i:#x}");
            }
            let block_dest = 0x0100_2200;
            args![block_dest, source].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppraybundlevirtualmachine_sweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_sweep;
    use engine_typed::havok::mopp_compilation::HkpMoppRayBundleVirtualMachine;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALL_BITS: u32 = 0x010c_e1c0;

    const FLOAT_16: u32 = 0x0101_e57c;

    const FLOAT_2: u32 = 0x0101_62c0;

    const FLOAT_255: u32 = 0x0102_3cd8;

    const FLOAT_4: u32 = 0x0101_e570;

    const FLOAT_510: u32 = 0x010d_7ba0;

    const FLOAT_8: u32 = 0x0102_918c;

    const INIT_FLAG: u32 = 0x0126_9cbe;

    const ONES: u32 = 0x010c_7170;

    const ONE_FLOAT: u32 = 0x0101_2068;

    const RAY_LANE_MASKS: u32 = 0x010c_92e0;

    const SCALE_DOUBLE: u32 = 0x010d_5198;

    const SIGN_BITS: u32 = 0x010c_44d0;

    fn splat(word: u32) -> Lanes {
        [word; 4]
    }

    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }

    type Lanes = [u32; 4];

    fn put(e: &mut Engine, address: u32, v: [f32; 4]) {
        for (i, x) in v.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *x);
        }
    }

    #[test]
    fn query_ray_bundle() {
        Diff::new(entry!(
            0x00dd_4870,
            hkpmoppraybundlevirtualmachine_sweep::query_ray_bundle(
                Ptr<HkpMoppRayBundleVirtualMachine>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (address, value) in [
                (ONE_FLOAT, 1.0),
                (FLOAT_255, 255.0),
                (FLOAT_510, 510.0),
                (FLOAT_2, 2.0),
                (FLOAT_4, 4.0),
                (FLOAT_8, 8.0),
                (FLOAT_16, 16.0),
            ] {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
            st(e, ALL_BITS, splat(u32::MAX));
            st(e, ONES, splat(1.0f32.to_bits()));
            st(e, SIGN_BITS, splat(0x8000_0000));
            for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
            }
            e.mem.set_u8(INIT_FLAG, 1);

            let this = e.mem.alloc(0xe0);
            let (result, container, info, rays, output, mask) = (
                e.mem.alloc(0x10),
                e.mem.alloc(0x10),
                e.mem.alloc(0x40),
                e.mem.alloc(0x70),
                e.mem.alloc(0x140),
                e.mem.alloc(0x10),
            );
            let code = e.mem.alloc(0x10);
            e.mem.set_u8(code, 0x0d);
            e.mem.set_u32(info + 0x20, code);
            put(
                e,
                info + 0x10,
                [1.0, 2.0, 3.0, 2.0 + case.word(0) as f32 * 0.25],
            );
            for vector in 0..6 {
                put(e, rays + 0x10 * vector, [10.0 + vector as f32; 4]);
            }
            st(e, mask, [u32::MAX, 0, u32::MAX, 0]);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00dd_3210, move |e, a| {
                let block = a[3];
                let words: Vec<u32> = (0..28).map(|i| e.mem.u32(block + 4 * i)).collect();
                let state: Vec<u32> = (0..14).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                log.borrow_mut().push((a.to_vec(), words, state));

                let this = a[0];
                e.mem.set_u32(this + 0xa4, u32::MAX);
                Ret::default()
            });
            args![
                Ptr::<()>::new(this),
                Ptr::<()>::new(result),
                Ptr::<()>::new(container),
                Ptr::<()>::new(info),
                Ptr::<()>::new(rays),
                Ptr::<()>::new(output),
                Ptr::<()>::new(mask)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppearlyexitobbvirtualmachine_tree_queries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppearlyexitobbvirtualmachine_tree_queries;
    use engine_typed::havok::HAVOK;
    #[test]
    fn stop_at_first_leaf() {
        Diff::new(entry!(
            0x00e6_3f10,
            hkpmoppearlyexitobbvirtualmachine_tree_queries::stop_at_first_leaf(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let machine = e.mem.alloc(128);
            let state = e.mem.alloc(128);
            let code = e.mem.alloc(0x400);
            e.mem
                .write(code, &[5u8, 2, 0xff, 0xff, 0x31 + case.word(0) as u8]);
            args![machine, state, code].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmopplongrayvirtualmachine_tree_queries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmopplongrayvirtualmachine_tree_queries;
    #[test]
    fn hkp_mopp_long_ray_virtual_machine_query_ray_on_tree() {
        Diff::new(entry!(0x00dd_1f30, hkpmopplongrayvirtualmachine_tree_queries::hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(Ptr, Ptr, u32, Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let machine = e.mem.alloc(128);
                let state = e.mem.alloc(128);
                let code = e.mem.alloc(0x400);
                e.mem.write(code, &[5u8, 2, 0xff, 0xff, 0x31]);
                e.mem.set_u8(0x0126_9cbd, 1);
                e.mem.write(code, &[1u8, 2, 3, 4, 0]);
                let segment = e.mem.alloc(64);
                e.mem.set_f32(segment, 3.0);
                e.mem.set_f32(segment + 16, 4.0 + case.word(0) as f32 * 0.25);
                e.register_double(0x00dd_1f00, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![machine, state, code, segment, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    /// A split on x + y + z (0x19, planes 33 and 30) of a segment that starts on the low plane: at
    /// 24 bits the FADDs at 00dd213b and 00dd213d give 30 and both children are asked for, the
    /// second first. At 53 bits the start lies below the plane.
    #[test]
    fn a_three_axis_split_rounds_each_sum() {
        use std::cell::RefCell;
        use std::rc::Rc;
        const VTABLE: u32 = 0x0f3a_0000;
        const GET_CHILD: u32 = 0x0f3a_1000;
        const CAST: u32 = 0x0f3a_1004;
        let typed: fn(&mut Engine, [u32; 4]) = |e, [this, state, code, segment]| {
            hkpmopplongrayvirtualmachine_tree_queries::hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(
                e, Ptr::new(this), Ptr::new(state), code, Ptr::new(segment), 0,
            )
        };
        let translated: fn(&mut Engine, [u32; 4]) = |e, [this, state, code, segment]| {
            e.call(0x00dd_1f30, &args![this, state, code, segment, 0u32]);
        };
        for (word, asked) in [(0x007f, vec![8, 7]), (0x027f, vec![7])] {
            for query in [typed, translated] {
                let mut e = Engine::new_untyped_for_test();
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u8(0x0126_9cbd, 1);
                e.mem.set_f64(0x0101_2070, 1.0);
                for lane in 0..4 {
                    e.mem.set_f32(0x010e_c7f0 + 4 * lane, 1.0);
                }
                // The container and its child: slot +0x14 gives the child, +0x24 casts at it.
                e.put_vtable(VTABLE, &[0, 0, 0, 0, 0, GET_CHILD, 0, 0, CAST, CAST]);
                let container = e.mem.alloc(8);
                e.mem.set_u32(container, VTABLE);
                let keys = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&keys);
                e.register_double(GET_CHILD, move |_, a| {
                    log.borrow_mut().push(a[1]);
                    container.into_ret()
                });
                e.register(CAST, |_, _| Ret::default());
                let (this, state) = (e.mem.alloc(0x80), e.mem.alloc(0x40));
                let (collector, parent) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
                e.mem.set_f32(collector + 4, 1.0);
                e.mem.set_f32(collector + 8, 1.0);
                e.mem.set_f32(this + 0x54, 1.0);
                e.mem.set_u32(this + 0x5c, collector);
                e.mem.set_u32(this + 0x60, parent);
                e.mem.set_u32(this + 0x64, container);
                e.mem.set_f32(state + 0x14, 1.0);
                e.mem.set_u32(state + 0x18, 7);
                let code = e.mem.alloc(0x10);
                e.mem.write(code, &[0x19u8, 11, 10, 1, 0x30, 0x31]);
                let segment = e.mem.alloc(0x20);
                for (i, v) in (0..).zip([0.3f32, 8.4, 21.3, 0.0, 0.3, 8.4, 20.3, 0.0]) {
                    e.mem.set_f32(segment + 4 * i, v);
                }
                engine_core::units::crt::set_x87_control_word(&mut e, word);
                query(&mut e, [this, state, code, segment]);
                engine_core::units::crt::set_x87_control_word(&mut e, 0x027f);
                assert_eq!(*keys.borrow(), asked, "{word:04x}");
            }
        }
    }

    /// The commands 0x26 to 0x28 (an axis, its low and high bound in bytes) cut the segment, or end the search when it
    /// lies beside them.
    #[test]
    fn a_segment_is_cut_at_the_bounds() {
        use engine_core::typed::diff::{Input, ROUNDING_BY_THREAD};
        Diff::new(entry!(0x00dd_1f30, hkpmopplongrayvirtualmachine_tree_queries::hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(Ptr, Ptr, u32, Ptr, u32)))
            .allow_nan_payloads()
            .control_words(&ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0x26, 0x27, 0x28]), Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u8(0x0126_9cbd, 1);
                let code = e.mem.alloc(0x400);
                e.mem.write(code, &[case.word(0) as u8, 5, 9, 0]);
                let segment = e.mem.alloc(64);
                // Through both bounds, back through both, through the high one, before the low one, past the high one.
                let (start, end) = [
                    (3.3f32, 11.7f32),
                    (11.7, 3.3),
                    (6.1, 11.7),
                    (1.1, 2.3),
                    (12.9, 10.1),
                ][case.word(1) as usize];
                for axis in 0..4 {
                    let here = axis == case.word(0) - 0x26;
                    let k = axis as f32;
                    e.mem.set_f32(segment + 4 * axis, if here { start } else { 0.7 + k });
                    e.mem.set_f32(segment + 0x10 + 4 * axis, if here { end } else { 7.1 - 1.3 * k });
                }
                let (machine, state) = (e.mem.alloc(128), e.mem.alloc(128));
                args![machine, state, code, segment, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpmoppobbvirtualmachine_tree_queries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppobbvirtualmachine_tree_queries;
    #[test]
    fn hkp_mopp_obb_virtual_machine_query_aabb_on_tree() {
        Diff::new(entry!(
            0x00dd_1400,
            hkpmoppobbvirtualmachine_tree_queries::hkp_mopp_obb_virtual_machine_query_aabb_on_tree(
                Ptr, Ptr, Ptr, i32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let machine = e.mem.alloc(128);
            let state = e.mem.alloc(128);
            let code = e.mem.alloc(0x400);
            e.mem.write(code, &[5u8, 2, 0xff, 0xff, 0x31]);
            e.mem.set_u8(0x0126_9cbc, 1);
            let router = e.mem.alloc(32);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            let tree = e.mem.alloc(64);
            e.mem.set_u32(tree + 32, code);
            let array = e.mem.alloc(16);
            let data = e.mem.alloc(64);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 4 - case.word(0));
            e.mem.set_u32(machine, array);
            e.mem.set_u32(machine + 48, tree);
            e.mem.set_u32(machine + 52, u32::MAX);
            args![machine, state, code, 0i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmoppraybundlevirtualmachine_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_vector;
    use engine_typed::havok::HAVOK;
    const ALL_BITS: u32 = 0x010c_e1c0;

    const FLOAT_16: u32 = 0x0101_e57c;

    const FLOAT_2: u32 = 0x0101_62c0;

    const FLOAT_255: u32 = 0x0102_3cd8;

    const FLOAT_4: u32 = 0x0101_e570;

    const FLOAT_510: u32 = 0x010d_7ba0;

    const FLOAT_8: u32 = 0x0102_918c;

    const INIT_FLAG: u32 = 0x0126_9cbe;

    const ONES: u32 = 0x010c_7170;

    const ONE_FLOAT: u32 = 0x0101_2068;

    const RAY_LANE_MASKS: u32 = 0x010c_92e0;

    const SCALE_DOUBLE: u32 = 0x010d_5198;

    const SIGN_BITS: u32 = 0x010c_44d0;

    fn splat(word: u32) -> Lanes {
        [word; 4]
    }

    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }

    type Lanes = [u32; 4];

    fn put(e: &mut Engine, address: u32, v: [f32; 4]) {
        for (i, x) in v.iter().enumerate() {
            e.mem.set_f32(address + 4 * i as u32, *x);
        }
    }

    #[test]
    fn reciprocal_pair_gives_the_fractions() {
        Diff::new(entry!(
            0x00dd_2fd0,
            hkpmoppraybundlevirtualmachine_vector::reciprocal_pair_gives_the_fractions(
                u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (address, value) in [
                (ONE_FLOAT, 1.0),
                (FLOAT_255, 255.0),
                (FLOAT_510, 510.0),
                (FLOAT_2, 2.0),
                (FLOAT_4, 4.0),
                (FLOAT_8, 8.0),
                (FLOAT_16, 16.0),
            ] {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
            st(e, ALL_BITS, splat(u32::MAX));
            st(e, ONES, splat(1.0f32.to_bits()));
            st(e, SIGN_BITS, splat(0x8000_0000));
            for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
            }
            e.mem.set_u8(INIT_FLAG, 1);

            let (a, b, out, result) = (0x0100_1000, 0x0100_1010, 0x0100_1020, 0x0100_1030);
            put(e, a, [1.0, 2.0, 3.0, 4.0]);
            put(e, b, [3.0, 6.0, 9.0, 12.0 + case.word(0) as f32 * 0.25]);
            args![a, out, b, result].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpmotorbuildjacobian_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmotorbuildjacobian_vector;
    use engine_typed::havok::HAVOK;
    const EPSILON: u32 = 0x010c_9300;

    fn body_of(e: &mut Engine, weight: [f32; 4], position: [f32; 4], rows: [f32; 3]) -> u32 {
        let body = e.mem.alloc(0x80);
        set_floats(e, body + 0x30, &weight);
        set_floats(e, body + 0x40, &position);
        for (index, scale) in rows.into_iter().enumerate() {
            e.mem
                .set_f32(body + 0x50 + 0x10 * index as u32 + 4 * index as u32, scale);
        }
        body
    }

    fn set_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }

    #[test]
    fn hk1d_linear_velocity_motor_begin_jacobian() {
        Diff::new(entry!(
            0x00dd_0260,
            hkpmotorbuildjacobian_vector::hk1d_linear_velocity_motor_begin_jacobian(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010c_9000, 0x1000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));

            let body_a = body_of(e, [1.0, 2.0, 3.0, 10.0], [0.0; 4], [1.0, 2.0, 3.0]);
            let body_b = body_of(
                e,
                [4.0, 5.0, 6.0, 20.0],
                [1.0, -1.0, 0.0, 0.0],
                [4.0, 5.0, 6.0],
            );
            let info = e.mem.alloc(0x40);
            e.mem.set_u32(info + 0x30, body_a);
            e.mem.set_u32(info + 0x34, body_b);
            let direction = e.mem.alloc(0x10);
            set_floats(e, direction, &[0.0, 0.0, 1.0, 0.0]);
            let point = e.mem.alloc(0x10);
            set_floats(e, point, &[1.0 + case.word(0) as f32 * 0.25, 0.0, 0.0, 0.0]);
            let jacobian = e.mem.alloc(0x30);
            let result = e.mem.alloc(8);
            args![direction, point, info, jacobian, result].to_vec()
        })
        .run()
        .assert_same();
    }
}

#[test]
fn replaced_kdop_halves() {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_compilation::hkpmoppkdopgeometriesvirtualmachine_geometry as kdop;
    let mut translations = Vec::new();
    engine_havok::units::funcs(&mut translations);
    let target = 0x00e6_5140;
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = calls.clone();
    // Give the outer invocation its own address. Both children use the real address.
    Diff::new(entry!(
        0x0ff0_1230,
        kdop::hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(
            Ptr, Ptr, Ptr
        )
    ))
    .translation(translations.iter().find(|row| row.0 == target).unwrap().1)
    .family_with_doubles(&engine_typed::havok::HAVOK)
    .setup(move |e, _| {
        let machine = e.mem.alloc(0x100);
        let state = e.mem.alloc(0x20);
        let code = e.mem.alloc(8);
        e.mem.set_f32(machine + 0x10, 1.0);
        e.mem.set_u32(state + 12, 16);
        e.mem.write(code, &[0x10, 8, 2, 1, 0x30, 0x31]);
        e.register_double(0x00e6_5080, |_, _| Ret::default());
        let count = seen.clone();
        let mut i = 0;
        e.register_double(target, move |e, a| {
            assert_eq!(a, [machine, state, code + 4 + i]);
            assert_eq!(e.mem.f32(machine + 0x48), if i == 0 { 8.0 } else { 0.0 });
            assert_eq!(e.mem.f32(machine + 0x44), if i == 0 { 0.0 } else { 2.0 });
            e.mem.set_u32(machine + 0x30, a[2]);
            count.set(count.get() | (1 << i));
            i += 1;
            Ret::default()
        });
        vec![machine, state, code]
    })
    .run()
    .assert_same();
    assert_eq!(calls.get(), 3);
}

#[test]
fn replaced_ray_splits() {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::mopp_compilation::hkpmopplongrayvirtualmachine_tree_queries as rays;
    let mut translations = Vec::new();
    engine_havok::units::funcs(&mut translations);
    let target = 0x00dd_1f30;
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = calls.clone();
    Diff::new(entry!(
        0x0ff0_1230,
        rays::hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(Ptr, Ptr, u32, Ptr, u32)
    ))
    .translation(translations.iter().find(|row| row.0 == target).unwrap().1)
    .family_with_doubles(&engine_typed::havok::HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, case| {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u8(0x0126_9cbd, 1);
        let machine = e.mem.alloc(0x80);
        let state = e.mem.alloc(0x40);
        let code = e.mem.alloc(0x100);
        let segment = e.mem.alloc(0x20);
        let direction = case.word(0);
        e.mem.set_f32(machine + 0x54, 1.0);
        let (start, end) = if direction == 1 {
            (6.0, 4.0)
        } else {
            (4.0, 6.0)
        };
        e.mem.set_f32(segment, start);
        e.mem.set_f32(segment + 16, end);
        // Both endpoints lie between the planes. The first subtree holds the next split.
        let depth = if direction == 2 { 32 } else { 1 };
        for i in 0..depth {
            e.mem
                .write(code + 4 * i, &[0x10, 8, 2, (4 * (depth - i - 1) + 1) as u8]);
        }
        if direction != 2 {
            let count = seen.clone();
            e.register_double(target, move |e, a| {
                assert_eq!(a, [machine, state, code + 4 + direction, a[3], 7]);
                assert_ne!(a[3], segment);
                assert_eq!(e.mem.f32(a[3]), start);
                assert_eq!(e.mem.f32(a[3] + 16), end);
                e.mem.set_u32(machine + 0x30, a[2]);
                count.set(count.get() | (1 << direction));
                Ret::default()
            });
        }
        vec![machine, state, code, segment, 7]
    })
    .run()
    .assert_same();
    assert_eq!(calls.get(), 3);
}
