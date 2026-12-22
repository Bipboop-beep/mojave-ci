//! Differential fixtures for Havok collision utilities.
#[path = "typed_havok/capsule_constants.rs"]
mod capsule_constants;
use engine as _;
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
fn store_vec(e: &mut engine_core::prelude::Engine, at: u32, v: [f32; 4]) {
    for (i, x) in v.into_iter().enumerate() {
        e.mem.set_f32(at + i as u32 * 4, x);
    }
}
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpcollisioncallbackutil_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcollisioncallbackutil_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const ENTITY_FIRE_ADDED: u32 = 0x00cf_ffb0;

    const ENTITY_FIRE_REMOVED: u32 = 0x00d0_0060;

    const GET_CONTACT_MANAGER: u32 = 0x00d9_2820;

    const WORLD_FIRE_ADDED: u32 = 0x00d0_0d40;

    const WORLD_FIRE_REMOVED: u32 = 0x00d0_0de0;

    type Events = crate::Observations<(u32, u32, Vec<u32>)>;

    const TYPE_DOUBLE: u32 = 0x0900_0020;

    const VCALL_THIS: u32 = 0x7777_0000;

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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn hkp_collision_callback_util_constraint_added_callback() {
        Diff::new(entry!(
            0x00d0_ae80,
            hkpcollisioncallbackutil_agent::hkp_collision_callback_util_constraint_added_callback(
                u32, Ptr
            )
        ))
        .goes_by_address(&[0x00d9_2820])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0xb, 0x10])])
        .setup(|e, case| {
            let kind = case.word(0);

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let world = e.mem.alloc(0x20);
            let entity_a = e.mem.alloc(0x20);
            e.mem.set_u32(entity_a + 8, world);
            let entity_b = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x20, TYPE_DOUBLE);
            log_double(e, &log, TYPE_DOUBLE, kind);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(data, vtable);
            let constraint = e.mem.alloc(0x20);
            e.mem.set_u32(constraint + 0xc, data);
            e.mem.set_u32(constraint + 0x14, entity_a);
            e.mem.set_u32(constraint + 0x18, entity_b);
            log_double(e, &log, GET_CONTACT_MANAGER, 0x3333);
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            for callee in [
                WORLD_FIRE_ADDED,
                ENTITY_FIRE_ADDED,
                WORLD_FIRE_REMOVED,
                ENTITY_FIRE_REMOVED,
            ] {
                let seen = Rc::clone(&events);
                e.register_double(callee, move |e, a| {
                    let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                    seen.borrow_mut().push((callee, a[0], words));
                    Ret::default()
                });
            }
            args![VCALL_THIS, constraint].to_vec()
        })
        .goes_by_address(&[0x00cf_ffb0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_collision_callback_util_constraint_removed_callback() {
        Diff::new(entry!(
            0x00d0_af60,
            hkpcollisioncallbackutil_agent::hkp_collision_callback_util_constraint_removed_callback(
                u32, Ptr
            )
        ))
        .goes_by_address(&[0x00d9_2820])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0xb, 0x10])])
        .setup(|e, case| {
            let kind = case.word(0);

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            monitor(e, 0x100);
            let world = e.mem.alloc(0x20);
            let entity_a = e.mem.alloc(0x20);
            e.mem.set_u32(entity_a + 8, world);
            let entity_b = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x20, TYPE_DOUBLE);
            log_double(e, &log, TYPE_DOUBLE, kind);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(data, vtable);
            let constraint = e.mem.alloc(0x20);
            e.mem.set_u32(constraint + 0xc, data);
            e.mem.set_u32(constraint + 0x14, entity_a);
            e.mem.set_u32(constraint + 0x18, entity_b);
            log_double(e, &log, GET_CONTACT_MANAGER, 0x3333);
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            for callee in [
                WORLD_FIRE_ADDED,
                ENTITY_FIRE_ADDED,
                WORLD_FIRE_REMOVED,
                ENTITY_FIRE_REMOVED,
            ] {
                let seen = Rc::clone(&events);
                e.register_double(callee, move |e, a| {
                    let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                    seen.borrow_mut().push((callee, a[0], words));
                    Ret::default()
                });
            }
            args![VCALL_THIS, constraint].to_vec()
        })
        .goes_by_address(&[0x00d0_0060])
        .run()
        .assert_same();
    }
}
mod hkpcollidecapsuleutil_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcollidecapsuleutil_callback;

    const CLOSEST_LINE_SEG_LINE_SEG: u32 = 0x00d2_2e40;

    const X87_SQRT: u32 = 0x00ec_6040;
    fn capsule(e: &mut Engine, from: [f32; 3], to: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x20);
        let first = vector(e, from);
        let second = vector(e, to);
        for lane in 0..4 {
            let low = e.mem.u32(first + 4 * lane);
            let high = e.mem.u32(second + 4 * lane);
            e.mem.set_u32(at + 4 * lane, low);
            e.mem.set_u32(at + 0x10 + 4 * lane, high);
        }
        Ptr::new(at)
    }

    fn exe_constants(e: &mut Engine) {
        crate::capsule_constants::install(e);
        e.register(X87_SQRT, |_, a| {
            let mut i = 0;
            Ret {
                st0: f64::take(a, &mut i).sqrt(),
                ..Ret::default()
            }
        });
    }

    fn segments(e: &mut Engine, replies: Vec<SegmentReply>) {
        let mut replies = replies.into_iter();
        e.register_double(CLOSEST_LINE_SEG_LINE_SEG, move |e, a| {
            let reply = replies.next().expect("a reply for every call");
            put(e, a[4], reply.point);
            put(e, a[4] + 0x10, reply.difference);
            e.mem.set_f32(a[4] + 0x20, reply.squared);
            Ret {
                eax: reply.status,
                ..Ret::default()
            }
        });
    }

    #[derive(Clone, Copy)]
    struct SegmentReply {
        status: u32,
        point: [f32; 3],
        difference: [f32; 3],
        squared: f32,
    }

    fn put(e: &mut Engine, at: u32, v: [f32; 3]) {
        for (lane, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, c);
        }
        e.mem.set_f32(at + 12, 0.0);
    }

    fn vector(e: &mut Engine, v: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, c);
        }
        at
    }

    fn cache(e: &mut Engine, values: [f32; 5]) -> Ptr {
        let at = e.mem.alloc(0x14);
        for (i, v) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, v);
        }
        Ptr::new(at)
    }

    fn outputs(e: &mut Engine) -> (u32, u32) {
        let out = e.mem.alloc(0x60);
        for word in 0..0x18 {
            e.mem.set_f32(out + 4 * word, 7.0);
        }
        let features = e.mem.alloc(0x18);
        for byte in 0..0x18 {
            e.mem.set_u8(features + byte, 0xee);
        }
        (out, features)
    }

    fn triangle(e: &mut Engine, vertices: [[f32; 3]; 3]) -> Ptr {
        let at = e.mem.alloc(0x30);
        for (i, v) in vertices.into_iter().enumerate() {
            put(e, at + 0x10 * i as u32, v);
        }
        Ptr::new(at)
    }

    #[test]
    fn hk_collide_capsule_util_clostest_point_caps_vs_caps() {
        Diff::new(entry!(0x00cd_6260, hkpcollidecapsuleutil_callback::hk_collide_capsule_util_clostest_point_caps_vs_caps(Ptr, f32, Ptr, f32, f32, Ptr) -> u32)).goes_by_address(&[0x00d2_2e40]).allow_nan_payloads().max_calls(2000).control_words(crate::ROUNDING_BY_THREAD).inputs(&[Input::Of(&[0,1,2,4])]).goes_by_address(&[0x00ec_6040,0x00ed_2808,0x00ed_2795,0x00ed_5ae4,0x00ed_5abb])
            .setup(|e,case|{
let end_a: [f32; 3] = [2.0, 0.0, 0.0];
let reply=SegmentReply {status:u32::from(case.word(0)==1),point:[1.0,0.0,0.0],difference:[0.0,1.0,0.0],squared:1.31};
let radii: (f32, f32, f32) = (0.3, 0.47, 0.23 + case.word(0) as f32 * 0.17);


        exe_constants(e);

        if case.word(0) == 4 {
            e.register_double(CLOSEST_LINE_SEG_LINE_SEG, move |e, a| {
                put(e, a[1], [0.0, 0.0, 2.0]);
                put(e, a[4], reply.point);
                put(e, a[4] + 0x10, reply.difference);
                e.mem.set_f32(a[4] + 0x20, reply.squared);
                Ret::default()
            });
        } else {
            segments(e, vec![reply]);
        }
        let a = capsule(e, [0.0, 0.0, 0.0], end_a);
        let b = capsule(e, [1.0, 1.0, -1.0], [1.0, 1.0, 1.0]);
        let out = e.mem.alloc(0x20);
        e.mem.write(out, &[0x6b; 0x20]);
args![a, radii.0, b, radii.1, radii.2, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_collide_capsule_util_caps_vs_tri() {
        Diff::new(entry!(
            0x00cd_6520,
            hkpcollidecapsuleutil_callback::hk_collide_capsule_util_caps_vs_tri(
                Ptr, f32, Ptr, f32, Ptr, f32, u32, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d2_2e40])
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(crate::ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 4])])
        .setup(|e, case| {
            exe_constants(e);
            let far = SegmentReply {
                status: 0,
                point: [1.0, 1.0, 0.0],
                difference: [0.0, 2.0, 0.0],
                squared: 4.0,
            };
            segments(
                e,
                vec![
                    SegmentReply {
                        status: 0,
                        point: [1.0, 1.0, 0.5],
                        difference: [0.0, 1.0, 0.0],
                        squared: 1.0,
                    },
                    far,
                    far,
                ],
            );

            let third = if case.word(0) == 0 {
                [4.0, 0.0, 0.0]
            } else {
                [0.0, 4.0, 0.0]
            };
            let tri = triangle(e, [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], third]);
            let scales = cache(e, [1.3, 0.7, 1.1, 0.9, 0.3]);
            let start = if case.word(0) == 1 {
                [1.1, 1.3, -0.4]
            } else {
                [1.4, 1.3, 0.1]
            };
            let capsule = capsule(e, start, [1.1, 1.3, 2.1]);
            let (out, features) = outputs(e);
            e.mem.write(out, &[0x6b; 0x60]);
            args![
                capsule,
                0.3f32,
                tri,
                0.17f32,
                scales,
                case.word(0) as f32 * 0.13,
                u32::from(case.word(0) == 4),
                out,
                features
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcollectioncollectionagent3_collection_pairs {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcollectioncollectionagent3_collection_pairs;
    #[test]
    fn hkp_collection_collection_agent3_process() {
        Diff::new(entry!(0x00d3_5770, hkpcollectioncollectionagent3_collection_pairs::hkp_collection_collection_agent3_process(Ptr, u32, Ptr, u32, u32) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)
            .control_words(crate::ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0,5])]).goes_by_address(&[0x00d2_d4b0])
            .setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(32);
                let arena = e.mem.alloc(0x10000);
                e.mem.set_u32(router, arena);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let agent = e.mem.alloc(256);
                let input = e.mem.alloc(128);
                let dispatcher = e.mem.alloc(512);
                e.mem.set_u32(input, dispatcher);
                e.mem.set_u32(agent + 12, input);
                let source = e.mem.alloc(32);
                let vt = e.mem.alloc(32);
                e.mem.set_u32(source, vt);
                e.mem.set_u32(vt + 4, 0x0200_0100);
                for off in [0, 4] {
                    let body = e.mem.alloc(128);
                    let shape = e.mem.alloc(64);
                    e.mem.set_u32(body, shape);
                    e.mem.set_u32(agent + off, body);
                }
                let result = e.mem.alloc(64);
                e.register_double(0x00d2_d4b0, move |_, _| source.into_ret());
                e.register_double(0x0200_0100, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d3_51c0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00db_00f0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00da_5b80, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![agent, 0u32, result, 0u32, case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00d3_51c0,0x00db_00f0,0x00da_5b80]).run()
            .assert_same();
    }
}
mod hkpconstraintchaindrawer_constraint_frames {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpconstraintchaindrawer_constraint_frames;
    #[test]
    fn hkp_constraint_chain_drawer_draw_constraint() {
        Diff::new(entry!(
            0x00de_6390,
            hkpconstraintchaindrawer_constraint_frames::hkp_constraint_chain_drawer_draw_constraint(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 5])])
        .setup(|e, case| {
            let chain = e.mem.alloc(128);
            let data = e.mem.alloc(256);
            let vt = e.mem.alloc(64);
            e.mem.set_u32(chain + 12, data);
            e.mem.set_u32(data, vt);
            e.mem.set_u32(vt + 32, 0x0200_0100);
            let drawer = e.mem.alloc(256);
            let bodies = e.mem.alloc(8);
            let points = e.mem.alloc(128);
            e.mem.set_u32(data + 24, points);
            e.mem.set_u32(chain + 56, bodies);
            e.mem.set_u32(chain + 60, 2);
            for i in 0..2 {
                let body = e.mem.alloc(0x140);
                e.mem.set_u32(bodies + 4 * i, body);
                e.mem.set_f32(body + 0x120, 2.3 + i as f32 * 0.7);
            }
            for i in 0..32u32 {
                e.mem.set_u32(points + 4 * i, 0x3e99_999a + i * 0x0001_0001);
            }
            let handler = e.mem.alloc(16);
            e.mem.set_u32(handler, vt);
            e.mem.set_u32(vt + 36, 0x0200_0120);
            e.register_double(0x0200_0100, |_, _| Ret {
                eax: 0x64,
                ..Ret::default()
            });
            e.register_double(0x0200_0120, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00e1_0a10, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00c7_f640, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00de_44c0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00de_4530, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![drawer, chain, handler, 3u32, case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00e1_0a10, 0x00c7_f640, 0x00de_44c0, 0x00de_4530])
        .run()
        .assert_same();
    }
}
mod hkpcollectioncollectionagent3_contact_features {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcollectioncollectionagent3_contact_features;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_collection_bv_tree_agent3_extract_cached_aabbs_or_recalculate() {
        Diff::new(entry!(0x00d3_51c0, hkpcollectioncollectionagent3_contact_features::hk_collection_bv_tree_agent3_extract_cached_aabbs_or_recalculate(Ptr, u32, Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .control_words(crate::ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0,30,50,60])]).setup(|e,case| {
                let body = e.mem.alloc(128);
                let input = e.mem.alloc(128);
                let source = e.mem.alloc(32);
                let cache = e.mem.alloc(32);
                let keys = e.mem.alloc(4);
                let out = e.mem.alloc(64);
                e.mem.set_u32(input + 96, source);
                e.mem.set_u32(source + 16, 1);
                e.mem.set_u32(body + 68, cache);
                e.mem.set_u16(body + 64, 1);
                e.mem.set_u32(body + 72, keys);
                e.mem.set_u32(keys, 73);
                e.mem.set_u32(cache, 30);
                e.mem.set_u32(cache + 16, case.word(0));
                let iter = e.mem.alloc(4);
                if case.word(0) == 60 {
                    e.mem.set_u32(body + 0x20, 1);
                    e.mem.set_u32(source + 16, 0);
                    e.map(0x0100_0000, 0x0030_0000);
                    for lane in 0..4 {
                        e.mem.set_u32(0x011b_6d70 + lane * 4, 0x4eff_fc00);
                        e.mem.set_f32(input + 0x40 + lane * 4, 1.5);
                    }
                    let table = e.mem.alloc(0x20);
                    let shape = e.mem.alloc(4);
                    e.mem.set_u32(iter, table);
                    e.mem.set_u32(shape, table);
                    for (slot, value) in [(8, 73), (0xc, u32::MAX), (0x14, shape)] {
                        let address = 0x0200_0100 + slot;
                        e.mem.set_u32(table + slot, address);
                        e.register_double(address, move |_, _| Ret { eax: value, ..Ret::default() });
                    }
                    e.mem.set_u32(table + 0x1c, 0x0200_011c);
                    e.register_double(0x0200_011c, |e, a| {
                        for lane in 0..8 {
                            e.mem.set_f32(a[3] + lane * 4, lane as f32 + 0.25);
                        }
                        Ret::default()
                    });
                }
                args![body, 1u32, iter, input, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpcollidetriangleutil_contact_features {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Input;
    use engine_typed::havok::collision_utilities::hkpcollidetriangleutil_contact_features;
    #[test]
    fn hkp_collide_triangle_util_closest_point_triangle() {
        engine_core::typed::diff::Diff::new(entry!(0x00cd_7850, hkpcollidetriangleutil_contact_features::hkp_collide_triangle_util_closest_point_triangle(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32)).havok_float()
            .inputs(&[Input::Of(&[1,2])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u64(0x0101_6978, 0x3f50_624d_e000_0000);
                e.mem.set_u64(0x010c_b448, 0x3ff0_0418_9378_0000);
                e.mem.set_u32(0x0101_7d00, 0x3a83_126f);
                for lane in 0..4 {
                    e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
                    e.mem.set_u32(0x0126_7e30 + 4 * lane, 0);
                }
                let point = e.mem.alloc(16);
                let triangle = e.mem.alloc(48);
                let cache = e.mem.alloc(16);
                let out = e.mem.alloc(64);
                let feature = e.mem.alloc(16);
                e.mem.write(out, &[0x6b; 64]);
                e.mem.write(feature, &[0x6b; 16]);
                e.mem.set_f32(point, 0.3);
                e.mem.set_f32(point + 4, 0.2);
                e.mem.set_f32(point + 8, 2.1);
                e.mem.set_f32(triangle, 1.3);
                e.mem.set_f32(triangle + 36, case.word(0) as f32 + 0.1);
                for (offset, value) in [(0u32, 1.1f32), (4, 0.9), (8, 0.3), (12, 1.3)] {
                    e.mem.set_f32(cache + offset, value);
                }
                args![point, triangle, cache, out, feature].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstrainedsystemfilterclass_contact_features {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpconstrainedsystemfilterclass_contact_features;
    use engine_typed::havok::HAVOK;
    #[test]
    fn non_entity_collidable() {
        Diff::new(entry!(0x00e4_6bf0, hkpconstrainedsystemfilterclass_contact_features::non_entity_collidable(Ptr, Ptr, Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0,1])]).setup(|e,case| {
                let filter = e.mem.alloc(64);
                let out = e.mem.alloc(4);
                let a = e.mem.alloc(64);
                let b = e.mem.alloc(64);
                e.mem.set_u8(b + 24, case.word(0) as u8);
                args![filter, out, a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintatom_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpconstraintatom_contact;
    use engine_typed::havok::HAVOK;
    fn put_lanes(e: &mut Engine, addr: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn soft_contact_saves_the_vectors_and_blends_with_them() {
        Diff::new(entry!(
            0x00d2_1d10,
            hkpconstraintatom_contact::soft_contact_saves_the_vectors_and_blends_with_them(
                Ptr, u32, u32, u32, Ptr, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            put_lanes(e, 0x010e_c7f0, [1.0; 4]);
            let atom = e.mem.alloc(0x40);
            let source_a = e.mem.alloc(0x20);
            let source_b = e.mem.alloc(0x20);
            let rows = [
                [4.0, 8.0, 12.0, 16.0],
                [2.0, 4.0, 6.0, 8.0],
                [1.0, 3.0, 5.0, 7.0],
                [0.5, 1.5, 2.5, 3.5],
            ];
            put_lanes(e, source_a, rows[0]);
            put_lanes(e, source_a + 0x10, rows[1]);
            put_lanes(e, source_b, rows[2]);
            put_lanes(e, source_b + 0x10, rows[3]);
            e.call(
                0x00d2_1f10,
                &args![atom, 0u32, 0u32, source_a, 0u32, source_b],
            );

            e.mem.set_f32(atom + 0x20, case.word(0) as f32 * 0.25);
            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            let currents = [
                [8.0, 8.0, 8.0, 8.0],
                [4.0, 4.0, 4.0, 4.0],
                [16.0, 0.0, -16.0, 32.0],
                [-4.0, 4.0, -8.0, 8.0],
            ];
            put_lanes(e, first, currents[0]);
            put_lanes(e, first + 0x10, currents[1]);
            put_lanes(e, second, currents[2]);
            put_lanes(e, second + 0x10, currents[3]);
            args![atom, 0u32, 0u32, 0u32, first, 0u32, second].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn moving_surface_adds_and_removes_the_same_term() {
        Diff::new(entry!(
            0x00d2_1f50,
            hkpconstraintatom_contact::moving_surface_adds_and_removes_the_same_term(
                Ptr, Ptr, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let atom = e.mem.alloc(0x40);
            put_lanes(e, atom + 0x20, [case.word(0) as f32 * 0.5, 0.25, 0.5, 1.0]);
            let record = e.mem.alloc(0x20);
            put_lanes(e, record + 0x10, [1.0, 2.0, 4.0, 8.0]);
            let target = e.mem.alloc(0x10);
            put_lanes(e, target, [10.0, 20.0, 30.0, 40.0]);
            args![atom, record, 0u32, 0u32, 0u32, target].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn moving_surface_adds_and_removes_the_same_term_ov2() {
        Diff::new(entry!(
            0x00d2_1fc0,
            hkpconstraintatom_contact::moving_surface_adds_and_removes_the_same_term_ov2(
                Ptr, Ptr, u32, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let atom = e.mem.alloc(0x40);
            put_lanes(e, atom + 0x20, [case.word(0) as f32 * 0.5, 0.25, 0.5, 1.0]);
            let record = e.mem.alloc(0x20);
            put_lanes(e, record + 0x10, [1.0, 2.0, 4.0, 8.0]);
            let target = e.mem.alloc(0x10);
            put_lanes(e, target, [10.0, 20.0, 30.0, 40.0]);

            e.call(0x00d2_1f50, &args![atom, record, 0u32, 0u32, 0u32, target]);

            args![atom, record, 0u32, 0u32, 0u32, 0u32, target].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintatom_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpconstraintatom_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn the_ignore_modifier_subtracts_the_sizes_of_the_atom_it_ends_on() {
        Diff::new(entry!(0x00d2_2030, hkpconstraintatom_dispatch::the_ignore_modifier_subtracts_the_sizes_of_the_atom_it_ends_on(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0,0x77])]).goes_by_address(&[0x00d2_1a60])
            .setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let calls: Rc<RefCell<Vec<(u32, u32)>>> = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&calls);
                e.register_double(0x00d2_1a60, move |e, a| {
                    sink.borrow_mut().push((a[0], a[1]));
                    e.mem.set_u32(a[2] + 4, 1);
                    e.mem.set_u32(a[2] + 8, 2);
                    e.mem.set_u32(a[2] + 0xc, 3);
                    Ret::default()
                });
                let info = e.mem.alloc(0x10);
                for (i, v) in [100u32, 100, 100, 100].into_iter().enumerate() {
                    e.mem.set_u32(info + 4 * i as u32, v);
                }
                let last = e.mem.alloc(0x20);
                e.mem.set_u16(last, 5);
                let modifier = e.mem.alloc(0x20);
                e.mem.set_u16(modifier, 0x1b);
                e.mem.set_u16(modifier + 0x12, case.word(0) as u16);
                e.mem.set_u32(modifier + 0x14, last);
                args![modifier, info].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpconstraintatomutil_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpconstraintatomutil_dispatch;
    use engine_typed::havok::HAVOK;
    fn make_atom(e: &mut Engine, reserved: u16, count: u16) -> u32 {
        let striding = 0x1cu32;
        let atom = e
            .mem
            .alloc(0x30 + 0x20 * u32::from(reserved) + striding * u32::from(reserved));
        e.mem.set_u16(atom, 0x16);
        e.mem.set_u16(atom + 2, 0x200);
        e.mem.set_u16(atom + 4, count);
        e.mem.set_u16(atom + 6, reserved);
        e.mem.set_u8(atom + 8, 1);
        e.mem.set_u8(atom + 9, 1);
        e.mem.set_u8(atom + 0xa, striding as u8);
        e.mem.set_u16(atom + 0xc, 8);
        for word in 0..8 {
            e.mem.set_u32(atom + 0x10 + 4 * word, 0x10 + word);
        }
        let properties = atom + 0x30 + 0x20 * u32::from(reserved);
        for index in 0..u32::from(count) {
            for word in 0..8 {
                e.mem
                    .set_u32(atom + 0x30 + 0x20 * index + 4 * word, 0x100 * index + word);
            }
            for word in 0..striding / 4 {
                e.mem.set_u32(
                    properties + striding * index + 4 * word,
                    0x1000 * index + word,
                );
            }
        }
        atom
    }

    #[test]
    fn atom_size_round_up() {
        Diff::new(
            entry!(0x00d9_2440, hkpconstraintatomutil_dispatch::atom_size_round_up(i32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[
            0,
            16,
            17,
            49,
            65,
            97,
            193,
            321,
            641,
            4097,
            8192,
            8193,
            u32::MAX,
        ])])
        .setup(|_, c| args![c.word(0)].to_vec())
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_contact_constraint_atom_util_copy_contents() {
        Diff::new(entry!(
            0x00d9_25b0,
            hkpconstraintatomutil_dispatch::hkp_simple_contact_constraint_atom_util_copy_contents(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            let source = make_atom(e, 4, case.word(0) as u16);
            let target = make_atom(e, 6, 0);
            for word in 0..8 {
                e.mem.set_u32(target + 0x10 + 4 * word, 0);
            }
            args![target, source].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcompressedmeshshape_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcompressedmeshshape_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const LANE_W: u32 = 0x0101_1d78;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const ADD: f32 = 100.0;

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

    #[test]
    fn hkp_compressed_mesh_shape_convex_piece_get_vertices() {
        Diff::new(entry!(
            0x00e3_d9d0,
            hkpcompressedmeshshape_geometry::hkp_compressed_mesh_shape_convex_piece_get_vertices(
                Ptr, f32, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(crate::ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            let cases: [(u32, usize, Option<u32>); 6] = [
                (0, 6, Some(2)),
                (0x8000_0002, 15, Some(5)),
                (3, 12, Some(6)),
                (4, 12, None),
                (0xc000_0005, 12, None),
                (0, 0, None),
            ];
            let (capacity, count, _asked) = cases[case.word(0) as usize];
            let coordinates: Vec<u16> = (0..count)
                .map(|i| (i as u16).wrapping_mul(3).wrapping_add(1))
                .collect();
            let coordinates: &[u16] = &coordinates;
            let capacity: u32 = capacity;

            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(LANE_W, 0.0);
            let log = new_log();
            let piece = e.mem.alloc(0x20);
            for (lane, value) in [1.3f32, 2.7, 3.9, 4.1].into_iter().enumerate() {
                e.mem.set_f32(piece + 4 * lane as u32, value);
            }
            let data = e.mem.alloc(0x40);
            for (i, value) in coordinates.iter().enumerate() {
                e.mem.set_u16(data + 2 * i as u32, *value);
            }
            e.mem.set_u32(piece + 0x10, data);
            e.mem.set_u32(piece + 0x14, coordinates.len() as u32);
            let array = e.mem.alloc(0x10);
            let storage = e.mem.alloc(0x200);
            e.mem.set_u32(array, storage);
            e.mem.set_u32(array + 8, capacity);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, 0x5151);
            log_double(e, &log, MEMORY_ROUTER, router);
            let seen = log.clone();
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                let storage = e.mem.alloc(0x200);
                e.mem.set_u32(a[1], storage);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let seen = log.clone();
            e.register_double(SET_TRANSFORMED_POS, move |e, a| {
                seen.borrow_mut().push((SET_TRANSFORMED_POS, a.to_vec()));
                for lane in 0..3 {
                    let value = e.mem.f32(a[2] + 4 * lane) + ADD;
                    e.mem.set_f32(a[0] + 4 * lane, value);
                }
                Ret::default()
            });
            let transform = e.mem.alloc(0x40);
            let (_log, piece, array, transform) = (log, piece, array, transform);
            args![piece, 0.7f32, transform, array].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00c7_f640])
        .run()
        .assert_same();
    }
}
mod hkpcharactermovementutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcharactermovementutil_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EPSILON: u32 = 0x0104_da4c;

    const HALF: u32 = 0x0101_6248;

    const MATRIX_APPLY: u32 = 0x004b_4ab0;

    const MATRIX_APPLY_TRANSPOSED: u32 = 0x00c7_f700;

    const THREE: u32 = 0x0101_7718;

    const X87_SQRT: u32 = 0x00ec_6040;

    const ZERO: u32 = 0x0101_1d78;

    fn lanes(e: &Engine, at: u32) -> [f32; 4] {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (i, lane) in value.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    fn input(e: &mut Engine, speed: f32, limit: f32) -> u32 {
        let s = e.mem.alloc(0x80);
        e.mem.set_f32(s, speed);
        put(e, s + 0x10, [1.0, 0.0, 0.0, 0.0]);
        put(e, s + 0x20, [0.0, 1.0, 0.0, 0.0]);
        put(e, s + 0x30, [0.0, 0.0, 1.0, 0.0]);
        put(e, s + 0x40, [1.1, 2.3, 3.7, 0.0]);
        put(e, s + 0x50, [4.3, 2.1, 1.3, 0.0]);
        e.mem.set_f32(s + 0x60, limit);
        put(e, s + 0x70, [0.7, 1.3, 0.9, 0.0]);
        s
    }

    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        set_lanes(e, at, v);
    }

    #[test]
    fn hkp_character_movement_util_calculate_movement() {
        Diff::new(entry!(
            0x00d6_aef0,
            hkpcharactermovementutil_link::hkp_character_movement_util_calculate_movement(Ptr, Ptr)
        ))
        .goes_by_address(&[0x004b_4ab0, 0x00c7_f700, 0x00ec_6040])
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(crate::ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(EPSILON, 1.0e-6);
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            let calls = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&calls);
            e.register_double(MATRIX_APPLY, move |e, a| {
                sink.borrow_mut().push(MATRIX_APPLY);
                let v = lanes(e, a[2]);
                set_lanes(e, a[0], v);
                Ret::default()
            });
            let sink = Rc::clone(&calls);
            e.register_double(MATRIX_APPLY_TRANSPOSED, move |e, a| {
                sink.borrow_mut().push(MATRIX_APPLY_TRANSPOSED);
                let v = lanes(e, a[2]);
                set_lanes(e, a[0], v);
                Ret::default()
            });
            e.register_double(X87_SQRT, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: x.sqrt(),
                    ..Ret::default()
                }
            });

            let limit = if case.word(0) == 0 { 10.0 } else { 1.3 };
            let s = input(e, case.word(0) as f32 * 0.3 + 0.7, limit);
            let out = e.mem.alloc(0x10);
            e.mem.write(out, &[0x6b; 0x10]);
            args![s, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcollidecapsuleutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcollidecapsuleutil_link;
    use engine_typed::havok::HAVOK;
    fn capsule(e: &mut Engine, from: [f32; 3], to: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x20);
        let first = vector(e, from);
        let second = vector(e, to);
        for lane in 0..4 {
            let low = e.mem.u32(first + 4 * lane);
            let high = e.mem.u32(second + 4 * lane);
            e.mem.set_u32(at + 4 * lane, low);
            e.mem.set_u32(at + 0x10 + 4 * lane, high);
        }
        Ptr::new(at)
    }

    fn contacts(e: &mut Engine, gap: f32) -> Ptr {
        let at = e.mem.alloc(0x60);
        for slot in 0..3 {
            e.mem.set_f32(at + 0x20 * slot + 0x1c, gap);
        }
        Ptr::new(at)
    }

    fn vector(e: &mut Engine, v: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, c);
        }
        at
    }

    #[test]
    fn hk_collide_capsule_util_manifold_caps_vs_caps() {
        Diff::new(entry!(
            0x00cd_58b0,
            hkpcollidecapsuleutil_link::hk_collide_capsule_util_manifold_caps_vs_caps(
                Ptr, f32, Ptr, f32, Ptr
            ) -> u32
        ))
        .family(&HAVOK)
        .goes_by_address(&[
            0x00ec_6040,
            0x00ed_2808,
            0x00ed_2795,
            0x00ed_5ae4,
            0x00ed_5abb,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(&[0x007f, 0x027f, 0x047f, 0x067f, 0x087f, 0x0c7f])
        .inputs(&[Input::Of(&[0, 1, 4]), Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            let (end, start_b, end_b) = match case.word(1) {
                0 => (2., [1., 0.8, -1.], [1., 0.8, 1.]),
                1 => (2., [0.5, 0.8, 0.], [2.5, 0.8, 0.]),
                2 => (2., [2.5, 0.8, 0.], [0.5, 0.8, 0.]),
                3 => (2., [-0.2, 0.3, 0.], [-0.2, 1.3, 0.]),
                4 => (2., [2.2, -1.3, 0.], [2.2, -0.3, 0.]),
                5 => (1.1, [0., 0., 0.5], [0.8, 0.001, 0.5]),
                // Rounding the products before comparison changes the second contact.
                _ => (
                    1.,
                    [0.040041, -0.32525727, 0.5],
                    [1.040041, -0.07525727, 0.5],
                ),
            };
            let a = capsule(e, [0.; 3], [end, 0., 0.]);
            let b = capsule(e, start_b, end_b);
            let out = contacts(e, case.word(0) as f32 * 0.1);
            args![a, 0.5f32, b, 0.5f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintatomutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpconstraintatomutil_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_allocator(e: &mut Engine) -> (Allocations, Allocations) {
        let allocated: Allocations = Rc::new(RefCell::new(Vec::new()));
        let freed: Allocations = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sizes = Rc::clone(&allocated);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sizes.borrow_mut().push(a[1]);
            let block = e.mem.alloc(a[1]);
            for offset in 0..a[1] {
                e.mem.set_u8(block + offset, 0xcc);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&freed);
        e.register_double(FREE_SLOT, move |_, a| {
            log.borrow_mut().extend([a[1], a[2]]);
            Ret::default()
        });
        (allocated, freed)
    }

    fn make_atom(e: &mut Engine, reserved: u16, count: u16) -> u32 {
        let striding = 0x1cu32;
        let atom = e
            .mem
            .alloc(0x30 + 0x20 * u32::from(reserved) + striding * u32::from(reserved));
        e.mem.set_u16(atom, 0x16);
        e.mem.set_u16(atom + 2, 0x200);
        e.mem.set_u16(atom + 4, count);
        e.mem.set_u16(atom + 6, reserved);
        e.mem.set_u8(atom + 8, 1);
        e.mem.set_u8(atom + 9, 1);
        e.mem.set_u8(atom + 0xa, striding as u8);
        e.mem.set_u16(atom + 0xc, 8);
        for word in 0..8 {
            e.mem.set_u32(atom + 0x10 + 4 * word, 0x10 + word);
        }
        let properties = atom + 0x30 + 0x20 * u32::from(reserved);
        for index in 0..u32::from(count) {
            for word in 0..8 {
                e.mem
                    .set_u32(atom + 0x30 + 0x20 * index + 4 * word, 0x100 * index + word);
            }
            for word in 0..striding / 4 {
                e.mem.set_u32(
                    properties + striding * index + 4 * word,
                    0x1000 * index + word,
                );
            }
        }
        atom
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0001;

    type Allocations = Rc<RefCell<Vec<u32>>>;

    const FREE_SLOT: u32 = 0x0900_0002;

    #[test]
    fn hkp_simple_contact_constraint_atom_util_expand_one() {
        Diff::new(entry!(0x00d9_2690, hkpconstraintatomutil_link::hkp_simple_contact_constraint_atom_util_expand_one(Ptr, Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[1,2,4])]).goes_by_address(&[0x00d9_2510, 0x00d9_25b0, 0x00d9_2440, 0x00c8_5750])
            .setup(|e,case|{


        let (_allocated, _freed) = install_allocator(e);
        let atom = make_atom(e, 4, case.word(0) as u16);
        let flag = e.mem.alloc(4);
        let properties = atom + 0x30 + 0x20 * 4;
        for word in 0..7 {
            e.mem.set_u32(properties + 0x1c * 2 + 4 * word, 0xdead_beef);
        }
args![atom, flag].to_vec()
}).run().assert_same();
    }
}
mod hkpcollectioncollectionagent3_numeric {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Input;
    use engine_typed::havok::collision_utilities::hkpcollectioncollectionagent3_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_UPPER: u32 = 0x011b_6d70;

    const HALF: u32 = 0x0101_6248;

    const ONES: u32 = 0x010e_c7f0;

    const ZEROS: u32 = 0x0126_7e30;

    type Boxes = Rc<RefCell<Vec<[Vec4; 2]>>>;

    const CONTAINER: u32 = 0x0950_0000;

    const SHAPE: u32 = 0x0960_0000;

    const SIGNALLING_NAN: u32 = 0x7fa0_0001;

    struct Scene {
        input: u32,
        container: u32,
    }

    fn agent_of(e: &mut Engine, s: &Scene) -> u32 {
        let agent = e.mem.alloc(0x20);
        e.mem.set_u32(agent + 0xc, s.input);
        agent
    }

    fn constants(e: &mut Engine) {
        e.mem.set_f32(HALF, 0.5);
        crate::store_vec(e, ONES, [1.0; 4]);
        crate::store_vec(e, BOX_UPPER, [f32::from_bits(0x4eff_fc00); 4]);
        crate::store_vec(e, ZEROS, [0.0; 4]);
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

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn writes_scaled_rounded_and_clamped_boxes() {
        engine_core::typed::diff::Diff::new(entry!(
            0x00d3_4e10,
            hkpcollectioncollectionagent3_numeric::writes_scaled_rounded_and_clamped_boxes(
                Ptr, Ptr, Ptr, Ptr, i32, Ptr
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, case| {
            let answers = vec![
                [[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]],
                [[-100.0, f32::NAN, 1e30, 0.0], [0.1, -5.0, 1e30, f32::NAN]],
                [[0.75, -0.625, -2.4375, 0.0], [-9.25, -19.375, 0.0, 0.0]],
            ];
            let tolerance_bits: u32 = SIGNALLING_NAN;
            let sweep: u32 = 0;
            let answers: Vec<[Vec4; 2]> = answers;

            e.map(0x0100_0000, 0x0030_0000);

            constants(e);
            let log = new_log();
            let input = e.mem.alloc(0x100);
            e.mem.set_u32(input + 8, tolerance_bits);
            crate::store_vec(e, input + 0x20, [0.3, 1.7, 2.3, 3.1]);
            crate::store_vec(e, input + 0x30, [10.3, 20.7, 30.1, 40.9]);
            crate::store_vec(e, input + 0x40, [1.3, 2.7, 3.9, 5.1]);
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(block + 0x10, sweep);
            e.mem.set_u32(input + 0x60, block);
            let shape = logging_object(e, &log, SHAPE);
            let container = logging_object(e, &log, CONTAINER);
            log_double(e, &log, CONTAINER + 0x14, shape);
            let queue: Boxes = Rc::new(RefCell::new(answers));
            let notes = Rc::clone(&log);
            e.register_double(SHAPE + 0x1c, move |e, a| {
                notes.borrow_mut().push((SHAPE + 0x1c, a.to_vec()));
                let [min, max] = queue.borrow_mut().remove(0);
                crate::store_vec(e, a[3], min);
                crate::store_vec(e, a[3] + 0x10, max);
                Ret::default()
            });
            let s = Scene { input, container };
            let agent = agent_of(e, &s);
            let body = e.mem.alloc(0x20);
            e.mem.set_u32(body + 8, 0x7777);
            let keys = e.mem.alloc(0x10);
            for (n, key) in [7u32, 9, 11].into_iter().enumerate() {
                e.mem.set_u32(keys + 4 * n as u32, key);
            }
            let out = e.mem.alloc(0x60);
            e.mem.write(out, &[0x6b; 0x60]);
            args![agent, s.container, body, keys, case.word(0), out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconstraintatom_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpconstraintatom_query;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_modifier_constraint_atom_add_modifier_data_to_constraint_info() {
        Diff::new(entry!(0x00d2_2090, hkpconstraintatom_query::hkp_modifier_constraint_atom_add_modifier_data_to_constraint_info(Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[0,1,2,3,4])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let info = e.mem.alloc(0x10);
        let flags = e.mem.alloc(4);
        let atom = e.mem.alloc(0x20);
        let (kind, _add, _flag) = [
            (0x17u16, 0u32, 8u8),
            (0x18, 0x50, 1),
            (0x19, 0, 0x10),
            (0x1a, 0x50, 4),
            (0x1c, 0xd0, 2),
        ][case.word(0) as usize];
            e.mem.set_u32(info + 4, 7);
            e.mem.set_u8(flags, 0x40);
            e.mem.set_u16(atom, kind);
args![atom, info, flags].to_vec()
}).run().assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::scalar_havok;
    use engine_typed::havok::HAVOK;
    fn record(e: &mut Engine, word: u32) -> u32 {
        let p = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(p + i * 4, word);
        }
        p
    }

    #[test]
    fn hkp_collision_filter_num_shape_key_hits_limit_breached() {
        Diff::new(entry!(0x00cb_fb90, scalar_havok::hkp_collision_filter_num_shape_key_hits_limit_breached(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().inputs(&[Input::Of(&[0,1,2,0xffff_ffff])]).setup(|e,c|{vec![record(e,c.word(0)),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0),c.word(0)]}).run().assert_same();
    }

    #[test]
    fn hkp_collision_agent_invalidate_tim() {
        Diff::new(entry!(
            0x00d9_fca0,
            scalar_havok::hkp_collision_agent_invalidate_tim(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_collision_agent_warp_time() {
        Diff::new(entry!(
            0x00d9_fcb0,
            scalar_havok::hkp_collision_agent_warp_time(Ptr, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0), c.word(0), c.word(0)])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_collision_agent_remove_point() {
        Diff::new(entry!(
            0x00d9_fcc0,
            scalar_havok::hkp_collision_agent_remove_point(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_collision_agent_commit_potential() {
        Diff::new(entry!(
            0x00d9_fcd0,
            scalar_havok::hkp_collision_agent_commit_potential(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_collision_agent_create_zombie() {
        Diff::new(entry!(
            0x00d9_fce0,
            scalar_havok::hkp_collision_agent_create_zombie(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| vec![record(e, c.word(0)), c.word(0)])
        .run()
        .assert_same();
    }
}
mod hkpclosestcdpointcollector_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpclosestcdpointcollector_scene;
    use engine_typed::havok::HAVOK;
    fn body(e: &mut Engine, key: u32, parent: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body + 4, key);
        e.mem.set_u32(body + 0xc, parent);
        body
    }

    fn point(e: &mut Engine, distance: u32, body_a: u32, body_b: u32) -> u32 {
        let point = e.mem.alloc(0x30);
        for word in 0..8 {
            e.mem.set_u32(point + word * 4, 0x100 + word);
        }
        e.mem.set_u32(point + 0x1c, distance);
        e.mem.set_u32(point + 0x20, body_a);
        e.mem.set_u32(point + 0x24, body_b);
        point
    }

    #[test]
    fn hkp_closest_cd_point_collector_add_cd_point() {
        Diff::new(entry!(
            0x00cd_3b20,
            hkpclosestcdpointcollector_scene::hkp_closest_cd_point_collector_add_cd_point(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 5, 10])])
        .setup(|e, case| {
            let root_a = body(e, 12, 0);
            let parent_a = body(e, 11, root_a);
            let body_a = body(e, 10, parent_a);
            let body_b = body(e, 20, 0);
            let new = point(e, (case.word(0) as f32 * 0.5).to_bits(), body_a, body_b);
            let collector = e.mem.alloc(0x80);
            args![collector, new].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcollectioncollectionagent3_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcollectioncollectionagent3_scene;
    use engine_typed::havok::HAVOK;
    fn elements(e: &Engine, array: u32, count: usize) -> Vec<Vec<u32>> {
        (0..count)
            .map(|k| words(e, array + 32 * k as u32, 8))
            .collect()
    }

    fn make_array(e: &mut Engine, keys: &[u32]) -> u32 {
        let array = e.mem.alloc(32 * keys.len() as u32);
        for (k, key) in keys.iter().enumerate() {
            let at = array + 32 * k as u32;
            e.mem.set_u32(at, *key);
            for word in 1..8 {
                e.mem.set_u32(at + 4 * word, 100 * k as u32 + word);
            }
        }
        array
    }

    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    #[test]
    fn hk_algorithm_quick_sort_recursive_hk1_axis_sweep_aabb_int_hk_algorithm_less_hk1_axis_sweep_aabb_int(
    ) {
        Diff::new(entry!(0x00d3_6360, hkpcollectioncollectionagent3_scene::hk_algorithm_quick_sort_recursive_hk1_axis_sweep_aabb_int_hk_algorithm_less_hk1_axis_sweep_aabb_int(Ptr, i32, i32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[0,1,3])]).setup(|e,case|{
let keys: &[u32] = &[5,3,9,1,7,3,8,2];
let low = case.word(0) as i32;
let high: i32 = keys.len() as i32 - 1;


        e.map(0x0100_0000, 0x0030_0000);

        let array = make_array(e, keys);
        let _before = elements(e, array, keys.len());
args![array, low as u32, high as u32, 0].to_vec()
}).run().assert_same();
    }
}
mod hkpcollidablemediator_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcollidablemediator_scene;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;

    const PHANTOM_SET_BOUNDING_VOLUME_DATA: u32 = 0x00d0_7950;

    fn collidable(e: &mut Engine, kind: u8, min0: u32, max0: u32) -> (u32, u32) {
        let owner = e.mem.alloc(0x100);
        let collidable = owner + 0x40;
        e.mem.set_u8(collidable + 0x10, 0xc0);
        e.mem.set_u8(collidable + 0x18, kind);
        e.mem.set_u32(collidable + 0x20, min0);
        e.mem.set_u32(collidable + 0x30, max0);
        (collidable, owner)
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

    fn mediator(e: &mut Engine, collidables: &[u32]) -> (u32, u32) {
        let data = e.mem.alloc(0x40);
        for (i, c) in collidables.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *c);
        }
        let list = e.mem.alloc(0x10);
        e.mem.set_u32(list, data);
        e.mem.set_u32(list + 4, collidables.len() as u32);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, list);
        (this, list)
    }

    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    const COPY_BOUNDING_VOLUME_DATA: u32 = 0x00cf_8690;

    const CLAMP_MAX: u32 = 0x011b_6d70;

    const CLAMP_MIN: u32 = 0x0126_7e30;

    fn copy_double(e: &mut Engine) -> Log {
        let log = new_log();
        let seen = log.clone();
        e.register_double(COPY_BOUNDING_VOLUME_DATA, move |e, a| {
            seen.borrow_mut()
                .push((COPY_BOUNDING_VOLUME_DATA, a.to_vec()));
            for i in 0..8 {
                let word = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, word);
            }
            Ret::default()
        });
        log
    }

    #[test]
    fn hkp_collidable_mediator_ctor() {
        Diff::new(entry!(0x00d9_df50, hkpcollidablemediator_scene::hkp_collidable_mediator_ctor(Ptr, Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00d0_7950]).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[1,2,3])]).goes_by_address(&[0x00d1_a330])
            .setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let (valid, _) = collidable(e, 1, 5, 9);
        let (entity, _entity_owner) = collidable(e, 1, 9, 5);
        let (phantom, phantom_owner) = collidable(e, 0, 6, 5);
        let (_, list) = mediator(e, &[valid, entity, phantom][..case.word(0) as usize]);
        let this = e.mem.alloc(0x10);
        let context = e.mem.alloc(0x100);
        e.mem.set_u32(context + 0x78, 0xb0ad);
        let log = new_log();
        let seen = log.clone();
        e.register_double(ENTITY_BATCH_RECALC_AABB, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut()
                .push((ENTITY_BATCH_RECALC_AABB, vec![a[0], first, a[2]]));
            Ret::default()
        });
        log_double(e, &log, PHANTOM_SET_BOUNDING_VOLUME_DATA, 0);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x18, 0x0900_0018);
        e.mem.set_u32(phantom_owner, vtable);
        log_double(e, &log, 0x0900_0018, 0);
args![this, list, context].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_collidable_mediator_project_primitive() {
        Diff::new(entry!(
            0x00d9_e020,
            hkpcollidablemediator_scene::hkp_collidable_mediator_project_primitive(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(crate::ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 0x10000, 0xffffffff])])
        .goes_by_address(&[0x00cf_8690])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_u32(CLAMP_MAX + 4 * lane, 0x4eff_fc00);
                e.mem.set_u32(CLAMP_MIN + 4 * lane, 0);
            }

            let (primitive, owner) = collidable(e, 1, 0, 0);
            let world = e.mem.alloc(0x80);
            let phase = e.mem.alloc(0x50);
            let phase2 = e.mem.alloc(0x50);
            e.mem.set_u32(owner + 8, world);
            e.mem.set_u32(world + 0x78, phase);
            let shape = e.mem.alloc(4);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(primitive, shape);
            e.mem.set_u32(shape, table);
            e.mem.set_u32(table + 0x1c, 0x0900_0120);
            crate::store_vec(e, phase + 0x20, [0.1; 4]);
            crate::store_vec(e, phase + 0x30, [0.2; 4]);
            crate::store_vec(e, phase + 0x40, [1.0; 4]);
            crate::store_vec(e, phase2 + 0x20, [0.5, 0.5, 0.5, 0.0]);
            crate::store_vec(e, phase2 + 0x30, [1.3, 1.7, 2.1, 0.0]);
            crate::store_vec(e, phase2 + 0x40, [13107.0, 13106.9, 13107.1, 1.0]);
            e.register_double(0x0900_0120, move |e, a| {
                e.mem.set_u32(world + 0x78, phase2);
                crate::store_vec(e, a[3], [2.0, 2.0, 2.0, 0.0]);
                crate::store_vec(e, a[3] + 0x10, [5.4, 6.2, 7.8, 0.0]);
                Ret::default()
            });
            let stored = [
                case.word(0),
                0x2_8000,
                0xffff_ffff,
                0x1234_5678,
                0x7fff_ffff,
                0x10,
                0xffff,
                0xffff_0000,
            ];
            for (i, word) in stored.into_iter().enumerate() {
                e.mem.set_u32(primitive + 0x20 + 4 * i as u32, word);
            }
            let _log = copy_double(e);
            let out = e.mem.alloc(0x10);
            e.mem.write(out, &[0x6b; 0x10]);
            args![0, primitive, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcompressedsampledheightfieldshape_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcompressedsampledheightfieldshape_scene;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_compressed_sampled_height_field_shape_calc_size_for_spu() {
        Diff::new(entry!(0x00e4_9510, hkpcompressedsampledheightfieldshape_scene::hkp_compressed_sampled_height_field_shape_calc_size_for_spu(Ptr, u32, i32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[0,1,2,3,4,5])]).setup(|_,case|{


        let cases: [(i32, u32); 6] = [
            (0x7f, u32::MAX),
            (0x80, 0x80),
            (0x81, 0x80),
            (0, u32::MAX),
            (-5, u32::MAX),
            (i32::MAX, 0x80),
        ];
args![0x1000u32, 0x1111u32, cases[case.word(0) as usize].0].to_vec()
}).run().assert_same();
    }
}
mod hkpconstraintatom_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpconstraintatom_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn matrix_doubles(e: &mut Engine) -> (CallLog, Rc<RefCell<Vec<f32>>>) {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let diagonal = Rc::new(RefCell::new(Vec::new()));
        for address in [0x00cd_4c70, 0x00cd_4bf0] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let sink = Rc::clone(&log);
        let mut multiplies = 0;
        e.register_double(0x00cd_55b0, move |e, a| {
            sink.borrow_mut().push((0x00cd_55b0, a.to_vec()));
            multiplies += 1;
            if multiplies == 1 {
                e.mem.set_f32(a[0], 1.7);
                e.mem.set_f32(a[0] + 0x14, 2.3);
                e.mem.set_f32(a[0] + 0x28, 3.9);
            }
            Ret::default()
        });
        let sink = Rc::clone(&log);
        let seen = Rc::clone(&diagonal);
        e.register_double(0x00cd_5610, move |e, a| {
            sink.borrow_mut().push((0x00cd_5610, a.to_vec()));
            seen.borrow_mut()
                .extend([0, 0x14, 0x28].map(|offset| e.mem.f32(a[1] + offset)));
            Ret::default()
        });
        (log, diagonal)
    }

    fn put_lanes(e: &mut Engine, addr: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn hkp_mass_changer_modifier_constraint_atom_collision_response_begin_callback() {
        Diff::new(entry!(0x00d2_1e00, hkpconstraintatom_sdk::hkp_mass_changer_modifier_constraint_atom_collision_response_begin_callback(Ptr, u32, Ptr, u32, Ptr, u32))).goes_by_address(&[0x00cd_4c70]).allow_nan_payloads().max_calls(2000).control_words(crate::ROUNDING_BY_THREAD).inputs(&[Input::Of(&[0,1,2])]).goes_by_address(&[0x00cd_5610])
            .setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let (_log, _diagonal) = matrix_doubles(e);
        let atom = e.mem.alloc(0x40);
        put_lanes(e, atom + 0x20, [case.word(0) as f32 * 0.3 + 0.1, 1.3, 2.7, 3.1]);
        put_lanes(e, atom + 0x30, [0.5, 0.5, 0.5, 2.0]);
        let body_a = e.mem.alloc(0x60);
        let body_b = e.mem.alloc(0x60);
        for body in [body_a, body_b] {
            e.mem.write(body, &[0x6b; 0x60]);
            put_lanes(e, body + 0x40, [1.1, 2.3, 3.7, 4.9]);
        }
        e.mem.set_u32(body_a + 0x50, 0xaaaa_0000);
args![atom, 0u32, body_a, 0u32, body_b, 0u32].to_vec()
}).goes_by_address(&[0x00cd_4bf0, 0x00cd_55b0]).run().assert_same();
    }

    #[test]
    fn soft_contact_saves_the_vectors_and_blends_with_them() {
        Diff::new(entry!(
            0x00d2_1f10,
            hkpconstraintatom_sdk::soft_contact_saves_the_vectors_and_blends_with_them(
                Ptr, u32, u32, Ptr, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            put_lanes(e, 0x010e_c7f0, [1.0; 4]);
            let atom = e.mem.alloc(0x40);
            let source_a = e.mem.alloc(0x20);
            let source_b = e.mem.alloc(0x20);
            let rows = [
                [case.word(0) as f32, 8.0, 12.0, 16.0],
                [2.0, 4.0, 6.0, 8.0],
                [1.0, 3.0, 5.0, 7.0],
                [0.5, 1.5, 2.5, 3.5],
            ];
            put_lanes(e, source_a, rows[0]);
            put_lanes(e, source_a + 0x10, rows[1]);
            put_lanes(e, source_b, rows[2]);
            put_lanes(e, source_b + 0x10, rows[3]);
            args![atom, 0u32, 0u32, source_a, 0u32, source_b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcharactermotion_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcharactermotion_state;
    use engine_typed::havok::collision_utilities::HkpCharacterMotion;
    use engine_typed::havok::HAVOK;
    const ANGULAR_VELOCITY: u32 = 0xe0;

    const CENTER_OF_MASS: u32 = 0x60;

    const INERTIA_AND_MASS_INV: u32 = 0xc0;

    const LINEAR_VELOCITY: u32 = 0xd0;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn diagonal_matrix(value: f32) -> [f32; 12] {
        let mut expected = [0.0; 12];
        for index in [0, 5, 10] {
            expected[index] = value;
        }
        expected
    }

    fn motion(e: &mut Engine) -> Ptr<HkpCharacterMotion> {
        let this = e.new_object::<HkpCharacterMotion>();
        let me = this.addr();
        store_vec(e, me + CENTER_OF_MASS, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, me + INERTIA_AND_MASS_INV, [0.5, 0.25, 0.125, 2.0]);
        store_vec(e, me + LINEAR_VELOCITY, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, me + ANGULAR_VELOCITY, [0.5, 0.5, 0.5, 0.5]);
        this
    }

    fn read_matrix(e: &Engine, address: u32) -> [f32; 12] {
        std::array::from_fn(|index| e.mem.f32(address + 4 * index as u32))
    }

    #[test]
    fn hkp_character_motion_get_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_ee40,
            hkpcharactermotion_state::hkp_character_motion_get_inertia_inv_local(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 0x3f800000, 0x7f800001])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            for address in [0x00d1ee40u32, 0x00d1ee80] {
                let out = e.mem.alloc(0x30);
                for index in 0..12 {
                    e.mem.set_f32(out + 4 * index, 9.0);
                }
                e.call(address, &args![this, out]);
                assert_eq!(read_matrix(e, out), diagonal_matrix(0.5));
            }

            e.mem
                .set_u32(this.addr() + INERTIA_AND_MASS_INV, case.word(0));
            let out = e.mem.alloc(0x30);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcharactermotion_streaming {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcharactermotion_streaming;
    use engine_typed::havok::collision_utilities::HkpCharacterMotion;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkp_character_motion_get_inertia_local() {
        engine_core::typed::diff::Diff::new(entry!(
            0x00d1_ecc0,
            hkpcharactermotion_streaming::hkp_character_motion_get_inertia_local(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[1, 4, 8])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x140);
            e.mem.set_f32(this + 0xc0, case.word(0) as f32 * 0.3 + 0.7);
            let out = e.mem.alloc(0x30);
            e.mem.write(out, &[0x6b; 0x30]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_get_inertia_world() {
        engine_core::typed::diff::Diff::new(entry!(
            0x00d1_ed00,
            hkpcharactermotion_streaming::hkp_character_motion_get_inertia_world(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[1, 4, 8])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x140);
            e.mem.set_f32(this + 0xc0, case.word(0) as f32 * 0.3 + 0.7);
            let out = e.mem.alloc(0x30);
            e.mem.write(out, &[0x6b; 0x30]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_get_inertia_inv_world() {
        Diff::new(entry!(
            0x00d1_ee80,
            hkpcharactermotion_streaming::hkp_character_motion_get_inertia_inv_world(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 4, 8])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x140);
            e.mem.set_f32(this + 0xc0, case.word(0) as f32 * 0.125);
            let out = e.mem.alloc(0x30);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpcollectioncollectionagent3_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::collision_utilities::hkpcollectioncollectionagent3_utility;
    use std::cell::RefCell;
    use std::rc::Rc;
    const STREAM_VISIT: u32 = 0x00da_4900;

    const FIRST: u32 = 0x0910_0000;

    const SECOND: u32 = 0x0920_0000;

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

    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn the_visit_block_holds_the_words_and_the_two_answers() {
        Diff::new(entry!(0x00d3_4db0, hkpcollectioncollectionagent3_utility::the_visit_block_holds_the_words_and_the_two_answers(u32, u32, Ptr, Ptr, u32, u32, u32))).goes_by_address(&[0x00da_4900]).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[0,0x55])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let first = logging_object(e, &log, FIRST);
        let second = logging_object(e, &log, SECOND);
        log_double(e, &log, FIRST + 0x10, 0xa1);
        log_double(e, &log, SECOND + 0x10, 0xb2);
        let holders = e.mem.alloc(8);
        e.mem.set_u32(holders, first);
        e.mem.set_u32(holders + 4, second);
        let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        e.register_double(STREAM_VISIT, move |e, a| {
            let mut noted = a.to_vec();
            noted.extend(words(e, a[1], 7));
            copy.borrow_mut().push(noted);
            Ret::default()
        });
args![0xdead, 0x1000, holders, holders + 4, case.word(0), 0x66, 0x77].to_vec()
}).run().assert_same();
    }
}
mod hkpcollidecapsuleutil_utility {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Input;
    use engine_typed::havok::collision_utilities::hkpcollidecapsuleutil_utility;
    fn put(e: &mut Engine, at: u32, v: [f32; 3]) {
        for (lane, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, c);
        }
        e.mem.set_f32(at + 12, 0.0);
    }

    #[test]
    fn the_triangle_helper_makes_the_normal_and_the_transposed_matrix() {
        engine_core::typed::diff::Diff::new(entry!(0x00cd_6120, hkpcollidecapsuleutil_utility::the_triangle_helper_makes_the_normal_and_the_transposed_matrix(Ptr, Ptr, Ptr, Ptr))).havok_float().inputs(&[Input::Of(&[1,2])]).setup(|e,case|{


        let triangle = e.mem.alloc(0x30);
        for (n, vertex) in [[0.1, 0.2, 0.3], [1.3, 0.7, 0.2], [0.4, 1.7, 1.9]]
            .into_iter()
            .enumerate()
        {
            put(e, triangle + 0x10 * n as u32, vertex);
        }
        let scales = e.mem.alloc(0x14);
        for (n, value) in [case.word(0) as f32 + 0.3, 2.7, 4.9, 6.3, 10.7].into_iter().enumerate() {
            e.mem.set_f32(scales + 4 * n as u32, value);
        }
        let matrix = e.mem.alloc(0x40);
        e.mem.write(matrix, &[0x6b; 0x40]);
        let normal = e.mem.alloc(0x10);
        e.mem.write(normal, &[0x6b; 0x10]);
args![matrix, normal, triangle, scales].to_vec()
}).run().assert_same();
    }
}
mod hkpcompressedsampledheightfieldshape_utility {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Input;
    use engine_typed::havok::collision_utilities::hkpcompressedsampledheightfieldshape_utility;
    use std::rc::Rc;
    const CELL_BIAS: u32 = 0x011b_1bd0;

    const HALF: u32 = 0x0101_6248;

    const LARGE: u32 = 0x0104_da48;

    const ONE: u32 = 0x0101_2068;

    const ONE_DOUBLE: u32 = 0x0101_2070;

    const SLOT_DIAGONAL: u32 = 0x38;

    const SLOT_HEIGHT: u32 = 0x34;

    const THREE: u32 = 0x0101_7718;

    const ZERO: u32 = 0x0101_1d78;

    struct Field {
        this: u32,
        positions: u32,
        out: u32,
    }

    const LARGE_BITS: u32 = 0x7f7f_ffee;

    const SHAPE_DIAGONAL: u32 = 0x0900_0038;

    const SHAPE_HEIGHT: u32 = 0x0900_0034;

    type Samples = crate::Observations<(u32, u32)>;

    fn height_at(x: u32, z: u32) -> f32 {
        0.3 * x as f32 + 1.7 * z as f32 + 0.13 * (x * z) as f32
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn collide_points_outside_the_grid_keep_the_default_vector() {
        engine_core::typed::diff::Diff::new(entry!(0x00e4_9530, hkpcompressedsampledheightfieldshape_utility::collide_points_outside_the_grid_keep_the_default_vector(Ptr, Ptr, Ptr))).havok_float().inputs(&[Input::Of(&[0,1,2,3])]).setup(|e,case|{

        let points = [
            [9.5, 3.3, 4.7, 0.3],
            [2.3, 3.1, 9.5, 0.7],
            [-1.1, 3.7, 4.3, 0.9],
            [2.3, 3.1, 4.7, 0.3],
            [2.1, 2.7, 4.1, 0.5],
            [2.6, 2.3, 4.3, 0.2],
        ];
        let diagonal=(case.word(0) & 1) as u8;
let flagged = (case.word(0) >> 1) as u8;
let points: &[[f32; 4]] =  &points;


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(ONE, 1.0);
        e.mem.set_u64(ONE_DOUBLE, 1.0f64.to_bits());
        e.mem.set_u32(LARGE, LARGE_BITS);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        for lane in 0..4 {
            e.mem.set_u32(CELL_BIAS + 4 * lane, 0x4840_0000);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + SLOT_HEIGHT, SHAPE_HEIGHT);
        e.mem.set_u32(vtable + SLOT_DIAGONAL, SHAPE_DIAGONAL);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 0x10, 10);
        e.mem.set_u32(this + 0x14, 10);
        e.mem.set_u8(this + 0x1c, flagged);
        store_vec(e, this + 0x20, [1.1, 1.7, 0.9, 0.0]);
        store_vec(e, this + 0x30, [1.1, 0.9, 1.3, 1.0]);
        store_vec(e, this + 0x40, [0.0; 4]);
        let samples = Samples::default();
        let seen = Rc::clone(&samples);
        e.register_double(SHAPE_HEIGHT, move |_, a| {
            seen.borrow_mut().push((a[1], a[2]));
            Ret {
                st0: f64::from(height_at(a[1], a[2])),
                ..Ret::default()
            }
        });
        e.register_double(SHAPE_DIAGONAL, move |e, a| {
            e.mem.set_u8(a[1], diagonal);
            Ret::default()
        });
        let list = e.mem.alloc(0x10 * points.len() as u32 + 0x10);
        let out = e.mem.alloc(0x10 * points.len() as u32 + 0x10);
        for (n, point) in points.iter().enumerate() {
            store_vec(e, list + 0x10 * n as u32, *point);
            e.mem.write(out + 0x10 * n as u32, &[0x6b; 0x10]);
        }
        let positions = e.mem.alloc(8);
        e.mem.set_u32(positions, list);
        e.mem.set_u32(positions + 4, points.len() as u32);
        let f = Field{this,
            positions,
            out,
        };
args![f.this, f.positions, f.out].to_vec()
}).run().assert_same();
    }
}
